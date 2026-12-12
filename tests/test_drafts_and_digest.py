import tempfile
import unittest
from pathlib import Path

from helpers import DATA, PROFILE
from jobradar import drafts
from jobradar.data import load_postings, load_profile
from jobradar.drafts import build_draft, export_draft
from jobradar.index import JobIndex
from jobradar.liveness import Liveness
from jobradar.matching import rank
from jobradar.notify import build_digest


class DraftTests(unittest.TestCase):
    def setUp(self):
        self.index = JobIndex(load_postings(DATA))
        self.profile = load_profile(PROFILE)
        self.result = rank(self.index, self.profile)[0]
        self.posting = self.index.postings[self.result.posting_id]

    def test_draft_is_marked_and_names_the_job(self):
        draft = build_draft(self.posting, self.profile, self.result)
        self.assertIn("ENTWURF", draft.body)
        self.assertIn(self.posting.title, draft.body)
        self.assertIn(self.profile.name, draft.body)

    def test_export_writes_a_reviewable_file(self):
        draft = build_draft(self.posting, self.profile, self.result)
        with tempfile.TemporaryDirectory() as tmp:
            path = export_draft(draft, tmp)
            self.assertTrue(path.exists())
            self.assertIn("Betreff:", path.read_text(encoding="utf-8"))
            self.assertEqual(path.parent, Path(tmp))

    def test_there_is_no_way_to_send(self):
        self.assertFalse(any(name.startswith("send") for name in dir(drafts)))

    def test_digest_lists_matches_and_state(self):
        entry = (self.posting, self.result, Liveness("open", "http 200"))
        text = build_digest([entry], today="2026-12-10")
        self.assertIn("2026-12-10", text)
        self.assertIn(self.posting.title, text)
        self.assertIn("open: open", text)


if __name__ == "__main__":
    unittest.main()
