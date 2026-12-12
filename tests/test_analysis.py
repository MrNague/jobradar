import unittest

from jobradar.analysis import analyze
from jobradar.models import JobPosting


def posting(text, title="Werkstudent (m/w/d)"):
    return JobPosting("x", title, "Firma", "Ort", text)


ENGINEERING = (
    "Werkstudent im Bereich KI (m/w/d). Der Einsatz erfolgt an unserer Geschäftsstelle in Kassel. "
    "Befristete Teilzeitstelle mit maximal 20 Stunden/Woche. Entwicklung von KI-Lösungen in der "
    "Softwareentwicklung mit Java, Python und SQL. Kenntnisse in der Nutzung von KI-Sprachmodellen. "
    "Sehr gute Deutschkenntnisse (Niveau C1). Mobiles Arbeiten mit flexiblen Arbeitszeiten. "
    "Die Stelle ist nach Entgeltgruppe 6 TVöD-VKA bewertet."
)


class AnalysisTests(unittest.TestCase):
    def test_technical_posting_is_good_and_details_are_read(self):
        fit = analyze(posting(ENGINEERING))
        self.assertEqual(fit.verdict, "good")
        self.assertEqual(fit.headline, "Werkstudent im Bereich KI (m/w/d)")
        self.assertEqual(fit.onsite_city, "Kassel")
        self.assertTrue(fit.mobile_possible)
        self.assertEqual(fit.hours_max, 20)
        self.assertTrue(fit.german_required)
        self.assertTrue(fit.pay_hint.startswith("Entgeltgruppe 6"))
        self.assertFalse(fit.master_required)

    def test_video_and_social_media_job_is_poor(self):
        text = "Content für Blogs, Podcast und Social-Media. Journalistische Beiträge, Videoproduktion, redaktionelle Arbeit."
        self.assertEqual(analyze(posting(text)).verdict, "poor")

    def test_accounting_job_is_poor(self):
        text = "Accounting und Controlling. Du studierst BWL oder Wirtschaftswissenschaften."
        self.assertEqual(analyze(posting(text)).verdict, "poor")

    def test_research_management_with_ai_topics_is_poor(self):
        text = (
            "Recherchen, Präsentationen und Whitepapers im Forschungsmanagement, Organisation von "
            "Veranstaltungen. Themen: Künstliche Intelligenz und Robotik."
        )
        self.assertEqual(analyze(posting(text)).verdict, "poor")

    def test_vague_text_is_maybe(self):
        self.assertEqual(analyze(posting("Unterstützung im Team.")).verdict, "maybe")

    def test_master_requirement_is_detected_but_thesis_supervision_is_not(self):
        asks = analyze(posting("Du studierst Informatik oder ein verwandtes Fach im Master."))
        self.assertTrue(asks.master_required)
        offers = analyze(posting("Möglichkeit zur Betreuung von Bachelor- oder Masterarbeiten."))
        self.assertFalse(offers.master_required)

    def test_hours_range_uses_the_upper_bound(self):
        self.assertEqual(analyze(posting("Arbeitszeit: 15-20 Stunden pro Woche")).hours_max, 20)


if __name__ == "__main__":
    unittest.main()
