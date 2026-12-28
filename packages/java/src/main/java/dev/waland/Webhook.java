package dev.waland;

import java.time.Instant;
import java.util.List;

/**
 * A registered webhook. Values the API leaves empty are null.
 *
 * @param secret signing secret, returned only when the webhook is created
 */
public record Webhook(
    String id,
    String url,
    String label,
    boolean enabled,
    List<String> events,
    boolean hasSecret,
    String secretPrefix,
    String secret,
    Instant createdAt,
    Instant updatedAt) {}
