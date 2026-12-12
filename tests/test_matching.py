import unittest

from helpers import DATA, PROFILE
from jobradar.data import load_postings, load_profile
from jobradar.index import JobIndex
from jobradar.matching import rank, score_posting, tech_terms
from jobradar.models import JobPosting, Profile


class MatchingTests(unittest.TestCase):
    def setUp(self):
        self.postings = load_postings(DATA)
        self.index = JobIndex(self.postings)
        self.profile = load_profile(PROFILE)

    def test_tech_terms_use_word_boundaries(self):
        self.assertIn("java", tech_terms("Wir nutzen Java und Spring"))
        self.assertNotIn("java", tech_terms("Wir nutzen JavaScript"))
        self.assertIn("ci/cd", tech_terms("CI/CD-Pipelines"))

    def test_relevant_postings_outrank_irrelevant_ones(self):
        ranked = {r.posting_id: r.score for r in rank(self.index, self.profile)}
        self.assertGreater(ranked["ml-vision-01"], ranked["java-01"])
        self.assertGreater(ranked["hpc-01"], ranked["data-eng-01"])
        self.assertGreater(ranked["ml-vision-01"], ranked["marketing-01"])

    def test_matched_and_missing_skills_are_reported(self):
        result = next(r for r in rank(self.index, self.profile) if r.posting_id == "llm-rag-01")
        self.assertIn("python", result.matched)
        self.assertIn("rag", result.gaps)

    def test_on_site_elsewhere_is_penalised(self):
        remote = JobPosting("a", "Dev", "F", "Berlin", "Python", remote=True)
        onsite = JobPosting("b", "Dev", "F", "Berlin", "Python", remote=False)
        self.assertLess(
            score_posting(onsite, self.profile).score, score_posting(remote, self.profile).score
        )
        self.assertTrue(score_posting(onsite, self.profile).notes)

    def test_too_many_hours_is_penalised(self):
        p = JobPosting("a", "Dev", "F", "Kaiserslautern", "Python", hours_per_week=40)
        q = JobPosting("b", "Dev", "F", "Kaiserslautern", "Python", hours_per_week=10)
        self.assertLess(score_posting(p, self.profile).score, score_posting(q, self.profile).score)

    def test_min_score_filters(self):
        everything = rank(self.index, self.profile, 0.0)
        strict = rank(self.index, self.profile, 0.5)
        self.assertLess(len(strict), len(everything))
        self.assertTrue(all(r.score >= 0.5 for r in strict))


if __name__ == "__main__":
    unittest.main()
