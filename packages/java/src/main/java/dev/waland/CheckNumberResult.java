package dev.waland;

/**
 * The answer to a number check.
 *
 * @param exists whether the number has a WhatsApp account
 * @param jid may be null
 */
public record CheckNumberResult(boolean exists, String jid) {}
