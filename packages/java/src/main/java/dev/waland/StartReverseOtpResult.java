package dev.waland;

import java.time.Instant;

/**
 * A started verification.
 *
 * @param waLink open this on the phone, or show it as a QR code on a computer; it holds the code,
 *     so show it only to the user who started
 */
public record StartReverseOtpResult(
    String id, String status, String waLink, Instant expiresAt, String reference) {}
