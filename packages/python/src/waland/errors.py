from __future__ import annotations

from typing import Any, Optional


class WalandError(Exception):
    """The API answered with an error, or did not answer in time (408)."""

    def __init__(
        self,
        status_code: int,
        message: str,
        error: Optional[str] = None,
        body: Any = None,
    ) -> None:
        super().__init__(message)
        self.status_code = status_code
        self.message = message
        self.error = error
        #: The decoded response, or its text when it was not JSON.
        self.body = body


class WalandValidationError(ValueError):
    """An argument is wrong. Nothing was sent."""
