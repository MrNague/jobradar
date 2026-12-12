import unittest

from helpers import DATA
from jobradar.data import load_postings
from jobradar.index import JobIndex
from jobradar.models import JobPosting


class IndexTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index = JobIndex(load_postings(DATA))

    def test_best_hit_matches_the_topic(self):
        hits = self.index.search("RAG Embeddings Retrieval", k=3)
        self.assertEqual(hits[0].posting_id, "llm-rag-01")
        self.assertGreater(hits[0].score, 0.0)

    def test_k_limits_results_and_one_hit_per_posting(self):
        hits = self.index.search("Python Machine Learning", k=2)
        self.assertLessEqual(len(hits), 2)
        self.assertEqual(len({h.posting_id for h in hits}), len(hits))

    def test_unknown_words_give_no_hits(self):
        self.assertEqual(self.index.search("zzzzqqq"), [])
        self.assertEqual(self.index.search(""), [])

    def test_duplicate_ids_are_rejected(self):
        p = JobPosting("x", "Titel", "Firma", "Ort", "Text")
        with self.assertRaises(ValueError):
            JobIndex([p, p])

    def test_empty_index_is_rejected(self):
        with self.assertRaises(ValueError):
            JobIndex([])


if __name__ == "__main__":
    unittest.main()
