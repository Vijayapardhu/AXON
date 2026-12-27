"""One in-memory Drive or Colab session per helper process."""

import asyncio
import base64
import concurrent.futures
import datetime
import hashlib
import io
import json
import re
import secrets
import sys
import time
import uuid
from urllib.parse import quote, urlsplit

from colab_drive import (
    DRIVE,
    LIMIT,
    RUNTIME_SCOPE,
    PreconditionFailed,
    SavedAccess,
    TransferError,
    authorize,
    client,
    file_id,
    request,
)

COLAB = "colaboratory.googleapis.com"


def payload(data):
    raw = base64.b64decode(data, validate=True)
    if len(raw) > LIMIT:
        raise TransferError("Transfer exceeds 5 MB.")
    return raw


def encoded(data):
    return base64.b64encode(data).decode()


class DriveSync:
    def __init__(self, picked=None):
        self.saved = SavedAccess(client()) if picked else None
        if self.saved is None:
            self.headers, picked = authorize(client(), True)
        self.path = "/drive/v2/files/" + file_id(picked)
        self.etag = None
        self.checksum = None

    def metadata(self):
        info = json.loads(
            request(
                DRIVE,
                self.path
                + "?fields=title,fileSize,labels(trashed),editable,etag,sha256Checksum",
                headers=self.headers,
            )
        )
        tag = info.get("etag")
        if not tag or not re.fullmatch(r'"[^"\r\n]+"', tag):
            raise TransferError(
                "Drive provided no strong ETag. Conditional sync unavailable."
            )
        if (
            info["labels"]["trashed"]
            or not info["editable"]
            or not info["title"].lower().endswith(".ipynb")
        ):
            raise TransferError("Choose an editable Drive notebook.")
        if int(info["fileSize"]) > LIMIT:
            raise TransferError("Notebook exceeds 5 MB.")
        checksum = info.get("sha256Checksum")
        if not checksum or not re.fullmatch("[0-9a-f]{64}", checksum):
            raise TransferError("Missing Drive content checksum. Sync unavailable.")
        self.title = info["title"]
        return tag, checksum

    def handle(self, job):
        if self.saved is not None:
            self.headers = self.saved.current()
        tag, checksum = self.metadata()
        if self.etag is None:
            # Validate conditional reads without submitting any file changes.
            # Every media PUT independently requires the last matching ETag.
            try:
                request(
                    DRIVE,
                    self.path + "?fields=etag",
                    headers={
                        **self.headers,
                        "If-Match": '"axon-probe-' + secrets.token_hex(24) + '"',
                    },
                )
            except PreconditionFailed:
                pass
            else:
                raise TransferError(
                    "Drive did not confirm conditional reads. Sync unavailable."
                )
        if checksum != self.checksum:
            if "data" in job:
                raise TransferError(
                    "Drive and AXON both changed. Sync stopped. Save As to keep your edits."
                )
            raw = request(
                DRIVE, self.path + "?alt=media", headers=self.headers, limit=LIMIT
            )
            after, verified = self.metadata()
            if verified != checksum or hashlib.sha256(raw).hexdigest() != checksum:
                raise TransferError("Drive changed during download. Sync stopped.")
            self.etag, self.checksum = after, verified
            return {"data": encoded(raw), "title": self.title}
        if "data" not in job:
            self.etag = tag
            return {"status": "Up to date"}
        if tag != self.etag:
            raise TransferError("Drive revision changed during editing. Sync stopped.")
        raw = payload(job["data"])
        headers = {
            **self.headers,
            "If-Match": tag,
            "Content-Type": "application/vnd.google.colaboratory",
        }
        request(
            DRIVE,
            "/upload" + self.path + "?uploadType=media&newRevision=true&fields=etag",
            headers=headers,
            body=raw,
            method="PUT",
        )
        saved = request(
            DRIVE, self.path + "?alt=media", headers=self.headers, limit=LIMIT
        )
        after, verified = self.metadata()
        if after == tag or saved != raw or hashlib.sha256(raw).hexdigest() != verified:
            raise TransferError(
                "Cannot verify Drive save. Sync stopped. Check both copies."
            )
        self.etag, self.checksum = after, verified
        return {"status": "Saved to Drive"}


def runtime_path(path):
    if (
        not isinstance(path, str)
        or any(p in ("", ".", "..") for p in path.split("/"))
        or "\\" in path
        or any(ord(c) < 32 for c in path)
    ):
        raise TransferError("Enter a relative Jupyter file path.")
    return "/api/contents/" + quote(path, safe="/")


def gpu(spec):
    return spec.get("variant") == "VARIANT_GPU" and spec.get("accelerator") not in (
        None,
        "",
        "NONE",
    )


def label(spec):
    return f"{spec['accelerator']} • {spec['shape'].removeprefix('SHAPE_')}"


class Runtime:
    def __init__(self):
        config = client()
        self.saved = SavedAccess(config, RUNTIME_SCOPE)
        if not self.saved.refresh:
            self.headers, _ = authorize(config, False, RUNTIME_SCOPE)
        self.name = None
        self.kernel = None
        self.options = {}
        self.cpu = False

    def api(self, path, body=None, *, method=None):
        if self.saved.refresh:
            self.headers = self.saved.current()
        return json.loads(
            request(
                COLAB,
                "/v1beta/" + path,
                **({"method": method} if method else {}),
                headers={**self.headers, "Content-Type": "application/json"},
                body=json.dumps(body).encode() if body is not None else None,
            )
        )

    def choose(self, create, cpu=False):
        self.cpu = cpu
        if create:
            specs = self.api("runtimespecs").get("runtimeSpecs", [])
            self.options = {
                label(s["key"]): s["key"]
                for s in specs
                if s.get("eligible") and gpu(s["key"])
            }
        else:
            items = self.api("runtimes").get("runtimes", [])
            self.options = {
                ("CPU" if cpu else label(r["runtimeSpec"])) + " • " + r["name"]: r[
                    "name"
                ]
                for r in items
                if self.matches(r["runtimeSpec"])
            }
        if not self.options:
            if cpu:
                raise TransferError("No existing Colab CPU runtime.")
            raise TransferError(
                "No eligible GPU types." if create else "No existing GPU runtime."
            )
        return {"options": list(self.options)}

    def matches(self, spec):
        return spec.get("variant") == "VARIANT_CPU" if self.cpu else gpu(spec)

    def provision(self, spec):
        ident = "axon-" + uuid.uuid4().hex[:16]
        try:
            op = self.api(
                f"runtimes?runtimeId={ident}&requestId={uuid.uuid4()}",
                {"runtimeSpec": spec},
            )
            deadline = time.monotonic() + 120
            while not op.get("done"):
                name = op["name"]
                if (
                    not re.fullmatch(r"operations/[a-zA-Z0-9_./-]+", name)
                    or ".." in name
                    or time.monotonic() >= deadline
                ):
                    raise TransferError("Unconfirmed operation.")
                time.sleep(2)
                op = self.api(name)
            if "error" in op:
                raise TransferError("Provisioning failed.")
            return "runtimes/" + ident
        except Exception as exc:
            raise TransferError(
                f"GPU creation not confirmed. Check {ident} in Colab before retrying."
            ) from exc

    def end_runtime(self, job):
        if (
            not self.name
            or job.get("confirm_end") is not True
            or job.get("runtime") != self.name
        ):
            raise TransferError("Confirm the connected Colab runtime before ending it.")
        self.connect()
        try:
            if self.api(self.name, method="DELETE") != {}:
                raise TransferError("Unexpected shutdown response.")
            remaining = self.api("runtimes").get("runtimes", [])
            if not isinstance(remaining, list) or any(
                item["name"] == self.name for item in remaining
            ):
                raise TransferError("Assignment is still listed.")
        except Exception as exc:
            raise TransferError(
                "Shutdown unconfirmed. Check active sessions in Colab."
            ) from exc
        self.name = self.kernel = None
        return {"ended": True}

    def connect(self):
        if not self.name or not re.fullmatch(r"runtimes/[A-Za-z0-9_-]+\.?", self.name):
            raise TransferError("Choose a Colab runtime first.")
        runtime = self.api(self.name)
        if runtime["name"] != self.name or not self.matches(runtime["runtimeSpec"]):
            raise TransferError("Selected Colab runtime is unavailable.")
        info = runtime["connectionInfo"]
        url = urlsplit(info["url"])
        if (
            url.scheme != "https"
            or not url.hostname
            or url.username
            or url.query
            or url.fragment
            or url.port not in (None, 443)
        ):
            raise TransferError("Unsupported runtime proxy URL.")
        self.host = url.hostname
        self.prefix = url.path.rstrip("/")
        self.proxy = {"X-Colab-Runtime-Proxy-Token": info["token"]}

    def jupyter(self, path, method="GET", body=None):
        return json.loads(
            request(
                self.host,
                self.prefix + path,
                headers={**self.proxy, "Content-Type": "application/json"},
                method=method,
                body=json.dumps(body).encode() if body is not None else None,
                limit=7_000_000,
            )
        )

    def handle(self, job):
        op = job["op"]
        if op == "end_runtime":
            return self.end_runtime(job)
        if op == "plan":
            try:
                tier = self.api("subscription")["tier"]
            except (TransferError, OSError, KeyError, ValueError):
                return {
                    "plan_error": "Could not read the plan. Check your account in Colab."
                }
            plans = {
                "SUBSCRIPTION_TIER_FREE": "Free",
                "SUBSCRIPTION_TIER_PRO": "Pro",
                "SUBSCRIPTION_TIER_PRO_PLUS": "Pro+",
            }
            return {
                "status": f"Colab plan • {plans.get(tier, 'Unknown')} • Check Colab for current compute units"
            }
        if op == "eligibility":
            assigned = self.api("runtimes").get("runtimes", [])
            specs = self.api("runtimespecs").get("runtimeSpecs", [])

            def describe(key):
                kind = key["variant"].removeprefix("VARIANT_")
                shape = key["shape"].removeprefix("SHAPE_")
                device = key.get("accelerator", "NONE")
                name = kind if device == "NONE" else f"{kind} {device}"
                return f"{name} • {shape}"

            rows = [f"Assigned • {describe(r['runtimeSpec'])}" for r in assigned]
            if not rows:
                rows.append("No assigned runtimes")
            for spec in sorted(specs, key=lambda s: not s.get("eligible")):
                state = "Eligible" if spec.get("eligible") else "Not eligible"
                rows.append(f"{state} • {describe(spec['key'])}")
            if not specs:
                rows.append("No configurations returned")
            return {"options": rows}
        if op == "existing_cpu":
            return self.choose(False, cpu=True)
        if op in ("existing", "specs"):
            return self.choose(op == "specs")
        if op in ("attach", "create"):
            item = self.options.pop(job["choice"])
            if op == "create":
                if not isinstance(item, dict) or job.get("confirm_cost") is not True:
                    raise TransferError("GPU cost confirmation required.")
                self.name = self.provision(item)
            elif isinstance(item, str):
                self.name = item
            else:
                raise TransferError("Invalid runtime selection.")
            self.options.clear()
            self.connect()
            return {"runtime": self.name}
        self.connect()
        if op in ("directory", "fetch"):
            try:
                return self.read_file(job)
            except TransferError as exc:
                if not job.get("browser"):
                    raise
                return {"file_error": str(exc)}
        return self.write_or_run(job)

    def read_file(self, job):
        op = job["op"]
        if op == "directory":
            folder = job["path"]
            url = runtime_path(folder) if folder else "/api/contents"
            data = self.jupyter(url + "?type=directory&content=1")
            if data.get("type") != "directory" or not isinstance(
                data.get("content"), list
            ):
                raise TransferError("Expected a Colab directory.")
            entries = []
            for item in data["content"]:
                name = item["name"]
                path = f"{folder}/{name}" if folder else name
                if "/" in name or item["path"] != path:
                    raise TransferError("Unexpected Colab directory entry.")
                runtime_path(path)
                if item["type"] in ("file", "directory", "notebook"):
                    entries.append(
                        {
                            "name": name,
                            "path": path,
                            "folder": item["type"] == "directory",
                        }
                    )
            entries.sort(key=lambda row: (not row["folder"], row["name"].casefold()))
            return {"entries": entries, "folder": folder}
        if op == "fetch":
            data = self.jupyter(
                runtime_path(job["path"]) + "?type=file&format=base64&content=1"
            )
            if data["format"] != "base64" or data["type"] != "file":
                raise TransferError("Expected a regular runtime file.")
            return {"data": encoded(payload("".join(data["content"].split())))}
        raise TransferError("Unknown file request.")

    def write_or_run(self, job):
        op = job["op"]
        if op == "restart":
            if not self.kernel:
                return {"status": "No Colab kernel has started yet"}
            model = self.jupyter(f"/api/kernels/{self.kernel}/restart", "POST")
            if model.get("id") != self.kernel:
                raise TransferError("Colab did not confirm the kernel restart.")
            return {"status": "Colab kernel restarted", "restarted": True}
        if op == "put":
            name = job["name"]
            if "/" in name or not name:
                raise TransferError("Upload a single tab.")
            path = "axon-" + secrets.token_hex(12) + "-" + name
            self.jupyter(
                runtime_path(path),
                "PUT",
                {
                    "type": "file",
                    "format": "base64",
                    "content": encoded(payload(job["data"])),
                },
            )
            return {"status": "Runtime file • " + path}
        if op == "run":
            if not self.kernel:
                self.kernel = file_id(
                    self.jupyter("/api/kernels", "POST", {"name": "python3"})["id"]
                )
            inline = job.get("inline") is True
            control = job.get("_control")
            started = time.monotonic()
            parts = asyncio.run(execute(self, job["code"], inline, control))
            if control is not None:
                return {
                    "outputs": parts,
                    "failed": control.failed,
                    "seconds": time.monotonic() - started,
                    "count": control.count,
                }
            if inline:
                return {"outputs": parts}
            return {"text": "".join(parts)}
        raise TransferError("Unknown Colab action.")


def plot_png(value):
    """Return only pixels from a bounded, static PNG, without remote metadata."""
    from PIL import Image, PngImagePlugin

    try:
        raw = payload("".join(value.split()))
        with Image.open(io.BytesIO(raw), formats=["PNG"]) as image:
            pixels = image.width * image.height
            if (
                not isinstance(image, PngImagePlugin.PngImageFile)
                or max(image.size) > 8192
                or pixels > 8_000_000
                or image.is_animated
            ):
                raise ValueError("Unsupported plot dimensions or animation")
            clean = image.convert("RGBA")
            clean.info.clear()
            buf = io.BytesIO()
            clean.save(buf, "PNG")
            return {"png": encoded(buf.getvalue()), "pixels": pixels}
    except (OSError, ValueError, SyntaxError, Image.DecompressionBombError) as exc:
        raise TransferError("Invalid, animated or oversized Colab PNG.") from exc


def table_preview(resource):
    """Render a bounded Jupyter data resource as inert, aligned text."""
    if not isinstance(resource, dict) or not isinstance(resource.get("schema"), dict):
        return "[Invalid table schema]"
    fields = resource["schema"].get("fields")
    data = resource.get("data")
    if not isinstance(fields, list) or not fields or not isinstance(data, list):
        return "[Invalid table data]"
    names = [field.get("name") for field in fields[:10] if isinstance(field, dict)]
    if len(names) != min(10, len(fields)) or not all(isinstance(n, str) for n in names):
        return "[Invalid table columns]"

    def cell(value):
        if isinstance(value, (dict, list)):
            return "[nested]"
        text = " ".join(str(value).split())
        return text if len(text) <= 32 else text[:31] + "…"

    rows = [[cell(n) for n in names]]
    for item in data[:30]:
        if not isinstance(item, dict):
            return "[Invalid table row]"
        rows.append([cell(item.get(n, "")) for n in names])
    widths = [max(map(len, col)) for col in zip(*rows, strict=True)]
    lines = [
        " | ".join(value.ljust(width) for value, width in zip(row, widths, strict=True))
        for row in rows
    ]
    lines.insert(1, "-+-".join("-" * w for w in widths))
    if len(data) > 30 or len(fields) > 10:
        lines.append(f"Preview of {len(data)} rows × {len(fields)} columns")
    return "\n".join(lines)


class RunControl:
    def __init__(self):
        self.stop = concurrent.futures.Future()
        self.busy = asyncio.Event()
        self.finished = False
        self.failed = False
        self.count = None

    async def interrupt(self, runtime):
        await asyncio.wrap_future(self.stop)
        await self.busy.wait()
        if self.finished:
            return
        # Only the dedicated kernel for this helper can be interrupted.
        await asyncio.to_thread(
            request,
            runtime.host,
            f"{runtime.prefix}/api/kernels/{runtime.kernel}/interrupt",
            headers=runtime.proxy,
            method="POST",
        )


async def controlled_exchange(runtime, socket, session, code, control):
    if control.stop.done():
        control.failed = True
        return ["Cancelled before execution.\n"]
    running = asyncio.create_task(exchange(socket, session, code, True, control))
    interrupt = asyncio.create_task(control.interrupt(runtime))
    try:
        done, _ = await asyncio.wait(
            (running, interrupt), return_when=asyncio.FIRST_COMPLETED
        )
        if interrupt in done or (control.stop.done() and control.busy.is_set()):
            await interrupt
        return await running
    finally:
        for task in (running, interrupt):
            task.cancel()
        await asyncio.gather(running, interrupt, return_exceptions=True)


async def execute(runtime, code, inline, control=None):
    from tornado.httpclient import HTTPRequest
    from tornado.websocket import websocket_connect

    session = uuid.uuid4().hex
    url = f"wss://{runtime.host}{runtime.prefix}/api/kernels/{runtime.kernel}/channels?session_id={session}"
    socket = await websocket_connect(
        HTTPRequest(url, headers=runtime.proxy, follow_redirects=False),
        max_message_size=LIMIT,
    )
    try:
        async with asyncio.timeout(300):
            if control is not None:
                return await controlled_exchange(
                    runtime, socket, session, code, control
                )
            return await exchange(socket, session, code, inline)
    except TimeoutError as exc:
        raise TransferError(
            "GPU output timed out. Execution may still be running in Colab."
        ) from exc
    finally:
        socket.close()


async def exchange(socket, session, code, inline=False, control=None):
    mid = uuid.uuid4().hex
    header = {
        "msg_id": mid,
        "session": session,
        "username": "axon",
        "msg_type": "execute_request",
        "date": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "version": "5.3",
    }
    content = {
        "code": code,
        "silent": False,
        "store_history": True,
        "user_expressions": {},
        "allow_stdin": False,
        "stop_on_error": True,
    }
    await socket.write_message(
        json.dumps(
            {
                "header": header,
                "parent_header": {},
                "channel": "shell",
                "metadata": {},
                "content": content,
            }
        )
    )
    idle = done = False
    output = []
    pixels = 0
    plot_bytes = 0
    total = 0
    while not (idle and done):
        raw = await socket.read_message()
        if raw is None:
            raise TransferError("Runtime disconnected. Execution may continue.")
        if isinstance(raw, bytes):
            start = int.from_bytes(raw[4:8], "big")
            end = int.from_bytes(raw[8:12], "big") if start > 8 else len(raw)
            raw = raw[start:end]
        msg = json.loads(raw)
        if msg["parent_header"].get("msg_id") != mid:
            continue
        kind = msg["header"]["msg_type"]
        body = msg["content"]
        if kind == "execute_reply":
            done = True
            if control is not None:
                control.finished = True
                control.failed = body["status"] != "ok"
                control.count = body.get("execution_count")
            if body["status"] != "ok":
                name = body.get("ename", "Execution failed")
                hint = {
                    "NameError": "Run the cell that defines this name first.",
                    "ModuleNotFoundError": "Check the package in the connected Colab runtime.",
                    "KeyboardInterrupt": "Execution interrupted. Later cells were not run.",
                    "FileNotFoundError": "Check Files → Colab for the remote path.",
                }.get(name)
                output.append(
                    f"\n{name}: {body.get('evalue', '')}"
                    + (f"\n{hint}" if hint and control else "")
                )
        elif (
            kind == "status"
            and body["execution_state"] == "busy"
            and control is not None
        ):
            control.busy.set()
        elif kind == "status" and body["execution_state"] == "idle":
            idle = True
            if control is not None:
                control.finished = True
        elif kind == "stream":
            output.append(body["text"])
        elif kind in ("display_data", "execute_result"):
            data = body["data"]
            if inline and isinstance(data.get("image/png"), str):
                try:
                    if pixels >= 16_000_000 or plot_bytes >= LIMIT:
                        raise TransferError("Colab cell plot limit exceeded.")
                    plot = plot_png(data["image/png"])
                    pixels += plot["pixels"]
                    plot_bytes += len(plot["png"])
                    if pixels > 16_000_000 or plot_bytes > LIMIT:
                        raise TransferError("Colab cell plot limit exceeded.")
                    output.append(plot)
                except TransferError as exc:
                    output.append(f"[Plot omitted: {exc}]\n")
            elif control is not None and "application/vnd.dataresource+json" in data:
                output.append(
                    table_preview(data["application/vnd.dataresource+json"]) + "\n"
                )
            else:
                output.append(data.get("text/plain", "[Rich output omitted]") + "\n")
        elif kind == "clear_output":
            output.clear()
        total += len(raw)
        if total > LIMIT:
            raise TransferError("Runtime output exceeds limit. Execution may continue.")
    return output


def run_reply(session, job):
    try:
        reply = session.handle(job)
    except TransferError as exc:
        reply = {"error": str(exc)}
    except Exception:
        reply = {
            "error": "Colab execution failed. Check the running kernel before retrying."
        }
    print(json.dumps(reply), flush=True)


def serve():
    with concurrent.futures.ThreadPoolExecutor(max_workers=1) as executor:
        serve_requests(executor)


def serve_requests(executor):
    session = None
    current = None
    control = None
    pending = None
    for line in sys.stdin:
        try:
            job = json.loads(line)
            if job["op"] == "interrupt":
                if control and current == job["run_id"] and not control.stop.done():
                    try:
                        control.stop.set_result(True)
                    except concurrent.futures.InvalidStateError:
                        if not control.stop.cancelled():
                            raise
                continue
            if pending is not None:
                pending.result()
                pending = control = None
            if session is None:
                session = DriveSync(job.get("id")) if job["op"] == "sync" else Runtime()
            if job["op"] == "run" and job.get("inline") and "run_id" in job:
                current = job["run_id"]
                control = RunControl()
                job["_control"] = control
                pending = executor.submit(run_reply, session, job)
                continue
            print(json.dumps(session.handle(job)), flush=True)
        except TransferError as error:
            print(json.dumps({"error": str(error)}), flush=True)
            return
        except Exception:
            print(
                json.dumps(
                    {
                        "error": "Session failed. Check Google access and remote state before retrying."
                    }
                ),
                flush=True,
            )
            return


if __name__ == "__main__":
    serve()
