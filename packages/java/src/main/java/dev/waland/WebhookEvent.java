package dev.waland;

/** Events a webhook can receive. */
public final class WebhookEvent {
  public static final String MESSAGE_RECEIVED = "message.received";
  public static final String MESSAGE_SENT = "message.sent";
  public static final String MESSAGE_DELIVERED = "message.delivered";
  public static final String MESSAGE_READ = "message.read";
  public static final String MESSAGE_FAILED = "message.failed";
  public static final String SESSION_CONNECTED = "session.connected";
  public static final String SESSION_DISCONNECTED = "session.disconnected";
  public static final String REVERSE_OTP_VERIFIED = "reverse_otp.verified";

  private WebhookEvent() {}
}
