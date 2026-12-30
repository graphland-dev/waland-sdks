# waland (Java)

Official Java SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **Java 17+**. Works from Kotlin too. Its only dependency is Gson.

## Install

Gradle:

```kotlin
implementation("dev.waland:waland:0.4.0")
```

Maven:

```xml
<dependency>
  <groupId>dev.waland</groupId>
  <artifactId>waland</artifactId>
  <version>0.4.0</version>
</dependency>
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

```java
import dev.waland.SendMessageParams;
import dev.waland.SendMessageResult;
import dev.waland.WalandClient;

WalandClient client =
    new WalandClient(System.getenv("WALAND_API_KEY"), System.getenv("WALAND_SESSION_ID"));

SendMessageResult result =
    client.sendMessage(
        SendMessageParams.to("8801712345678").text("Hello from Waland").build());

System.out.println(result.status() + " " + result.messageId());
```

Create one client and reuse it: it is safe to share between threads. Every call waits for the answer.

## Constructor

```java
new WalandClient(apiKey, sessionId)
new WalandClient(apiKey, sessionId, new WalandClientOptions().withTimeout(Duration.ofSeconds(10)))
```

| Setting | Description |
|----------|-------------|
| `apiKey` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `sessionId` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `withBaseUrl` | API base URL (default: `https://api.waland.dev`) |
| `withTimeout` | Request timeout as a `Duration` (default: 30 seconds) |
| `withHttpClient` | Your own `java.net.http.HttpClient`, for example for a proxy |

## `sendMessage(message)`

| Field | Required | Description |
| ----- | -------- | ----------- |
| `to(chatId)` | Yes | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `text` | No* | Message body or media caption |
| `mediaUrl` | No* | Public HTTPS URL of media to send |
| `mediaFilename` | No | Filename override for downloaded media |
| `location` | No* | `MessageLocation`: `latitude`, `longitude`, and optionally `name`, `address` |
| `contact` | No* | `MessageContact`: `name`, `phone`, and optionally `organization` |
| `poll` | No* | `MessagePoll`: `question`, `options` (2 to 12), and optionally `allowMultipleAnswers` |
| `replyTo` | No | Quote an earlier message: `messageId` from a send result, or `message.id` from a `message.received` webhook |
| `idempotencyKey` | No | Unique ID for this message, so that a retry can't send it twice |

\* Provide exactly one of: `text` and/or `mediaUrl`, `location`, `contact`, or `poll`.

The result includes `type`, `status`, `messageId`, `deliveredAt` and `readAt`. Values the API leaves empty are `null`.

### Examples

```java
client.sendMessage(
    SendMessageParams.to("8801712345678")
        .text("Check this out")
        .mediaUrl("https://example.com/photo.jpg")
        .mediaFilename("photo.jpg")
        .build());

client.sendMessage(
    SendMessageParams.to("8801712345678")
        .location(new MessageLocation(23.7806, 90.4193, "Gulshan branch", null))
        .build());

client.sendMessage(
    SendMessageParams.to("8801712345678")
        .contact(new MessageContact("Support desk", "+8801812345678"))
        .build());

SendMessageResult poll =
    client.sendMessage(
        SendMessageParams.to("8801712345678")
            .poll(new MessagePoll("When should we deliver?", List.of("Morning", "Evening")))
            .build());

if (poll.messageId() != null) {
  client.sendMessage(
      SendMessageParams.to("8801712345678")
          .text("Please answer by 5 pm")
          .replyTo(poll.messageId())
          .build());
}
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```java
client.sendMessage(
    SendMessageParams.to("8801712345678")
        .text("Your order has shipped")
        .idempotencyKey("order-42-shipped")
        .build());
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `sendOtp(otp)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```java
SendOtpResult sent =
    client.sendOtp(
        new SendOtpParams(
            "8801712345678", // chatId
            "482913", // otp
            "Acme", // brand name shown to the user
            OtpLang.EN)); // or OtpLang.BN
System.out.println(sent.status());
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `templateIndex` (from 0) to always use the same one. `idempotencyKey` works as in [safe retries](#safe-retries). Both are extra arguments of `SendOtpParams`, and either can be `null`. The result is the same as for `sendMessage`, plus `templateIndex` and `lang`.

## `checkNumber(number)`

Checks whether a phone number has a WhatsApp account. Takes a phone number, such as `01712345678` or `+8801712345678`. Groups are not supported.

```java
CheckNumberResult check = client.checkNumber("8801712345678");
System.out.println(check.exists() + " " + check.jid());
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```java
StartReverseOtpResult started =
    client.startReverseOtp(
        new StartReverseOtpParams(
            "Acme", // brand name shown to the user
            OtpLang.EN, // or OtpLang.BN
            "8801712345678", // expectedPhone
            "login-829")); // reference
System.out.println(started.waLink());

// Later, after the user sent the message:
ReverseOtp otp = client.getReverseOtp(started.id());
if (otp.status().equals("verified")) {
  System.out.println(otp.phone());
}
```

`expectedPhone` is the number to confirm, and only that number can verify; `reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```java
WalandManager manager = new WalandManager(System.getenv("WALAND_API_KEY"));

Session session = manager.createSession("client-a");
ConnectLink link = manager.createConnectLink(session.id(), 60);
System.out.println(link.url()); // send this to your client

Webhook webhook =
    manager.createWebhook(
        session.id(),
        new CreateWebhookParams(
            "https://example.com/webhooks/waland",
            List.of(WebhookEvent.MESSAGE_RECEIVED, WebhookEvent.SESSION_CONNECTED)));
System.out.println(webhook.secret());

String status = manager.getSession(session.id()).status();
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```java
List<Webhook> webhooks = manager.listWebhooks(session.id());
manager.deleteWebhook(session.id(), webhooks.get(0).id());
```

To send from the new session, use `new WalandClient(apiKey, session.id())` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```java
// Spring Boot
@PostMapping("/webhooks/waland")
ResponseEntity<Void> walandWebhook(
    @RequestBody byte[] body,
    @RequestHeader(name = "X-Waland-Signature", required = false) String signature) {
  if (!WebhookSignature.verify(body, signature, System.getenv("WALAND_WEBHOOK_SECRET"))) {
    return ResponseEntity.status(401).build();
  }

  System.out.println(new String(body, StandardCharsets.UTF_8));
  return ResponseEntity.ok().build();
}
```

## Errors

- `WalandValidationException`: an argument is wrong, and nothing was sent
- `WalandException`: the API returned an error, or did not answer in time (`408`). It has `statusCode()`, `getMessage()`, `error()` and `body()`
- `java.io.UncheckedIOException`: the API can't be reached

```java
try {
  client.sendMessage(SendMessageParams.to("8801712345678").text("Hi").build());
} catch (WalandException exception) {
  System.out.println(exception.statusCode() + ": " + exception.getMessage());
}
```

## Multiple sessions

Use one client per session (same API key is fine):

```java
WalandClient support = new WalandClient(apiKey, supportSessionId);
WalandClient alerts = new WalandClient(apiKey, alertsSessionId);
```

## Development

```bash
mvn test
```
