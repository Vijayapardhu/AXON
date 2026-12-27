"""No Google traffic, real browser, client files, or account grants."""

import base64
import hashlib
import http.client
import importlib.util
import json
import subprocess
import sys
import threading
from pathlib import Path
from urllib.parse import parse_qs, urlencode, urlsplit

import pytest

spec = importlib.util.spec_from_file_location(
    "colab_drive", Path(__file__).parents[1] / "colab_drive.py"
)
drive = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drive)
NOTEBOOK = b'{"metadata":{},"nbformat":4,"nbformat_minor":5,"cells":[]}'


@pytest.fixture(autouse=True)
def isolated(monkeypatch):
    def forbidden(*args, **kwargs):
        pytest.fail("External connection or real browser requested")

    monkeypatch.delenv("AXON_GOOGLE_DESKTOP_CLIENT", raising=False)
    monkeypatch.setattr(drive, "credential", lambda *args: None)
    monkeypatch.setattr(http.client, "HTTPSConnection", forbidden)
    monkeypatch.setattr(drive.webbrowser, "open", forbidden)


def test_unconfigured():
    with pytest.raises(drive.TransferError, match="Desktop OAuth"):
        drive.transfer({"op": "import"})
    # Match the isolated stdin/stdout protocol used by AXON.
    result = subprocess.run(
        [
            sys.executable,
            "-I",
            "-S",
            "-c",
            Path(drive.__file__).read_text(encoding="utf-8"),
        ],
        input=b'{"op":"import"}',
        capture_output=True,
        check=True,
    )
    assert not result.stderr
    assert "Desktop OAuth" in json.loads(result.stdout)["error"]


@pytest.mark.parametrize(
    "mode",
    ["import", "upload", "cancel", "extra_scope", "multiple", "remember", "no_refresh"],
)
def test_browser_roundtrip(monkeypatch, mode, capsys):
    params = {}
    responses = []
    calls = []
    saved = []
    remembering = mode in ("remember", "no_refresh")

    def callback():
        redirect = urlsplit(params["redirect_uri"][0])
        assert redirect.hostname == "127.0.0.1"
        for state in ["wrong", params["state"][0]]:
            fields = {"state": state, "code": "test-code"}
            if mode == "cancel":
                fields = {"state": state, "error": "access_denied"}
            elif mode != "upload":
                fields["picked_file_ids"] = "a,b" if mode == "multiple" else "abc_1"
            conn = http.client.HTTPConnection(
                redirect.hostname, redirect.port, timeout=3
            )
            conn.request("GET", "/?" + urlencode(fields))
            response = conn.getresponse()
            responses.append(response.status)
            response.read()
            conn.close()

    worker = threading.Thread(target=callback)

    def browser(url):
        assert url.startswith("https://accounts.google.com/o/oauth2/v2/auth?")
        params.update(parse_qs(urlsplit(url).query))
        assert params["scope"] == ["https://www.googleapis.com/auth/drive.file"]
        assert params["code_challenge_method"] == ["S256"]
        assert params["access_type"] == (["offline"] if remembering else ["online"])
        if mode != "upload":
            assert params["trigger_onepick"] == ["true"]
            assert params["prompt"] == ["consent"]
        else:
            assert "trigger_onepick" not in params
        worker.start()
        return True

    def api(host, path, *, body=None, headers=None, limit=None):
        calls.append(path)
        if path == "/token":
            assert host == "oauth2.googleapis.com"
            form = parse_qs(body.decode())
            assert form["redirect_uri"] == params["redirect_uri"]
            assert form["code"] == ["test-code"]
            digest = hashlib.sha256(form["code_verifier"][0].encode()).digest()
            assert (
                base64.urlsafe_b64encode(digest).decode().rstrip("=")
                == params["code_challenge"][0]
            )
            return json.dumps(
                {
                    "access_token": "fake-access",
                    "refresh_token": "synthetic-refresh"
                    if mode == "remember"
                    else None,
                    "scope": drive.SCOPE + (" email" if mode == "extra_scope" else ""),
                }
            ).encode()
        assert host == "www.googleapis.com"
        assert headers["Authorization"] == "Bearer fake-access"
        if mode == "upload":
            assert path == "/upload/drive/v3/files?uploadType=multipart&fields=id"
            assert NOTEBOOK in body
            assert b'"name": "local.ipynb"' in body
            assert b"application/vnd.google.colaboratory" in body
            return b'{"id":"new_id"}'
        if path == "/drive/v3/files/abc_1?fields=name,size":
            return json.dumps(
                {"name": "../../sample.ipynb", "size": str(len(NOTEBOOK))}
            ).encode()
        assert path == "/drive/v3/files/abc_1?alt=media"
        assert limit == drive.LIMIT
        return NOTEBOOK

    monkeypatch.setattr(drive, "client", lambda: {"client_id": "synthetic"})
    monkeypatch.setattr(drive.webbrowser, "open", browser)
    monkeypatch.setattr(drive, "request", api)
    if remembering:
        monkeypatch.setattr(drive, "credential", lambda *args: saved.append(args))
        if mode == "remember":
            assert drive.transfer({"op": "remember_drive"}) == {
                "status": "Drive sign-in saved"
            }
            assert saved == [
                ({"client_id": "synthetic"}, drive.SCOPE, "save", "synthetic-refresh")
            ]
        else:
            with pytest.raises(drive.TransferError, match="No refresh token"):
                drive.transfer({"op": "remember_drive"})
            assert not saved
    elif mode == "upload":
        assert drive.transfer(
            {"op": "upload", "name": "local.ipynb", "data": base64.b64encode(NOTEBOOK)}
        ) == {"id": "new_id"}
    elif mode == "import":
        assert drive.transfer({"op": "import"}) == {
            "data": base64.b64encode(NOTEBOOK).decode()
        }
    else:
        with pytest.raises(drive.TransferError):
            drive.transfer({"op": "import"})
        assert calls == (["/token"] if mode == "extra_scope" else [])
    worker.join()
    assert responses == [400, 200]
    assert "test-code" not in capsys.readouterr().err


def test_saved_account_reuse_and_expiry(monkeypatch):
    store = {drive.SCOPE: "fixture", drive.RUNTIME_SCOPE: "other"}

    def credential(config, scope, action="read", value=None):
        if action == "forget":
            store.pop(scope, None)
        elif action == "save":
            store[scope] = value
        else:
            return store.get(scope)

    monkeypatch.setattr(drive, "credential", credential)
    monkeypatch.setattr(drive, "client", lambda: {"client_id": "fake"})
    calls = []

    def api(host, path, *, headers, body=None, limit=None):
        if host == "oauth2.googleapis.com":
            form = parse_qs(body.decode())
            assert form["grant_type"] == ["refresh_token"]
            assert form["refresh_token"] == [store[drive.SCOPE]]
            calls.append(path)
            return json.dumps(
                {
                    "access_token": "access",
                    "scope": drive.SCOPE,
                    "expires_in": 3600,
                    "refresh_token": "rotated",
                }
            )
        if path.startswith("/upload/"):
            assert set(headers) == {"Authorization", "Content-Type"}
            assert headers["Authorization"] == "Bearer access"
            assert headers["Content-Type"].startswith("multipart/related; boundary=")
        else:
            assert headers == {"Authorization": "Bearer access"}
        if path.startswith("/drive/v3/files?"):
            if "pageToken=next" in path:
                return '{"files":[{"name":"demo.ipynb","id":"item"}]}'
            return '{"files":[{"name":"other.txt","id":"txt"}],"nextPageToken":"next"}'
        if path.endswith("fields=name,size"):
            return '{"name":"demo.ipynb"}'
        if path.endswith("alt=media"):
            return NOTEBOOK
        assert path.startswith("/upload/drive/") and NOTEBOOK in body
        return '{"id":"copy"}'

    monkeypatch.setattr(drive, "request", api)
    session = drive.SavedAccess(drive.client())
    session.current()
    session.current()
    assert calls == ["/token"] and store[drive.SCOPE] == "rotated"
    session.deadline = 0
    session.current()
    assert len(calls) == 2
    assert drive.transfer({"op": "list"}) == {"files": {"1 • demo.ipynb": "item"}}
    assert drive.transfer({"op": "browse"}) == {
        "entries": [
            {"name": "other.txt", "path": "txt"},
            {"name": "demo.ipynb", "path": "item"},
        ]
    }
    assert (
        drive.transfer({"op": "import", "id": "item"})["data"]
        == base64.b64encode(NOTEBOOK).decode()
    )
    assert drive.transfer(
        {"op": "upload", "name": "a.ipynb", "data": base64.b64encode(NOTEBOOK)}
    ) == {"id": "copy"}
    assert store[drive.RUNTIME_SCOPE] == "other"
    drive.transfer({"op": "forget"})
    assert not store and drive.transfer({"op": "list"}) == {"picker": True}
    session.deadline = 0
    with pytest.raises(drive.TransferError, match="account changed"):
        session.current()


def test_denied_refresh_never_opens_browser(monkeypatch):
    monkeypatch.setattr(drive, "credential", lambda *args: "expired")

    def reject(*args, **kwargs):
        raise drive.TransferError("HTTP 400")

    monkeypatch.setattr(drive, "request", reject)
    with pytest.raises(drive.TransferError, match="Cannot refresh"):
        drive.SavedAccess({}).current()


@pytest.mark.parametrize("name,size", [("bad.txt", 1), ("a.ipynb", 5_000_001)])
def test_reject_before_download(monkeypatch, name, size):
    def metadata(host, path, **kwargs):
        assert "alt=media" not in path
        return json.dumps({"name": name, "size": size})

    monkeypatch.setattr(drive, "request", metadata)
    with pytest.raises(drive.TransferError):
        drive.download({}, "abc")


def test_browser_read_text(monkeypatch):
    monkeypatch.setattr(drive, "client", lambda: {})
    monkeypatch.setattr(
        drive.SavedAccess, "current", lambda self: {"Authorization": "fixture"}
    )
    replies = {
        "/drive/v3/files/lesson?fields=name,size": '{"name":"lesson.py","size":"8"}',
        "/drive/v3/files/lesson?alt=media": b"print(1)",
    }
    monkeypatch.setattr(drive, "request", lambda host, path, **kwargs: replies[path])
    item = drive.transfer({"op": "read", "id": "lesson"})
    assert item["name"] == "lesson.py" and base64.b64decode(item["data"]) == b"print(1)"
    with pytest.raises(drive.TransferError):
        drive.transfer({"op": "read", "id": "../other"})


def test_oversized_upload():
    with pytest.raises(drive.TransferError, match="5 MB"):
        drive.transfer(
            {
                "op": "upload",
                "name": "data.csv",
                "data": base64.b64encode(bytes(5_000_001)),
            }
        )


def test_redirect_never_followed(monkeypatch):
    class Response:
        status = 307

        def __init__(self, host, timeout):
            assert host == drive.DRIVE

        def request(self, *args):
            pass

        def getresponse(self):
            return self

        def close(self):
            pass

    monkeypatch.setattr(http.client, "HTTPSConnection", Response)
    with pytest.raises(drive.TransferError, match="307"):
        drive.request(drive.DRIVE, "/test")


def test_unknown_upload_outcome(monkeypatch):
    def failed(*args, **kwargs):
        raise TimeoutError

    monkeypatch.setattr(drive, "request", failed)
    with pytest.raises(drive.TransferError, match="before retrying"):
        drive.upload({}, "notes.txt", b"example")
