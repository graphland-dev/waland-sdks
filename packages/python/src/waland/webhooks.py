from __future__ import annotations

import hashlib
import hmac
from typing import Optional, Union

from ._http import require


def verify_webhook_signature(
    raw_body: Union[bytes, str], signature: Optional[str], secret: str
) -> bool:
    """Check that a webhook delivery came from Waland.

    raw_body: The body exactly as received. Parsed JSON gives another signature.
    signature: The ``X-Waland-Signature`` header.
    secret: The webhook's signing secret.

    Returns ``False`` when the signature is missing or wrong. Answer with a 401.
    """
    # Anyone can sign with an empty secret.
    require(secret, "secret")
    body = raw_body.encode() if isinstance(raw_body, str) else raw_body
    expected = "sha256=" + hmac.new(secret.encode(), body, hashlib.sha256).hexdigest()
    # As bytes, because compare_digest raises on text that is not ASCII.
    return hmac.compare_digest(
        expected.encode(), (signature or "").encode("utf-8", "replace")
    )
