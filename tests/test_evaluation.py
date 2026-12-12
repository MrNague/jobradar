import unittest

from helpers import CASES, DATA
from jobradar.data import load_cases, load_postings
from jobradar.evaluation import evaluate
from jobradar.index import JobIndex


class EvaluationTests(unittest.TestCase):
    def setUp(self):
        self.index = JobIndex(load_postings(DATA))

    def test_labelled_queries_are_found(self):
        result = evaluate(self.index, load_cases(CASES), k=3)
        self.assertEqual(result["hit_at_3"], 1.0)
        self.assertGreaterEqual(result["mrr"], 0.8)

    def test_wrong_labels_score_zero(self):
        result = evaluate(self.index, [{"query": "Java Spring", "relevant": ["marketing-01"]}], k=1)
        self.assertEqual(result["hit_at_1"], 0.0)

    def test_no_cases_raises(self):
        with self.assertRaises(ValueError):
            evaluate(self.index, [])


if __name__ == "__main__":
    unittest.main()
