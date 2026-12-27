use super::*;
use anyhow::{Context as _, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::{
    io::{BufRead, BufReader, Write},
    process::Stdio,
};

type Reply = async_channel::Sender<Result<V>>;
const PICKER: &str = "Choose another notebook in Google Picker…";

#[derive(Clone)]
struct Link(async_channel::Sender<Request>);

struct Request {
    job: V,
    reply: Reply,
    stop: Option<async_channel::Receiver<()>>,
}

impl Link {
    fn new() -> Self {
        let (tx, rx) = async_channel::bounded::<Request>(1);
        std::thread::spawn(move || {
            let mut process = None;
            while let Ok(Request {
                job,
                reply: respond,
                stop,
            }) = rx.recv_blocking()
            {
                let result = (|| {
                    if process.is_none() {
                        process = Some(Helper::start()?);
                    }
                    process.as_mut().unwrap().call(job, stop)
                })();
                let failed = result.is_err();
                if respond.send_blocking(result).is_err() || failed {
                    break;
                }
            }
        });
        Self(tx)
    }

    async fn request(&self, job: V) -> Result<V> {
        self.send(job, None).await
    }
    async fn send(&self, job: V, stop: Option<async_channel::Receiver<()>>) -> Result<V> {
        let (tx, rx) = async_channel::bounded(1);
        self.0
            .try_send(Request {
                job,
                reply: tx,
                stop,
            })
            .map_err(|_| anyhow::anyhow!("Session closed or busy"))?;
        rx.recv().await.context("Session ended")?
    }
}

struct Helper {
    child: std::process::Child,
    output: BufReader<std::process::ChildStdout>,
    _dir: tempfile::TempDir,
}

impl Helper {
    fn start() -> Result<Self> {
        let python = kernel::bridge_python();
        ensure!(python.is_absolute(), "Use an isolated AXON runtime");
        let dir = tempfile::tempdir()?;
        fs::write(
            dir.path().join("colab_drive.py"),
            include_str!("../python/colab_drive.py"),
        )?;
        fs::write(
            dir.path().join("colab_session.py"),
            include_str!("../python/colab_session.py"),
        )?;
        let mut child = kernel::python_command(python)
            .args([
                "-I",
                "-u",
                "-c",
                "import sys; sys.path.insert(0,'.'); import colab_session; colab_session.serve()",
            ])
            .current_dir(dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let output = BufReader::new(child.stdout.take().context("No session pipe")?);
        Ok(Self {
            child,
            output,
            _dir: dir,
        })
    }

    fn call(&mut self, job: V, stop: Option<async_channel::Receiver<()>>) -> Result<V> {
        writeln!(
            self.child.stdin.as_mut().context("Session closed")?,
            "{job}"
        )?;
        let mut line = String::new();
        let bytes = if let Some(stop) = stop {
            let input = self.child.stdin.as_mut().context("Session closed")?;
            let run_id = &job["run_id"];
            std::thread::scope(|scope| -> Result<usize> {
                let signal = scope.spawn(|| -> std::io::Result<()> {
                    if stop.recv_blocking().is_ok() {
                        writeln!(input, "{}", json!({"op":"interrupt","run_id":run_id}))?;
                    }
                    Ok(())
                });
                let read = self.output.read_line(&mut line);
                stop.close();
                signal
                    .join()
                    .map_err(|_| anyhow::anyhow!("Colab interrupt worker stopped"))??;
                Ok(read?)
            })?
        } else {
            self.output.read_line(&mut line)?
        };
        ensure!(bytes > 0, "Colab helper stopped. Check remote state.");
        let reply: V = serde_json::from_str(&line)?;
        if let Some(error) = reply["error"].as_str() {
            bail!("{error}")
        }
        Ok(reply)
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.child.stdin.take();
        if let Err(e) = self.child.wait() {
            tracing::error!("Colab helper exit: {e}")
        }
    }
}

#[derive(Default)]
pub struct Cloud {
    #[cfg(windows)]
    pub browser: project::tree::CloudBrowser,
    sync: Option<usize>,
    synced_rev: Option<u64>,
    connected_since: Option<Instant>,
    syncing: bool,
    generation: usize,
    gpu: Option<Link>,
    runtime: Option<String>,
    cpu: bool,
    busy: bool,
    run_id: u64,
    running: Option<usize>,
    stop: Option<async_channel::Sender<()>>,
    queue: std::collections::VecDeque<V>,
    total: usize,
}

impl Cloud {
    pub fn synced_tab(&self, id: usize) -> bool {
        self.sync == Some(id)
    }
    pub fn sync_label(&self, tab: &Tab) -> &'static str {
        if tab.path.is_some() {
            "Local file"
        } else if !self.synced_tab(tab.id) {
            "Unsaved copy"
        } else if self.running(tab.id) {
            "Sync paused while running"
        } else if self.synced_rev == Some(tab.rev) {
            "Drive synced"
        } else {
            "Drive changes pending"
        }
    }
    #[cfg(windows)]
    pub fn connection_label(&self) -> String {
        let minutes = self
            .connected_since
            .map_or(0, |start| start.elapsed().as_secs() / 60);
        format!("{} • {minutes} min connected", self.target())
    }
    pub fn stop_sync(&mut self) {
        self.generation += 1;
        self.sync = None;
        self.syncing = false;
        self.synced_rev = None;
    }
    pub fn running(&self, id: usize) -> bool {
        self.running == Some(id)
    }
    pub fn target(&self) -> &'static str {
        if self.runtime.is_none() {
            "Connect Colab"
        } else if self.cpu {
            "Colab CPU"
        } else {
            "Colab GPU"
        }
    }
    pub fn connected(&self) -> bool {
        self.runtime.is_some()
    }
    #[cfg(windows)]
    pub fn working(&self) -> bool {
        self.busy
    }
    #[cfg(all(windows, feature = "ui-smoke"))]
    pub fn fixture_runtime(&mut self) {
        self.runtime = Some("runtimes/fixture".into());
    }
    #[cfg(all(windows, feature = "ui-smoke"))]
    pub fn fixture_queue(&mut self) {
        self.fixture_runtime();
        let (tx, rx) = async_channel::bounded::<Request>(1);
        self.gpu = Some(Link(tx));
        std::thread::spawn(move || {
            while let Ok(request) = rx.recv_blocking() {
                let job = request.job;
                let response = if job["op"] == "restart" {
                    json!({"status":"Fixture restarted","restarted":true})
                } else {
                    if job["code"] == "wait" {
                        request.stop.unwrap().recv_blocking().unwrap();
                    }
                    json!({"outputs":[job["code"]],"count":3,"seconds":0.25,"failed":job["code"]=="error"})
                };
                request.reply.send_blocking(Ok(response)).unwrap();
            }
        });
    }
    #[cfg(any(windows, feature = "ui-smoke"))]
    pub fn sync_active(&self) -> bool {
        self.syncing
    }
    #[cfg(all(windows, feature = "ui-smoke"))]
    pub fn fixture_sync(&mut self, id: usize, rev: u64) {
        self.sync = Some(id);
        self.syncing = true;
        self.synced_rev = Some(rev);
    }
    pub fn status(&self, id: usize, message: &str) -> String {
        let mut parts = Vec::new();
        if self.sync == Some(id) {
            parts.push("Drive sync")
        }
        if let Some(name) = &self.runtime {
            parts.push(if !cfg!(windows) {
                name
            } else if self.cpu {
                "Colab CPU connected"
            } else {
                "Colab GPU connected"
            })
        }
        if self.running(id) {
            parts.push(if self.stop.is_some() {
                "Running"
            } else {
                "Stopping"
            });
        } else if self.busy {
            parts.push("Colab busy")
        }
        if !message.is_empty() {
            parts.push(message)
        }
        parts.join(" • ")
    }
}

pub(super) fn unpack(reply: &V) -> Result<Vec<u8>> {
    let data = STANDARD.decode(reply["data"].as_str().context("No remote data")?)?;
    ensure!(data.len() <= 5_000_000, "File exceeds 5 MB");
    Ok(data)
}

impl Axon {
    fn open_drive(&mut self, sync: bool, id: Option<String>, cx: &mut Context<Self>) {
        if sync {
            self.start_sync(id, cx)
        } else {
            self.drive_transfer(None, id, cx)
        }
    }

    pub fn choose_drive(&mut self, sync: bool, w: &mut Window, cx: &mut Context<Self>) {
        if cfg!(windows) {
            self.account_request(json!({"op":"list","sync":sync}), w, cx)
        } else {
            self.open_drive(sync, None, cx)
        }
    }

    fn account_request(&mut self, job: V, w: &mut Window, cx: &mut Context<Self>) {
        let list = job["op"] == "list";
        if self.drive_busy
            || (!list && (self.cloud.busy || self.cloud.syncing || self.cloud.runtime.is_some()))
        {
            self.message =
                "Finish transfers, stop sync and disconnect the runtime before changing accounts"
                    .into();
            cx.notify();
            return;
        }
        if !list {
            #[cfg(windows)]
            {
                self.cloud.browser = Default::default();
            }
            self.cloud.gpu = None;
        }
        self.drive_busy = true;
        self.message = "Checking Google sign-in".into();
        let sync = job["sync"] == true;
        cx.spawn_in(w, async move |weak, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { colab::google_job(job) })
                .await;
            let _ = weak.update_in(cx, |s, w, cx| {
                s.drive_busy = false;
                match result {
                    Err(e) => s.message = e.to_string(),
                    Ok(reply) if list && reply["picker"] == true => s.open_drive(sync, None, cx),
                    Ok(reply) if list => {
                        if s.dialog.is_some() {
                            s.message = "Another dialog is open • repeat the Drive command".into();
                        } else if let Some(files) = reply["files"].as_object() {
                            let mut options = vec!["Cancel".to_owned(), PICKER.to_owned()];
                            options.extend(files.keys().cloned());
                            s.cloud_prompt(
                                "Drive notebooks shared with AXON",
                                options,
                                json!({"op":"choose_drive","sync":sync,"files":files}),
                                w,
                                cx,
                            );
                            s.message.clear();
                        } else {
                            s.message = "Missing Drive list".into()
                        }
                    }
                    Ok(reply) => {
                        s.message = reply["status"]
                            .as_str()
                            .unwrap_or("Missing Google response")
                            .into()
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn start_sync(&mut self, file: Option<String>, cx: &mut Context<Self>) {
        if self.cloud.syncing {
            return;
        }
        self.cloud.syncing = true;
        self.cloud.generation += 1;
        let generation = self.cloud.generation;
        self.message = "Opening Drive notebook".into();
        cx.spawn(async move |weak, cx| {
            let link = Link::new();
            let mut baseline = None;
            let outcome: Result<()> = async {
                loop {
                    let (snapshot, rev) = weak.update(cx, |s, _| {
                        let rev = s
                            .tabs
                            .iter()
                            .find(|t| s.cloud.synced_tab(t.id))
                            .map(|t| t.rev);
                        (s.sync_snapshot(generation), rev)
                    })?;
                    let snapshot = snapshot?;
                    let Some(book) = snapshot else {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        continue;
                    };
                    let mut job = json!({"op":"sync","id":file});
                    if book != baseline
                        && let Some(local) = &book
                    {
                        let data = local.encode(false)?;
                        ensure!(data.len() <= 5_000_000, "Notebook exceeds 5 MB");
                        job["data"] = json!(STANDARD.encode(data));
                    }
                    let reply = link.request(job).await?;
                    if reply.get("data").is_some() {
                        let remote = Book::parse(&unpack(&reply)?)?;
                        weak.update(cx, |s, cx| {
                            s.apply_remote(generation, baseline.as_ref(), remote.clone(), cx)?;
                            if let Some(t) = s.tabs.iter_mut().find(|t| Some(t.id) == s.cloud.sync)
                            {
                                t.cloud_name = reply["title"].as_str().map(str::to_owned);
                                s.cloud.synced_rev = Some(t.rev);
                            }
                            Ok::<(), anyhow::Error>(())
                        })??;
                        baseline = Some(remote);
                    } else {
                        weak.update(cx, |s, cx| {
                            if s.cloud.generation == generation {
                                s.cloud.synced_rev = rev;
                                cx.notify();
                            }
                        })?;
                        baseline = book;
                    }
                    cx.background_executor()
                        .timer(Duration::from_secs(15))
                        .await;
                }
            }
            .await;
            if let Err(e) = outcome {
                let _ = weak.update(cx, |s, cx| {
                    if s.cloud.generation == generation {
                        s.cloud.stop_sync();
                        s.message = format!("Drive sync stopped • {e}");
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    // Outer None means wait for the local operation. Inner None starts the Picker.
    fn sync_snapshot(&self, generation: usize) -> Result<Option<Option<Book>>> {
        ensure!(self.cloud.generation == generation, "Sync cancelled");
        let Some(id) = self.cloud.sync else {
            return Ok(Some(None));
        };
        let t = self
            .tabs
            .iter()
            .find(|t| t.id == id)
            .context("Synced tab closed")?;
        ensure!(t.path.is_none(), "Save As ends Drive sync");
        if t.saving || t.inflight.is_some() || !t.queue.is_empty() || self.cloud.running(t.id) {
            return Ok(None);
        }
        Ok(Some(Some(t.book.clone())))
    }

    fn apply_remote(
        &mut self,
        generation: usize,
        baseline: Option<&Book>,
        remote: Book,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        ensure!(self.cloud.generation == generation, "Sync cancelled");
        if let Some(id) = self.cloud.sync {
            let i = self
                .tabs
                .iter()
                .position(|t| t.id == id)
                .context("Synced tab closed")?;
            let t = &self.tabs[i];
            ensure!(
                t.path.is_none()
                    && !t.saving
                    && !t.editing
                    && Some(&t.book) == baseline
                    && t.tx.is_none()
                    && t.inflight.is_none()
                    && !self.cloud.running(t.id)
                    && t.queue.is_empty()
                    && self.dialog.is_none(),
                "Remote changes while tab busy or edited • preserve local copy with Save As"
            );
            let remote_target = t.colab_run;
            self.tabs[i] = Tab::new(
                self.next_id,
                remote,
                None,
                None,
                t.python.clone(),
                Default::default(),
            );
            self.next_id += 1;
            self.tabs[i].colab_run = remote_target;
            self.cloud.sync = Some(self.tabs[i].id);
            self.dirty(i, cx);
            if self.active == i {
                self.issues.clear();
                self.viewer = None;
            }
        } else {
            self.add(remote, None, None);
            self.cloud.sync = Some(self.tab().id);
            self.dirty(self.active, cx);
            self.reveal_tab(cx);
        }
        self.message = "Drive sync • remote copy loaded".into();
        cx.notify();
        Ok(())
    }

    fn cloud_prompt(
        &mut self,
        title: &str,
        options: Vec<String>,
        job: V,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prompt(title, options, "", w, cx);
        if let Some(d) = &mut self.dialog {
            d.cloud_job = Some(job)
        }
    }

    pub(super) fn colab_command(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        if cmd == "Interrupt" {
            if self.cloud.running(self.tab().id) {
                self.cloud.queue.clear();
                self.message = match self.cloud.stop.take() {
                    Some(tx) if tx.try_send(()).is_ok() => "Interrupt requested • queue cleared",
                    Some(_) => "Cell already finished • queue cleared",
                    None => "Waiting for Colab to stop",
                }
                .into();
            } else {
                self.message = "No running Colab cell in this notebook".into();
            }
            return;
        }
        if self.cloud.busy {
            self.message = "Wait for the current Colab request".into();
            return;
        }
        if !self.cloud.connected() {
            self.cloud_action("Colab: Choose runtime", w, cx);
            return;
        }
        let t = self.tab();
        let end = t.book.cells.len();
        let range = match cmd {
            "Restart" => 0..0,
            "Run above" => 0..t.current,
            "Run below" => t.current..end,
            "Run selected" => t.selection(),
            "Advance" => t.current..t.current + 1,
            _ => 0..end,
        };
        let cells: Vec<_> = range
            .filter_map(|index| {
                let c = t.book.cells.get(index)?;
                if c.kind() != "code" {
                    return None;
                }
                Some(json!({
                    "op":"run", "inline":true, "tab":t.id, "key":c.key,
                    "code":c.source(), "index":index, "advance":cmd=="Advance"
                }))
            })
            .take(8193)
            .collect();
        if cells.len() > 8192 {
            self.message = "Queue limit reached (8192 cells)".into();
            return;
        }
        if cmd != "Restart" && cells.is_empty() {
            self.message = "No code cells in this selection".into();
            return;
        }
        let restart = cmd.starts_with("Restart");
        let count = cells.len();
        let job = json!({"op":"batch","tab":t.id,"cells":cells,"restart":restart});
        if restart {
            let action = if count == 0 {
                "Restart shared kernel".into()
            } else {
                format!("Restart and send {count} code cells to Colab")
            };
            self.cloud_prompt(
                "Restart clears variables in all connected tabs. Compute may cost units.",
                vec!["Cancel".into(), action],
                job,
                w,
                cx,
            );
        } else if t.colab_approved {
            self.cloud_submit(job, "Run".into(), w, cx);
        } else {
            self.cloud_prompt(
                "Allow this tab to send code to Colab this session? Usage may cost units.",
                vec![
                    "Cancel".into(),
                    format!("Run {count} code cells from {}", t.display_title()),
                ],
                job,
                w,
                cx,
            );
        }
    }
    fn next_colab(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.cloud.queue.pop_front() else {
            return;
        };
        if !self.colab_matches(&job) {
            self.cloud.queue.clear();
            self.message = "Queue stopped • notebook closed or queued cell changed".into();
            return;
        }
        self.gpu_request(job, w, cx);
    }
    fn colab_matches(&self, job: &V) -> bool {
        self.tabs.iter().any(|t| {
            job["tab"] == t.id && t.colab_run && {
                let matches = |c: &Cell| {
                    c.kind() == "code" && job["key"] == c.key && job["code"] == c.source()
                };
                if let Some(index) = job["index"].as_u64() {
                    t.book.cells.get(index as usize).is_some_and(matches)
                } else {
                    t.book.cells.iter().any(matches)
                }
            }
        })
    }
    pub fn cloud_action(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        match cmd {
            #[cfg(windows)]
            "Colab: Choose runtime" if !self.cloud.busy => {
                let mut options = vec!["Cancel".into(), "Local Python".into()];
                options.push(if self.settings.default_colab {
                    "Make Local the default".into()
                } else {
                    "Make Colab the default".into()
                });
                if self.cloud.runtime.is_some() {
                    options.extend([
                        "Use connected Colab kernel".into(),
                        "Check Colab plan".into(),
                        "Disconnect Colab".into(),
                        "End runtime and erase temporary files…".into(),
                    ]);
                } else {
                    options.extend([
                        "Connect existing CPU".into(),
                        "Connect existing GPU".into(),
                        "Provision GPU".into(),
                        "Check runtime and GPU eligibility".into(),
                    ]);
                }
                self.cloud_prompt(
                    if self.cloud.connected() {
                        "Shared kernel • Disconnect leaves compute running"
                    } else {
                        "Choose where to run this notebook"
                    },
                    options,
                    json!({"op":"target","tab":self.tab().id}),
                    w,
                    cx,
                );
            }
            #[cfg(windows)]
            "Colab: Remember Drive sign-in"
            | "Colab: Remember runtime sign-in"
            | "Colab: Forget Google sign-ins" => {
                let (op, label) = match cmd {
                    "Colab: Remember Drive sign-in" => {
                        ("remember_drive", "Remember Drive and choose a notebook")
                    }
                    "Colab: Remember runtime sign-in" => {
                        ("remember_runtime", "Remember Colab runtime access")
                    }
                    _ => ("forget", "Remove both local sign-ins for this client"),
                };
                self.cloud_prompt(
                    "Windows Credential Manager",
                    vec!["Cancel".into(), label.into()],
                    json!({"op":op}),
                    w,
                    cx,
                );
            }
            "Colab: Stop Drive sync" => {
                self.cloud.stop_sync();
                self.message = "Sync stopped • an in-flight save may finish".into();
            }
            "Colab: Start two-way Drive sync" => {
                if self.cloud.syncing {
                    self.message = "Stop current sync first".into();
                    return;
                }
                self.cloud_prompt(
                    "Sync selected Drive notebook including outputs and edits?",
                    vec!["Cancel".into(), "Enable two-way sync".into()],
                    json!({"op":"sync"}),
                    w,
                    cx,
                );
            }
            "Colab: Disconnect GPU" | "Colab: Disconnect runtime" if !self.cloud.busy => {
                #[cfg(windows)]
                {
                    self.cloud.browser.clear_runtime();
                }
                for tab in &mut self.tabs {
                    tab.colab_approved = false;
                }
                self.cloud.gpu = None;
                self.cloud.runtime = None;
                self.cloud.connected_since = None;
                self.message = "Disconnected • stop the runtime in Colab to end usage".into();
            }
            _ if self.cloud.busy => self.message = "A runtime request is in progress".into(),
            #[cfg(windows)]
            "Colab: Check runtime and GPU eligibility" => {
                if self.cloud.runtime.is_some() {
                    self.message = "Disconnect the current runtime first".into();
                    return;
                }
                self.cloud.gpu = Some(Link::new());
                self.gpu_request(json!({"op":"eligibility"}), w, cx);
            }
            "Colab: Connect existing GPU" | "Colab: Provision GPU" => {
                if self.cloud.runtime.is_some() {
                    self.message = "Disconnect the current runtime first".into();
                    return;
                }
                self.cloud.gpu = Some(Link::new());
                self.gpu_request(
                    json!({"op":if cmd.ends_with("existing GPU"){"existing"}else{"specs"}}),
                    w,
                    cx,
                );
            }
            #[cfg(windows)]
            "Run in Colab" if self.cloud.runtime.is_none() => {
                self.cloud_action("Colab: Choose runtime", w, cx);
            }
            _ if self.cloud.runtime.is_none() => {
                self.message = "Connect a Colab runtime first".into()
            }
            "Colab: Download runtime file" => self.cloud_prompt(
                "Relative Jupyter path • notebook or UTF-8 text",
                vec![],
                json!({"op":"fetch"}),
                w,
                cx,
            ),
            "Colab: Upload tab to runtime" => match colab::Upload::snapshot(self.tab()) {
                Ok(u) => self.cloud_prompt(
                    "Send a new runtime copy including outputs and edits?",
                    vec!["Cancel".into(), u.confirmation()],
                    json!({"op":"put","data":STANDARD.encode(u.bytes),"name":u.name}),
                    w,
                    cx,
                ),
                Err(e) => self.message = e.to_string(),
            },
            "Colab: Run cell on GPU" | "Run in Colab" => {
                let t = self.tab();
                let Some(cell) = t.book.cells.get(t.current).filter(|c| c.kind() == "code") else {
                    self.message = "Select a code cell".into();
                    return;
                };
                let job = json!({"op":"run","code":cell.source(),"tab":t.id,"key":cell.key,"inline":t.colab_run});
                if t.colab_run && t.colab_approved {
                    self.cloud.total = 1;
                    self.gpu_request(job, w, cx);
                    return;
                }
                let label = format!("Run cell {} from {}", t.current + 1, t.display_title());
                self.cloud_prompt(
                    if t.colab_run {"Allow Run to send cells in this tab to Colab this session? Usage may cost units."} else {"Send and execute this cell remotely? Compute units may be used."},
                    vec!["Cancel".into(), label],
                    job,
                    w,
                    cx,
                )
            }
            _ => self.message = "Unknown Colab action".into(),
        }
        cx.notify();
    }

    pub fn cloud_submit(
        &mut self,
        mut job: V,
        value: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if value.is_empty() || value == "Cancel" {
            return;
        }
        match job["op"].as_str() {
            Some("target") => {
                if job["tab"] != self.tab().id
                    || self.cloud.busy
                    || self.tab().inflight.is_some()
                    || !self.tab().queue.is_empty()
                {
                    self.message = "Return to the original idle notebook to change runtimes".into();
                    return;
                }
                match value.as_str() {
                    #[cfg(windows)]
                    "Make Local the default" | "Make Colab the default" => {
                        let old = self.settings.default_colab;
                        self.settings.default_colab = value == "Make Colab the default";
                        if !self.save_settings() {
                            self.settings.default_colab = old;
                        } else {
                            self.message = "Default saved for newly opened notebooks".into();
                        }
                    }
                    "Local Python" => {
                        self.current().colab_approved = false;
                        self.current().colab_run = false;
                        self.message =
                            "Local Python • any connected Colab runtime stays active".into();
                    }
                    "Use connected Colab kernel" if self.cloud.runtime.is_some() => {
                        self.current().colab_run = true
                    }
                    "Check Colab plan" if self.cloud.connected() => self.gpu_request(json!({"op":"plan"}),w,cx),
                    "Disconnect Colab" => self.cloud_action("Colab: Disconnect GPU", w, cx),
                    "End runtime and erase temporary files…" if self.cloud.connected() => {
                        let name = self.cloud.runtime.as_deref().unwrap_or_default();
                        let action = format!("End {} • {}", self.cloud.target(),name);
                        self.cloud_prompt(
                            "End all sessions on this runtime? Temporary files will be lost.",
                            vec!["Cancel".into(),action.clone()],
                            json!({"op":"end_runtime","runtime":name,"action":action}),w,cx,
                        );
                    }
                    "Check runtime and GPU eligibility" => {
                        self.cloud_action("Colab: Check runtime and GPU eligibility", w, cx)
                    }
                    "Connect existing CPU" | "Connect existing GPU" | "Provision GPU"
                        if self.cloud.runtime.is_none() =>
                    {
                        let op = match value.as_str() {
                            "Connect existing CPU" => "existing_cpu",
                            "Connect existing GPU" => "existing",
                            _ => "specs",
                        };
                        self.cloud.gpu = Some(Link::new());
                        self.gpu_request(json!({"op":op,"tab":job["tab"]}), w, cx);
                    }
                    _ => self.message = "Choose a valid runtime".into(),
                }
            }
            Some("end_runtime") => {
                if self.cloud.connected() && job["runtime"].as_str()==self.cloud.runtime.as_deref()
                    && job["action"]==value && !self.cloud.busy {
                    job["confirm_end"]=json!(true);
                    self.gpu_request(job,w,cx);
                } else { self.message="Runtime changed • shutdown cancelled".into(); }
            }
            Some("batch") => {
                let V::Array(cells) = job["cells"].take() else { return };
                if self.cloud.busy || !self.cloud.connected()
                    || job["tab"] != self.tab().id || !self.tab().colab_run
                    || cells.iter().any(|c| !self.colab_matches(c))
                {
                    self.message = "Notebook or runtime changed • try again".into();
                    return;
                }
                if !cells.is_empty() {
                    self.current().colab_approved = true;
                }
                self.cloud.total = cells.len();
                self.cloud.queue = cells.into();
                if job["restart"] == true {
                    self.gpu_request(json!({"op":"restart"}), w, cx);
                } else {
                    self.next_colab(w, cx);
                }
            }
            Some("run") if job["inline"] == true => {
                if job["tab"] == self.tab().id
                    && self.tab().colab_run
                    && self.cloud.runtime.is_some()
                    && !self.cloud.busy
                    && self.tab().book.cells.iter().any(|c| {
                        c.kind() == "code" && job["key"] == c.key && job["code"] == c.source()
                    })
                {
                    self.current().colab_approved = true;
                    self.cloud.total = 1;
                    self.gpu_request(job, w, cx);
                } else {
                    self.message = "Notebook or runtime changed • press Run again".into();
                }
            }
            Some("sync") => self.choose_drive(true, w, cx),
            Some("remember_drive" | "remember_runtime" | "forget") => {
                self.account_request(job, w, cx)
            }
            Some("choose_drive") => {
                let id = job["files"][&value].as_str().map(str::to_owned);
                if id.is_some() || value == PICKER {
                    self.open_drive(job["sync"] == true, id, cx);
                }
            }
            Some("eligibility") => (),
            Some("specs") => self.cloud_prompt(
                "Costs compute units • runs until stopped in Colab",
                vec![
                    "Cancel".into(),
                    format!("Provision {value} and accept usage charges"),
                ],
                json!({"op":"create","choice":value,"confirm_cost":true,"tab":job["tab"]}),
                w,
                cx,
            ),
            Some("existing" | "existing_cpu") => self.gpu_request(
                json!({"op":"attach","choice":value,"tab":job["tab"],"cpu":job["op"]=="existing_cpu"}),
                w,
                cx,
            ),
            Some("fetch") => {
                job["path"] = json!(value);
                self.gpu_request(job, w, cx)
            }
            _ => self.gpu_request(job, w, cx),
        }
    }

    pub(super) fn gpu_request(&mut self, mut job: V, w: &mut Window, cx: &mut Context<Self>) {
        let Some(link) = self.cloud.gpu.clone() else {
            self.message = "Reconnect GPU".into();
            return;
        };
        if self.cloud.busy {
            return;
        }
        self.cloud.busy = true;
        let mut stop = None;
        self.message = if job["op"] == "run" && job["inline"] == true {
            self.cloud.run_id += 1;
            job["run_id"] = json!(self.cloud.run_id);
            let (tx, rx) = async_channel::bounded(1);
            self.cloud.stop = Some(tx);
            stop = Some(rx);
            self.cloud.running = job["tab"].as_u64().map(|id| id as usize);
            if let Some(tab) = self.tabs.iter_mut().find(|t| job["tab"] == t.id) {
                tab.running = job["key"].as_str().unwrap_or_default().to_owned();
            }
            format!(
                "Colab • cell {} of {}",
                self.cloud.total - self.cloud.queue.len(),
                self.cloud.total
            )
        } else {
            "Contacting Colab".into()
        };
        cx.notify();
        cx.spawn_in(w, async move |weak, cx| {
            let response = link.send(job.clone(), stop).await;
            let _ = weak.update_in(cx, |s, w, cx| {
                s.cloud.busy = false;
                let stopped = s.cloud.running.is_some() && s.cloud.stop.is_none();
                s.cloud.stop = None;
                if let Some(id) = s.cloud.running.take()
                    && let Some(tab) = s.tabs.iter_mut().find(|t| t.id == id)
                {
                    tab.running.clear();
                }
                let result = (|| -> Result<()> {
                    let reply = response?;
                    if job["op"] == "end_runtime" {
                        ensure!(reply["ended"] == true, "Shutdown unconfirmed");
                        s.cloud_action("Colab: Disconnect GPU", w, cx);
                        s.message = "Colab runtime ended • assignment removed".into();
                        return Ok(());
                    }
                    if job["op"] == "restart" {
                        if reply["restarted"] == true {
                            for t in &mut s.tabs {
                                if t.colab_run {
                                    t.stale.extend(
                                        t.book
                                            .cells
                                            .iter()
                                            .filter(|c| c.kind() == "code")
                                            .map(|c| c.key.clone()),
                                    );
                                    t.times.clear();
                                }
                            }
                        }
                        s.message = reply["status"]
                            .as_str()
                            .context("Missing restart status")?
                            .into();
                        s.next_colab(w, cx);
                        return Ok(());
                    }
                    if let Some(message) = reply["plan_error"].as_str() {
                        s.message = message.into();
                        return Ok(());
                    }
                    if let Some(message) = reply["file_error"].as_str() {
                        s.message = format!("Colab file • {message}");
                        return Ok(());
                    }
                    #[cfg(windows)]
                    if job["op"] == "directory" {
                        s.cloud.browser.listed(reply)?;
                        s.message.clear();
                        return Ok(());
                    }
                    if let Some(options) = reply["options"].as_array() {
                        ensure!(
                            s.dialog.is_none(),
                            "Another dialog is open. Repeat the command."
                        );
                        let mut labels = vec!["Cancel".to_owned()];
                        labels.extend(options.iter().filter_map(V::as_str).map(String::from));
                        let title = if job["op"] == "eligibility" {
                            labels[0] = "Close".into();
                            s.cloud.gpu = None;
                            "Colab runtime eligibility • view only"
                        } else {
                            "Choose a Colab runtime"
                        };
                        s.cloud_prompt(title, labels, job, w, cx);
                        s.message.clear();
                    } else if let Some(name) = reply["runtime"].as_str() {
                        s.cloud.runtime = Some(name.into());
                        s.cloud.connected_since = Some(Instant::now());
                        s.cloud.cpu = job["cpu"] == true;
                        s.message = "Connected • choose Colab to run cells remotely".into();
                        if let Some(t) = s.tabs.iter_mut().find(|t| job["tab"] == t.id)
                            && t.inflight.is_none()
                            && t.queue.is_empty()
                        {
                            t.colab_run = true;
                            s.message = "Press Run to send a cell".into();
                        }
                        #[cfg(windows)]
                        if s.cloud.browser.runtime_visible() {
                            s.cloud_files("Colab", "content".into(), w, cx);
                        }
                    } else if let Some(parts) = reply["outputs"].as_array() {
                        if !s.colab_matches(&job) {
                            s.cloud.queue.clear();
                            s.message =
                                "Cell changed or closed • stopped without applying output".into();
                            return Ok(());
                        }
                        job["seconds"] = reply["seconds"].clone();
                        job["count"] = reply["count"].clone();
                        s.colab_output(&job, parts, cx);
                        if stopped || reply["failed"] != false {
                            s.cloud.queue.clear();
                            s.message = if stopped {
                                "Colab stopped • queue cleared"
                            } else {
                                "Stopped at a cell error • check its output"
                            }
                            .into();
                        } else {
                            if job["advance"] == true
                                && job["tab"] == s.tab().id
                                && job["index"] == s.tab().current
                                && !s.tab().editing
                            {
                                s.action("Next", w, cx);
                            }
                            s.next_colab(w, cx);
                        }
                    } else if let Some(text) = reply["text"].as_str() {
                        s.remote_document(text.as_bytes(), false, cx)?;
                        s.message = "Colab cell finished • plain text output".into();
                    } else if let Some(path) = job["path"].as_str() {
                        let opened = s.remote_document(
                            &unpack(&reply)?,
                            project::files::notebook(Path::new(path)),
                            cx,
                        );
                        if let Err(e) = opened {
                            if job["browser"] != true {
                                return Err(e);
                            }
                            s.message = format!("Cannot open Colab file • {e}");
                            return Ok(());
                        }
                        s.message = "Runtime copy • Save As to keep locally".into();
                        #[cfg(windows)]
                        {
                            s.current().cloud_name = path.rsplit('/').next().map(str::to_owned);
                        }
                    } else {
                        s.message = reply["status"]
                            .as_str()
                            .context("Missing runtime status")?
                            .into()
                    }
                    Ok(())
                })();
                if let Err(e) = result {
                    s.cloud.queue.clear();
                    for tab in &mut s.tabs {
                        tab.colab_approved = false;
                    }
                    #[cfg(windows)]
                    {
                        s.cloud.browser.clear_runtime();
                    }
                    s.cloud.gpu = None;
                    s.cloud.runtime = None;
                    s.message = format!("{e} • check running sessions in Colab");
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn colab_output(&mut self, job: &V, parts: &[V], cx: &mut Context<Self>) {
        self.message =
            "Colab finished • original cell changed or closed, output not applied".into();
        let Some(index) = self.tabs.iter().position(|t| job["tab"] == t.id) else {
            return;
        };
        let t = &mut self.tabs[index];
        let Some(cell) = t
            .book
            .cells
            .iter_mut()
            .find(|c| job["key"] == c.key && c.kind() == "code" && job["code"] == c.source())
        else {
            return;
        };
        cell.clear();
        if let Some(count) = job["count"].as_u64() {
            cell.edit()["execution_count"] = json!(count);
        }
        for part in parts {
            if let Some(text) = part.as_str() {
                cell.output(json!({"output_type":"stream","name":"stdout","text":text}));
            } else if let Some(png) = part["png"].as_str() {
                cell.output(
                    json!({"output_type":"display_data","metadata":{},"data":{"image/png":png}}),
                );
            }
        }
        for targets in t.displays.values_mut() {
            targets.retain(|(k, _)| k != &cell.key);
        }
        t.stale.remove(&cell.key);
        t.times.remove(&cell.key);
        if let Some(seconds) = job["seconds"].as_f64() {
            t.times.insert(cell.key.clone(), seconds);
        }
        t.list.remeasure();
        self.dirty(index, cx);
        self.message = "Colab cell finished".into();
    }

    pub(super) fn remote_document(
        &mut self,
        raw: &[u8],
        notebook: bool,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let book = if notebook {
            Book::parse(raw)?
        } else {
            ensure!(!raw.contains(&0), "Binary files cannot be edited");
            let mut book = Book::default();
            book.cells = vec![Cell::new("raw", std::str::from_utf8(raw)?)];
            book
        };
        self.add(book, None, None);
        if !notebook {
            self.current().snapshot.set_extension("txt");
        }
        self.dirty(self.active, cx);
        self.reveal_tab(cx);
        Ok(())
    }
}
