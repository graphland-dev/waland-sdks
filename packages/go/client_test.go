package waland

import (
	"context"
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

const (
	testAPIKey    = "waland_test_key"
	testSessionID = "session-abc123"
)

func TestNewClientRequiresCredentials(t *testing.T) {
	if _, err := NewClient("", testSessionID, nil); err == nil {
		t.Fatalf("expected error for empty api key")
	}

	if _, err := NewClient(testAPIKey, "", nil); err == nil {
		t.Fatalf("expected error for empty session ID")
	}
}

func TestSendTextMessage(t *testing.T) {
	t.Parallel()

	var gotAuth string
	var gotBody map[string]interface{}

	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/v1/sessions/session-abc123/send" {
			t.Fatalf("unexpected path: %s", r.URL.Path)
		}

		gotAuth = r.Header.Get("Authorization")
		body, _ := io.ReadAll(r.Body)
		_ = json.Unmarshal(body, &gotBody)

		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusCreated)
		_, _ = w.Write([]byte(`{"id":"log-id","sessionId":"session-abc123","organizationId":"org-id","chatId":"8801712345678@s.whatsapp.net","type":"text","text":"Hello","mediaUrl":null,"status":"sent","messageId":"wa-msg-id","error":null,"deliveredAt":"2026-05-24T10:00:01.000Z","readAt":null,"createdAt":"2026-05-24T10:00:00.000Z"}`))
	}))
	defer server.Close()

	client, err := NewClient(testAPIKey, testSessionID, &ClientOptions{BaseURL: server.URL})
	if err != nil {
		t.Fatalf("NewClient failed: %v", err)
	}

	result, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID: "8801712345678@s.whatsapp.net",
		Text:   "Hello",
	})
	if err != nil {
		t.Fatalf("SendMessage failed: %v", err)
	}

	if gotAuth != "Bearer "+testAPIKey {
		t.Fatalf("unexpected auth header: %s", gotAuth)
	}
	if gotBody["chatId"] != "8801712345678@s.whatsapp.net" || gotBody["text"] != "Hello" {
		t.Fatalf("unexpected request body: %#v", gotBody)
	}
	if result.Status != SmsLogStatusSent {
		t.Fatalf("unexpected status: %s", result.Status)
	}
	if result.Type != MessageTypeText || result.DeliveredAt == nil || result.ReadAt != nil {
		t.Fatalf("unexpected type or receipts: %#v", result)
	}
}

func TestSendMediaMessage(t *testing.T) {
	t.Parallel()

	var gotBody map[string]interface{}

	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		_ = json.Unmarshal(body, &gotBody)

		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusCreated)
		_, _ = w.Write([]byte(`{"id":"log-id","sessionId":"session-abc123","organizationId":"org-id","chatId":"8801712345678@s.whatsapp.net","text":"Caption","mediaUrl":"https://example.com/photo.jpg","status":"sent","messageId":"wa-msg-id","error":null,"createdAt":"2026-05-24T10:00:00.000Z"}`))
	}))
	defer server.Close()

	client, _ := NewClient(testAPIKey, testSessionID, &ClientOptions{BaseURL: server.URL})
	_, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID:        "8801712345678@s.whatsapp.net",
		Text:          "Caption",
		MediaURL:      "https://example.com/photo.jpg",
		MediaFilename: "photo.jpg",
	})
	if err != nil {
		t.Fatalf("SendMessage failed: %v", err)
	}

	if gotBody["mediaUrl"] != "https://example.com/photo.jpg" {
		t.Fatalf("missing mediaUrl: %#v", gotBody)
	}
	if gotBody["mediaFilename"] != "photo.jpg" {
		t.Fatalf("missing mediaFilename: %#v", gotBody)
	}
}

func TestRejectsEmptyChatID(t *testing.T) {
	client, _ := NewClient(testAPIKey, testSessionID, nil)

	_, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID: " ",
		Text:   "Hi",
	})
	if _, ok := err.(*ValidationError); !ok {
		t.Fatalf("expected ValidationError, got %T", err)
	}
}

func TestRejectsMissingTextAndMedia(t *testing.T) {
	client, _ := NewClient(testAPIKey, testSessionID, nil)

	_, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID: "8801712345678@s.whatsapp.net",
	})
	if err == nil {
		t.Fatalf("expected validation error")
	}
}

func TestReturnsAPIError(t *testing.T) {
	t.Parallel()

	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusUnauthorized)
		_, _ = w.Write([]byte(`{"statusCode":401,"message":"Invalid or missing org API key","error":"Unauthorized"}`))
	}))
	defer server.Close()

	client, _ := NewClient(testAPIKey, testSessionID, &ClientOptions{BaseURL: server.URL})
	_, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID: "8801712345678@s.whatsapp.net",
		Text:   "Hi",
	})
	if err == nil {
		t.Fatalf("expected API error")
	}

	apiErr, ok := err.(*APIError)
	if !ok {
		t.Fatalf("expected APIError, got %T", err)
	}
	if apiErr.StatusCode != 401 {
		t.Fatalf("unexpected status code: %d", apiErr.StatusCode)
	}
	if apiErr.Message != "Invalid or missing org API key" {
		t.Fatalf("unexpected message: %s", apiErr.Message)
	}
}

func TestCheckNumber(t *testing.T) {
	t.Parallel()

	var gotBody map[string]interface{}

	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/v1/sessions/session-abc123/check-whatsapp-number" {
			t.Fatalf("unexpected path: %s", r.URL.Path)
		}

		body, _ := io.ReadAll(r.Body)
		_ = json.Unmarshal(body, &gotBody)

		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte(`{"jid":"8801712345678@s.whatsapp.net","exists":true}`))
	}))
	defer server.Close()

	client, _ := NewClient(testAPIKey, testSessionID, &ClientOptions{BaseURL: server.URL})
	result, err := client.CheckNumber(context.Background(), CheckNumberParams{Number: "8801712345678"})
	if err != nil {
		t.Fatalf("CheckNumber failed: %v", err)
	}

	if gotBody["phone"] != "8801712345678" {
		t.Fatalf("unexpected request body: %#v", gotBody)
	}
	if result.Exists == nil || !*result.Exists {
		t.Fatalf("expected exists=true, got %#v", result.Exists)
	}
}

func TestCheckNumberRequiresNumber(t *testing.T) {
	client, _ := NewClient(testAPIKey, testSessionID, nil)

	_, err := client.CheckNumber(context.Background(), CheckNumberParams{Number: " "})
	if err == nil {
		t.Fatalf("expected validation error")
	}
	if _, ok := err.(*ValidationError); !ok {
		t.Fatalf("expected ValidationError, got %T", err)
	}
}

// recordedRequest is what a recording server last received.
type recordedRequest struct {
	method string
	path   string
	header http.Header
	body   string
}

func newRecordingServer(t *testing.T, response string) (*recordedRequest, *ClientOptions) {
	t.Helper()

	got := &recordedRequest{}
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		*got = recordedRequest{method: r.Method, path: r.URL.EscapedPath(), header: r.Header, body: string(body)}
		_, _ = w.Write([]byte(response))
	}))
	t.Cleanup(server.Close)

	return got, &ClientOptions{BaseURL: server.URL}
}

func (r *recordedRequest) expect(t *testing.T, method, path, body string) {
	t.Helper()

	if r.method != method || r.path != path {
		t.Fatalf("unexpected request: %s %s", r.method, r.path)
	}
	if r.body != body {
		t.Fatalf("unexpected body: %s", r.body)
	}
}

func TestSendMessageContent(t *testing.T) {
	cases := map[string]struct {
		params SendMessageParams
		body   string
	}{
		"local phone": {
			SendMessageParams{ChatID: "01712345678", Text: "Hi"},
			`{"chatId":"01712345678","text":"Hi"}`,
		},
		"international phone": {
			SendMessageParams{ChatID: "+8801712345678", Text: "Hi"},
			`{"chatId":"+8801712345678","text":"Hi"}`,
		},
		"location": {
			SendMessageParams{ChatID: "01712345678", Location: &MessageLocation{Latitude: 23.5, Name: "Gulshan"}},
			`{"chatId":"01712345678","location":{"latitude":23.5,"longitude":0,"name":"Gulshan"}}`,
		},
		"contact": {
			SendMessageParams{ChatID: "01712345678", Contact: &MessageContact{Name: "Support", Phone: "01812345678"}},
			`{"chatId":"01712345678","contact":{"name":"Support","phone":"01812345678"}}`,
		},
		"poll reply": {
			SendMessageParams{ChatID: "01712345678", Poll: &MessagePoll{Question: "When?", Options: []string{"AM", "PM"}}, ReplyTo: "88017@s.whatsapp.net_3EB0"},
			`{"chatId":"01712345678","poll":{"question":"When?","options":["AM","PM"]},"replyTo":"88017@s.whatsapp.net_3EB0"}`,
		},
	}

	for name, tc := range cases {
		t.Run(name, func(t *testing.T) {
			got, options := newRecordingServer(t, `{}`)
			client, _ := NewClient(testAPIKey, testSessionID, options)

			if _, err := client.SendMessage(context.Background(), tc.params); err != nil {
				t.Fatalf("SendMessage failed: %v", err)
			}

			got.expect(t, http.MethodPost, "/v1/sessions/session-abc123/send", tc.body)
			if _, ok := got.header["Idempotency-Key"]; ok {
				t.Fatalf("unexpected Idempotency-Key header")
			}
		})
	}
}

func TestRejectsMoreThanOneContentKind(t *testing.T) {
	client, _ := NewClient(testAPIKey, testSessionID, nil)

	_, err := client.SendMessage(context.Background(), SendMessageParams{
		ChatID:   "01712345678",
		Text:     "Hi",
		Location: &MessageLocation{},
	})
	if _, ok := err.(*ValidationError); !ok {
		t.Fatalf("expected ValidationError, got %T", err)
	}
}

func TestIdempotencyKey(t *testing.T) {
	got, options := newRecordingServer(t, `{}`)
	client, _ := NewClient(testAPIKey, testSessionID, options)
	params := SendMessageParams{ChatID: "01712345678", Text: "Hi", IdempotencyKey: "order-42"}

	if _, err := client.SendMessage(context.Background(), params); err != nil {
		t.Fatalf("SendMessage failed: %v", err)
	}
	if key := got.header.Get("Idempotency-Key"); key != "order-42" {
		t.Fatalf("unexpected Idempotency-Key: %q", key)
	}
	got.expect(t, http.MethodPost, "/v1/sessions/session-abc123/send", `{"chatId":"01712345678","text":"Hi"}`)

	params.IdempotencyKey = " "
	if _, err := client.SendMessage(context.Background(), params); err == nil {
		t.Fatalf("expected validation error for a blank key")
	}
}

func TestReverseOTP(t *testing.T) {
	got, options := newRecordingServer(t, `{"id":"otp-1","status":"verified","waLink":"https://wa.me/1","phone":"8801712345678","failureReason":null}`)
	client, _ := NewClient(testAPIKey, testSessionID, options)

	started, err := client.StartReverseOTP(context.Background(), StartReverseOTPParams{
		BrandIdentifier: "Acme",
		Lang:            OTPLangEN,
		ExpectedPhone:   "8801712345678",
		Reference:       "login-829",
	})
	if err != nil {
		t.Fatalf("StartReverseOTP failed: %v", err)
	}
	got.expect(t, http.MethodPost, "/v1/sessions/session-abc123/reverse-otp", `{"brandIdentifier":"Acme","lang":"en","expectedPhone":"8801712345678","reference":"login-829"}`)
	if started.WaLink != "https://wa.me/1" {
		t.Fatalf("unexpected result: %#v", started)
	}

	status, err := client.GetReverseOTP(context.Background(), "otp-1")
	if err != nil {
		t.Fatalf("GetReverseOTP failed: %v", err)
	}
	got.expect(t, http.MethodGet, "/v1/sessions/session-abc123/reverse-otp/otp-1", "")
	if status.Status != ReverseOTPStatusVerified || status.Phone == nil || status.FailureReason != nil {
		t.Fatalf("unexpected status: %#v", status)
	}
}
