"""Sends API requests for both WalandClient and WalandManager."""

from __future__ import annotations

import json
import socket
import urllib.error
import urllib.request
from dataclasses import fields
from datetime import datetime
from typing import Any, Dict, List, Optional, Type, TypeVar
from urllib.parse import quote

from ._version import __version__
from .errors import WalandError, WalandValidationError
from .types import DEFAULT_BASE_URL

T = TypeVar("T")


class _NoRedirect(urllib.request.HTTPRedirectHandler):
    """urllib would send the API key to wherever a redirect points."""

    def redirect_request(self, *args: Any, **kwargs: Any) -> None:
        return None


class HttpClient:
    def __init__(self, api_key: str, base_url: str, timeout: float) -> None:
        self._api_key = require(api_key, "api_key")
        self._base_url = (base_url or DEFAULT_BASE_URL).strip().rstrip("/")
        self._timeout = timeout
        self._opener = urllib.request.build_opener(_NoRedirect)

    def request(
        self,
        result: Type[T],
        method: str,
        path: str,
        body: Optional[Dict[str, Any]] = None,
        headers: Optional[Dict[str, str]] = None,
    ) -> T:
        payload = self._send(method, path, body, headers)
        if not isinstance(payload, dict):
            raise _not_json(payload)
        return _parse(result, payload)

    def request_list(self, item: Type[T], path: str) -> List[T]:
        payload = self._send("GET", path)
        if not isinstance(payload, list):
            raise _not_json(payload)
        return [_parse(item, value) for value in payload]

    def delete(self, path: str) -> None:
        self._send("DELETE", path)

    def _send(
        self,
        method: str,
        path: str,
        body: Optional[Dict[str, Any]] = None,
        headers: Optional[Dict[str, str]] = None,
    ) -> Any:
        request = urllib.request.Request(
            self._base_url + path,
            method=method,
            data=None if body is None else json.dumps(body).encode(),
            headers={
                "Authorization": f"Bearer {self._api_key}",
                "Accept": "application/json",
                "User-Agent": f"waland-python/{__version__}",
                **({} if body is None else {"Content-Type": "application/json"}),
                **(headers or {}),
            },
        )

        try:
            try:
                with self._opener.open(request, timeout=self._timeout) as response:
                    status, raw = response.status, response.read()
            except urllib.error.HTTPError as error:
                with error:
                    status, raw = error.code, error.read()
        except (socket.timeout, urllib.error.URLError) as error:
            reason = getattr(error, "reason", error)
            if isinstance(reason, socket.timeout):
                raise WalandError(
                    408,
                    f"Request timed out after {self._timeout:g}s",
                    "Request Timeout",
                ) from error
            raise

        payload = _decode(raw)
        if not 200 <= status < 300:
            raise _api_error(status, payload)
        return payload


def require(value: Optional[str], field: str) -> str:
    """The trimmed value, which must not be empty."""
    if not isinstance(value, str) or not value.strip():
        raise WalandValidationError(f"{field} is required")
    return value.strip()


def session_path(session_id: str) -> str:
    """The prefix of every endpoint that belongs to a session."""
    return f"/v1/sessions/{segment(session_id, 'session_id')}"


def segment(value: str, field: str) -> str:
    return quote(require(value, field), safe="")


def without_none(values: Dict[str, Any]) -> Dict[str, Any]:
    return {name: value for name, value in values.items() if value is not None}


def to_json(value: Any) -> Dict[str, Any]:
    """A dataclass with the API's field names, without the empty ones."""
    return without_none(
        {
            _camel(field.name): _plain(getattr(value, field.name))
            for field in fields(value)
        }
    )


def _plain(value: Any) -> Any:
    return list(value) if isinstance(value, tuple) else value


def _parse(cls: Type[T], payload: Dict[str, Any]) -> T:
    """Ignores fields this SDK version doesn't know."""
    values = {}
    for field in fields(cls):  # type: ignore[arg-type]
        value = payload.get(_camel(field.name))
        if value is not None and field.name.endswith("_at"):
            # Python before 3.11 doesn't accept "Z".
            value = datetime.fromisoformat(value.replace("Z", "+00:00"))
        values[field.name] = value
    return cls(**values)


def _camel(name: str) -> str:
    first, *rest = name.split("_")
    return first + "".join(word.capitalize() for word in rest)


def _decode(raw: bytes) -> Any:
    text = raw.decode("utf-8", "replace")
    try:
        return json.loads(text) if text else {}
    except ValueError:
        return text


def _not_json(payload: Any) -> WalandError:
    return WalandError(200, "The API sent a response that is not JSON", body=payload)


def _api_error(status: int, payload: Any) -> WalandError:
    body = payload if isinstance(payload, dict) else {"message": payload}
    message = body.get("message")
    if isinstance(message, list):
        message = "; ".join(str(item) for item in message)
    return WalandError(
        status,
        message
        if isinstance(message, str) and message
        else f"Request failed with status {status}",
        body.get("error"),
        payload,
    )
