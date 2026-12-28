package waland

import (
	"context"
	"net/http"
	"testing"
)

func TestNewManagerRequiresAPIKey(t *testing.T) {
	if _, err := NewManager(" ", nil); err == nil {
		t.Fatalf("expected error for empty api key")
	}
}

func TestManagerSessions(t *testing.T) {
	got, options := newRecordingServer(t, `{"id":"session-1","name":"client-a","status":"ready","phone":null}`)
	manager, err := NewManager(testAPIKey, options)
	if err != nil {
		t.Fatalf("NewManager failed: %v", err)
	}

	created, err := manager.CreateSession(context.Background(), CreateSessionParams{Name: "client-a"})
	if err != nil {
		t.Fatalf("CreateSession failed: %v", err)
	}
	got.expect(t, http.MethodPost, "/v1/sessions", `{"name":"client-a"}`)
	if got.header.Get("Authorization") != "Bearer "+testAPIKey {
		t.Fatalf("unexpected auth header")
	}
	if got.header.Get("User-Agent") != "waland-go/"+sdkVersion {
		t.Fatalf("unexpected user agent: %s", got.header.Get("User-Agent"))
	}
	if created.ID != "session-1" || created.Status != SessionStatusReady {
		t.Fatalf("unexpected session: %#v", created)
	}

	if _, err := manager.GetSession(context.Background(), "session 1"); err != nil {
		t.Fatalf("GetSession failed: %v", err)
	}
	got.expect(t, http.MethodGet, "/v1/sessions/session%201", "")
}

func TestManagerCreateConnectLink(t *testing.T) {
	got, options := newRecordingServer(t, `{"url":"https://example.com/connect","expiresAt":"2026-05-24T10:00:00.000Z"}`)
	manager, _ := NewManager(testAPIKey, options)

	for body, params := range map[string]CreateConnectLinkParams{
		`{}`:                      {},
		`{"expiresInMinutes":60}`: {ExpiresInMinutes: 60},
	} {
		link, err := manager.CreateConnectLink(context.Background(), "session-1", params)
		if err != nil {
			t.Fatalf("CreateConnectLink failed: %v", err)
		}
		got.expect(t, http.MethodPost, "/v1/sessions/session-1/connect-link", body)
		if link.URL != "https://example.com/connect" {
			t.Fatalf("unexpected link: %#v", link)
		}
	}
}

func TestManagerCreateWebhook(t *testing.T) {
	got, options := newRecordingServer(t, `{"id":"hook-1","events":["session.connected"],"secret":"shown-once"}`)
	manager, _ := NewManager(testAPIKey, options)

	webhook, err := manager.CreateWebhook(context.Background(), "session-1", CreateWebhookParams{
		URL:    "https://example.com/hook",
		Events: []WebhookEvent{WebhookEventSessionConnected},
	})
	if err != nil {
		t.Fatalf("CreateWebhook failed: %v", err)
	}
	got.expect(t, http.MethodPost, "/v1/sessions/session-1/webhooks", `{"url":"https://example.com/hook","events":["session.connected"]}`)
	if webhook.Secret != "shown-once" {
		t.Fatalf("unexpected webhook: %#v", webhook)
	}
}

func TestManagerRejectsEmptySessionID(t *testing.T) {
	manager, _ := NewManager(testAPIKey, nil)

	if _, err := manager.GetSession(context.Background(), ""); err == nil {
		t.Fatalf("expected validation error")
	}
}
