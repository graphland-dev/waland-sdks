<?php

declare(strict_types=1);

namespace Waland\Tests;

use Waland\HttpClientInterface;
use Waland\HttpResponse;

final class FakeHttpClient implements HttpClientInterface
{
    /** @var list<array{method: string, url: string, headers: array<string, string>, body: string|null}> */
    public array $requests = [];

    public function __construct(
        private readonly string $body = '{"id":"id-1"}',
        private readonly int $statusCode = 200,
    ) {
    }

    public function request(
        string $method,
        string $url,
        array $headers,
        ?string $body,
        int $timeoutSeconds,
    ): HttpResponse {
        $this->requests[] = compact('method', 'url', 'headers', 'body');

        return new HttpResponse($this->statusCode, $this->body);
    }
}
