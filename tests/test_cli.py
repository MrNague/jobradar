import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from helpers import CASES, DATA, PROFILE, ROOT
from jobradar.cli import main


def run(*argv):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = main(list(argv))
    return code, out.getvalue()


class CliTests(unittest.TestCase):
    def test_search(self):
        code, out = run("search", "RAG Embeddings", "--data", str(DATA))
        self.assertEqual(code, 0)
        self.assertIn("LLM & RAG", out)

    def test_eval(self):
        code, out = run("eval", "--data", str(DATA), "--cases", str(CASES))
        self.assertEqual(code, 0)
        self.assertIn("hit_at_3: 1", out)

    def test_match(self):
        code, out = run("match", "--profile", str(PROFILE), "--data", str(DATA))
        self.assertEqual(code, 0)
        self.assertIn("Computer Vision", out)

    def test_digest_and_drafts(self):
        with tempfile.TemporaryDirectory() as tmp:
            digest = Path(tmp) / "digest.md"
            drafts = Path(tmp) / "drafts"
            code, out = run(
                "digest", "--profile", str(PROFILE), "--data", str(DATA),
                "--out", str(digest), "--drafts-dir", str(drafts),
            )
            self.assertEqual(code, 0)
            self.assertTrue(digest.exists())
            self.assertTrue(any(drafts.iterdir()))
            self.assertIn("nothing is sent", out)

    def test_fetch_reports_network_errors_without_a_traceback(self):
        err = io.StringIO()
        with mock.patch("jobradar.cli.arbeitsagentur.search", side_effect=OSError("offline")):
            with contextlib.redirect_stderr(err):
                code = main(["fetch", "Werkstudent KI", "--out", "unused.json"])
        self.assertEqual(code, 2)
        self.assertIn("fetch failed: offline", err.getvalue())

    def test_analyze_prints_verdicts(self):
        code, out = run("analyze", "--profile", str(PROFILE), "--data", str(DATA))
        self.assertEqual(code, 0)
        self.assertIn("poor", out)
        self.assertIn("good", out)

    def test_letter_is_written_for_one_posting(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, out = run("letter", "--profile", str(PROFILE), "--data", str(DATA), "--id", "llm-rag-01", "--out", tmp)
            self.assertEqual(code, 0)
            self.assertIn("Sehr geehrte Damen und Herren", out)
            self.assertTrue((Path(tmp) / "llm-rag-01.txt").exists())

    def test_apply_without_recipient_never_guesses(self):
        code, out = run("apply", "--profile", str(PROFILE), "--data", str(DATA), "--id", "llm-rag-01")
        self.assertEqual(code, 2)
        self.assertIn("no e-mail address", out)

    def test_apply_dry_run_sends_nothing(self):
        import os
        from unittest import mock

        with mock.patch.dict(os.environ, {}, clear=True):
            code, out = run(
                "apply", "--profile", str(PROFILE), "--data", str(DATA), "--id", "llm-rag-01",
                "--to", "hr@firma.de", "--dry-run",
            )
        self.assertEqual(code, 0)
        self.assertIn("dry run: nothing was sent", out)
        self.assertIn("To:      hr@firma.de", out)

    def test_apply_without_smtp_settings_stops(self):
        import os
        from unittest import mock

        with mock.patch.dict(os.environ, {}, clear=True):
            code, _ = run(
                "apply", "--profile", str(PROFILE), "--data", str(DATA), "--id", "llm-rag-01",
                "--to", "hr@firma.de", "--log", "unused.log",
            )
        self.assertEqual(code, 2)

    def test_unknown_posting_id(self):
        code, _ = run("letter", "--profile", str(PROFILE), "--data", str(DATA), "--id", "nope")
        self.assertEqual(code, 2)

    def test_eval_compares_several_backends(self):
        code, out = run("eval", "--data", str(DATA), "--cases", str(ROOT / "data" / "eval_cases_hard.json"), "--backends", "tfidf,chars")
        self.assertEqual(code, 0)
        self.assertIn("[tfidf]", out)
        self.assertIn("[chars]", out)

    def test_search_with_the_character_backend(self):
        code, out = run("search", "Bildverarbeitung neuronale Netze", "--data", str(DATA), "--backend", "chars", "-k", "1")
        self.assertEqual(code, 0)
        self.assertIn("Computer Vision", out)

    def test_eval_rejects_an_unknown_backend(self):
        import contextlib

        with contextlib.redirect_stderr(io.StringIO()):
            code = main(["eval", "--data", str(DATA), "--backends", "nope"])
        self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
