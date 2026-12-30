package waland

import "time"

const DefaultBaseURL = "https://api.waland.dev"

type SmsLogStatus string

const (
	SmsLogStatusPending SmsLogStatus = "pending"
	SmsLogStatusSent    SmsLogStatus = "sent"
	SmsLogStatusFailed  SmsLogStatus = "failed"
)

type MessageType string

const (
	MessageTypeText     MessageType = "text"
	MessageTypeMedia    MessageType = "media"
	MessageTypeLocation MessageType = "location"
	MessageTypeContact  MessageType = "contact"
	MessageTypePoll     MessageType = "poll"
)

type OTPLang string

const (
	OTPLangBN OTPLang = "bn"
	OTPLangEN OTPLang = "en"
)

type ReverseOTPStatus string

const (
	ReverseOTPStatusPending  ReverseOTPStatus = "pending"
	ReverseOTPStatusVerified ReverseOTPStatus = "verified"
	ReverseOTPStatusFailed   ReverseOTPStatus = "failed"
	ReverseOTPStatusExpired  ReverseOTPStatus = "expired"
)

type ReverseOTPFailureReason string

const (
	// ReverseOTPPhoneHidden means WhatsApp hid the sender's number.
	ReverseOTPPhoneHidden ReverseOTPFailureReason = "phone_hidden"
	// ReverseOTPPhoneMismatch means someone other than ExpectedPhone sent the code.
	ReverseOTPPhoneMismatch ReverseOTPFailureReason = "phone_mismatch"
)

type SessionStatus string

const (
	SessionStatusCreated        SessionStatus = "created"
	SessionStatusDisconnected   SessionStatus = "disconnected"
	SessionStatusInitializing   SessionStatus = "initializing"
	SessionStatusQRReady        SessionStatus = "qr_ready"
	SessionStatusAuthenticating SessionStatus = "authenticating"
	// SessionStatusReady means the number is connected.
	SessionStatusReady  SessionStatus = "ready"
	SessionStatusFailed SessionStatus = "failed"
)

type WebhookEvent string

const (
	WebhookEventMessageReceived     WebhookEvent = "message.received"
	WebhookEventMessageSent         WebhookEvent = "message.sent"
	WebhookEventMessageDelivered    WebhookEvent = "message.delivered"
	WebhookEventMessageRead         WebhookEvent = "message.read"
	WebhookEventMessageFailed       WebhookEvent = "message.failed"
	WebhookEventSessionConnected    WebhookEvent = "session.connected"
	WebhookEventSessionDisconnected WebhookEvent = "session.disconnected"
	WebhookEventReverseOTPVerified  WebhookEvent = "reverse_otp.verified"
)

type ClientOptions struct {
	BaseURL    string
	Timeout    time.Duration
	HTTPClient HTTPDoer
}

type MessageLocation struct {
	Latitude  float64 `json:"latitude"`
	Longitude float64 `json:"longitude"`
	Name      string  `json:"name,omitempty"`
	Address   string  `json:"address,omitempty"`
}

type MessageContact struct {
	Name string `json:"name"`
	// Phone is a phone number, e.g. +8801712345678.
	Phone        string `json:"phone"`
	Organization string `json:"organization,omitempty"`
}

type MessagePoll struct {
	Question string `json:"question"`
	// Options holds 2 to 12 different options.
	Options              []string `json:"options"`
	AllowMultipleAnswers bool     `json:"allowMultipleAnswers,omitempty"`
}

// SendMessageParams needs exactly one kind of content: Text and/or MediaURL,
// Location, Contact, or Poll.
type SendMessageParams struct {
	// ChatID is a phone number (01712345678, 8801712345678 or +8801712345678) or
	// a WhatsApp JID (8801712345678@s.whatsapp.net, or {groupId}@g.us).
	ChatID        string
	Text          string
	MediaURL      string
	MediaFilename string
	Location      *MessageLocation
	Contact       *MessageContact
	Poll          *MessagePoll
	// ReplyTo quotes an earlier message in this chat: MessageID from a send
	// result, or message.id from a message.received webhook.
	ReplyTo string
	// IdempotencyKey is a unique ID for this message, sent as the Idempotency-Key
	// header. Retrying with the same key within 24 hours returns the first result
	// instead of sending again.
	IdempotencyKey string
}

type SendMessageResult struct {
	ID             string       `json:"id"`
	SessionID      string       `json:"sessionId"`
	OrganizationID string       `json:"organizationId"`
	ChatID         string       `json:"chatId"`
	Type           MessageType  `json:"type"`
	Text           *string      `json:"text"`
	MediaURL       *string      `json:"mediaUrl"`
	Status         SmsLogStatus `json:"status"`
	MessageID      *string      `json:"messageId"`
	Error          *string      `json:"error"`
	DeliveredAt    *string      `json:"deliveredAt"`
	ReadAt         *string      `json:"readAt"`
	CreatedAt      string       `json:"createdAt"`
}

type SendOTPParams struct {
	// ChatID takes the same formats as SendMessageParams.ChatID.
	ChatID string `json:"chatId"`
	// OTP is the code to send, 4 to 8 digits.
	OTP string `json:"otp"`
	// BrandIdentifier is the brand name shown in the message, up to 50 characters.
	BrandIdentifier string  `json:"brandIdentifier"`
	Lang            OTPLang `json:"lang"`
	// TemplateIndex always uses this message template (from 0). Random when nil.
	TemplateIndex *int `json:"templateIndex,omitempty"`
	// IdempotencyKey works as in SendMessageParams.
	IdempotencyKey string `json:"-"`
}

type SendOTPResult struct {
	SendMessageResult
	// TemplateIndex is the message template that was used.
	TemplateIndex int     `json:"templateIndex"`
	Lang          OTPLang `json:"lang"`
}

type CheckNumberParams struct {
	// Number is a phone number or an @s.whatsapp.net JID. Groups are not supported.
	Number string
}

type CheckNumberResult struct {
	JID *string `json:"jid"`
	// Exists reports whether the number has a WhatsApp account.
	Exists *bool `json:"exists"`

	// Deprecated: never returned by the API. Use JID.
	Number *string `json:"number"`
	// Deprecated: never returned by the API. Use JID.
	ChatID *string `json:"chatId"`
	// Deprecated: never returned by the API. Use Exists.
	IsWhatsApp *bool `json:"isWhatsApp"`
	// Deprecated: never returned by the API. Use Exists.
	OnWhatsApp *bool `json:"onWhatsApp"`
}

type StartReverseOTPParams struct {
	// BrandIdentifier is the brand name shown in the message the user sends.
	BrandIdentifier string  `json:"brandIdentifier"`
	Lang            OTPLang `json:"lang"`
	// ExpectedPhone is the phone number to confirm. Only this number can verify.
	ExpectedPhone string `json:"expectedPhone"`
	// Reference is your own ID, returned unchanged.
	Reference string `json:"reference,omitempty"`
}

type StartReverseOTPResult struct {
	ID     string           `json:"id"`
	Status ReverseOTPStatus `json:"status"`
	// WaLink is opened on the phone, or shown as a QR code on a computer. It holds
	// the code, so show it only to the user who started.
	WaLink    string  `json:"waLink"`
	ExpiresAt string  `json:"expiresAt"`
	Reference *string `json:"reference"`
}

type ReverseOTP struct {
	ID            string                   `json:"id"`
	Status        ReverseOTPStatus         `json:"status"`
	FailureReason *ReverseOTPFailureReason `json:"failureReason"`
	// Phone is the confirmed number; set only when verified.
	Phone      *string `json:"phone"`
	VerifiedAt *string `json:"verifiedAt"`
	ExpiresAt  string  `json:"expiresAt"`
	Reference  *string `json:"reference"`
	CreatedAt  string  `json:"createdAt"`
}

type CreateSessionParams struct {
	// Name may contain letters, numbers, underscores and hyphens.
	Name string
}

type Session struct {
	ID        string        `json:"id"`
	Name      string        `json:"name"`
	Status    SessionStatus `json:"status"`
	Phone     *string       `json:"phone"`
	PushName  *string       `json:"pushName"`
	LastError *string       `json:"lastError"`
	CreatedAt string        `json:"createdAt"`
}

type CreateConnectLinkParams struct {
	// ExpiresInMinutes is 5 to 1440. Defaults to 30.
	ExpiresInMinutes int `json:"expiresInMinutes,omitempty"`
}

type ConnectLink struct {
	// URL lets anyone connect a phone until it expires or is used.
	URL       string `json:"url"`
	ExpiresAt string `json:"expiresAt"`
}

type CreateWebhookParams struct {
	URL   string `json:"url"`
	Label string `json:"label,omitempty"`
	// Secret signs deliveries; at least 16 characters. Generated when empty.
	Secret string `json:"secret,omitempty"`
	// Events defaults to message.received.
	Events []WebhookEvent `json:"events,omitempty"`
}

type Webhook struct {
	ID           string         `json:"id"`
	URL          string         `json:"url"`
	Label        *string        `json:"label"`
	Enabled      bool           `json:"enabled"`
	Events       []WebhookEvent `json:"events"`
	HasSecret    bool           `json:"hasSecret"`
	SecretPrefix *string        `json:"secretPrefix"`
	// Secret is returned only when the webhook is created.
	Secret    string `json:"secret"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
}
