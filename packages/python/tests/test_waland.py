import json
import threading
import time
import unittest
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from waland import (
    MessageContact,
    MessageLocation,
    MessagePoll,
    WalandClient,
    WalandError,
    WalandManager,
    WalandValidationError,
    __version__,
    verify_webhook_signature,
)

SENT = {
    "id": "log-id",
    "sessionId": "s 1",
    "organizationId": "org-id",
    "chatId": "8801712345678@s.whatsapp.net",
    "type": "text",
    "text": "হ্যালো",
    "mediaUrl": None,
    "status": "sent",
    "messageId": "wa-id",
    "error": None,
    "deliveredAt": None,
    "readAt": None,
    "createdAt": "2026-05-24T10:00:00.000Z",
    "addedLater": True,
}


class ApiTest(unittest.TestCase):
    """Talks to a real server on this machine that records the last request."""

    def setUp(self):
        test = self
        self.requests = []
        self.answer(201, SENT)

        class Handler(BaseHTTPRequestHandler):
            def handle_request(self):
                size = int(self.headers.get("Content-Length") or 0)
                body = self.rfile.read(size).decode()
                test.requests.append((self.command, self.path, body, self.headers))
                time.sleep(test.delay)
                self.send_response(test.status)
                for name, value in test.headers.items():
                    self.send_header(name, value)
                self.send_header("Content-Length", str(len(test.body)))
                self.end_headers()
                try:
                    self.wfile.write(test.body)
                except OSError:
                    pass  # the timeout test hung up

            do_GET = do_POST = do_DELETE = handle_request

            def log_message(self, *args):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, args=(0.01,), daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.url = f"http://127.0.0.1:{server.server_port}"
        self.client = WalandClient(" waland_key ", " s 1 ", base_url=self.url + "/")
        self.manager = WalandManager("waland_key", base_url=self.url)

    def answer(self, status, body, delay=0.0, headers=None):
        self.status, self.delay, self.headers = status, delay, headers or {}
        self.body = (body if isinstance(body, str) else json.dumps(body)).encode()

    def assert_sent(self, method, path, body=None):
        sent_method, sent_path, sent_body, headers = self.requests[-1]
        self.assertEqual((sent_method, sent_path), (method, path))
        if body is None:
            self.assertEqual(sent_body, "")
            self.assertIsNone(headers["Content-Type"])
        else:
            self.assertEqual(json.loads(sent_body), body)
            self.assertEqual(headers["Content-Type"], "application/json")
        self.assertEqual(headers["Authorization"], "Bearer waland_key")
        self.assertEqual(headers["User-Agent"], f"waland-python/{__version__}")
        return headers


class ClientTest(ApiTest):
    def test_sends_text(self):
        result = self.client.send_message(" 01712345678 ", text=" হ্যালো ")
        headers = self.assert_sent(
            "POST", "/v1/sessions/s%201/send", {"chatId": "01712345678", "text": "হ্যালো"}
        )
        self.assertIsNone(headers["Idempotency-Key"])
        self.assertEqual((result.status, result.message_id), ("sent", "wa-id"))
        self.assertEqual(result.text, "হ্যালো")
        self.assertIsNone(result.read_at)
        self.assertEqual(
            result.created_at, datetime(2026, 5, 24, 10, tzinfo=timezone.utc)
        )

    def test_sends_every_kind_of_content(self):
        cases = [
            (
                {
                    "text": "Caption",
                    "media_url": "https://example.com/a.jpg",
                    "media_filename": "a.jpg",
                },
                {
                    "text": "Caption",
                    "mediaUrl": "https://example.com/a.jpg",
                    "mediaFilename": "a.jpg",
                },
            ),
            (
                {"location": MessageLocation(0, 0)},
                {"location": {"latitude": 0, "longitude": 0}},
            ),
            (
                {"contact": MessageContact("Support", "+8801812345678", "Acme")},
                {
                    "contact": {
                        "name": "Support",
                        "phone": "+8801812345678",
                        "organization": "Acme",
                    }
                },
            ),
            (
                {"poll": MessagePoll("When?", ("Now", "Later"), False)},
                {
                    "poll": {
                        "question": "When?",
                        "options": ["Now", "Later"],
                        "allowMultipleAnswers": False,
                    }
                },
            ),
        ]
        for content, body in cases:
            with self.subTest(body):
                self.client.send_message("1", **content, reply_to="wa-1")
                self.assert_sent(
                    "POST",
                    "/v1/sessions/s%201/send",
                    {"chatId": "1", **body, "replyTo": "wa-1"},
                )

    def test_sends_the_idempotency_key_as_a_header_only(self):
        self.client.send_message("1", text="Hi", idempotency_key="order-42")
        headers = self.assert_sent(
            "POST", "/v1/sessions/s%201/send", {"chatId": "1", "text": "Hi"}
        )
        self.assertEqual(headers["Idempotency-Key"], "order-42")

    def test_rejects_wrong_arguments_before_sending(self):
        location = MessageLocation(1, 2)
        for arguments in [
            {},
            {"chat_id": " ", "text": "Hi"},
            {"text": " "},
            {"text": "Hi", "location": location},
            {"media_url": "example.com/a.jpg"},
            {"media_url": "ftp://example.com/a.jpg"},
            {"text": "Hi", "media_filename": " "},
            {"text": "Hi", "idempotency_key": " "},
        ]:
            with self.subTest(arguments), self.assertRaises(WalandValidationError):
                self.client.send_message(**{"chat_id": "1", **arguments})
        for call in [
            lambda: WalandClient("", "s"),
            lambda: WalandClient("k", " "),
            lambda: WalandManager(" "),
            lambda: self.client.check_number(""),
            lambda: self.client.get_reverse_otp(""),
            lambda: self.manager.get_session(""),
            lambda: self.manager.create_webhook("s", ""),
        ]:
            self.assertRaises(WalandValidationError, call)
        self.assertEqual(self.requests, [])

    def test_checks_a_number(self):
        self.answer(200, {"exists": False})
        result = self.client.check_number("01712345678")
        self.assert_sent(
            "POST", "/v1/sessions/s%201/check-whatsapp-number", {"phone": "01712345678"}
        )
        self.assertEqual((result.exists, result.jid), (False, None))

    def test_sends_an_otp(self):
        self.answer(201, {**SENT, "templateIndex": 0, "lang": "en"})
        result = self.client.send_otp(
            "880",
            "048291",
            brand_identifier="Acme",
            lang="en",
            template_index=0,
            idempotency_key="login-829",
        )
        self.assert_sent(
            "POST",
            "/v1/sessions/s%201/send-otp",
            {
                "chatId": "880",
                "otp": "048291",
                "brandIdentifier": "Acme",
                "lang": "en",
                "templateIndex": 0,
            },
        )
        self.assertEqual((result.template_index, result.lang), (0, "en"))
        with self.assertRaises(WalandValidationError):
            self.client.send_otp("880", " ", brand_identifier="Acme", lang="en")

    def test_reverse_otp(self):
        self.answer(201, {"id": "o/1", "waLink": "https://wa.me/1"})
        started = self.client.start_reverse_otp(
            brand_identifier="Acme", lang="en", expected_phone="880", reference="r"
        )
        self.assert_sent(
            "POST",
            "/v1/sessions/s%201/reverse-otp",
            {
                "brandIdentifier": "Acme",
                "lang": "en",
                "expectedPhone": "880",
                "reference": "r",
            },
        )
        self.assertEqual(started.wa_link, "https://wa.me/1")

        self.answer(200, {"id": "o/1", "status": "failed", "failureReason": "new"})
        otp = self.client.get_reverse_otp(started.id)
        self.assert_sent("GET", "/v1/sessions/s%201/reverse-otp/o%2F1")
        self.assertEqual((otp.status, otp.failure_reason), ("failed", "new"))


class ManagerTest(ApiTest):
    def test_sessions_links_and_webhooks(self):
        self.answer(201, {"id": "s1", "status": "ready", "pushName": "Shop"})
        self.assertEqual(self.manager.create_session("client-a").push_name, "Shop")
        self.assert_sent("POST", "/v1/sessions", {"name": "client-a"})
        self.assertEqual(self.manager.get_session("s1").status, "ready")
        self.assert_sent("GET", "/v1/sessions/s1")

        self.answer(201, {"url": "https://x", "expiresAt": "2026-05-24T10:00:00Z"})
        self.assertEqual(self.manager.create_connect_link("s1").url, "https://x")
        self.assert_sent("POST", "/v1/sessions/s1/connect-link", {})
        self.manager.create_connect_link("s1", expires_in_minutes=60)
        self.assert_sent(
            "POST", "/v1/sessions/s1/connect-link", {"expiresInMinutes": 60}
        )

        self.answer(201, {"id": "w1", "secret": "shh", "events": ["message.read"]})
        webhook = self.manager.create_webhook(
            "s1", "https://example.com", events=["message.read"]
        )
        self.assert_sent(
            "POST",
            "/v1/sessions/s1/webhooks",
            {"url": "https://example.com", "events": ["message.read"]},
        )
        self.assertEqual((webhook.secret, webhook.events), ("shh", ["message.read"]))


    def test_lists_and_deletes_webhooks(self):
        self.answer(200, [{"id": "w1", "url": "https://x", "hasSecret": True}])
        (webhook,) = self.manager.list_webhooks("s 1")
        self.assert_sent("GET", "/v1/sessions/s%201/webhooks")
        self.assertEqual((webhook.id, webhook.secret), ("w1", None))

        self.answer(204, "")
        self.assertIsNone(self.manager.delete_webhook("s1", "w/1"))
        self.assert_sent("DELETE", "/v1/sessions/s1/webhooks/w%2F1")
        with self.assertRaises(WalandValidationError):
            self.manager.delete_webhook("s1", " ")


class SignatureTest(unittest.TestCase):
    SECRET = "whsec_0123456789abcdef"
    BODY = '{"event":"message.received","text":"হ্যালো"}'
    SIGNATURE = (
        "sha256=d90f9d7ed635f8a68fa7008f0c6cdeea87e15b80a3600d0031bb3e48ce769305"
    )

    def test_accepts_only_the_right_signature(self):
        for body in (self.BODY, self.BODY.encode()):
            self.assertIs(
                verify_webhook_signature(body, self.SIGNATURE, self.SECRET), True
            )
        for body, signature, secret in [
            (self.BODY + " ", self.SIGNATURE, self.SECRET),
            (self.BODY, self.SIGNATURE, "another secret"),
            (self.BODY, None, self.SECRET),
            (self.BODY, "", self.SECRET),
            (self.BODY, self.SIGNATURE[7:], self.SECRET),
            (self.BODY, self.SIGNATURE + "0", self.SECRET),
            (self.BODY, "sha256=é", self.SECRET),
        ]:
            with self.subTest(signature=signature):
                self.assertIs(verify_webhook_signature(body, signature, secret), False)

    def test_rejects_an_empty_secret(self):
        with self.assertRaises(WalandValidationError):
            verify_webhook_signature(self.BODY, self.SIGNATURE, "")


class ErrorTest(ApiTest):
    def fail(self):
        with self.assertRaises(WalandError) as caught:
            self.client.send_message("1", text="Hi")
        return caught.exception

    def test_reads_api_errors(self):
        self.answer(401, {"statusCode": 401, "message": "Bad key", "error": "No"})
        error = self.fail()
        self.assertEqual((error.status_code, error.error), (401, "No"))
        self.assertEqual(str(error), "Bad key")

        self.answer(400, {"message": ["a is wrong", "b is wrong"]})
        self.assertEqual(self.fail().message, "a is wrong; b is wrong")

        self.answer(502, "<h1>Bad gateway</h1>")
        self.assertEqual(self.fail().body, "<h1>Bad gateway</h1>")

        self.answer(500, "")
        self.assertEqual(self.fail().message, "Request failed with status 500")

        self.answer(200, "not json")
        self.assertIn("not JSON", self.fail().message)

    def test_reports_a_timeout_as_408(self):
        self.answer(200, SENT, delay=0.5)
        self.client = WalandClient("k", "s", base_url=self.url, timeout=0.1)
        self.assertEqual(self.fail().status_code, 408)

    def test_never_follows_a_redirect_with_the_key(self):
        self.answer(302, "", headers={"Location": self.url + "/elsewhere"})
        self.assertEqual(self.fail().status_code, 302)
        self.assertEqual(len(self.requests), 1)


if __name__ == "__main__":
    unittest.main()
