import importlib.util
import unittest

from helpers import CASES, DATA, ROOT
from jobradar.backends import make_index
from jobradar.data import load_cases, load_postings
from jobradar.embedders import hashing_embedder
from jobradar.evaluation import evaluate
from jobradar.models import JobPosting
from jobradar.retrieval import DenseIndex, HybridIndex

HARD = ROOT / "data" / "eval_cases_hard.json"


class RetrievalTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.postings = load_postings(DATA)

    def test_hashing_embedder_is_deterministic_and_sees_inside_words(self):
        embed = hashing_embedder(dim=256)
        a, b = embed(["Bilderkennung", "Bilderkennung"])
        self.assertEqual(a, b)
        self.assertEqual(len(a), 256)

        def cosine(x, y):
            dot = sum(p * q for p, q in zip(x, y))
            return dot / ((sum(p * p for p in x) ** 0.5) * (sum(q * q for q in y) ** 0.5))

        related, unrelated, base = embed(["Bildverarbeitung", "Buchhaltung", "Bilderkennung"])
        self.assertGreater(cosine(base, related), cosine(base, unrelated))

    def test_dense_index_finds_the_right_posting(self):
        index = DenseIndex(self.postings, hashing_embedder())
        self.assertEqual(index.search("retrieval-augmented generation chunking", 1)[0].posting_id, "llm-rag-01")

    def test_prefixes_are_applied_to_queries_and_passages(self):
        seen = []

        def spy(texts):
            seen.extend(texts)
            return [[1.0, float(len(t) % 3)] for t in texts]

        index = DenseIndex(self.postings, spy, query_prefix="query: ", passage_prefix="passage: ")
        index.search("python")
        self.assertTrue(all(t.startswith("passage: ") for t in seen[:-1]))
        self.assertEqual(seen[-1], "query: python")

    def test_empty_query_and_duplicates(self):
        index = DenseIndex(self.postings, hashing_embedder())
        self.assertEqual(index.search("   "), [])
        p = JobPosting("x", "T", "F", "O", "text")
        with self.assertRaises(ValueError):
            DenseIndex([p, p], hashing_embedder())

    def test_hybrid_fuses_both_rankings(self):
        hybrid = make_index("hybrid", self.postings)
        hits = hybrid.search("Java Spring Kubernetes", 3)
        self.assertEqual(hits[0].posting_id, "java-01")
        self.assertEqual(len({h.posting_id for h in hits}), len(hits))
        with self.assertRaises(ValueError):
            HybridIndex()

    def test_all_offline_backends_solve_the_easy_cases(self):
        cases = load_cases(CASES)
        for name in ("tfidf", "chars", "hash", "hybrid"):
            result = evaluate(make_index(name, self.postings), cases, k=3)
            self.assertEqual(result["hit_at_3"], 1.0, name)

    def test_character_ngrams_beat_word_matching_on_inflections_and_compounds(self):
        # The hard cases were written to contain word forms that the postings do not
        # contain (Bildverarbeitung vs Bilderkennung, Daten-Pipelines vs Datenpipelines).
        # They show the mechanism on a tiny set; they are not a general benchmark.
        cases = load_cases(HARD)
        word = evaluate(make_index("tfidf", self.postings), cases, k=3)["hit_at_3"]
        chars = evaluate(make_index("chars", self.postings), cases, k=3)["hit_at_3"]
        hashed = evaluate(make_index("hash", self.postings), cases, k=3)["hit_at_3"]
        hybrid = evaluate(make_index("hybrid", self.postings), cases, k=3)["hit_at_3"]
        self.assertLess(word, 0.5)
        self.assertGreaterEqual(chars, 0.9)
        self.assertGreaterEqual(hashed, 0.9)
        self.assertGreaterEqual(hybrid, 0.9)

    def test_unknown_backend(self):
        with self.assertRaises(ValueError):
            make_index("magic", self.postings)

    @unittest.skipIf(importlib.util.find_spec("sentence_transformers"), "sentence-transformers is installed")
    def test_embeddings_backend_explains_the_missing_package(self):
        with self.assertRaises(ImportError) as ctx:
            make_index("embeddings", self.postings)
        self.assertIn("pip install sentence-transformers", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
