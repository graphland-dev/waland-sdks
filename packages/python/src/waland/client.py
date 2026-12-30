from __future__ import annotations

from typing import Any, Dict, Optional
from urllib.parse import urlsplit

from ._http import HttpClient, require, segment, session_path, to_json, without_none
from .errors import WalandValidationError
from .types import (
    DEFAULT_BASE_URL,
    CheckNumberResult,
    MessageContact,
    MessageLocation,
    MessagePoll,
    OtpLang,
    ReverseOtp,
    SendMessageResult,
    SendOtpResult,
    StartReverseOtpResult,
)


class WalandClient:
    """Sends messages from one connected WhatsApp number."""

    def __init__(
        self,
        api_key: str,
        session_id: str,
        *,
        base_url: str = DEFAULT_BASE_URL,
        timeout: float = 30.0,
    ) -> None:
        """``timeout`` is in seconds."""
        self._http = HttpClient(api_key, base_url, timeout)
        self._path = session_path(session_id)

    def send_message(
        self,
        chat_id: str,
        *,
        text: Optional[str] = None,
        media_url: Optional[str] = None,
        media_filename: Optional[str] = None,
        location: Optional[MessageLocation] = None,
        contact: Optional[MessageContact] = None,
        poll: Optional[MessagePoll] = None,
        reply_to: Optional[str] = None,
        idempotency_key: Optional[str] = None,
    ) -> SendMessageResult:
        """Send exactly one of: text and/or media, a location, a contact, a poll.

        chat_id: Phone number (``01712345678``, ``8801712345678`` or
            ``+8801712345678``) or WhatsApp JID (``{groupId}@g.us``).
        text: Message body, or the caption when ``media_url`` is set.
        media_url: Public HTTPS URL of media to send.
        reply_to: Quote an earlier message in this chat: ``message_id`` from a
            send result, or ``message.id`` from a ``message.received`` webhook.
        idempotency_key: Unique ID for this message. Retrying with the same key
            within 24 hours returns the first result instead of sending again.
        """
        body: Dict[str, Any] = {"chatId": require(chat_id, "chat_id")}
        text = _trimmed(text)
        media_url = _trimmed(media_url)

        kinds = [text or media_url, location, contact, poll]
        if sum(1 for kind in kinds if kind) != 1:
            raise WalandValidationError(
                "Provide exactly one of: text and/or media_url, location, "
                "contact, or poll"
            )
        if media_url and not _is_http_url(media_url):
            raise WalandValidationError("media_url must be a valid http or https URL")
        if media_filename is not None:
            media_filename = require(media_filename, "media_filename")

        body.update(
            without_none(
                {
                    "text": text,
                    "mediaUrl": media_url,
                    "mediaFilename": media_filename,
                    "location": to_json(location) if location else None,
                    "contact": to_json(contact) if contact else None,
                    "poll": to_json(poll) if poll else None,
                    "replyTo": _trimmed(reply_to),
                }
            )
        )
        return self._http.request(
            SendMessageResult,
            "POST",
            f"{self._path}/send",
            body,
            _idempotency(idempotency_key),
        )

    def send_otp(
        self,
        chat_id: str,
        otp: str,
        *,
        brand_identifier: str,
        lang: OtpLang,
        template_index: Optional[int] = None,
        idempotency_key: Optional[str] = None,
    ) -> SendOtpResult:
        """Send a one-time code that you generated, in a ready-made message.

        otp: 4 to 8 digits, as a string so that leading zeros are kept.
        brand_identifier: Brand name shown in the message, up to 50 characters.
        template_index: Always use this message template (from 0). Random when
            omitted.
        idempotency_key: Same as in ``send_message``.
        """
        return self._http.request(
            SendOtpResult,
            "POST",
            f"{self._path}/send-otp",
            without_none(
                {
                    "chatId": require(chat_id, "chat_id"),
                    "otp": require(otp, "otp"),
                    "brandIdentifier": require(brand_identifier, "brand_identifier"),
                    "lang": lang,
                    "templateIndex": template_index,
                }
            ),
            _idempotency(idempotency_key),
        )

    def check_number(self, number: str) -> CheckNumberResult:
        """Check whether a phone number has a WhatsApp account. Not for groups."""
        return self._http.request(
            CheckNumberResult,
            "POST",
            f"{self._path}/check-whatsapp-number",
            {"phone": require(number, "number")},
        )

    def start_reverse_otp(
        self,
        *,
        brand_identifier: str,
        lang: OtpLang,
        expected_phone: str,
        reference: Optional[str] = None,
    ) -> StartReverseOtpResult:
        """Start a verification that the user completes by messaging you.

        brand_identifier: Brand name shown in the message the user sends.
        expected_phone: The number to confirm. Only this number can verify.
        reference: Your own ID, returned unchanged.
        """
        return self._http.request(
            StartReverseOtpResult,
            "POST",
            f"{self._path}/reverse-otp",
            without_none(
                {
                    "brandIdentifier": require(brand_identifier, "brand_identifier"),
                    "lang": lang,
                    "expectedPhone": require(expected_phone, "expected_phone"),
                    "reference": reference,
                }
            ),
        )

    def get_reverse_otp(self, id: str) -> ReverseOtp:
        """Get a verification's status. The API allows one check every 2 seconds."""
        return self._http.request(
            ReverseOtp, "GET", f"{self._path}/reverse-otp/{segment(id, 'id')}"
        )


def _idempotency(key: Optional[str]) -> Optional[Dict[str, str]]:
    return None if key is None else {"Idempotency-Key": require(key, "idempotency_key")}


def _trimmed(value: Optional[str]) -> Optional[str]:
    return (value.strip() or None) if value else None


def _is_http_url(value: str) -> bool:
    try:
        url = urlsplit(value)
    except ValueError:
        return False
    return url.scheme in ("http", "https") and bool(url.netloc)
