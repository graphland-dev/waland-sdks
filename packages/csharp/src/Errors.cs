namespace Waland;

/// <summary>The API answered with an error, or did not answer in time (408).</summary>
public sealed class WalandException : Exception
{
    internal WalandException(
        int statusCode, string message, string? error, string body, Exception? inner = null)
        : base(message, inner)
    {
        StatusCode = statusCode;
        Error = error;
        Body = body;
    }

    public int StatusCode { get; }

    public string? Error { get; }

    /// <summary>The response as the API sent it.</summary>
    public string Body { get; }
}

/// <summary>An argument is wrong. Nothing was sent.</summary>
public sealed class WalandValidationException(string message) : ArgumentException(message);
