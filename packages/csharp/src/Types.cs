namespace Waland;

/// <summary>Languages of the OTP and Reverse OTP messages.</summary>
public static class OtpLang
{
    public const string Bn = "bn";
    public const string En = "en";
}

public static class WebhookEvent
{
    public const string MessageReceived = "message.received";
    public const string MessageSent = "message.sent";
    public const string MessageDelivered = "message.delivered";
    public const string MessageRead = "message.read";
    public const string MessageFailed = "message.failed";
    public const string SessionConnected = "session.connected";
    public const string SessionDisconnected = "session.disconnected";
    public const string ReverseOtpVerified = "reverse_otp.verified";
}

/// <summary>
/// Set exactly one of: <see cref="Text"/> and/or <see cref="MediaUrl"/>,
/// <see cref="Location"/>, <see cref="Contact"/>, <see cref="Poll"/>.
/// </summary>
public sealed record SendMessageParams
{
    /// <summary>
    /// Phone number (<c>01712345678</c>, <c>8801712345678</c> or <c>+8801712345678</c>) or
    /// WhatsApp JID (<c>8801712345678@s.whatsapp.net</c>, or <c>{groupId}@g.us</c>).
    /// </summary>
    public required string ChatId { get; init; }

    /// <summary>Message body, or caption when <see cref="MediaUrl"/> is set.</summary>
    public string? Text { get; init; }

    /// <summary>Public HTTPS URL of media to send.</summary>
    public string? MediaUrl { get; init; }

    public string? MediaFilename { get; init; }

    public MessageLocation? Location { get; init; }

    public MessageContact? Contact { get; init; }

    public MessagePoll? Poll { get; init; }

    /// <summary>
    /// Quote an earlier message in this chat: <c>MessageId</c> from a send result, or
    /// <c>message.id</c> from a <c>message.received</c> webhook.
    /// </summary>
    public string? ReplyTo { get; init; }

    /// <summary>
    /// Unique ID for this message. Retrying with the same key within 24 hours returns the
    /// first result instead of sending again.
    /// </summary>
    public string? IdempotencyKey { get; init; }
}

public sealed record MessageLocation
{
    public required double Latitude { get; init; }
    public required double Longitude { get; init; }
    public string? Name { get; init; }
    public string? Address { get; init; }
}

public sealed record MessageContact
{
    public required string Name { get; init; }

    /// <summary>Phone number, e.g. <c>+8801712345678</c>.</summary>
    public required string Phone { get; init; }

    public string? Organization { get; init; }
}

public sealed record MessagePoll
{
    public required string Question { get; init; }

    /// <summary>2 to 12 different options.</summary>
    public required IReadOnlyList<string> Options { get; init; }

    public bool? AllowMultipleAnswers { get; init; }
}

public sealed record SendOtpParams
{
    /// <summary>Same formats as <see cref="SendMessageParams.ChatId"/>.</summary>
    public required string ChatId { get; init; }

    /// <summary>The code to send, 4 to 8 digits.</summary>
    public required string Otp { get; init; }

    /// <summary>Brand name shown in the message, up to 50 characters.</summary>
    public required string BrandIdentifier { get; init; }

    /// <summary><see cref="OtpLang.Bn"/> or <see cref="OtpLang.En"/>.</summary>
    public required string Lang { get; init; }

    /// <summary>Always use this message template (from 0). Random when not set.</summary>
    public int? TemplateIndex { get; init; }

    /// <summary>Same as <see cref="SendMessageParams.IdempotencyKey"/>.</summary>
    public string? IdempotencyKey { get; init; }
}

public sealed record StartReverseOtpParams
{
    /// <summary>Brand name shown in the message the user sends.</summary>
    public required string BrandIdentifier { get; init; }

    /// <summary><see cref="OtpLang.Bn"/> or <see cref="OtpLang.En"/>.</summary>
    public required string Lang { get; init; }

    /// <summary>The phone number to confirm. Only this number can verify.</summary>
    public required string ExpectedPhone { get; init; }

    /// <summary>Your own ID, returned unchanged.</summary>
    public string? Reference { get; init; }
}

public sealed record CreateWebhookParams
{
    public required string Url { get; init; }

    /// <summary>
    /// Values of <see cref="WebhookEvent"/>. Only <c>message.received</c> when not set.
    /// </summary>
    public IReadOnlyList<string>? Events { get; init; }

    public string? Label { get; init; }

    /// <summary>Signing secret, at least 16 characters. Generated when not set.</summary>
    public string? Secret { get; init; }
}

// Results. Statuses are plain strings, so a new one never breaks old code.

public record SendMessageResult
{
    public string Id { get; init; } = "";
    public string SessionId { get; init; } = "";
    public string OrganizationId { get; init; } = "";

    /// <summary>Always a JID, even if you sent to a phone number.</summary>
    public string ChatId { get; init; } = "";

    /// <summary><c>text</c>, <c>media</c>, <c>location</c>, <c>contact</c> or <c>poll</c>.</summary>
    public string Type { get; init; } = "";

    /// <summary>Text or caption. For a location, contact or poll: its name or question.</summary>
    public string? Text { get; init; }

    public string? MediaUrl { get; init; }

    /// <summary><c>pending</c>, <c>sent</c> or <c>failed</c>.</summary>
    public string Status { get; init; } = "";

    public string? MessageId { get; init; }
    public string? Error { get; init; }

    /// <summary>When the message reached the phone (direct chats only).</summary>
    public DateTimeOffset? DeliveredAt { get; init; }

    /// <summary>Stays <c>null</c> if the recipient turned off read receipts.</summary>
    public DateTimeOffset? ReadAt { get; init; }

    public DateTimeOffset CreatedAt { get; init; }
}

public sealed record SendOtpResult : SendMessageResult
{
    /// <summary>The message template that was used.</summary>
    public int TemplateIndex { get; init; }

    public string Lang { get; init; } = "";
}

public sealed record CheckNumberResult
{
    /// <summary>Whether the number has a WhatsApp account.</summary>
    public bool Exists { get; init; }

    public string? Jid { get; init; }
}

public sealed record StartReverseOtpResult
{
    public string Id { get; init; } = "";
    public string Status { get; init; } = "";

    /// <summary>
    /// Open this on the phone, or show it as a QR code on a computer. It holds the code, so
    /// show it only to the user who started.
    /// </summary>
    public string WaLink { get; init; } = "";

    public DateTimeOffset ExpiresAt { get; init; }
    public string? Reference { get; init; }
}

public sealed record ReverseOtp
{
    public string Id { get; init; } = "";

    /// <summary><c>pending</c>, <c>verified</c>, <c>failed</c> or <c>expired</c>.</summary>
    public string Status { get; init; } = "";

    /// <summary>
    /// <c>phone_hidden</c>: WhatsApp hid the sender's number. <c>phone_mismatch</c>: someone
    /// other than the expected phone sent the code.
    /// </summary>
    public string? FailureReason { get; init; }

    /// <summary>The confirmed number; set only when verified.</summary>
    public string? Phone { get; init; }

    public DateTimeOffset? VerifiedAt { get; init; }
    public DateTimeOffset ExpiresAt { get; init; }
    public string? Reference { get; init; }
    public DateTimeOffset? CreatedAt { get; init; }
}

public sealed record Session
{
    public string Id { get; init; } = "";
    public string Name { get; init; } = "";

    /// <summary>
    /// <c>created</c>, <c>disconnected</c>, <c>initializing</c>, <c>qr_ready</c>,
    /// <c>authenticating</c>, <c>ready</c> (connected) or <c>failed</c>.
    /// </summary>
    public string Status { get; init; } = "";

    public string? Phone { get; init; }
    public string? PushName { get; init; }
    public string? LastError { get; init; }
    public DateTimeOffset? CreatedAt { get; init; }
}

public sealed record ConnectLink
{
    /// <summary>Anyone with this link can connect a phone until it expires or is used.</summary>
    public string Url { get; init; } = "";

    public DateTimeOffset ExpiresAt { get; init; }
}

public sealed record Webhook
{
    public string Id { get; init; } = "";
    public string Url { get; init; } = "";
    public string? Label { get; init; }
    public bool Enabled { get; init; }
    public IReadOnlyList<string> Events { get; init; } = [];
    public bool HasSecret { get; init; }
    public string? SecretPrefix { get; init; }

    /// <summary>Signing secret, returned only when the webhook is created.</summary>
    public string? Secret { get; init; }

    public DateTimeOffset? CreatedAt { get; init; }
    public DateTimeOffset? UpdatedAt { get; init; }
}
