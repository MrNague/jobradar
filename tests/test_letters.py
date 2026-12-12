import unittest

from jobradar.analysis import analyze
from jobradar.letters import build_letter, build_prompt, pick_facts
from jobradar.models import Fact, JobPosting, Profile

FACTS = (
    Fact("FASTAPI-FAKT", ("fastapi", "api")),
    Fact("LLM-FAKT", ("llm", "sprachmodell")),
    Fact("BEHOERDE-FAKT", ("behörde", "verwaltung")),
    Fact("TEAM-FAKT", ("*",)),
)
PROFILE = Profile(
    name="Test Person",
    summary="x",
    skills=("python",),
    studies="Ich studiere Informatik.",
    languages_line="Deutsch C1.",
    home_city="Kaiserslautern",
    onsite_days_per_week=1,
    facts=FACTS,
)
POSTING = JobPosting(
    "p1", "Werkstudent (m/w/d)", "Beispiel AG", "Kassel",
    "Werkstudent im Bereich KI (m/w/d). Geschäftsstelle in Kassel. Entwicklung mit FastAPI und "
    "Sprachmodellen. Mobiles Arbeiten möglich. Deutsch erforderlich.",
)


class LetterTests(unittest.TestCase):
    def test_only_matching_facts_are_chosen(self):
        chosen = pick_facts(POSTING, PROFILE)
        self.assertIn("FASTAPI-FAKT", chosen)
        self.assertIn("LLM-FAKT", chosen)
        self.assertNotIn("BEHOERDE-FAKT", chosen)

    def test_generic_facts_fill_in_when_nothing_matches(self):
        other = JobPosting("p2", "Werkstudent", "X", "Y", "Aufgaben im Team.")
        self.assertEqual(pick_facts(other, PROFILE), ["TEAM-FAKT"])

    def test_letter_has_the_expected_parts(self):
        draft = build_letter(POSTING, PROFILE, analyze(POSTING))
        self.assertEqual(draft.subject, "Bewerbung als Werkstudent im Bereich KI (m/w/d)")
        body = draft.body
        self.assertTrue(body.startswith("Sehr geehrte Damen und Herren,"))
        self.assertIn("Beispiel AG", body)
        self.assertIn("Ich studiere Informatik.", body)
        self.assertIn("FASTAPI-FAKT", body)
        self.assertIn("Deutsch C1.", body)
        self.assertTrue(body.rstrip().endswith("Test Person"))

    def test_on_site_job_with_mobile_work_mentions_both(self):
        body = build_letter(POSTING, PROFILE, analyze(POSTING)).body
        self.assertIn("einmal pro Woche vor Ort in Kassel", body)
        self.assertIn("mobile Arbeiten", body)

    def test_without_mobile_work_the_letter_asks(self):
        text = JobPosting("p3", "Werkstudent", "X", "Kassel", "Büro in Kassel. FastAPI.")
        body = build_letter(text, PROFILE, analyze(text)).body
        self.assertIn("Ist darüber hinaus mobiles Arbeiten möglich?", body)

    def test_language_model_gets_only_the_chosen_facts(self):
        seen = {}

        def fake_llm(prompt):
            seen["prompt"] = prompt
            return "Sehr geehrte Damen und Herren,\n\nText.\n\nMit freundlichen Grüßen\nTest Person"

        draft = build_letter(POSTING, PROFILE, analyze(POSTING), llm=fake_llm)
        self.assertIn("FASTAPI-FAKT", seen["prompt"])
        self.assertNotIn("BEHOERDE-FAKT", seen["prompt"])
        self.assertIn("Erfinde nichts", seen["prompt"])
        self.assertIn("Text.", draft.body)

    def test_prompt_contains_the_posting(self):
        fit = analyze(POSTING)
        prompt = build_prompt(POSTING, PROFILE, fit, ["A"])
        self.assertIn("Beispiel AG", prompt)
        self.assertIn("Geschäftsstelle in Kassel", prompt)


if __name__ == "__main__":
    unittest.main()
