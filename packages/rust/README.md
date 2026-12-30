# waland (Rust)

Official Rust SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

## Install

```bash
cargo add waland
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

```rust
use waland::{SendMessageParams, WalandClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WalandClient::new(
        std::env::var("WALAND_API_KEY")?,
        std::env::var("WALAND_SESSION_ID")?,
        None,
    )?;

    let result = client
        .send_message(SendMessageParams {
            chat_id: "8801712345678".to_string(),
            text: Some("Hello from Waland".to_string()),
            media_url: None,
            media_filename: None,
        })
        .await?;

    println!("{:?} {:?}", result.status, result.message_id);
    Ok(())
}
```

## Constructor

```rust
WalandClient::new(api_key, session_id, options)
```

| Argument | Description |
|----------|-------------|
| `api_key` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `session_id` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `options.base_url` | API base URL (default: `https://api.waland.dev`) |
| `options.timeout` | Request timeout (default: `30s`) |
| `options.http_client` | Custom `reqwest::Client` instance |

## `send_message(params)`

Sends text or media.

| Field | Required | Description |
|-------|----------|-------------|
| `chat_id` | Yes | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `text` | No* | Message body or media caption |
| `media_url` | No* | Public HTTPS URL of media to send |
| `media_filename` | No | Filename override for downloaded media |

\* At least one of `text` or `media_url` must be provided.

The result includes `message_type`, `status`, `message_id`, `delivered_at` and `read_at`.

## `send(message)`

Sends any kind of message, including locations, contacts, polls (2 to 12 options) and replies.

```rust
use waland::{Message, MessageContact, MessageLocation, MessagePoll};

client
    .send(Message::location(
        "8801712345678",
        MessageLocation {
            latitude: 23.7806,
            longitude: 90.4193,
            name: Some("Gulshan branch".to_string()),
            ..Default::default()
        },
    ))
    .await?;

client
    .send(Message::contact(
        "8801712345678",
        MessageContact {
            name: "Support desk".to_string(),
            phone: "+8801812345678".to_string(),
            ..Default::default()
        },
    ))
    .await?;

let poll = client
    .send(Message::poll(
        "8801712345678",
        MessagePoll {
            question: "When should we deliver?".to_string(),
            options: vec!["Morning".to_string(), "Evening".to_string()],
            ..Default::default()
        },
    ))
    .await?;

if let Some(message_id) = poll.message_id {
    client
        .send(Message::text("8801712345678", "Please answer by 5 pm").reply_to(message_id))
        .await?;
}
```

`reply_to` takes `message_id` from a send result, or `message.id` from a `message.received` webhook. To reply with captioned media, or add an idempotency key to it, convert the params: `Message::from(SendMessageParams { .. }).reply_to(id)`.

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```rust
client
    .send(
        Message::text("8801712345678", "Your order has shipped")
            .idempotency_key("order-42-shipped"),
    )
    .await?;
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `send_otp(params)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```rust
use waland::{OtpLang, SendOtpParams};

let result = client
    // or OtpLang::Bn
    .send_otp(SendOtpParams::new("8801712345678", "482913", "Acme", OtpLang::En))
    .await?;
println!("{:?}", result.message.status);
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `template_index` (from 0) to always use the same one. `idempotency_key` works as in [safe retries](#safe-retries). `result.message` is the same as the result of `send_message`; `template_index` and `lang` are next to it.

## `check_number(params)`

Checks whether a phone number has a WhatsApp account.

| Field | Required | Description |
|-------|----------|-------------|
| `number` | Yes | Phone number, such as `01712345678` or `+8801712345678`. Groups are not supported. |

```rust
let result = client
    .check_number(waland::CheckNumberParams {
        number: "8801712345678".to_string(),
    })
    .await?;

println!("{:?} {:?}", result.exists, result.jid);
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```rust
use waland::{OtpLang, ReverseOtpStatus, StartReverseOtpParams};

let started = client
    .start_reverse_otp(
        // or OtpLang::Bn
        StartReverseOtpParams::new("Acme", OtpLang::En, "8801712345678").reference("login-829"),
    )
    .await?;
println!("{}", started.wa_link);

// Later, after the user sent the message:
let otp = client.get_reverse_otp(&started.id).await?;
if otp.status == ReverseOtpStatus::Verified {
    println!("{:?}", otp.phone);
}
```

`expected_phone` is the number to confirm, and only that number can verify; `reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```rust
use waland::{CreateWebhookParams, WalandManager, WebhookEvent};

let manager = WalandManager::new(std::env::var("WALAND_API_KEY")?, None)?;

let session = manager.create_session("client-a").await?;
let link = manager.create_connect_link(&session.id, Some(60)).await?;
println!("{}", link.url); // send this to your client

let webhook = manager
    .create_webhook(
        &session.id,
        CreateWebhookParams::new("https://example.com/webhooks/waland")
            .events([WebhookEvent::MessageReceived, WebhookEvent::SessionConnected]),
    )
    .await?;
println!("{:?}", webhook.secret);

let session = manager.get_session(&session.id).await?;
println!("{:?}", session.status);
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```rust
let webhooks = manager.list_webhooks(&session.id).await?;
manager.delete_webhook(&session.id, &webhooks[0].id).await?;
```

To send from the new session, use `WalandClient::new(api_key, session.id, None)` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```rust
// `body` is the raw request body as bytes, and `signature` the header's value,
// or "" when it is missing.
let secret = std::env::var("WALAND_WEBHOOK_SECRET")?;
if !waland::verify_webhook_signature(&body, signature, &secret) {
    // answer with a 401
}
```

It returns `false` if the secret is empty.

## Errors

- `WalandValidationError` — invalid arguments before the request is sent
- `WalandApiError` — API returned a non-success status (`status_code`, `message`, `body`)
- `WalandError::Transport` — network/transport-level request failures

## Multiple sessions

Use one client per session (same API key is fine):

```rust
let support = WalandClient::new(api_key.clone(), support_session_id, None)?;
let alerts = WalandClient::new(api_key, alerts_session_id, None)?;
```
