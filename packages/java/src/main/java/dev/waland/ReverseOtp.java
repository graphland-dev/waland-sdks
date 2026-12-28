package dev.waland;

import java.time.Instant;

/**
 * A verification. Values the API leaves empty are null.
 *
 * @param status {@code pending}, {@code verified}, {@code failed} or {@code expired}
 * @param failureReason {@code phone_hidden}: WhatsApp hid the sender's number; {@code
 *     phone_mismatch}: someone other than the expected phone sent the code
 * @param phone the confirmed number; set only when verified
 */
public record ReverseOtp(
    String id,
    String status,
    String failureReason,
    String phone,
    Instant verifiedAt,
    Instant expiresAt,
    String reference,
    Instant createdAt) {}
