using System.Net;
using System.Text;
using System.Text.Json.Nodes;
using Waland;
using Xunit;

public class WalandTests
{
    private const string Send = "https://api.waland.dev/v1/sessions/s%201/send";

    private readonly FakeApi _api = new();
    private readonly WalandClient _client;
    private readonly WalandManager _manager;

    public WalandTests()
    {
        var options = new WalandClientOptions { HttpClient = new HttpClient(_api) };
        _client = new WalandClient(" waland_key ", " s 1 ", options);
        _manager = new WalandManager("waland_key", options);
        _api.Answer = """
            {"id":"log-id","chatId":"880@s.whatsapp.net","type":"text","text":"Hello","status":"sent",
             "messageId":"wa-id","readAt":null,"createdAt":"2026-05-24T10:00:00.000Z","addedLater":true}
            """;
    }

    private static CancellationToken Token => TestContext.Current.CancellationToken;

    [Fact]
    public async Task SendsText()
    {
        var result = await _client.SendMessageAsync(
            new() { ChatId = " 01712345678 ", Text = " হ্যালো " }, Token);

        _api.AssertSent("POST", Send, """{"chatId":"01712345678","text":"হ্যালো"}""");
        var headers = _api.Request!.Headers;
        Assert.Equal("Bearer waland_key", headers.Authorization!.ToString());
        Assert.Matches(@"^waland-csharp/\d+\.\d+\.\d+$", headers.UserAgent.ToString());
        Assert.False(headers.Contains("Idempotency-Key"));
        Assert.Equal("application/json", _api.Request.Content!.Headers.ContentType!.ToString());
        Assert.True(_api.Request.Content.Headers.ContentLength > 0);
        Assert.Equal(("sent", "wa-id"), (result.Status, result.MessageId));
        Assert.Null(result.ReadAt);
        Assert.Equal(new DateTimeOffset(2026, 5, 24, 10, 0, 0, TimeSpan.Zero), result.CreatedAt);
    }

    public static TheoryData<SendMessageParams, string> Contents => new()
    {
        {
            new() { ChatId = "1", Text = "Hi", MediaUrl = "https://example.com/a.jpg", MediaFilename = "a.jpg" },
            """{"text":"Hi","mediaUrl":"https://example.com/a.jpg","mediaFilename":"a.jpg"}"""
        },
        {
            new() { ChatId = "1", Location = new() { Latitude = 0, Longitude = 0 } },
            """{"location":{"latitude":0,"longitude":0}}"""
        },
        {
            new() { ChatId = "1", Contact = new() { Name = "Support", Phone = "+880", Organization = "Acme" } },
            """{"contact":{"name":"Support","phone":"+880","organization":"Acme"}}"""
        },
        {
            new()
            {
                ChatId = "1",
                Poll = new() { Question = "When?", Options = ["Now", "Later"], AllowMultipleAnswers = false },
            },
            """{"poll":{"question":"When?","options":["Now","Later"],"allowMultipleAnswers":false}}"""
        },
    };

    [Theory]
    [MemberData(nameof(Contents), DisableDiscoveryEnumeration = true)]
    public async Task SendsEveryKindOfContent(SendMessageParams message, string content)
    {
        await _client.SendMessageAsync(
            message with { ReplyTo = "wa-1", IdempotencyKey = "order-42" }, Token);

        var body = JsonNode.Parse(content)!.AsObject();
        body["chatId"] = "1";
        body["replyTo"] = "wa-1";
        _api.AssertSent("POST", Send, body.ToJsonString());
        Assert.Equal(["order-42"], _api.Request!.Headers.GetValues("Idempotency-Key"));
    }

    [Fact]
    public async Task RejectsWrongArgumentsBeforeSending()
    {
        SendMessageParams[] wrong =
        [
            new() { ChatId = "1" },
            new() { ChatId = " ", Text = "Hi" },
            new() { ChatId = "1", Text = " " },
            new() { ChatId = "1", Text = "Hi", Location = new() { Latitude = 1, Longitude = 2 } },
            new() { ChatId = "1", MediaUrl = "example.com/a.jpg" },
            new() { ChatId = "1", MediaUrl = "/a.jpg" },
            new() { ChatId = "1", MediaUrl = "ftp://example.com/a.jpg" },
            new() { ChatId = "1", Text = "Hi", MediaFilename = " " },
            new() { ChatId = "1", Text = "Hi", IdempotencyKey = " " },
        ];
        foreach (var message in wrong)
        {
            await Assert.ThrowsAsync<WalandValidationException>(
                () => _client.SendMessageAsync(message, Token));
        }

        Assert.Throws<WalandValidationException>(() => new WalandClient("", "s"));
        Assert.Throws<WalandValidationException>(() => new WalandClient("k", " "));
        Assert.Throws<WalandValidationException>(() => new WalandManager(" "));
        await Assert.ThrowsAsync<WalandValidationException>(() => _client.CheckNumberAsync("", Token));
        await Assert.ThrowsAsync<WalandValidationException>(() => _client.GetReverseOtpAsync("", Token));
        await Assert.ThrowsAsync<WalandValidationException>(() => _manager.GetSessionAsync("", Token));
        await Assert.ThrowsAsync<WalandValidationException>(
            () => _manager.CreateWebhookAsync("s", new() { Url = "" }, Token));
        Assert.Null(_api.Request);
    }

    [Fact]
    public async Task ChecksANumber()
    {
        _api.Answer = """{"exists":false}""";
        var result = await _client.CheckNumberAsync("01712345678", Token);
        _api.AssertSent(
            "POST",
            "https://api.waland.dev/v1/sessions/s%201/check-whatsapp-number",
            """{"phone":"01712345678"}""");
        Assert.Equal(new CheckNumberResult { Exists = false }, result);
    }

    [Fact]
    public async Task RunsAReverseOtp()
    {
        const string url = "https://api.waland.dev/v1/sessions/s%201/reverse-otp";
        _api.Answer = """{"id":"o/1","waLink":"https://wa.me/1"}""";
        var started = await _client.StartReverseOtpAsync(
            new() { BrandIdentifier = "Acme", Lang = OtpLang.En, ExpectedPhone = "880", Reference = "r" },
            Token);
        _api.AssertSent(
            "POST", url, """{"brandIdentifier":"Acme","lang":"en","expectedPhone":"880","reference":"r"}""");
        Assert.Equal("https://wa.me/1", started.WaLink);

        _api.Answer = """{"id":"o/1","status":"failed","failureReason":"new"}""";
        var otp = await _client.GetReverseOtpAsync(started.Id, Token);
        _api.AssertSent("GET", $"{url}/o%2F1", null);
        Assert.Equal(("failed", "new"), (otp.Status, otp.FailureReason));
    }

    [Fact]
    public async Task SendsAnOtp()
    {
        _api.Answer = """{"id":"l1","status":"sent","templateIndex":3,"lang":"en"}""";
        SendOtpParams otp = new()
        {
            ChatId = "880",
            Otp = "048291",
            BrandIdentifier = "Acme",
            Lang = OtpLang.En,
            TemplateIndex = 0,
            IdempotencyKey = "login-829",
        };
        var result = await _client.SendOtpAsync(otp, Token);
        _api.AssertSent(
            "POST",
            "https://api.waland.dev/v1/sessions/s%201/send-otp",
            """{"chatId":"880","otp":"048291","brandIdentifier":"Acme","lang":"en","templateIndex":0}""");
        Assert.Equal(["login-829"], _api.Request!.Headers.GetValues("Idempotency-Key"));
        Assert.Equal(("l1", 3, "en"), (result.Id, result.TemplateIndex, result.Lang));

        await Assert.ThrowsAsync<WalandValidationException>(
            () => _client.SendOtpAsync(otp with { Otp = " " }, Token));
    }

    [Fact]
    public async Task ListsAndDeletesWebhooks()
    {
        const string webhooks = "https://api.waland.dev/v1/sessions/s%201/webhooks";
        _api.Answer = """[{"id":"w1","hasSecret":true}]""";
        var webhook = Assert.Single(await _manager.ListWebhooksAsync("s 1", Token));
        _api.AssertSent("GET", webhooks, null);
        Assert.Equal(("w1", null), (webhook.Id, webhook.Secret));

        (_api.Status, _api.Answer) = (204, "");
        await _manager.DeleteWebhookAsync("s 1", "w/1", Token);
        _api.AssertSent("DELETE", $"{webhooks}/w%2F1", null);
        await Assert.ThrowsAsync<WalandValidationException>(
            () => _manager.DeleteWebhookAsync("s 1", " ", Token));
    }

    [Fact]
    public void AcceptsOnlyTheRightWebhookSignature()
    {
        const string secret = "whsec_0123456789abcdef";
        const string body = """{"event":"message.received","text":"হ্যালো"}""";
        const string signature = "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305";

        Assert.True(WebhookSignature.Verify(body, signature, secret));
        Assert.True(WebhookSignature.Verify(Encoding.UTF8.GetBytes(body), signature, secret));
        Assert.False(WebhookSignature.Verify(body + " ", signature, secret));
        Assert.False(WebhookSignature.Verify(body, signature, "another secret"));
        foreach (var wrong in new[] { null, "", "sha256=", signature[7..], signature + "0" })
        {
            Assert.False(WebhookSignature.Verify(body, wrong, secret));
        }
        Assert.Throws<WalandValidationException>(() => WebhookSignature.Verify(body, signature, ""));
    }

    [Fact]
    public async Task ManagesSessions()
    {
        const string sessions = "https://api.waland.dev/v1/sessions";
        _api.Answer = """{"id":"s1","status":"ready","pushName":"Shop"}""";
        Assert.Equal("Shop", (await _manager.CreateSessionAsync("client-a", Token)).PushName);
        _api.AssertSent("POST", sessions, """{"name":"client-a"}""");
        Assert.Equal("ready", (await _manager.GetSessionAsync("s1", Token)).Status);
        _api.AssertSent("GET", $"{sessions}/s1", null);

        _api.Answer = """{"url":"https://x","expiresAt":"2026-05-24T10:00:00Z"}""";
        await _manager.CreateConnectLinkAsync("s1", cancellationToken: Token);
        _api.AssertSent("POST", $"{sessions}/s1/connect-link", "{}");
        Assert.Equal("https://x", (await _manager.CreateConnectLinkAsync("s1", 60, Token)).Url);
        _api.AssertSent("POST", $"{sessions}/s1/connect-link", """{"expiresInMinutes":60}""");

        _api.Answer = """{"id":"w1","secret":"shh","events":["message.read"]}""";
        var webhook = await _manager.CreateWebhookAsync(
            "s1", new() { Url = "https://example.com", Events = [WebhookEvent.MessageRead] }, Token);
        _api.AssertSent(
            "POST", $"{sessions}/s1/webhooks", """{"url":"https://example.com","events":["message.read"]}""");
        Assert.Equal("shh", webhook.Secret);
        Assert.Equal(["message.read"], webhook.Events);
    }

    [Theory]
    [InlineData(401, """{"statusCode":401,"message":"Bad key","error":"No"}""", "Bad key", "No")]
    [InlineData(400, """{"message":["a is wrong","b is wrong"]}""", "a is wrong; b is wrong", null)]
    [InlineData(502, "<h1>Bad gateway</h1>", "<h1>Bad gateway</h1>", null)]
    [InlineData(500, "", "Request failed with status 500", null)]
    [InlineData(200, "not json", "The API sent a response this SDK can't read", null)]
    public async Task ReadsApiErrors(int status, string body, string message, string? error)
    {
        (_api.Status, _api.Answer) = (status, body);
        var exception = await Assert.ThrowsAsync<WalandException>(
            () => _client.CheckNumberAsync("1", Token));
        Assert.Equal((status, message, error), (exception.StatusCode, exception.Message, exception.Error));
        Assert.Equal(body, exception.Body);
    }

    [Fact]
    public async Task TellsATimeoutFromACancellation()
    {
        _api.Delay = TimeSpan.FromSeconds(5);
        var client = new WalandClient(
            "k", "s", new() { HttpClient = new HttpClient(_api), Timeout = TimeSpan.FromMilliseconds(50) });
        var exception = await Assert.ThrowsAsync<WalandException>(() => client.CheckNumberAsync("1", Token));
        Assert.Equal(408, exception.StatusCode);

        using var cancelled = new CancellationTokenSource(50);
        await Assert.ThrowsAnyAsync<OperationCanceledException>(
            () => _client.CheckNumberAsync("1", cancelled.Token));
    }

    private sealed class FakeApi : HttpMessageHandler
    {
        public int Status { get; set; } = 200;
        public string Answer { get; set; } = "{}";
        public TimeSpan Delay { get; set; }
        public HttpRequestMessage? Request { get; private set; }
        private string? _body;

        protected override async Task<HttpResponseMessage> SendAsync(
            HttpRequestMessage request, CancellationToken cancellationToken)
        {
            Request = request;
            _body = request.Content is null
                ? null
                : await request.Content.ReadAsStringAsync(cancellationToken);
            await Task.Delay(Delay, cancellationToken);
            return new HttpResponseMessage((HttpStatusCode)Status)
            {
                Content = new StringContent(Answer, Encoding.UTF8, "application/json"),
            };
        }

        public void AssertSent(string method, string url, string? body)
        {
            Assert.Equal((method, url), (Request!.Method.Method, Request.RequestUri!.AbsoluteUri));
            Assert.True(
                body is null
                    ? _body is null
                    : JsonNode.DeepEquals(JsonNode.Parse(body), JsonNode.Parse(_body!)),
                $"Sent {_body}");
        }
    }
}
