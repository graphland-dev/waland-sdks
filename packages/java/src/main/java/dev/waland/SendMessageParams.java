package dev.waland;

import java.util.regex.Pattern;
import java.util.stream.Stream;

/**
 * A message. Set exactly one of: {@code text} and/or {@code mediaUrl}, {@code location}, {@code
 * contact}, {@code poll}.
 */
public final class SendMessageParams {
  final String chatId;
  final String text;
  final String mediaUrl;
  final String mediaFilename;
  final MessageLocation location;
  final MessageContact contact;
  final MessagePoll poll;
  final String replyTo;
  // Sent as a header, so it is not part of the JSON body.
  final transient String idempotencyKey;

  private SendMessageParams(Builder builder) {
    chatId = Transport.require(builder.chatId, "chatId");
    text = Transport.trimmed(builder.text);
    mediaUrl = Transport.trimmed(builder.mediaUrl);
    mediaFilename = notEmpty(builder.mediaFilename, "mediaFilename");
    location = builder.location;
    contact = builder.contact;
    poll = builder.poll;
    replyTo = Transport.trimmed(builder.replyTo);
    idempotencyKey = notEmpty(builder.idempotencyKey, "idempotencyKey");

    long kinds =
        Stream.of(text != null || mediaUrl != null, location != null, contact != null, poll != null)
            .filter(isSet -> isSet)
            .count();
    if (kinds != 1) {
      throw new WalandValidationException(
          "Provide exactly one of: text and/or mediaUrl, location, contact, or poll");
    }
    if (mediaUrl != null && !HTTP_URL.matcher(mediaUrl).lookingAt()) {
      throw new WalandValidationException("mediaUrl must be a valid http or https URL");
    }
  }

  private static final Pattern HTTP_URL =
      Pattern.compile("https?://[^/\\s]+", Pattern.CASE_INSENSITIVE);

  /**
   * Starts a message.
   *
   * @param chatId phone number ({@code 01712345678}, {@code 8801712345678} or {@code
   *     +8801712345678}) or WhatsApp JID ({@code 8801712345678@s.whatsapp.net}, or {@code
   *     {groupId}@g.us})
   */
  public static Builder to(String chatId) {
    return new Builder(chatId);
  }

  private static String notEmpty(String value, String field) {
    if (value != null && value.isBlank()) {
      throw new WalandValidationException(field + " cannot be empty");
    }
    return Transport.trimmed(value);
  }

  /** Collects the fields of a message. */
  public static final class Builder {
    private final String chatId;
    private String text;
    private String mediaUrl;
    private String mediaFilename;
    private MessageLocation location;
    private MessageContact contact;
    private MessagePoll poll;
    private String replyTo;
    private String idempotencyKey;

    private Builder(String chatId) {
      this.chatId = chatId;
    }

    /** Message body, or caption when {@code mediaUrl} is set. */
    public Builder text(String text) {
      this.text = text;
      return this;
    }

    /** Public HTTPS URL of media to send. */
    public Builder mediaUrl(String mediaUrl) {
      this.mediaUrl = mediaUrl;
      return this;
    }

    public Builder mediaFilename(String mediaFilename) {
      this.mediaFilename = mediaFilename;
      return this;
    }

    public Builder location(MessageLocation location) {
      this.location = location;
      return this;
    }

    public Builder contact(MessageContact contact) {
      this.contact = contact;
      return this;
    }

    public Builder poll(MessagePoll poll) {
      this.poll = poll;
      return this;
    }

    /**
     * Quote an earlier message in this chat: {@code messageId} from a send result, or {@code
     * message.id} from a {@code message.received} webhook.
     */
    public Builder replyTo(String replyTo) {
      this.replyTo = replyTo;
      return this;
    }

    /**
     * Unique ID for this message. Retrying with the same key within 24 hours returns the first
     * result instead of sending again.
     */
    public Builder idempotencyKey(String idempotencyKey) {
      this.idempotencyKey = idempotencyKey;
      return this;
    }

    /**
     * Checks the message.
     *
     * @throws WalandValidationException if a field is missing or wrong
     */
    public SendMessageParams build() {
      return new SendMessageParams(this);
    }
  }
}
