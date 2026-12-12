import unittest

from helpers import DATA
from jobradar.ats import ats_report
from jobradar.cvrewrite import build_cv, detect_name, first_project_line
from jobradar.cvtext import CvError, extract_cv_text
from jobradar.data import load_postings
from jobradar.intake import build_intake, find_hours, find_place, find_skills
from jobradar.letterform import default_fields, render_letter
from jobradar.models import JobPosting
from jobradar.service import ServiceError
from jobradar.workspace import Workspace

CV = (
    "Pascal Nague\npascal@example.org +49 170 1234567\n"
    "Berufserfahrung: Werkstudent, Python, PyTorch, FastAPI, Docker, Git, RAG, LLM.\n"
    "Ausbildung: Informatik B.Sc.\nKenntnisse: Python, SQL basics. " + "Projekt Text. " * 40
)
DESCRIPTION = "Ich suche eine Werkstudentenstelle in Kassel, 20 Stunden pro Woche, im Bereich KI, LLM und Python."
LONG_POSTING = (
    "Werkstudent KI (m/w/d)\nDu arbeitest mit Python, LLM, Kubernetes und SQL an Datenpipelines. "
    "Datenpipelines sind unser Kern, Datenpipelines brauchen Sorgfalt. Du bringst Erfahrung mit RAG mit."
)


def fake_source(queries, place):
    fake_source.calls.append((tuple(queries), place))
    return [
        JobPosting("a1", "Werkstudent KI (m/w/d)", "ACME", "Kassel",
                   "Python LLM RAG Docker. Werkstudent im Bereich KI, Kassel.", "https://x/a1", True),
        JobPosting("a2", "Buchhaltung Werkstudent", "Zahlen GmbH", "Hamburg",
                   "Buchhaltung und Rechnungsstellung in Hamburg.", "https://x/a2"),
    ]


fake_source.calls = []


class IntakeTests(unittest.TestCase):
    def test_reads_skills_place_and_hours(self):
        self.assertIn("pytorch", find_skills(CV))
        self.assertEqual(find_place(DESCRIPTION), "Kassel")
        self.assertEqual(find_hours(DESCRIPTION), 20)

    def test_queries_follow_the_description(self):
        intake = build_intake(CV, DESCRIPTION)
        self.assertEqual(intake.queries[0], "Werkstudent KI")
        self.assertEqual(intake.profile.locations, ("Kassel",))
        self.assertEqual(intake.profile.availability_hours, 20)

    def test_internship_wording_changes_the_query(self):
        intake = build_intake(CV, "Je cherche un stage en python")
        self.assertTrue(intake.queries[0].startswith("Praktikum"))


class CvTextTests(unittest.TestCase):
    def test_text_file(self):
        self.assertEqual(extract_cv_text("cv.txt", "Grüße ".encode("utf-8")), "Grüße")

    def test_rejects_empty_unknown_and_big_files(self):
        with self.assertRaises(CvError):
            extract_cv_text("cv.txt", b"")
        with self.assertRaises(CvError):
            extract_cv_text("cv.exe", b"abc")
        with self.assertRaises(CvError):
            extract_cv_text("cv.txt", b"x" * 5_000_001)

    def test_broken_pdf_gives_a_clear_error(self):
        with self.assertRaises(CvError):
            extract_cv_text("cv.pdf", b"%PDF-1.4 not really a pdf")


class AtsTests(unittest.TestCase):
    def setUp(self):
        self.profile = build_intake(CV, DESCRIPTION + " Ich kann auch SQL.").profile

    def test_found_missing_and_declared_skills(self):
        report = ats_report(CV, LONG_POSTING, self.profile)
        self.assertIn("python", report["found"])
        self.assertIn("kubernetes", report["missing_tech"])
        self.assertIn("kubernetes", report["gaps"])  # not declared: a real gap, not advice to add it
        self.assertNotIn("kubernetes", report["add_to_cv"])
        self.assertIn("datenpipelines", report["missing_other"])
        self.assertTrue(0 < report["score"] < 100)

    def test_declared_skill_missing_from_cv_is_advised(self):
        cv = CV.replace("SQL", "Datenbanken")
        profile = build_intake(cv, DESCRIPTION + " Ich kann auch SQL.").profile
        self.assertIn("sql", ats_report(cv, LONG_POSTING, profile)["add_to_cv"])

    def test_basic_checks(self):
        report = ats_report("Kurz", LONG_POSTING, self.profile)
        labels = {c["label"]: c["ok"] for c in report["checks"]}
        self.assertFalse(labels["E-mail address"])
        self.assertFalse(labels["Plain text readable"])
        self.assertEqual(report["summary_suggestion"], "")


class LetterFormTests(unittest.TestCase):
    posting = JobPosting("a1", "Werkstudent KI", "ACME", "Kassel", "x")

    def test_missing_required_fields_are_listed_not_invented(self):
        out = render_letter(self.posting, {"sender": "Pascal", "recipient": "Sehr geehrte Frau Müller,"})
        self.assertEqual(len(out["missing"]), 2)
        self.assertNotIn("Erfahrung in", out["body"])
        self.assertIn("Sehr geehrte Frau Müller,", out["body"])
        self.assertTrue(out["body"].endswith("Pascal"))

    def test_filled_letter_uses_the_user_text(self):
        values = {"sender": "Pascal", "recipient": "Guten Tag,", "motivation": "Ich mag Ihr Produkt.",
                  "proof": "Ich baute ein RAG-System.", "skills": "Python", "availability": "20 Stunden"}
        out = render_letter(self.posting, values)
        self.assertEqual(out["missing"], [])
        for text in ("Ich mag Ihr Produkt.", "Ich baute ein RAG-System.", "Python", "ACME"):
            self.assertIn(text, out["body"])

    def test_defaults_come_from_the_profile(self):
        profile = build_intake(CV, DESCRIPTION).profile
        values = default_fields(self.posting, profile, ("python",))
        self.assertEqual(values["skills"], "python")
        self.assertIn("20 Stunden", values["availability"])


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        fake_source.calls.clear()
        self.ws = Workspace(fake_source, fallback=load_postings(DATA))

    def test_full_flow(self):
        created = self.ws.create(CV, DESCRIPTION)
        sid = created["id"]
        self.assertEqual(created["source"], "live")
        self.assertEqual(created["count"], 2)
        self.assertEqual(fake_source.calls[0][1], "Kassel")

        ranking = self.ws.ranking(sid)
        self.assertEqual(ranking["rows"][0]["id"], "a1")
        self.assertGreater(ranking["rows"][0]["percent"], 0)
        self.assertEqual(ranking["hidden"], 1)  # the accounting job is filtered as "poor"
        self.assertEqual(len(self.ws.ranking(sid, include_poor=True)["rows"]), 2)

        with self.assertRaises(ServiceError) as ctx:
            self.ws.ats(sid, "a1")
        self.assertEqual(ctx.exception.code, "invalid")
        self.ws.paste_text(sid, "a1", LONG_POSTING)
        report = self.ws.ats(sid, "a1")
        self.assertIn("kubernetes", report["gaps"])
        self.assertTrue(self.ws.ranking(sid)["rows"][0]["has_text"])

        form = self.ws.letter_form(sid, "a1")
        self.assertIn("motivation", [f["key"] for f in form["fields"]])
        letter = self.ws.letter(sid, "a1", {"sender": "P", "motivation": "Weil.", "proof": "Projekt."})
        self.assertIn("Weil.", letter["body"])
        again = self.ws.letter_form(sid, "a1")  # what the user typed is kept
        self.assertEqual({f["key"]: f["value"] for f in again["fields"]}["motivation"], "Weil.")

    def test_input_is_checked(self):
        with self.assertRaises(ServiceError):
            self.ws.create("short", DESCRIPTION)
        with self.assertRaises(ServiceError):
            self.ws.create(CV, "kurz")
        sid = self.ws.create(CV, DESCRIPTION)["id"]
        with self.assertRaises(ServiceError):
            self.ws.paste_text(sid, "a1", "too short")
        with self.assertRaises(ServiceError):
            self.ws.paste_text(sid, "nope", LONG_POSTING)
        with self.assertRaises(ServiceError) as ctx:
            self.ws.overview("unknown")
        self.assertEqual(ctx.exception.code, "not_found")

    def test_falls_back_to_local_postings_when_offline(self):
        def offline(queries, place):
            raise OSError("no network")

        ws = Workspace(offline, fallback=load_postings(DATA))
        created = ws.create(CV, DESCRIPTION)
        self.assertEqual(created["source"], "fallback")
        self.assertIn("not reachable", created["notice"])
        self.assertGreater(created["count"], 0)

    def test_empty_search_is_reported(self):
        ws = Workspace(lambda q, p: [], fallback=[])
        created = ws.create(CV, DESCRIPTION)
        self.assertEqual(created["count"], 0)
        self.assertIn("no posting", created["notice"])
        self.assertEqual(ws.ranking(created["id"])["rows"], [])

    def test_old_sessions_are_dropped(self):
        first = self.ws.create(CV, DESCRIPTION)["id"]
        for _ in range(25):
            self.ws.create(CV, DESCRIPTION)
        with self.assertRaises(ServiceError):
            self.ws.overview(first)


SECTION_CV = (
    "01 Studium & Schulbildung\nPascal Nague\npascal@example.org +49 170 1234567\n"
    "Berufserfahrung\nWerkstudent bei Firma X, Python Pipelines mit Docker gebaut.\n"
    "Projekte\n- ImmoLens: Preisvorhersage mit PyTorch und FastAPI im Team gebaut\n"
    "Studium\nB.Sc. Informatik RPTU\nKenntnisse\nPython, PyTorch\nSprachen\nDeutsch C1\n"
)


class CvRewriteTests(unittest.TestCase):
    def test_name_is_not_a_section_heading(self):
        self.assertEqual(detect_name(SECTION_CV), "Pascal Nague")
        self.assertEqual(build_intake(SECTION_CV, "").profile.name, "Pascal Nague")
        self.assertEqual(detect_name("Kenntnisse\nPython"), "")

    def test_build_cv_keeps_text_and_adds_only_confirmed_skills(self):
        out = build_cv(SECTION_CV, "Pascal Nague", "Werkstudent KI", ["sql"], "de")
        self.assertTrue(out.startswith("Pascal Nague\npascal@example.org"))
        self.assertIn("ImmoLens", out)
        self.assertIn("SQL", out)
        self.assertNotIn("Kubernetes", out)
        self.assertEqual(out.count("pascal@example.org"), 1)  # contact data is not repeated inside sections
        self.assertLess(out.index("Kenntnisse"), out.index("Berufserfahrung"))
        self.assertIn("ImmoLens", first_project_line(SECTION_CV))


class RewriteFlowTests(unittest.TestCase):
    def setUp(self):
        self.ws = Workspace(fake_source, fallback=load_postings(DATA))
        self.sid = self.ws.create(SECTION_CV + "Python, Docker, Git. " * 20, DESCRIPTION)["id"]
        self.ws.paste_text(self.sid, "a1", LONG_POSTING)

    def test_questions_need_the_posting_text(self):
        other = self.ws.create(SECTION_CV, DESCRIPTION)["id"]
        with self.assertRaises(ServiceError):
            self.ws.rewrite_questions(other, "a1")

    def test_only_confirmed_skills_enter_the_new_cv(self):
        questions = self.ws.rewrite_questions(self.sid, "a1")
        self.assertEqual(questions["name"], "Pascal Nague")
        self.assertIn("kubernetes", questions["ask"])
        skipped = self.ws.rewrite(self.sid, "a1", [])
        self.assertNotIn("Kubernetes", skipped["draft"])
        self.assertIn("Kubernetes", skipped["skipped"])
        accepted = self.ws.rewrite(self.sid, "a1", ["kubernetes", "cobol"])
        self.assertIn("Kubernetes", accepted["draft"])
        self.assertNotIn("cobol", accepted["draft"].lower())  # not asked for: refused
        self.assertGreater(accepted["match_after"], skipped["match_after"])

    def test_threshold_and_letter_use_the_verified_cv(self):
        result = self.ws.rewrite(self.sid, "a1", ["kubernetes"], name="Pascal C. Nague")
        self.assertEqual(result["threshold"], 90)
        self.assertEqual(result["ready"], result["match_after"] >= 90)
        match = self.ws.confirm_cv(self.sid, "a1", result["draft"])
        self.assertEqual(match["threshold"], 90)
        with self.assertRaises(ServiceError):
            self.ws.confirm_cv(self.sid, "a1", "zu kurz")
        form = {f["key"]: f["value"] for f in self.ws.letter_form(self.sid, "a1")["fields"]}
        self.assertEqual(form["sender"], "Pascal C. Nague")
        self.assertIn("ACME", form["motivation"])
        self.assertIn("ImmoLens", form["proof"])
        self.assertIsNotNone(self.ws.letter_form(self.sid, "a1")["match"])


class LanguageTests(unittest.TestCase):
    def test_every_message_exists_in_three_languages(self):
        from jobradar.messages import M

        for key, variants in M.items():
            self.assertEqual(len(variants), 3, key)
            self.assertTrue(all(v.strip() for v in variants), key)
            # the same placeholders in every language
            import re
            holes = [set(re.findall(r"{(\w+)}", v)) for v in variants]
            self.assertEqual(holes[0], holes[1], key)
            self.assertEqual(holes[0], holes[2], key)

    def test_errors_and_labels_follow_the_language(self):
        ws = Workspace(fake_source)
        with self.assertRaises(ServiceError) as ctx:
            ws.create("short", DESCRIPTION, "fr")
        self.assertIn("CV", ctx.exception.message)
        self.assertIn("trop court", ctx.exception.message)
        sid = ws.create(CV, DESCRIPTION, "de")["id"]
        labels = [f["label"] for f in ws.letter_form(sid, "a1", "de")["fields"]]
        self.assertIn("Dein Name", labels)
        self.assertIn("Ton nom", [f["label"] for f in ws.letter_form(sid, "a1", "fr")["fields"]])
        self.assertEqual(ws.letter_form(sid, "a1", "xx")["fields"][0]["label"], "Your name")

    def test_ats_checks_are_translated(self):
        profile = build_intake(CV, DESCRIPTION).profile
        labels = [c["label"] for c in ats_report("Kurz", LONG_POSTING, profile, "fr")["checks"]]
        self.assertIn("Adresse e-mail", labels)


if __name__ == "__main__":
    unittest.main()
