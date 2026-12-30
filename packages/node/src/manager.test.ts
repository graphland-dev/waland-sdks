import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { WalandError, WalandValidationError } from "./errors.js";
import { WalandManager } from "./manager.js";

const API_KEY = "waland_test_key";

describe("WalandManager", () => {
  beforeEach(() => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockImplementation(async () => new Response('{"id":"session-1"}')),
    );
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("requires apiKey", () => {
    expect(() => new WalandManager(" ")).toThrow(WalandValidationError);
  });

  it("creates a session without a session ID", async () => {
    const manager = new WalandManager(API_KEY);

    const session = await manager.createSession({ name: "client-a" });

    expect(session.id).toBe("session-1");
    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions",
      expect.objectContaining({
        method: "POST",
        headers: expect.objectContaining({
          Authorization: `Bearer ${API_KEY}`,
        }),
        body: JSON.stringify({ name: "client-a" }),
      }),
    );
  });

  it("gets a session", async () => {
    await new WalandManager(API_KEY).getSession("session 1");

    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session%201",
      expect.objectContaining({ method: "GET", body: undefined }),
    );
  });

  it("creates a connect link, with an optional expiry", async () => {
    const manager = new WalandManager(API_KEY);

    await manager.createConnectLink("session-1");
    await manager.createConnectLink("session-1", { expiresInMinutes: 60 });

    const url = "https://api.waland.dev/v1/sessions/session-1/connect-link";
    expect(fetch).toHaveBeenNthCalledWith(
      1,
      url,
      expect.objectContaining({ method: "POST", body: "{}" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      url,
      expect.objectContaining({ body: '{"expiresInMinutes":60}' }),
    );
  });

  it("creates a webhook", async () => {
    const params = {
      url: "https://example.com/hook",
      events: ["session.connected" as const],
    };

    await new WalandManager(API_KEY).createWebhook("session-1", params);

    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-1/webhooks",
      expect.objectContaining({
        method: "POST",
        body: JSON.stringify(params),
      }),
    );
  });

  it("lists webhooks", async () => {
    vi.mocked(fetch).mockResolvedValueOnce(new Response('[{"id":"hook-1"}]'));

    const webhooks = await new WalandManager(API_KEY).listWebhooks("session 1");

    expect(webhooks).toEqual([{ id: "hook-1" }]);
    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session%201/webhooks",
      expect.objectContaining({ method: "GET", body: undefined }),
    );
  });

  it("deletes a webhook", async () => {
    vi.mocked(fetch).mockResolvedValueOnce(new Response(null, { status: 204 }));
    const manager = new WalandManager(API_KEY);

    await expect(
      manager.deleteWebhook("session-1", "hook/1"),
    ).resolves.toBeUndefined();

    expect(fetch).toHaveBeenCalledWith(
      "https://api.waland.dev/v1/sessions/session-1/webhooks/hook%2F1",
      expect.objectContaining({ method: "DELETE", body: undefined }),
    );
    // An empty ID would address the whole list.
    await expect(manager.deleteWebhook("session-1", " ")).rejects.toThrow(
      WalandValidationError,
    );
  });

  it("rejects an empty session ID", async () => {
    await expect(new WalandManager(API_KEY).getSession("")).rejects.toThrow(
      WalandValidationError,
    );
    expect(fetch).not.toHaveBeenCalled();
  });

  it("throws WalandError when the key lacks permission", async () => {
    vi.mocked(fetch).mockResolvedValueOnce(
      new Response('{"statusCode":403,"message":"Forbidden"}', { status: 403 }),
    );

    await expect(
      new WalandManager(API_KEY).createSession({ name: "client-a" }),
    ).rejects.toBeInstanceOf(WalandError);
  });
});
