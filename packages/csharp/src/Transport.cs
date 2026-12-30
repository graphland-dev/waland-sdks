using System.Net.Http.Headers;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Waland;

/// <summary>Sends API requests for both <see cref="WalandClient"/> and <see cref="WalandManager"/>.</summary>
internal sealed class Transport
{
    private static readonly string UserAgent =
        $"waland-csharp/{typeof(Transport).Assembly.GetName().Version!.ToString(3)}";

    private static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web)
    {
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

    // Shared, because a client per instance would use up sockets.
    private static readonly HttpClient SharedClient = new(new SocketsHttpHandler
    {
        AllowAutoRedirect = false,
        PooledConnectionLifetime = TimeSpan.FromMinutes(5),
    })
    {
        Timeout = System.Threading.Timeout.InfiniteTimeSpan,
    };

    private readonly string _apiKey;
    private readonly string _baseUrl;
    private readonly TimeSpan _timeout;
    private readonly HttpClient _http;

    public Transport(string apiKey, WalandClientOptions? options)
    {
        options ??= new WalandClientOptions();
        _apiKey = Require(apiKey, nameof(apiKey));
        _baseUrl = Require(options.BaseUrl, nameof(options.BaseUrl)).TrimEnd('/');
        _timeout = options.Timeout;
        _http = options.HttpClient ?? SharedClient;
    }

    public async Task<T> SendAsync<T>(
        HttpMethod method,
        string path,
        object? body,
        CancellationToken cancellationToken,
        string? idempotencyKey = null)
    {
        var (status, text) = await ExchangeAsync(method, path, body, cancellationToken, idempotencyKey)
            .ConfigureAwait(false);
        try
        {
            return JsonSerializer.Deserialize<T>(text, Json) ?? throw new JsonException();
        }
        catch (JsonException exception)
        {
            throw new WalandException(
                status, "The API sent a response this SDK can't read", null, text, exception);
        }
    }

    public async Task DeleteAsync(string path, CancellationToken cancellationToken) =>
        await ExchangeAsync(HttpMethod.Delete, path, null, cancellationToken, null).ConfigureAwait(false);

    private async Task<(int Status, string Text)> ExchangeAsync(
        HttpMethod method,
        string path,
        object? body,
        CancellationToken cancellationToken,
        string? idempotencyKey)
    {
        using var request = new HttpRequestMessage(method, _baseUrl + path);
        request.Headers.Authorization = new AuthenticationHeaderValue("Bearer", _apiKey);
        request.Headers.Accept.ParseAdd("application/json");
        request.Headers.UserAgent.ParseAdd(UserAgent);
        if (idempotencyKey is not null)
        {
            request.Headers.Add("Idempotency-Key", idempotencyKey);
        }
        if (body is not null)
        {
            // JsonContent would leave out Content-Length, which some proxies require.
            request.Content = new ByteArrayContent(JsonSerializer.SerializeToUtf8Bytes(body, body.GetType(), Json));
            request.Content.Headers.ContentType = new MediaTypeHeaderValue("application/json");
        }

        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        timeout.CancelAfter(_timeout);

        int status;
        string text;
        try
        {
            using var response = await _http.SendAsync(request, timeout.Token).ConfigureAwait(false);
            status = (int)response.StatusCode;
            text = await response.Content.ReadAsStringAsync(timeout.Token).ConfigureAwait(false);
        }
        catch (OperationCanceledException exception) when (!cancellationToken.IsCancellationRequested)
        {
            throw new WalandException(
                408,
                $"Request timed out after {_timeout.TotalMilliseconds:0}ms",
                "Request Timeout",
                "",
                exception);
        }

        if (status is < 200 or >= 300)
        {
            throw ApiError(status, text);
        }

        return (status, text);
    }

    /// <summary>The trimmed value, which must not be empty.</summary>
    public static string Require(string? value, string field) =>
        Trimmed(value) ?? throw new WalandValidationException($"{field} is required");

    public static string? Trimmed(string? value) =>
        string.IsNullOrWhiteSpace(value) ? null : value.Trim();

    /// <summary>The prefix of every endpoint that belongs to a session.</summary>
    public static string SessionPath(string sessionId) =>
        $"/v1/sessions/{Uri.EscapeDataString(Require(sessionId, nameof(sessionId)))}";

    private static WalandException ApiError(int status, string text)
    {
        string? message = null, error = null;
        try
        {
            using var document = JsonDocument.Parse(text);
            if (document.RootElement.ValueKind == JsonValueKind.Object)
            {
                message = Read(document.RootElement, "message");
                error = Read(document.RootElement, "error");
            }
        }
        catch (JsonException)
        {
            message = text;
        }

        return new WalandException(
            status,
            string.IsNullOrWhiteSpace(message) ? $"Request failed with status {status}" : message,
            error,
            text);
    }

    private static string? Read(JsonElement body, string name) =>
        !body.TryGetProperty(name, out var value) ? null
        : value.ValueKind == JsonValueKind.Array ? string.Join("; ", value.EnumerateArray())
        : value.ValueKind == JsonValueKind.String ? value.GetString()
        : null;
}
