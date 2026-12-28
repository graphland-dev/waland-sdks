package dev.waland;

import java.time.Instant;

/**
 * A sent message. Values the API leaves empty are null.
 *
 * @param chatId always a JID, even if you sent to a phone number
 * @param type {@code text}, {@code media}, {@code location}, {@code contact} or {@code poll}
 * @param text text or caption; for a location, contact or poll: its name or question
 * @param status {@code pending}, {@code sent} or {@code failed}
 * @param deliveredAt when the message reached the phone (direct chats only)
 * @param readAt stays null if the recipient turned off read receipts
 */
public record SendMessageResult(
    String id,
    String sessionId,
    String organizationId,
    String chatId,
    String type,
    String text,
    String mediaUrl,
    String status,
    String messageId,
    String error,
    Instant deliveredAt,
    Instant readAt,
    Instant createdAt) {}
