# waland (.NET)

Official .NET SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **.NET 8 or later**. Works from C#, F# and VB. It has no dependencies.

## Install

```bash
dotnet add package Waland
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

```csharp
using Waland;

var client = new WalandClient(
    Environment.GetEnvironmentVariable("WALAND_API_KEY")!,
    Environment.GetEnvironmentVariable("WALAND_SESSION_ID")!);

var result = await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Text = "Hello from Waland",
});

Console.WriteLine($"{result.Status} {result.MessageId}");
```

Create one client and reuse it, for example as a singleton in ASP.NET Core. Every method also takes a `CancellationToken`.

## Constructor

```csharp
new WalandClient(apiKey, sessionId, options)
```

| Argument | Description |
|----------|-------------|
| `apiKey` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `sessionId` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `options.BaseUrl` | API base URL (default: `https://api.waland.dev`) |
| `options.Timeout` | Request timeout as a `TimeSpan` (default: 30 seconds) |
| `options.HttpClient` | Your own `HttpClient`, for example for a proxy. Turn off its automatic redirects |

## `SendMessageAsync(message)`

| Field | Required | Description |
| ----- | -------- | ----------- |
| `ChatId` | Yes | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `Text` | No* | Message body or media caption |
| `MediaUrl` | No* | Public HTTPS URL of media to send |
| `MediaFilename` | No | Filename override for downloaded media |
| `Location` | No* | `Latitude`, `Longitude`, and optionally `Name`, `Address` |
| `Contact` | No* | `Name`, `Phone`, and optionally `Organization` |
| `Poll` | No* | `Question`, `Options` (2 to 12), and optionally `AllowMultipleAnswers` |
| `ReplyTo` | No | Quote an earlier message: `MessageId` from a send result, or `message.id` from a `message.received` webhook |
| `IdempotencyKey` | No | Unique ID for this message, so that a retry can't send it twice |

\* Provide exactly one of: `Text` and/or `MediaUrl`, `Location`, `Contact`, or `Poll`.

The result includes `Type`, `Status`, `MessageId`, `DeliveredAt` and `ReadAt`.

### Examples

```csharp
await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Text = "Check this out",
    MediaUrl = "https://example.com/photo.jpg",
    MediaFilename = "photo.jpg",
});

await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Location = new() { Latitude = 23.7806, Longitude = 90.4193, Name = "Gulshan branch" },
});

await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Contact = new() { Name = "Support desk", Phone = "+8801812345678" },
});

var poll = await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Poll = new() { Question = "When should we deliver?", Options = ["Morning", "Evening"] },
});

if (poll.MessageId is not null)
{
    await client.SendMessageAsync(new()
    {
        ChatId = "8801712345678",
        Text = "Please answer by 5 pm",
        ReplyTo = poll.MessageId,
    });
}
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```csharp
await client.SendMessageAsync(new()
{
    ChatId = "8801712345678",
    Text = "Your order has shipped",
    IdempotencyKey = "order-42-shipped",
});
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `SendOtpAsync(otp)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```csharp
var sent = await client.SendOtpAsync(new()
{
    ChatId = "8801712345678",
    Otp = "482913",
    BrandIdentifier = "Acme",
    Lang = OtpLang.En, // or OtpLang.Bn
});
Console.WriteLine(sent.Status);
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `TemplateIndex` (from 0) to always use the same one. `IdempotencyKey` works as in [safe retries](#safe-retries). The result is the same as for `SendMessageAsync`, plus `TemplateIndex` and `Lang`.

## `CheckNumberAsync(number)`

Checks whether a phone number has a WhatsApp account. Takes a phone number, such as `01712345678` or `+8801712345678`. Groups are not supported.

```csharp
var check = await client.CheckNumberAsync("8801712345678");
Console.WriteLine($"{check.Exists} {check.Jid}");
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```csharp
var started = await client.StartReverseOtpAsync(new()
{
    BrandIdentifier = "Acme",
    Lang = OtpLang.En, // or OtpLang.Bn
    ExpectedPhone = "8801712345678",
    Reference = "login-829",
});
Console.WriteLine(started.WaLink);

// Later, after the user sent the message:
var otp = await client.GetReverseOtpAsync(started.Id);
if (otp.Status == "verified")
{
    Console.WriteLine(otp.Phone);
}
```

`ExpectedPhone` is the number to confirm, and only that number can verify; `Reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```csharp
var manager = new WalandManager(Environment.GetEnvironmentVariable("WALAND_API_KEY")!);

var session = await manager.CreateSessionAsync("client-a");
var link = await manager.CreateConnectLinkAsync(session.Id, expiresInMinutes: 60);
Console.WriteLine(link.Url); // send this to your client

var webhook = await manager.CreateWebhookAsync(session.Id, new()
{
    Url = "https://example.com/webhooks/waland",
    Events = [WebhookEvent.MessageReceived, WebhookEvent.SessionConnected],
});
Console.WriteLine(webhook.Secret);

var status = (await manager.GetSessionAsync(session.Id)).Status;
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```csharp
var webhooks = await manager.ListWebhooksAsync(session.Id);
await manager.DeleteWebhookAsync(session.Id, webhooks[0].Id);
```

To send from the new session, use `new WalandClient(apiKey, session.Id)` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```csharp
app.MapPost("/webhooks/waland", async (HttpRequest request) =>
{
    using var reader = new StreamReader(request.Body);
    var body = await reader.ReadToEndAsync();
    var isValid = WebhookSignature.Verify(
        body,
        request.Headers["X-Waland-Signature"],
        Environment.GetEnvironmentVariable("WALAND_WEBHOOK_SECRET")!);
    if (!isValid)
    {
        return Results.Unauthorized();
    }

    Console.WriteLine(body);
    return Results.Ok();
});
```

## Errors

- `WalandValidationException`: an argument is wrong, and nothing was sent
- `WalandException`: the API returned an error, or did not answer in time (`408`). It has `StatusCode`, `Message`, `Error` and `Body`
- `HttpRequestException`: the API can't be reached

```csharp
try
{
    await client.SendMessageAsync(new() { ChatId = "8801712345678", Text = "Hi" });
}
catch (WalandException exception)
{
    Console.WriteLine($"{exception.StatusCode}: {exception.Message}");
}
```

## Multiple sessions

Use one client per session (same API key is fine):

```csharp
var support = new WalandClient(apiKey, supportSessionId);
var alerts = new WalandClient(apiKey, alertsSessionId);
```

## Development

```bash
dotnet run --project tests   # needs the .NET 10 SDK
```
