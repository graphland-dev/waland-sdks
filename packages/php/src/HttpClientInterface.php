<?php

declare(strict_types=1);

namespace Waland;

interface HttpClientInterface
{
    /**
     * @param array<string, string> $headers
     * @param string|null $body JSON, or null for a request without a body
     */
    public function request(
        string $method,
        string $url,
        array $headers,
        ?string $body,
        int $timeoutSeconds,
    ): HttpResponse;
}
