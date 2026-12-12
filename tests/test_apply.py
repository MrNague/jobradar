import tempfile
import unittest
from pathlib import Path

from jobradar.apply import (
    SmtpSettings,
    build_message,
    find_emails,
    read_draft,
    send_application,
    smtp_settings_from_env,
)
from jobradar.drafts import ApplicationDraft, export_draft
from jobradar.llm_backend import anthropic_llm

DRAFT = ApplicationDraft("p1", "Bewerbung als Werkstudent", "Sehr geehrte Damen und Herren,\n\nText.\n")
SETTINGS = SmtpSettings("smtp.example.org", 587, "me@example.org", "secret", "me@example.org")


class FakeSmtp:
    instances = []

    def __init__(self, host, port, timeout=None):
        self.calls = []
        FakeSmtp.instances.append(self)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        return False

    def starttls(self):
        self.calls.append("starttls")

    def login(self, user, password):
        self.calls.append(("login", user))

    def send_message(self, message):
        self.calls.append(("send", message["To"]))


class ApplyTests(unittest.TestCase):
    def setUp(self):
        FakeSmtp.instances.clear()

    def test_find_emails_is_unique_and_ordered(self):
        text = "Mail an jobs@firma.de oder hr@firma.de, nochmal jobs@firma.de"
        self.assertEqual(find_emails(text), ["jobs@firma.de", "hr@firma.de"])
        self.assertEqual(find_emails("keine Adresse"), [])

    def test_settings_report_missing_variables(self):
        with self.assertRaises(ValueError) as ctx:
            smtp_settings_from_env({})
        self.assertIn("JOBRADAR_SMTP_HOST", str(ctx.exception))

    def test_settings_from_env(self):
        env = {"JOBRADAR_SMTP_HOST": "h", "JOBRADAR_SMTP_USER": "u@x.de", "JOBRADAR_SMTP_PASSWORD": "p"}
        s = smtp_settings_from_env(env)
        self.assertEqual((s.host, s.port, s.sender), ("h", 587, "u@x.de"))

    def test_bad_recipient_is_rejected(self):
        with self.assertRaises(ValueError):
            build_message(DRAFT, "not-an-address", "me@example.org")

    def test_missing_attachment_fails_before_anything_is_sent(self):
        with self.assertRaises(FileNotFoundError):
            send_application(DRAFT, "hr@firma.de", ["/no/such/file.pdf"], SETTINGS, lambda p: True, FakeSmtp)
        self.assertEqual(FakeSmtp.instances, [])

    def test_declined_confirmation_sends_nothing(self):
        sent = send_application(DRAFT, "hr@firma.de", [], SETTINGS, lambda preview: False, FakeSmtp)
        self.assertFalse(sent)
        self.assertEqual(FakeSmtp.instances, [])

    def test_confirmed_application_is_sent_with_attachment(self):
        shown = []
        with tempfile.TemporaryDirectory() as tmp:
            cv = Path(tmp) / "cv.pdf"
            cv.write_bytes(b"%PDF-1.4 test")

            def confirm(preview):
                shown.append(preview)
                return True

            sent = send_application(DRAFT, "hr@firma.de", [cv], SETTINGS, confirm, FakeSmtp)
        self.assertTrue(sent)
        self.assertIn("To:      hr@firma.de", shown[0])
        self.assertIn("cv.pdf", shown[0])
        self.assertIn("Subject: Bewerbung als Werkstudent", shown[0])
        self.assertEqual(FakeSmtp.instances[0].calls, ["starttls", ("login", "me@example.org"), ("send", "hr@firma.de")])

    def test_exported_draft_can_be_read_back(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = export_draft(DRAFT, tmp)
            back = read_draft(path)
        self.assertEqual(back.subject, DRAFT.subject)
        self.assertEqual(back.body.strip(), DRAFT.body.strip())

    def test_language_model_backend(self):
        def fake_post(payload, key):
            self.assertEqual(key, "k")
            self.assertEqual(payload["messages"][0]["content"], "Hallo")
            return {"content": [{"type": "text", "text": "Antwort"}, {"type": "other"}]}

        self.assertEqual(anthropic_llm(api_key="k", post=fake_post)("Hallo"), "Antwort")

    def test_language_model_backend_needs_a_key(self):
        import os
        from unittest import mock

        with mock.patch.dict(os.environ, {}, clear=True):
            with self.assertRaises(ValueError):
                anthropic_llm()


if __name__ == "__main__":
    unittest.main()
