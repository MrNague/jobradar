from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from . import __version__
from .analysis import analyze
from .answer import answer
from .backends import BACKENDS, make_index
from .apply import find_emails, read_draft, smtp_settings_from_env
from .data import load_cases, load_postings, load_profile, save_postings
from .drafts import export_draft
from .evaluation import evaluate
from .index import JobIndex
from .letters import build_email, build_letter
from .liveness import Liveness, check_posting_url
from .matching import rank
from .notify import build_digest, write_digest
from .review import review_and_send
from .sources import arbeitsagentur

DEFAULT_DATA = "data/sample_postings.json"
APPLICATION_LOG = "applications.log"


def _entries(index: JobIndex, profile, min_score: float, verify: bool, include_poor: bool):
    entries, fits = [], {}
    for result in rank(index, profile, min_score):
        posting = index.postings[result.posting_id]
        fit = analyze(posting)
        if fit.verdict == "poor" and not include_poor:
            continue
        live: Liveness | None = None
        if verify:
            live = check_posting_url(posting.url) if posting.url else Liveness("unknown", "no url")
            if live.status == "closed":
                continue
        entries.append((posting, result, live))
        fits[posting.id] = fit
    return entries, fits


def _llm(name: str):
    if name == "anthropic":
        from .llm_backend import anthropic_llm

        return anthropic_llm()
    return None


def _already_applied(log: Path, posting_id: str) -> bool:
    if not log.exists():
        return False
    return any(json.loads(line).get("id") == posting_id for line in log.read_text(encoding="utf-8").splitlines() if line.strip())


def _find_posting(index: JobIndex, posting_id: str):
    try:
        return index.postings[posting_id]
    except KeyError:
        print(f"no posting with id {posting_id}", file=sys.stderr)
        return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="jobradar", description="Find, verify and rank student jobs.")
    parser.add_argument("--version", action="version", version=f"jobradar {__version__}")
    sub = parser.add_subparsers(dest="command", required=True)

    def add_common(p, with_profile=True):
        p.add_argument("--data", default=DEFAULT_DATA)
        if with_profile:
            p.add_argument("--profile", required=True)

    p = sub.add_parser("search", help="ask a question over the postings")
    p.add_argument("query")
    p.add_argument("--data", default=DEFAULT_DATA)
    p.add_argument("-k", type=int, default=3)
    p.add_argument("--backend", choices=BACKENDS, default="tfidf")
    p.add_argument("--model", help="embedding model for the embeddings backends")
    p.add_argument("--llm", choices=["none", "anthropic"], default="none", help="write the answer with a model")

    p = sub.add_parser("match", help="rank postings against a profile")
    add_common(p)
    p.add_argument("--min-score", type=float, default=0.3)
    p.add_argument("--verify", action="store_true", help="drop postings whose page is closed")
    p.add_argument("--all", action="store_true", help="also show postings judged not technical")

    p = sub.add_parser("analyze", help="read postings: technical or not, where, requirements")
    add_common(p)
    p.add_argument("--id")

    p = sub.add_parser("digest", help="write a markdown digest of the best matches")
    add_common(p)
    p.add_argument("--out", default="digest.md")
    p.add_argument("--min-score", type=float, default=0.3)
    p.add_argument("--verify", action="store_true")
    p.add_argument("--all", action="store_true")
    p.add_argument("--drafts-dir", help="also write a tailored letter per posting for review")
    p.add_argument("--llm", choices=["none", "anthropic"], default="none")

    p = sub.add_parser("letter", help="write a tailored letter for one posting")
    add_common(p)
    p.add_argument("--id", required=True)
    p.add_argument("--out", default="drafts")
    p.add_argument("--llm", choices=["none", "anthropic"], default="none")
    p.add_argument("--style", choices=["letter", "email"], default="letter")

    p = sub.add_parser("apply", help="send an application by e-mail after you type SEND")
    add_common(p)
    p.add_argument("--id", required=True)
    p.add_argument("--to", help="recipient address (required; never guessed)")
    p.add_argument("--attach", action="append", default=[], help="file to attach, repeatable")
    p.add_argument("--letter-file", help="use an edited letter from `jobradar letter`")
    p.add_argument("--llm", choices=["none", "anthropic"], default="none")
    p.add_argument("--style", choices=["letter", "email"], default="email")
    p.add_argument("--dry-run", action="store_true", help="show the e-mail, send nothing")
    p.add_argument("--again", action="store_true", help="allow a second application to the same posting")
    p.add_argument("--log", default=APPLICATION_LOG)

    p = sub.add_parser("check", help="check whether a posting page is still open")
    p.add_argument("url")

    p = sub.add_parser("eval", help="measure retrieval quality on labelled queries")
    p.add_argument("--data", default=DEFAULT_DATA)
    p.add_argument("--cases", default="data/eval_cases.json")
    p.add_argument("-k", type=int, default=3)
    p.add_argument("--backends", default="tfidf", help="comma-separated, e.g. tfidf,hash,hybrid")
    p.add_argument("--model", help="embedding model for the embeddings backends")

    p = sub.add_parser("fetch", help="fetch listings from the Bundesagentur für Arbeit")
    p.add_argument("was")
    p.add_argument("--where")
    p.add_argument("--radius", type=int, default=50)
    p.add_argument("--size", type=int, default=25, help="listings to request (max 100)")
    p.add_argument("--since", type=int, default=28, help="only postings from the last N days")
    p.add_argument("--details", action="store_true", help="load full descriptions, drop closed postings")
    p.add_argument("--field", help='occupational field, e.g. "Informatik"')
    p.add_argument("--out", default="data/fetched.json")

    args = parser.parse_args(argv)

    if args.command == "check":
        result = check_posting_url(args.url)
        print(f"{result.status}: {result.reason}")
        return 0 if result.status == "open" else 1

    if args.command == "fetch":
        try:
            postings = arbeitsagentur.search(
                args.was, args.where, args.radius, args.size, args.since, args.details, args.field
            )
        except (OSError, ValueError) as err:
            print(f"fetch failed: {err}", file=sys.stderr)
            return 2
        save_postings(postings, args.out)
        print(f"saved {len(postings)} listings to {args.out}")
        return 0

    postings = load_postings(args.data)

    if args.command == "search":
        retriever = make_index(args.backend, postings, args.model)
        print(answer(args.query, retriever, k=args.k, llm=_llm(args.llm)))
        return 0

    if args.command == "eval":
        names = [n.strip() for n in args.backends.split(",") if n.strip()]
        cases = load_cases(args.cases)
        for name in names:
            try:
                retriever = make_index(name, postings, args.model)
            except (ValueError, ImportError) as err:
                print(f"{name}: {err}", file=sys.stderr)
                return 2
            if len(names) > 1:
                print(f"[{name}]")
            for key, value in evaluate(retriever, cases, k=args.k).items():
                print(f"{key}: {value:g}")
        return 0

    index = JobIndex(postings)

    profile = load_profile(args.profile)

    if args.command == "match":
        entries, fits = _entries(index, profile, args.min_score, args.verify, args.all)
        for posting, result, live in entries:
            state = f" [{live.status}]" if live else ""
            print(f"{result.score:.2f}  {fits[posting.id].verdict:5}  {posting.title} ({posting.company}){state}")
        return 0

    if args.command == "analyze":
        for posting in index.postings.values():
            if args.id and posting.id != args.id:
                continue
            fit = analyze(posting)
            print(f"{posting.id}  {fit.verdict}  {fit.headline} ({posting.company})")
            for reason in fit.reasons:
                print(f"    - {reason}")
            extras = [
                ("hours max", fit.hours_max),
                ("pay", fit.pay_hint),
                ("master required", fit.master_required or None),
                ("german required", fit.german_required or None),
            ]
            print("    " + ", ".join(f"{k}: {v}" for k, v in extras if v) if any(v for _, v in extras) else "", end="")
            print()
        return 0

    if args.command == "digest":
        entries, fits = _entries(index, profile, args.min_score, args.verify, args.all)
        write_digest(build_digest(entries, fits=fits), args.out)
        print(f"wrote {len(entries)} matches to {args.out}")
        if args.drafts_dir:
            llm = _llm(args.llm)
            for posting, _, _ in entries:
                draft = build_letter(posting, profile, fits[posting.id], llm)
                export_draft(draft, Path(args.drafts_dir))
            print(f"wrote letters to {args.drafts_dir} (review them, nothing is sent)")
        return 0

    posting = _find_posting(index, args.id)
    if posting is None:
        return 2
    fit = analyze(posting)

    if args.command == "letter":
        draft = (
            build_email(posting, profile, fit)
            if args.style == "email"
            else build_letter(posting, profile, fit, _llm(args.llm))
        )
        path = export_draft(draft, Path(args.out))
        print(f"Betreff: {draft.subject}\n\n{draft.body}")
        print(f"saved to {path}")
        return 0

    if args.command == "apply":
        log = Path(args.log)
        if not args.to:
            found = find_emails(posting.description)
            if found:
                print("addresses found in the posting: " + ", ".join(found))
                print("run again with --to <address> to choose the recipient")
            else:
                print(f"no e-mail address in the posting; apply through its page: {posting.url}")
            return 2
        if _already_applied(log, posting.id) and not args.again:
            print("you already applied to this posting (use --again to override)", file=sys.stderr)
            return 2
        if args.letter_file:
            draft = read_draft(args.letter_file)
        elif args.style == "email":
            draft = build_email(posting, profile, fit)
        else:
            draft = build_letter(posting, profile, fit, _llm(args.llm))
        try:
            settings = smtp_settings_from_env()
        except ValueError as err:
            if not args.dry_run:
                print(f"cannot send: {err}", file=sys.stderr)
                return 2
            from .apply import SmtpSettings

            settings = SmtpSettings("", 0, "", "", "you@example.com")
        if args.dry_run:
            from .apply import build_message, preview

            print(preview(build_message(draft, args.to, settings.sender, args.attach)))
            print("dry run: nothing was sent")
            return 0
        outcome = review_and_send(
            draft, args.to, args.attach, settings, llm=_llm(args.llm), profile=profile
        )
        if outcome != "sent":
            print("cancelled: nothing was sent")
            return 1
        with log.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps({"id": posting.id, "to": args.to, "subject": draft.subject}) + "\n")
        print(f"sent to {args.to}")
        return 0

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
