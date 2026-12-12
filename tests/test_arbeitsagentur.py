import base64
import unittest
import urllib.error

from jobradar.sources import arbeitsagentur

V6 = {
    "maxErgebnisse": 2,
    "ergebnisliste": [
        {
            "referenznummer": "10001-123-S",
            "stellenangebotsTitel": "Werkstudent KI",
            "firma": "Beispiel GmbH",
            "stellenlokationen": [{"adresse": {"ort": "Kaiserslautern"}}],
            "homeofficemoeglich": True,
        },
        {
            "referenznummer": "10001-999-S",
            "stellenangebotsTitel": "Werkstudent Daten",
            "firma": "Andere AG",
            "stellenlokationen": [{"adresse": {"ort": "Mainz"}}],
        },
        {"stellenangebotsTitel": "ohne Referenznummer"},
    ],
}

LEGACY = {
    "stellenangebote": [
        {
            "refnr": "10002-1-S",
            "titel": "Werkstudent Python",
            "arbeitgeber": "Alt GmbH",
            "arbeitsort": {"ort": "Landau"},
        }
    ]
}


def make_fetch(detail_by_ref):
    seen = []

    def fetch(url):
        seen.append(url)
        if "/v6/jobs" in url:
            return V6
        token = url.rsplit("/", 1)[-1]
        ref = base64.b64decode(token).decode()
        value = detail_by_ref[ref]
        if isinstance(value, int):
            raise urllib.error.HTTPError(url, value, "gone", None, None)
        return {"stellenangebotsBeschreibung": value}

    fetch.seen = seen
    return fetch


class ArbeitsagenturTests(unittest.TestCase):
    def test_parse_v6_keeps_only_complete_listings(self):
        postings = arbeitsagentur.parse_response(V6)
        self.assertEqual([p.id for p in postings], ["ba-10001-123-S", "ba-10001-999-S"])
        first = postings[0]
        self.assertEqual(first.company, "Beispiel GmbH")
        self.assertEqual(first.location, "Kaiserslautern")
        self.assertTrue(first.remote)
        self.assertFalse(postings[1].remote)
        self.assertTrue(first.url.endswith("10001-123-S"))

    def test_parse_legacy_shape(self):
        (p,) = arbeitsagentur.parse_response(LEGACY)
        self.assertEqual((p.id, p.company, p.location), ("ba-10002-1-S", "Alt GmbH", "Landau"))

    def test_empty_or_unknown_response(self):
        self.assertEqual(arbeitsagentur.parse_response({}), [])
        self.assertEqual(arbeitsagentur.parse_response({"ergebnisliste": None}), [])

    def test_query_url_uses_v6_and_encodes_parameters(self):
        url = arbeitsagentur.build_query_url("Werkstudent KI", "Kaiserslautern", 30, since=14)
        self.assertIn("/pc/v6/jobs?", url)
        self.assertIn("was=Werkstudent+KI", url)
        self.assertIn("wo=Kaiserslautern", url)
        self.assertIn("umkreis=30", url)
        self.assertIn("veroeffentlichtseit=14", url)
        self.assertNotIn("veroeffentlichtseit", arbeitsagentur.build_query_url("x", since=None))

    def test_field_filter_is_sent(self):
        url = arbeitsagentur.build_query_url("Werkstudent", field="Informatik")
        self.assertIn("berufsfeld=Informatik", url)
        self.assertNotIn("berufsfeld", arbeitsagentur.build_query_url("Werkstudent"))

    def test_detail_url_is_base64_of_the_reference(self):
        url = arbeitsagentur.detail_url("10001-123-S")
        self.assertTrue(url.endswith("/" + base64.b64encode(b"10001-123-S").decode()))
        self.assertIn("/pc/v4/jobdetails/", url)

    def test_search_without_details_makes_one_request(self):
        fetch = make_fetch({})
        postings = arbeitsagentur.search("Werkstudent", fetch_json=fetch)
        self.assertEqual(len(postings), 2)
        self.assertEqual(len(fetch.seen), 1)

    def test_details_fill_descriptions_and_drop_postings_that_are_gone(self):
        fetch = make_fetch({"10001-123-S": "Python und Docker", "10001-999-S": 404})
        postings = arbeitsagentur.search("Werkstudent", details=True, fetch_json=fetch, sleep=lambda s: None)
        self.assertEqual([p.id for p in postings], ["ba-10001-123-S"])
        self.assertEqual(postings[0].description, "Python und Docker")

    def test_other_http_errors_are_not_swallowed(self):
        fetch = make_fetch({"10001-123-S": 500, "10001-999-S": "x"})
        with self.assertRaises(urllib.error.HTTPError):
            arbeitsagentur.search("Werkstudent", details=True, fetch_json=fetch, sleep=lambda s: None)


if __name__ == "__main__":
    unittest.main()
