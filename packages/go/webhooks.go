package waland

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"strings"
)

// VerifyWebhookSignature reports whether a webhook delivery came from Waland.
//
// rawBody is the body exactly as received, because re-encoded JSON gives another
// signature. signature is the X-Waland-Signature header, and secret is the
// webhook's signing secret. Answer with a 401 when it returns false.
//
// An empty secret is always false, because anyone can sign with it.
func VerifyWebhookSignature(rawBody []byte, signature, secret string) bool {
	if strings.TrimSpace(secret) == "" {
		return false
	}

	mac := hmac.New(sha256.New, []byte(secret))
	mac.Write(rawBody)
	expected := "sha256=" + hex.EncodeToString(mac.Sum(nil))

	return hmac.Equal([]byte(expected), []byte(signature))
}
