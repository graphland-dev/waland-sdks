<?php

declare(strict_types=1);

namespace Waland\Tests;

use PHPUnit\Framework\TestCase;
use Waland\WalandValidationException;
use Waland\WebhookSignature;

final class WebhookSignatureTest extends TestCase
{
    private const SECRET = 'whsec_0123456789abcdef';
    private const BODY = '{"event":"message.received","text":"হ্যালো"}';
    private const SIGNATURE = 'sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305';

    public function testAcceptsOnlyTheRightSignature(): void
    {
        $this->assertTrue(WebhookSignature::verify(self::BODY, self::SIGNATURE, self::SECRET));

        $this->assertFalse(WebhookSignature::verify(self::BODY . ' ', self::SIGNATURE, self::SECRET));
        $this->assertFalse(WebhookSignature::verify(self::BODY, self::SIGNATURE, 'another secret'));
        foreach ([null, '', 'sha256=', substr(self::SIGNATURE, 7), self::SIGNATURE . '0'] as $wrong) {
            $this->assertFalse(WebhookSignature::verify(self::BODY, $wrong, self::SECRET));
        }
    }

    public function testRejectsAnEmptySecret(): void
    {
        $this->expectException(WalandValidationException::class);
        WebhookSignature::verify(self::BODY, self::SIGNATURE, '');
    }
}
