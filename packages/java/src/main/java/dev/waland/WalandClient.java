package dev.waland;

import java.util.HashMap;
import java.util.Map;

/**
 * Sends messages from one connected WhatsApp number. Safe to share between threads.
 *
 * <p>Every method throws {@link WalandException} when the API answers with an error or too late,
 * and {@link java.io.UncheckedIOException} when it can't be reached.
 */
public final class WalandClient {
  private final Transport transport;
  private final String path;

  public WalandClient(String apiKey, String sessionId) {
    this(apiKey, sessionId, new WalandClientOptions());
  }

  public WalandClient(String apiKey, String sessionId, WalandClientOptions options) {
    transport = new Transport(apiKey, options);
    path = Transport.sessionPath(sessionId);
  }

  public SendMessageResult sendMessage(SendMessageParams message) {
    return transport.post(
        path + "/send", message, message.idempotencyKey, SendMessageResult.class);
  }

  /** Sends a one-time code that you generated, in a ready-made message. */
  public SendOtpResult sendOtp(SendOtpParams otp) {
    Map<String, Object> body = new HashMap<>();
    body.put("chatId", Transport.require(otp.chatId(), "chatId"));
    body.put("otp", Transport.require(otp.otp(), "otp"));
    body.put("brandIdentifier", Transport.require(otp.brandIdentifier(), "brandIdentifier"));
    body.put("lang", otp.lang());
    if (otp.templateIndex() != null) {
      body.put("templateIndex", otp.templateIndex());
    }
    String key = otp.idempotencyKey();
    return transport.post(
        path + "/send-otp",
        body,
        key == null ? null : Transport.require(key, "idempotencyKey"),
        SendOtpResult.class);
  }

  /** Checks whether a phone number has a WhatsApp account. Not for groups. */
  public CheckNumberResult checkNumber(String number) {
    return transport.post(
        path + "/check-whatsapp-number",
        Map.of("phone", Transport.require(number, "number")),
        null,
        CheckNumberResult.class);
  }

  /** Starts a verification that the user completes by sending you a WhatsApp message. */
  public StartReverseOtpResult startReverseOtp(StartReverseOtpParams verification) {
    Transport.require(verification.brandIdentifier(), "brandIdentifier");
    Transport.require(verification.expectedPhone(), "expectedPhone");
    return transport.post(path + "/reverse-otp", verification, null, StartReverseOtpResult.class);
  }

  /** Gets a verification's status. The API allows one check every 2 seconds. */
  public ReverseOtp getReverseOtp(String id) {
    return transport.get(path + "/reverse-otp/" + Transport.segment(id, "id"), ReverseOtp.class);
  }
}
