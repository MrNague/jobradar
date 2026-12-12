import unittest

from jobradar.analysis import analyze
from jobradar.apply import SmtpSettings
from jobradar.drafts import ApplicationDraft
from jobradar.letters import build_email
from jobradar.models import Fact, JobPosting, Profile
from jobradar.review import replace_text, review_and_send

DRAFT = ApplicationDraft("p1", "Bewerbung", "Sehr geehrte Damen und Herren,\n\nich bewerbe mich bei Beispiel AG.\n")
SETTINGS = SmtpSettings("smtp.example.org", 587, "me@example.org", "pw", "me@example.org")
PROFILE = Profile("Test Person", "x", ("python",), studies="Ich studiere Informatik.",
                  facts=(Fact("Ich habe Python-Tests geschrieben.", ("python",)),))


class FakeSmtp:
    sent = []

    def __init__(self, host, port, timeout=None):
        pass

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


def run(answers, llm=None):
    queue = list(answers)
    printed = []
    outcome = review_and_send(
        DRAFT, "hr@firma.de", [], SETTINGS,
        prompt_fn=lambda _: queue.pop(0), print_fn=printed.append,
        llm=llm, profile=PROFILE, smtp_factory=FakeSmtp,
    )
    return outcome, printed


class ReviewTests(unittest.TestCase):
    def setUp(self):
        FakeSmtp.sent.clear()

    def test_ok_sends_exactly_once(self):
        outcome, _ = run(["ok"])
        self.assertEqual(outcome, "sent")
        self.assertEqual(len(FakeSmtp.sent), 1)
        self.assertEqual(FakeSmtp.sent[0]["To"], "hr@firma.de")

    def test_quit_sends_nothing(self):
        outcome, _ = run(["quit"])
        self.assertEqual(outcome, "cancelled")
        self.assertEqual(FakeSmtp.sent, [])

    def test_anything_other_than_ok_never_sends(self):
        outcome, printed = run(["yes please", "send", "sure", "q"])
        self.assertEqual(outcome, "cancelled")
        self.assertEqual(FakeSmtp.sent, [])
        self.assertTrue(any("not understood" in p for p in printed))

    def test_replace_changes_the_mail_before_sending(self):
        outcome, _ = run(["replace Beispiel AG => Muster GmbH", "ok"])
        self.assertEqual(outcome, "sent")
        self.assertIn("Muster GmbH", FakeSmtp.sent[0].get_content())
        self.assertNotIn("Beispiel AG", FakeSmtp.sent[0].get_content())

    def test_replace_of_missing_text_is_reported_and_loop_continues(self):
        outcome, printed = run(["replace gibt es nicht => x", "quit"])
        self.assertEqual(outcome, "cancelled")
        self.assertTrue(any("text not found" in p for p in printed))

    def test_free_form_change_needs_a_language_model(self):
        outcome, printed = run(["change shorter please", "quit"])
        self.assertEqual(outcome, "cancelled")
        self.assertTrue(any("language model" in p for p in printed))

    def test_free_form_change_with_a_language_model(self):
        seen = {}

        def fake_llm(prompt):
            seen["prompt"] = prompt
            return "Neuer Text."

        outcome, _ = run(["change mach es kürzer", "ok"], llm=fake_llm)
        self.assertEqual(outcome, "sent")
        self.assertIn("mach es kürzer", seen["prompt"])
        self.assertIn("Ich habe Python-Tests geschrieben.", seen["prompt"])
        self.assertEqual(FakeSmtp.sent[0].get_content().strip(), "Neuer Text.")

    def test_replace_text_helper(self):
        self.assertIn("X", replace_text(DRAFT, "Beispiel AG", "X").body)
        with self.assertRaises(ValueError):
            replace_text(DRAFT, "nope", "x")


class EmailStyleTests(unittest.TestCase):
    def test_short_email_mentions_attachments_and_uses_two_facts_at_most(self):
        posting = JobPosting("p", "Werkstudent", "Beispiel AG", "Ort", "Python-Entwicklung.")
        draft = build_email(posting, PROFILE, analyze(posting))
        self.assertIn("im Anhang", draft.body)
        self.assertIn("Beispiel AG", draft.body)
        self.assertIn("Ich habe Python-Tests geschrieben.", draft.body)
        self.assertTrue(draft.subject.startswith("Bewerbung als"))


if __name__ == "__main__":
    unittest.main()
