# waland (Go)

Official Go SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **Go 1.22+**.

## Install

```bash
go get github.com/graphland-dev/waland-sdks/packages/go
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

```go
package main

import (
    "context"
    "fmt"
    "log"
    "os"

    waland "github.com/graphland-dev/waland-sdks/packages/go"
)

func main() {
    client, err := waland.NewClient(
        os.Getenv("WALAND_API_KEY"),
        os.Getenv("WALAND_SESSION_ID"),
        nil,
    )
    if err != nil {
        log.Fatal(err)
    }

    result, err := client.SendMessage(context.Background(), waland.SendMessageParams{
        ChatID: "8801712345678",
        Text:   "Hello from Waland",
    })
    if err != nil {
        log.Fatal(err)
    }

    fmt.Println(result.Status, result.MessageID)
}
```

## Constructor

```go
waland.NewClient(apiKey, sessionID, options)
```

| Argument | Description |
|----------|-------------|
| `apiKey` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `sessionID` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `options.BaseURL` | API base URL (default: `https://api.waland.dev`) |
| `options.Timeout` | Request timeout (default: `30s`) |

## `SendMessage(ctx, params)`

| Field | Required | Description |
|-------|----------|-------------|
| `ChatID` | Yes | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `Text` | No* | Message body or media caption |
| `MediaURL` | No* | Public HTTPS URL of media to send |
| `MediaFilename` | No | Filename override for downloaded media |
| `Location` | No* | `*MessageLocation` |
| `Contact` | No* | `*MessageContact` |
| `Poll` | No* | `*MessagePoll` with 2 to 12 options |
| `ReplyTo` | No | Quote an earlier message: `MessageID` from a send result, or `message.id` from a `message.received` webhook |
| `IdempotencyKey` | No | Unique ID for this message, so that a retry can't send it twice |

\* Provide exactly one of: `Text` and/or `MediaURL`, `Location`, `Contact`, or `Poll`.

The result includes `Type`, `Status`, `MessageID`, `DeliveredAt` and `ReadAt`.

### Examples

```go
client.SendMessage(ctx, waland.SendMessageParams{
    ChatID:   "8801712345678",
    Location: &waland.MessageLocation{Latitude: 23.7806, Longitude: 90.4193, Name: "Gulshan branch"},
})

client.SendMessage(ctx, waland.SendMessageParams{
    ChatID:  "8801712345678",
    Contact: &waland.MessageContact{Name: "Support desk", Phone: "+8801812345678"},
})

poll, err := client.SendMessage(ctx, waland.SendMessageParams{
    ChatID: "8801712345678",
    Poll: &waland.MessagePoll{
        Question: "When should we deliver?",
        Options:  []string{"Morning", "Evening"},
    },
})

if err == nil && poll.MessageID != nil {
    client.SendMessage(ctx, waland.SendMessageParams{
        ChatID:  "8801712345678",
        Text:    "Please answer by 5 pm",
        ReplyTo: *poll.MessageID,
    })
}
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```go
client.SendMessage(ctx, waland.SendMessageParams{
    ChatID:         "8801712345678",
    Text:           "Your order has shipped",
    IdempotencyKey: "order-42-shipped",
})
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `SendOTP(ctx, params)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```go
result, err := client.SendOTP(ctx, waland.SendOTPParams{
    ChatID:          "8801712345678",
    OTP:             "482913",
    BrandIdentifier: "Acme",
    Lang:            waland.OTPLangEN, // or OTPLangBN
})
if err != nil {
    log.Fatal(err)
}
fmt.Println(result.Status)
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `TemplateIndex` (from 0) to always use the same one. `IdempotencyKey` works as in [safe retries](#safe-retries). The result is the same as for `SendMessage`, plus `TemplateIndex` and `Lang`.

## `CheckNumber(ctx, params)`

Checks whether a phone number has a WhatsApp account.

| Field | Required | Description |
|-------|----------|-------------|
| `Number` | Yes | Phone number, such as `01712345678` or `+8801712345678`. Groups are not supported. |

```go
result, err := client.CheckNumber(ctx, waland.CheckNumberParams{
    Number: "8801712345678",
})
if err != nil {
    log.Fatal(err)
}
if result.Exists != nil && *result.Exists {
    fmt.Println("On WhatsApp")
}
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```go
started, err := client.StartReverseOTP(ctx, waland.StartReverseOTPParams{
    BrandIdentifier: "Acme",
    Lang:            waland.OTPLangEN, // or OTPLangBN
    ExpectedPhone:   "8801712345678",
    Reference:       "login-829",
})
if err != nil {
    log.Fatal(err)
}
fmt.Println(started.WaLink)

// Later, after the user sent the message:
otp, err := client.GetReverseOTP(ctx, started.ID)
if err == nil && otp.Status == waland.ReverseOTPStatusVerified {
    fmt.Println(*otp.Phone)
}
```

`ExpectedPhone` is the number to confirm, and only that number can verify; `Reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`Manager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```go
manager, err := waland.NewManager(os.Getenv("WALAND_API_KEY"), nil)
if err != nil {
    log.Fatal(err)
}

session, err := manager.CreateSession(ctx, waland.CreateSessionParams{Name: "client-a"})
if err != nil {
    log.Fatal(err)
}

link, err := manager.CreateConnectLink(ctx, session.ID, waland.CreateConnectLinkParams{ExpiresInMinutes: 60})
if err != nil {
    log.Fatal(err)
}
fmt.Println(link.URL) // send this to your client

webhook, err := manager.CreateWebhook(ctx, session.ID, waland.CreateWebhookParams{
    URL:    "https://example.com/webhooks/waland",
    Events: []waland.WebhookEvent{waland.WebhookEventMessageReceived, waland.WebhookEventSessionConnected},
})
if err != nil {
    log.Fatal(err)
}
fmt.Println(webhook.Secret)

session, err = manager.GetSession(ctx, session.ID)
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```go
webhooks, err := manager.ListWebhooks(ctx, session.ID)
if err != nil {
    log.Fatal(err)
}
err = manager.DeleteWebhook(ctx, session.ID, webhooks[0].ID)
```

To send from the new session, use `waland.NewClient(apiKey, session.ID, nil)` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```go
http.HandleFunc("/webhooks/waland", func(w http.ResponseWriter, r *http.Request) {
    body, err := io.ReadAll(r.Body)
    if err != nil {
        w.WriteHeader(http.StatusBadRequest)
        return
    }
    if !waland.VerifyWebhookSignature(body, r.Header.Get("X-Waland-Signature"), os.Getenv("WALAND_WEBHOOK_SECRET")) {
        w.WriteHeader(http.StatusUnauthorized)
        return
    }

    fmt.Println(string(body))
})
```

It returns `false` if the secret is empty.

## Errors

- `*waland.ValidationError` — invalid arguments before the request is sent
- `*waland.APIError` — API returned a non-success status (`StatusCode`, `Message`, `Body`)

## Multiple sessions

Use one client per session (same API key is fine):

```go
support, _ := waland.NewClient(apiKey, supportSessionID, nil)
alerts, _ := waland.NewClient(apiKey, alertsSessionID, nil)
```
