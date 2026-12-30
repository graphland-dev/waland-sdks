<?php

declare(strict_types=1);

namespace Waland\Tests;

use PHPUnit\Framework\TestCase;
use Waland\WalandManager;
use Waland\WalandValidationException;

final class WalandManagerTest extends TestCase
{
    public function testSetsUpASession(): void
    {
        $http = new FakeHttpClient();
        $manager = new WalandManager('waland_test_key', ['httpClient' => $http]);

        $manager->createSession(['name' => ' client-a ']);
        $manager->getSession('session 1');
        $manager->createConnectLink('s1');
        $manager->createConnectLink('s1', ['expiresInMinutes' => 60]);
        $manager->createWebhook('s1', ['url' => 'https://example.com', 'events' => ['message.sent']]);

        $sent = array_map(
            fn (array $r) => [$r['method'], substr($r['url'], strlen('https://api.waland.dev')), $r['body']],
            $http->requests,
        );
        $this->assertSame([
            ['POST', '/v1/sessions', '{"name":"client-a"}'],
            ['GET', '/v1/sessions/session%201', null],
            ['POST', '/v1/sessions/s1/connect-link', '{}'],
            ['POST', '/v1/sessions/s1/connect-link', '{"expiresInMinutes":60}'],
            ['POST', '/v1/sessions/s1/webhooks', '{"url":"https:\/\/example.com","events":["message.sent"]}'],
        ], $sent);
    }

    public function testListsAndDeletesWebhooks(): void
    {
        $http = new FakeHttpClient('[{"id":"w1"}]');
        $webhooks = (new WalandManager('k', ['httpClient' => $http]))->listWebhooks('s 1');
        $this->assertSame([['id' => 'w1']], $webhooks);
        $this->assertSame('GET', $http->requests[0]['method']);
        $this->assertSame('https://api.waland.dev/v1/sessions/s%201/webhooks', $http->requests[0]['url']);

        $http = new FakeHttpClient('', 204);
        $manager = new WalandManager('k', ['httpClient' => $http]);
        $manager->deleteWebhook('s1', 'w/1');
        $this->assertSame('DELETE', $http->requests[0]['method']);
        $this->assertSame('https://api.waland.dev/v1/sessions/s1/webhooks/w%2F1', $http->requests[0]['url']);

        $this->expectException(WalandValidationException::class);
        $manager->deleteWebhook('s1', ' ');
    }

    public function testRejectsAnEmptySessionId(): void
    {
        $this->expectException(WalandValidationException::class);
        (new WalandManager('waland_test_key'))->getSession(' ');
    }
}
