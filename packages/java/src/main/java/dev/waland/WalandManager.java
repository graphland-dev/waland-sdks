package dev.waland;

import java.util.List;
import java.util.Map;

/**
 * Sets up sessions for other people, e.g. an agency connecting its clients' numbers. Not tied to
 * one session, so it also creates the first one.
 *
 * <p>The API key needs the {@code sessions:manage} permission, and {@code webhooks:manage} for
 * the webhook methods. Methods throw the same exceptions as {@link WalandClient}.
 */
public final class WalandManager {
  private final Transport transport;

  public WalandManager(String apiKey) {
    this(apiKey, new WalandClientOptions());
  }

  public WalandManager(String apiKey, WalandClientOptions options) {
    transport = new Transport(apiKey, options);
  }

  /**
   * Creates a session.
   *
   * @param name letters, numbers, underscores and hyphens only
   */
  public Session createSession(String name) {
    return transport.post(
        "/v1/sessions", Map.of("name", Transport.require(name, "name")), null, Session.class);
  }

  public Session getSession(String sessionId) {
    return transport.get(Transport.sessionPath(sessionId), Session.class);
  }

  /**
   * Creates a page where someone else can scan the QR code, for 30 minutes. Replaces the previous
   * link.
   */
  public ConnectLink createConnectLink(String sessionId) {
    return createConnectLink(sessionId, Map.of());
  }

  /**
   * Creates a page where someone else can scan the QR code. Replaces the previous link.
   *
   * @param expiresInMinutes 5 to 1440
   */
  public ConnectLink createConnectLink(String sessionId, int expiresInMinutes) {
    return createConnectLink(sessionId, Map.of("expiresInMinutes", expiresInMinutes));
  }

  private ConnectLink createConnectLink(String sessionId, Map<String, Integer> body) {
    return transport.post(
        Transport.sessionPath(sessionId) + "/connect-link", body, null, ConnectLink.class);
  }

  /** Registers a webhook. Its {@code secret} is only returned here, so store it. */
  public Webhook createWebhook(String sessionId, CreateWebhookParams webhook) {
    Transport.require(webhook.url(), "url");
    return transport.post(
        Transport.sessionPath(sessionId) + "/webhooks", webhook, null, Webhook.class);
  }

  /** Lists a session's webhooks, without their secrets. */
  public List<Webhook> listWebhooks(String sessionId) {
    return List.of(
        transport.get(Transport.sessionPath(sessionId) + "/webhooks", Webhook[].class));
  }

  public void deleteWebhook(String sessionId, String webhookId) {
    transport.delete(
        Transport.sessionPath(sessionId)
            + "/webhooks/"
            + Transport.segment(webhookId, "webhookId"));
  }
}
