from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime
from typing import List, Literal, Optional, Sequence

DEFAULT_BASE_URL = "https://api.waland.dev"

OtpLang = Literal["bn", "en"]

WebhookEvent = Literal[
    "message.received",
    "message.sent",
    "message.delivered",
    "message.read",
    "message.failed",
    "session.connected",
    "session.disconnected",
    "reverse_otp.verified",
]


@dataclass(frozen=True)
class MessageLocation:
    latitude: float
    longitude: float
    name: Optional[str] = None
    address: Optional[str] = None


@dataclass(frozen=True)
class MessageContact:
    name: str
    #: Phone number, e.g. ``+8801712345678``.
    phone: str
    organization: Optional[str] = None


@dataclass(frozen=True)
class MessagePoll:
    question: str
    #: 2 to 12 different options.
    options: Sequence[str]
    allow_multiple_answers: Optional[bool] = None


# Results. Statuses are plain strings, so a new one never breaks old code.


@dataclass(frozen=True)
class SendMessageResult:
    id: str
    session_id: str
    organization_id: str
    #: Always a JID, even if you sent to a phone number.
    chat_id: str
    #: ``text``, ``media``, ``location``, ``contact`` or ``poll``.
    type: str
    #: Text or caption. For a location, contact or poll: its name or question.
    text: Optional[str]
    media_url: Optional[str]
    #: ``pending``, ``sent`` or ``failed``.
    status: str
    message_id: Optional[str]
    error: Optional[str]
    #: When the message reached the phone (direct chats only).
    delivered_at: Optional[datetime]
    #: Stays ``None`` if the recipient turned off read receipts.
    read_at: Optional[datetime]
    created_at: datetime


@dataclass(frozen=True)
class SendOtpResult(SendMessageResult):
    #: The message template that was used.
    template_index: int
    lang: str


@dataclass(frozen=True)
class CheckNumberResult:
    #: Whether the number has a WhatsApp account.
    exists: bool
    jid: Optional[str]


@dataclass(frozen=True)
class StartReverseOtpResult:
    id: str
    status: str
    #: Open this on the phone, or show it as a QR code on a computer. It holds
    #: the code, so show it only to the user who started.
    wa_link: str
    expires_at: datetime
    reference: Optional[str]


@dataclass(frozen=True)
class ReverseOtp:
    id: str
    #: ``pending``, ``verified``, ``failed`` or ``expired``.
    status: str
    #: ``phone_hidden``: WhatsApp hid the sender's number.
    #: ``phone_mismatch``: someone other than ``expected_phone`` sent the code.
    failure_reason: Optional[str]
    #: The confirmed number; set only when verified.
    phone: Optional[str]
    verified_at: Optional[datetime]
    expires_at: datetime
    reference: Optional[str]
    created_at: Optional[datetime]


@dataclass(frozen=True)
class Session:
    id: str
    name: str
    #: ``created``, ``disconnected``, ``initializing``, ``qr_ready``,
    #: ``authenticating``, ``ready`` (connected) or ``failed``.
    status: str
    phone: Optional[str]
    push_name: Optional[str]
    last_error: Optional[str]
    created_at: Optional[datetime]


@dataclass(frozen=True)
class ConnectLink:
    #: Anyone with this link can connect a phone until it expires or is used.
    url: str
    expires_at: datetime


@dataclass(frozen=True)
class Webhook:
    id: str
    url: str
    label: Optional[str]
    enabled: bool
    events: List[str]
    has_secret: bool
    secret_prefix: Optional[str]
    #: Signing secret, returned only when the webhook is created.
    secret: Optional[str]
    created_at: Optional[datetime]
    updated_at: Optional[datetime]
