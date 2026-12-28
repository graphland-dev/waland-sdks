package dev.waland;

/**
 * What to verify.
 *
 * @param brandIdentifier brand name shown in the message the user sends
 * @param lang {@link OtpLang#BN} or {@link OtpLang#EN}
 * @param expectedPhone the phone number to confirm; only this number can verify
 * @param reference your own ID, returned unchanged; may be null
 */
public record StartReverseOtpParams(
    String brandIdentifier, String lang, String expectedPhone, String reference) {
  public StartReverseOtpParams(String brandIdentifier, String lang, String expectedPhone) {
    this(brandIdentifier, lang, expectedPhone, null);
  }
}
