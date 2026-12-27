"""Local v1 JSON-lines bridge. The main thread exclusively owns all ZMQ sockets."""

import json
import os
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from pathlib import Path
from queue import Empty, Full, Queue

from jupyter_client import KernelManager

OUTPUTS = {
    "stream",
    "display_data",
    "execute_result",
    "error",
    "update_display_data",
    "clear_output",
}
MIME = "application/vnd.axon+json"


def emit(event, **fields):
    print(json.dumps(dict(v=1, event=event, **fields), allow_nan=False), flush=True)


def venv_base_python(python):
    if os.name != "nt":
        return None
    exe = Path(python)
    cfg = exe.parent.parent / "pyvenv.cfg"
    if not cfg.is_file():
        return None
    values = {}
    for line in cfg.read_text(errors="replace").splitlines():
        key, sep, value = line.partition("=")
        if sep:
            values[key.strip().lower()] = value.strip()
    candidates = []
    if values.get("executable"):
        candidates.append(Path(values["executable"]))
    if values.get("home"):
        candidates.append(Path(values["home"]) / "python.exe")
    for candidate in candidates:
        if candidate.is_file() and candidate.resolve() != exe.resolve():
            return candidate
    return None


class Bridge:
    def __init__(self):
        self.work = Queue(64)
        self.signals = Queue(16)
        self.dead = threading.Event()
        self.km = None
        self.client = None
        self.directory = None
        self.plot_style = None
        self.loaded = False
        self.cancel = False

    def read(self):
        try:
            for line in sys.stdin:
                try:
                    msg = json.loads(line)
                    if (
                        not isinstance(msg, dict)
                        or msg.get("v") != 1
                        or msg.get("cmd")
                        not in (
                            "run",
                            "inspect",
                            "compare",
                            "audit",
                            "ml",
                            "variables",
                            "interrupt",
                            "restart",
                            "input",
                            "stop",
                        )
                    ):
                        raise ValueError("Invalid v1 request")
                    if msg["cmd"] == "stop":
                        break
                    dest = (
                        self.signals
                        if msg["cmd"] in ("interrupt", "input", "restart")
                        else self.work
                    )
                    dest.put_nowait(msg)
                except (ValueError, Full) as exc:
                    emit("warning", message=str(exc) or "Queue full")
        finally:
            self.dead.set()

    def start(self, python):
        if self.km:
            return
        emit("starting")
        self.directory = tempfile.TemporaryDirectory(prefix="axon-")
        base = self.directory.name
        if os.name == "nt":
            transport, ip, connection_file = (
                "tcp",
                "127.0.0.1",
                os.path.join(base, "connection.json"),
            )
        else:
            transport, ip, connection_file = (
                "ipc",
                base + "/socket",
                base + "/connection.json",
            )
        self.km = KernelManager(
            transport=transport,
            ip=ip,
            connection_file=connection_file,
            cache_ports=False,
        )
        spec = self.km.kernel_spec
        if spec is None:
            raise RuntimeError(
                "No Python kernelspec available in the AXON bridge environment."
            )
        env = dict(
            os.environ,
            MPLBACKEND="module://matplotlib_inline.backend_inline",
            PYTHONSAFEPATH="1",
        )
        command = [python]
        base = venv_base_python(python)
        if base is not None:
            command = [str(base)]
            env["__PYVENV_LAUNCHER__"] = str(python)
        if os.name == "nt":
            # interrupt_main queues SIGINT but does not wake Windows time.sleep.
            # Keep Jupyter's event delivery and change only the kernel-side callback.
            command.extend(
                [
                    "-c",
                    "import functools, runpy, signal; "
                    "from ipykernel import parentpoller; "
                    "parentpoller.interrupt_main = functools.partial(signal.raise_signal, signal.SIGINT); "
                    "runpy.run_module('ipykernel_launcher', run_name='__main__', alter_sys=True)",
                ]
            )
        else:
            command.extend(["-m", "ipykernel_launcher"])
        spec.argv = [*command, "-f", "{connection_file}"]
        prefix = Path(python).parent.parent
        if (prefix / "pyvenv.cfg").is_file():
            env["VIRTUAL_ENV"] = str(prefix)
            bin_dir = prefix / ("Scripts" if os.name == "nt" else "bin")
            env["PATH"] = str(bin_dir) + os.pathsep + env.get("PATH", "")
        else:
            env.pop("VIRTUAL_ENV", None)
        self.km.start_kernel(
            stdout=subprocess.DEVNULL,
            stdin=subprocess.DEVNULL,
            env=env,
            **(
                {"creationflags": subprocess.CREATE_NO_WINDOW}
                if os.name == "nt"
                else {}
            ),
        )
        self.client = self.km.client()
        self.client.start_channels()
        self.client.wait_for_ready(timeout=25)
        emit("ready", pid=getattr(self.km.provisioner, "pid", None))

    def close(self):
        km, client, directory = self.km, self.client, self.directory
        self.km = self.client = self.directory = None
        self.plot_style = None
        self.loaded = False
        try:
            if client is not None:
                client.stop_channels()
        finally:
            try:
                if km is not None and km.has_kernel:
                    km.shutdown_kernel(now=True)
            finally:
                if directory is not None:
                    directory.cleanup()

    def signal(self):
        if self.dead.is_set():
            raise SystemExit
        while not self.signals.empty():
            m = self.signals.get_nowait()
            if m["cmd"] == "input":
                if self.client is not None:
                    self.client.input(m["text"])
            else:
                while not self.work.empty():
                    self.work.get_nowait()
                self.cancel = True
                if m["cmd"] == "restart":
                    raise InterruptedError
                if self.km:
                    self.km.interrupt_kernel()
                emit("cancelled")

    def execute(self, code, key=None):
        c, km = self.client, self.km
        if c is None or km is None:
            raise RuntimeError("Kernel is not connected. Run again to restart.")
        internal = key is None
        mid = c.execute(
            code,
            silent=internal,
            store_history=not internal,
            allow_stdin=not internal,
            stop_on_error=False,
        )
        reply = None
        idle = False
        result = None
        remaining = 32 * 1024 * 1024
        messages = 0
        truncated = False
        check = time.monotonic()
        while not idle or reply is None:
            self.signal()
            if time.monotonic() - check > 0.4:
                check = time.monotonic()
                if not km.is_alive():
                    raise RuntimeError(
                        "Kernel exited. Run again to start a fresh kernel."
                    )
            if reply is None and c.shell_channel.msg_ready():
                msg = c.get_shell_msg()
                if msg["parent_header"].get("msg_id") == mid:
                    reply = msg["content"]
            if c.stdin_channel.msg_ready():
                msg = c.get_stdin_msg()
                if msg["parent_header"].get("msg_id") == mid:
                    emit("prompt", key=key, **msg["content"])
            try:
                msg = c.get_iopub_msg(timeout=0.03)
            except Empty:
                continue
            if msg["parent_header"].get("msg_id") != mid:
                continue
            kind, data = msg["msg_type"], msg["content"]
            if kind == "status" and data["execution_state"] == "idle":
                idle = True
            elif internal:
                if kind == "display_data":
                    result = data["data"].get(MIME)
            elif kind in OUTPUTS and not truncated:
                messages += 1
                remaining -= len(json.dumps(data))
                if remaining < 0 or messages > 4096:
                    truncated = True
                    emit(
                        "output",
                        key=key,
                        output={
                            "output_type": "stream",
                            "name": "stderr",
                            "text": "\nAXON stopped capturing output at the 32 MiB or 4,096 message limit. Save larger results from Python.\n",
                        },
                    )
                else:
                    emit("output", key=key, output=dict(data, output_type=kind))
        if internal and reply["status"] != "ok":
            if reply.get("ename") == "ModuleNotFoundError" and "torch" in reply.get(
                "evalue", ""
            ):
                raise ValueError(
                    "Neural Lens recording needs PyTorch. Choose a Python environment with torch installed or use Run."
                )
            raise ValueError(reply.get("ename", "") + ": " + reply.get("evalue", ""))
        return result if internal else reply

    def lens(self, m):
        if not self.loaded:
            src = Path(__file__).with_name("lens.py").read_text()
            ml = Path(__file__).with_name("ml.py").read_text()
            training = Path(__file__).with_name("training.py").read_text()
            self.execute(
                "get_ipython()._axon={'__name__':'_axon','_training':__import__('types').ModuleType('_training')}\n"
                "get_ipython()._axon['_ml']=__import__('types').ModuleType('_ml')\n"
                f"exec({ml!r},vars(get_ipython()._axon['_ml']))\n"
                f"exec({training!r},vars(get_ipython()._axon['_training']))\n"
                f"exec({src!r},get_ipython()._axon)"
            )
            self.loaded = True
        return self.execute(
            f"get_ipython()._axon['request'](get_ipython().user_ns,{m!r})"
        )

    def plots(self, palette):
        if self.plot_style == palette:
            return
        if self.plot_style is None:
            source = Path(__file__).with_name("plots.py").read_text()
            self.execute(
                "import importlib.util as _au\n_axon_plots={}\n"
                "if _au.find_spec('matplotlib'):\n"
                " get_ipython().run_line_magic('matplotlib','inline')\n"
                f" exec({source!r},_axon_plots)\n"
                "del _au"
            )
        self.execute(
            f"if _axon_plots: _axon_plots['configure'](get_ipython(),{palette!r})"
        )
        self.plot_style = palette

    def handle(self, m):
        key = m["key"]
        self.cancel = False
        self.start(m["python"])
        if m["cmd"] != "run":
            try:
                data = self.lens(m)
                if data is None and m.get("call_only"):
                    return
                if data is None:
                    raise ValueError("No data returned by the kernel.")
            except ValueError as exc:
                if m["cmd"] == "variables":
                    raise
                data = {
                    "object": {"name": m.get("name", "Comparison"), "error": str(exc)}
                }
            if m["cmd"] == "ml" and "object" in data:
                data = {"ml": data["object"]}
            emit("lens", key=key, data=data)
            return
        palette = m.get("plot_style", "ember")
        try:
            self.plots(palette)
        except ValueError as exc:
            emit("plot_warning", message="Plot setup failed • " + str(exc))
        mode = m.get("mode", "normal")
        tracing = mode in ("visualize", "inspect", "metrics")
        if tracing:
            try:
                self.lens(
                    dict(
                        cmd="begin",
                        mode=mode,
                        intent=m.get("intent"),
                        limit=m.get("limit", 2048),
                        budget=m.get("budget", 512),
                    )
                )
            except ValueError as exc:
                # No cell ran. Clear stale replay and surface the setup error
                # in Lens before the normal warning stops the queue.
                emit(
                    "lens",
                    key=key,
                    data={"mode": mode, "trace": [], "failure": str(exc)},
                )
                raise
        emit("busy", key=key, mode=mode)
        reply = {}
        start = time.perf_counter()
        try:
            reply = self.execute(m["code"], key)
        finally:
            duration = time.perf_counter() - start
            if (
                tracing
                and self.km is not None
                and self.km.is_alive()
                and not self.dead.is_set()
            ):
                try:
                    data = self.lens(
                        {
                            "cmd": "end",
                            "code": m["code"],
                            "ok": reply.get("status") == "ok",
                        }
                    )
                    if not data:
                        raise ValueError("The kernel did not return recording data.")
                    if reply.get("status") != "ok":
                        data["failure"] = (
                            reply.get("ename", "Interrupted")
                            + " "
                            + reply.get("evalue", "")
                        )
                    emit("lens", key=key, data=data)
                except ValueError as exc:
                    emit(
                        "lens",
                        key=key,
                        data={"mode": mode, "trace": [], "failure": str(exc)},
                    )
        if mode == "normal" and m.get("lens_open") and reply["status"] != "ok":
            emit(
                "lens",
                key=key,
                data={
                    "object": {
                        "name": reply.get("ename", "Execution stopped"),
                        "error": reply.get("evalue", "Check the cell output."),
                    }
                },
            )
        emit(
            "done",
            key=key,
            count=reply.get("execution_count"),
            status=reply["status"],
            seconds=duration,
        )
        if (
            not self.cancel
            and m.get("lens_open")
            and mode == "normal"
            and reply["status"] == "ok"
        ):
            try:
                data = self.lens(
                    {"cmd": "watch", "code": m["code"], "watch": m.get("watch")}
                )
            except ValueError as exc:
                data = {"object": {"name": "Watch", "error": str(exc)}}
            if data:
                emit("lens", key=key, data=data)
        if not self.cancel and m.get("refresh"):
            emit("lens", key=key, data=self.lens({"cmd": "variables"}))

    def run(self):
        threading.Thread(target=self.read, daemon=True).start()
        try:
            while not self.dead.is_set():
                try:
                    self.signal()
                    try:
                        m = self.work.get(timeout=0.1)
                    except Empty:
                        if self.km and not self.km.is_alive():
                            raise RuntimeError("Kernel exited. Run again to restart.")
                        continue
                    self.handle(m)
                except InterruptedError:
                    self.close()
                    emit("reset")
                except ValueError as exc:
                    emit("warning", message=str(exc))
                except Exception as exc:
                    traceback.print_exc()
                    self.close()
                    emit(
                        "crash",
                        message=str(exc)
                        + " Check that the selected Python has ipykernel.",
                    )
        finally:
            self.close()


if __name__ == "__main__":
    Bridge().run()
