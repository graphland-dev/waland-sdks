import { HttpClient, sessionPath } from "./http.js";
import { assertNonEmpty } from "./validate.js";
import type {
  ConnectLink,
  CreateConnectLinkParams,
  CreateSessionParams,
  CreateWebhookParams,
  Session,
  WalandClientOptions,
  Webhook,
} from "./types.js";

/**
 * Sets up sessions for other people, e.g. an agency connecting its clients'
 * numbers. Not tied to one session, so it also creates the first one.
 *
 * The API key needs the `sessions:manage` permission, and `webhooks:manage`
 * for the webhook methods.
 */
export class WalandManager {
  private readonly http: HttpClient;

  constructor(apiKey: string, options: WalandClientOptions = {}) {
    assertNonEmpty(apiKey, "apiKey");

    this.http = new HttpClient(apiKey, options);
  }

  async createSession(params: CreateSessionParams): Promise<Session> {
    assertNonEmpty(params.name, "name");

    return this.http.request<Session>({
      method: "POST",
      path: "/v1/sessions",
      body: { name: params.name.trim() },
    });
  }

  async getSession(sessionId: string): Promise<Session> {
    assertNonEmpty(sessionId, "sessionId");

    return this.http.request<Session>({
      method: "GET",
      path: sessionPath(sessionId),
    });
  }

  /** Create a page where someone else can scan the QR code. Replaces the previous link. */
  async createConnectLink(
    sessionId: string,
    params: CreateConnectLinkParams = {},
  ): Promise<ConnectLink> {
    assertNonEmpty(sessionId, "sessionId");

    return this.http.request<ConnectLink>({
      method: "POST",
      path: `${sessionPath(sessionId)}/connect-link`,
      body: params,
    });
  }

  /** Register a webhook. Its `secret` is only returned here, so store it. */
  async createWebhook(
    sessionId: string,
    params: CreateWebhookParams,
  ): Promise<Webhook> {
    assertNonEmpty(sessionId, "sessionId");
    assertNonEmpty(params.url, "url");

    return this.http.request<Webhook>({
      method: "POST",
      path: `${sessionPath(sessionId)}/webhooks`,
      body: params,
    });
  }

  /** List a session's webhooks, without their secrets. */
  async listWebhooks(sessionId: string): Promise<Webhook[]> {
    assertNonEmpty(sessionId, "sessionId");

    return this.http.request<Webhook[]>({
      method: "GET",
      path: `${sessionPath(sessionId)}/webhooks`,
    });
  }

  async deleteWebhook(sessionId: string, webhookId: string): Promise<void> {
    assertNonEmpty(sessionId, "sessionId");
    assertNonEmpty(webhookId, "webhookId");

    await this.http.request<unknown>({
      method: "DELETE",
      path: `${sessionPath(sessionId)}/webhooks/${encodeURIComponent(webhookId.trim())}`,
    });
  }
}
