import { WalandValidationError } from "./errors.js";
import type { CheckNumberParams, SendMessageParams } from "./types.js";

export function assertNonEmpty(value: string, field: string): void {
  if (!value?.trim()) {
    throw new WalandValidationError(`${field} is required`);
  }
}

export function validateSendMessageParams(params: SendMessageParams): void {
  assertNonEmpty(params.chatId, "chatId");

  const text = params.text?.trim();
  const mediaUrl = params.mediaUrl?.trim();

  const kinds = [
    text || mediaUrl,
    params.location,
    params.contact,
    params.poll,
  ].filter(Boolean);

  if (kinds.length !== 1) {
    throw new WalandValidationError(
      "Provide exactly one of: text and/or mediaUrl, location, contact, or poll",
    );
  }

  if (mediaUrl) {
    let parsed: URL;
    try {
      parsed = new URL(mediaUrl);
    } catch {
      throw new WalandValidationError("mediaUrl must be a valid URL");
    }
    if (!parsed.protocol.startsWith("http")) {
      throw new WalandValidationError(
        "mediaUrl must include a protocol (http or https)",
      );
    }
  }

  if (params.mediaFilename !== undefined && !params.mediaFilename.trim()) {
    throw new WalandValidationError("mediaFilename cannot be empty");
  }

  if (params.idempotencyKey !== undefined && !params.idempotencyKey.trim()) {
    throw new WalandValidationError("idempotencyKey cannot be empty");
  }
}

export function validateCheckNumberParams(params: CheckNumberParams): void {
  assertNonEmpty(params.number, "number");
}
