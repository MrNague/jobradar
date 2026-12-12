import unittest

from jobradar.chunking import chunk_text


class ChunkingTests(unittest.TestCase):
    def test_short_text_is_one_chunk(self):
        self.assertEqual(chunk_text("Hallo Welt"), ["Hallo Welt"])

    def test_empty_text_gives_no_chunks(self):
        self.assertEqual(chunk_text("  \n \n"), [])

    def test_lines_are_packed_up_to_the_limit(self):
        text = "\n".join(["a" * 40] * 5)
        chunks = chunk_text(text, max_chars=100, overlap=10)
        self.assertTrue(all(len(c) <= 100 for c in chunks))
        self.assertEqual(sum(c.count("a") for c in chunks), 200)

    def test_long_line_is_windowed_with_overlap(self):
        line = "".join(str(i % 10) for i in range(300))
        chunks = chunk_text(line, max_chars=100, overlap=20)
        self.assertTrue(all(len(c) <= 100 for c in chunks))
        self.assertEqual(chunks[0][-20:], chunks[1][:20])
        self.assertTrue(chunks[-1].endswith(line[-5:]))

    def test_invalid_parameters_raise(self):
        with self.assertRaises(ValueError):
            chunk_text("x", max_chars=10, overlap=10)
        with self.assertRaises(ValueError):
            chunk_text("x", max_chars=0)


if __name__ == "__main__":
    unittest.main()
