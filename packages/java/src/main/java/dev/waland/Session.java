package dev.waland;

import java.time.Instant;

/**
 * A WhatsApp number. Values the API leaves empty are null.
 *
 * @param status {@code created}, {@code disconnected}, {@code initializing}, {@code qr_ready},
 *     {@code authenticating}, {@code ready} (connected) or {@code failed}
 */
public record Session(
    String id,
    String name,
    String status,
    String phone,
    String pushName,
    String lastError,
    Instant createdAt) {}
