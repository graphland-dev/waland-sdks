<?php

declare(strict_types=1);

namespace Waland;

/**
 * Sets up sessions for other people, e.g. an agency connecting its clients'
 * numbers. Not tied to one session, so it also creates the first one.
 *
 * The API key needs the `sessions:manage` permission, and `webhooks:manage` for
 * createWebhook().
 */
final class WalandManager
{
    private readonly Transport $transport;

    /**
     * @param array{
     *   baseUrl?: string,
     *   timeoutSeconds?: int,
     *   httpClient?: HttpClientInterface
     * } $options
     */
    public function __construct(string $apiKey, array $options = [])
    {
        $this->transport = new Transport($apiKey, $options);
    }

    /**
     * @param array{name: string} $params Letters, numbers, underscores and hyphens only
     *
     * @return array<string, mixed>
     */
    public function createSession(array $params): array
    {
        Validator::assertNonEmpty($params['name'] ?? null, 'name');

        return $this->transport->post('/v1/sessions', ['name' => trim($params['name'])]);
    }

    /** @return array<string, mixed> The session is connected when `status` is `ready` */
    public function getSession(string $sessionId): array
    {
        Validator::assertNonEmpty($sessionId, 'sessionId');

        return $this->transport->get(Transport::sessionPath($sessionId));
    }

    /**
     * Create a page where someone else can scan the QR code. Replaces the previous link.
     *
     * @param array{expiresInMinutes?: int} $params 5 to 1440 minutes. Defaults to 30
     *
     * @return array<string, mixed> `url` and `expiresAt`
     */
    public function createConnectLink(string $sessionId, array $params = []): array
    {
        Validator::assertNonEmpty($sessionId, 'sessionId');

        return $this->transport->post(
            Transport::sessionPath($sessionId) . '/connect-link',
            $params,
        );
    }

    /**
     * Register a webhook. Its `secret` is only returned here, so store it.
     *
     * @param array{
     *   url: string,
     *   label?: string,
     *   secret?: string,
     *   events?: list<string>
     * } $params `events` defaults to `['message.received']`
     *
     * @return array<string, mixed>
     */
    public function createWebhook(string $sessionId, array $params): array
    {
        Validator::assertNonEmpty($sessionId, 'sessionId');
        Validator::assertNonEmpty($params['url'] ?? null, 'url');

        return $this->transport->post(
            Transport::sessionPath($sessionId) . '/webhooks',
            $params,
        );
    }

    /**
     * List a session's webhooks, without their secrets.
     *
     * @return list<array<string, mixed>>
     */
    public function listWebhooks(string $sessionId): array
    {
        Validator::assertNonEmpty($sessionId, 'sessionId');

        return $this->transport->get(Transport::sessionPath($sessionId) . '/webhooks');
    }

    public function deleteWebhook(string $sessionId, string $webhookId): void
    {
        Validator::assertNonEmpty($sessionId, 'sessionId');
        Validator::assertNonEmpty($webhookId, 'webhookId');

        $this->transport->delete(
            Transport::sessionPath($sessionId) . '/webhooks/' . rawurlencode(trim($webhookId)),
        );
    }
}
