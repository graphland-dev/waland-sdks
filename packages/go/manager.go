package waland

import (
	"context"
	"net/http"
	"net/url"
	"strings"
)

// Manager sets up sessions for other people, e.g. an agency connecting its
// clients' numbers. It is not tied to one session, so it also creates the first
// one.
//
// The API key needs the sessions:manage permission, and webhooks:manage for
// the webhook methods.
type Manager struct {
	transport *transport
}

func NewManager(apiKey string, options *ClientOptions) (*Manager, error) {
	if err := requireNonEmpty(apiKey, "apiKey"); err != nil {
		return nil, err
	}

	return &Manager{transport: newTransport(apiKey, options)}, nil
}

func (m *Manager) CreateSession(ctx context.Context, params CreateSessionParams) (Session, error) {
	if err := requireNonEmpty(params.Name, "name"); err != nil {
		return Session{}, err
	}

	payload := map[string]string{
		"name": strings.TrimSpace(params.Name),
	}

	var result Session
	if err := m.transport.do(ctx, http.MethodPost, "/v1/sessions", payload, nil, &result); err != nil {
		return Session{}, err
	}

	return result, nil
}

func (m *Manager) GetSession(ctx context.Context, sessionID string) (Session, error) {
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return Session{}, err
	}

	var result Session
	if err := m.transport.do(ctx, http.MethodGet, sessionPath(sessionID), nil, nil, &result); err != nil {
		return Session{}, err
	}

	return result, nil
}

// CreateConnectLink creates a page where someone else can scan the QR code. It
// replaces the session's previous link.
func (m *Manager) CreateConnectLink(ctx context.Context, sessionID string, params CreateConnectLinkParams) (ConnectLink, error) {
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return ConnectLink{}, err
	}

	var result ConnectLink
	if err := m.transport.do(ctx, http.MethodPost, sessionPath(sessionID)+"/connect-link", params, nil, &result); err != nil {
		return ConnectLink{}, err
	}

	return result, nil
}

// CreateWebhook registers a webhook. Its Secret is only returned here, so store
// it.
func (m *Manager) CreateWebhook(ctx context.Context, sessionID string, params CreateWebhookParams) (Webhook, error) {
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return Webhook{}, err
	}
	if err := requireNonEmpty(params.URL, "url"); err != nil {
		return Webhook{}, err
	}

	var result Webhook
	if err := m.transport.do(ctx, http.MethodPost, sessionPath(sessionID)+"/webhooks", params, nil, &result); err != nil {
		return Webhook{}, err
	}

	return result, nil
}

// ListWebhooks returns a session's webhooks, without their secrets.
func (m *Manager) ListWebhooks(ctx context.Context, sessionID string) ([]Webhook, error) {
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return nil, err
	}

	var result []Webhook
	if err := m.transport.do(ctx, http.MethodGet, sessionPath(sessionID)+"/webhooks", nil, nil, &result); err != nil {
		return nil, err
	}

	return result, nil
}

func (m *Manager) DeleteWebhook(ctx context.Context, sessionID, webhookID string) error {
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return err
	}
	if err := requireNonEmpty(webhookID, "webhookId"); err != nil {
		return err
	}

	path := sessionPath(sessionID) + "/webhooks/" + url.PathEscape(strings.TrimSpace(webhookID))

	return m.transport.do(ctx, http.MethodDelete, path, nil, nil, nil)
}
