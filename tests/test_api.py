import unittest

try:
    from fastapi.testclient import TestClient
except Exception:  # fastapi or httpx not installed
    TestClient = None

from helpers import DATA, PROFILE
from jobradar.data import load_postings, load_profile
from jobradar.index import JobIndex


@unittest.skipIf(TestClient is None, "fastapi and httpx are not installed")
class ApiTests(unittest.TestCase):
    def setUp(self):
        from jobradar.api import create_app

        index = JobIndex(load_postings(DATA))
        self.client = TestClient(create_app(index, load_profile(PROFILE)))
        self.client_without_profile = TestClient(create_app(index))

    def test_health(self):
        body = self.client.get("/health").json()
        self.assertEqual(body["status"], "ok")
        self.assertEqual(body["postings"], 8)

    def test_search(self):
        r = self.client.get("/search", params={"q": "RAG Embeddings", "k": 2})
        self.assertEqual(r.status_code, 200)
        self.assertEqual(r.json()[0]["id"], "llm-rag-01")

    def test_search_validates_input(self):
        self.assertEqual(self.client.get("/search", params={"q": "x"}).status_code, 422)
        self.assertEqual(self.client.get("/search", params={"q": "python", "k": 99}).status_code, 422)

    def test_matches(self):
        r = self.client.get("/matches", params={"min_score": 0.3})
        self.assertEqual(r.status_code, 200)
        self.assertTrue(all(item["score"] >= 0.3 for item in r.json()))

    def test_matches_need_a_profile(self):
        self.assertEqual(self.client_without_profile.get("/matches").status_code, 400)

    def test_postings_list_and_detail(self):
        rows = self.client.get("/postings").json()
        self.assertTrue(rows)
        self.assertIn("fit", rows[0])
        detail = self.client.get(f"/postings/{rows[0]['id']}")
        self.assertEqual(detail.status_code, 200)
        self.assertIn("description", detail.json())
        self.assertEqual(self.client.get("/postings/nope").status_code, 404)

    def test_letter_and_preview_never_send(self):
        letter = self.client.post("/postings/llm-rag-01/letter", json={"style": "email"})
        self.assertEqual(letter.status_code, 200)
        body = letter.json()
        preview = self.client.post(
            "/postings/llm-rag-01/preview",
            json={"to": "hr@firma.de", "subject": body["subject"], "body": body["body"]},
        )
        self.assertEqual(preview.status_code, 200)
        self.assertIn("preview_id", preview.json())

    def test_errors_use_the_right_status(self):
        bad = self.client.post("/postings/llm-rag-01/preview", json={"to": "x", "subject": "s", "body": "b"})
        self.assertEqual(bad.status_code, 400)
        self.assertEqual(self.client.post("/send", json={"preview_id": "unknown"}).status_code, 404)
        self.assertEqual(self.client_without_profile.get("/postings").status_code, 400)

    def test_attachments_endpoint(self):
        self.assertEqual(self.client.get("/attachments").json(), [])


if __name__ == "__main__":
    unittest.main()


@unittest.skipIf(TestClient is None, "fastapi and httpx are not installed")
class FlowApiTests(unittest.TestCase):
    CV = "Pascal Nague pascal@example.org Python PyTorch Docker RAG LLM Informatik Bachelor. " * 3
    DESC = "Werkstudent in Kassel, 20 Stunden, KI und Python"

    def setUp(self):
        from jobradar.api import create_app
        from jobradar.workspace import Workspace

        postings = load_postings(DATA)
        self.client = TestClient(create_app(JobIndex(postings), workspace=Workspace(lambda q, p: postings)))

    def test_whole_flow(self):
        created = self.client.post("/sessions", json={"cv_text": self.CV, "description": self.DESC})
        self.assertEqual(created.status_code, 200)
        sid = created.json()["id"]
        rows = self.client.get(f"/sessions/{sid}/ranking").json()["rows"]
        self.assertTrue(rows)
        pid = rows[0]["id"]
        self.assertEqual(self.client.get(f"/sessions/{sid}/postings/{pid}/ats").status_code, 400)
        text = "Werkstudent KI. Python und LLM, Docker, SQL. " * 5
        self.assertEqual(self.client.put(f"/sessions/{sid}/postings/{pid}/text", json={"text": text}).status_code, 200)
        self.assertIn("score", self.client.get(f"/sessions/{sid}/postings/{pid}/ats").json())
        form = self.client.get(f"/sessions/{sid}/postings/{pid}/letter-form").json()
        self.assertTrue(form["fields"])
        letter = self.client.post(f"/sessions/{sid}/postings/{pid}/letter", json={"fields": {"sender": "P"}})
        self.assertIn("missing", letter.json())

    def test_errors(self):
        self.assertEqual(self.client.get("/sessions/nope").status_code, 404)
        self.assertEqual(self.client.post("/sessions", json={"cv_text": "x", "description": "y"}).status_code, 400)
        self.assertEqual(self.client.post("/cv/extract", json={"filename": "a.txt", "data_base64": "!!"}).status_code, 400)
        import base64
        ok = self.client.post("/cv/extract", json={"filename": "a.txt", "data_base64": base64.b64encode(b"hello").decode()})
        self.assertEqual(ok.json()["text"], "hello")
