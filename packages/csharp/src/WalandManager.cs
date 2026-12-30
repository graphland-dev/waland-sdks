namespace Waland;

/// <summary>
/// Sets up sessions for other people, e.g. an agency connecting its clients' numbers. Not
/// tied to one session, so it also creates the first one.
/// </summary>
/// <remarks>
/// The API key needs the <c>sessions:manage</c> permission, and <c>webhooks:manage</c> for
/// the webhook methods.
/// </remarks>
public sealed class WalandManager
{
    private readonly Transport _transport;

    /// <exception cref="WalandValidationException">The key is empty.</exception>
    public WalandManager(string apiKey, WalandClientOptions? options = null) =>
        _transport = new Transport(apiKey, options);

    /// <param name="name">Letters, numbers, underscores and hyphens only.</param>
    /// <param name="cancellationToken">Stops the request.</param>
    public async Task<Session> CreateSessionAsync(
        string name, CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<Session>(
            HttpMethod.Post,
            "/v1/sessions",
            new { name = Transport.Require(name, nameof(name)) },
            cancellationToken).ConfigureAwait(false);

    public async Task<Session> GetSessionAsync(
        string sessionId, CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<Session>(
            HttpMethod.Get, Transport.SessionPath(sessionId), null, cancellationToken)
            .ConfigureAwait(false);

    /// <summary>
    /// Creates a page where someone else can scan the QR code. Replaces the previous link.
    /// </summary>
    /// <param name="sessionId">The session to connect.</param>
    /// <param name="expiresInMinutes">5 to 1440. The API uses 30 when not set.</param>
    /// <param name="cancellationToken">Stops the request.</param>
    public async Task<ConnectLink> CreateConnectLinkAsync(
        string sessionId,
        int? expiresInMinutes = null,
        CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<ConnectLink>(
            HttpMethod.Post,
            $"{Transport.SessionPath(sessionId)}/connect-link",
            new { expiresInMinutes },
            cancellationToken).ConfigureAwait(false);

    /// <summary>
    /// Registers a webhook. Its <c>Secret</c> is only returned here, so store it.
    /// </summary>
    public async Task<Webhook> CreateWebhookAsync(
        string sessionId,
        CreateWebhookParams webhook,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(webhook);
        Transport.Require(webhook.Url, "Url");

        return await _transport.SendAsync<Webhook>(
            HttpMethod.Post,
            $"{Transport.SessionPath(sessionId)}/webhooks",
            webhook,
            cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Lists a session's webhooks, without their secrets.</summary>
    public async Task<IReadOnlyList<Webhook>> ListWebhooksAsync(
        string sessionId, CancellationToken cancellationToken = default) =>
        await _transport.SendAsync<List<Webhook>>(
            HttpMethod.Get, $"{Transport.SessionPath(sessionId)}/webhooks", null, cancellationToken)
            .ConfigureAwait(false);

    public async Task DeleteWebhookAsync(
        string sessionId, string webhookId, CancellationToken cancellationToken = default) =>
        await _transport.DeleteAsync(
            $"{Transport.SessionPath(sessionId)}/webhooks/"
                + Uri.EscapeDataString(Transport.Require(webhookId, nameof(webhookId))),
            cancellationToken).ConfigureAwait(false);
}
