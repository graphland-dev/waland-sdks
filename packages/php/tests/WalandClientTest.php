<?php

declare(strict_types=1);

namespace Waland\Tests;

use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;
use Waland\Transport;
use Waland\WalandClient;
use Waland\WalandException;
use Waland\WalandValidationException;

final class WalandClientTest extends TestCase
{
    private const SESSION_URL = 'https://api.waland.dev/v1/sessions/session-abc123';

    private const CHAT_ID = '01712345678';

    private FakeHttpClient $http;

    private function client(?FakeHttpClient $http = null): WalandClient
    {
        $this->http = $http ?? new FakeHttpClient();

        return new WalandClient('waland_test_key', 'session-abc123', ['httpClient' => $this->http]);
    }

    private function assertSent(string $method, string $path, ?string $body): void
    {
        $this->assertCount(1, $this->http->requests);
        $request = $this->http->requests[0];
        $this->assertSame($method, $request['method']);
        $this->assertSame(self::SESSION_URL . $path, $request['url']);
        $this->assertSame('Bearer waland_test_key', $request['headers']['Authorization']);
        $this->assertSame('waland-php/' . Transport::VERSION, $request['headers']['User-Agent']);
        if ($body === null) {
            $this->assertNull($request['body']);
        } else {
            $this->assertJsonStringEqualsJsonString($body, (string) $request['body']);
        }
    }

    public function testRequiresCredentials(): void
    {
        foreach ([['', 'session'], ['key', ' ']] as [$apiKey, $sessionId]) {
            try {
                new WalandClient($apiKey, $sessionId);
                $this->fail('Expected WalandValidationException');
            } catch (WalandValidationException $e) {
                $this->assertStringContainsString('is required', $e->getMessage());
            }
        }
    }

    /** @return array<string, array{array<string, mixed>, string}> */
    public static function messages(): array
    {
        return [
            'text' => [['text' => ' Hello '], '{"text":"Hello"}'],
            'media' => [
                ['mediaUrl' => 'https://example.com/a.jpg', 'mediaFilename' => 'a.jpg', 'text' => 'Hi'],
                '{"mediaUrl":"https://example.com/a.jpg","mediaFilename":"a.jpg","text":"Hi"}',
            ],
            'location' => [
                ['location' => ['latitude' => 23.5, 'longitude' => 90.4]],
                '{"location":{"latitude":23.5,"longitude":90.4}}',
            ],
            'contact' => [
                ['contact' => ['name' => 'Support', 'phone' => '+8801812345678']],
                '{"contact":{"name":"Support","phone":"+8801812345678"}}',
            ],
            'poll' => [
                ['poll' => ['question' => 'When?', 'options' => ['AM', 'PM']]],
                '{"poll":{"question":"When?","options":["AM","PM"]}}',
            ],
            'reply' => [['text' => 'Hi', 'replyTo' => 'msg-1'], '{"text":"Hi","replyTo":"msg-1"}'],
        ];
    }

    /** @param array<string, mixed> $params */
    #[DataProvider('messages')]
    public function testSendsEveryKindOfMessage(array $params, string $expected): void
    {
        $result = $this->client()->sendMessage(['chatId' => self::CHAT_ID] + $params);

        $this->assertSame('id-1', $result['id']);
        $this->assertSent('POST', '/send', (string) json_encode(
            ['chatId' => self::CHAT_ID] + json_decode($expected, true),
        ));
    }

    public function testSendsTheIdempotencyKeyAsAHeader(): void
    {
        $this->client()->sendMessage([
            'chatId' => self::CHAT_ID,
            'text' => 'Hi',
            'idempotencyKey' => 'order-42',
        ]);

        $this->assertSame('order-42', $this->http->requests[0]['headers']['Idempotency-Key']);
        $this->assertStringNotContainsString('order-42', (string) $this->http->requests[0]['body']);
    }

    /** @return array<string, array{array<string, mixed>}> */
    public static function invalidMessages(): array
    {
        return [
            'no chatId' => [['text' => 'Hi']],
            'no content' => [['chatId' => self::CHAT_ID]],
            'two kinds' => [[
                'chatId' => self::CHAT_ID,
                'text' => 'Hi',
                'contact' => ['name' => 'A', 'phone' => '1'],
            ]],
            'bad media URL' => [['chatId' => self::CHAT_ID, 'mediaUrl' => 'ftp://example.com/a']],
            'empty filename' => [['chatId' => self::CHAT_ID, 'text' => 'Hi', 'mediaFilename' => ' ']],
            'empty key' => [['chatId' => self::CHAT_ID, 'text' => 'Hi', 'idempotencyKey' => ' ']],
        ];
    }

    /** @param array<string, mixed> $params */
    #[DataProvider('invalidMessages')]
    public function testRejectsInvalidMessages(array $params): void
    {
        $this->expectException(WalandValidationException::class);
        $this->client()->sendMessage($params);
    }

    public function testChecksANumber(): void
    {
        $result = $this->client(new FakeHttpClient('{"exists":true}'))->checkNumber(self::CHAT_ID);
        $this->assertTrue($result['exists']);
        $this->assertSent('POST', '/check-whatsapp-number', '{"phone":"01712345678"}');

        $this->client()->checkNumber(['number' => self::CHAT_ID]);
        $this->assertSent('POST', '/check-whatsapp-number', '{"phone":"01712345678"}');

        $this->expectException(WalandValidationException::class);
        $this->client()->checkNumber([]);
    }

    public function testStartsAReverseOtp(): void
    {
        $params = ['brandIdentifier' => 'Acme', 'lang' => 'en', 'expectedPhone' => self::CHAT_ID];

        $this->client()->startReverseOtp($params);
        $this->assertSent('POST', '/reverse-otp', (string) json_encode($params));

        unset($params['expectedPhone']);
        $this->expectExceptionMessage('expectedPhone is required');
        $this->client()->startReverseOtp($params);
    }

    public function testGetsAReverseOtpWithoutABody(): void
    {
        $this->client()->getReverseOtp('otp 1');
        $this->assertSent('GET', '/reverse-otp/otp%201', null);
    }

    public function testThrowsApiErrors(): void
    {
        $cases = [
            ['{"statusCode":401,"message":"Bad key","error":"Unauthorized"}', 401, 'Bad key'],
            ['{"statusCode":400,"message":["a","b"]}', 400, 'a; b'],
            ['<html>Bad gateway</html>', 502, '<html>Bad gateway</html>'],
            ['', 500, 'Request failed with status 500'],
        ];

        foreach ($cases as [$body, $status, $message]) {
            try {
                $this->client(new FakeHttpClient($body, $status))->getReverseOtp('otp-1');
                $this->fail('Expected WalandException');
            } catch (WalandException $e) {
                $this->assertSame($status, $e->statusCode);
                $this->assertSame($message, $e->getMessage());
            }
        }
    }

    public function testSendsAnOtp(): void
    {
        $http = new FakeHttpClient();
        $client = new WalandClient('waland_test_key', 's1', ['httpClient' => $http]);
        $params = ['chatId' => '880', 'otp' => '048291', 'brandIdentifier' => 'Acme', 'lang' => 'en'];

        $client->sendOtp($params + ['templateIndex' => 0, 'idempotencyKey' => 'login-829']);

        $sent = $http->requests[0];
        $this->assertSame('https://api.waland.dev/v1/sessions/s1/send-otp', $sent['url']);
        $this->assertSame($params + ['templateIndex' => 0], json_decode($sent['body'], true));
        $this->assertSame('login-829', $sent['headers']['Idempotency-Key']);

        $this->expectException(WalandValidationException::class);
        $client->sendOtp(['otp' => ' '] + $params);
    }
}
