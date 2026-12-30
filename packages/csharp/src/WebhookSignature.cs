using System.Security.Cryptography;
using System.Text;

namespace Waland;

public static class WebhookSignature
{
    /// <summary>
    /// Checks that a webhook delivery came from Waland. Answer with a 401 when it is false.
    /// </summary>
    /// <param name="rawBody">
    /// The body exactly as received. Parsed JSON gives another signature.
    /// </param>
    /// <param name="signature">The <c>X-Waland-Signature</c> header.</param>
    /// <param name="secret">The webhook's signing secret.</param>
    /// <exception cref="WalandValidationException">The secret is empty.</exception>
    public static bool Verify(ReadOnlySpan<byte> rawBody, string? signature, string secret)
    {
        // Anyone can sign with an empty secret.
        Transport.Require(secret, nameof(secret));

        var hash = HMACSHA256.HashData(Encoding.UTF8.GetBytes(secret), rawBody);
        var expected = "sha256=" + Convert.ToHexString(hash).ToLowerInvariant();
        return CryptographicOperations.FixedTimeEquals(
            Encoding.UTF8.GetBytes(expected), Encoding.UTF8.GetBytes(signature ?? ""));
    }

    /// <inheritdoc cref="Verify(ReadOnlySpan{byte}, string, string)"/>
    public static bool Verify(string rawBody, string? signature, string secret) =>
        Verify(Encoding.UTF8.GetBytes(rawBody), signature, secret);
}
