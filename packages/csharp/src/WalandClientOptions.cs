namespace Waland;

public sealed class WalandClientOptions
{
    public string BaseUrl { get; init; } = "https://api.waland.dev";

    public TimeSpan Timeout { get; init; } = TimeSpan.FromSeconds(30);

    /// <summary>
    /// Your own client, e.g. for a proxy or from <c>IHttpClientFactory</c>. You dispose it.
    /// </summary>
    public HttpClient? HttpClient { get; init; }
}
