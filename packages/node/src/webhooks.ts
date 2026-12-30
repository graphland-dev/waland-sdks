// A separate entry point, `waland/webhooks`, so that the main one keeps working
// where `node:crypto` is missing.
import { createHmac, timingSafeEqual } from "node:crypto";
import { assertNonEmpty } from "./validate.js";

/**
 * Check that a webhook delivery came from Waland.
 *
 * @param rawBody The body exactly as received. Parsed JSON gives another signature.
 * @param signature The `X-Waland-Signature` header.
 * @param secret The webhook's signing secret.
 * @returns `false` when the signature is missing or wrong. Answer with a 401.
 */
export function verifyWebhookSignature(
  rawBody: string | Uint8Array,
  signature: string | null | undefined,
  secret: string,
): boolean {
  // Anyone can sign with an empty secret.
  assertNonEmpty(secret, "secret");

  const expected = Buffer.from(
    `sha256=${createHmac("sha256", secret).update(rawBody).digest("hex")}`,
  );
  const received = Buffer.from(signature ?? "");

  return (
    expected.length === received.length && timingSafeEqual(expected, received)
  );
}
