import { describe, expect, it } from "vitest";
import { WalandValidationError } from "./errors.js";
import { verifyWebhookSignature } from "./webhooks.js";

const SECRET = "whsec_0123456789abcdef";
const BODY = '{"event":"message.received","text":"হ্যালো"}';
const SIGNATURE =
  "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305";

describe("verifyWebhookSignature", () => {
  it("accepts a delivery signed with the secret", () => {
    expect(verifyWebhookSignature(BODY, SIGNATURE, SECRET)).toBe(true);
    expect(verifyWebhookSignature(Buffer.from(BODY), SIGNATURE, SECRET)).toBe(
      true,
    );
  });

  it("rejects everything else", () => {
    expect(verifyWebhookSignature(`${BODY} `, SIGNATURE, SECRET)).toBe(false);
    expect(verifyWebhookSignature(BODY, SIGNATURE, "another secret")).toBe(
      false,
    );
    for (const signature of [
      undefined,
      null,
      "",
      "sha256=",
      SIGNATURE.slice(7),
      SIGNATURE.slice(0, -1),
      `${SIGNATURE}0`,
    ]) {
      expect(verifyWebhookSignature(BODY, signature, SECRET)).toBe(false);
    }
  });

  it("throws on an empty secret", () => {
    expect(() => verifyWebhookSignature(BODY, SIGNATURE, "")).toThrow(
      WalandValidationError,
    );
  });
});
