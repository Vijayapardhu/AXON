use super::*;
use anyhow::{Context as _, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::{io::Write, process::Stdio};

pub const CONFIRM: &str = "New copy in My Drive • includes edits, outputs and metadata";
const LIMIT: usize = 5_000_000;

pub struct Upload {
    pub(crate) name: String,
    pub(crate) bytes: Vec<u8>,
}

impl Upload {
    pub(crate) fn snapshot(tab: &Tab) -> Result<Self> {
        let bytes = if tab.is_text() {
            project::files::text_bytes(&tab.book, tab.original.as_deref().map(Vec::as_slice))
        } else {
            tab.book.encode(false)?
        };
        ensure!(bytes.len() <= LIMIT, "Drive upload limit is 5 MB");
        let name = tab.title();
        ensure!(
            !name.contains(char::is_control),
            "Rename the file before upload"
        );
        Ok(Self { name, bytes })
    }

    pub fn confirmation(&self) -> String {
        format!("Upload {} ({} bytes)", self.name, self.bytes.len())
    }
}

enum Transfer {
    Imported(Book),
    Uploaded(String),
}

fn decode(reply: V, uploading: bool) -> Result<Transfer> {
    if let Some(message) = reply["error"].as_str() {
        anyhow::bail!("{message}");
    }
    if uploading {
        let id = reply["id"].as_str().context("Missing Drive ID")?;
        ensure!(
            !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')),
            "Invalid Drive ID"
        );
        Ok(Transfer::Uploaded(id.into()))
    } else {
        let bytes = STANDARD.decode(reply["data"].as_str().context("Missing notebook")?)?;
        ensure!(bytes.len() <= LIMIT, "Notebook exceeds 5 MB");
        Ok(Transfer::Imported(Book::parse(&bytes)?))
    }
}

fn transfer(upload: Option<Upload>, id: Option<String>) -> Result<Transfer> {
    let job = match &upload {
        Some(u) => json!({"op":"upload","name":u.name,"data":STANDARD.encode(&u.bytes)}),
        None => json!({"op":"import","id":id}),
    };
    decode(google_job(job)?, upload.is_some())
}

pub(crate) fn google_job(job: V) -> Result<V> {
    let python = kernel::bridge_python();
    ensure!(
        python.is_absolute(),
        "Drive needs the isolated AXON runtime. See README.md."
    );
    let dir = tempfile::tempdir()?;
    let mut command = kernel::python_command(python);
    command.arg("-I");
    #[cfg(not(windows))]
    command.arg("-S");
    let mut child = command
        .args(["-c", include_str!("../python/colab_drive.py")])
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let write = child
        .stdin
        .take()
        .context("No transfer input")?
        .write_all(&serde_json::to_vec(&job)?);
    let output = child.wait_with_output()?;
    write?;
    ensure!(output.status.success(), "Drive helper failed");
    let reply: V = serde_json::from_slice(&output.stdout)?;
    if let Some(error) = reply["error"].as_str() {
        anyhow::bail!("{error}")
    }
    Ok(reply)
}

impl Axon {
    pub fn confirm_drive_upload(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        match Upload::snapshot(self.tab()) {
            Ok(upload) => {
                self.prompt(
                    CONFIRM,
                    vec!["Cancel".into(), upload.confirmation()],
                    "",
                    w,
                    cx,
                );
                if let Some(d) = &mut self.dialog {
                    d.upload = Some(upload);
                }
            }
            Err(e) => self.message = e.to_string(),
        }
    }

    pub fn drive_transfer(
        &mut self,
        upload: Option<Upload>,
        id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.drive_busy {
            self.message = "A Drive transfer is already in progress".into();
            cx.notify();
            return;
        }
        self.drive_busy = true;
        let notebook = upload
            .as_ref()
            .is_some_and(|u| project::files::notebook(Path::new(&u.name)));
        self.message = "Google Drive • transferring".into();
        cx.notify();
        cx.spawn(async move |weak, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { transfer(upload, id) })
                .await;
            let _ = weak.update(cx, |s, cx| {
                s.drive_busy = false;
                match result {
                    Ok(Transfer::Imported(book)) => {
                        s.add(book, None, None);
                        s.dirty(s.active, cx);
                        s.reveal_tab(cx);
                        s.message = "Imported Drive copy • Save As to keep a local file".into();
                    }
                    Ok(Transfer::Uploaded(id)) => {
                        s.message = "Uploaded a new copy to My Drive".into();
                        if notebook {
                            cx.open_url(&format!("https://colab.research.google.com/drive/{id}"));
                        }
                    }
                    Err(e) => s.message = format!("Google Drive • {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{STANDARD, Transfer, V, decode, json};
    use base64::Engine as _;

    #[test]
    fn import_is_data_only_and_preserves_metadata() {
        let raw = json!({"nbformat":4,"nbformat_minor":5,"metadata":{"colab":{"name":"demo"}},"cells":[
            {"cell_type":"code","metadata":{},"id":"abc","source":"raise Exception()","outputs":[],"execution_count":null}
        ]});
        let reply = json!({"data":STANDARD.encode(raw.to_string())});
        let Transfer::Imported(book) = decode(reply, false).unwrap() else {
            panic!()
        };
        assert_eq!(
            serde_json::from_slice::<V>(&book.encode(false).unwrap()).unwrap(),
            raw
        );
    }

    #[test]
    fn reject_bad_responses() {
        for reply in [
            json!({"error":"denied"}),
            json!({"data":"!"}),
            json!({"data":STANDARD.encode("{}")}),
        ] {
            assert!(decode(reply, false).is_err());
        }
        assert!(decode(json!({"id":"../?next=x"}), true).is_err());
        assert!(decode(json!({"id":"test_ID-1"}), true).is_ok());
    }
}
