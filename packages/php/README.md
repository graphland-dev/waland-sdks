# waland (PHP)

Official PHP SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **PHP 8.1+** with `ext-curl` and `ext-json`.

## Install

```bash
composer require waland/waland
```

## API key and session ID

Open the [Waland merchant console](https://console.waland.dev/merchant) and set up both credentials:

### API key

Create or copy your organization **API key** (starts with `waland_`) from the console.

### Session ID

1. In the console, go to the **WhatsApp accounts** page.
2. Connect your WhatsApp account by scanning the **QR code** with the WhatsApp app on your phone.
3. After the account is connected, copy the **session ID** for that account.

Keep your API key and session ID secret. Use environment variables in production.

## Quick start

```php
<?php

require 'vendor/autoload.php';

use Waland\WalandClient;

$client = new WalandClient(
    getenv('WALAND_API_KEY'),
    getenv('WALAND_SESSION_ID'),
);

$result = $client->sendMessage([
    'chatId' => '8801712345678',
    'text' => 'Hello from Waland',
]);

echo $result['status'], ' ', $result['messageId'];
```

## Constructor

```php
new WalandClient($apiKey, $sessionId, $options = [])
```

| Argument | Description |
|----------|-------------|
| `$apiKey` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `$sessionId` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `$options['baseUrl']` | API base URL (default: `https://api.waland.dev`) |
| `$options['timeoutSeconds']` | Request timeout in seconds (default: `30`) |

## `sendMessage($params)`

| Field            | Required | Description |
| ---------------- | -------- | ----------- |
| `chatId`         | Yes      | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `text`           | No*      | Message body or media caption |
| `mediaUrl`       | No*      | Public HTTPS URL of media to send |
| `mediaFilename`  | No       | Filename override for downloaded media |
| `location`       | No*      | `latitude`, `longitude`, and optionally `name`, `address` |
| `contact`        | No*      | `name`, `phone`, and optionally `organization` |
| `poll`           | No*      | `question`, `options` (2 to 12), and optionally `allowMultipleAnswers` |
| `replyTo`        | No       | Quote an earlier message: `messageId` from a send result, or `message.id` from a `message.received` webhook |
| `idempotencyKey` | No       | Unique ID for this message, so that a retry can't send it twice |


\* Provide exactly one of: `text` and/or `mediaUrl`, `location`, `contact`, or `poll`.

The result includes `type`, `status`, `messageId`, `deliveredAt` and `readAt`.

### Examples

```php
$client->sendMessage([
    'chatId' => '8801712345678',
    'text' => 'Check this out',
    'mediaUrl' => 'https://example.com/photo.jpg',
    'mediaFilename' => 'photo.jpg',
]);

$client->sendMessage([
    'chatId' => '8801712345678',
    'location' => ['latitude' => 23.7806, 'longitude' => 90.4193, 'name' => 'Gulshan branch'],
]);

$client->sendMessage([
    'chatId' => '8801712345678',
    'contact' => ['name' => 'Support desk', 'phone' => '+8801812345678'],
]);

$poll = $client->sendMessage([
    'chatId' => '8801712345678',
    'poll' => ['question' => 'When should we deliver?', 'options' => ['Morning', 'Evening']],
]);

if ($poll['messageId']) {
    $client->sendMessage([
        'chatId' => '8801712345678',
        'text' => 'Please answer by 5 pm',
        'replyTo' => $poll['messageId'],
    ]);
}
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```php
$client->sendMessage([
    'chatId' => '8801712345678',
    'text' => 'Your order has shipped',
    'idempotencyKey' => 'order-42-shipped',
]);
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `sendOtp($params)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```php
$result = $client->sendOtp([
    'chatId' => '8801712345678',
    'otp' => '482913',
    'brandIdentifier' => 'Acme',
    'lang' => 'en', // or 'bn'
]);
echo $result['status'];
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `templateIndex` (from 0) to always use the same one. `idempotencyKey` works as in [safe retries](#safe-retries). The result is the same as for `sendMessage`, plus `templateIndex` and `lang`.

## `checkNumber($number)`

Checks whether a phone number has a WhatsApp account. Takes a phone number, such as `01712345678` or `+8801712345678`. Groups are not supported.

```php
$result = $client->checkNumber('8801712345678');
var_dump($result['exists'], $result['jid']);
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```php
$started = $client->startReverseOtp([
    'brandIdentifier' => 'Acme',
    'lang' => 'en', // or 'bn'
    'expectedPhone' => '8801712345678',
    'reference' => 'login-829',
]);
echo $started['waLink'];

// Later, after the user sent the message:
$otp = $client->getReverseOtp($started['id']);
if ($otp['status'] === 'verified') {
    echo $otp['phone'];
}
```

`expectedPhone` is the number to confirm, and only that number can verify; `reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```php
use Waland\WalandManager;

$manager = new WalandManager(getenv('WALAND_API_KEY'));

$session = $manager->createSession(['name' => 'client-a']);
$link = $manager->createConnectLink($session['id'], ['expiresInMinutes' => 60]);
echo $link['url']; // send this to your client

$webhook = $manager->createWebhook($session['id'], [
    'url' => 'https://example.com/webhooks/waland',
    'events' => ['message.received', 'session.connected'],
]);
echo $webhook['secret'];

$status = $manager->getSession($session['id'])['status'];
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```php
$webhooks = $manager->listWebhooks($session['id']);
$manager->deleteWebhook($session['id'], $webhooks[0]['id']);
```

To send from the new session, use `new WalandClient($apiKey, $session['id'])` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```php
use Waland\WebhookSignature;

$body = file_get_contents('php://input');
$isValid = WebhookSignature::verify(
    $body,
    $_SERVER['HTTP_X_WALAND_SIGNATURE'] ?? null,
    getenv('WALAND_WEBHOOK_SECRET'),
);
if (!$isValid) {
    http_response_code(401);
    exit;
}

$event = json_decode($body, true);
```

## Errors

- `Waland\WalandValidationException` — invalid arguments before the request is sent
- `Waland\WalandException` — API returned a non-success status (`statusCode`, `getMessage()`, `body`)

```php
use Waland\WalandException;

try {
    $client->sendMessage(['chatId' => '...', 'text' => 'Hi']);
} catch (WalandException $e) {
    echo $e->statusCode, ': ', $e->getMessage();
}
```

## Multiple sessions

Use one client per session (same API key is fine):

```php
$support = new WalandClient($apiKey, $supportSessionId);
$alerts = new WalandClient($apiKey, $alertsSessionId);
```

## Development

```bash
composer install
composer test
```
