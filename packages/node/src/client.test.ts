import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { WalandClient } from "./client.js";
import { WalandError, WalandValidationError } from "./errors.js";
import { version } from "../package.json";

const API_KEY = "waland_test_key";
const SESSION_ID = "session-abc123";

const successBody = {
  id: "log-id",
  sessionId: SESSION_ID,
  organizationId: "org-id",
  chatId: "8801712345678@s.whatsapp.net",
  type: "text" as const,
  text: "Hello",
  mediaUrl: null,
  status: "sent" as const,
  messageId: "wa-msg-id",
  error: null,
  deliveredAt: null,
  readAt: null,
  createdAt: "2026-05-24T10:00:00.000Z",
};

const checkNumberBody = {
  jid: "8801712345678@s.whatsapp.net",
  exists: true,
};

describe("WalandClient", () => {
  beforeEach(() => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify(successBody), {
          status: 201,
          headers: { "Content-Type": "application/json" },
        }),
      ),
    );
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("requires apiKey and sessionId", () => {
    expect(() => new WalandClient("", SESSION_ID)).toThrow(
      WalandValidationError,
    );
    expect(() => new WalandClient(API_KEY, "")).toThrow(WalandValidationError);
  });

  it("sends a text message with bearer auth", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);

    const result = await client.sendMessage({
      chatId: "8801712345678@s.whatsapp.net",
      text: "Hello",
    });

    expect(result).toEqual(successBody);
    expect(fetch).toHaveBeenCalledOnce();
    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-abc123/send",
      expect.objectContaining({
        method: "POST",
        headers: expect.objectContaining({
          Authorization: `Bearer ${API_KEY}`,
          "Content-Type": "application/json",
          "User-Agent": `waland-node/${version}`,
        }),
        body: JSON.stringify({
          chatId: "8801712345678@s.whatsapp.net",
          text: "Hello",
        }),
      }),
    );
  });

  it("sends media with optional filename", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);

    await client.sendMessage({
      chatId: "8801712345678@s.whatsapp.net",
      text: "Caption",
      mediaUrl: "https://example.com/photo.jpg",
      mediaFilename: "photo.jpg",
    });

    expect(fetch).toHaveBeenCalledWith(
      expect.any(String),
      expect.objectContaining({
        body: JSON.stringify({
          chatId: "8801712345678@s.whatsapp.net",
          text: "Caption",
          mediaUrl: "https://example.com/photo.jpg",
          mediaFilename: "photo.jpg",
        }),
      }),
    );
  });

  it.each(["01712345678", "8801712345678", "+8801712345678", "123-456@g.us"])(
    "passes chatId %s to the API unchanged",
    async (chatId) => {
      const client = new WalandClient(API_KEY, SESSION_ID);

      await client.sendMessage({ chatId, text: "Hi" });

      expect(fetch).toHaveBeenCalledWith(
        expect.any(String),
        expect.objectContaining({
          body: JSON.stringify({ chatId, text: "Hi" }),
        }),
      );
    },
  );

  it("rejects empty chatId", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);

    await expect(
      client.sendMessage({ chatId: "  ", text: "Hi" }),
    ).rejects.toThrow(WalandValidationError);
  });

  it.each([
    { location: { latitude: 23.78, longitude: 90.41, name: "Gulshan" } },
    { contact: { name: "Support", phone: "+8801712345678" } },
    { poll: { question: "When?", options: ["Morning", "Evening"] } },
  ])("sends %o as a reply", async (content) => {
    const client = new WalandClient(API_KEY, SESSION_ID);
    const replyTo = "8801712345678@s.whatsapp.net_3EB0C767";

    await client.sendMessage({ chatId: "01712345678", ...content, replyTo });

    expect(fetch).toHaveBeenCalledWith(
      expect.any(String),
      expect.objectContaining({
        body: JSON.stringify({ chatId: "01712345678", ...content, replyTo }),
      }),
    );
  });

  it("rejects no content and more than one kind of content", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);
    const chatId = "01712345678";

    await expect(client.sendMessage({ chatId })).rejects.toThrow(
      WalandValidationError,
    );
    await expect(
      client.sendMessage({
        chatId,
        text: "Hi",
        location: { latitude: 0, longitude: 0 },
      }),
    ).rejects.toThrow(WalandValidationError);
    expect(fetch).not.toHaveBeenCalled();
  });

  it("sends the idempotency key as a header only", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);
    const message = { chatId: "01712345678", text: "Hi" };

    await client.sendMessage({ ...message, idempotencyKey: "order-42" });

    expect(fetch).toHaveBeenCalledWith(
      expect.any(String),
      expect.objectContaining({
        headers: expect.objectContaining({ "Idempotency-Key": "order-42" }),
        body: JSON.stringify(message),
      }),
    );
    await expect(
      client.sendMessage({ ...message, idempotencyKey: " " }),
    ).rejects.toThrow(WalandValidationError);
  });

  it("throws WalandError on API errors", async () => {
    vi.mocked(fetch).mockResolvedValueOnce(
      new Response(
        JSON.stringify({
          statusCode: 401,
          message: "Invalid or missing org API key",
          error: "Unauthorized",
        }),
        { status: 401, headers: { "Content-Type": "application/json" } },
      ),
    );

    const client = new WalandClient(API_KEY, SESSION_ID);

    await expect(
      client.sendMessage({
        chatId: "8801712345678@s.whatsapp.net",
        text: "Hi",
      }),
    ).rejects.toMatchObject({
      name: "WalandError",
      statusCode: 401,
      message: "Invalid or missing org API key",
    } satisfies Partial<WalandError>);
  });

  it("checks a number", async () => {
    vi.mocked(fetch).mockResolvedValueOnce(
      new Response(JSON.stringify(checkNumberBody), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      }),
    );

    const client = new WalandClient(API_KEY, SESSION_ID);
    const result = await client.checkNumber({ number: "8801712345678" });

    expect(result).toEqual(checkNumberBody);
    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-abc123/check-whatsapp-number",
      expect.objectContaining({
        method: "POST",
        body: JSON.stringify({ phone: "8801712345678" }),
      }),
    );
  });

  it("rejects empty number for checkNumber", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);

    await expect(client.checkNumber({ number: "  " })).rejects.toThrow(
      WalandValidationError,
    );
  });

  it("sends an OTP", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);
    const params = {
      chatId: "8801712345678",
      otp: "048291",
      brandIdentifier: "Acme",
      lang: "en" as const,
      templateIndex: 0,
    };

    await client.sendOtp({ ...params, idempotencyKey: "login-829" });

    expect(fetch).toHaveBeenCalledTimes(1);
    const [url, init] = vi.mocked(fetch).mock.calls[0]!;
    expect(String(url)).toMatch(/\/send-otp$/);
    expect(JSON.parse(String(init?.body))).toEqual(params);
    expect(init?.headers).toMatchObject({ "Idempotency-Key": "login-829" });

    await expect(client.sendOtp({ ...params, otp: " " })).rejects.toThrow(
      WalandValidationError,
    );
  });

  it("starts a reverse OTP", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);
    const params = {
      brandIdentifier: "Acme",
      lang: "en" as const,
      expectedPhone: "8801712345678",
      reference: "login-829",
    };

    await client.startReverseOtp(params);

    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-abc123/reverse-otp",
      expect.objectContaining({
        method: "POST",
        body: JSON.stringify(params),
      }),
    );
  });

  it("gets a reverse OTP without a body", async () => {
    const client = new WalandClient(API_KEY, SESSION_ID);

    await client.getReverseOtp("otp-1");

    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-abc123/reverse-otp/otp-1",
      expect.objectContaining({ method: "GET", body: undefined }),
    );
    await expect(client.getReverseOtp("")).rejects.toThrow(
      WalandValidationError,
    );
  });
});
