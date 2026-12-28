package dev.waland;

import java.net.http.HttpClient;
import java.time.Duration;

/**
 * Connection settings.
 *
 * @param httpClient your own client, e.g. for a proxy
 */
public record WalandClientOptions(String baseUrl, Duration timeout, HttpClient httpClient) {
  public static final String DEFAULT_BASE_URL = "https://api.waland.dev";

  /** The defaults. Change them with the {@code with…} methods. */
  public WalandClientOptions() {
    this(DEFAULT_BASE_URL, Duration.ofSeconds(30), Transport.SHARED_CLIENT);
  }

  public WalandClientOptions withBaseUrl(String baseUrl) {
    return new WalandClientOptions(baseUrl, timeout, httpClient);
  }

  public WalandClientOptions withTimeout(Duration timeout) {
    return new WalandClientOptions(baseUrl, timeout, httpClient);
  }

  public WalandClientOptions withHttpClient(HttpClient httpClient) {
    return new WalandClientOptions(baseUrl, timeout, httpClient);
  }
}
