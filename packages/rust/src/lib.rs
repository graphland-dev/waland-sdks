use hmac::{Hmac, Mac};
use reqwest::Url;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::Sha256;
use std::time::Duration;
use thiserror::Error;

pub const DEFAULT_BASE_URL: &str = "https://api.waland.dev";

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SmsLogStatus {
    Pending,
    Sent,
    Failed,
}

/// Kind of message that was sent.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MessageType {
    Text,
    Media,
    Location,
    Contact,
    Poll,
    /// A value this SDK version doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OtpLang {
    Bn,
    En,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ReverseOtpStatus {
    Pending,
    Verified,
    Failed,
    Expired,
    /// A value this SDK version doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReverseOtpFailureReason {
    /// WhatsApp hid the sender's number.
    PhoneHidden,
    /// Someone other than `expected_phone` sent the code.
    PhoneMismatch,
    /// A value this SDK version doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum SessionStatus {
    Created,
    Disconnected,
    Initializing,
    QrReady,
    Authenticating,
    /// The number is connected.
    Ready,
    Failed,
    /// A value this SDK version doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebhookEvent {
    #[serde(rename = "message.received")]
    MessageReceived,
    #[serde(rename = "message.sent")]
    MessageSent,
    #[serde(rename = "message.delivered")]
    MessageDelivered,
    #[serde(rename = "message.read")]
    MessageRead,
    #[serde(rename = "message.failed")]
    MessageFailed,
    #[serde(rename = "session.connected")]
    SessionConnected,
    #[serde(rename = "session.disconnected")]
    SessionDisconnected,
    #[serde(rename = "reverse_otp.verified")]
    ReverseOtpVerified,
    /// A value this SDK version doesn't know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone)]
pub struct WalandClientOptions {
    pub base_url: Option<String>,
    pub timeout: Option<Duration>,
    pub http_client: Option<reqwest::Client>,
}

/// A text or media message. Use [`Message`] for locations, contacts, polls,
/// replies and idempotency keys.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageParams {
    /// Phone number (`01712345678`, `8801712345678` or `+8801712345678`) or
    /// WhatsApp JID (`8801712345678@s.whatsapp.net`, or `{groupId}@g.us`).
    pub chat_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_filename: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MessageLocation {
    pub latitude: f64,
    pub longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MessageContact {
    pub name: String,
    /// Phone number, e.g. `+8801712345678`.
    pub phone: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MessagePoll {
    pub question: String,
    /// 2 to 12 different options.
    pub options: Vec<String>,
    pub allow_multiple_answers: bool,
}

/// Any message Waland can send, for [`WalandClient::send`].
///
/// `chat_id` is a phone number (`01712345678`, `8801712345678` or
/// `+8801712345678`) or a WhatsApp JID (`8801712345678@s.whatsapp.net`, or
/// `{groupId}@g.us`).
///
/// ```
/// use waland::Message;
///
/// let message = Message::text("01712345678", "Your order has shipped")
///     .idempotency_key("order-42-shipped");
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    chat_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    location: Option<MessageLocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    contact: Option<MessageContact>,
    #[serde(skip_serializing_if = "Option::is_none")]
    poll: Option<MessagePoll>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_to: Option<String>,
    #[serde(skip)]
    idempotency_key: Option<String>,
}

impl Message {
    fn empty(chat_id: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            text: None,
            media_url: None,
            media_filename: None,
            location: None,
            contact: None,
            poll: None,
            reply_to: None,
            idempotency_key: None,
        }
    }

    pub fn text(chat_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            text: Some(text.into()),
            ..Self::empty(chat_id)
        }
    }

    /// Send the file at a public URL. For a caption or filename, convert a
    /// [`SendMessageParams`] with `Message::from` instead.
    pub fn media(chat_id: impl Into<String>, media_url: impl Into<String>) -> Self {
        Self {
            media_url: Some(media_url.into()),
            ..Self::empty(chat_id)
        }
    }

    pub fn location(chat_id: impl Into<String>, location: MessageLocation) -> Self {
        Self {
            location: Some(location),
            ..Self::empty(chat_id)
        }
    }

    pub fn contact(chat_id: impl Into<String>, contact: MessageContact) -> Self {
        Self {
            contact: Some(contact),
            ..Self::empty(chat_id)
        }
    }

    pub fn poll(chat_id: impl Into<String>, poll: MessagePoll) -> Self {
        Self {
            poll: Some(poll),
            ..Self::empty(chat_id)
        }
    }

    /// Quote an earlier message in this chat: `message_id` from a send result, or
    /// `message.id` from a `message.received` webhook.
    pub fn reply_to(mut self, message_id: impl Into<String>) -> Self {
        self.reply_to = Some(message_id.into());
        self
    }

    /// Unique ID for this message, sent as the `Idempotency-Key` header. Retrying
    /// with the same key within 24 hours returns the first result instead of
    /// sending again.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

impl From<SendMessageParams> for Message {
    fn from(params: SendMessageParams) -> Self {
        Self {
            text: params.text,
            media_url: params.media_url,
            media_filename: params.media_filename,
            ..Self::empty(params.chat_id)
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageResult {
    pub id: String,
    pub session_id: String,
    pub organization_id: String,
    /// Always a JID, even if you sent to a phone number.
    pub chat_id: String,
    #[serde(rename = "type")]
    pub message_type: Option<MessageType>,
    pub text: Option<String>,
    pub media_url: Option<String>,
    pub status: SmsLogStatus,
    pub message_id: Option<String>,
    pub error: Option<String>,
    /// When the message reached the phone (direct chats only).
    pub delivered_at: Option<String>,
    /// Stays `None` if the recipient turned off read receipts.
    pub read_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SendOtpParams {
    /// Same formats as [`SendMessageParams::chat_id`].
    pub chat_id: String,
    /// The code to send, 4 to 8 digits.
    pub otp: String,
    /// Brand name shown in the message, up to 50 characters.
    pub brand_identifier: String,
    pub lang: OtpLang,
    /// Always use this message template (from 0). Random when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_index: Option<u32>,
    /// Same as [`Message::idempotency_key`].
    #[serde(skip)]
    pub idempotency_key: Option<String>,
}

impl SendOtpParams {
    pub fn new(
        chat_id: impl Into<String>,
        otp: impl Into<String>,
        brand_identifier: impl Into<String>,
        lang: OtpLang,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            otp: otp.into(),
            brand_identifier: brand_identifier.into(),
            lang,
            template_index: None,
            idempotency_key: None,
        }
    }

    pub fn template_index(mut self, index: u32) -> Self {
        self.template_index = Some(index);
        self
    }

    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SendOtpResult {
    #[serde(flatten)]
    pub message: SendMessageResult,
    /// The message template that was used.
    pub template_index: u32,
    pub lang: OtpLang,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckNumberParams {
    /// Phone number or `…@s.whatsapp.net` JID. Groups are not supported.
    pub number: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct CheckNumberResult {
    /// Never returned by the API. Use `jid`.
    pub number: Option<String>,
    /// Never returned by the API. Use `jid`.
    pub chat_id: Option<String>,
    pub jid: Option<String>,
    /// Whether the number has a WhatsApp account.
    pub exists: Option<bool>,
    /// Never returned by the API. Use `exists`.
    pub is_whats_app: Option<bool>,
    /// Never returned by the API. Use `exists`.
    pub on_whats_app: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StartReverseOtpParams {
    /// Brand name shown in the message the user sends.
    pub brand_identifier: String,
    pub lang: OtpLang,
    /// The phone number to confirm. Only this number can verify.
    pub expected_phone: String,
    /// Your own ID, returned unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

impl StartReverseOtpParams {
    pub fn new(
        brand_identifier: impl Into<String>,
        lang: OtpLang,
        expected_phone: impl Into<String>,
    ) -> Self {
        Self {
            brand_identifier: brand_identifier.into(),
            lang,
            expected_phone: expected_phone.into(),
            reference: None,
        }
    }

    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct StartReverseOtpResult {
    pub id: String,
    pub status: ReverseOtpStatus,
    /// Open this on the phone, or show it as a QR code on a computer. It holds the
    /// code, so show it only to the user who started.
    pub wa_link: String,
    pub expires_at: String,
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ReverseOtp {
    pub id: String,
    pub status: ReverseOtpStatus,
    pub failure_reason: Option<ReverseOtpFailureReason>,
    /// The confirmed number; set only when verified.
    pub phone: Option<String>,
    pub verified_at: Option<String>,
    pub expires_at: String,
    pub reference: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Session {
    pub id: String,
    pub name: String,
    pub status: SessionStatus,
    pub phone: Option<String>,
    pub push_name: Option<String>,
    pub last_error: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ConnectLink {
    /// Anyone with this link can connect a phone until it expires or is used.
    pub url: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CreateWebhookParams {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Signing secret, at least 16 characters. Generated when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    /// Defaults to `message.received`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<WebhookEvent>>,
}

impl CreateWebhookParams {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            label: None,
            secret: None,
            events: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn secret(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }

    pub fn events(mut self, events: impl Into<Vec<WebhookEvent>>) -> Self {
        self.events = Some(events.into());
        self
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Webhook {
    pub id: String,
    pub url: String,
    pub label: Option<String>,
    pub enabled: bool,
    pub events: Vec<WebhookEvent>,
    pub has_secret: bool,
    pub secret_prefix: Option<String>,
    /// Signing secret, returned only when the webhook is created.
    pub secret: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ApiMessage {
    Single(String),
    Multiple(Vec<String>),
}

impl ApiMessage {
    fn fallback(status: u16) -> Self {
        Self::Single(format!("Request failed with status {status}"))
    }
}

impl std::fmt::Display for ApiMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Single(message) => write!(f, "{message}"),
            Self::Multiple(messages) => write!(f, "{}", messages.join("; ")),
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WalandApiErrorBody {
    pub status_code: u16,
    pub message: ApiMessage,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct WalandApiError {
    pub status_code: u16,
    pub message: String,
    pub error: Option<String>,
    pub body: WalandApiErrorBody,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
#[error("{message}")]
pub struct WalandValidationError {
    pub message: String,
}

#[derive(Debug, Error)]
pub enum WalandError {
    #[error(transparent)]
    Validation(#[from] WalandValidationError),
    #[error(transparent)]
    Api(#[from] WalandApiError),
    #[error(transparent)]
    Transport(#[from] reqwest::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Sends API requests for both `WalandClient` and `WalandManager`.
#[derive(Debug, Clone)]
struct Transport {
    api_key: String,
    base_url: String,
    timeout: Duration,
    http: reqwest::Client,
}

impl Transport {
    fn new(
        api_key: String,
        options: Option<WalandClientOptions>,
    ) -> Result<Self, WalandValidationError> {
        let base_url = options
            .as_ref()
            .and_then(|opts| opts.base_url.as_deref())
            .map(trim_trailing_slash)
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let timeout = options
            .as_ref()
            .and_then(|opts| opts.timeout)
            .unwrap_or(Duration::from_secs(30));

        let http = if let Some(client) = options.and_then(|opts| opts.http_client) {
            client
        } else {
            reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .map_err(|_| WalandValidationError {
                    message: "failed to initialize HTTP client".to_string(),
                })?
        };

        Ok(Self {
            api_key: api_key.trim().to_string(),
            base_url,
            timeout,
            http,
        })
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, WalandError> {
        self.send(self.http.get(self.url(path))).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, WalandError> {
        self.send(self.post_request(path, body)).await
    }

    fn post_request(&self, path: &str, body: &impl Serialize) -> reqwest::RequestBuilder {
        self.http
            .post(self.url(path))
            .header("Content-Type", "application/json")
            .json(body)
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    async fn send<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, WalandError> {
        let response = request
            .bearer_auth(&self.api_key)
            .header("Accept", "application/json")
            .header(
                "User-Agent",
                concat!("waland-rust/", env!("CARGO_PKG_VERSION")),
            )
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    let message = format!("Request timed out after {}ms", self.timeout.as_millis());
                    WalandError::Api(WalandApiError {
                        status_code: 408,
                        message: message.clone(),
                        error: Some("Request Timeout".to_string()),
                        body: WalandApiErrorBody {
                            status_code: 408,
                            message: ApiMessage::Single(message),
                            error: Some("Request Timeout".to_string()),
                        },
                    })
                } else {
                    WalandError::Transport(error)
                }
            })?;

        let status = response.status().as_u16();
        let payload: serde_json::Value = match response.text().await {
            Ok(text) if text.trim().is_empty() => serde_json::json!({}),
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|_| {
                serde_json::json!({
                    "statusCode": status,
                    "message": text,
                    "error": "Error"
                })
            }),
            Err(error) => return Err(WalandError::Transport(error)),
        };

        if !(200..300).contains(&status) {
            let body = normalize_error_body(status, payload);
            return Err(WalandError::Api(WalandApiError {
                status_code: body.status_code,
                message: body.message.to_string(),
                error: body.error.clone(),
                body,
            }));
        }

        serde_json::from_value(payload).map_err(WalandError::Json)
    }
}

#[derive(Debug, Clone)]
pub struct WalandClient {
    session_id: String,
    transport: Transport,
}

impl WalandClient {
    pub fn new(
        api_key: impl Into<String>,
        session_id: impl Into<String>,
        options: Option<WalandClientOptions>,
    ) -> Result<Self, WalandValidationError> {
        let api_key = api_key.into();
        let session_id = session_id.into();

        assert_non_empty(&api_key, "apiKey")?;
        assert_non_empty(&session_id, "sessionId")?;

        Ok(Self {
            session_id: session_id.trim().to_string(),
            transport: Transport::new(api_key, options)?,
        })
    }

    /// Send a text or media message. See [`send`](Self::send) for everything else.
    pub async fn send_message(
        &self,
        params: SendMessageParams,
    ) -> Result<SendMessageResult, WalandError> {
        self.send(params.into()).await
    }

    /// Send any kind of message.
    pub async fn send(&self, message: Message) -> Result<SendMessageResult, WalandError> {
        validate_message(&message)?;

        let body = Message {
            chat_id: message.chat_id.trim().to_string(),
            text: normalize_optional(message.text),
            media_url: normalize_optional(message.media_url),
            media_filename: normalize_optional(message.media_filename),
            reply_to: normalize_optional(message.reply_to),
            ..message
        };

        let path = format!("{}/send", session_path(&self.session_id));
        let mut request = self.transport.post_request(&path, &body);
        if let Some(key) = &body.idempotency_key {
            request = request.header("Idempotency-Key", key.trim());
        }

        self.transport.send(request).await
    }

    /// Send a one-time code that you generated, in a ready-made message.
    pub async fn send_otp(&self, params: SendOtpParams) -> Result<SendOtpResult, WalandError> {
        assert_non_empty(&params.chat_id, "chatId")?;
        assert_non_empty(&params.otp, "otp")?;
        assert_non_empty(&params.brand_identifier, "brandIdentifier")?;

        let body = SendOtpParams {
            chat_id: params.chat_id.trim().to_string(),
            otp: params.otp.trim().to_string(),
            ..params
        };
        let path = format!("{}/send-otp", session_path(&self.session_id));
        let mut request = self.transport.post_request(&path, &body);
        if let Some(key) = &body.idempotency_key {
            assert_non_empty(key, "idempotencyKey")?;
            request = request.header("Idempotency-Key", key.trim());
        }

        self.transport.send(request).await
    }

    pub async fn check_number(
        &self,
        params: CheckNumberParams,
    ) -> Result<CheckNumberResult, WalandError> {
        validate_check_number_params(&params)?;

        let path = format!("{}/check-whatsapp-number", session_path(&self.session_id));
        let body = serde_json::json!({ "phone": params.number.trim() });

        self.transport.post(&path, &body).await
    }

    /// Start a verification that the user completes by sending you a WhatsApp
    /// message.
    pub async fn start_reverse_otp(
        &self,
        params: StartReverseOtpParams,
    ) -> Result<StartReverseOtpResult, WalandError> {
        assert_non_empty(&params.brand_identifier, "brandIdentifier")?;
        assert_non_empty(&params.expected_phone, "expectedPhone")?;

        let path = format!("{}/reverse-otp", session_path(&self.session_id));

        self.transport.post(&path, &params).await
    }

    /// Get a verification's status. The API allows one check every 2 seconds.
    pub async fn get_reverse_otp(&self, id: &str) -> Result<ReverseOtp, WalandError> {
        assert_non_empty(id, "id")?;

        let path = format!(
            "{}/reverse-otp/{}",
            session_path(&self.session_id),
            urlencoding::encode(id.trim())
        );

        self.transport.get(&path).await
    }
}

/// Sets up sessions for other people, e.g. an agency connecting its clients'
/// numbers. Not tied to one session, so it also creates the first one.
///
/// The API key needs the `sessions:manage` permission, and `webhooks:manage` for
/// the webhook methods.
#[derive(Debug, Clone)]
pub struct WalandManager {
    transport: Transport,
}

impl WalandManager {
    pub fn new(
        api_key: impl Into<String>,
        options: Option<WalandClientOptions>,
    ) -> Result<Self, WalandValidationError> {
        let api_key = api_key.into();
        assert_non_empty(&api_key, "apiKey")?;

        Ok(Self {
            transport: Transport::new(api_key, options)?,
        })
    }

    /// `name` may contain letters, numbers, underscores and hyphens.
    pub async fn create_session(&self, name: &str) -> Result<Session, WalandError> {
        assert_non_empty(name, "name")?;

        let body = serde_json::json!({ "name": name.trim() });

        self.transport.post("/v1/sessions", &body).await
    }

    pub async fn get_session(&self, session_id: &str) -> Result<Session, WalandError> {
        assert_non_empty(session_id, "sessionId")?;

        self.transport.get(&session_path(session_id)).await
    }

    /// Create a page where someone else can scan the QR code. Replaces the previous
    /// link. `expires_in_minutes` is 5 to 1440 and defaults to 30.
    pub async fn create_connect_link(
        &self,
        session_id: &str,
        expires_in_minutes: Option<u32>,
    ) -> Result<ConnectLink, WalandError> {
        assert_non_empty(session_id, "sessionId")?;

        let path = format!("{}/connect-link", session_path(session_id));
        let body = match expires_in_minutes {
            Some(minutes) => serde_json::json!({ "expiresInMinutes": minutes }),
            None => serde_json::json!({}),
        };

        self.transport.post(&path, &body).await
    }

    /// Register a webhook. Its `secret` is only returned here, so store it.
    pub async fn create_webhook(
        &self,
        session_id: &str,
        params: CreateWebhookParams,
    ) -> Result<Webhook, WalandError> {
        assert_non_empty(session_id, "sessionId")?;
        assert_non_empty(&params.url, "url")?;

        let path = format!("{}/webhooks", session_path(session_id));

        self.transport.post(&path, &params).await
    }

    /// List a session's webhooks, without their secrets.
    pub async fn list_webhooks(&self, session_id: &str) -> Result<Vec<Webhook>, WalandError> {
        assert_non_empty(session_id, "sessionId")?;

        self.transport
            .get(&format!("{}/webhooks", session_path(session_id)))
            .await
    }

    pub async fn delete_webhook(
        &self,
        session_id: &str,
        webhook_id: &str,
    ) -> Result<(), WalandError> {
        assert_non_empty(session_id, "sessionId")?;
        assert_non_empty(webhook_id, "webhookId")?;

        let path = format!(
            "{}/webhooks/{}",
            session_path(session_id),
            urlencoding::encode(webhook_id.trim())
        );

        self.transport
            .send::<serde::de::IgnoredAny>(self.transport.http.delete(self.transport.url(&path)))
            .await?;
        Ok(())
    }
}

/// Check that a webhook delivery came from Waland.
///
/// `raw_body` is the body exactly as received, because re-encoded JSON gives
/// another signature. `signature` is the `X-Waland-Signature` header, or an empty
/// string when it is missing. `secret` is the webhook's signing secret. Answer with
/// a 401 when this returns `false`.
///
/// An empty secret is always `false`, because anyone can sign with it.
pub fn verify_webhook_signature(raw_body: &[u8], signature: &str, secret: &str) -> bool {
    if secret.trim().is_empty() {
        return false;
    }
    let Some(received) = signature.strip_prefix("sha256=").and_then(decode_hex) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(raw_body);
    // Compares in constant time.
    mac.verify_slice(&received).is_ok()
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| {
            let high = char::from(pair[0]).to_digit(16)?;
            let low = char::from(pair[1]).to_digit(16)?;
            u8::try_from(high * 16 + low).ok()
        })
        .collect()
}

/// Prefix of every endpoint that belongs to a session.
fn session_path(session_id: &str) -> String {
    format!("/v1/sessions/{}", urlencoding::encode(session_id.trim()))
}

fn trim_trailing_slash(value: &str) -> String {
    value.trim().trim_end_matches('/').to_string()
}

fn assert_non_empty(value: &str, field: &str) -> Result<(), WalandValidationError> {
    if value.trim().is_empty() {
        return Err(WalandValidationError {
            message: format!("{field} is required"),
        });
    }
    Ok(())
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|v| {
        let trimmed = v.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

fn validate_message(message: &Message) -> Result<(), WalandValidationError> {
    assert_non_empty(&message.chat_id, "chatId")?;

    let text = message.text.as_deref().map(str::trim).unwrap_or_default();
    let media_url = message
        .media_url
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();

    let kinds = [
        !text.is_empty() || !media_url.is_empty(),
        message.location.is_some(),
        message.contact.is_some(),
        message.poll.is_some(),
    ];
    if kinds.iter().filter(|is_set| **is_set).count() != 1 {
        return Err(WalandValidationError {
            message: "Provide exactly one of: text and/or mediaUrl, location, contact, or poll"
                .to_string(),
        });
    }

    if !media_url.is_empty() {
        let parsed = Url::parse(media_url).map_err(|_| WalandValidationError {
            message: "mediaUrl must be a valid URL".to_string(),
        })?;

        if !parsed.scheme().starts_with("http") {
            return Err(WalandValidationError {
                message: "mediaUrl must include a protocol (http or https)".to_string(),
            });
        }
    }

    if message.media_filename.is_some()
        && message
            .media_filename
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
    {
        return Err(WalandValidationError {
            message: "mediaFilename cannot be empty".to_string(),
        });
    }

    if let Some(key) = &message.idempotency_key {
        assert_non_empty(key, "idempotencyKey")?;
    }

    Ok(())
}

fn validate_check_number_params(params: &CheckNumberParams) -> Result<(), WalandValidationError> {
    assert_non_empty(&params.number, "number")
}

fn normalize_error_body(status: u16, payload: serde_json::Value) -> WalandApiErrorBody {
    let status_code = payload
        .get("statusCode")
        .and_then(|v| v.as_u64())
        .map(|v| v as u16)
        .unwrap_or(status);

    let message = if let Some(value) = payload.get("message") {
        match value {
            serde_json::Value::String(message) => ApiMessage::Single(message.clone()),
            serde_json::Value::Array(messages) => ApiMessage::Multiple(
                messages
                    .iter()
                    .filter_map(|item| item.as_str().map(ToString::to_string))
                    .collect(),
            ),
            _ => ApiMessage::fallback(status),
        }
    } else {
        ApiMessage::fallback(status)
    };

    let error = payload
        .get("error")
        .and_then(|value| value.as_str())
        .map(ToString::to_string)
        .or_else(|| {
            if payload.get("statusCode").is_some() {
                None
            } else {
                Some("Error".to_string())
            }
        });

    WalandApiErrorBody {
        status_code,
        message,
        error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::Method::{GET, POST};
    use httpmock::MockServer;

    const API_KEY: &str = "waland_test_key";
    const SESSION_ID: &str = "session-abc123";

    #[test]
    fn requires_api_key_and_session_id() {
        let api_key_error = WalandClient::new("", SESSION_ID, None).unwrap_err();
        assert_eq!(api_key_error.message, "apiKey is required");

        let session_error = WalandClient::new(API_KEY, "", None).unwrap_err();
        assert_eq!(session_error.message, "sessionId is required");
    }

    #[tokio::test]
    async fn sends_text_message_with_bearer_auth() {
        let server = MockServer::start();

        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions/session-abc123/send")
                .header_exists("authorization")
                .header(
                    "user-agent",
                    concat!("waland-rust/", env!("CARGO_PKG_VERSION")),
                )
                .header("content-type", "application/json")
                .json_body(serde_json::json!({
                    "chatId": "8801712345678@s.whatsapp.net",
                    "text": "Hello"
                }));

            then.status(201).json_body(serde_json::json!({
                "id": "log-id",
                "sessionId": SESSION_ID,
                "organizationId": "org-id",
                "chatId": "8801712345678@s.whatsapp.net",
                "type": "text",
                "text": "Hello",
                "mediaUrl": null,
                "status": "sent",
                "messageId": "wa-msg-id",
                "error": null,
                "deliveredAt": "2026-05-24T10:00:01.000Z",
                "readAt": null,
                "createdAt": "2026-05-24T10:00:00.000Z"
            }));
        });

        let client = WalandClient::new(
            API_KEY,
            SESSION_ID,
            Some(WalandClientOptions {
                base_url: Some(server.base_url()),
                timeout: None,
                http_client: None,
            }),
        )
        .unwrap();

        let result = client
            .send_message(SendMessageParams {
                chat_id: "8801712345678@s.whatsapp.net".to_string(),
                text: Some("Hello".to_string()),
                media_url: None,
                media_filename: None,
            })
            .await
            .unwrap();

        mock.assert();
        assert_eq!(result.status, SmsLogStatus::Sent);
        assert_eq!(result.message_id, Some("wa-msg-id".to_string()));
        assert_eq!(result.message_type, Some(MessageType::Text));
        assert!(result.delivered_at.is_some());
        assert_eq!(result.read_at, None);
    }

    #[tokio::test]
    async fn throws_api_error_on_failure() {
        let server = MockServer::start();

        server.mock(|when, then| {
            when.method(POST).path("/v1/sessions/session-abc123/send");
            then.status(401).json_body(serde_json::json!({
                "statusCode": 401,
                "message": "Invalid or missing org API key",
                "error": "Unauthorized"
            }));
        });

        let client = WalandClient::new(
            API_KEY,
            SESSION_ID,
            Some(WalandClientOptions {
                base_url: Some(server.base_url()),
                timeout: None,
                http_client: None,
            }),
        )
        .unwrap();

        let error = client
            .send_message(SendMessageParams {
                chat_id: "8801712345678@s.whatsapp.net".to_string(),
                text: Some("Hi".to_string()),
                media_url: None,
                media_filename: None,
            })
            .await
            .unwrap_err();

        match error {
            WalandError::Api(api_error) => {
                assert_eq!(api_error.status_code, 401);
                assert_eq!(api_error.message, "Invalid or missing org API key");
            }
            _ => panic!("expected WalandError::Api"),
        }
    }

    #[tokio::test]
    async fn rejects_empty_chat_id() {
        let client = WalandClient::new(API_KEY, SESSION_ID, None).unwrap();

        let error = client
            .send_message(SendMessageParams {
                chat_id: " ".to_string(),
                text: Some("Hi".to_string()),
                media_url: None,
                media_filename: None,
            })
            .await
            .unwrap_err();

        match error {
            WalandError::Validation(validation_error) => {
                assert_eq!(validation_error.message, "chatId is required");
            }
            _ => panic!("expected WalandError::Validation"),
        }
    }

    #[tokio::test]
    async fn rejects_missing_text_and_media() {
        let client = WalandClient::new(API_KEY, SESSION_ID, None).unwrap();

        let error = client
            .send_message(SendMessageParams {
                chat_id: "8801712345678@s.whatsapp.net".to_string(),
                text: None,
                media_url: None,
                media_filename: None,
            })
            .await
            .unwrap_err();

        match error {
            WalandError::Validation(validation_error) => {
                assert_eq!(
                    validation_error.message,
                    "Provide exactly one of: text and/or mediaUrl, location, contact, or poll"
                );
            }
            _ => panic!("expected WalandError::Validation"),
        }
    }

    #[tokio::test]
    async fn checks_number() {
        let server = MockServer::start();

        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions/session-abc123/check-whatsapp-number")
                .header_exists("authorization")
                .header("content-type", "application/json")
                .json_body(serde_json::json!({
                    "phone": "8801712345678"
                }));

            then.status(200).json_body(serde_json::json!({
                "jid": "8801712345678@s.whatsapp.net",
                "exists": true
            }));
        });

        let client = WalandClient::new(
            API_KEY,
            SESSION_ID,
            Some(WalandClientOptions {
                base_url: Some(server.base_url()),
                timeout: None,
                http_client: None,
            }),
        )
        .unwrap();

        let result = client
            .check_number(CheckNumberParams {
                number: "8801712345678".to_string(),
            })
            .await
            .unwrap();

        mock.assert();
        assert_eq!(result.exists, Some(true));
    }

    fn options(server: &MockServer) -> Option<WalandClientOptions> {
        Some(WalandClientOptions {
            base_url: Some(server.base_url()),
            timeout: None,
            http_client: None,
        })
    }

    fn sent_message() -> serde_json::Value {
        serde_json::json!({
            "id": "log-id",
            "sessionId": SESSION_ID,
            "organizationId": "org-id",
            "chatId": "8801712345678@s.whatsapp.net",
            "status": "sent",
            "createdAt": "2026-05-24T10:00:00.000Z"
        })
    }

    #[tokio::test]
    async fn sends_every_content_kind_to_a_phone_number() {
        let location = MessageLocation {
            latitude: 23.5,
            longitude: 90.5,
            name: Some("Gulshan".to_string()),
            address: None,
        };
        let contact = MessageContact {
            name: "Support".to_string(),
            phone: "01812345678".to_string(),
            organization: None,
        };
        let poll = MessagePoll {
            question: "When?".to_string(),
            options: vec!["AM".to_string(), "PM".to_string()],
            allow_multiple_answers: false,
        };
        let cases = [
            (
                Message::text("01712345678", "Hi"),
                serde_json::json!({ "chatId": "01712345678", "text": "Hi" }),
            ),
            (
                Message::media("+8801712345678", "https://example.com/a.jpg"),
                serde_json::json!({
                    "chatId": "+8801712345678",
                    "mediaUrl": "https://example.com/a.jpg"
                }),
            ),
            (
                Message::location("01712345678", location),
                serde_json::json!({
                    "chatId": "01712345678",
                    "location": { "latitude": 23.5, "longitude": 90.5, "name": "Gulshan" }
                }),
            ),
            (
                Message::contact("01712345678", contact),
                serde_json::json!({
                    "chatId": "01712345678",
                    "contact": { "name": "Support", "phone": "01812345678" }
                }),
            ),
            (
                Message::poll("01712345678", poll).reply_to("88017@s.whatsapp.net_3EB0"),
                serde_json::json!({
                    "chatId": "01712345678",
                    "poll": {
                        "question": "When?",
                        "options": ["AM", "PM"],
                        "allowMultipleAnswers": false
                    },
                    "replyTo": "88017@s.whatsapp.net_3EB0"
                }),
            ),
        ];

        for (message, body) in cases {
            let server = MockServer::start();
            let mock = server.mock(|when, then| {
                when.method(POST)
                    .path("/v1/sessions/session-abc123/send")
                    .json_body(body);
                then.status(201).json_body(sent_message());
            });
            let client = WalandClient::new(API_KEY, SESSION_ID, options(&server)).unwrap();

            client.send(message).await.unwrap();

            mock.assert();
        }
    }

    #[tokio::test]
    async fn sends_idempotency_key_as_header_only() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .header("idempotency-key", "order-42")
                .json_body(serde_json::json!({
                    "chatId": "01712345678",
                    "text": "Caption",
                    "mediaUrl": "https://example.com/a.jpg"
                }));
            then.status(201).json_body(sent_message());
        });
        let client = WalandClient::new(API_KEY, SESSION_ID, options(&server)).unwrap();
        let message = Message::from(SendMessageParams {
            chat_id: "01712345678".to_string(),
            text: Some("Caption".to_string()),
            media_url: Some("https://example.com/a.jpg".to_string()),
            media_filename: None,
        });

        client
            .send(message.clone().idempotency_key("order-42"))
            .await
            .unwrap();
        mock.assert();

        let error = client.send(message.idempotency_key(" ")).await.unwrap_err();
        assert!(matches!(error, WalandError::Validation(_)));
    }

    #[tokio::test]
    async fn starts_and_gets_reverse_otp() {
        let server = MockServer::start();
        let start = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions/session-abc123/reverse-otp")
                .json_body(serde_json::json!({
                    "brandIdentifier": "Acme",
                    "lang": "en",
                    "expectedPhone": "8801712345678",
                    "reference": "login-829"
                }));
            then.status(201).json_body(serde_json::json!({
                "id": "otp-1",
                "status": "pending",
                "waLink": "https://wa.me/1",
                "expiresAt": "2026-05-24T10:05:00.000Z",
                "reference": "login-829"
            }));
        });
        let get = server.mock(|when, then| {
            when.method(GET)
                .path("/v1/sessions/session-abc123/reverse-otp/otp-1");
            then.status(200).json_body(serde_json::json!({
                "id": "otp-1",
                "status": "failed",
                "failureReason": "phone_mismatch",
                "phone": null,
                "verifiedAt": null,
                "expiresAt": "2026-05-24T10:05:00.000Z",
                "reference": "login-829"
            }));
        });
        let client = WalandClient::new(API_KEY, SESSION_ID, options(&server)).unwrap();

        let started = client
            .start_reverse_otp(
                StartReverseOtpParams::new("Acme", OtpLang::En, "8801712345678")
                    .reference("login-829"),
            )
            .await
            .unwrap();
        let status = client.get_reverse_otp(&started.id).await.unwrap();

        start.assert();
        get.assert();
        assert_eq!(started.wa_link, "https://wa.me/1");
        assert_eq!(status.status, ReverseOtpStatus::Failed);
        assert_eq!(
            status.failure_reason,
            Some(ReverseOtpFailureReason::PhoneMismatch)
        );
    }

    #[test]
    fn manager_requires_api_key() {
        let error = WalandManager::new(" ", None).unwrap_err();
        assert_eq!(error.message, "apiKey is required");
    }

    #[tokio::test]
    async fn manager_creates_and_gets_sessions() {
        let server = MockServer::start();
        let session = serde_json::json!({
            "id": "session-1",
            "name": "client-a",
            "status": "qr_ready",
            "phone": null
        });
        let create = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions")
                .header("authorization", "Bearer waland_test_key")
                .json_body(serde_json::json!({ "name": "client-a" }));
            then.status(201).json_body(session.clone());
        });
        let get = server.mock(|when, then| {
            when.method(GET).path("/v1/sessions/session-1");
            then.status(200).json_body(session);
        });
        let manager = WalandManager::new(API_KEY, options(&server)).unwrap();

        let created = manager.create_session("client-a").await.unwrap();
        let fetched = manager.get_session(&created.id).await.unwrap();

        create.assert();
        get.assert();
        assert_eq!(fetched.status, SessionStatus::QrReady);
        assert!(manager.get_session("").await.is_err());
    }

    #[tokio::test]
    async fn manager_creates_connect_links() {
        for (minutes, body) in [
            (None, serde_json::json!({})),
            (Some(60), serde_json::json!({ "expiresInMinutes": 60 })),
        ] {
            let server = MockServer::start();
            let mock = server.mock(|when, then| {
                when.method(POST)
                    .path("/v1/sessions/session-1/connect-link")
                    .json_body(body);
                then.status(201).json_body(serde_json::json!({
                    "url": "https://example.com/connect",
                    "expiresAt": "2026-05-24T10:30:00.000Z"
                }));
            });
            let manager = WalandManager::new(API_KEY, options(&server)).unwrap();

            let link = manager
                .create_connect_link("session-1", minutes)
                .await
                .unwrap();

            mock.assert();
            assert_eq!(link.url, "https://example.com/connect");
        }
    }

    #[tokio::test]
    async fn manager_creates_webhook() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions/session-1/webhooks")
                .json_body(serde_json::json!({
                    "url": "https://example.com/hook",
                    "events": ["session.connected"]
                }));
            then.status(201).json_body(serde_json::json!({
                "id": "hook-1",
                "url": "https://example.com/hook",
                "label": null,
                "enabled": true,
                "events": ["session.connected", "added.later"],
                "hasSecret": true,
                "secretPrefix": "shown-on",
                "secret": "shown-once"
            }));
        });
        let manager = WalandManager::new(API_KEY, options(&server)).unwrap();

        let webhook = manager
            .create_webhook(
                "session-1",
                CreateWebhookParams::new("https://example.com/hook")
                    .events([WebhookEvent::SessionConnected]),
            )
            .await
            .unwrap();

        mock.assert();
        assert_eq!(webhook.secret.as_deref(), Some("shown-once"));
        assert_eq!(
            webhook.events,
            [WebhookEvent::SessionConnected, WebhookEvent::Unknown]
        );
    }

    #[test]
    fn accepts_only_the_right_webhook_signature() {
        let secret = "whsec_0123456789abcdef";
        let body = r#"{"event":"message.received","text":"হ্যালো"}"#;
        let signature = "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305";
        let verify = |body: &str, signature: &str, secret: &str| {
            verify_webhook_signature(body.as_bytes(), signature, secret)
        };

        assert!(verify(body, signature, secret));
        assert!(!verify(&format!("{body} "), signature, secret));
        assert!(!verify(body, signature, "another secret"));
        assert!(!verify(body, signature, ""));
        for wrong in [
            "",
            "sha256=",
            "sha256=é",
            &signature[7..],
            &signature[..signature.len() - 2],
            &format!("{signature}00"),
        ] {
            assert!(!verify(body, wrong, secret), "accepted {wrong}");
        }
    }

    #[tokio::test]
    async fn sends_an_otp() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(POST)
                .path("/v1/sessions/session-abc123/send-otp")
                .header("idempotency-key", "login-829")
                .json_body(serde_json::json!({
                    "chatId": "880",
                    "otp": "048291",
                    "brandIdentifier": "Acme",
                    "lang": "en",
                    "templateIndex": 0
                }));
            then.status(201).json_body(serde_json::json!({
                "id": "log-id",
                "sessionId": SESSION_ID,
                "organizationId": "org-id",
                "chatId": "880@s.whatsapp.net",
                "type": "text",
                "status": "sent",
                "createdAt": "2026-05-24T10:00:00.000Z",
                "templateIndex": 0,
                "lang": "en"
            }));
        });
        let client = WalandClient::new(API_KEY, SESSION_ID, options(&server)).unwrap();

        let result = client
            .send_otp(
                SendOtpParams::new("880", "048291", "Acme", OtpLang::En)
                    .template_index(0)
                    .idempotency_key("login-829"),
            )
            .await
            .unwrap();

        mock.assert();
        assert_eq!(result.message.id, "log-id");
        assert_eq!((result.template_index, result.lang), (0, OtpLang::En));
        assert!(matches!(
            client
                .send_otp(SendOtpParams::new("880", " ", "Acme", OtpLang::En))
                .await,
            Err(WalandError::Validation(_))
        ));
    }

    #[tokio::test]
    async fn lists_and_deletes_webhooks() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/v1/sessions/session-1/webhooks");
            then.status(200).json_body(serde_json::json!([{
                "id": "hook-1",
                "url": "https://example.com",
                "label": null,
                "enabled": true,
                "events": ["message.read"],
                "hasSecret": true,
                "secretPrefix": "whsec_01"
            }]));
        });
        let delete = server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v1/sessions/session-1/webhooks/hook-1");
            then.status(204);
        });
        let manager = WalandManager::new(API_KEY, options(&server)).unwrap();

        let webhooks = manager.list_webhooks("session-1").await.unwrap();
        assert_eq!(webhooks[0].id, "hook-1");
        assert_eq!(webhooks[0].secret, None);

        manager.delete_webhook("session-1", "hook-1").await.unwrap();
        delete.assert();
        assert!(matches!(
            manager.delete_webhook("session-1", " ").await,
            Err(WalandError::Validation(_))
        ));
    }
}
