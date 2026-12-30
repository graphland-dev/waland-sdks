package dev.waland;

/**
 * A one-time code to send.
 *
 * @param chatId phone number or WhatsApp ID, as in {@link SendMessageParams#to}
 * @param otp the code, 4 to 8 digits
 * @param brandIdentifier brand name shown in the message, up to 50 characters
 * @param lang {@link OtpLang#BN} or {@link OtpLang#EN}
 * @param templateIndex always use this message template (from 0); random when null
 * @param idempotencyKey unique ID for this message, so that a retry can't send it twice; may be
 *     null
 */
public record SendOtpParams(
    String chatId,
    String otp,
    String brandIdentifier,
    String lang,
    Integer templateIndex,
    String idempotencyKey) {
  public SendOtpParams(String chatId, String otp, String brandIdentifier, String lang) {
    this(chatId, otp, brandIdentifier, lang, null, null);
  }
}
