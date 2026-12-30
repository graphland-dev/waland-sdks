export const DEFAULT_BASE_URL = "https://api.waland.dev";

export type SmsLogStatus = "pending" | "sent" | "failed";

export type MessageType = "text" | "media" | "location" | "contact" | "poll";

export type OtpLang = "bn" | "en";

export type ReverseOtpStatus = "pending" | "verified" | "failed" | "expired";

/**
 * `phone_hidden`: WhatsApp hid the sender's number.
 * `phone_mismatch`: someone other than `expectedPhone` sent the code.
 */
export type ReverseOtpFailureReason = "phone_hidden" | "phone_mismatch";

export type SessionStatus =
  | "created"
  | "disconnected"
  | "initializing"
  | "qr_ready"
  | "authenticating"
  | "ready"
  | "failed";

export type WebhookEvent =
  | "message.received"
  | "message.sent"
  | "message.delivered"
  | "message.read"
  | "message.failed"
  | "session.connected"
  | "session.disconnected"
  | "reverse_otp.verified";

export interface WalandClientOptions {
  /** API base URL. Defaults to `https://api.waland.dev`. */
  baseUrl?: string;
  /** Request timeout in milliseconds. Defaults to `30000`. */
  timeoutMs?: number;
}

export interface MessageLocation {
  latitude: number;
  longitude: number;
  name?: string;
  address?: string;
}

export interface MessageContact {
  name: string;
  /** Phone number, e.g. `+8801712345678`. */
  phone: string;
  organization?: string;
}

export interface MessagePoll {
  question: string;
  /** 2 to 12 different options. */
  options: string[];
  allowMultipleAnswers?: boolean;
}

/** Set exactly one of: `text` and/or `mediaUrl`, `location`, `contact`, `poll`. */
export interface SendMessageParams {
  /**
   * Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or
   * WhatsApp JID (`8801712345678@s.whatsapp.net`, or `{groupId}@g.us`).
   */
  chatId: string;
  /** Message body, or caption when `mediaUrl` is set. */
  text?: string;
  /** Public HTTPS URL of media to send. */
  mediaUrl?: string;
  /** Optional filename override for downloaded media. */
  mediaFilename?: string;
  location?: MessageLocation;
  contact?: MessageContact;
  poll?: MessagePoll;
  /**
   * Quote an earlier message in this chat: `messageId` from a send result, or
   * `message.id` from a `message.received` webhook.
   */
  replyTo?: string;
  /**
   * Unique ID for this message, sent as the `Idempotency-Key` header. Retrying
   * with the same key within 24 hours returns the first result instead of
   * sending again.
   */
  idempotencyKey?: string;
}

export interface SendMessageResult {
  id: string;
  sessionId: string;
  organizationId: string;
  /** Always a JID, even if you sent to a phone number. */
  chatId: string;
  type: MessageType;
  /** Text or caption. For a location, contact or poll: its name or question. */
  text: string | null;
  mediaUrl: string | null;
  status: SmsLogStatus;
  messageId: string | null;
  error: string | null;
  /** When the message reached the phone (direct chats only). */
  deliveredAt: string | null;
  /** Stays `null` if the recipient turned off read receipts. */
  readAt: string | null;
  createdAt: string;
}

export interface SendOtpParams {
  /** Same formats as `SendMessageParams.chatId`. */
  chatId: string;
  /** The code to send, 4 to 8 digits. */
  otp: string;
  /** Brand name shown in the message, up to 50 characters. */
  brandIdentifier: string;
  lang: OtpLang;
  /** Always use this message template (from 0). Random when omitted. */
  templateIndex?: number;
  /** Same as `SendMessageParams.idempotencyKey`. */
  idempotencyKey?: string;
}

export interface SendOtpResult extends SendMessageResult {
  /** The template that was used. */
  templateIndex: number;
  lang: OtpLang;
}

export interface CheckNumberParams {
  /** Phone number or `…@s.whatsapp.net` JID. Groups are not supported. */
  number: string;
}

export interface CheckNumberResult {
  jid?: string;
  /** Whether the number has a WhatsApp account. */
  exists?: boolean;
  /** @deprecated Never returned by the API. Use `jid`. */
  number?: string;
  /** @deprecated Never returned by the API. Use `jid`. */
  chatId?: string;
  /** @deprecated Never returned by the API. Use `exists`. */
  isWhatsApp?: boolean;
  /** @deprecated Never returned by the API. Use `exists`. */
  onWhatsApp?: boolean;
  [key: string]: unknown;
}

export interface StartReverseOtpParams {
  /** Brand name shown in the message the user sends. */
  brandIdentifier: string;
  lang: OtpLang;
  /** The phone number to confirm. Only this number can verify. */
  expectedPhone: string;
  /** Your own ID, returned unchanged. */
  reference?: string;
}

export interface StartReverseOtpResult {
  id: string;
  status: ReverseOtpStatus;
  /**
   * Open this on the phone, or show it as a QR code on a computer. It holds the
   * code, so show it only to the user who started.
   */
  waLink: string;
  expiresAt: string;
  reference: string | null;
}

export interface ReverseOtp {
  id: string;
  status: ReverseOtpStatus;
  failureReason: ReverseOtpFailureReason | null;
  /** The confirmed number; set only when verified. */
  phone: string | null;
  verifiedAt: string | null;
  expiresAt: string;
  reference: string | null;
  createdAt?: string;
}

export interface CreateSessionParams {
  /** Letters, numbers, underscores and hyphens only. */
  name: string;
}

export interface Session {
  id: string;
  name: string;
  /** `ready` means connected. */
  status: SessionStatus;
  phone: string | null;
  pushName: string | null;
  lastError: string | null;
  createdAt?: string;
}

export interface CreateConnectLinkParams {
  /** 5 to 1440. Defaults to 30. */
  expiresInMinutes?: number;
}

export interface ConnectLink {
  /** Anyone with this link can connect a phone until it expires or is used. */
  url: string;
  expiresAt: string;
}

export interface CreateWebhookParams {
  url: string;
  label?: string;
  /** Signing secret, at least 16 characters. Generated when omitted. */
  secret?: string;
  /** Defaults to `["message.received"]`. */
  events?: WebhookEvent[];
}

export interface Webhook {
  id: string;
  url: string;
  label: string | null;
  enabled: boolean;
  events: string[];
  hasSecret: boolean;
  secretPrefix: string | null;
  /** Signing secret, returned only when the webhook is created. */
  secret?: string;
  createdAt?: string;
  updatedAt?: string;
}

export interface WalandApiErrorBody {
  statusCode: number;
  message: string | string[];
  error?: string;
}
