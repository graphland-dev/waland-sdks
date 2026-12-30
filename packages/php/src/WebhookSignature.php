<?php

declare(strict_types=1);

namespace Waland;

final class WebhookSignature
{
    /**
     * Check that a webhook delivery came from Waland.
     *
     * @param string $rawBody The body exactly as received, e.g. `file_get_contents('php://input')`
     * @param string|null $signature The `X-Waland-Signature` header
     * @param string $secret The webhook's signing secret
     *
     * @return bool False when the signature is missing or wrong. Answer with a 401
     */
    public static function verify(
        string $rawBody,
        ?string $signature,
        #[\SensitiveParameter] string $secret,
    ): bool {
        // Anyone can sign with an empty secret.
        Validator::assertNonEmpty($secret, 'secret');

        return hash_equals('sha256=' . hash_hmac('sha256', $rawBody, $secret), $signature ?? '');
    }
}
