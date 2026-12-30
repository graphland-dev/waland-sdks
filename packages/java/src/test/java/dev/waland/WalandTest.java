package dev.waland;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.google.gson.JsonParser;
import com.sun.net.httpserver.Headers;
import com.sun.net.httpserver.HttpServer;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.time.Instant;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.function.Executable;

/** Talks to a real server on this machine that records the last request. */
class WalandTest {
  private static final String SEND = "/v1/sessions/s%201/send";

  private final ExecutorService threads = Executors.newCachedThreadPool();
  private HttpServer server;
  private WalandClientOptions options;
  private WalandClient client;
  private WalandManager manager;

  private volatile int status = 200;
  private volatile String answer = "{}";
  private volatile long delay;
  private volatile String request;
  private volatile String body;
  private volatile Headers headers;
  private volatile int requests;

  @BeforeEach
  void start() throws IOException {
    server = HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
    server.setExecutor(threads);
    server.createContext(
        "/",
        exchange -> {
          requests++;
          request = exchange.getRequestMethod() + " " + exchange.getRequestURI().getRawPath();
          headers = exchange.getRequestHeaders();
          body = new String(exchange.getRequestBody().readAllBytes(), StandardCharsets.UTF_8);
          try {
            Thread.sleep(delay);
          } catch (InterruptedException ignored) {
            // The test is over.
          }
          byte[] bytes = answer.getBytes(StandardCharsets.UTF_8);
          exchange.getResponseHeaders().set("Location", "/elsewhere");
          exchange.sendResponseHeaders(status, bytes.length == 0 ? -1 : bytes.length);
          exchange.getResponseBody().write(bytes);
          exchange.close();
        });
    server.start();
    options =
        new WalandClientOptions()
            .withBaseUrl("http://127.0.0.1:" + server.getAddress().getPort() + "/");
    client = new WalandClient(" waland_key ", " s 1 ", options);
    manager = new WalandManager("waland_key", options);
  }

  @AfterEach
  void stop() {
    server.stop(0);
    threads.shutdownNow();
  }

  private void assertSent(String expectedRequest, String expectedBody) {
    assertEquals(expectedRequest, request);
    if (expectedBody == null) {
      assertEquals("", body);
    } else {
      assertEquals(JsonParser.parseString(expectedBody), JsonParser.parseString(body));
    }
  }

  @Test
  void sendsText() {
    answer =
        """
        {"id":"log-id","chatId":"880@s.whatsapp.net","type":"text","text":"হ্যালো","status":"sent",
         "messageId":"wa-id","readAt":null,"createdAt":"2026-05-24T10:00:00.000Z","addedLater":true}
        """;
    SendMessageResult result =
        client.sendMessage(SendMessageParams.to(" 01712345678 ").text(" হ্যালো ").build());

    assertSent("POST " + SEND, "{\"chatId\":\"01712345678\",\"text\":\"হ্যালো\"}");
    assertEquals("Bearer waland_key", headers.getFirst("Authorization"));
    assertEquals("application/json", headers.getFirst("Content-Type"));
    assertEquals("waland-java/" + Transport.SDK_VERSION, headers.getFirst("User-Agent"));
    assertFalse(headers.containsKey("Idempotency-Key"));
    assertEquals("sent", result.status());
    assertEquals("wa-id", result.messageId());
    assertEquals("হ্যালো", result.text());
    assertNull(result.readAt());
    assertEquals(Instant.parse("2026-05-24T10:00:00Z"), result.createdAt());
  }

  private void assertContent(SendMessageParams.Builder message, String content) {
    client.sendMessage(message.replyTo("wa-1").idempotencyKey("order-42").build());
    assertSent("POST " + SEND, "{\"chatId\":\"1\",\"replyTo\":\"wa-1\"," + content + "}");
    assertEquals("order-42", headers.getFirst("Idempotency-Key"));
  }

  @Test
  void sendsEveryKindOfContent() {
    assertContent(
        SendMessageParams.to("1")
            .text("Hi")
            .mediaUrl("https://example.com/a.jpg")
            .mediaFilename("a.jpg"),
        "\"text\":\"Hi\",\"mediaUrl\":\"https://example.com/a.jpg\",\"mediaFilename\":\"a.jpg\"");
    assertContent(
        SendMessageParams.to("1").location(new MessageLocation(0, 0)),
        "\"location\":{\"latitude\":0.0,\"longitude\":0.0}");
    assertContent(
        SendMessageParams.to("1").contact(new MessageContact("Support", "+880", "Acme")),
        "\"contact\":{\"name\":\"Support\",\"phone\":\"+880\",\"organization\":\"Acme\"}");
    assertContent(
        SendMessageParams.to("1").poll(new MessagePoll("When?", List.of("Now", "Later"), true)),
        "\"poll\":{\"question\":\"When?\",\"options\":[\"Now\",\"Later\"],"
            + "\"allowMultipleAnswers\":true}");
  }

  @Test
  void rejectsWrongArgumentsBeforeSending() {
    List<Executable> calls =
        List.of(
            () -> SendMessageParams.to("1").build(),
            () -> SendMessageParams.to(" ").text("Hi").build(),
            () -> SendMessageParams.to(null).text("Hi").build(),
            () -> SendMessageParams.to("1").text(" ").build(),
            () -> SendMessageParams.to("1").text("Hi").location(new MessageLocation(1, 2)).build(),
            () -> SendMessageParams.to("1").mediaUrl("example.com/a.jpg").build(),
            () -> SendMessageParams.to("1").mediaUrl("ftp://example.com/a.jpg").build(),
            () -> SendMessageParams.to("1").text("Hi").mediaFilename(" ").build(),
            () -> SendMessageParams.to("1").text("Hi").idempotencyKey(" ").build(),
            () -> new WalandClient("", "s"),
            () -> new WalandClient("k", " "),
            () -> new WalandManager(" "),
            () -> client.checkNumber(""),
            () -> client.getReverseOtp(""),
            () -> manager.getSession(""),
            () -> manager.createWebhook("s", new CreateWebhookParams("", null)));
    for (Executable call : calls) {
      assertThrows(WalandValidationException.class, call);
    }
    assertEquals(0, requests);
  }

  @Test
  void checksANumber() {
    answer = "{\"exists\":false}";
    assertEquals(new CheckNumberResult(false, null), client.checkNumber("01712345678"));
    assertSent(
        "POST /v1/sessions/s%201/check-whatsapp-number", "{\"phone\":\"01712345678\"}");
  }

  @Test
  void runsAReverseOtp() {
    answer = "{\"id\":\"o/1\",\"waLink\":\"https://wa.me/1\"}";
    StartReverseOtpResult started =
        client.startReverseOtp(new StartReverseOtpParams("Acme", OtpLang.EN, "880", "r"));
    assertSent(
        "POST /v1/sessions/s%201/reverse-otp",
        "{\"brandIdentifier\":\"Acme\",\"lang\":\"en\",\"expectedPhone\":\"880\","
            + "\"reference\":\"r\"}");
    assertEquals("https://wa.me/1", started.waLink());

    answer = "{\"id\":\"o/1\",\"status\":\"failed\",\"failureReason\":\"new\"}";
    ReverseOtp otp = client.getReverseOtp(started.id());
    assertSent("GET /v1/sessions/s%201/reverse-otp/o%2F1", null);
    assertEquals("failed", otp.status());
    assertEquals("new", otp.failureReason());
  }

  @Test
  void sendsAnOtp() {
    answer = "{\"id\":\"l1\",\"status\":\"sent\",\"templateIndex\":3,\"lang\":\"en\"}";
    SendOtpResult result =
        client.sendOtp(new SendOtpParams("880", "048291", "Acme", OtpLang.EN, 0, "login-829"));
    assertSent(
        "POST /v1/sessions/s%201/send-otp",
        "{\"chatId\":\"880\",\"otp\":\"048291\",\"brandIdentifier\":\"Acme\","
            + "\"lang\":\"en\",\"templateIndex\":0}");
    assertEquals("login-829", headers.getFirst("Idempotency-Key"));
    assertEquals("l1", result.id());
    assertEquals(3, result.templateIndex());
    assertThrows(
        WalandValidationException.class,
        () -> client.sendOtp(new SendOtpParams("880", " ", "Acme", OtpLang.EN)));
  }

  @Test
  void listsAndDeletesWebhooks() {
    answer = "[{\"id\":\"w1\",\"hasSecret\":true}]";
    List<Webhook> webhooks = manager.listWebhooks("s 1");
    assertSent("GET /v1/sessions/s%201/webhooks", null);
    assertEquals("w1", webhooks.get(0).id());

    answer = "";
    manager.deleteWebhook("s 1", "w/1");
    assertSent("DELETE /v1/sessions/s%201/webhooks/w%2F1", null);
    assertThrows(WalandValidationException.class, () -> manager.deleteWebhook("s1", " "));
  }

  @Test
  void acceptsOnlyTheRightWebhookSignature() {
    String secret = "whsec_0123456789abcdef";
    String body = "{\"event\":\"message.received\",\"text\":\"হ্যালো\"}";
    String signature =
        "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305";

    assertTrue(WebhookSignature.verify(body, signature, secret));
    assertEquals(false, WebhookSignature.verify(body + " ", signature, secret));
    assertEquals(false, WebhookSignature.verify(body, signature, "another secret"));
    for (String wrong :
        new String[] {null, "", "sha256=", signature.substring(7), signature + "0"}) {
      assertEquals(false, WebhookSignature.verify(body, wrong, secret));
    }
    assertThrows(
        WalandValidationException.class, () -> WebhookSignature.verify(body, signature, ""));
  }

  @Test
  void managesSessions() {
    answer = "{\"id\":\"s1\",\"status\":\"ready\",\"pushName\":\"Shop\"}";
    assertEquals("Shop", manager.createSession("client-a").pushName());
    assertSent("POST /v1/sessions", "{\"name\":\"client-a\"}");
    assertEquals("ready", manager.getSession("s1").status());
    assertSent("GET /v1/sessions/s1", null);

    answer = "{\"url\":\"https://x\",\"expiresAt\":\"2026-05-24T10:00:00Z\"}";
    manager.createConnectLink("s1");
    assertSent("POST /v1/sessions/s1/connect-link", "{}");
    assertEquals("https://x", manager.createConnectLink("s1", 60).url());
    assertSent("POST /v1/sessions/s1/connect-link", "{\"expiresInMinutes\":60}");

    answer = "{\"id\":\"w1\",\"secret\":\"shh\",\"events\":[\"message.read\"]}";
    Webhook webhook =
        manager.createWebhook(
            "s1",
            new CreateWebhookParams("https://example.com", List.of(WebhookEvent.MESSAGE_READ)));
    assertSent(
        "POST /v1/sessions/s1/webhooks",
        "{\"url\":\"https://example.com\",\"events\":[\"message.read\"]}");
    assertEquals("shh", webhook.secret());
    assertEquals(List.of("message.read"), webhook.events());
  }

  private WalandException fail(int status, String answer) {
    this.status = status;
    this.answer = answer;
    WalandException exception =
        assertThrows(WalandException.class, () -> client.checkNumber("1"));
    assertEquals(status, exception.statusCode());
    assertEquals(answer, exception.body());
    return exception;
  }

  @Test
  void readsApiErrors() {
    WalandException error =
        fail(401, "{\"statusCode\":401,\"message\":\"Bad key\",\"error\":\"No\"}");
    assertEquals("Bad key", error.getMessage());
    assertEquals("No", error.error());
    assertEquals(
        "a is wrong; b is wrong",
        fail(400, "{\"message\":[\"a is wrong\",\"b is wrong\"]}").getMessage());
    assertEquals("<h1>Bad gateway</h1>", fail(502, "<h1>Bad gateway</h1>").getMessage());
    assertEquals("Request failed with status 500", fail(500, "").getMessage());
    assertTrue(fail(200, "not json").getMessage().contains("can't read"));
    assertTrue(fail(200, "").getMessage().contains("can't read"));
    assertTrue(fail(200, "{\"exists\":[]}").getMessage().contains("can't read"));
  }

  @Test
  void reportsATimeoutAs408() {
    delay = 2_000;
    WalandClient hurried =
        new WalandClient("k", "s", options.withTimeout(Duration.ofMillis(100)));
    WalandException error =
        assertThrows(WalandException.class, () -> hurried.checkNumber("1"));
    assertEquals(408, error.statusCode());
  }

  @Test
  void neverFollowsARedirectWithTheKey() {
    fail(302, "moved");
    assertEquals(1, requests);
  }

  @Test
  void reportsAnUnreachableApi() {
    server.stop(0);
    assertThrows(UncheckedIOException.class, () -> client.checkNumber("1"));
  }
}
