# AXON 0.1.0 development report

## Windows dialogs, launch and installer preview

The native editor smoke reproduced an outside click leaving Color theme open
over Settings. It now checks inside clicks, topmost dismissal, Settings closure
and a custom accent. The original executable used PE subsystem 3. The release
and Setup.exe now use x64 GUI subsystem 2. The release created an AXON window
in an isolated workspace and closed cleanly. UI smoke builds retain console logs.

Clippy passed, 60 Rust tests passed and 10 real bridge tests passed, including
interrupt and restart. Windows Installer verified the preview MSI. Its 21 files
and two shortcut records were enumerated. The setup resources matched the MSI,
uv and Python project inputs. The eight examples matched the Git archive.
No installation, UAC, download, shortcut creation, upgrade or removal was tested
on a live system. The executables are unsigned.

## Phase 7 live checks and Phase 8 Windows onboarding

AXON's helpers reported the Free plan and listed two entries in /content on an existing CPU.
Google rejected a second CPU with TOO_MANY_ACTIVE_RUNTIMES. Assignments stayed unchanged.
Shutdown has simulated coverage only. One synthetic Drive notebook synced both ways,
rejected a stale write and preserved revision 4 on local readback.

In an isolated Windows build, Clippy passed and 60 Rust tests passed.
The editor smoke selected all three lessons through Commands and checked unsaved
tabs with empty queues. Cancelling guided setup in a staged folder with spaces
created no virtual environment. A clean-machine install is still unverified.

## Phase 6 live verification and Phase 7 cloud controls

The helper attached to an existing Colab CPU and started a fresh kernel.
Sequential synthetic cells returned 45 and 90. Interrupt raised
KeyboardInterrupt, then the previous value was still 45. Restart cleared
the variable, the next calculation returned 285 and Matplotlib delivered
a 229,628-pixel PNG. The live test used helper requests. The native Run all
queue was tested separately with fixtures. No assignment was created or ended.

Phase 7 adds connection duration, plan lookup, explicit runtime termination,
the /content starting folder and revision-aware Drive status. All 43 offline
cloud tests passed. Plan lookup and termination used simulated responses.
The new Drive controls still need a disposable live sync test.

## Colab execution controls on Windows

All 41 offline cloud tests passed. A local Jupyter kernel behind a test
adapter returned 45 and 90 in successive cells. Interrupt produced
KeyboardInterrupt and preserved 45. Restart cleared that variable, producing
NameError, and the next calculation returned 285. The Windows UI smoke used
synthetic replies for queue cancellation, edited cells, restart and errors.
Live Colab control requests remain unverified.

## Student workflow review

The Windows app displayed Offline alongside a completed Colab cell and
showed a Matplotlib figure description instead of a plot. The helper kept
only plain text. The review build distinguishes cloud and local controls,
labels unsaved cloud copies and passes bounded static PNGs to the notebook
renderer. All 37 offline cloud tests passed. Live PNG delivery, hosted
Windows CI for this build and first-time student usability remain unverified.

## Windows cloud files and default runtime

The edit smoke checked the Drive and Colab views with fixtures, default
selection across settings reads, cancelling consent and resetting consent
on Local. Project and settings-reopen smoke checks passed. The existing
Windows SDK diagnostic 0x887A002D also appeared. Live cloud browsing and
repeated remote execution were not exercised in this change.

## Colab execution and notebook runtime selection

AXON's Python helper ran two synthetic cells on one live Tesla T4. CUDA
sum of squares for 0 through 9 returned 285 and reusing the tensor returned
45. The test assignment was removed and its absence verified. The Windows
edit smoke used a fixture for runtime selection, cancellation, inline text,
changed-source handling and switching back to Local. All 33 offline cloud
tests passed. The new selector has not driven a live assignment.

## Colab runtime eligibility on Windows

A fresh helper reused the saved runtime grant. The read-only check returned
11 configurations and one assignment. All 32 offline Drive and runtime tests
passed. No connection, allocation, execution or shutdown was attempted.

## Remembered Google sign-in on Windows

All 31 offline Drive and runtime tests passed. Separate Windows processes
saved, read and removed a synthetic Credential Manager entry. The native
edit smoke passed with cancellation checks for all three sign-in commands.
Live Google refresh across restarts remains unverified.

## Live Drive sync helper check

On one disposable Markdown notebook, Drive v3 metadata lacked a strong ETag.
Drive v2 supplied the file ETag and SHA-256 checksum. An intentionally stale
resumable upload initiation succeeded, so it could not validate media writes.
The revised helper passed initial import, idle polling, conditional upload,
readback and a second writer's edit. A stale media PUT returned HTTP 412.
Local and remote edits together stopped sync without replacing the remote
bytes. The test restored and verified the original content. Drive revision
history can still contain test edits. All 26 offline Colab tests passed.
The live test exercised the Python helper directly, outside the editor's
15-second polling loop. No GPU was requested.

## Drive sync and Colab GPU review build

On Windows, 24 offline Colab tests passed with synthetic HTTP and Jupyter
traffic. They cover separate authorization scopes, conflicting revisions,
missing or ignored preconditions, GPU eligibility and cost confirmation,
kernel reuse, plain text output and runtime transfers. The native edit smoke
also confirmed that sync and GPU cost dialogs default to Cancel. No live
Google credentials, files, GPU assignments or paid usage were involved.
The server's handling of If-Match on Drive media updates and the Colab
runtime proxy still require live verification.

## Colab notebooks via Drive · local Windows checks

The offline review build passed 60 Rust tests and 11 Drive-specific Python
tests. The tests exercise the loopback callback, PKCE, cancellation, per-file
scope, transfer limits, malformed replies and notebook metadata. Google endpoints
and the browser were simulated. No live client, account, upload or hosted
runtime was used. The editor smoke showed intermittent Markdown input and
Shift+Enter failures. No timing or assertion changes were made to those checks.

## Windows phase 5 local checks · 2026-12-27

[Phase 4 CI](https://github.com/Vijayapardhu/AXON/actions/runs/52051244135)
passed on Windows and Linux at `00a1495`. In an isolated x64 Windows checkout,
the updated `scripts/test.sh` passed formatting, Clippy, Python lint and type
checks, 58 Rust tests with none ignored and 81 Python tests (212.73 seconds).
The old script looked for Ruff under `.venv/bin` on Windows.

Separate local runs covered editing, plots, Explorer, Git, recovery, terminal,
scrolling, writing, ML and the full UI with a real kernel shutdown check.
Windows verbatim paths affected cmd.exe startup and Git comparisons. The
native picker harness selected a temporary folder and README in the AXON
process. It currently expects English dialog labels.

The release build passed. A ZIP extracted under a path containing spaces
launched with an isolated profile. The runtime reported CPU PyTorch 2.16.0,
Pyrefly 1.5.3 and Harper 3.4.0. This was a development machine. A clean-machine
install, hosted phase 5 runs and actual Windows Recycle Bin operations remain
unverified. The Linux private D-Bus picker test was not run on Windows.

## Windows phase 4 local checks · 2026-12-27

On x64 Windows, `./scripts/setup-windows.ps1` installed Python 3.13.3,
Pyrefly 1.5.3 and Harper 3.4.0 in the development workspace. The Rust
workspace passed 57 tests with `--include-ignored`, including the real Harper
server. All 81 Python tests passed in 166.69 seconds, including real kernel
interruption and PyTorch gradient comparisons. Cargo checks for all targets
and features, Rust formatting, Ruff and ty passed. Git Bash ran both
`scripts/smoke-edit.sh` and `scripts/smoke-plots.sh` successfully without
interpreter overrides.

The DirectX debug interface was unavailable (0x887A002D). Both native tests
rendered successfully. Jupyter reported unencrypted loopback TCP. The Windows
interrupt implementation depends on ipykernel's parent poller. Hosted phase 4
checks and Windows release packaging remain unverified.

## Windows PTY check · 2026-12-27

PowerShell expanded an 8.3 alias and ConPTY wrapped a long working directory.
The old search marker also matched a directory in the prompt. The Windows test
now compares canonical paths and searches for a marker containing a colon.
On Windows, the phase 3 fix passed four runs each with the default temp path,
a path containing the old marker, its short alias, a longer path with spaces
and its short alias. `cargo test --locked --workspace` passed 53 tests on
f12f121 plus the fix and 56 with local phase 4 changes. Both runs had zero
failures and one existing Harper server ignore. The original CI log lacked
screen contents. [Run 52040635018](https://github.com/Vijayapardhu/AXON/actions/runs/52040635018)
passed on Windows and Linux.

This local development release runs on the tested Arch Linux desktop. It is suitable for evaluating real notebooks on copies of your files. The complete research IDE described in the brief remains unfinished.

## Local progress check · 2026-12-25

**Save conflict risk.** Avoid editing the same file in two windows or processes. In a temporary Rust probe, two threads started together and called `axon_notebook::atomic` with the same expected bytes and different edits to an existing 1 MiB notebook. Both calls reported success in 28 of 40 trials. The file always contained one complete version, but the other edit was silently lost whenever both succeeded. The comparison and replacement in `crates/notebook/src/lib.rs` are separate operations. This probe exercised the storage API directly. It did not measure how often the desktop UI encounters the race.

The locked release build and `scripts/test.sh` passed with local IPC enabled. All 34 default Rust tests, the separate Harper server test and 78 Python tests passed. Seven synthetic CPU training workloads again matched plain PyTorch exactly. Lens detected 5 of 12 injected faults automatically and 11 with expectations. Both modes missed shuffled ratings. The data audit detected 6 of 7 corruptions.

The working tree includes untracked build inputs such as `assets/symbols.json`, `examples/classical_ml.ipynb`, `python/ml.py` and `python/training.py`. The existing Linux archive and Arch build 8 each contain seven examples and omit Harper. A clean checkout and rebuilt packages still need verification. This check did not repeat native UI smoke tests.

## Git source control · 2026-12-26

- `scripts/test.sh` passed with 47 Rust tests, one ignored and 80 Python tests. The locked release build finished in 34.79 seconds.
- The Source Control sidebar replaces the execution History list. The branch indicator, local and remote branches, commit graph, staged and unstaged files, unified diffs and notebook source comparisons use the system Git executable. Repository reads and changes run off the GPUI thread. The visible panel refreshes every three seconds. Fetch, pull and push require a user action.
- Five Git integration tests exercised temporary repositories with literal filenames, renames, partial staging, concurrent index changes, source and JSON notebook views, branch comparisons, conflicts, merge parents and detached HEAD. A temporary bare remote covered publishing, tracking, fetch, fast-forward pull and refusal of diverged history.
- The native Git smoke test opened Source Control with Ctrl+Shift+G and showed three branches, three commits, one staged file and two unstaged files. It opened file and commit diffs, staged and committed with Ctrl+Enter, created a branch, blocked a switch with a dirty editor and reloaded a clean editor on switch. No notebook kernel started. The project, chooser, edit and nine-stage ML checks also passed.
- The graph loads 60 commits at a time up to 600. The diff preview caps Git output at 8 MiB, 40,000 lines and 1,024 characters per line. Notebook source comparisons inherit the recovery preview limits. Remote authentication against a hosted service remains untested. Hunk staging, a visual merge editor and stash management remain open.

## Notebook math · 2026-12-26

- Markdown cells use 16 px body text. The isolated MathText worker renders STIX at twice the displayed resolution, with separate cache entries for inline and display math. Display equations use full-size outer fractions. Matrix columns share widths and row baselines, and `matrix`, `bmatrix` and `pmatrix` have distinct delimiters.
- Native 1280 × 800 window captures covered inline scripts, a softmax fraction, aligned updates, a boxed loss and matrices. `scripts/smoke-edit.sh` round-tripped two temporary notebooks with matching JSON and verified typing and undo in a math cell without starting a kernel. `scripts/smoke-writing.sh` passed in split preview. `scripts/test.sh` passed with 42 Rust tests, one ignored and 80 Python tests. The locked release build passed.
- The renderer supports a MathText subset. Nested matrices and arbitrary LaTeX packages remain unsupported. Cold previews can briefly show a placeholder while the worker builds the image.

## Build and launch

From the checkout, run `./scripts/setup.sh`, then `cargo run --release`. On this workstation the private environment and release binary have already been built. For the manual PyTorch workflow run `target/release/axon examples/makemore.ipynb`, select the first code cell and press Ctrl+Shift+V. Autosave is on. Use a copy to keep the sample unchanged.

See [README](README.md) for Linux dependencies, environment selection, commands, recovery and removal. The [architecture notes](docs/architecture.md) describe design choices and [the roadmap](ROADMAP.md) lists remaining work.

## Delivered

- Notebook cells span the available editor pane. Code and output scroll together. Input height follows visual rows after wrapping or folding. Cells over 512 displayed rows retain an inner scrollbar to limit rendering work.

- Notebook editors retain keyboard focus on pointer input. Markdown has explicit Edit and Preview controls. The outline and minimap can reveal distant cells before their heights have been measured.
- Nearby Markdown previews are prepared on open. AXON keeps up to 64 parsed previews and reuses rendered equations through a bounded 4 MiB local image cache. Previously unseen formulas can take longer on first paint and fall back to source if MathText fails.
- A monospace Settings window offers expandable categories, filtered navigation and shortcuts, compact controls, a live Python sample and direct access to settings.toml.

- High-resolution Matplotlib and Seaborn figures, three plot presets, a native figure viewer with zoom, pan, coordinate inspection, copy and original-image export, and a runnable training diagnostics example.
- Project interpreter manager with uv and standard venv creation, package listing and filtering, installation, removal confirmation, notebook package setup and per-folder defaults for new tabs and terminal sessions.
- Multi-folder Explorer with a native chooser, session and expansion restore, recent projects, lazy tree, file and folder operations, drag and drop, guarded Trash and a terminal in the chosen folder. Quick Open and workspace search include notebook sources. File tabs edit UTF-8 text and highlight Python.
- Keyboard navigation and two-step workspace shortcuts. A rounded Settings popup groups appearance, editor, workspace, terminal, Neural Lens and keymap controls. Apply establishes the point to which Cancel reverts.
- Rounded cells, inset panels, a searchable settings dialog, Carbon (default), Ayu Dark, Tokyo Night, One Dark Pro, Nord, 19 editable syntax colors and four bundled JetBrains Mono faces.
- Native Alacritty terminal sessions, configurable shell executable, tabs, split panes, panel resizing, zoom, selection, scrollback, search, copy and paste. See the [terminal shortcuts](README.md#integrated-terminal).

- Native Rust and GPUI Kit shell, multiple tabs, local file navigation, section outline, command palette, keyboard modes, draggable cell headers, resize handles, Zen, TOML configuration, session paths and collapse state.
- Notebook v4 JSON preservation, stable cell keys, atomic replacement, debounced autosave, recovery copies, external change checks, undo of structural edits, range selection, split, merge, copy, paste, conversion, search, replace, folding, script export and stripped copies.
- Virtual cells, Tree-sitter Python editor, Markdown, inline and display equations including basic matrices, interactive minimap and a persistent Pyrefly language server for Python completions, hover types and tensor shapes. Explicit Jedi documentation and definition requests and Ruff commands remain available.
- Private per-tab Jupyter IPC, interpreter selection, interrupt, restart, execution ranges, input prompts, counters, duration, memory, display updates, clear-output handling and native rendering of plots, text, JSON and errors.
- Tensor and array summaries, gradients, axis permutation, slice and page controls, heatmap, numerical preview, bars, lines, histogram, pinning, SVG and PNG export, nested model inspection, shared-parameter accounting and dense-weight diagrams.
- Module observations, manual network recording, backward/accumulation classification, measured in-place updates, optimizer state, autograd traversal, local operation graph, recorded playback, selected numerical formulas, loss history and heuristic diagnostic warnings.
- Eight notebooks, scriptable development and test commands, desktop entry, SVG icon, Arch package, Linux tarball tooling and an unexecuted hosted CI definition. No push, publication, global Python installation or system-wide installation was performed.

## File icons, Harper and Markdown files

- A pointer test reproduced the Settings close button reverting Nord to Carbon. Closing with × or Escape now saves via the OK action. Cancel alone restores the last applied values. After a close and a separate Cancel check, a second process loaded Nord, AXON icons and 16 px text from the temporary profile. A regression check also caught stale GPUI backgrounds and popovers. The shared theme update now synchronizes both with the active palette.
- Symbols is the default for files and folders. Settings → Appearance → Icon Theme also offers AXON. All 332 Symbols entries parsed into nonempty render trees.
- AXON runs Harper LS 3.4.0 locally over stdio. The real-server test covered Markdown, plain text, Python comments, a repeated word, a spelling correction, ignored inline code and Unicode positions after an emoji. Source checks wait 450 ms after editing, accept at most 512 KiB and show up to 64 findings for the active editor. Only explicit single-range replacements are applied. Dictionary and ignore commands remain unavailable.
- Markdown files open in source mode. Full preview and split view share a live document and support equations and relative PNG/JPEG images. The file loader blocks remote URLs, symlinks, directory escapes and oversized images. The two panes scroll independently.
- `scripts/smoke-writing.sh` passed on a temporary CRLF Markdown file. The native split laid out a 297 × 833 px source editor next to a 314 × 833 px preview. The test verified heading rendering, a Harper correction in the unsaved preview, undo, read-only preview focus, a separate notebook Markdown correction without a kernel, and persistence of the icon and Harper settings.
- `scripts/test.sh` passed with 34 Rust and 78 Python tests, including real Jupyter kernels and PyTorch gradient comparisons. Running `cargo test --locked --workspace -- --include-ignored` also exercised the real Harper process for 35 passing Rust tests. Project, chooser, editing and plot smoke checks passed. The locked release build completed in 27.95 s. An isolated x86_64 Linux install staged from tracked examples launched its own Harper executable and reached the first frame callback in 486 ms on one run. The aarch64 download and final archive formats were not exercised in this pass.

## NumPy and scikit-learn

The scikit-learn view runs on top of the existing kernel bridge. It accepts live variable names and numeric page, step or matrix selections. Opening **Open ML example** creates an unsaved notebook. Its four code cells ran locally with NumPy 2.5.5 and scikit-learn 1.10.0. The synthetic classification split had 150 held-out rows, 101 true negatives, 6 false positives, 27 false negatives and 16 true positives. Accuracy was 0.78, macro F1 was 0.67594 and ROC AUC was 0.75831. The separate Ridge example gave MAE 21.36405 and R² 0.94611. These measurements describe the fixtures only.

A 16 GB logical broadcast view with reversed columns produced under 12 KB of profile JSON. The profile used 1,024 rows, with two rows on the last requested preview page. Exact scikit-learn reference comparisons cover forest importance, PCA, search scores, macro F1, confusion counts, ROC AUC with tied scores, MAE and R². A real Jupyter kernel performed inspection and evaluation without loading PyTorch. Native X11 checks clicked a fitted pipeline step and a matrix cell, then verified the returned rows. The nine ML stages used one execution. Run `scripts/smoke-ml.sh` to repeat them.

Profiles are sampled. Classification, binary probabilities and regression require aligned single-output vectors. Only native estimators are followed. Up to 32 steps and eight nested levels are available. The first four rows of learned matrices can be previewed. Ranked coefficients and importances examine up to 10,000 entries per row. Tree aggregation stops above 512 trees or one million combined nodes and feature counts. Single-metric search ranks up to 10,000 trials and displays the best 12 finite scores. No automatic training hooks, timings for individual pipeline steps, SHAP explanations or live search progress are included.

## Neural Lens evaluation

### Visualize navigation · 2026-12-26

Two new tests reproduced a switch to Tensor when a recording included a comparison and a switch to Diagnostics when the cell failed after a forward pass. Both passed after the fix. Visualize selects Architecture on request and on completion. A comparison stays available in Tensor. A partial trace keeps its error visible. A capture with no operations clears the old graph and explains how to record a forward pass.

The isolated native test started from Tensor with Tensor flow as the remembered network view. A branched classifier ran backward and then called `torch.allclose`. Architecture stayed selected, the comparison was stored and clicking the right projection exposed the recorded gradient. Zoom, Fit and playback in both directions passed with the 384-event and 256 MiB settings. The test used a temporary notebook and a CPU kernel. Only operations executed within the recording limits can appear.

### Carbon workspace and native replay

The new default for profiles without an explicit theme is Carbon. Saved selections, including Ayu Dark, remain available. Carbon combines a compact title bar, a Code / Lens switch, charcoal workspace panes, warm keywords, blue functions and lime execution controls. The Lens tabs use the notebook’s live kernel and local snapshots. Diagnostics contains the earlier training controls.

A 1280 × 800 X11 run in a temporary profile recorded a synthetic classifier. Native clicks selected a tanh operation and switched among Architecture, Graph and Tensor flow without another cell execution. The live gradient view showed the 30 × 100 tensor, a 30 × 32 slice and its distribution. The comparison helper replaced a previously selected scalar graph and located the changed value at [11, 20]. A second model in the same kernel confirmed the first model's gradient was excluded from its chart. All 13 native stages passed, including nbformat validation, run save and reload, split overlap and kernel shutdown. Editing, project, private picker and plotting checks passed in isolated profiles.

### Branched network replay and scikit-learn navigation

The title switch keeps scikit-learn separate from Network, Tensor and Diagnostics. Switching back restores the previous view. Native pointer tests switched modes three times, opened a fitted pipeline stage and selected a confusion count. The isolated ML run completed all nine stages with a single notebook execution.

Architecture fits the recorded forward graph, including parallel operations and skip connections. Ordinary built-in layer internals remain in Tensor flow. The graph uses recorded tensor identities and output ports. A 10-node classifier with two parallel projections and a residual connection produced 20 forward and backward frames. Native clicks selected the right projection, checked its 12 × 12 weight gradient, opened the output gradient, zoomed in and restored Fit. Playback reached backward with no execution queued.

Tests include shared projections, split outputs, detached and unused branches, a model constructed inside the recorded cell, repeated steps and functional autograd. A separate bidirectional GRU probe exposed an in-place transpose issue. Binding gradient capture to the autograd node and output port fixed the batch and time order. All 128 sequence gradient values, all 32 hidden-state gradient values and parameter gradients matched plain PyTorch on CPU. A fresh multiscale convolution, a residual attention block and a gated bidirectional GRU matched plain PyTorch across 15 module calls and 30 parameter tensors. These runs recorded 38, 142 and 459 events respectively. The seven synthetic training controls still matched the reference across four optimizer steps each.

Only executed paths within the recording limits are visible. Fused operations, tensor subclasses, aliases that lose Python identity and unobserved internal branches can leave gaps. Previews are bounded. A recording stores the first observed gradient at each watched output. Shared tensor gradients aggregate uses, and animation represents recorded dependencies and gradient arrival order, not per-edge derivative magnitudes or measured wall time. GPU and compiled execution remain unverified.

### Training intent, longitudinal gradients, experiments and data

Run `.venv/bin/python python/evaluate_training.py` from the checkout. This separate exercise uses seeded synthetic tensors on PyTorch 2.16.0+cpu with one thread. No user notebook or earlier challenge input is used. The detector was held fixed before running the probes. The driver supplies ordinary model, optimizer and tensor variables, plus the same optional expectations for healthy and faulty runs. Case labels and expected warning kinds stay in the driver. Scores below count only relevant structured findings. Additional UI thresholds and unrelated flags receive no credit.

| Probe | Measured result |
| --- | --- |
| Seven new workloads | Graph message passing, a stochastic bandit policy, FFT reconstruction, quantile forecasting, twin-encoder retrieval, an ODE residual using higher derivatives and embedding-based ratings. Four steps each. All 28 recorded targets agreed with plain PyTorch. Objectives, gradients, model state and CPU RNG matched at every step. |
| Automatic first pass | 5/12 relevant diagnoses. Lens found a softmax inconsistent with the classification loss, a cut graph path, early gradient clearing, missing optimizer coverage and non-finite distances. Without direction, ownership or shape expectations it missed three reversed objectives, a policy normalization error, swapped forecast axes, an unintended extra parameter group and permuted ratings. |
| Declared expectations, same faults | 11/12 on the first pass. Naming the objective, class axis, shape or optimizer scope exposed six additional issues. Inverting the policy objective was detected even with optimizer maximization enabled. Permuted ratings still passed. |
| Healthy controls | All 7 guided traces were quiet. A follow-up run without expectations kept 6/7 quiet. An intentional exclusion of a trainable simulator offset generated a coverage review. Rerunning the fault probes reproduced 5/12 and 11/12. |
| Data audit | 6/7 injected problems detected. These were leakage, unequal sample counts, conflicting targets for identical rows, unseen classes, incompatible sample shapes and non-finite values. A clean split stayed quiet. Rolling labels by one on unique rows with unchanged counts escaped detection. |
| Native UI and kernel | A real kernel captured three steps before gradients were cleared and reported the wrong policy direction and axis. An expression submitted as a dataset name was rejected without mutation. A separate 13-stage X11 run verified the comparison click, four recorded optimizer steps, saving an experiment, refusal to overwrite, starting a new run, reloading a baseline and finding 16 shared validation rows. Visually reviewed all four Train views in Ayu. |

**Assessment.** Lens is useful for checking a stated training objective. Its automatic findings cover observable inconsistencies. A scalar alone cannot establish whether a user intended to maximize it, and target permutations need evidence such as stable sample IDs. The probes are small, hand-authored and deliberately stress the new checks. These fractions do not estimate accuracy on arbitrary notebooks.

Pre-step measurements include full L2, median and 95th percentile absolute gradient, zero percentage and learning rate. The history marks zero, unavailable or over tenfold changes relative to 3–20 prior norms. Named JSON summaries persist only on explicit save. Train and validation observations are paired within a capture. Curves align by reading number, so skipped or differently spaced observations, reused names and cells with different semantics can lead to misleading comparisons. Overfitting warnings describe only the latest three paired observations.

Direction checks require a public, differentiable scalar and an observed optimizer step. A temporary gradient hook observes the sign during the existing backward call. This does not measure the net effect of momentum, weight decay, competing terms or future performance. Parameters and optimizers must be visible at capture start. Closures, shared parameters, multiple optimizers consuming the same backward pass, frozen or alternating phases and truncated traces can leave incomplete or ambiguous evidence. A target is associated with the next observed step. Dataset matching uses temporary per-row digests on finite values. It cannot identify near-duplicates or verify label semantics. Full scans and statistics can consume significant CPU time and memory. Active history grows until a new run or kernel reset. No GPU or distributed validation was performed.

### Earlier recorder evaluation

Tested with PyTorch 2.16.0+cpu and Python 3.13.14. All workloads used synthetic inputs. The ten model checks measure whether the recorder changes training. The separate fault probes measure whether the findings help explain a problem. Matching the reference alone says nothing about diagnosis.

| Exercise | Observed result |
| --- | --- |
| Training equivalence in `python/tests/test_workloads.py` | 10/10 matched plain PyTorch exactly on objective, gradients, parameters, buffers and RNG state. The suite covers a CNN with BatchNorm, LSTM, GRU, Transformer encoder, sparse embedding, dropout MLP, LayerNorm, CPU bfloat16 autocast, masked multi-head attention and transposed convolution. All ten completed within 384 events without a structured finding. |
| Diagnostic regression cases in the same file | 13/13 injected faults produced the expected finding. Cases cover a detached path, omitted optimizer parameters, gradients cleared to None or zeros before stepping, missing backward, double softmax, inconsistent normalization axes before NLL, zero learning rate, NaN gradients, an invalid mask, incompatible matrix shapes, an invalid class index and overflow. Four controls stayed quiet, including evaluation and gradient accumulation with clipping. These cases guided development. |
| Separate challenge in `python/evaluate_lens.py` | First pass signaled 7/10 faults and kept 3/4 controls quiet. After checking opposite singleton axes and excluding layers run under no_grad from missing-backward checks, a rerun signaled 8/10 and kept 4/4 controls quiet. The rerun uses the same cases and is not an estimate of general accuracy. |
| Real kernels and native X11 | A CNN with an omitted encoder parameter group linked back to line 1. A syntax error replaced the previous inspection and left the kernel usable. A pointer click on a synthetic comparison helper replaced an earlier scalar graph and located the single mismatch at [11, 20] among 3,000 entries. The helper cell stayed unexecuted. Visual review confirmed distinct Ayu panel and cell edges. Notebook save, nbformat reload and kernel shutdown passed. |
| Limits and cost | A 12-step synthetic SGD loop stopped recording at the old limit of 384 events. With 2,048 allowed, all 540 events were available. Ten single-step in-process CPU observations with one PyTorch thread took approximately 24–319 ms each and produced 90–1,674 KiB of JSON. These are individual warm measurements including instrumentation, without Jupyter transport or GPUI rendering. No GPU or production-scale timing was measured. |

To reproduce, run `.venv/bin/python -m pytest -q python/tests/test_workloads.py` and `.venv/bin/python python/evaluate_lens.py`. A challenge hit requires a relevant structured finding. A non-finite signal locates the symptom and does not necessarily identify the cause. The challenge excludes sampled UI hints, console output and exceptions on their own. Valid two-optimizer training, tied weights, numerically stable logsumexp and a teacher running under no_grad stayed quiet on the rerun.

The earlier challenge missed a standalone normalization-axis error and a reversed reward. The newer intent checks above were evaluated on fresh tasks. Unintended evaluation mode remains an open problem.

## Acceptance evidence

Tested on Arch Linux with the Ryzen 5 5500U, Rust 1.100.1, GPUI 0.3.0 via gpui-kit 1.1.0, Python 3.13.14, jupyter_client 8.10.0, ipykernel 7.4.0, nbformat 5.11.1, NumPy 2.5.5, PyTorch 2.16.0+cpu, Matplotlib 3.11.2, Seaborn 0.13.2, SciPy 1.18.1, uv 0.14.0, Pyrefly 1.5.3, Jedi 0.20.2 and Ruff 0.17.8. The renderer used native Linux windows. Tensor tests ran on CPU.

| Check | Observed result |
| --- | --- |
| Setup, Cargo lock and optimized build | Passed. Release binary in target/release |
| Cargo fmt, check, Clippy with warnings denied | Passed, including test-only code for Clippy |
| Rust tests | 45 passed by default, plus the optional real Harper server test. Branched trace navigation, intent validation, step history, run serialization, paired scores and divergence, Lens selection, cell-local metrics and stale inspection replacement. Completion triggers for identifiers, members and imports. Theme defaults, saved selections and syntax overrides. Markdown delimiter handling, cached equation reuse, settings search, plot coordinate transforms, terminal environment selection, project file safety, directory expansion, links, CRLF, text search, keyboard sequences, RGB overrides and a real PTY test covering resize, history search, alternate screen and exit. Round trips, nested sections, malformed and large input, concurrent destination protection, display updates, ANSI, SVG restrictions, replay and PNG export |
| Ruff format, Ruff check, ty 1.5.0, pytest | Runtime source type checks passed. 80 Python tests passed including real kernel subprocesses and persistent Pyrefly requests |
| Manual Makemore and BatchNorm | Matched plain loss, gradients, parameters and RNG state. Five actual manual writes captured. Weak-reference cleanup checked |
| Modules and optimizers | Sequential layer observations, non-leaf hooks, shared and disconnected parameters, SGD momentum, Adam and AdamW verified against reference updates |
| Kernel lifecycle | Variables persisted, input succeeded, sleep interrupted, restart cleared variables, forced kernel death was detected and a fresh execution succeeded |
| Plot and environment smoke | AXON created a fresh uv environment, persisted its interpreter, ran Matplotlib and Seaborn cells, read back linear-axis metadata, opened both figures, exported distinct PNG files and reloaded the saved notebook with nbformat. Independent uv and standard venv checks created environments, installed a pinned package and removed it. Discovery left a test executable untouched. |
| Desktop smoke | Passed on X11 and Wayland. GPUI opened the palette, typed 42, executed it, recorded Makemore, stepped stored data, inspected W1.grad, ran Matplotlib, saved and reopened a temporary file. Python nbformat validated it. Jupyter Server 2.21.3 reopened the three cells, the result 42 and the PNG through FileContentsManager. The kernel PID disappeared after disconnect |
| Workspace smoke | A temporary project opened, a Python file was edited, saved and renamed, a notebook was created, a search match selected and tabs switched. The driver traversed the Settings pages, checked Apply and Cancel, copied and moved files across two roots, then removed the additional root. A separate private D-Bus fixture received native Open Folder and Open File requests and returned working paths. The Trash prompt defaulted to Cancel. Confirming moved a disposable copy to isolated GIO Trash on ext4 while preserving its original. GIO refused Trash on the system temporary mount. The installed desktop picker and pointer-driven drag and drop were not exercised end to end. |
| Ayu Dark | An isolated profile started in Ayu Dark. Checked Python highlighting visually and verified the terminal yellow, theme picker and saved switch to One Dark Pro. Visually checked Settings in Ayu Dark and Nord. The edit smoke test now checks that Escape clears the settings search first and then saves Nord. |
| Terminal smoke | A native window started Fish, executed pwd, split the terminal, ran Python and ls, checked the resized grid, searched, expanded, hid, reopened and closed sessions. Theme, syntax and font settings persisted in a temporary profile. |
| Notebook scrolling | In a 1660 × 830 X11 test window with a temporary BatchNorm notebook copy, the 42-line cell used 1222 pixels of a 1288-pixel pane. A 245-pixel input scrolled the notebook by 245 pixels, with zero inner movement. Ctrl+Home and Ctrl+End kept the caret in view. A generated wrapped line grew from four rows to ten when resized to 950 × 720. |
| Notebook insertion and Pyrefly | Reproduced the ignored Code footer click. After the fix, native pointer checks appended and focused Markdown and code cells. Verified cross-cell suggestions, Tab, Ctrl+Space, Escape, Down and Enter. A keyboard lookup showed the 32 × 10 output of a tensor product. Hovering in the previous cell showed the 32 × 128 input without moving focus or launching a kernel. An isolated copy of mlp_batchnorm.ipynb returned randn, Linear, zeros and manual_seed. Python tests checked Unicode ranges, local modules, inert interpreter and source fixtures, type changes after edits and NumPy shapes. |
| Notebook editing | Native mouse and keyboard checks covered click to type, double-click to edit Markdown, preview, save and reopen, Shift+Enter, new cells and cancelling command search. Sixteen temporary notebook copies round-tripped with matching JSON. Four were opened for typing and undo checks without running their cells. All 29 distinct formulas in the local sample rendered. A fresh process displayed cached gradients with the Python bridge disabled. |
| Visual review | X11 captures showed real syntax colours, native Markdown, matrix and fraction rendering, dependency rows, sampled previews, gradient heatmap and inline Matplotlib output |
| Packaging | Desktop entry validated, user-prefix staging tested. The Linux bundle launched a sample notebook with a separately provisioned runtime. The previous Arch build opened the MLP example. Both new packages were checked against the committed MLP sample. The archive executable matched the release build byte for byte. makepkg succeeded with AXON_PREBUILT=1 using the project release binary. The independent Arch-flag rebuild was interrupted to reuse the completed release build |

## Release measurements

`scripts/profile.py` generated simple two-line code cells, started the release build under Wayland and sampled only the AXON process. The measurements below are from an isolated run with the third local build, warm filesystem caches and the terminal closed. Time starts at entry to main and ends at GPUI's first frame callback. This is not a cold machine boot or a display presentation timestamp. Idle CPU was sampled for four seconds after three seconds of startup time.

| Cells | First frame callback | Idle RSS, decimal MB | Idle CPU | Children |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 251 ms | 149.4 | 0.0% | 0 |
| 1,200 | 412 ms | 146.7 | 1.0% | 0 |

The synthetic scroll advanced 60 logical pixels per callback for 120 callbacks. It took 2.045 seconds to reach item 63, approximately 58.7 callbacks/s. A separate run overlapping other desktop work took 5.479 seconds for the same distance. These samples show substantial variability. The final sample retained 48 untouched editors. This misses the 60 FPS target. No compositor presentation measurements were taken. A separate debug parser fixture with 1,200 cells and a 1 MB stream parsed in 29 ms in an early run.

## Partial features and engineering risks

- The plot viewer inspects raster snapshots. Values describe cursor positions on the axes. Live widget backends, point snapping, 3D interactions and native vector export are outstanding. Metadata covers up to 32 rectilinear axes with linear or log scales. Raster limits are 16 megapixels and 8192 pixels per side.
- The project environment manager leaves dependency manifests and lockfiles to the terminal. The package editor supports simple names and exact pins, and lists the first 200 matches. Environments require user selection. Failed provisioning can leave a partially created local environment.

- The terminal covers interactive local shells. Extension-driven shell integration, remote session restoration, automatic command navigation, clickable links and comprehensive IME support are outstanding. Keyboard support targets common VT sequences. SGR mouse tracking covers left-button events and scrolling. The PTY supports alternate screens, but broad compatibility with full-screen programs remains untested. Font overrides should use a monospace family. Zoom and split proportions are session-local.

- The tree refreshes every three seconds when visible. Search reads saved files with size and result limits. Full Git ignore rules, cross-filesystem moves, a custom keybinding editor and an exhaustive VS Code keymap are outstanding. Trash requires a supported filesystem. Some startup reads, file operations, small exports, image decoding and session writes still occur on the foreground thread. Notebook JSON and saved MIME bundles are materialized in memory. Edited editors and up to 64 structural checkpoints can consume additional memory. There has been no long-session leak or power-loss test.
- Only Python kernels are supported. Discovery extracts executable paths. Full kernelspec options, widget comms, late out-of-band output, complex interactive displays and nonlocal kernels are unsupported. New cell output capture stops at 32 MiB of JSON or 4,096 messages and inserts a notice. Existing outputs are preserved. HTML becomes inert text, SVG accepts only a restricted shape subset, external Markdown images are blocked, and MathText covers a subset of LaTeX.
- The editor uses the GPUI Kit engine. Pyrefly uses a virtual Python module containing code through the target cell. Shape inference depends on supported operations and statically known dimensions. Kernel execution order, magics and dynamic imports can differ from this view. AXON uses an isolated configuration, skips interpreter discovery by Pyrefly and reads standard Linux site-packages directories directly. Editable installs relying on .pth hooks may not resolve. The dropdown is capped at 150 matches. Pyrefly diagnostics are not yet displayed. Definition and diagnostic jumps primarily target cells. Static dependencies are approximate and stale flags conservatively include later executed cells. Heading sections use the first heading at the start of a Markdown cell. Minimap colours are line heuristics. Panel placement remains fixed. All five presets use dark palettes.
- Tensor previews are bounded. A live matrix page is at most 32 × 32. A recorded matrix preview can be a packed sequence of deterministic samples, so its preview positions need not be original tensor indices. Complex statistics use magnitude. Sparse, quantized and unsupported inputs may provide metadata only. GPU transfers and nonstandard tensor subclasses have not been validated. Mixed precision coverage is limited to CPU probes. Pinning compares summaries. Full 3D stacks, feature-map mosaics and arbitrary colour normalization remain open.
- The recorder uses eager ATen dispatch and depends on PyTorch internals. It captures a prefix limited by a configurable operation count and estimated snapshot budget. New profiles default to 2,048 events and 512 MiB per recording. Existing saved settings take precedence. A previous recording can coexist with the latest one. The estimate is not a process RSS cap. Sampling and Python dispatch can substantially slow training. Use one short step. A stop in recording does not interrupt training. Module hooks and optimizer context require objects to exist before the recorded cell. Some aliases, fused operations, writes, scalar operands and multi-output edges may be absent. Updates identify observed writes to trainable leaves with gradients. Multiple writes can belong to a single optimizer step. Dense real update norms use full temporary copies. Timings measure host calls. Very large captures can still exceed the 64 MiB bridge message limit. Full checks can incur device synchronization, CPU copies and extra memory use.
- The diagram shows bounded dense weights, and graph navigation follows nearby captured edges. The exported dependency diagram includes a window around the selected operation. Full graph layout, mapping across cells and transformed code, smooth animated neuron and derivative lessons, breakpoints, selective iteration capture, checkpoint alignment and comprehensive anomaly detection remain incomplete.
- No clean-machine, Windows, macOS, hosted CI, GPU training, VS Code UI or full JupyterLab GUI validation was performed. Notebook interoperability was checked with nbformat and the Jupyter Server file loader. Use version control and keep originals when testing.
