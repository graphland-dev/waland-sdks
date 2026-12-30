package waland

import (
	"context"
	"net/http"
	"testing"
)

func TestVerifyWebhookSignature(t *testing.T) {
	const (
		secret    = "whsec_0123456789abcdef"
		body      = `{"event":"message.received","text":"হ্যালো"}`
		signature = "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305"
	)

	if !VerifyWebhookSignature([]byte(body), signature, secret) {
		t.Fatalf("expected the signature to be accepted")
	}

	for name, args := range map[string][3]string{
		"changed body":     {body + " ", signature, secret},
		"other secret":     {body, signature, "another secret"},
		"empty secret":     {body, signature, ""},
		"no signature":     {body, "", secret},
		"no prefix":        {body, signature[7:], secret},
		"too long":         {body, signature + "0", secret},
		"signed with \"\"": {"", "sha256=b613679a0814d9ec772f95d778c35fc5ff1697c493715653c6c712144292c5ad", ""},
	} {
		if VerifyWebhookSignature([]byte(args[0]), args[1], args[2]) {
			t.Errorf("%s: expected the signature to be rejected", name)
		}
	}
}

func TestManagerListsAndDeletesWebhooks(t *testing.T) {
	got, options := newRecordingServer(t, `[{"id":"hook-1","hasSecret":true}]`)
	manager, _ := NewManager(testAPIKey, options)

	webhooks, err := manager.ListWebhooks(context.Background(), "session 1")
	if err != nil {
		t.Fatalf("ListWebhooks failed: %v", err)
	}
	got.expect(t, http.MethodGet, "/v1/sessions/session%201/webhooks", "")
	if len(webhooks) != 1 || webhooks[0].ID != "hook-1" {
		t.Fatalf("unexpected webhooks: %#v", webhooks)
	}

	got, options = newRecordingServer(t, "")
	manager, _ = NewManager(testAPIKey, options)
	if err := manager.DeleteWebhook(context.Background(), "session-1", "hook/1"); err != nil {
		t.Fatalf("DeleteWebhook failed: %v", err)
	}
	got.expect(t, http.MethodDelete, "/v1/sessions/session-1/webhooks/hook%2F1", "")

	if err := manager.DeleteWebhook(context.Background(), "session-1", " "); err == nil {
		t.Fatalf("expected validation error")
	}
}

func TestSendOTP(t *testing.T) {
	got, options := newRecordingServer(t, `{"id":"log-1","status":"sent","templateIndex":3,"lang":"en"}`)
	client, _ := NewClient(testAPIKey, "session-1", options)
	first := 0
	params := SendOTPParams{
		ChatID:          "880",
		OTP:             "048291",
		BrandIdentifier: "Acme",
		Lang:            OTPLangEN,
		TemplateIndex:   &first,
		IdempotencyKey:  "login-829",
	}

	result, err := client.SendOTP(context.Background(), params)
	if err != nil {
		t.Fatalf("SendOTP failed: %v", err)
	}
	got.expect(t, http.MethodPost, "/v1/sessions/session-1/send-otp", `{"chatId":"880","otp":"048291","brandIdentifier":"Acme","lang":"en","templateIndex":0}`)
	if got.header.Get("Idempotency-Key") != "login-829" {
		t.Fatalf("missing idempotency key")
	}
	if result.ID != "log-1" || result.TemplateIndex != 3 || result.Lang != OTPLangEN {
		t.Fatalf("unexpected result: %#v", result)
	}

	params.OTP = " "
	if _, err := client.SendOTP(context.Background(), params); err == nil {
		t.Fatalf("expected validation error")
	}
}
