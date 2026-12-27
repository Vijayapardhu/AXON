"""Drive transfers and opt-in Google sign-in. Never log authorization data."""

import base64
import hashlib
import http.client
import json
import os
import re
import secrets
import sys
import time
import webbrowser
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlencode, urlsplit

SCOPE = "https://www.googleapis.com/auth/drive.file"
RUNTIME_SCOPE = "https://www.googleapis.com/auth/colaboratory"
LIMIT = 5_000_000
DRIVE = "www.googleapis.com"


class TransferError(Exception):
    pass


class PreconditionFailed(TransferError):
    """HTTP 412. A conditional write must never be retried unconditionally."""


def file_id(value):
    if not isinstance(value, str) or not re.fullmatch(r"[a-zA-Z0-9_-]{1,256}", value):
        raise TransferError("Expected one Drive file. Select one .ipynb notebook.")
    return value


def client():
    path = os.environ.get("AXON_GOOGLE_DESKTOP_CLIENT")
    if not path or not Path(path).is_absolute():
        raise TransferError("Google Drive needs a Desktop OAuth client. See README.md.")
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))["installed"]
        if not data["client_id"].endswith(".apps.googleusercontent.com"):
            raise ValueError
        return {k: data[k] for k in ("client_id", "client_secret") if k in data}
    except (OSError, ValueError, TypeError, AttributeError, KeyError):
        raise TransferError("Cannot read Google Desktop client JSON.") from None


def request(
    host,
    path,
    *,
    body=None,
    headers=None,
    limit=65536,
    method=None,
    response_headers=None,
):
    conn = http.client.HTTPSConnection(host, timeout=30)
    try:
        conn.request(
            method or ("GET" if body is None else "POST"), path, body, headers or {}
        )
        response = conn.getresponse()
        if response.status == 412:
            raise PreconditionFailed(
                "Conditional request failed. Sync stopped to protect both copies."
            )
        if not 200 <= response.status < 300:
            raise TransferError(
                f"Google returned HTTP {response.status}. Check access and permissions."
            )
        data = response.read(limit + 1)
        if len(data) > limit:
            raise TransferError("Google response exceeds the transfer limit.")
        length = response.getheader("Content-Length")
        if length is not None and len(data) != int(length):
            raise TransferError("Incomplete response from Google.")
        if response_headers is not None:
            response_headers["etag"] = response.getheader("ETag")
        return data
    finally:
        conn.close()


def credential(config, scope, action="read", value=None):
    if sys.platform != "win32":
        if action == "read":
            return None
        raise TransferError("Remembered accounts require Windows Credential Manager.")
    import pywintypes
    import win32cred

    key = hashlib.sha256((config["client_id"] + "\n" + scope).encode()).hexdigest()
    target = "AXON/Google/" + key
    kind = win32cred.CRED_TYPE_GENERIC
    try:
        if action == "read":
            record = win32cred.CredRead(target, kind, 0)
            token = record["CredentialBlob"].decode("utf-16-le")
            if not token:
                raise TransferError("Empty Google credential. Use Remember again.")
            return token
        if action == "save" and value:
            win32cred.CredWrite(
                {
                    "Type": kind,
                    "TargetName": target,
                    "CredentialBlob": value,
                    "UserName": "AXON",
                    "Persist": win32cred.CRED_PERSIST_LOCAL_MACHINE,
                },
                0,
            )
        elif action == "forget":
            win32cred.CredDelete(target, kind, 0)
        else:
            raise TransferError("Invalid credential operation.")
    except pywintypes.error as exc:
        if exc.winerror == 1168 and action in ("read", "forget"):
            return None
        raise TransferError(
            "Windows Credential Manager failed. Check your saved AXON sign-in."
        ) from None


def token_headers(token, scope):
    if token.get("scope", scope).split() != [scope] or not token.get("access_token"):
        raise TransferError("Google did not return the requested scope.")
    return {"Authorization": "Bearer " + token["access_token"]}


class SavedAccess:
    def __init__(self, config, scope=SCOPE):
        self.config = config
        self.scope = scope
        self.refresh = credential(config, scope)
        self.deadline = 0
        self.headers = {}

    def current(self):
        if not self.refresh:
            raise TransferError("Use Remember Google sign-in first.")
        if time.monotonic() >= self.deadline:
            if credential(self.config, self.scope) != self.refresh:
                raise TransferError("Saved account changed. Reconnect to continue.")
            body = urlencode(
                dict(
                    self.config, grant_type="refresh_token", refresh_token=self.refresh
                )
            ).encode()
            try:
                token = json.loads(
                    request(
                        "oauth2.googleapis.com",
                        "/token",
                        body=body,
                        headers={"Content-Type": "application/x-www-form-urlencoded"},
                    )
                )
            except TransferError as exc:
                raise TransferError(
                    "Cannot refresh Google access. Check the connection or use Remember again."
                ) from exc
            self.headers = token_headers(token, self.scope)
            if token.get("refresh_token") and token["refresh_token"] != self.refresh:
                self.refresh = token["refresh_token"]
                credential(self.config, self.scope, "save", self.refresh)
            self.deadline = time.monotonic() + max(0, int(token["expires_in"]) - 60)
        return self.headers


TEXT_FILES = (".txt", ".py", ".md", ".csv", ".json", ".tsv", ".yaml", ".yml")


def notebooks(browse=False):
    access = SavedAccess(client())
    if not access.refresh:
        return {"picker": True}
    params = {
        "q": "trashed = false and mimeType != 'application/vnd.google-apps.folder'",
        "fields": "nextPageToken,files(id,name)",
        "spaces": "drive",
        "pageSize": 100,
        "orderBy": "modifiedTime desc",
    }
    items = {}
    entries = []
    while True:
        reply = json.loads(
            request(
                DRIVE, "/drive/v3/files?" + urlencode(params), headers=access.current()
            )
        )
        for item in reply.get("files", []):
            name = item["name"]
            if browse:
                if name.lower().endswith((".ipynb", *TEXT_FILES)):
                    entries.append({"name": name, "path": file_id(item["id"])})
                continue
            if name.lower().endswith(".ipynb"):
                items[f"{len(items) + 1} • {' '.join(name.split())}"] = file_id(
                    item["id"]
                )
        if not reply.get("nextPageToken"):
            return {"entries": entries} if browse else {"files": items}
        params["pageToken"] = reply["nextPageToken"]


def authorize(config, picking, scope=SCOPE, *, remember=False):
    if picking and scope != SCOPE:
        raise TransferError("Picker requires Drive per-file access.")
    state = secrets.token_urlsafe(32)
    verifier = secrets.token_urlsafe(64)
    challenge = (
        base64.urlsafe_b64encode(hashlib.sha256(verifier.encode()).digest())
        .decode()
        .rstrip("=")
    )
    result = {}

    class Callback(BaseHTTPRequestHandler):
        def setup(self):
            self.request.settimeout(3)
            super().setup()

        def log_message(self, format, *args):
            # HTTP request lines contain single-use codes.
            pass

        def do_GET(self):
            url = urlsplit(self.path)
            params = parse_qs(url.query)
            if (
                url.path != "/"
                or self.headers.get("Host") != address
                or params.get("state") != [state]
            ):
                self.send_error(400, "Invalid callback")
                return
            result.update(params)
            self.send_response(200)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Referrer-Policy", "no-referrer")
            self.end_headers()
            self.wfile.write(b"Return to AXON to check the transfer result.")

    with HTTPServer(("127.0.0.1", 0), Callback) as server:
        address = f"127.0.0.1:{server.server_port}"
        redirect = f"http://{address}/"
        fields = dict(
            client_id=config["client_id"],
            redirect_uri=redirect,
            response_type="code",
            scope=scope,
            access_type="offline" if remember else "online",
            state=state,
            code_challenge=challenge,
            code_challenge_method="S256",
            prompt="consent" if picking or remember else "select_account",
        )
        if picking:
            fields["trigger_onepick"] = "true"
        if not webbrowser.open(
            "https://accounts.google.com/o/oauth2/v2/auth?" + urlencode(fields)
        ):
            raise TransferError("Could not open the system browser.")
        deadline = time.monotonic() + 180
        while not result:
            server.timeout = deadline - time.monotonic()
            if server.timeout <= 0:
                raise TransferError("Google sign-in timed out.")
            server.handle_request()

    if "error" in result or len(result.get("code", [])) != 1:
        raise TransferError("Google sign-in was cancelled or denied.")
    selected = result.get("picked_file_ids", [])
    picked = file_id(selected[0] if len(selected) == 1 else None) if picking else None
    form = urlencode(
        dict(
            config,
            grant_type="authorization_code",
            redirect_uri=redirect,
            code=result["code"][0],
            code_verifier=verifier,
        )
    )
    token = json.loads(
        request(
            "oauth2.googleapis.com",
            "/token",
            body=form.encode(),
            headers={"Content-Type": "application/x-www-form-urlencoded"},
        )
    )
    headers = token_headers(token, scope)
    if remember:
        if not token.get("refresh_token"):
            raise TransferError("No refresh token from Google. Sign-in was not saved.")
        credential(config, scope, "save", token["refresh_token"])
    return headers, picked


def download(headers, picked, browse=False):
    path = "/drive/v3/files/" + file_id(picked)
    info = json.loads(request(DRIVE, path + "?fields=name,size", headers=headers))
    if not info["name"].lower().endswith(".ipynb") and not (
        browse and info["name"].lower().endswith(TEXT_FILES)
    ):
        raise TransferError("Select a .ipynb notebook.")
    if int(info.get("size", 0)) > LIMIT:
        raise TransferError("Notebook exceeds 5 MB.")
    data = request(DRIVE, path + "?alt=media", headers=headers, limit=LIMIT)
    if "size" in info and len(data) != int(info["size"]):
        raise TransferError("Notebook size changed during download.")
    result = {"data": base64.b64encode(data).decode()}
    if browse:
        result["name"] = info["name"]
    return result


def upload(headers, name, data):
    boundary = secrets.token_hex(32)
    mime = (
        "application/vnd.google.colaboratory"
        if name.lower().endswith(".ipynb")
        else "application/octet-stream"
    )
    metadata = json.dumps({"name": name, "mimeType": mime}).encode()
    marker = b"--" + boundary.encode()
    body = (
        marker
        + b"\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n"
        + metadata
        + b"\r\n"
        + marker
        + b"\r\nContent-Type: "
        + mime.encode()
        + b"\r\n\r\n"
        + data
        + b"\r\n"
        + marker
        + b"--\r\n"
    )
    headers = {**headers, "Content-Type": "multipart/related; boundary=" + boundary}
    try:
        reply = request(
            DRIVE,
            "/upload/drive/v3/files?uploadType=multipart&fields=id",
            headers=headers,
            body=body,
        )
        return {"id": file_id(json.loads(reply)["id"])}
    except (
        TransferError,
        OSError,
        http.client.HTTPException,
        ValueError,
        KeyError,
        TypeError,
    ) as exc:
        raise TransferError(
            "Upload not confirmed. Check My Drive before retrying."
        ) from exc


def transfer(job):
    if job["op"] == "browse":
        return notebooks(browse=True)
    if job["op"] == "read":
        return download(SavedAccess(client()).current(), job["id"], browse=True)
    if job["op"] == "list":
        return notebooks()
    if job["op"] in ("remember_drive", "remember_runtime"):
        drive = job["op"] == "remember_drive"
        authorize(client(), drive, SCOPE if drive else RUNTIME_SCOPE, remember=True)
        return {
            "status": "Drive sign-in saved" if drive else "Colab runtime sign-in saved"
        }
    if job["op"] == "forget":
        config = client()
        for scope in (SCOPE, RUNTIME_SCOPE):
            credential(config, scope, "forget")
        return {"status": "Forgot local Google sign-ins for this client"}
    if job["op"] == "import":
        if job.get("id"):
            return download(SavedAccess(client()).current(), job["id"])
        headers, picked = authorize(client(), True)
        return download(headers, picked)
    if job["op"] != "upload":
        raise TransferError("Unknown transfer.")
    data = base64.b64decode(job["data"], validate=True)
    if len(data) > LIMIT:
        raise TransferError("Upload exceeds 5 MB.")
    config = client()
    saved = SavedAccess(config)
    if saved.refresh:
        headers = saved.current()
    else:
        headers, _ = authorize(config, False)
    return upload(headers, job["name"], data)


if __name__ == "__main__":
    try:
        output = transfer(json.load(sys.stdin))
    except TransferError as error:
        output = {"error": str(error)}
    except (
        OSError,
        http.client.HTTPException,
        ValueError,
        KeyError,
        TypeError,
        AttributeError,
    ):
        output = {"error": "Google connection or response failed."}
    print(json.dumps(output))
