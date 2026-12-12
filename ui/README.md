# JobRadar UI

A web interface for JobRadar, written in Rust (axum). It is a small server that
asks the JobRadar API for data, builds the pages, and sends your choices back.
It listens on `127.0.0.1` only, so nothing outside your computer can reach it.

## Run it

You need two terminals.

**1. The Python API** (from the project folder):

```powershell
pip install -e ".[api]"
$env:JOBRADAR_POSTINGS="data/fetched.json"
$env:JOBRADAR_PROFILE="my_profile.json"
$env:JOBRADAR_ATTACHMENTS="attachments"     # a folder with your CV and transcript
# to be able to send:
$env:JOBRADAR_SMTP_HOST="smtp.gmail.com"; $env:JOBRADAR_SMTP_USER="you@example.org"
$env:JOBRADAR_SMTP_PASSWORD="..."           # an app password, never your main password
python -m uvicorn jobradar.server:app --host 127.0.0.1 --port 8000
```

**2. The interface:**

```powershell
cd ui
cargo run
```

Open http://127.0.0.1:3000.

## How sending works

1. Open a posting and press "Write it for me".
2. Edit the recipient, subject and text. You choose the attachments.
3. "Preview the e-mail" shows exactly what will be sent. Nothing is sent yet.
4. "Change something" goes back to the editor. "Ok, send this e-mail" sends it.

The preview has a random id and the API sends only a previewed e-mail, once, and
refuses a second application to the same posting.

## Tests

```powershell
cargo test
```
