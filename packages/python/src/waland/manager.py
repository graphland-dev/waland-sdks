from __future__ import annotations

from typing import Optional, Sequence

from ._http import HttpClient, require, session_path, without_none
from .types import DEFAULT_BASE_URL, ConnectLink, Session, Webhook, WebhookEvent


class WalandManager:
    """Sets up sessions for other people, e.g. an agency connecting its clients'
    numbers. Not tied to one session, so it also creates the first one.

    The API key needs the ``sessions:manage`` permission, and
    ``webhooks:manage`` for ``create_webhook``.
    """

    def __init__(
        self,
        api_key: str,
        *,
        base_url: str = DEFAULT_BASE_URL,
        timeout: float = 30.0,
    ) -> None:
        """``timeout`` is in seconds."""
        self._http = HttpClient(api_key, base_url, timeout)

    def create_session(self, name: str) -> Session:
        """name: Letters, numbers, underscores and hyphens only."""
        return self._http.request(
            Session, "POST", "/v1/sessions", {"name": require(name, "name")}
        )

    def get_session(self, session_id: str) -> Session:
        return self._http.request(Session, "GET", session_path(session_id))

    def create_connect_link(
        self, session_id: str, *, expires_in_minutes: Optional[int] = None
    ) -> ConnectLink:
        """Create a page where someone else can scan the QR code.

        Replaces the previous link. It lasts 5 to 1440 minutes, 30 by default.
        """
        return self._http.request(
            ConnectLink,
            "POST",
            f"{session_path(session_id)}/connect-link",
            without_none({"expiresInMinutes": expires_in_minutes}),
        )

    def create_webhook(
        self,
        session_id: str,
        url: str,
        *,
        events: Optional[Sequence[WebhookEvent]] = None,
        label: Optional[str] = None,
        secret: Optional[str] = None,
    ) -> Webhook:
        """Register a webhook. Its ``secret`` is only returned here, so store it.

        events: ``["message.received"]`` by default.
        secret: Signing secret, at least 16 characters. Generated when omitted.
        """
        return self._http.request(
            Webhook,
            "POST",
            f"{session_path(session_id)}/webhooks",
            without_none(
                {
                    "url": require(url, "url"),
                    "events": None if events is None else list(events),
                    "label": label,
                    "secret": secret,
                }
            ),
        )
