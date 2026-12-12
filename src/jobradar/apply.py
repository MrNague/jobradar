"""Sending an application by e-mail, only after an explicit confirmation.

Nothing here runs on its own. `send_application` builds the message, shows the
full preview (recipient, subject, text, attachments) to the `confirm` callback
and sends only if that callback returns True. The command line asks the user
to type SEND for every single application.
"""
from __future__ import annotations

import mimetypes
import os
import re
import smtplib
from dataclasses import dataclass
from email.message import EmailMessage
from pathlib import Path
from typing import Callable, Mapping, Sequence

from .drafts import ApplicationDraft

EMAIL_RE = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")


def find_emails(text: str) -> list[str]:
    seen: list[str] = []
    for match in EMAIL_RE.findall(text):
        if match not in seen:
            seen.append(match)
    return seen


@dataclass(frozen=True)
class SmtpSettings:
    host: str
    port: int
    user: str
    password: str
    sender: str


def smtp_settings_from_env(env: Mapping[str, str] | None = None) -> SmtpSettings:
    env = os.environ if env is None else env
    required = ("JOBRADAR_SMTP_HOST", "JOBRADAR_SMTP_USER", "JOBRADAR_SMTP_PASSWORD")
    missing = [name for name in required if not env.get(name)]
    if missing:
        raise ValueError("missing environment variables: " + ", ".join(missing))
    return SmtpSettings(
        host=env["JOBRADAR_SMTP_HOST"],
        port=int(env.get("JOBRADAR_SMTP_PORT", "587")),
        user=env["JOBRADAR_SMTP_USER"],
        password=env["JOBRADAR_SMTP_PASSWORD"],
        sender=env.get("JOBRADAR_FROM") or env["JOBRADAR_SMTP_USER"],
    )


def read_draft(path: str | Path) -> ApplicationDraft:
    """Read a draft written by `export_draft`: 'Betreff: ...', a blank line, the text."""
    p = Path(path)
    head, _, body = p.read_text(encoding="utf-8").partition("\n\n")
    if not head.startswith("Betreff:"):
        raise ValueError("draft file must start with 'Betreff: ...'")
    return ApplicationDraft(p.stem, head.removeprefix("Betreff:").strip(), body)


def build_message(
    draft: ApplicationDraft, to: str, sender: str, attachments: Sequence[str | Path] = ()
) -> EmailMessage:
    if not EMAIL_RE.fullmatch(to):
        raise ValueError(f"not an e-mail address: {to}")
    message = EmailMessage()
    message["From"] = sender
    message["To"] = to
    message["Subject"] = draft.subject
    message.set_content(draft.body)
    for item in attachments:
        path = Path(item)
        data = path.read_bytes()
        ctype, _ = mimetypes.guess_type(path.name)
        maintype, subtype = (ctype or "application/octet-stream").split("/", 1)
        message.add_attachment(data, maintype=maintype, subtype=subtype, filename=path.name)
    return message


def preview(message: EmailMessage) -> str:
    attachments = [part.get_filename() for part in message.iter_attachments()]
    body = message.get_body(("plain",))
    lines = [
        "-" * 60,
        f"From:    {message['From']}",
        f"To:      {message['To']}",
        f"Subject: {message['Subject']}",
        f"Attach:  {', '.join(attachments) if attachments else '(none)'}",
        "-" * 60,
        body.get_content() if body else "",
        "-" * 60,
    ]
    return "\n".join(lines)


def send_application(
    draft: ApplicationDraft,
    to: str,
    attachments: Sequence[str | Path],
    settings: SmtpSettings,
    confirm: Callable[[str], bool],
    smtp_factory: Callable[..., smtplib.SMTP] = smtplib.SMTP,
) -> bool:
    message = build_message(draft, to, settings.sender, attachments)
    if not confirm(preview(message)):
        return False
    with smtp_factory(settings.host, settings.port, timeout=30) as smtp:
        smtp.starttls()
        smtp.login(settings.user, settings.password)
        smtp.send_message(message)
    return True
