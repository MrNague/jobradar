import unittest

from jobradar.liveness import check_posting_url


def fake(status, body=""):
    return lambda url: (status, body)


def broken(url):
    raise OSError("network down")


class LivenessTests(unittest.TestCase):
    def test_410_and_404_are_closed(self):
        self.assertEqual(check_posting_url("https://x.example/j", fake(410)).status, "closed")
        self.assertEqual(check_posting_url("https://x.example/j", fake(404)).status, "closed")

    def test_page_that_says_archived_is_closed_even_with_200(self):
        body = "<h1>This job is no longer available</h1> Archived 2 months ago"
        self.assertEqual(check_posting_url("https://x.example/j", fake(200, body)).status, "closed")

    def test_german_notice_is_closed(self):
        body = "Diese Stelle ist nicht mehr verfügbar"
        self.assertEqual(check_posting_url("https://x.example/j", fake(200, body)).status, "closed")

    def test_normal_page_is_open(self):
        self.assertEqual(check_posting_url("https://x.example/j", fake(200, "Jetzt bewerben")).status, "open")

    def test_unclear_cases_are_unknown_never_open(self):
        self.assertEqual(check_posting_url("https://x.example/j", fake(403)).status, "unknown")
        self.assertEqual(check_posting_url("https://x.example/j", fake(500)).status, "unknown")
        self.assertEqual(check_posting_url("https://x.example/j", broken).status, "unknown")
        self.assertEqual(check_posting_url("file:///etc/passwd", fake(200)).status, "unknown")
        self.assertEqual(check_posting_url("not a url", fake(200)).status, "unknown")


if __name__ == "__main__":
    unittest.main()
