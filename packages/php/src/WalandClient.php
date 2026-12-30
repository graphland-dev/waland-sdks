<?php

declare(strict_types=1);

namespace Waland;

/** Sends messages and verifies phone numbers from one connected WhatsApp account. */
final class WalandClient
{
    public const DEFAULT_BASE_URL = Transport::DEFAULT_BASE_URL;

    private readonly string $sessionPath;

    private readonly Transport $transport;

    /**
     * @param array{
     *   baseUrl?: string,
     *   timeoutSeconds?: int,
     *   httpClient?: HttpClientInterface
     * } $options
     */
    public function __construct(string $apiKey, string $sessionId, array $options = [])
    {
        $this->transport = new Transport($apiKey, $options);

        Validator::assertNonEmpty($sessionId, 'sessionId');
        $this->sessionPath = Transport::sessionPath($sessionId);
    }

    /**
     * Provide exactly one of: text and/or mediaUrl, location, contact, or poll.
     *
     * @param array{
     *   chatId: string,
     *   text?: string|null,
     *   mediaUrl?: string|null,
     *   mediaFilename?: string|null,
     *   location?: array{latitude: float, longitude: float, name?: string, address?: string}|null,
     *   contact?: array{name: string, phone: string, organization?: string}|null,
     *   poll?: array{question: string, options: list<string>, allowMultipleAnswers?: bool}|null,
     *   replyTo?: string|null,
     *   idempotencyKey?: string|null
     * } $params
     *
     * @return array<string, mixed>
     */
    public function sendMessage(array $params): array
    {
        Validator::validateSendMessage($params);

        $body = [];
        foreach (['chatId', 'text', 'mediaUrl', 'mediaFilename', 'replyTo'] as $field) {
            $value = trim((string) ($params[$field] ?? ''));
            if ($value !== '') {
                $body[$field] = $value;
            }
        }
        foreach (['location', 'contact', 'poll'] as $field) {
            if (!empty($params[$field])) {
                $body[$field] = $params[$field];
            }
        }

        $headers = isset($params['idempotencyKey'])
            ? ['Idempotency-Key' => trim($params['idempotencyKey'])]
            : [];

        return $this->transport->post($this->sessionPath . '/send', $body, $headers);
    }

    /**
     * Send a one-time code that you generated, in a ready-made message.
     *
     * @param array{
     *   chatId: string,
     *   otp: string,
     *   brandIdentifier: string,
     *   lang: 'bn'|'en',
     *   templateIndex?: int|null,
     *   idempotencyKey?: string|null
     * } $params `otp` is 4 to 8 digits. `templateIndex` always uses that message template
     *   (from 0); it is random when omitted
     *
     * @return array<string, mixed> The same as `sendMessage`, with `templateIndex` and `lang`
     */
    public function sendOtp(array $params): array
    {
        $body = [];
        foreach (['chatId', 'otp', 'brandIdentifier', 'lang'] as $field) {
            Validator::assertNonEmpty($params[$field] ?? null, $field);
            $body[$field] = trim($params[$field]);
        }
        if (isset($params['templateIndex'])) {
            $body['templateIndex'] = $params['templateIndex'];
        }

        $headers = [];
        if (isset($params['idempotencyKey'])) {
            Validator::assertNonEmpty($params['idempotencyKey'], 'idempotencyKey');
            $headers['Idempotency-Key'] = trim($params['idempotencyKey']);
        }

        return $this->transport->post($this->sessionPath . '/send-otp', $body, $headers);
    }

    /**
     * Check whether a phone number has a WhatsApp account.
     *
     * @param array{number: string}|string $params
     *
     * @return array<string, mixed> `exists` and `jid`
     */
    public function checkNumber(array|string $params): array
    {
        $number = is_string($params) ? $params : ($params['number'] ?? null);
        Validator::assertNonEmpty($number, 'number');

        return $this->transport->post(
            $this->sessionPath . '/check-whatsapp-number',
            ['phone' => trim($number)],
        );
    }

    /**
     * Start a verification that the user completes by sending you a WhatsApp message.
     *
     * @param array{
     *   brandIdentifier: string,
     *   lang: 'bn'|'en',
     *   expectedPhone: string,
     *   reference?: string
     * } $params
     *
     * @return array<string, mixed> `id`, `status`, `waLink`, `expiresAt` and `reference`
     */
    public function startReverseOtp(array $params): array
    {
        foreach (['brandIdentifier', 'lang', 'expectedPhone'] as $field) {
            Validator::assertNonEmpty($params[$field] ?? null, $field);
        }

        return $this->transport->post($this->sessionPath . '/reverse-otp', $params);
    }

    /**
     * Get a verification's status. The API allows one check every 2 seconds.
     *
     * @return array<string, mixed> `status`, `failureReason`, `phone` and more
     */
    public function getReverseOtp(string $id): array
    {
        Validator::assertNonEmpty($id, 'id');

        return $this->transport->get(
            $this->sessionPath . '/reverse-otp/' . rawurlencode(trim($id)),
        );
    }
}
