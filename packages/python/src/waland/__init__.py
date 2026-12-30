"""Official Python SDK for the Waland WhatsApp API."""

from ._version import __version__
from .client import WalandClient
from .errors import WalandError, WalandValidationError
from .manager import WalandManager
from .types import (
    DEFAULT_BASE_URL,
    CheckNumberResult,
    ConnectLink,
    MessageContact,
    MessageLocation,
    MessagePoll,
    OtpLang,
    ReverseOtp,
    SendMessageResult,
    SendOtpResult,
    Session,
    StartReverseOtpResult,
    Webhook,
    WebhookEvent,
)
from .webhooks import verify_webhook_signature

__all__ = [
    "DEFAULT_BASE_URL",
    "CheckNumberResult",
    "ConnectLink",
    "MessageContact",
    "MessageLocation",
    "MessagePoll",
    "OtpLang",
    "ReverseOtp",
    "SendMessageResult",
    "SendOtpResult",
    "Session",
    "StartReverseOtpResult",
    "WalandClient",
    "WalandError",
    "WalandManager",
    "WalandValidationError",
    "Webhook",
    "WebhookEvent",
    "__version__",
    "verify_webhook_signature",
]
