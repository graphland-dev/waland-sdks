package dev.waland;

import java.util.List;

/**
 * A webhook to register.
 *
 * @param events values of {@link WebhookEvent}; null means only {@code message.received}
 * @param label may be null
 * @param secret signing secret, at least 16 characters; generated when null
 */
public record CreateWebhookParams(String url, List<String> events, String label, String secret) {
  public CreateWebhookParams(String url, List<String> events) {
    this(url, events, null, null);
  }
}
