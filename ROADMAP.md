# AXON engineering roadmap

## Student workflow on Windows

Before distributing Setup.exe, sign both installer layers and AXON, test on
clean standard-user and administrator accounts, and verify cancellation,
offline errors, shortcut choices, updates and uninstall. Exercise high DPI,
keyboard navigation and screen reader announcements in the setup wizard.

Next, test guided ZIP setup on a clean Windows account and observe a first-time
student opening, running and saving a starter lesson using only the keyboard.
Verify screen reader announcements and high-DPI layouts. Live shutdown still
needs a disposable assignment with available quota.

1. **Know where code runs.** Show the selected runtime and connection state
   together. Check that a student can identify where Run sends a cell and
   whether Disconnect ends compute usage.
2. **Protect work.** Distinguish a local copy from a synced notebook. Next,
   put Save As and Start sync beside the file name and exercise conflict
   recovery with two editors before enabling any automatic writes by default.
3. **Finish a lesson.** Test a notebook with text, a plot and an error.
   Check that Stop interrupts execution and errors stop the queue.
   Make kernel sharing across tabs explicit before execution.
4. **Simplify setup.** Verify the ZIP on a clean student machine, including
   local-only startup, missing Google configuration and keyboard-only use.
   Test at narrow widths and 150% scaling.

For a usability check, ask first-time users to open a Drive copy, run a
cell locally, choose Colab, read a plot and save their work. Record where
they ask for help and whether they know which copy changed.

- [ ] Verify cloud file navigation and session consent with a live disposable notebook.

- [x] Verify remote execution with a separately approved GPU assignment.
- [ ] Verify the Windows runtime selector end to end on a live assignment.
- [x] Add a sequential Colab queue, interrupt, shared kernel restart and bounded table previews.
- [x] Verify sequential cells, interrupt, restart and PNG output through a fresh live Colab CPU kernel.
- [ ] Drive the native Run all queue against a disposable live notebook.
- [ ] Verify Phase 7 plan lookup, synced save status and confirmed shutdown on a disposable runtime.

- [ ] Verify remembered Windows sign-in across restarts and token expiry
  with an approved test account and a disposable Drive notebook.

A checked task describes a delivered path. Remaining work under each phase includes acceptance checks that have not been demonstrated.

- [x] Verify the Windows PTY fix on GitHub Actions with both Windows and Linux passing.
- [x] Verify local Windows setup, real Harper, Pyrefly, kernel interruption,
  native editing and plot export.
- [x] Verify phase 4 on hosted Windows and Linux runners.
- [ ] Verify the expanded Windows smoke suite, native pickers and ZIP build on
  GitHub Actions alongside Linux.
- [ ] Test the ZIP on a clean Windows machine and verify native Recycle Bin support.

- [ ] Verify Google desktop Picker consent, Drive notebook import and new-copy
  uploads with a dedicated test account and synthetic files after approval.
- [x] Verify Drive conditional writes and concurrent edits on a disposable
  notebook through the sync helper.
- [ ] Verify live polling and conflict handling in the editor UI.
- [ ] Verify GPU provisioning, kernel messages, file access and shutdown
  on an approved account with a cost limit.

**First priority** is preventing silent overwrites during simultaneous saves. [The local probe](PROGRESS.md#local-progress-check--2026-12-25) reproduced the race with two writers.

## 0–1 · Native foundation

- [x] Pin upstream GPUI through GPUI Kit, compile on Arch, verify IPC, dispatch and native windows.
- [x] Add tabs, explorer, outline, status, resizable side panels, commands, settings and Zen.
- [x] Add rounded notebook cells, inset panels, five theme presets with Carbon as the default, per-token color overrides and embedded JetBrains Mono with a font picker.
- [x] Integrate Alacritty PTYs, tabs, resizable splits, scrollback search, selection, copy, paste, shell choice and terminal focus handling.
- [x] Add a multi-root explorer, native file and folder choosers, project and tab shortcuts, recursive expansion, safe file operations, workspace search and text editing.
- [x] Add a rounded, categorized settings popup with live previews, search, per-page defaults, save on close and explicit Cancel. Verify persistence after restart.
- [x] Replace the execution History panel with Git source control. Show local and remote branches, commit graphs, file and notebook diffs, staging, commits, fetch, fast-forward pull and confirmed push.
- [ ] Add hunk staging, a three-way conflict editor, stash management and remote authentication tests against a hosted repository.
- [ ] Add a keybinding editor, Git ignore support, incremental indexing, cross-filesystem moves and desktop-specific picker and Trash testing.
- [ ] Add full keyboard accessibility, panel docking, shell integration for command navigation, URL detection and richer terminal input method support.

## 2–4 · Editor and notebooks

- [x] Preview Symbols and AXON in Settings and use the selected icons in Explorer, tabs, Quick Open and search results.
- [x] Preview Markdown files in a standalone pane or beside unsaved source, including local PNG and JPEG images.
- [x] Integrate Harper spelling, grammar diagnostics and undoable fixes in the active source editor.
- [ ] Synchronize Markdown pane scrolling and add Harper dictionary and ignore controls.

- [x] Implement v4 document round trips, atomic saves, conflict checks, recovery, cell operations, folding, session files and a variable-height list.
- [x] Add project interpreter management, uv and venv creation, package checks, installation and removal, terminal inheritance and saved project selections.
- [x] Add high-resolution Matplotlib and Seaborn, Ember and editor palettes, native zoom, pan, cursor coordinates, gallery and PNG export.
- [ ] Add point snapping, vector and widget viewers, environment lockfile controls, explicit cancellation and dependency conflict previews.
- [x] Integrate Python environment selection, queues, standard Jupyter outputs, stream handling, stdin, plots, kernel lifecycle and crash recovery.
- [x] Size cells to the editor pane and displayed lines. Check vertical scrolling, wrapping after resize and keyboard navigation in tall cells.
- [x] Prepare Markdown on open, reuse parsed previews and cache rendered equations. Exercise real pointer events, typing, undo and preview with notebook copies.
- [x] Align inline math with prose, center display equations, and render full-size display fractions and distinct matrix delimiters.
- [x] Add native Markdown, equations, a minimap, Tree-sitter, Ruff and notebook-wide Jedi requests.
- [x] Fix the notebook footer buttons and verify insertion and focus with native pointer events.
- [x] Connect Pyrefly to the caret menu and hover popover, with cross-cell type inference and PyTorch and NumPy tensor shapes.
- [ ] Coordinate concurrent saves across AXON instances. Add a regression test where two different edits start from the same version. Only one save may succeed and the other edit must remain recoverable.
- [ ] Exercise simulated power loss. Add recovery diffing and file reload.
- [ ] Handle multiple headings in a single cell, recursive directory expansion, optimized rich tables, widgets, broad SVG and more math syntax.
- [ ] Add live Pyrefly diagnostics, signature help, auto-import edits, multi-cursor workflows, richer search and full syntax-coloured minimap tokens.

## Classical ML

- [x] Profile dense NumPy arrays with bounded row and column paging, shared-storage hints, distributions, IQR counts and correlations.
- [x] Inspect native scikit-learn estimators and pipeline steps, fitted feature counts, coefficients, PCA, tree ensembles, centroids and completed single-metric searches.
- [x] Evaluate existing label, probability and regression vectors. Test matrix row selection, threshold changes, ROC AUC, residuals and large logical views against known results.
- [ ] Support sparse matrices, mixed object columns, multi-output evaluation, richer feature names through transformers and multi-metric search results.
- [ ] Capture opt-in fit and transform timing, compare fitted experiments and add checks for leakage. Explore tree paths, test-set explanations and clustering metrics.

## 5–8 · Neural Lens

- [x] Add Carbon's compact Code / Lens workspace, dark neutral panels and warm Python syntax. Keep saved preferences and Ayu outlines.
- [x] Keep Network, Tensor and Diagnostics together. Switch to scikit-learn from the Lens title and return to the previous view.
- [x] Check numerical stability and peak sampled tanh saturation. Exclude untouched parameters from previous cells in the gradient chart.
- [x] Keep Visualize on Architecture through recording, comparisons and partial failures. Show empty capture guidance and preserve explicit Tensor inspection.
- [x] Render the recorded forward graph with parallel branches, joins, residual edges, reused layers and output ports. Support pan, zoom, Fit and frame-by-frame forward and backward animation.
- [x] Inspect recorded activations, direct parameters and gradients. Check multi-output and in-place view gradients against plain PyTorch.
- [ ] Validate alias provenance across tensor subclasses, fused and compiled execution. Distinguish multiple backwards through one retained graph and test CUDA workloads.

- [x] Separate Ayu workspace, panel and cell surfaces. Add explicit outlines around workspace islands.
- [x] Add a training overview, per-cell scalar histories, full dense gradient comparison and failure results that replace stale inspections.
- [x] Record eager source lines and multiple tensor results. Link findings to recorded events and unchanged source. Measure full real parameter update norms, gradient arrival and optimizer membership.
- [x] Check ten synthetic training workloads against plain PyTorch. Keep an independent challenge set for numerical faults, silent logic errors and false alarms.
- [x] Check declared objective direction, class axis, expected output shape and one optimizer scope against runtime evidence. Show observed backward targets and allow direction selection.
- [x] Store named experiment summaries locally. Compare per-step gradient distributions and objective histories, aligned training and validation scores, and gaps across captures.
- [x] Support explicit numeric comparison tolerances. Audit full rows for duplicate inputs, conflicting targets, split overlap and row-count mismatches.
- [x] Evaluate seven new synthetic tasks, paired automatic and guided fault probes and independent dataset corruptions before tuning any rules.
- [ ] Track stable sample IDs through shuffles and splits to detect same-length target permutations. Distinguish teacher, alternating optimizers, closure steps and evaluation phases with explicit per-phase scopes.
- [ ] Align runs by explicit global step or epoch, show uncertainty across seeds and compare checkpoint metadata. Handle distributed and accumulated gradients across cells.

- [x] Measure tensors and arrays, slice by axis, inspect gradients, pin measurements and export previews.
- [x] Traverse module hierarchies and autograd dependencies. Capture real manual, module and optimizer execution.
- [x] Add recorded flow and dependency views, step, seek, play, speed presets, metrics, formulas and warnings.
- [ ] Add graph layout across entire traces, cross-cell source mapping, alias and multi-output edge tracking, neuron selection, animated transitions and detailed operation lessons.
- [ ] Add iteration and layer filters, in-flight cancellation and per-unit longitudinal diagnostics.
- [ ] Validate ROCm and CUDA, mixed precision, distributed, fused, compiled and memory-constrained workloads.

## 9–10 · Quality and release

- [x] Test 1,200-cell files, measure first frame and idle resource use separately, bound queues and snapshots and evict untouched editors.
- [x] Build and exercise a native release, ship examples, local installer, Linux archive tooling, desktop files, an Arch packaging recipe and CI definition.
- [ ] Verify a clean checkout includes the new Rust modules, Python helpers, icon data, licenses and ML notebook. Rebuild the Linux and Arch packages with clean tracked examples and verify Harper, Pyrefly and all eight examples in each installation.
- [ ] Reach 60 FPS throughout a long scroll, measure cold-cache startup, add soak tests, profile foreground data work and reduce large-output memory use.
- [ ] Verify clean machines, the hosted pipeline, long-running sessions, multiple displays, keyboard layouts, accessibility and safe packaging upgrades.
