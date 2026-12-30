package dev.waland;

import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import java.util.HexFormat;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

/** Checks that webhook deliveries came from Waland. */
public final class WebhookSignature {
  private WebhookSignature() {}

  /**
   * Checks one delivery. Answer with a 401 when it is false.
   *
   * @param rawBody the body exactly as received; parsed JSON gives another signature
   * @param signature the {@code X-Waland-Signature} header; may be null
   * @param secret the webhook's signing secret
   */
  public static boolean verify(byte[] rawBody, String signature, String secret) {
    // Anyone can sign with an empty secret.
    Transport.require(secret, "secret");

    byte[] hash;
    try {
      Mac mac = Mac.getInstance("HmacSHA256");
      mac.init(new SecretKeySpec(secret.getBytes(StandardCharsets.UTF_8), "HmacSHA256"));
      hash = mac.doFinal(rawBody);
    } catch (GeneralSecurityException exception) {
      throw new IllegalStateException(exception); // Every Java has HmacSHA256.
    }

    String expected = "sha256=" + HexFormat.of().formatHex(hash);
    String received = signature == null ? "" : signature;
    return MessageDigest.isEqual(
        expected.getBytes(StandardCharsets.UTF_8), received.getBytes(StandardCharsets.UTF_8));
  }

  /** The same as {@link #verify(byte[], String, String)}, for a body read as UTF-8 text. */
  public static boolean verify(String rawBody, String signature, String secret) {
    return verify(rawBody.getBytes(StandardCharsets.UTF_8), signature, secret);
  }
}
