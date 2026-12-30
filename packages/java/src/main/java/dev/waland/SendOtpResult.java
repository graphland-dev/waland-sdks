package dev.waland;

import java.time.Instant;

/**
 * A sent code. The same as {@link SendMessageResult}, with the template that was used.
 *
 * @param templateIndex the message template that was used
 * @param lang language of the message
 */
public record SendOtpResult(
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
    Instant createdAt,
    int templateIndex,
    String lang) {}
