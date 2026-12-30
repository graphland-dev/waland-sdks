namespace Waland;

/// <summary>Sends messages from one connected WhatsApp number. Safe to share and reuse.</summary>
public sealed class WalandClient
{
    private readonly Transport _transport;
    private readonly string _path;

    /// <exception cref="WalandValidationException">The key or session ID is empty.</exception>
    public WalandClient(string apiKey, string sessionId, WalandClientOptions? options = null)
    {
        _transport = new Transport(apiKey, options);
        _path = Transport.SessionPath(sessionId);
    }

    public async Task<SendMessageResult> SendMessageAsync(
        SendMessageParams message, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);

        var chatId = Transport.Require(message.ChatId, "ChatId");
        var text = Transport.Trimmed(message.Text);
        var mediaUrl = Transport.Trimmed(message.MediaUrl);

        object?[] kinds = [text ?? mediaUrl, message.Location, message.Contact, message.Poll];
        if (kinds.Count(kind => kind is not null) != 1)
        {
            throw new WalandValidationException(
                "Provide exactly one of: Text and/or MediaUrl, Location, Contact, or Poll");
        }
        if (mediaUrl is not null
            && !(Uri.TryCreate(mediaUrl, UriKind.Absolute, out var url)
                && (url.Scheme == Uri.UriSchemeHttp || url.Scheme == Uri.UriSchemeHttps)))
        {
            throw new WalandValidationException("MediaUrl must be a valid http or https URL");
        }

        var body = new
        {
            chatId,
            text,
            mediaUrl,
            mediaFilename = NotEmpty(message.MediaFilename, "MediaFilename"),
            location = message.Location,
            contact = message.Contact,
            poll = message.Poll,
            replyTo = Transport.Trimmed(message.ReplyTo),
        };

        return await _transport.SendAsync<SendMessageResult>(
            HttpMethod.Post,
            $"{_path}/send",
            body,
            cancellationToken,
            NotEmpty(message.IdempotencyKey, "IdempotencyKey")).ConfigureAwait(false);
    }

    /// <summary>Sends a one-time code that you generated, in a ready-made message.</summary>
    public async Task<SendOtpResult> SendOtpAsync(
        SendOtpParams otp, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(otp);

        var body = new
        {
            chatId = Transport.Require(otp.ChatId, "ChatId"),
            otp = Transport.Require(otp.Otp, "Otp"),
            brandIdentifier = Transport.Require(otp.BrandIdentifier, "BrandIdentifier"),
            lang = otp.Lang,
            templateIndex = otp.TemplateIndex,
        };

        return await _transport.SendAsync<SendOtpResult>(
            HttpMethod.Post,
            $"{_path}/send-otp",
            body,
            cancellationToken,
            NotEmpty(otp.IdempotencyKey, "IdempotencyKey")).ConfigureAwait(false);
    }

    /// <summary>Checks whether a phone number has a WhatsApp account. Not for groups.</summary>
    public async Task<CheckNumberResult> CheckNumberAsync(
        string number, CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<CheckNumberResult>(
            HttpMethod.Post,
            $"{_path}/check-whatsapp-number",
            new { phone = Transport.Require(number, nameof(number)) },
            cancellationToken).ConfigureAwait(false);

    /// <summary>
    /// Starts a verification that the user completes by sending you a WhatsApp message.
    /// </summary>
    public async Task<StartReverseOtpResult> StartReverseOtpAsync(
        StartReverseOtpParams verification, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(verification);
        Transport.Require(verification.BrandIdentifier, "BrandIdentifier");
        Transport.Require(verification.ExpectedPhone, "ExpectedPhone");

        return await _transport.SendAsync<StartReverseOtpResult>(
            HttpMethod.Post, $"{_path}/reverse-otp", verification, cancellationToken)
            .ConfigureAwait(false);
    }

    /// <summary>
    /// Gets a verification's status. The API allows one check every 2 seconds.
    /// </summary>
    public async Task<ReverseOtp> GetReverseOtpAsync(
        string id, CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<ReverseOtp>(
            HttpMethod.Get,
            $"{_path}/reverse-otp/{Uri.EscapeDataString(Transport.Require(id, nameof(id)))}",
            null,
            cancellationToken).ConfigureAwait(false);

    private static string? NotEmpty(string? value, string field) =>
        value is null
            ? null
            : Transport.Trimmed(value)
                ?? throw new WalandValidationException($"{field} cannot be empty");
}
