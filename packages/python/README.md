# waland (Python)

Official Python SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **Python 3.9+**. It has no dependencies.

## Install

```bash
pip install waland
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

```python
import os

from waland import WalandClient

client = WalandClient(
    os.environ["WALAND_API_KEY"],
    os.environ["WALAND_SESSION_ID"],
)

result = client.send_message("8801712345678", text="Hello from Waland")

print(result.status, result.message_id)
```

Every call waits for the answer. In async code, such as a FastAPI `async def` route, run it in a thread:

```python
result = await asyncio.to_thread(
    client.send_message, "8801712345678", text="Hello from Waland"
)
```

## Constructor

```python
WalandClient(api_key, session_id, *, base_url=..., timeout=30.0)
```

| Argument | Description |
|----------|-------------|
| `api_key` | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant) |
| `session_id` | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `base_url` | API base URL (default: `https://api.waland.dev`) |
| `timeout` | Request timeout in seconds (default: `30`) |

## `send_message(chat_id, ...)`

| Field | Required | Description |
| ----- | -------- | ----------- |
| `chat_id` | Yes | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `text` | No* | Message body or media caption |
| `media_url` | No* | Public HTTPS URL of media to send |
| `media_filename` | No | Filename override for downloaded media |
| `location` | No* | `MessageLocation`: `latitude`, `longitude`, and optionally `name`, `address` |
| `contact` | No* | `MessageContact`: `name`, `phone`, and optionally `organization` |
| `poll` | No* | `MessagePoll`: `question`, `options` (2 to 12), and optionally `allow_multiple_answers` |
| `reply_to` | No | Quote an earlier message: `message_id` from a send result, or `message.id` from a `message.received` webhook |
| `idempotency_key` | No | Unique ID for this message, so that a retry can't send it twice |

\* Provide exactly one of: `text` and/or `media_url`, `location`, `contact`, or `poll`.

The result includes `type`, `status`, `message_id`, `delivered_at` and `read_at`.

### Examples

```python
from waland import MessageContact, MessageLocation, MessagePoll

client.send_message(
    "8801712345678",
    text="Check this out",
    media_url="https://example.com/photo.jpg",
    media_filename="photo.jpg",
)

client.send_message(
    "8801712345678",
    location=MessageLocation(23.7806, 90.4193, name="Gulshan branch"),
)

client.send_message(
    "8801712345678",
    contact=MessageContact("Support desk", "+8801812345678"),
)

poll = client.send_message(
    "8801712345678",
    poll=MessagePoll("When should we deliver?", ["Morning", "Evening"]),
)

if poll.message_id:
    client.send_message(
        "8801712345678",
        text="Please answer by 5 pm",
        reply_to=poll.message_id,
    )
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```python
client.send_message(
    "8801712345678",
    text="Your order has shipped",
    idempotency_key="order-42-shipped",
)
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `send_otp(chat_id, otp, ...)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```python
result = client.send_otp(
    "8801712345678",
    "482913",
    brand_identifier="Acme",
    lang="en",  # or "bn"
)
print(result.status)
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `template_index` (from 0) to always use the same one. `idempotency_key` works as in [safe retries](#safe-retries). The result is the same as for `send_message`, plus `template_index` and `lang`.

## `check_number(number)`

Checks whether a phone number has a WhatsApp account. Takes a phone number, such as `01712345678` or `+8801712345678`. Groups are not supported.

```python
result = client.check_number("8801712345678")
print(result.exists, result.jid)
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```python
started = client.start_reverse_otp(
    brand_identifier="Acme",
    lang="en",  # or "bn"
    expected_phone="8801712345678",
    reference="login-829",
)
print(started.wa_link)

# Later, after the user sent the message:
otp = client.get_reverse_otp(started.id)
if otp.status == "verified":
    print(otp.phone)
```

`expected_phone` is the number to confirm, and only that number can verify; `reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```python
from waland import WalandManager

manager = WalandManager(os.environ["WALAND_API_KEY"])

session = manager.create_session("client-a")
link = manager.create_connect_link(session.id, expires_in_minutes=60)
print(link.url)  # send this to your client

webhook = manager.create_webhook(
    session.id,
    "https://example.com/webhooks/waland",
    events=["message.received", "session.connected"],
)
print(webhook.secret)

status = manager.get_session(session.id).status
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```python
webhooks = manager.list_webhooks(session.id)
manager.delete_webhook(session.id, webhooks[0].id)
```

To send from the new session, use `WalandClient(api_key, session.id)` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```python
from flask import Flask, request
from waland import verify_webhook_signature

app = Flask(__name__)


@app.post("/webhooks/waland")
def waland_webhook():
    if not verify_webhook_signature(
        request.get_data(),
        request.headers.get("X-Waland-Signature"),
        os.environ["WALAND_WEBHOOK_SECRET"],
    ):
        return "", 401

    print(request.get_json()["event"])
    return "", 200
```

## Errors

- `WalandValidationError`: an argument is wrong, and nothing was sent
- `WalandError`: the API returned an error, or did not answer in time (`408`). It has `status_code`, `message`, `error` and `body`
- `urllib.error.URLError` or another `OSError`: the API can't be reached

```python
from waland import WalandError

try:
    client.send_message("8801712345678", text="Hi")
except WalandError as error:
    print(error.status_code, error.message)
```

## Multiple sessions

Use one client per session (same API key is fine):

```python
support = WalandClient(api_key, support_session_id)
alerts = WalandClient(api_key, alerts_session_id)
```

## Development

```bash
PYTHONPATH=src python3 -m unittest discover -s tests
```
