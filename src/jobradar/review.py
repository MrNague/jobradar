"""Review loop: read the e-mail, ask for changes, say ok, and only then it is sent."""
from __future__ import annotations

import smtplib
from dataclasses import replace
from typing import Callable, Sequence

from .apply import SmtpSettings, build_message, preview, send_application
from .drafts import ApplicationDraft
from .models import Profile

HELP = "ok = send now | change <what to change> | replace OLD => NEW | quit = cancel"


def replace_text(draft: ApplicationDraft, old: str, new: str) -> ApplicationDraft:
    if old not in draft.body and old not in draft.subject:
        raise ValueError(f'text not found: "{old}"')
    return replace(draft, subject=draft.subject.replace(old, new), body=draft.body.replace(old, new))


def revise_with_llm(
    draft: ApplicationDraft, instruction: str, llm: Callable[[str], str], profile: Profile
) -> ApplicationDraft:
    allowed = "\n".join(f"- {fact.text}" for fact in profile.facts)
    prompt = (
        "Hier ist ein Bewerbungsanschreiben. Ändere es genau nach dem Änderungswunsch und "
        "behalte alles andere bei. Füge keine Tatsachen hinzu, die nicht in der Faktenliste "
        "stehen oder bereits im Text vorkommen. Gib nur den vollständigen neuen Text zurück.\n\n"
        f"Änderungswunsch: {instruction}\n\nFaktenliste:\n{allowed}\n\nText:\n{draft.body}"
    )
    return replace(draft, body=llm(prompt).strip() + "\n")


def review_and_send(
    draft: ApplicationDraft,
    to: str,
    attachments: Sequence[str],
    settings: SmtpSettings,
    prompt_fn: Callable[[str], str] = input,
    print_fn: Callable[[str], None] = print,
    llm: Callable[[str], str] | None = None,
    profile: Profile | None = None,
    smtp_factory: Callable[..., smtplib.SMTP] = smtplib.SMTP,
) -> str:
    """Returns "sent" or "cancelled". Only the exact answer `ok` sends."""
    while True:
        print_fn(preview(build_message(draft, to, settings.sender, attachments)))
        command = prompt_fn(f"{HELP}\n> ").strip()
        lowered = command.lower()

        if lowered == "ok":
            send_application(draft, to, attachments, settings, lambda _preview: True, smtp_factory)
            return "sent"
        if lowered in ("quit", "q", "cancel"):
            return "cancelled"
        if lowered.startswith("replace ") and "=>" in command:
            old, _, new = command[len("replace "):].partition("=>")
            try:
                draft = replace_text(draft, old.strip(), new.strip())
            except ValueError as err:
                print_fn(str(err))
        elif lowered.startswith("change "):
            if llm is None or profile is None:
                print_fn("free-form changes need a language model: use --llm anthropic, or use `replace OLD => NEW`")
            else:
                draft = revise_with_llm(draft, command[len("change "):].strip(), llm, profile)
        else:
            print_fn(f"not understood. {HELP}")
