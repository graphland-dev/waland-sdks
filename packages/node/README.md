# waland

Official Node.js SDK for the [Waland API](https://api.waland.dev). Send WhatsApp messages with your organization API key and session.

Requires **Node.js 18+**

## Install

```bash
npm install waland
```

## API key and session ID

Open the [Waland merchant console](https://console.waland.dev/merchant) and set up both credentials:

### API key

Create or copy your organization **API key** (starts with `waland_`) from the console.

### Session ID

1. In the console, go to the **WhatsApp accounts** page.
2. Connect your WhatsApp account by scanning the **QR code** with the WhatsApp app on your phone.
3. After the account is connected, copy the **session ID** for that account.

Use that session ID when creating the client.

Keep your API key and session ID secret. Use environment variables in production (e.g. `WALAND_API_KEY`, `WALAND_SESSION_ID`).

## Quick start

```ts
import { WalandClient } from "waland";

const client = new WalandClient(
  process.env.WALAND_API_KEY!,
  process.env.WALAND_SESSION_ID!,
);

const result = await client.sendMessage({
  chatId: "8801712345678",
  text: "Hello from Waland",
});

console.log(result.status, result.messageId);
```

## Constructor

```ts
new WalandClient(apiKey, sessionId, options?)
```


| Argument            | Description                                                                                                                         |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `apiKey`            | Organization API key (`waland_...`) from the [merchant console](https://console.waland.dev/merchant)                                |
| `sessionId`         | Session ID from **WhatsApp accounts** in the [merchant console](https://console.waland.dev/merchant) (after connecting via QR code) |
| `options.baseUrl`   | API base URL (default: `https://api.waland.dev`)                                                                                    |
| `options.timeoutMs` | Request timeout in ms (default: `30000`)                                                                                            |


## `sendMessage(params)`


| Field            | Required | Description |
| ---------------- | -------- | ----------- |
| `chatId`         | Yes      | Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or a group ID (`{groupId}@g.us`). To answer a webhook message, pass its `chatId` |
| `text`           | No*      | Message body or media caption |
| `mediaUrl`       | No*      | Public HTTPS URL of media to send |
| `mediaFilename`  | No       | Filename override for downloaded media |
| `location`       | No*      | `{ latitude, longitude, name?, address? }` |
| `contact`        | No*      | `{ name, phone, organization? }` |
| `poll`           | No*      | `{ question, options, allowMultipleAnswers? }` with 2 to 12 options |
| `replyTo`        | No       | Quote an earlier message: `messageId` from a send result, or `message.id` from a `message.received` webhook |
| `idempotencyKey` | No       | Unique ID for this message, so that a retry can't send it twice |


\* Provide exactly one of: `text` and/or `mediaUrl`, `location`, `contact`, or `poll`.

The result includes `type`, `status`, `messageId`, `deliveredAt` and `readAt`.

### Examples

```ts
await client.sendMessage({
  chatId: "8801712345678",
  text: "Check this out",
  mediaUrl: "https://example.com/photo.jpg",
  mediaFilename: "photo.jpg",
});

await client.sendMessage({
  chatId: "8801712345678",
  location: { latitude: 23.7806, longitude: 90.4193, name: "Gulshan branch" },
});

await client.sendMessage({
  chatId: "8801712345678",
  contact: { name: "Support desk", phone: "+8801812345678" },
});

const poll = await client.sendMessage({
  chatId: "8801712345678",
  poll: {
    question: "When should we deliver?",
    options: ["Morning", "Evening"],
  },
});

if (poll.messageId) {
  await client.sendMessage({
    chatId: "8801712345678",
    text: "Please answer by 5 pm",
    replyTo: poll.messageId,
  });
}
```

### Safe retries

If a send times out, you can't tell whether the message went out. Give each message its own key and retry with the same key: within 24 hours the API returns the first result instead of sending again.

```ts
await client.sendMessage({
  chatId: "8801712345678",
  text: "Your order has shipped",
  idempotencyKey: "order-42-shipped",
});
```

A retry gets a `409` while the first request is still running, and a `422` if the key was already used for a different message.

## `sendOtp(params)`

Sends a one-time code in a ready-made message. You generate the code and check it yourself.

```ts
const { status } = await client.sendOtp({
  chatId: "8801712345678",
  otp: "482913",
  brandIdentifier: "Acme",
  lang: "en", // or "bn"
});
```

The code is 4 to 8 digits. Waland has several messages for each language and picks one at random; set `templateIndex` (from 0) to always use the same one. `idempotencyKey` works as in [safe retries](#safe-retries). The result is the same as for `sendMessage`, plus `templateIndex` and `lang`.

## `checkNumber(params)`

Checks whether a phone number has a WhatsApp account.

| Field    | Required | Description |
| -------- | -------- | ----------- |
| `number` | Yes      | Phone number, such as `01712345678` or `+8801712345678`. Groups are not supported. |

```ts
const { exists, jid } = await client.checkNumber({ number: "8801712345678" });
```

## Reverse OTP

The user proves their phone number by sending you a WhatsApp message, instead of receiving a code from you. Open the link on their phone, or show it as a QR code on a computer. It holds the code, so show it only to that user. It expires after 5 minutes.

```ts
const { id, waLink } = await client.startReverseOtp({
  brandIdentifier: "Acme",
  lang: "en", // or "bn"
  expectedPhone: "8801712345678",
  reference: "login-829",
});

// Later, after the user sent the message:
const { status, phone } = await client.getReverseOtp(id);
if (status === "verified") {
  console.log(phone);
}
```

`expectedPhone` is the number to confirm, and only that number can verify; `reference` is your own ID, returned unchanged. Check the status at most once every 2 seconds, or use the `reverse_otp.verified` webhook.

## Managing sessions

`WalandManager` connects other people's numbers, for example an agency's clients. It isn't tied to a session, so it needs only an API key, one with the `sessions:manage` permission (and `webhooks:manage` for webhooks).

```ts
import { WalandClient, WalandManager } from "waland";

const manager = new WalandManager(process.env.WALAND_API_KEY!);

const session = await manager.createSession({ name: "client-a" });
const link = await manager.createConnectLink(session.id, {
  expiresInMinutes: 60,
});
console.log(link.url); // send this to your client

const webhook = await manager.createWebhook(session.id, {
  url: "https://example.com/webhooks/waland",
  events: ["message.received", "session.connected"],
});
console.log(webhook.secret);

const { status } = await manager.getSession(session.id);
```

Your client opens the link and scans the QR code; they don't need an account. The link lasts 30 minutes unless you set 5 to 1440 minutes, and a new link replaces the previous one. The session is connected when its status is `ready`.

The webhook secret is returned only once, so store it. You need it to [check webhook signatures](#webhook-signatures).

You can also list and delete webhooks. The list has no secrets.

```ts
const webhooks = await manager.listWebhooks(session.id);
await manager.deleteWebhook(session.id, webhooks[0].id);
```

To send from the new session, use `new WalandClient(apiKey, session.id)` with a key that has the `messages:send` permission.

## Webhook signatures

Anyone can send a request to your webhook URL, so check the `X-Waland-Signature` header before you trust it. Use the **raw** request body: parsed JSON gives a different signature.

```ts
import express from "express";
import { verifyWebhookSignature } from "waland/webhooks";

const app = express();

app.post(
  "/webhooks/waland",
  express.raw({ type: "application/json" }),
  (req, res) => {
    const isValid = verifyWebhookSignature(
      req.body,
      req.get("X-Waland-Signature"),
      process.env.WALAND_WEBHOOK_SECRET!,
    );
    if (!isValid) {
      return res.sendStatus(401);
    }

    const event = JSON.parse(req.body.toString("utf8"));
    console.log(event.event);
    res.sendStatus(200);
  },
);
```

It is imported from `waland/webhooks` because it needs `node:crypto`.

## Errors

- `WalandValidationError` — invalid arguments before the request is sent
- `WalandError` — API returned a non-success status (`statusCode`, `message`, `body`)

```ts
import { WalandClient, WalandError } from "waland";

try {
  await client.sendMessage({ chatId: "...", text: "Hi" });
} catch (error) {
  if (error instanceof WalandError) {
    console.error(error.statusCode, error.message);
  }
}
```

## Multiple sessions

Use one client per session (same API key is fine):

```ts
const support = new WalandClient(apiKey, supportSessionId);
const alerts = new WalandClient(apiKey, alertsSessionId);
```


