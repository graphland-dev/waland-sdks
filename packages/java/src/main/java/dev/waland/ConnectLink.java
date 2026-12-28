package dev.waland;

import java.time.Instant;

/**
 * A page where someone can scan the QR code.
 *
 * @param url anyone with this link can connect a phone until it expires or is used
 */
public record ConnectLink(String url, Instant expiresAt) {}
