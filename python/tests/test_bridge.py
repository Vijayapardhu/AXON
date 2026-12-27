import json
import queue
import subprocess
import sys
import threading
from pathlib import Path

import psutil
import pytest


@pytest.fixture
def kernel(tmp_path):
    p = subprocess.Popen(
        [
            sys.executable,
            "-X",
            "utf8",
            "-u",
            "-I",
            str(Path(__file__).parents[1] / "bridge.py"),
        ],
        cwd=tmp_path,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        bufsize=0,
    )
    lines = queue.Queue()

    def read_stdout():
        for line in p.stdout:
            lines.put(line)
        lines.put(None)

    threading.Thread(target=read_stdout, daemon=True).start()

    def send(cmd="run", code="", **kw):
        p.stdin.write(
            (
                json.dumps(
                    dict(
                        cmd=cmd,
                        code=code,
                        key="x",
                        v=1,
                        python=sys.executable,
                        **kw,
                    ),
                    ensure_ascii=False,
                )
                + "\n"
            ).encode()
        )
        p.stdin.flush()

    def until(event="done"):
        out = []
        while True:
            try:
                line = lines.get(timeout=40)
            except queue.Empty:
                pytest.fail(f"bridge timed out: {out}")
            assert line is not None, out
            item = json.loads(line)
            out.append(item)
            if item["event"] == event:
                return out
            assert item["event"] not in ("warning", "crash"), out

    try:
        yield send, until
    finally:
        p.stdin.close()
        p.wait(12)
        assert p.returncode == 0


def test_real(kernel):
    send, until = kernel
    send(code="x=41")
    assert until()[-1]["count"] == 1
    send(code="print(x+1)")
    assert until()[1]["output"]["text"].strip() == "42"
    send(code="import matplotlib.pyplot as plt; plt.plot([x,0]); plt.show()")
    assert any("image/png" in a.get("output", {}).get("data", {}) for a in until())
    send(code="print(input('Number?'))")
    until("prompt")
    send("input", text="seven")
    assert "seven" in str(until())
    send(code="import time; time.sleep(90)")
    until("busy")
    import time

    time.sleep(0.25)
    send("interrupt")
    assert "KeyboardInterrupt" in str(until())
    send("restart")
    until("reset")
    send(code="x")
    events = until()
    pid = next(e["pid"] for e in events if e["event"] == "ready")
    assert "NameError" in str(events)
    send(code="import os;os._exit(2)")
    until("crash")
    assert not psutil.pid_exists(pid)
    send(code="2+2")
    assert until()[-1]["status"] == "ok"


def test_unicode_stdio(kernel):
    send, until = kernel
    send(code="π = 'café 漢字'; print(π)")
    texts = [e["output"]["text"] for e in until() if e.get("event") == "output"]
    assert any("café 漢字" in text for text in texts)


def test_lens(kernel):
    send, until = kernel
    src = json.loads(
        (Path(__file__).parents[2] / "examples/makemore.ipynb").read_text()
    )["cells"][1]["source"]
    send(code="".join(src), mode="visualize")
    data = next(e["data"] for e in until() if e["event"] == "lens")
    assert len([e for e in data["trace"] if e["phase"] == "update"]) == 5
    send("inspect", name="W1", grad=True)
    assert until("lens")[-1]["data"]["object"]["shape"] == [30, 100]


def test_no_auto_trace_and_output_messages(kernel):
    send, until = kernel
    send(code="import sys;print('_axon' in globals(), 'torch' in sys.modules)")
    assert "False False" in str(until())
    send(
        code="from IPython.display import display, clear_output\na=display(1,display_id=True)\na.update(2)\nclear_output(wait=True)\nprint(3)"
    )
    events = until()
    assert [e["output"]["output_type"] for e in events if e["event"] == "output"] == [
        "display_data",
        "update_display_data",
        "clear_output",
        "stream",
    ]


def test_plot_metadata_and_style(kernel):
    send, until = kernel
    send(
        code="""import matplotlib.pyplot as plt, seaborn as sns
fig, (left, right) = plt.subplots(1, 2)
sns.lineplot(x=[1,2,3], y=[3,2,1], ax=left)
left.set_xlabel("train step")
right.semilogy([1,2,3],[10,20,30])
print(left.lines[0].get_color())
plt.show()"""
    )
    events = until()
    assert events[-1]["status"] == "ok", str(events)[:1500]
    assert "#ff812f" in str(events)[:500]
    plot = next(
        a["output"]
        for a in events
        if "image/png" in a.get("output", {}).get("data", {})
    )
    meta = plot["metadata"]["image/png"]
    assert meta["width"] > 500 and meta["height"] > 100
    axes = meta["axon_axes"]
    assert len(axes) == 2
    assert axes[0]["labels"][0] == "train step"
    assert axes[1]["log"] == [False, True]
    assert axes[0]["bounds"][2] < axes[1]["bounds"][0]
    send(code="plt.rcParams['lines.linewidth']=3.8")
    until()
    send(code="print(plt.rcParams['lines.linewidth'])")
    assert "3.8" in str(until())
    send(code="print(plt.rcParams['lines.linewidth'])", plot_style=False)
    assert "3.8" not in str(
        [e["output"] for e in until() if e.get("event") == "output"]
    )


def test_gradient_comparison_replaces_loss(kernel):
    send, until = kernel
    send(
        code="""import torch
log_probs = torch.tensor([1., 2., 3.], requires_grad=True)
loss = log_probs.square().sum()
loss.backward()
dlogprobs = 2 * log_probs.detach()
calls = 0
def verify(label, manual, ref):
    global calls
    calls += 1
    return torch.allclose(ref.grad, manual)
"""
    )
    until()
    send("inspect", name="loss")
    assert until("lens")[-1]["data"]["object"]["graph"]
    call = "verify('log_probs', dlogprobs, log_probs)"
    send("inspect", name="verify", context=call)
    assert until("lens")[-1]["data"]["object"]["comparisons"][0]["exact"]
    send(code="assert calls == 0\ndlogprobs[1] += .25\n" + call, mode="visualize")
    events = until()
    data = next(e["data"] for e in events if e["event"] == "lens")
    assert "loss" not in data["metrics"]
    assert data["comparisons"][0]["index"] == [1]
    assert any(e.get("line") == 2 for e in data["trace"]), str(data["trace"])[:200]
    send(code=call, lens_open=True, watch={"name": "loss"})
    until()
    assert until("lens")[-1]["data"]["object"]["comparisons"][0]["mismatches"] == 1
    send("inspect", name="unknown()")
    assert "error" in until("lens")[-1]["data"]["object"]
    send(code="assert calls == 2\nvalidation_score = 0.85", mode="metrics")
    assert next(e["data"] for e in until() if e["event"] == "lens")["metrics"] == {
        "validation_score": 0.85
    }
    send(code="torch.ones(2,3) @ torch.ones(4,2)", mode="visualize")
    events = until()
    assert events[-1]["status"] == "error"
    data = next(e["data"] for e in events if e["event"] == "lens")
    assert data["failure"] and data["trace"][-1]["error"]
    send(code="assert calls == 2")
    assert until()[-1]["status"] == "ok"


def test_real_training_and_syntax_error(kernel):
    send, until = kernel
    send(
        code="""import torch
from torch import nn
torch.manual_seed(22)
encoder = nn.Sequential(nn.Conv2d(3, 4, 3), nn.ReLU(),nn.AdaptiveAvgPool2d(1),nn.Flatten())
head = nn.Linear(4, 2)
batch = torch.randn(8, 3, 12, 12)
opt = torch.optim.AdamW(head.parameters(),lr=0.001)
"""
    )
    assert until()[-1]["status"] == "ok"
    send(
        code="""scores=head(encoder(batch))
objective=nn.functional.cross_entropy(scores, torch.arange(8)%2)
objective.backward()
opt.step()
""",
        mode="visualize",
    )
    events = until()
    data = next(e["data"] for e in events if e["event"] == "lens")
    assert events[-1]["status"] == "ok"
    assert data["metrics"]["objective"] > 0
    gap = next(f for f in data["findings"] if f["kind"] == "optimizer_gap")
    assert "encoder.0.weight" in gap["message"]
    assert data["trace"][gap["step"]]["line"] == 1
    send(code="x = )", lens_open=True)
    failure = until()
    assert failure[-1]["status"] == "error"
    assert (
        next(e["data"] for e in failure if e["event"] == "lens")["object"]["name"]
        == "SyntaxError"
    )
    send(code="assert scores.shape == (8,2)")
    assert until()[-1]["status"] == "ok"


def test_training_kernel(kernel):
    send, until = kernel
    send(
        code="""import torch
pipe = torch.nn.Linear(2, 4)
up = torch.optim.Adam(pipe.parameters(), lr=.04)
batch = torch.arange(12.).reshape(6,2)
ids = torch.arange(6) % 4
"""
    )
    assert until()[-1]["status"] == "ok"
    send(
        code="""for tick in range(3):
    up.zero_grad()
    scores = pipe(batch)
    prediction = scores.softmax(0)
    payoff = -torch.nn.functional.cross_entropy(scores, ids)
    payoff.backward()
    up.step()
    up.zero_grad()""",
        mode="visualize",
        intent={
            "objective": "max payoff",
            "prediction": "prediction -1 * 4",
            "ownership": "up pipe",
        },
    )
    reply = next(e["data"] for e in until() if e["event"] == "lens")
    assert not reply["notice"]
    assert len(reply["steps"]) == 3
    for step in reply["steps"]:
        assert step["groups"][0]["params"]["pipe.weight"]["norm"] > 0
        assert step["targets"][0]["name"] == "payoff"
    assert {i["kind"] for i in reply["findings"]} == {
        "objective_direction",
        "class_axis",
        "normalization_mismatch",
    }
    send("audit", names=["batch", "ids", "batch", "ids"])
    audit = until("lens")[-1]["data"]["audit"]
    assert audit["splits"][1]["overlap"] == 6
    send("audit", names=["batch.zero_()"])
    assert "error" in until("lens")[-1]["data"]["audit"]
    send(code="print(batch.sum().item())")
    assert "66.0" in str(until())


def test_ml_without_torch(kernel):
    send, until = kernel
    send(
        code="""import sys, numpy as np
from sklearn.pipeline import make_pipeline
from sklearn.preprocessing import StandardScaler
from sklearn.linear_model import LogisticRegression
X = np.arange(60).reshape(-1,3)
y = np.arange(20) % 2
model = make_pipeline(StandardScaler(), LogisticRegression()).fit(X,y)
pred = model.predict(X)
""",
        refresh=True,
    )
    assert until()[-1]["status"] == "ok"
    variables = until("lens")[-1]["data"]["variables"]
    assert any(v["name"] == "model" and v["ml_kind"] == "model" for v in variables)
    send("inspect", name="model")
    assert until("lens")[-1]["data"]["object"]["steps"][1]["inputs"] == 3
    send("ml", name="model", path=[1])
    assert until("lens")[-1]["data"]["ml"]["status"] == "Fitted"
    send("ml", name="X")
    assert until("lens")[-1]["data"]["ml"]["preview"][0] == [0, 1, 2]
    send("ml", task="classification", names=["y", "pred", "X"], cell=[0, 1])
    assert until("lens")[-1]["data"]["ml"]["examples"]
    send("ml", name="model.fit(X,y)")
    assert "error" in until("lens")[-1]["data"]["ml"]
    send(code="assert 'torch' not in sys.modules and len(In)==3")
    assert until()[-1]["status"] == "ok"


def test_visualize_network_with_comparison_and_partial_failure(kernel):
    send, until = kernel
    send(
        code="""import torch
projection = torch.nn.Linear(7, 4)
samples = torch.randn(2, 7)"""
    )
    until()
    send(
        code="""embedding = projection(samples)
left = torch.sin(embedding)
right = torch.sigmoid(embedding)
(left * right).mean().backward()
torch.allclose(left, right)""",
        mode="visualize",
        limit=384,
        budget=256,
    )
    data = next(e["data"] for e in until() if e["event"] == "lens")
    assert data["mode"] == "visualize"
    assert data["comparisons"][0]["left"] == "left"
    layer = next(e for e in data["trace"] if e["phase"] == "layer")
    assert layer["output"]["gradient_snapshot"]["shape"] == [2, 4]
    send(
        code="scores = projection(samples)\nraise ValueError('after forward')",
        mode="visualize",
    )
    data = next(e["data"] for e in until() if e["event"] == "lens")
    assert data["mode"] == "visualize" and "after forward" in data["failure"]
    assert any(e["phase"] == "layer" for e in data["trace"])
    send(code="def later(x): return projection(x)", mode="visualize")
    data = next(e["data"] for e in until() if e["event"] == "lens")
    assert data["mode"] == "visualize" and data["trace"] == []
