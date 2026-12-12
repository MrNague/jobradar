# JobRadar

JobRadar helps students find working-student jobs without reading hundreds of pages.
It collects postings, drops the ones that are already closed, ranks the rest against
your profile, and writes a short digest plus application drafts for you to review.

It never sends anything on its own. A letter is a text file you can read and edit.
Sending by e-mail is a separate command, `jobradar apply`, which shows the complete
e-mail and sends only after you type `SEND` for that one application.

## Why this exists

Job aggregators often show "updated 5 minutes ago" for postings that the employer has
archived weeks ago. JobRadar checks the posting page itself (HTTP status and the notices
the page shows) and reports `open`, `closed` or `unknown`. Unclear cases are never
reported as open.

## What it does

| Step | Module | Notes |
| --- | --- | --- |
| Collect | `sources/arbeitsagentur.py` | Search adapter for the Bundesagentur für Arbeit Jobsuche service, plus JSON import |
| Verify | `liveness.py` | Is the page still open? |
| Chunk | `chunking.py` | Splits descriptions into overlapping passages |
| Index and search | `index.py`, `retrieval.py`, `embedders.py`, `backends.py` | Word TF-IDF, character n-gram TF-IDF, dense vectors, real embedding models, and a hybrid; all pure Python except the optional model |
| Answer | `answer.py` | Extractive answer with sources, or a prompt for any LLM you pass in |
| Match | `matching.py` | Skills you have, skills you miss, hours and location constraints |
| Notify | `notify.py` | Markdown digest of the best matches |
| Read | `analysis.py` | Technical or not, where the job is, hours, pay, master's required |
| Write | `letters.py` | Tailored German letter from your verified facts (optional language model) |
| Send | `apply.py` | E-mail with attachments, only after you type SEND |
| Measure | `evaluation.py` | hit@k and MRR on labelled queries |
| Serve | `api.py`, `server.py` | FastAPI endpoints `/health`, `/search`, `/matches` |

The core has no third-party dependencies. FastAPI is only needed for the API.

## Quick start

```bash
pip install -e ".[dev]"
pytest -q

jobradar search "Welche Stelle arbeitet mit RAG?"
jobradar match --profile data/profile.example.json
jobradar eval
jobradar check https://example.com/some-posting
jobradar digest --profile data/profile.example.json --verify --drafts-dir drafts
jobradar analyze --profile data/profile.example.json
jobradar letter --profile data/profile.example.json --id llm-rag-01
```

### Your profile and your facts

Letters are built from the `facts` in your profile file, one verified German sentence each,
with `tags` that say when the fact is relevant (a tag matches when the word appears in the
posting). JobRadar never adds claims of its own. Add only what is true.

### Applying by e-mail

```bash
# macOS / Linux
export JOBRADAR_SMTP_HOST=smtp.example.org JOBRADAR_SMTP_USER=you@example.org
export JOBRADAR_SMTP_PASSWORD=...        # an app password, never your main password
# Windows PowerShell
$env:JOBRADAR_SMTP_HOST="smtp.example.org"; $env:JOBRADAR_SMTP_USER="you@example.org"
$env:JOBRADAR_SMTP_PASSWORD="..."        # lasts for this terminal window only
jobradar apply --profile my_profile.json --data data/fetched.json --id <posting id> \
    --to jobs@company.example --attach cv.pdf --attach transcript.pdf --dry-run
```

Remove `--dry-run` to start the review. The full e-mail is shown, then you can answer:

- `ok` sends it (only this exact word sends)
- `replace OLD => NEW` changes a piece of text
- `change <what to change>` lets a language model rewrite it (needs `--llm anthropic`; it may only use your facts)
- `quit` cancels

The mail is shown again after every change. `--style email` (the default for `apply`) writes a
short mail body for postings answered by e-mail; `--style letter` writes the full letter.
The recipient is never guessed (`--to` is required, and addresses found in the posting are only
listed). Each application is logged in `applications.log`, and a second one to the same
posting is refused unless you pass `--again`. Many postings have no e-mail address and expect
an application through a web form; for those, use the link in the digest.

A language model can write the letters instead of the template: set `ANTHROPIC_API_KEY` and
pass `--llm anthropic`. It receives the posting and only your chosen facts.

If the `jobradar` and `pytest` commands are not found (common on Windows, where the
Scripts folder is not on PATH), use `python -m jobradar ...` and `python -m pytest`.

Copy `data/profile.example.json`, put in your own skills, summary, hours and cities, and
point `--profile` at it. `data/sample_postings.json` contains made-up postings so that
everything runs offline.

To fetch real listings:

```bash
jobradar fetch "Werkstudent" --field Informatik --details --out data/fetched.json
jobradar match --profile my_profile.json --data data/fetched.json --verify
```

API:

```bash
pip install -e ".[api]"
JOBRADAR_PROFILE=my_profile.json uvicorn jobradar.server:app --reload
```

Docker:

```bash
docker build -t jobradar .
docker run -p 8000:8000 jobradar
```

## Web interface (Rust)

`ui/` is a web interface written in Rust (axum). It talks to the Python API. See [`ui/README.md`](ui/README.md).

The home page is a guided flow in five steps:

1. **Profile**: you give your CV (PDF, TXT or pasted text) and a few lines about what you want.
2. **Radar**: JobRadar turns your words into searches on the Bundesagentur job board and lists what it finds.
3. **Ranking**: if you agree, it ranks the postings from most to least compatible with your profile.
4. **CV and ATS**: you paste the description of a posting; JobRadar shows which of its keywords your CV
   contains, which it lacks, and what to change. It never invents a skill: a missing word is only
   suggested for your CV if you said you have it.
   Next, **Rewrite my CV**: for every missing requirement JobRadar asks whether you really have the
   skill. Ticked skills go into the new CV, the others are skipped. The new CV copies your own text under
   standard headings (contact data first), and you check and correct it before it is used.
5. **Cover letter**: drafted from the verified CV (motivation, a project of yours, matching skills);
   you can change every field. The match is computed again on the new CV: from 90 % on, applying is
   recommended, below it the page warns and lists what is still missing. The "match" is a keyword
   match against the posting, not a promise about the employer's decision.

The interface starts in English. Pick your country (or a language) in the sidebar and it switches to
English, French or German. The job board searched is the German one for now, so the country only sets the language.
The match is shown as 1 to 5 stars.

Nothing is sent to an employer in this flow. The older page that previews and sends an e-mail
is still available at `/classic`.

The same steps are available without the interface through `src/jobradar/service.py`, which both
the API and the interface rely on.

## Retrieval backends

`jobradar search "..." --backend <name>` and `jobradar eval --backends a,b,c` use the same pipeline
with different retrievers:

| Backend | What it does | Needs |
| --- | --- | --- |
| `tfidf` | Matches whole words | nothing |
| `chars` | Matches pieces of words (character n-grams), so "Bildverarbeitung" meets "Bilderkennung" and "Daten-Pipelines" meets "Datenpipelines" | nothing |
| `hash` | Character n-grams as dense vectors, the dense-retriever interface without a model | nothing |
| `hybrid` | Rank fusion of `tfidf` and `chars` | nothing |
| `embeddings` | A multilingual embedding model (default `intfloat/multilingual-e5-small`) | `pip install sentence-transformers` and a download of a few hundred MB |
| `hybrid-embeddings` | Rank fusion of `tfidf` and the model | same |

On the small test sets in `data/` (eight made-up postings, queries written by the author):

| Set | `tfidf` | `chars` | `hash` | `hybrid` |
| --- | --- | --- | --- | --- |
| `eval_cases.json` (7, plain keywords) | 7/7 | 7/7 | 7/7 | 7/7 |
| `eval_cases_hard.json` (8, other word forms and compounds) | 2/8 | 8/8 | 8/8 | 7/8 at rank 1, 8/8 in the top 3 |

The hard set was written to contain word forms that the postings do not contain, so it shows the
mechanism, not general quality. On ten single-word queries the three offline retrievers are close
(7 to 8 of 10 at rank 1). Nothing here says how a real embedding model performs: run
`jobradar eval --cases data/eval_cases_hard.json --backends tfidf,chars,embeddings` yourself and
build a larger labelled set from real postings before trusting any number.

## Status and limits

- Retrieval is TF-IDF. It is fast and transparent, but it matches words, not meaning.
  `JobIndex._vectorize` is the single place to replace with an embedding model.
- The evaluation set (`data/eval_cases.json`) has seven queries over eight made-up
  postings. It is a smoke test for regressions, not a benchmark. Build a labelled set
  from real postings before drawing conclusions from the numbers.
- The Bundesagentur adapter searches `/pc/v6/jobs` (the older v4 search answers 403) and,
  with `--details`, loads each full description from `/pc/v4/jobdetails`. A posting whose
  detail page is gone is dropped, which doubles as a freshness check. The service has
  changed before, so if `fetch` fails, `parse_response` is the place to adjust.
- The unit tests for the API are skipped when FastAPI and httpx are not installed.
- Respect the terms of every site you collect from. JobRadar does not scrape
  job boards; it reads an official API and pages you give it.

## Roadmap

- Embedding backend next to TF-IDF, compared on the same evaluation set
- Fetch full descriptions from the Bundesagentur detail endpoint
- Scheduled runs that send the digest by e-mail
- LLM-written answers on top of the retrieved passages

## License

MIT
