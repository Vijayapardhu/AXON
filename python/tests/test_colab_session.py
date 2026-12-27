"""Synthetic transports only. No accounts, browser, network, or provisioning."""

import asyncio
import hashlib
import http.client
import importlib
import io
import json
import uuid
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

import pytest

GPU = {"accelerator": "T4", "variant": "VARIANT_GPU", "shape": "SHAPE_STANDARD"}


@pytest.fixture
def cloud(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).parents[1]))
    mod = importlib.import_module("colab_session")
    monkeypatch.setattr(
        importlib.import_module("colab_drive"), "credential", lambda *args: None
    )

    def forbidden(*args, **kwargs):
        pytest.fail("Unexpected external operation")

    monkeypatch.setattr(http.client, "HTTPSConnection", forbidden)
    monkeypatch.setattr(mod, "request", forbidden)
    monkeypatch.setattr(mod, "client", lambda: {})

    def auth(config, picking, scope=None):
        if picking:
            assert scope is None
            return {"Authorization": "Drive fixture"}, "selected"
        assert scope == "https://www.googleapis.com/auth/colaboratory"
        return {"Authorization": "Colab fixture"}, None

    monkeypatch.setattr(mod, "authorize", auth)
    monkeypatch.setattr(Drive, "rejected", mod.PreconditionFailed, raising=False)
    return mod


class Drive:
    tag = '"one"'
    raw = b"first"
    writes = 0

    def __call__(
        self,
        host,
        path,
        *,
        headers,
        body=None,
        method=None,
        response_headers=None,
        limit=None,
    ):
        assert (
            host == "www.googleapis.com" and headers["Authorization"] == "Drive fixture"
        )
        assert "/files/selected?" in path
        if path.endswith("?fields=etag"):
            assert method is None and body is None and headers["If-Match"] != self.tag
            if self.rejected is None:
                return b""
            raise self.rejected("stale")
        if "?fields=" in path:
            return json.dumps(
                {
                    "title": "test.ipynb",
                    "editable": True,
                    "labels": {"trashed": False},
                    "fileSize": len(self.raw),
                    "etag": self.tag,
                    "sha256Checksum": hashlib.sha256(self.raw).hexdigest(),
                }
            )
        if method == "PUT":
            assert (
                path.startswith("/upload/drive/v2/")
                and headers["If-Match"] == self.tag
                and "newRevision=true" in path
            )
            self.writes += 1
            self.raw = body
            self.tag = '"two"'
            return b"{}"
        assert "alt=media" in path
        return self.raw


def test_sync_both_directions_and_conflict(cloud, monkeypatch):
    remote = Drive()
    monkeypatch.setattr(cloud, "request", remote)
    session = cloud.DriveSync()
    first = session.handle({})
    assert cloud.payload(first["data"]) == b"first"
    assert first["title"] == "test.ipynb"
    assert session.handle({})["status"] == "Up to date"
    session.handle({"data": cloud.encoded(b"edited")})
    assert remote.writes == 1 and remote.raw == b"edited"
    remote.tag = '"three"'
    remote.raw = b"external"
    assert cloud.payload(session.handle({})["data"]) == b"external"
    remote.tag = '"four"'
    remote.raw = b"new external"
    with pytest.raises(cloud.TransferError, match="both changed"):
        session.handle({"data": cloud.encoded(b"local")})
    assert remote.writes == 1 and remote.raw == b"new external"


def test_remembered_sync_and_runtime_skip_browser(cloud, monkeypatch):
    drive = importlib.import_module("colab_drive")

    def blocked(*args, **kwargs):
        pytest.fail("Unexpected consent request")

    monkeypatch.setattr(cloud, "authorize", blocked)
    monkeypatch.setattr(drive, "credential", lambda config, scope: scope)

    def refresh(host, path, *, body, headers):
        scope = parse_qs(body.decode())["refresh_token"][0]
        return json.dumps({"scope": scope, "expires_in": 3600, "access_token": scope})

    monkeypatch.setattr(drive, "request", refresh)

    def request(host, path, **kwargs):
        if host == cloud.COLAB:
            assert kwargs["headers"]["Authorization"] == "Bearer " + cloud.RUNTIME_SCOPE
            return '{"runtimes":[]}'
        assert kwargs["headers"]["Authorization"] == "Bearer " + drive.SCOPE
        kwargs["headers"] = {**kwargs["headers"], "Authorization": "Drive fixture"}
        return Drive()(host, path, **kwargs)

    monkeypatch.setattr(cloud, "request", request)
    assert cloud.DriveSync("selected").handle({})["data"] == cloud.encoded(b"first")
    assert cloud.Runtime().api("runtimes") == {"runtimes": []}


def test_metadata_only_change(cloud, monkeypatch):
    remote = Drive()
    monkeypatch.setattr(cloud, "request", remote)
    session = cloud.DriveSync()
    session.handle({})
    remote.tag = '"metadata"'
    assert session.handle({}) == {"status": "Up to date"}
    remote.tag = '"later"'
    with pytest.raises(cloud.TransferError, match="revision changed"):
        session.handle({"data": cloud.encoded(b"edited")})
    assert remote.writes == 0


def test_stale_write_after_metadata_read(cloud, monkeypatch):
    remote = Drive()

    def race(*args, **kwargs):
        if kwargs.get("method") == "PUT" and "uploadType=media" in args[1]:
            remote.raw = b"winner"
            assert kwargs["headers"]["If-Match"] == remote.tag
            raise cloud.PreconditionFailed("412")
        return remote(*args, **kwargs)

    monkeypatch.setattr(cloud, "request", race)
    session = cloud.DriveSync()
    session.handle({})
    with pytest.raises(cloud.PreconditionFailed):
        session.handle({"data": cloud.encoded(b"local")})
    assert remote.raw == b"winner" and remote.writes == 0


def test_ignored_condition_disables_sync(cloud, monkeypatch):
    remote = Drive()
    remote.rejected = None
    monkeypatch.setattr(cloud, "request", remote)
    with pytest.raises(cloud.TransferError, match="conditional reads"):
        cloud.DriveSync().handle({})
    assert remote.writes == 0


@pytest.mark.parametrize("tag", [None, 'W/"weak"', "bad"])
def test_no_unsafe_sync(cloud, monkeypatch, tag):
    remote = Drive()
    remote.tag = tag
    monkeypatch.setattr(cloud, "request", remote)
    with pytest.raises(cloud.TransferError, match="strong ETag"):
        cloud.DriveSync().handle({})
    assert remote.writes == 0


def test_eligibility_is_read_only(cloud, monkeypatch):
    session = cloud.Runtime()
    cpu = {"variant": "VARIANT_CPU", "shape": "SHAPE_STANDARD"}
    replies = {
        "runtimes": {"runtimes": [{"runtimeSpec": cpu, "name": "private"}]},
        "runtimespecs": {
            "runtimeSpecs": [
                {"key": dict(GPU, accelerator="A100")},
                {"key": GPU, "eligible": True},
            ]
        },
    }
    monkeypatch.setattr(session, "api", replies.__getitem__)
    assert session.handle({"op": "eligibility"})["options"] == [
        "Assigned • CPU • STANDARD",
        "Eligible • GPU T4 • STANDARD",
        "Not eligible • GPU A100 • STANDARD",
    ]
    assert not session.options and session.name is None
    replies.clear()
    replies.update(runtimes={}, runtimespecs={})
    assert session.handle({"op": "eligibility"})["options"] == [
        "No assigned runtimes",
        "No configurations returned",
    ]


def test_cost_confirmation_and_provision(cloud, monkeypatch):
    session = cloud.Runtime()
    created = []

    def api(path, body=None):
        if path == "runtimespecs":
            return {
                "runtimeSpecs": [
                    {"eligible": True, "key": GPU},
                    {"eligible": False, "key": dict(GPU, accelerator="A100")},
                    {"eligible": True, "key": {"variant": "VARIANT_CPU"}},
                ]
            }
        if path.startswith("runtimes?"):
            query = parse_qs(urlsplit(path).query)
            assert uuid.UUID(query["requestId"][0]).version == 4
            assert body == {"runtimeSpec": GPU}
            created.append(query["runtimeId"][0])
            return {"name": "operations/test"}
        if path == "operations/test":
            return {"done": True}
        assert path == "runtimes/" + created[0]
        return {
            "name": path,
            "runtimeSpec": GPU,
            "connectionInfo": {
                "url": "https://fixture.invalid/base/",
                "token": "proxy",
            },
        }

    monkeypatch.setattr(session, "api", api)
    monkeypatch.setattr(cloud.time, "sleep", lambda _: None)
    options = session.handle({"op": "specs"})["options"]
    assert options == ["T4 • STANDARD"]
    job = {"op": "create", "choice": options[0]}
    with pytest.raises(cloud.TransferError, match="confirmation"):
        session.handle(job)
    assert not created
    session.handle({"op": "specs"})
    session.handle(dict(job, confirm_cost=True))
    assert len(created) == 1 and session.name == "runtimes/" + created[0]


def test_cpu_selection_never_provisions_or_accepts_gpu(cloud, monkeypatch):
    session = cloud.Runtime()
    cpu = {
        "name": "runtimes/cpu",
        "runtimeSpec": {"variant": "VARIANT_CPU"},
        "connectionInfo": {"url": "https://fixture.invalid/", "token": "fixture"},
    }
    items = [cpu, {"name": "runtimes/gpu", "runtimeSpec": GPU}]
    monkeypatch.setattr(
        session, "api", {"runtimes": {"runtimes": items}, cpu["name"]: cpu}.__getitem__
    )
    choices = session.handle({"op": "existing_cpu"})["options"]
    assert choices == ["CPU • runtimes/cpu"]
    assert session.handle({"op": "attach", "choice": choices[0]}) == {
        "runtime": cpu["name"]
    }
    cpu["runtimeSpec"] = GPU
    with pytest.raises(cloud.TransferError, match="unavailable"):
        session.connect()


def test_runtime_directory(cloud, monkeypatch):
    session = cloud.Runtime()
    monkeypatch.setattr(session, "connect", lambda: None)
    folder = {"name": "data", "type": "directory", "path": "data"}
    notebook = {"name": "a.ipynb", "type": "notebook", "path": "a.ipynb"}
    listings = {
        "/api/contents?type=directory&content=1": {
            "type": "directory",
            "content": [notebook, folder],
        },
        "/api/contents/my%20dir?type=directory&content=1": {
            "type": "directory",
            "content": [],
        },
    }
    monkeypatch.setattr(session, "jupyter", listings.__getitem__)

    def browse(path):
        return session.read_file({"op": "directory", "path": path})["entries"]

    assert browse("") == [
        {"name": "data", "path": "data", "folder": True},
        {"name": "a.ipynb", "path": "a.ipynb", "folder": False},
    ]
    assert browse("my dir") == []
    with pytest.raises(cloud.TransferError):
        browse("../secret")
    session.kernel = "keep"
    assert "file_error" in session.handle(
        {"op": "directory", "path": "../secret", "browser": True}
    )
    assert session.kernel == "keep"
    assert session.handle({"op": "directory", "path": ""})["entries"] == browse("")
    notebook["path"] = "elsewhere"
    with pytest.raises(cloud.TransferError):
        browse("")


def test_existing_cpu_trailing_period(cloud, monkeypatch):
    session = cloud.Runtime()
    item = {
        "name": "runtimes/example-CPU_1.",
        "runtimeSpec": {"variant": "VARIANT_CPU"},
        "connectionInfo": {"url": "https://fixture.invalid/", "token": "fixture"},
    }
    monkeypatch.setattr(
        session,
        "api",
        {"runtimes": {"runtimes": [item]}, item["name"]: item}.__getitem__,
    )
    option = session.handle({"op": "existing_cpu"})["options"][0]
    assert session.handle({"op": "attach", "choice": option})["runtime"] == item["name"]
    for invalid in (".", "..", "x/y", "x?y", "x#y", "x%2fy", "x.."):
        session.name = "runtimes/" + invalid
        with pytest.raises(cloud.TransferError, match="Choose a Colab runtime"):
            session.connect()


def test_shutdown_requires_exact_assignment_and_verification(cloud, monkeypatch):
    runtime = cloud.Runtime()
    runtime.name = "runtimes/owned."
    runtime.cpu = True
    runtime.kernel = "fixture"
    item = {
        "name": runtime.name,
        "runtimeSpec": {"variant": "VARIANT_CPU"},
        "connectionInfo": {"url": "https://fixture.invalid", "token": "fixture"},
    }
    calls = []
    remaining = [item, {"name": "runtimes/other"}]

    def api(path, *, method=None):
        if method == "DELETE":
            calls.append(path)
            return {}
        if path == "runtimes":
            return {"runtimes": remaining}
        assert path == item["name"]
        return item

    monkeypatch.setattr(runtime, "api", api)
    job = {"op": "end_runtime", "runtime": runtime.name}
    for bad in (job, dict(job, confirm_end=True, runtime="runtimes/other")):
        with pytest.raises(cloud.TransferError, match="Confirm"):
            runtime.handle(bad)
    assert not calls
    with pytest.raises(cloud.TransferError, match="unconfirmed"):
        runtime.handle(dict(job, confirm_end=True))
    assert calls == ["runtimes/owned."] and runtime.kernel == "fixture"
    remaining.pop(0)
    assert runtime.handle(dict(job, confirm_end=True)) == {"ended": True}
    assert runtime.name is None and runtime.kernel is None
    assert calls == ["runtimes/owned."] * 2


def test_plan_read_only(cloud, monkeypatch):
    runtime = cloud.Runtime()
    monkeypatch.setattr(
        runtime, "api", {"subscription": {"tier": "SUBSCRIPTION_TIER_FREE"}}.__getitem__
    )
    assert "Free" in runtime.handle({"op": "plan"})["status"]


def test_existing_runtime_and_files(cloud, monkeypatch):
    session = cloud.Runtime()
    calls = []

    def request(host, path, *, headers, body=None, **kwargs):
        if host == cloud.COLAB:
            assert headers["Authorization"] == "Colab fixture" and body is None
            item = {
                "name": "runtimes/sample",
                "runtimeSpec": GPU,
                "connectionInfo": {
                    "url": "https://fixture.invalid/base/",
                    "token": "test-proxy",
                },
            }
            if path == "/v1beta/runtimes":
                return json.dumps({"runtimes": [item]})
            assert path == "/v1beta/runtimes/sample"
            return json.dumps(item)
        assert host == "fixture.invalid" and "Authorization" not in headers
        assert headers["X-Colab-Runtime-Proxy-Token"] == "test-proxy"
        calls.append(path)
        if kwargs["method"] == "PUT":
            assert path.startswith("/base/api/contents/axon-") and path.endswith(
                "-notes.txt"
            )
            assert cloud.payload(json.loads(body)["content"]) == b"abc"
            return b"{}"
        assert path.startswith("/base/api/contents/my%20dir/data.txt?")
        return json.dumps({"format": "base64", "type": "file", "content": "YWJj"})

    monkeypatch.setattr(cloud, "request", request)
    choice = session.handle({"op": "existing"})["options"][0]
    session.handle({"op": "attach", "choice": choice})
    assert not calls
    session.handle({"op": "put", "name": "notes.txt", "data": "YWJj"})
    assert session.handle({"op": "fetch", "path": "my dir/data.txt"}) == {
        "data": "YWJj"
    }
    assert len(calls) == 2


@pytest.mark.parametrize("path", ["../private", "/etc/passwd", "a//b", "a\\b", "./x"])
def test_paths(cloud, path):
    with pytest.raises(cloud.TransferError):
        cloud.runtime_path(path)


def test_table_preview_is_bounded_text(cloud):
    resource = {
        "schema": {"fields": [{"name": "name"}, {"name": "score"}]},
        "data": [{"name": "Ada\nL.", "score": n} for n in range(31)],
    }
    preview = cloud.table_preview(resource)
    assert preview.count("Ada L.") == 30 and "31 rows" in preview
    assert "name" in preview and "score" in preview
    assert "Invalid" in cloud.table_preview({"schema": {"fields": [{}]}, "data": []})


def test_controlled_interrupt_only_after_matching_busy(cloud, monkeypatch):
    runtime = cloud.Runtime()
    runtime.host, runtime.prefix, runtime.kernel = "fixture.invalid", "/base", "key"
    runtime.proxy = {"X-Colab-Runtime-Proxy-Token": "fixture"}
    signal = cloud.RunControl()
    calls = []

    async def exercise():
        loop = asyncio.get_running_loop()
        sent = asyncio.Event()

        def interrupt(host, path, *, headers, method):
            assert (host, path, method, headers) == (
                runtime.host,
                "/base/api/kernels/key/interrupt",
                "POST",
                runtime.proxy,
            )
            assert signal.busy.is_set()
            calls.append(path)
            loop.call_soon_threadsafe(sent.set)
            return b""

        monkeypatch.setattr(cloud, "request", interrupt)

        class Socket:
            async def write_message(self, raw):
                self.mid = json.loads(raw)["header"]["msg_id"]
                self.replies = iter(
                    [
                        ("status", {"execution_state": "busy"}),
                        (
                            "execute_reply",
                            {
                                "status": "error",
                                "ename": "KeyboardInterrupt",
                                "execution_count": 2,
                            },
                        ),
                        ("status", {"execution_state": "idle"}),
                    ]
                )
                signal.stop.set_result(True)

            async def read_message(self):
                kind, body = next(self.replies)
                if kind == "execute_reply":
                    await sent.wait()
                return json.dumps(
                    {
                        "header": {"msg_type": kind},
                        "parent_header": {"msg_id": self.mid},
                        "content": body,
                    }
                )

        async with asyncio.timeout(5):
            output = await cloud.controlled_exchange(
                runtime, Socket(), "session", "print(1)", signal
            )
        assert signal.failed and signal.count == 2 and "KeyboardInterrupt" in output[0]
        assert len(calls) == 1
        early = cloud.RunControl()
        early.stop.set_result(True)
        assert await cloud.controlled_exchange(
            runtime, None, "session", "ignored", early
        ) == ["Cancelled before execution.\n"]

    asyncio.run(exercise())


def test_restart_checks_own_kernel(cloud, monkeypatch):
    runtime = cloud.Runtime()
    monkeypatch.setattr(runtime, "connect", lambda: None)
    assert "No Colab kernel" in runtime.handle({"op": "restart"})["status"]
    runtime.kernel = "kernel-id"

    def restart(path, method):
        assert (path, method) == ("/api/kernels/kernel-id/restart", "POST")
        return {"id": "kernel-id"}

    monkeypatch.setattr(runtime, "jupyter", restart)
    assert runtime.handle({"op": "restart"})["restarted"]
    runtime.kernel = "other"
    monkeypatch.setattr(runtime, "jupyter", lambda *args: {"id": "wrong"})
    with pytest.raises(cloud.TransferError, match="confirm"):
        runtime.handle({"op": "restart"})


def test_pipe_interrupt_targets_only_its_run(cloud, monkeypatch, capsys):
    import threading

    ready = threading.Event()

    def handle(self, job):
        if job["op"] == "restart":
            return {"status": "ready"}
        stop = job["_control"].stop
        ready.set()
        assert stop.result(3)
        return {"outputs": ["stopped"]}

    def lines():
        yield '{"op":"run","run_id":9,"inline":true}'
        assert ready.wait(3)
        yield '{"op":"interrupt","run_id":8}'
        yield '{"op":"interrupt","run_id":9}'
        yield '{"op":"restart"}'

    monkeypatch.setattr(cloud.Runtime, "handle", handle)
    monkeypatch.setattr(cloud.sys, "stdin", lines())
    cloud.serve()
    assert [json.loads(x) for x in capsys.readouterr().out.splitlines()] == [
        {"outputs": ["stopped"]},
        {"status": "ready"},
    ]


def test_colab_plot_pixels_only(cloud):

    from PIL import Image, PngImagePlugin

    metadata = PngImagePlugin.PngInfo()
    metadata.add_text("private", "omit")
    buf = io.BytesIO()
    Image.new("RGB", (3, 2), "red").save(buf, "PNG", pnginfo=metadata)
    result = cloud.plot_png(cloud.encoded(buf.getvalue()))
    with Image.open(io.BytesIO(cloud.payload(result["png"]))) as image:
        assert image.size == (3, 2) and "private" not in image.info
        assert image.getpixel((0, 0)) == (255, 0, 0, 255)
    with pytest.raises(cloud.TransferError):
        cloud.plot_png(cloud.encoded(b"<script>"))
    buf = io.BytesIO()
    Image.new("RGB", (8193, 1)).save(buf, "PNG")
    with pytest.raises(cloud.TransferError):
        cloud.plot_png(cloud.encoded(buf.getvalue()))


def test_execute_only_selected_code_and_ignore_foreign_messages(cloud, monkeypatch):
    from tornado import websocket

    runtime = cloud.Runtime()
    runtime.host = "fixture.invalid"
    runtime.prefix = "/base"
    runtime.proxy = {"X-Colab-Runtime-Proxy-Token": "proxy"}
    runtime.name = "runtimes/test"
    monkeypatch.setattr(runtime, "connect", lambda: None)
    created = []

    def jupyter(path, method, body):
        assert (path, method, body) == ("/api/kernels", "POST", {"name": "python3"})
        created.append(1)
        return {"id": "kernel-id"}

    monkeypatch.setattr(runtime, "jupyter", jupyter)
    bundle = {"text/html": "<script>"}

    class Socket:
        def close(self):
            self.closed = True

        async def write_message(self, raw):
            msg = json.loads(raw)
            assert (
                msg["content"]["code"] == "print(1)"
                and not msg["content"]["allow_stdin"]
            )
            assert msg["channel"] == "shell"
            self.mid = msg["header"]["msg_id"]
            self.replies = iter(
                [
                    ("stream", {"text": "foreign"}),
                    ("stream", {"text": "1\n"}),
                    ("display_data", {"data": bundle}),
                    ("status", {"execution_state": "idle"}),
                    ("execute_reply", {"status": "ok"}),
                ]
            )

        async def read_message(self):
            kind, body = next(self.replies)
            return json.dumps(
                {
                    "parent_header": {
                        "msg_id": "other" if body.get("text") == "foreign" else self.mid
                    },
                    "header": {"msg_type": kind},
                    "content": body,
                }
            )

    async def connect(req, max_message_size):
        assert req.url.startswith(
            "wss://fixture.invalid/base/api/kernels/kernel-id/channels?session_id="
        )
        assert req.headers["X-Colab-Runtime-Proxy-Token"] == "proxy"
        assert not req.follow_redirects and "Authorization" not in req.headers
        return Socket()

    monkeypatch.setattr(websocket, "websocket_connect", connect)
    for _ in range(2):
        assert runtime.handle({"op": "run", "code": "print(1)"}) == {
            "text": "1\n[Rich output omitted]\n"
        }
    assert created == [1]
    assert runtime.handle({"op": "run", "code": "print(1)", "inline": True}) == {
        "outputs": ["1\n", "[Rich output omitted]\n"]
    }
    bundle["image/png"] = (
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEklEQVR4nGNkYPjPwMDAxAAGAAsfAQMU4wsAAAAAAElFTkSuQmCC"
    )
    parts = runtime.handle({"op": "run", "code": "print(1)", "inline": True})["outputs"]
    assert (
        parts[0] == "1\n"
        and parts[1]["pixels"] == 4
        and set(parts[1]) == {"png", "pixels"}
    )
    assert created == [1]
