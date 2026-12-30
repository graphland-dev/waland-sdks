package waland

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/url"
	"strings"
	"time"
)

// sdkVersion must match node/package.json. `sdks:release` checks it.
const sdkVersion = "0.4.0"

// transport sends API requests for both Client and Manager.
type transport struct {
	apiKey  string
	baseURL string
	timeout time.Duration
	http    HTTPDoer
}

func newTransport(apiKey string, options *ClientOptions) *transport {
	baseURL := DefaultBaseURL
	timeout := 30 * time.Second
	var httpClient HTTPDoer

	if options != nil {
		if strings.TrimSpace(options.BaseURL) != "" {
			baseURL = strings.TrimSuffix(strings.TrimSpace(options.BaseURL), "/")
		}
		if options.Timeout > 0 {
			timeout = options.Timeout
		}
		if options.HTTPClient != nil {
			httpClient = options.HTTPClient
		}
	}

	if httpClient == nil {
		httpClient = &http.Client{Timeout: timeout}
	}

	return &transport{
		apiKey:  strings.TrimSpace(apiKey),
		baseURL: baseURL,
		timeout: timeout,
		http:    httpClient,
	}
}

// do sends payload as JSON (no body when nil) and decodes the response into
// result, unless result is nil.
func (t *transport) do(ctx context.Context, method, path string, payload interface{}, headers map[string]string, result interface{}) error {
	if ctx == nil {
		ctx = context.Background()
	}

	var body io.Reader
	if payload != nil {
		bodyBytes, err := json.Marshal(payload)
		if err != nil {
			return err
		}
		body = bytes.NewReader(bodyBytes)
	}

	req, err := http.NewRequestWithContext(ctx, method, t.baseURL+path, body)
	if err != nil {
		return err
	}

	req.Header.Set("Authorization", "Bearer "+t.apiKey)
	req.Header.Set("Accept", "application/json")
	req.Header.Set("User-Agent", "waland-go/"+sdkVersion)
	if payload != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	for name, value := range headers {
		req.Header.Set(name, value)
	}

	response, err := t.http.Do(req)
	if err != nil {
		if isTimeoutError(err) {
			message := fmt.Sprintf("Request timed out after %dms", t.timeout.Milliseconds())
			return &APIError{
				StatusCode: http.StatusRequestTimeout,
				Message:    message,
				ErrorType:  "Request Timeout",
				Body: APIErrorBody{
					StatusCode: http.StatusRequestTimeout,
					Message:    message,
					Error:      "Request Timeout",
				},
			}
		}
		return err
	}
	defer response.Body.Close()

	responseBody, err := io.ReadAll(response.Body)
	if err != nil {
		return err
	}

	if response.StatusCode < 200 || response.StatusCode >= 300 {
		normalized := normalizeErrorBody(response.StatusCode, parseJSONBody(responseBody, response.StatusCode))
		return &APIError{
			StatusCode: normalized.StatusCode,
			Message:    formatAPIMessage(normalized.Message, statusMessage(response.StatusCode)),
			ErrorType:  normalized.Error,
			Body:       normalized,
		}
	}

	if result == nil {
		return nil
	}
	return json.Unmarshal(responseBody, result)
}

// sessionPath is the prefix of every endpoint that belongs to a session.
func sessionPath(sessionID string) string {
	return "/v1/sessions/" + url.PathEscape(strings.TrimSpace(sessionID))
}

func requireNonEmpty(value, field string) error {
	if strings.TrimSpace(value) == "" {
		return &ValidationError{Message: field + " is required"}
	}
	return nil
}

func parseJSONBody(body []byte, statusCode int) map[string]interface{} {
	if len(body) == 0 {
		return map[string]interface{}{}
	}

	var payload map[string]interface{}
	if err := json.Unmarshal(body, &payload); err != nil {
		return map[string]interface{}{
			"statusCode": statusCode,
			"message":    string(body),
			"error":      "Error",
		}
	}
	return payload
}

func normalizeErrorBody(status int, payload map[string]interface{}) APIErrorBody {
	if _, ok := payload["statusCode"]; ok {
		statusCode := status
		if rawStatus, ok := payload["statusCode"].(float64); ok {
			statusCode = int(rawStatus)
		}

		message, hasMessage := payload["message"]
		if !hasMessage {
			message = statusMessage(status)
		}

		errorType := ""
		if rawError, ok := payload["error"].(string); ok {
			errorType = rawError
		}

		return APIErrorBody{
			StatusCode: statusCode,
			Message:    message,
			Error:      errorType,
		}
	}

	message := interface{}(statusMessage(status))
	if rawMessage, ok := payload["message"]; ok {
		message = rawMessage
	}

	return APIErrorBody{
		StatusCode: status,
		Message:    message,
		Error:      "Error",
	}
}

func statusMessage(status int) string {
	return fmt.Sprintf("Request failed with status %d", status)
}

func isTimeoutError(err error) bool {
	var netErr net.Error
	if errors.As(err, &netErr) {
		return netErr.Timeout()
	}

	if errors.Is(err, context.DeadlineExceeded) {
		return true
	}

	if errors.Is(err, context.Canceled) {
		return false
	}

	return false
}
