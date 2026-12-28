<?php

declare(strict_types=1);

namespace Waland;

final class CurlHttpClient implements HttpClientInterface
{
    public function request(
        string $method,
        string $url,
        array $headers,
        ?string $body,
        int $timeoutSeconds,
    ): HttpResponse {
        $ch = curl_init($url);
        if ($ch === false) {
            throw new WalandException([
                'statusCode' => 500,
                'message' => 'Failed to initialize HTTP client',
                'error' => 'Internal Error',
            ]);
        }

        $headerLines = [];
        foreach ($headers as $name => $value) {
            $headerLines[] = "{$name}: {$value}";
        }

        $options = [
            CURLOPT_CUSTOMREQUEST => $method,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_HTTPHEADER => $headerLines,
            CURLOPT_TIMEOUT => $timeoutSeconds,
        ];
        if ($body !== null) {
            $options[CURLOPT_POSTFIELDS] = $body;
        }
        curl_setopt_array($ch, $options);

        $responseBody = curl_exec($ch);

        if ($responseBody === false) {
            if (curl_errno($ch) === CURLE_OPERATION_TIMEDOUT) {
                throw new WalandException([
                    'statusCode' => 408,
                    'message' => "Request timed out after {$timeoutSeconds}s",
                    'error' => 'Request Timeout',
                ]);
            }

            throw new WalandException([
                'statusCode' => 500,
                'message' => curl_error($ch) ?: 'Request failed',
                'error' => 'Internal Error',
            ]);
        }

        return new HttpResponse(
            (int) curl_getinfo($ch, CURLINFO_RESPONSE_CODE),
            (string) $responseBody,
        );
    }
}
