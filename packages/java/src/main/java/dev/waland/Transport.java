package dev.waland;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonDeserializer;
import com.google.gson.JsonElement;
import com.google.gson.JsonParseException;
import com.google.gson.JsonParser;
import java.io.IOException;
import java.io.InterruptedIOException;
import java.io.UncheckedIOException;
import java.net.URI;
import java.net.URLEncoder;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.time.Instant;
import java.time.format.DateTimeParseException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.stream.Collectors;

/** Sends API requests for both {@link WalandClient} and {@link WalandManager}. */
final class Transport {
  /** Must match pom.xml. {@code sdks:release} checks it. */
  static final String SDK_VERSION = "0.4.0";

  static final HttpClient SHARED_CLIENT = HttpClient.newHttpClient();

  private static final Gson GSON =
      new GsonBuilder()
          .disableHtmlEscaping()
          .registerTypeAdapter(
              Instant.class,
              (JsonDeserializer<Instant>)
                  (json, type, context) -> {
                    try {
                      return Instant.parse(json.getAsString());
                    } catch (DateTimeParseException exception) {
                      throw new JsonParseException(exception);
                    }
                  })
          .create();

  private final String apiKey;
  private final String baseUrl;
  private final Duration timeout;
  private final HttpClient http;

  Transport(String apiKey, WalandClientOptions options) {
    this.apiKey = require(apiKey, "apiKey");
    this.baseUrl = require(options.baseUrl(), "baseUrl").replaceAll("/+$", "");
    this.timeout = options.timeout();
    this.http = options.httpClient();
  }

  <T> T get(String path, Class<T> result) {
    return send(request(path).GET(), result);
  }

  <T> T post(String path, Object body, String idempotencyKey, Class<T> result) {
    HttpRequest.Builder request =
        request(path)
            .header("Content-Type", "application/json")
            .POST(HttpRequest.BodyPublishers.ofString(GSON.toJson(body)));
    if (idempotencyKey != null) {
      request.header("Idempotency-Key", idempotencyKey);
    }
    return send(request, result);
  }

  void delete(String path) {
    exchange(request(path).DELETE());
  }

  private HttpRequest.Builder request(String path) {
    return HttpRequest.newBuilder(URI.create(baseUrl + path))
        .header("Authorization", "Bearer " + apiKey)
        .header("Accept", "application/json")
        .header("User-Agent", "waland-java/" + SDK_VERSION);
  }

  private <T> T send(HttpRequest.Builder request, Class<T> result) {
    HttpResponse<String> response = exchange(request);
    String body = response.body();

    T value = null;
    JsonParseException cause = null;
    try {
      value = GSON.fromJson(body, result);
    } catch (JsonParseException exception) {
      cause = exception;
    }
    if (value == null) {
      throw new WalandException(
          response.statusCode(), "The API sent a response this SDK can't read", null, body, cause);
    }
    return value;
  }

  /** The response, which is always a success. */
  private HttpResponse<String> exchange(HttpRequest.Builder request) {
    HttpResponse<String> response = await(request.build());
    int status = response.statusCode();
    if (status < 200 || status >= 300) {
      throw apiError(status, response.body());
    }
    return response;
  }

  private HttpResponse<String> await(HttpRequest request) {
    // HttpRequest.timeout() would stop counting once the headers are in.
    CompletableFuture<HttpResponse<String>> call =
        http.sendAsync(request, HttpResponse.BodyHandlers.ofString());
    try {
      return call.get(timeout.toMillis(), TimeUnit.MILLISECONDS);
    } catch (TimeoutException exception) {
      call.cancel(true);
      throw new WalandException(
          408,
          "Request timed out after " + timeout.toMillis() + "ms",
          "Request Timeout",
          "",
          exception);
    } catch (InterruptedException exception) {
      call.cancel(true);
      Thread.currentThread().interrupt();
      throw new UncheckedIOException(new InterruptedIOException("The request was interrupted"));
    } catch (ExecutionException exception) {
      Throwable cause = exception.getCause();
      throw new UncheckedIOException(
          cause instanceof IOException ? (IOException) cause : new IOException(cause));
    }
  }

  private static WalandException apiError(int status, String body) {
    String message = null;
    String error = null;
    try {
      JsonElement json = JsonParser.parseString(body);
      if (json.isJsonObject()) {
        message = read(json.getAsJsonObject().get("message"));
        error = read(json.getAsJsonObject().get("error"));
      } else {
        message = read(json);
      }
    } catch (JsonParseException exception) {
      message = body;
    }

    return new WalandException(
        status,
        message == null || message.isBlank() ? "Request failed with status " + status : message,
        error,
        body,
        null);
  }

  private static String read(JsonElement value) {
    if (value == null || value.isJsonNull() || value.isJsonObject()) {
      return null;
    }
    return value.isJsonArray()
        ? value.getAsJsonArray().asList().stream()
            .map(item -> item.isJsonPrimitive() ? item.getAsString() : item.toString())
            .collect(Collectors.joining("; "))
        : value.getAsString();
  }

  /** The trimmed value, which must not be empty. */
  static String require(String value, String field) {
    String result = trimmed(value);
    if (result == null) {
      throw new WalandValidationException(field + " is required");
    }
    return result;
  }

  static String trimmed(String value) {
    return value == null || value.isBlank() ? null : value.strip();
  }

  /** The prefix of every endpoint that belongs to a session. */
  static String sessionPath(String sessionId) {
    return "/v1/sessions/" + segment(sessionId, "sessionId");
  }

  static String segment(String value, String field) {
    // URLEncoder is made for forms, where a space is a plus.
    return URLEncoder.encode(require(value, field), StandardCharsets.UTF_8).replace("+", "%20");
  }
}
