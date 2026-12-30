<?php

declare(strict_types=1);

namespace Waland;

/**
 * Shared by WalandClient and WalandManager.
 *
 * @internal
 */
final class Transport
{
    /** Must match node/package.json. `sdks:release` checks it. */
    public const VERSION = '0.4.0';

    public const DEFAULT_BASE_URL = 'https://api.waland.dev';

    private readonly string $apiKey;

    private readonly string $baseUrl;

    private readonly int $timeoutSeconds;

    private readonly HttpClientInterface $http;

    /**
     * @param array{
     *   baseUrl?: string,
     *   timeoutSeconds?: int,
     *   httpClient?: HttpClientInterface
     * } $options
     */
    public function __construct(string $apiKey, array $options)
    {
        Validator::assertNonEmpty($apiKey, 'apiKey');

        $this->apiKey = trim($apiKey);
        $this->baseUrl = rtrim($options['baseUrl'] ?? self::DEFAULT_BASE_URL, '/');
        $this->timeoutSeconds = $options['timeoutSeconds'] ?? 30;
        $this->http = $options['httpClient'] ?? new CurlHttpClient();
    }

    /** The prefix of every endpoint that belongs to a session. */
    public static function sessionPath(string $sessionId): string
    {
        return '/v1/sessions/' . rawurlencode(trim($sessionId));
    }

    /** @return array<string, mixed> */
    public function get(string $path): array
    {
        return $this->send('GET', $path, null, []);
    }

    /**
     * @param array<string, mixed> $body
     * @param array<string, string> $headers
     *
     * @return array<string, mixed>
     */
    public function post(string $path, array $body, array $headers = []): array
    {
        // The cast sends {} instead of [] when there is nothing to send.
        $json = json_encode((object) $body, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION);

        return $this->send('POST', $path, $json, $headers + ['Content-Type' => 'application/json']);
    }

    public function delete(string $path): void
    {
        $this->send('DELETE', $path, null, []);
    }

    /**
     * @param array<string, string> $headers
     *
     * @return array<string, mixed>
     */
    private function send(string $method, string $path, ?string $body, array $headers): array
    {
        $response = $this->http->request(
            $method,
            $this->baseUrl . $path,
            [
                'Authorization' => 'Bearer ' . $this->apiKey,
                'Accept' => 'application/json',
                'User-Agent' => 'waland-php/' . self::VERSION,
            ] + $headers,
            $body,
            $this->timeoutSeconds,
        );

        $status = $response->statusCode;
        $payload = $response->body === '' ? [] : json_decode($response->body, true);

        if ($status >= 200 && $status < 300 && is_array($payload)) {
            return $payload;
        }

        $message = is_array($payload) ? ($payload['message'] ?? null) : $response->body;
        $error = is_array($payload) ? ($payload['error'] ?? null) : null;

        throw new WalandException([
            'statusCode' => $status,
            'message' => is_string($message) || is_array($message)
                ? $message
                : "Request failed with status {$status}",
            'error' => is_string($error) ? $error : 'Error',
        ]);
    }
}
