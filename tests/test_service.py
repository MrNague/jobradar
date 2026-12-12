import smtplib
import tempfile
import unittest
from pathlib import Path

from helpers import DATA, PROFILE
from jobradar.apply import SmtpSettings
from jobradar.data import load_postings, load_profile
from jobradar.index import JobIndex
from jobradar.service import JobRadarService, ServiceError

SETTINGS = SmtpSettings("smtp.example.org", 587, "me@example.org", "pw", "me@example.org")
POSTING = "llm-rag-01"


class FakeSmtp:
    sent = []
    fail = False

    def __init__(self, host, port, timeout=None):
        if FakeSmtp.fail:
            raise OSError("connection refused")

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        return False

    def starttls(self):
        pass

    def login(self, user, password):
        pass

    def send_message(self, message):
        FakeSmtp.sent.append(message)


def not_configured():
    raise ValueError("missing environment variables: JOBRADAR_SMTP_HOST")


class ServiceTests(unittest.TestCase):
    def setUp(self):
        FakeSmtp.sent.clear()
        FakeSmtp.fail = False
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        (self.dir / "cv.pdf").write_bytes(b"%PDF-1.4 cv")
        (self.dir / "grades.pdf").write_bytes(b"%PDF-1.4 grades")
        self.index = JobIndex(load_postings(DATA))
        self.profile = load_profile(PROFILE)
        self.service = self.make()

    def make(self, loader=lambda: SETTINGS):
        return JobRadarService(
            self.index, self.profile, attachment_dir=self.dir,
            log_path=self.dir / "applications.log", settings_loader=loader, smtp_factory=FakeSmtp,
        )

    def preview(self, service=None, **override):
        args = dict(posting_id=POSTING, to="hr@firma.de", subject="Bewerbung", body="Text", attachments=["cv.pdf"])
        args.update(override)
        return (service or self.service).preview(**args)

    # ---- reading ----

    def test_list_hides_non_technical_postings_unless_asked(self):
        ids = [r["id"] for r in self.service.list_postings()]
        self.assertNotIn("marketing-01", ids)
        everything = [r["id"] for r in self.service.list_postings(include_poor=True)]
        self.assertIn("marketing-01", everything)

    def test_rows_carry_what_a_screen_needs(self):
        row = self.service.list_postings()[0]
        for key in ("id", "title", "company", "score", "fit", "matched", "gaps", "applied", "url"):
            self.assertIn(key, row)
        self.assertIn(row["fit"]["verdict"], ("good", "maybe"))

    def test_rows_are_sorted_by_score(self):
        scores = [r["score"] for r in self.service.list_postings(include_poor=True)]
        self.assertEqual(scores, sorted(scores, reverse=True))

    def test_detail_has_description_and_emails(self):
        detail = self.service.get_posting(POSTING)
        self.assertIn("retrieval", detail["description"])
        self.assertEqual(detail["emails"], [])

    def test_unknown_posting(self):
        with self.assertRaises(ServiceError) as ctx:
            self.service.get_posting("nope")
        self.assertEqual(ctx.exception.code, "not_found")

    def test_search(self):
        self.assertEqual(self.service.search("RAG Embeddings", 1)[0]["id"], POSTING)

    def test_attachment_list(self):
        self.assertEqual(self.service.attachments(), ["cv.pdf", "grades.pdf"])
        none = JobRadarService(self.index, self.profile)
        self.assertEqual(none.attachments(), [])

    # ---- writing ----

    def test_letter_styles(self):
        email = self.service.make_letter(POSTING, "email")
        letter = self.service.make_letter(POSTING, "letter")
        self.assertIn("im Anhang", email["body"])
        self.assertNotIn("im Anhang", letter["body"])
        with self.assertRaises(ServiceError) as ctx:
            self.service.make_letter(POSTING, "poem")
        self.assertEqual(ctx.exception.code, "invalid")

    # ---- preview and send ----

    def test_preview_validates_its_input(self):
        for override in ({"to": "not-an-address"}, {"subject": "  "}, {"body": ""}):
            with self.assertRaises(ServiceError) as ctx:
                self.preview(**override)
            self.assertEqual(ctx.exception.code, "invalid")

    def test_attachments_must_be_listed_files_and_cannot_escape_the_folder(self):
        for name in ("missing.pdf", "../secret.txt", "sub/cv.pdf", "/etc/passwd"):
            with self.assertRaises(ServiceError) as ctx:
                self.preview(attachments=[name])
            self.assertEqual(ctx.exception.code, "invalid", name)

    def test_preview_shows_the_exact_mail(self):
        result = self.preview()
        self.assertIn("To:      hr@firma.de", result["preview"])
        self.assertIn("cv.pdf", result["preview"])
        self.assertTrue(result["can_send"])
        self.assertEqual(result["warnings"], [])

    def test_nothing_is_sent_by_previewing(self):
        self.preview()
        self.assertEqual(FakeSmtp.sent, [])

    def test_send_needs_a_preview(self):
        with self.assertRaises(ServiceError) as ctx:
            self.service.send("0123456789")
        self.assertEqual(ctx.exception.code, "not_found")

    def test_preview_then_send(self):
        result = self.preview()
        outcome = self.service.send(result["preview_id"])
        self.assertEqual(outcome, {"status": "sent", "to": "hr@firma.de"})
        self.assertEqual(len(FakeSmtp.sent), 1)
        self.assertEqual(FakeSmtp.sent[0]["To"], "hr@firma.de")
        self.assertEqual(len(list(FakeSmtp.sent[0].iter_attachments())), 1)
        self.assertTrue(self.service.get_posting(POSTING)["applied"])

    def test_the_id_is_random_and_the_content_is_the_one_that_was_previewed(self):
        first = self.preview(body="Version A")
        second = self.preview(body="Version B")
        self.assertNotEqual(first["preview_id"], second["preview_id"])
        self.service.send(first["preview_id"])
        self.assertIn("Version A", FakeSmtp.sent[0].get_body(("plain",)).get_content())

    def test_a_preview_can_be_sent_only_once(self):
        result = self.preview()
        self.service.send(result["preview_id"])
        with self.assertRaises(ServiceError) as ctx:
            self.service.send(result["preview_id"])
        self.assertIn(ctx.exception.code, ("not_found", "conflict"))
        self.assertEqual(len(FakeSmtp.sent), 1)

    def test_a_second_application_to_the_same_posting_is_refused(self):
        self.service.send(self.preview()["preview_id"])
        again = self.preview(body="Neue Version")
        self.assertFalse(again["can_send"])
        self.assertTrue(any("already applied" in w for w in again["warnings"]))
        with self.assertRaises(ServiceError) as ctx:
            self.service.send(again["preview_id"])
        self.assertEqual(ctx.exception.code, "conflict")
        self.assertEqual(len(FakeSmtp.sent), 1)

    def test_without_smtp_settings_the_preview_works_but_sending_does_not(self):
        service = self.make(loader=not_configured)
        result = self.preview(service=service)
        self.assertFalse(result["can_send"])
        self.assertTrue(any("not set up" in w for w in result["warnings"]))
        with self.assertRaises(ServiceError) as ctx:
            service.send(result["preview_id"])
        self.assertEqual(ctx.exception.code, "unavailable")
        self.assertEqual(FakeSmtp.sent, [])

    def test_a_failed_send_is_reported_and_not_recorded(self):
        result = self.preview()
        FakeSmtp.fail = True
        with self.assertRaises(ServiceError) as ctx:
            self.service.send(result["preview_id"])
        self.assertEqual(ctx.exception.code, "unavailable")
        self.assertFalse(self.service.get_posting(POSTING)["applied"])
        FakeSmtp.fail = False
        self.assertEqual(self.service.send(result["preview_id"])["status"], "sent")


if __name__ == "__main__":
    unittest.main()
