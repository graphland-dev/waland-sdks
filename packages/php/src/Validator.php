<?php

declare(strict_types=1);

namespace Waland;

/** @internal */
final class Validator
{
    public static function assertNonEmpty(mixed $value, string $field): void
    {
        if (!is_string($value) || trim($value) === '') {
            throw new WalandValidationException("{$field} is required");
        }
    }

    /** @param array<string, mixed> $params */
    public static function validateSendMessage(array $params): void
    {
        self::assertNonEmpty($params['chatId'] ?? null, 'chatId');

        $mediaUrl = trim((string) ($params['mediaUrl'] ?? ''));
        $hasText = trim((string) ($params['text'] ?? '')) !== '';

        $kinds = array_filter([
            $hasText || $mediaUrl !== '',
            !empty($params['location']),
            !empty($params['contact']),
            !empty($params['poll']),
        ]);
        if (count($kinds) !== 1) {
            throw new WalandValidationException(
                'Provide exactly one of: text and/or mediaUrl, location, contact, or poll',
            );
        }

        if ($mediaUrl !== '' && !preg_match('#^https?://[^/\s]+#i', $mediaUrl)) {
            throw new WalandValidationException('mediaUrl must be a valid http or https URL');
        }

        foreach (['mediaFilename', 'idempotencyKey'] as $field) {
            if (isset($params[$field]) && trim((string) $params[$field]) === '') {
                throw new WalandValidationException("{$field} cannot be empty");
            }
        }
    }
}
