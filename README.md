# AXON

**Write. Execute. Visualize. Understand.**

AXON is a native notebook editor for Linux with experimental Windows x64 support. It runs a local Jupyter kernel per active notebook for Python, NumPy, scikit-learn and PyTorch. Neural Lens can record a training step, show its tensor operations and play back stored values.

This is an early development release. Read [the development report](PROGRESS.md) for the measured limits, compatibility and unfinished features. The [roadmap](ROADMAP.md) tracks follow-up work.

## Colab notebooks in Google Drive

Use **Ctrl Shift P** and search for **Colab**. **Open in browser** opens the
Colab home page. By default, transfers use browser sign-in.

On Windows, choose **Colab: Remember Drive sign-in**, approve access and
pick a notebook once. For later imports and sync, choose from the notebooks
AXON can already access. Uploads use the remembered account. The `drive.file`
permission covers files created by AXON or explicitly shared with it.
Choosing another file through Google Picker requires consent again.
**Colab: Remember runtime sign-in** is separate and optional.

Keep the same desktop client available across launches. Windows Credential
Manager stores one refresh token per client and permission for your Windows
user. Other processes under your account can access it, so run only trusted
code. To switch accounts, repeat the relevant Remember command. Stop active
sessions before using **Colab: Forget Google sign-ins** to remove both local
entries for this client. Google grants remain until revoked. Expired or
revoked grants require sign-in again. External projects in Testing typically
have a [seven-day refresh token lifetime](https://developers.google.com/identity/protocols/oauth2#expiration).

- **Import notebook from Google Drive** offers accessible notebooks with a
  remembered sign-in or opens Google's desktop Picker.
  Select one nbformat 4 `.ipynb` file. AXON opens an unsaved copy without
  running cells. Normal local recovery snapshots apply. Use **Save As** to
  choose a local filename. Saving does not change the Drive original.
- **Upload active tab as a new Drive copy** sends the current notebook or
  text, including unsaved edits, after confirmation. Check for sensitive
  code, outputs, attachments and metadata first. Cancel is the default.
  Uploads always create a new file in My Drive, even for duplicate names.
  After a notebook upload AXON opens its Colab link in the browser. Use the
  same Google account there. Text files remain in Drive.

File transfers have a 5,000,000-byte limit. Drive operations request only
[`drive.file`](https://developers.google.com/workspace/drive/api/guides/api-specific-auth).
It covers files created with the app or explicitly granted to it. It does
not automatically expose all existing notebooks.

### Experimental two-way Drive sync

**Start two-way Drive sync** asks for confirmation, then opens one editable
notebook in a new tab. Edits, outputs and metadata can be sent
automatically every 15 seconds, even when another tab is active. Remote
changes replace the synced tab when unchanged locally and idle. Conflicts
stop sync. Use **Save As** to preserve local edits before comparing copies.
**Stop Drive sync**, closing the tab or saving it under a local name ends
polling. A request already in progress can finish. Sync never starts a kernel.

Sync uses [Drive v2 file metadata](https://developers.google.com/workspace/drive/api/reference/rest/v2/files)
for a strong ETag and SHA-256 checksum. A mismatched conditional read must
return HTTP 412. Each [media update](https://developers.google.com/workspace/drive/api/reference/rest/v2/files/update)
sends If-Match with the last accepted ETag and requests a new revision.
AXON reads back the saved bytes and checks the checksum. Missing validators,
stale writes and uncertain saves stop sync. Check Drive before retrying.
Import and new-copy upload still use Drive v3. All three use only drive.file.

## Browse files on Windows

Select **Files** and choose a source.

- **Local** shows the workspace on this computer.
- **Drive** lists notebooks and common text files shared with AXON or
  created by it. Use **Remember sign-in** to enable listing. **Choose
  notebook** lets you open another notebook through Google Picker. Refresh
  the list after sharing. The list is flat and uses the existing `drive.file`
  permission.
- **Colab** opens the connected runtime at `/content`. Click the folder path
  to go up one level. Uploads to the runtime appear at the Jupyter root.

**Upload copy** creates a new Drive file after confirmation. **Open with sync**
opens a separate tab for the selected Drive notebook. Check its Drive label
before editing. **Drive changes pending** means local edits have not been
confirmed by Drive. **Drive synced** refers to the last verified revision.
**Save locally** uses Save As and ends sync on success. A request already
sent to Drive can still finish. Use **Stop sync** to stop the active sync.

Click a file to open an unsaved copy with local recovery. AXON accepts
notebooks and UTF-8 text up to 5 MB. Only notebooks support cell execution.
Opening a file never runs its code or starts sync. **Save As** writes a
local copy. The cloud lists have no rename, delete or overwrite actions.

## Run a notebook locally or in Colab on Windows

Open a notebook and select **Local** in the toolbar, or use **Ctrl Shift P**
and **Colab: Choose runtime**. Local Python is the initial default.
**Make Colab the default** and **Make Local the default** change the target
for newly opened notebooks. Existing tabs keep their selection. Choosing
a default never provisions compute. If Colab is disconnected, Run prompts
for a connection.
Choose an existing Colab CPU or GPU assignment, or request a GPU after
reviewing the cost confirmation. You need a Google Desktop client and the
Colab API for remote execution. Drive access and notebook uploads are optional.

With **Colab** selected, press **Run** for one code cell or **Run all** for
the notebook. **Run selected**, **Run above** and **Run below** are available
in Commands. AXON sends code cells in order and skips Markdown. The first confirmation
allows later Run actions in that tab to send the selected cell source to Google
without another prompt. Switching to Local, disconnecting or closing the tab
clears approval. Text and supported static PNG plots appear below the
cell and becomes part of normal notebook saving, recovery and any enabled
Drive sync. If the source changes before the result arrives, AXON discards
the result. Remote tabs share one kernel and its variables. Local Python
keeps separate state. Switching back to Local leaves the remote session alive.
Use **Stop** to clear the queue and request an interrupt. Wait for the cell
to finish before closing its tab. **Restart** clears variables for every tab
using this shared Colab kernel and asks for confirmation. It does not release
the runtime or end billing. **Restart and run all** starts the queue after
restart. An execution error or a changed queued cell stops the batch.
Elapsed times include communication with the kernel.

Use Local for Lens and other rich previews. AXON
decodes static Colab PNGs and keeps their pixels without embedded metadata.
The per-image limit is 8 million pixels. Each cell can display up to 16 million
pixels within the output byte budget. HTML and JavaScript are never executed.
Structured Jupyter data resources have a plain text preview of up to 30 rows
and 10 columns. Remote execution does not support stdin or interactive widgets.

The [Colab API](https://developers.google.com/colab/api/reference/rest)
must be enabled separately. These commands request the
`https://www.googleapis.com/auth/colaboratory` scope and use the runtime's
Jupyter connection. No Colab CLI is required.

- On Windows, **Check runtime and GPU eligibility** lists assigned runtimes
  and account eligibility for CPU, GPU and TPU configurations. Selecting a
  row closes the list. This check cannot allocate compute. Eligibility does
  not guarantee capacity. TPU execution is unsupported.
- **Connect existing GPU** selects an assigned GPU. **Provision GPU** lists
  eligible configurations and requires a separate cost confirmation before
  requesting one. Availability, quota and usage charges depend on the account.
- **Run cell on GPU** sends one code cell to a dedicated
  remote Python kernel shared across tabs in that connection. Text results
  open in a separate unsaved tab when using this command from Local. Remote execution
  controls for batches, Stop and Restart are available on Colab-selected tabs.
- **Upload tab to runtime** writes a uniquely named file at the Jupyter root.
  **Download runtime file** takes a relative path and opens a local unsaved
  notebook or UTF-8 text copy. Runtime storage is temporary.
- **Manage runtime** shows connection options on Windows. **Check Colab plan**
  reads the subscription tier. The minutes shown in Files measure this AXON
  connection. Check Colab directly for billing and the remaining units.
- **Disconnect Colab** closes AXON's connection. Code can continue running
  and consuming compute units. To release the assignment on Windows, choose
  **End runtime and erase temporary files** and confirm the runtime ID.
  This stops all sessions on that runtime, including other connected clients.
  Save temporary files first. If shutdown is unconfirmed, check active
  sessions in Colab before taking further action.

**Prerequisites for Drive transfers** include the isolated AXON Python runtime,
a Google project with Drive and [Google Picker](https://developers.google.com/workspace/drive/picker/guides/desktop-mobile-picker)
enabled, and an authorized Desktop OAuth client. AXON reads the absolute path
from `AXON_GOOGLE_DESKTOP_CLIENT` to an externally supplied Desktop client JSON.
Keep the file outside the workspace and source control. No client ships with
AXON. Without one, transfers stop before opening a browser. For manual use,
download a notebook in Colab and open the local copy in AXON, or select a
saved AXON notebook in Colab's upload dialog.

## Windows x64

Install Git for Windows, uv, PowerShell 7.3 or newer and stable Rust with the x64 MSVC toolchain, Visual Studio C++ build tools and the Windows SDK. From the repository root in PowerShell, run

```powershell
./scripts/setup-windows.ps1
cargo run --locked --release -- examples/makemore.ipynb
```

Setup installs Pyrefly and CPU PyTorch in `.venv` and verifies Harper in `target/tools`. Run `bash -o igncr scripts/test.sh` in Git Bash. Run `./scripts/smoke-chooser.ps1` in PowerShell on an interactive desktop to check both native pickers.

### Windows installer (preview)

Open **AXON Setup.exe** as a normal user. Choose Start menu (on by default) and/or
Desktop (off by default). Click **Install** to download the Python runtime and
packages. Allow several GB of disk space. Approve the Windows Installer prompt
for the x64 app in Program Files\AXON. Open AXON and right-click its taskbar
icon to pin it. Windows controls pinning. Local builds are unsigned. Verify the
source and publisher before running an installer.

App files and shortcuts are machine-wide. Each Windows account needs its own
setup for Python. Setup uses the bundled uv tool to prepare Python 3.13 under
`%LOCALAPPDATA%\AXON\python` and packages under `%LOCALAPPDATA%\AXON\runtime-313`.
It does not require PowerShell or uv on the student's PATH. Google sign-in is optional.
Use Windows Settings → Apps → Installed apps for removal. This removes the MSI
files and shortcuts. User runtimes, caches, settings and notebooks remain.
Interrupted setup can leave downloaded packages. Test on a clean machine before
distribution. This preview targets first installation, with upgrades pending.

Builders can run `./scripts/build-setup.ps1` in PowerShell 7.3+ from the repository
after the Windows build prerequisites above. The script expects the pinned
uv 0.9.30 win_amd64 Python wheel installation, Windows Installer, MakeCab and
the .NET Framework 4.x C# compiler. It prints the installer path and SHA-256.
Ship the combined Setup.exe. The internal MSI alone does not prepare Python.

In AXON, Ctrl+, opens Settings. Appearance → Accent color customizes highlights
independently of the theme. Clicking outside a dialog dismisses its top layer
like Escape, including an interrupt for a kernel input prompt. Clicking outside
Settings saves changes like the close button. Native Windows file pickers keep
their standard controls.

### Portable Windows ZIP

To build a ZIP after setup, run `./scripts/bundle-windows.ps1`. It takes the examples from Git HEAD.

**First lesson on Windows**

1. Extract the entire ZIP to a writable folder where you plan to keep AXON.
2. With PowerShell 7.3+ and uv on PATH, double-click **Setup AXON.cmd**. Review the package location and type INSTALL to proceed. Press Enter to cancel. Setup needs internet access.
3. Open **bin/axon.exe**. On a blank notebook, choose **Get started**, or press Ctrl+Shift+P and search for Get started. Pick Python basics, Explore data or Draw a plot.
4. Check the runtime selector. Local runs on this PC without a Google account. Colab sends code to Google after confirmation. Select the code cell and press Ctrl+Enter. Save with Ctrl+S.

For manual setup, open PowerShell in the extracted directory and run

```powershell
./setup-runtime.ps1
./bin/axon.exe share/axon/examples/mlp.ipynb
```

The first command downloads dependencies into `share/axon/venv`. Run it once before launching the editor. Windows Recycle Bin integration is still pending.

## Start from this checkout on Linux

From the repository root on Linux, run the following. The setup script creates a private Python environment, fetches development dependencies and downloads a checksum-verified Harper 3.4.0 server with curl. It installs CPU PyTorch by default. All scripts are executable from Fish or Bash.

```sh
./scripts/setup.sh
cargo run --release -- examples/makemore.ipynb
```

To use an existing PyTorch environment, run `env AXON_TORCH=skip ./scripts/setup.sh` and select that environment in the status bar. Plain notebooks work without torch. The Lens tests require it.

The other entry points are `cargo run --release`, `./scripts/dev.sh`, `./scripts/build.sh`, and `target/release/axon /path/to/workspace`. Use one path at a time. With no argument AXON restores saved paths from the previous session. Opening a notebook does not run its cells. Treat **Run**, **Visualize**, **Inspect run**, **Track metrics**, **Run dependents** and **Evaluate expression** as local code execution. Run only notebooks and interpreters you trust.

### Arch Linux prerequisites

Use a current Rust toolchain with Cargo, rustfmt and Clippy, plus uv. The native build needs a C/C++ toolchain, pkg-config, Clang, fontconfig, libxcb, libxkbcommon with X11 support, Wayland and OpenSSL. Install a Vulkan loader and GPU driver. The expected Arch package names include `base-devel rust clang pkgconf uv fontconfig libxcb libxkbcommon-x11 wayland openssl vulkan-icd-loader`. Radeon users normally use `vulkan-radeon`. AXON embeds JetBrains Mono 2.304 with its SIL Open Font License. System fonts supply the interface and missing glyphs. Check [Zed GPUI](https://gpui.rs/) and the [GPUI Kit repository](https://github.com/longbridge/gpui-kit) if your distribution differs.

The tested interpreter is CPython 3.13. The bridge uses jupyter_client and the selected interpreter needs ipykernel. Setup includes Pyrefly with PyTorch and NumPy shape stubs, NumPy, scikit-learn, Matplotlib, Seaborn, SciPy and pandas. Add PyTorch to a project interpreter when needed. The setup script chooses Python 3.13 via uv. Set `AXON_PYTHON_VERSION` before first setup to request a different supported interpreter. Development dependencies live under `.venv`. No activation is required.

### Install or use the binary bundle

- `./scripts/install.sh` builds and installs under `~/.local`, including a separate virtual environment in `share/axon/venv`. Put `~/.local/bin` on your desktop session's PATH. Choose an alternate user-owned location with `PREFIX`.
- For the **Linux archive**, extract it, enter `axon-linux-x86_64`, run `./setup-runtime.sh` once, then `./bin/axon share/axon/examples/mlp.ipynb`. The archive needs compatible Linux system libraries and uv for setup. The native program embeds the bridge sources. Keep its directory structure intact after setup.
- The [Arch PKGBUILD](packaging/arch/PKGBUILD) builds from the checkout. Run `makepkg` inside `packaging/arch`. The package uses system Python unless `AXON_PYTHON` points to a separate bridge environment. Install it with your usual package manager. The package does not install PyTorch.
- To uninstall a user installation, remove the AXON-specific files under the chosen prefix. These are `bin/axon`, `lib/axon/harper-ls`, `share/applications/axon.desktop`, `share/icons/hicolor/scalable/apps/axon.svg`, `share/licenses/axon` and `share/axon`. Save any edited example notebooks before removing that directory. For an Arch package, uninstall `axon` with your package manager. Leave `~/.config/axon` intact until any recovery files have been checked.

## Explore scikit-learn and NumPy

Press **Ctrl+Shift+P**, choose **Open ML example** and click **Run all**. This opens an unsaved copy of [the classical ML notebook](examples/classical_ml.ipynb). It uses synthetic data and runs locally without PyTorch. To use your own notebook, run your setup and training cells normally, then click the **Neural Lens** title to switch to **scikit-learn**. Click the title again to return to your previous Neural Lens tab.

- **Inspect** or the search icon lists compatible arrays and estimators. With scikit-learn active, click a known variable in code to inspect it. **Ctrl+I** on a model opens ML directly. In the Tensor tab, use **Explore columns in ML** for a NumPy vector or matrix.
- Choose `X_train`. Page through rows and columns, hover values and check possible shared storage. Profiles use up to 1,024 evenly spaced rows and six columns at a time. Correlations use rows that are finite across those columns. Constant columns have undefined correlations. Outlier counts use the 1.5 × IQR rule. Frequencies show up to eight common categories. In Tensor, non-finite counts for arrays over one million entries also use a sample.
- Choose `search` to see the best parameters, cross-validation scores, variation across folds and mean fit times. Open **Best estimator** and click **project** for PCA or **classify** for coefficients. Choose `forest` for impurity-based importance. Fitted status is inferred from public learned attributes. Inspection reads stored results. It never runs fit, transform or predict.
- The scikit-learn view marks previous results stale after a cell runs. **Refresh** reads the current kernel values. Closing or restarting the kernel clears the snapshots.

| ML action | Enter these example names | What to inspect |
| --- | --- | --- |
| Classify | `y_test y_pred X_test` | Click a confusion matrix count for row indices and feature previews. Rows are actual classes and columns are predictions. |
| Probabilities | `y_test p_positive X_test` | Use binary 0/1 labels and a vector of positive-class probabilities. Adjust the inclusive threshold in five percentage point steps. ROC AUC uses all scores. |
| Regression | `actual predicted features` | Compare actual and predicted values, the residual histogram and the ten largest absolute errors. R² is undefined for constant targets. |

Enter existing NumPy names separated by spaces or commas. The third name is optional. It supplies the first six feature values per row in the same order as the labels. AXON checks lengths and cannot verify row identity. Use nonempty 1D or 2D real numeric or fixed-width string arrays. Targets and predictions must each have one value per row. Evaluation covers up to one million rows, 32 MB of combined targets and predictions and 24 classes. Larger inputs require an explicit subset. Plots show at most 256 paired points. Accuracy, macro scores and error metrics use every supplied row. Undefined per-class precision, recall and F1 contribute zero.

## First recorded step

1. Open a **copy** of [Makemore](examples/makemore.ipynb). Autosave includes outputs, so a run can modify the file.
2. Select the first code cell. Click **Visualize** or press **Ctrl+Shift+V**. That executes the cell once. Prefer one training step per cell. A recording limit stops capture, while Python continues until completion or interruption.
3. In **Network → Tensor flow**, click an operation, scrub, or step. **Graph** shows its recorded producers and consumers. Click **update** to examine a parameter before and after an in-place write. **Diagnostics → Overview** shows new or changed scalar values, gradient norms, recorded layer outputs and parameter writes. Click a finding to open the operation, then its line number to return to the unchanged source when available. The backward pass computes gradients. The manual update loop changes the parameters.
4. Use **Tensor → Choose tensor** to select `W1`. Try **Gradients**, **Histogram**, and **Grid**. Expand **Slice** for higher ranks. Select `loss` to browse its autograd dependencies. Select an identifier and press **Ctrl+I** to inspect it directly. Complex expressions require the explicit **Evaluate expression** command.
5. For [the Sequential example](examples/mlp.ipynb), run setup normally first. Visualize the training cell, then inspect `model`. **Visualize** captures eager modules, including modules created during recording. **Inspect run** observes activations and backward gradients for modules present at capture start. Normal execution does not install recorder hooks.

Other examples cover [manual BatchNorm](examples/batchnorm.ipynb), [bigram counts and plots](examples/bigram.ipynb), [convolutions](examples/cnn.ipynb), and [attention](examples/transformer.ipynb).

## Using Neural Lens

The **Carbon** theme has a **Code / Lens** switch in the title bar. Switching to Lens hides the file sidebar to leave room for the editor and inspector. Toggle the sidebar back on with **Ctrl+B**. Expand the inspector with the diagonal arrows, or drag the divider. A saved theme still takes precedence.

- **Network → Architecture** opens the full recorded forward graph. Parallel paths, functional operations and skip connections follow observed tensor dependencies. Each layer call gets a separate column, including calls that share weights. Use **+** and **−** to zoom, drag to pan and choose **Fit** to see every branch. Expand Lens for more space. On narrow windows it expands over the editor.
- **Play** animates forward execution and then the observed backward traversal. The arrows jump to each pass. Pause, scrub or click a layer to inspect its inputs, outputs, direct parameters and available **Gradients**. Shared input and parameter gradients include all uses of the tensor in that backward call. The recorder saves the first gradient observed for each output. An absent gradient is different from a gradient of zero.
- Each column shows up to eight preview values. Mint and violet indicate positive and negative values, scaled within the column. A line bundle represents a tensor dependency. **Graph** lists raw producers and consumers. **Tensor flow** follows the complete event stream, including accumulation and updates. Replay uses saved values without running Python.
- **Tensor** shows live values and stored gradients. With the tab selected and the kernel idle, click a known tensor name in code. Hover the heatmap to inspect values. A live slice reports original tensor coordinates, while a packed recording reports preview indices. Expand **Details & export** for storage information, zoom, palettes and exports.
- **Diagnostics** groups the overview, intent checks, gradient history, experiment comparisons and data audit. Non-finite counts cover recorded outputs, which may include repeated values and intentional masks. Peak tanh saturation uses sampled values from the current trace.
- **Visualize** runs the selected cell once and opens **Network → Architecture**. Select a cell that executes a forward pass. If the same cell compares tensors, open **Tensor** for the comparison. If execution fails after recording starts, the graph shows the captured operations and **Details** opens the error. For the best coverage, create the model and optimizer in a preceding cell. Review flags such as possible broadcasting or parameters outside an optimizer can be intentional. A clean run does not establish that your objective is correct.
- **Track** runs the selected cell without PyTorch hooks. Keep training and validation scores in public Python, NumPy or PyTorch scalar names. Overview plots up to 2,048 finite readings per cell and name until kernel reset. The recorder compares the namespace before and after execution. A reused constant can be skipped and a loop contributes its final values.
- **Compare** takes two names such as `manual, activation.grad`. **Tensor → Check grads** pairs unambiguous derivative names with stored gradients, ignoring underscores. For intermediate activations call `retain_grad()` before backward. Real arrays and dense tensors must have identical shapes. Lens compares every entry using float64 with `atol=1e-8` and `rtol=1e-5` relative to the second operand. For custom tolerances, enter `actual, reference, rtol, atol` in **Compare**. Both tolerances must be finite and nonnegative. Non-finite pairs fail. Expand a difference to inspect a window around the largest error.
- With Lens open and an idle kernel, click a simple comparison call's function name, or select the call and press **Ctrl+I**. Lens recognizes common comparison functions and some Python helpers reading a gradient. It uses live names without executing the selected call. Complex arguments, custom tolerances and function semantics are not inferred. Use **Compare** to specify operands directly.
- Full checks copy data to the CPU and can slow down training. For long runs, prefer **Track** or trace a short step. Snapshot settings limit the recorded prefix. They do not limit temporary allocations. Existing settings are preserved.

### Training intent and experiments

Run model and optimizer setup normally. Choose **Visualize** on a short training cell. **Overview** lists evidence from loss operations, backward targets and optimizer steps. It can flag disagreement between a classification loss and a softmax on the same scores. An unrelated softmax on a separate branch does not establish a mismatch.

Open **Neural Lens → Diagnostics → Intent**. Choose **Minimize** or **Maximize** beside a recorded, named backward target, or enter the expectations below. Names refer to public variables in the current kernel. Clear a field by submitting it empty. Use **Visualize** again to check the new expectations.

| Field | Example | What Lens checks |
| --- | --- | --- |
| Objective direction | `max payoff` | The sign of the gradient reaching the named scalar during backward, combined with the optimizer's maximize setting. For `(-payoff).backward()`, select the original `payoff` by name. Mixed or missing evidence can leave direction unresolved. Momentum, regularization and other loss terms can change the actual update. |
| Prediction shape | `probabilities -1 * 10` | Last axis normalized over classes, any batch size, ten classes. Use `predictions * * 3` for shape only. The output is read at cell end. A live value can predate this trace. |
| Optimizer scope | `optimizer encoder head` | Compare the named optimizer's stepped trainable parameters with the requested module or parameter paths. Use names like `net.0` for submodules. Only one optimizer scope can be declared at a time. |
| Training curves | `min train_error validation_error` | Pair scalars recorded by the same **Track** or **Visualize** call. Use `max` for scores where higher is better. Positive gaps mean weaker validation. Two consecutive opposing changes trigger a review. |

- **Gradients** lets you step through optimizer calls. Expand a parameter to see pre-step L2 history, median and 95th percentile absolute gradient and zero percentage. Sparse COO values cover stored entries. A shift compares with the preceding 3–20 available norms. The highlighted range is a heuristic.
- **Runs** overlays measurements by reading number. Use consistent metric, optimizer and parameter names across cells. **New run** makes the current run a temporary baseline and starts fresh measurements without resetting model weights. **Save** stores a new named JSON file under `$AXON_HOME/lens-runs` (default `~/.config/axon/lens-runs`). **Baseline** opens one for comparison. Files contain names, cell keys, expectations, scalar readings and gradient summaries. Save before restarting the kernel to keep the active run. Model checkpoints and source code are excluded.
- **Data → Audit dataset** accepts `X`, `X y` or `X y X_valid y_valid` as space-separated variable names. Use dense real PyTorch tensors or numeric NumPy arrays with samples first. Lens scans finite rows, compares exact row identities, checks repeated inputs with conflicting targets and reports shape, count, non-finite and class coverage issues. Single integer labels are treated as classes. Overlap deserves review even when it is intentional. A permutation of unique targets can pass every check. Re-run after changing data.

Run `.venv/bin/python python/evaluate_training.py` for the training and data probes, or `.venv/bin/python python/evaluate_lens.py` for the earlier numerical diagnostics. See [the measurements and limitations](PROGRESS.md#neural-lens-evaluation).

## Matplotlib and Seaborn

Open **Plots → Open plotting example** in an empty notebook, then press **Run all**. The [plotting example](examples/plots.ipynb) uses seeded synthetic data and demonstrates training curves and a Seaborn activation heatmap. It requires the plotting packages, without PyTorch or a GPU.

Normal `plt.show()`, inline figures and Seaborn charts use high-resolution PNG output. Under **Settings → Editor → Plot style**, choose **Ember** for orange and lavender on charcoal, **Match editor** to use your IDE colors, or **Library defaults**. Run the plotting cell again after changing styles. Saved images stay unchanged. Your own Matplotlib or Seaborn styling takes precedence until you switch presets or restart the kernel.

Click a figure or **Explore** to open the viewer. Use the wheel or **+ / −** to zoom up to 8×, drag to pan, press **0** to fit, and use **← / →** to browse figures. **Ctrl+C** copies the raster, **Ctrl+S** exports its original pixels and **Escape** closes the viewer. Export paths are relative to the primary workspace folder unless absolute. Existing destinations are protected.

The crosshair shows interpolated axis coordinates on supported linear and logarithmic plots. It works from saved axis metadata even after the kernel exits. Values describe the cursor location and may fall between data points. Category, time and heatmap axes use numeric coordinates. For vector export use `fig.savefig("figure.svg")` from the notebook.

## Projects and files

Click **Open Folder** in Explorer or press **Ctrl+K** followed by **Ctrl+O**. The Linux file chooser needs a working XDG desktop portal. You can also drop a local directory onto AXON, pass a directory on the command line, or open **Folder path** from the command palette. **Open path** accepts a filename. Relative paths start at the first workspace folder.

Opening a folder switches Explorer and keeps existing tabs open. Use **Add folder to workspace** to work across several independent roots. Right-click a root to remove it from a multi-folder workspace. Closing AXON remembers open files, roots and expanded directories. The clock above the tree opens recent folders.

| Action | Linux shortcut |
| --- | --- |
| Open a folder | Ctrl+K then Ctrl+O, or Ctrl+Alt+O |
| Toggle Explorer focus, return to editor | Ctrl+Shift+E, Ctrl+1 |
| Open Git Source Control | Ctrl+Shift+G |
| Search file paths, search file contents | Ctrl+P, Ctrl+Shift+F |
| Command palette, keyboard shortcuts | F1 or Ctrl+Shift+P, Ctrl+K then Ctrl+S |
| Next tab, previous tab, reopen closed file | Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+Shift+T |
| Save all named files, close all saved tabs | Ctrl+K then S, Ctrl+K then Ctrl+W |
| Reveal in Explorer, copy active path, toggle Zen | Ctrl+K then R, Ctrl+K then P, Ctrl+K then Z |

With Explorer focused, use arrows to navigate, **Enter** to open, **F2** to rename and **Delete** to request Trash. **Ctrl+N** creates a file, **Ctrl+Shift+N** creates a folder, **Ctrl+D** duplicates, and **Ctrl+X/C/V** cuts, copies and pastes within AXON. Drag an item to move it or right-click for actions such as **Open in terminal**. Moves require a shared filesystem. AXON protects existing destinations and uses `gio trash` after confirmation. If the filesystem lacks Trash support the file stays in place. Recursive copies stop when encountering symlinks.

Open Python modules and UTF-8 text files up to 8 MiB beside notebooks. The workspace search checks saved text and notebook sources, skipping links and common dependency and build directories. It returns the first match on each matching line. Searches stop at 25,000 files, about 96 MiB of input or 500 results and skip files over 4 MiB. Hidden entries are configurable under **Settings → Workspace**.

### Git source control

Press **Ctrl+Shift+G**, click the branch icon in the left rail, or click the branch name in the status bar. AXON uses the system `git` executable. The path at the top identifies the repository. Click it to choose another workspace folder or the active file's directory. For a new project, choose **Initialize repository**.

- **Review changes.** Click a filename under **Changes** or **Staged changes** for a numbered diff. Notebook previews show cell sources by default. **Show JSON** includes saved outputs and metadata. Press **Esc** to return to the editor.
- **Commit.** Save the files you want to include. Use **+** to stage a file or **−** to unstage it. The controls beside section headings apply across the repository. Staging uses the entire saved file, including notebook outputs. Enter a message and press **Ctrl+Enter** in that field to commit the index.
- **Branches.** Click the branch name to search local and remote branches. Selecting a branch switches to it. The branch-plus button creates a branch and switches to it. Use the compare icon beside a branch to inspect differences from HEAD without switching, or the graph icon to filter the commit list.
- **Commits.** Select a graph entry to see its message, author, date, changed files and patch. Use **Copy SHA** for the full hash. Search by subject, author or abbreviated hash among the loaded commits. **Load more commits** adds 60 at a time, up to 600.
- **Remotes.** The cloud button fetches remote updates. **↓** shows incoming commits and **↑** shows outgoing commits relative to the upstream. Pull requires a fast-forward. Push asks you to confirm the destination. Remote commands use your configured Git credentials. Use the terminal for interactive authentication, conflict resolution, merges and rebases.

### Markdown files and writing tools

Open a `.md`, `.markdown`, `.mdown` or `.mkd` file in Explorer. The file toolbar offers **Source**, **Split** and **Preview**. **Ctrl+Shift+V** toggles full preview. **Ctrl+K** then **V** opens a live preview on the right. **Esc** returns to source. Preview uses the current buffer, including unsaved edits. Each tab keeps its own view while open. The panes scroll independently.

The native renderer supports headings, lists, tables, fenced code, equations and local PNG/JPEG images under the document directory. Remote images and symlinks are blocked. HTTP and HTTPS links open only on click. Previewing a file does not start a kernel or execute code blocks.

**Harper** checks English spelling and grammar locally after a pause in typing. Select an underline and press **Ctrl+.**, or click **Harper** in the status bar. Choose a replacement marked with an arrow to apply it, or select the message alone to highlight the original. **Ctrl+Z** undoes a replacement. Turn checks off in **Settings → Editor → Writing**.

AXON integrates the [Harper language server](https://writewithharper.com/docs/integrations/language-server) used by the [Zed extension](https://github.com/zed-extensions/harper). It checks the active Markdown or text file, supported source comments and notebook cells while editing. Checks cover up to 512 KiB and display the first 64 findings. For an existing checkout, `./scripts/setup-harper.sh` installs just the server for x86_64 or aarch64 Linux. Set `AXON_HARPER_LS` to an absolute executable path to override the bundled server.

## Editor

| Action | Shortcut |
| --- | --- |
| New, open, save, save a copy, close tab | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+W |
| Quick open, commands, sidebar, settings | Ctrl+P, Ctrl+Shift+P, Ctrl+B, Ctrl+, |
| Execute, advance, insert below and advance | Ctrl+Enter, Shift+Enter, Alt+Enter |
| Inspect, visualize | Ctrl+I, Ctrl+Shift+V |
| Find a matching cell, replace all across cells | Ctrl+F, Ctrl+H |
| Show inferred type and shape | Hover or Ctrl+K then Ctrl+I |
| Complete, documentation, definition, format | Ctrl+Space, Shift+F1, F12, Ctrl+Shift+I |
| Toggle cell comments, undo, redo | Ctrl+/, Ctrl+Z, Ctrl+Shift+Z |
| Edit, command mode | Enter, Escape |
| Move or extend cell selection in command mode | J / K, Shift+J / Shift+K |
| Insert above or below, delete, undo cell operation | A / B, D D, Z |
| Markdown or code in command mode | M / Y |

Click in code to type. Use **+ Code** or **Markdown** under the last cell to append a cell, or use the **+** in the selected cell's header to insert below it. Newly inserted cells take keyboard focus. Select a cell and press **Enter** to edit, or double-click a Markdown preview. The **Edit** button also opens Markdown source. Use **Preview**, **Esc** or **Ctrl+Enter** to render Markdown. **Shift+Enter** renders and advances. These Markdown shortcuts do not execute adjacent Python cells.

Notebook Markdown cells open in preview mode alongside saved outputs. AXON prepares nearby previews on open and reuses parsed cells while scrolling. Write `$x_i$` for math in a sentence or `$$y = \frac{a}{b}$$` for a larger, centered equation. Aligned equations, basic matrices and boxed formulas are supported. Unsupported formulas fall back to source.

Equations render in the background using the bridge's Matplotlib, independently of the notebook kernel. Rendering leaves notebook JSON unchanged. To clear the 4 MiB local equation image cache, close AXON and delete `equations-v2.json` in the AXON settings directory.

Drag a cell's empty header area to reorder. The command palette also exposes split, merge, duplicate, raw cells, folding, diagnostics, run ranges, script export, stripped copies, recent files, recovery, and Zen mode. Use a unique filename for Save As and exports. Existing destinations are protected.

### Python suggestions and types

AXON uses a local Pyrefly language server in Python files and code cells. Type two letters, enter a dot after a name, or press **Ctrl+Space** to open suggestions at the caret. Use **↑** and **↓** to select, **Enter** or **Tab** to accept, and **Esc** to dismiss. The menu displays symbols and their kinds. It sends no code to an AI service.

Hover a name or press **Ctrl+K** then **Ctrl+I** to see its inferred type. For example, put `import torch` and `features = torch.randn(32, 128)` in one cell and `logits = features @ torch.randn(128, 10)` in the next. Hovering `logits` shows `torch.Tensor[[32, 10]]` without executing either cell. [Pyrefly shape stubs](https://pyrefly.org/en/docs/tensor-shapes-setup/) cover supported PyTorch and NumPy operations. Unknown dimensions and unsupported operations may produce incomplete types. Inspect a running kernel for actual values.

Pyrefly reads code in notebook order through the target cell. It can see unsaved source, local modules and packages in the selected environment. Out-of-order kernel state, magics and dynamic imports can differ from this static view. AXON installs its own analysis tools separately from project environments. Rerun `./scripts/setup.sh` when upgrading an older checkout.

### Appearance

Press **Ctrl+,** or use the Settings gear. Expand a category to jump to a section. **Ctrl+F** filters categories and shortcuts. **Esc** clears a search first. Use **Ctrl+Shift+E** to focus the navigation pane, **↑/↓** to switch categories, and **Apply** or **Ctrl+S** to save and stay open. **OK**, **×** and **Esc** save and close Settings. Choose **Cancel** to discard changes since the last save.

Under **Appearance** choose Carbon, [Ayu Dark](https://github.com/ayu-theme/ayu-colors/blob/master/themes/dark.yaml), Tokyo Night, One Dark Pro or Nord from **Color Theme**. AXON defaults to Carbon unless you have saved a theme. Each preset sets the notebook chrome, Settings popup, editor syntax, terminal palette and selection colors. Choose **Syntax colors** to override individual tokens such as keywords or comments with a six-digit hex value. Clear a token's value to return to the current preset. Overrides persist across theme changes.

**Icon Theme** previews the icons used in Explorer, tabs, Quick Open, search results and Source Control. Choose [Symbols](https://github.com/miguelsolorio/vscode-symbols) (default) or AXON. The Symbols icons and associations come from [zed-symbols](https://github.com/sebastiandotdev/zed-symbols) 1.2.0 under the MIT license.

**Font family** searches installed fonts and includes a preview. The editor and terminal share the selected family and size. JetBrains Mono ships in regular, italic, bold and bold italic. Use a monospace family to keep the terminal grid aligned. **Corner Radius** accepts 0–24 pixels. Appearance changes preview live. The Keymap page lists default shortcuts. To add custom bindings, use **Edit in settings.toml** and relaunch after saving.

### Integrated terminal

Press **Ctrl+J** or **Ctrl+grave** to show or hide the bottom panel. The first open starts an interactive shell in the explorer directory. Further toggles preserve the session. The down arrow beside **+** sets the default executable for new shells. The system login shell is used by default. The shell inherits the app environment independently of the notebook kernel. Activate your virtual environment in the shell if needed.

| Terminal action | Control |
| --- | --- |
| Start a separate session | Ctrl+Shift+grave or **+** |
| Split the active group | Ctrl+Shift+5 or the columns icon |
| Switch between shells | Ctrl+PageUp / Ctrl+PageDown or click a tab |
| Resize or maximize | Drag the top edge or a pane divider, or use the expand icon |
| Copy and paste | Ctrl+Shift+C / Ctrl+Shift+V |
| Select a word, a line or all history | Double-click, triple-click or Ctrl+Shift+A |
| Search backward, repeat search | Ctrl+Shift+F, F3 |
| Scroll a page, jump to top or bottom | Shift+PageUp / PageDown, Shift+Home / End |
| Zoom the terminal, reset zoom | Ctrl+wheel, Ctrl+0 |
| Clear scrollback and request a redraw | Ctrl+Shift+K |
| End the active shell | Ctrl+Shift+W or the trash icon |

Click inside a pane to focus it. Ctrl+C interrupts the foreground program. Right-click for terminal actions. Hold Shift for text selection while an application captures mouse input. Closing the panel with **×** hides running shells. Closing AXON ends them. Shell commands run with your own permissions.

### Environments and recovery

Open **Python environments** with the Python button at the top, the status bar interpreter, or **Ctrl+Shift+P → Python environment**. The heading shows the target folder. Opening the manager discovers paths without running project interpreters. Selecting a row runs that Python to read package information. Only select trusted executables and install trusted packages.

1. Choose **Create with uv**, enter a fresh directory name such as `.venv` or `.venv 3.13` to request a version, and press Enter. **Create with venv** uses the selected interpreter and pip. Both include ipykernel, NumPy, scikit-learn, Matplotlib, Seaborn and SciPy. Installation needs a package index or populated caches. AXON leaves existing directories alone.
2. To reuse an environment, select its row or enter the absolute path to its Python executable. AXON lists project environments, installed uv interpreters, common Conda paths, active environments and Python kernelspec executables. Missing dependencies appear beside their names. **Kernel + plots + ML** installs the notebook dependencies in a writable virtual environment. After an interrupted setup, refresh and inspect the folder before retrying.
3. Use **Install** for space-separated names or exact pins such as `numpy pandas==3.0.0`. Filter installed packages by name. The minus button requests confirmation before uninstalling. These changes target the selected venv directly. Use the terminal for project dependency declarations, `uv add` and `uv sync`. AXON leaves `pyproject.toml` and `uv.lock` unchanged.
4. Choose **Use for project** to switch the current tab and remember the interpreter for future tabs under this project root. Switching a running kernel requires confirmation and clears its live variables. Other open tabs keep their kernels. Open a new terminal to inherit the selected venv through PATH and VIRTUAL_ENV. Existing shells stay unchanged. Restart kernels after changing packages.

System Python, Conda environments and AXON's private bridge are read-only in the package manager. Kernels require ipykernel and use the selected executable directly. Kernelspec wrapper arguments and non-Python kernels are unsupported.

Settings, session data and recovery notebooks live under `~/.config/axon` or `AXON_HOME`. Edit the generated `settings.toml` and relaunch for other settings. Examples of accepted keys follow.

```toml
theme = "Carbon"
plot_style = "Ember"
font_family = "JetBrains Mono"
font_size = 14.0
cell_radius = 12.0
terminal_height = 264.0
shell = ""
scrollback = 10000
line_height = 1.5
wrap = false
autosave_ms = 1800
trace_mb = 512
trace_ops = 2048
minimap = 64.0
primary = 0x8b9cff
large_grad = 100.0
small_grad = 0.0000001
update_warning = 0.2

[syntax]
keyword = "#bb9af7"
function = "#7aa2f7"

[shortcuts]
ctrl-alt-r = "Restart and run all"
```

Set `autosave_ms = 0` for recovery snapshots only. Unsaved tabs also use recovery snapshots. **Recover** lists saved copies. Use Save As to write the selected copy to a new file. The interval before the first snapshot is unprotected. If a file changes on disk, use Save As and reconcile it with the changed file. AXON refuses to replace a symlink.

To diagnose a missing kernel, check that `/absolute/path/to/python -m ipykernel --version` works. Use `AXON_PYTHON` to override the bridge executable independently of a tab's kernel. Markdown math uses the bridge's Matplotlib. For testing, see [CONTRIBUTING.md](CONTRIBUTING.md).
