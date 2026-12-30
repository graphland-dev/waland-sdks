package waland

import (
	"context"
	"net/http"
	"net/url"
	"strings"
)

type HTTPDoer interface {
	Do(req *http.Request) (*http.Response, error)
}

type Client struct {
	sessionID string
	transport *transport
}

func NewClient(apiKey, sessionID string, options *ClientOptions) (*Client, error) {
	if err := requireNonEmpty(apiKey, "apiKey"); err != nil {
		return nil, err
	}
	if err := requireNonEmpty(sessionID, "sessionId"); err != nil {
		return nil, err
	}

	return &Client{
		sessionID: strings.TrimSpace(sessionID),
		transport: newTransport(apiKey, options),
	}, nil
}

func (c *Client) SendMessage(ctx context.Context, params SendMessageParams) (SendMessageResult, error) {
	if err := validateSendMessageParams(params); err != nil {
		return SendMessageResult{}, err
	}

	payload := map[string]interface{}{
		"chatId": strings.TrimSpace(params.ChatID),
	}

	if text := strings.TrimSpace(params.Text); text != "" {
		payload["text"] = text
	}
	if mediaURL := strings.TrimSpace(params.MediaURL); mediaURL != "" {
		payload["mediaUrl"] = mediaURL
	}
	if mediaFilename := strings.TrimSpace(params.MediaFilename); mediaFilename != "" {
		payload["mediaFilename"] = mediaFilename
	}
	if params.Location != nil {
		payload["location"] = params.Location
	}
	if params.Contact != nil {
		payload["contact"] = params.Contact
	}
	if params.Poll != nil {
		payload["poll"] = params.Poll
	}
	if replyTo := strings.TrimSpace(params.ReplyTo); replyTo != "" {
		payload["replyTo"] = replyTo
	}

	headers := map[string]string{}
	if key := strings.TrimSpace(params.IdempotencyKey); key != "" {
		headers["Idempotency-Key"] = key
	}

	var result SendMessageResult
	if err := c.transport.do(ctx, http.MethodPost, sessionPath(c.sessionID)+"/send", payload, headers, &result); err != nil {
		return SendMessageResult{}, err
	}

	return result, nil
}

// SendOTP sends a one-time code that you generated, in a ready-made message.
func (c *Client) SendOTP(ctx context.Context, params SendOTPParams) (SendOTPResult, error) {
	params.ChatID = strings.TrimSpace(params.ChatID)
	params.OTP = strings.TrimSpace(params.OTP)
	if err := requireNonEmpty(params.ChatID, "chatId"); err != nil {
		return SendOTPResult{}, err
	}
	if err := requireNonEmpty(params.OTP, "otp"); err != nil {
		return SendOTPResult{}, err
	}
	if err := requireNonEmpty(params.BrandIdentifier, "brandIdentifier"); err != nil {
		return SendOTPResult{}, err
	}

	headers := map[string]string{}
	if params.IdempotencyKey != "" {
		if err := requireNonEmpty(params.IdempotencyKey, "idempotencyKey"); err != nil {
			return SendOTPResult{}, err
		}
		headers["Idempotency-Key"] = strings.TrimSpace(params.IdempotencyKey)
	}

	var result SendOTPResult
	if err := c.transport.do(ctx, http.MethodPost, sessionPath(c.sessionID)+"/send-otp", params, headers, &result); err != nil {
		return SendOTPResult{}, err
	}

	return result, nil
}

func (c *Client) CheckNumber(ctx context.Context, params CheckNumberParams) (CheckNumberResult, error) {
	if err := validateCheckNumberParams(params); err != nil {
		return CheckNumberResult{}, err
	}

	payload := map[string]string{
		"phone": strings.TrimSpace(params.Number),
	}

	var result CheckNumberResult
	if err := c.transport.do(ctx, http.MethodPost, sessionPath(c.sessionID)+"/check-whatsapp-number", payload, nil, &result); err != nil {
		return CheckNumberResult{}, err
	}

	return result, nil
}

// StartReverseOTP starts a verification that the user completes by sending you
// a WhatsApp message.
func (c *Client) StartReverseOTP(ctx context.Context, params StartReverseOTPParams) (StartReverseOTPResult, error) {
	if err := requireNonEmpty(params.BrandIdentifier, "brandIdentifier"); err != nil {
		return StartReverseOTPResult{}, err
	}
	if err := requireNonEmpty(params.ExpectedPhone, "expectedPhone"); err != nil {
		return StartReverseOTPResult{}, err
	}

	var result StartReverseOTPResult
	if err := c.transport.do(ctx, http.MethodPost, sessionPath(c.sessionID)+"/reverse-otp", params, nil, &result); err != nil {
		return StartReverseOTPResult{}, err
	}

	return result, nil
}

// GetReverseOTP returns a verification's status. The API allows one check every
// 2 seconds.
func (c *Client) GetReverseOTP(ctx context.Context, id string) (ReverseOTP, error) {
	if err := requireNonEmpty(id, "id"); err != nil {
		return ReverseOTP{}, err
	}

	path := sessionPath(c.sessionID) + "/reverse-otp/" + url.PathEscape(strings.TrimSpace(id))

	var result ReverseOTP
	if err := c.transport.do(ctx, http.MethodGet, path, nil, nil, &result); err != nil {
		return ReverseOTP{}, err
	}

	return result, nil
}

func validateSendMessageParams(params SendMessageParams) error {
	if err := requireNonEmpty(params.ChatID, "chatId"); err != nil {
		return err
	}

	text := strings.TrimSpace(params.Text)
	mediaURL := strings.TrimSpace(params.MediaURL)
	kinds := 0
	for _, isSet := range []bool{
		text != "" || mediaURL != "",
		params.Location != nil,
		params.Contact != nil,
		params.Poll != nil,
	} {
		if isSet {
			kinds++
		}
	}
	if kinds != 1 {
		return &ValidationError{Message: "Provide exactly one of: text and/or mediaUrl, location, contact, or poll"}
	}

	if mediaURL != "" {
		parsed, err := url.Parse(mediaURL)
		if err != nil || parsed.Host == "" {
			return &ValidationError{Message: "mediaUrl must be a valid URL"}
		}
		if !strings.HasPrefix(parsed.Scheme, "http") {
			return &ValidationError{Message: "mediaUrl must include a protocol (http or https)"}
		}
	}

	if params.MediaFilename != "" && strings.TrimSpace(params.MediaFilename) == "" {
		return &ValidationError{Message: "mediaFilename cannot be empty"}
	}

	if params.IdempotencyKey != "" && strings.TrimSpace(params.IdempotencyKey) == "" {
		return &ValidationError{Message: "idempotencyKey cannot be empty"}
	}

	return nil
}

func validateCheckNumberParams(params CheckNumberParams) error {
	return requireNonEmpty(params.Number, "number")
}
