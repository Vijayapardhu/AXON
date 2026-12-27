use super::*;
use ui::*;
#[cfg(windows)]
#[derive(Default)]
pub struct CloudBrowser {
    source: &'static str,
    folder: String,
    entries: Vec<CloudItem>,
    notice: String,
}
#[cfg(windows)]
#[derive(Clone, serde::Deserialize)]
struct CloudItem {
    name: String,
    path: String,
    #[serde(default)]
    folder: bool,
}
#[cfg(windows)]
impl CloudBrowser {
    pub fn runtime_visible(&self) -> bool {
        self.source == "Colab"
    }
    #[cfg(feature = "ui-smoke")]
    pub fn fixture(&mut self, source: &'static str) {
        self.source = source;
        self.listed(json!({"entries":[{"name":"lesson.ipynb","path":"demo"}]}))
            .unwrap();
        assert_eq!(self.entries[0].name, "lesson.ipynb");
    }
    pub fn clear_runtime(&mut self) {
        if self.source == "Colab" {
            *self = Self::default();
        }
    }
    pub fn listed(&mut self, mut reply: V) -> anyhow::Result<()> {
        let entries: Vec<CloudItem> = serde_json::from_value(reply["entries"].take())?;
        self.folder = reply["folder"].as_str().unwrap_or_default().into();
        self.notice = if entries.is_empty() {
            "No supported files".into()
        } else {
            String::new()
        };
        self.entries = entries;
        Ok(())
    }
}

#[cfg(windows)]
impl Axon {
    pub(crate) fn cloud_files(
        &mut self,
        source: &'static str,
        folder: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.cloud.working() || self.drive_busy {
            self.message = "Wait for the current cloud request".into();
            cx.notify();
            return;
        }
        self.project.menu = None;
        self.focus.focus(w, cx);
        self.cloud.browser = CloudBrowser {
            source,
            folder: folder.clone(),
            ..Default::default()
        };
        match source {
            "Drive" => self.drive_files(None, cx),
            "Colab" if self.cloud.connected() => self.gpu_request(
                json!({"op":"directory","path":folder,"browser":true}),
                w,
                cx,
            ),
            "Colab" => self.cloud.browser.notice = "Connect a runtime, then refresh".into(),
            _ => {}
        }
        cx.notify();
    }

    fn drive_files(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        if self.drive_busy {
            return;
        }
        self.drive_busy = true;
        let job = if let Some(id) = id {
            json!({"op":"read","id":id})
        } else {
            json!({"op":"browse"})
        };
        cx.spawn(async move |weak, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { colab::google_job(job) })
                .await;
            let _ = weak.update(cx, |s, cx| {
                s.drive_busy = false;
                let done = (|| -> anyhow::Result<()> {
                    let reply = result?;
                    if reply["picker"] == true {
                        s.cloud.browser.notice = "Remember Drive sign-in to list files".into();
                    } else if let Some(name) = reply["name"].as_str() {
                        s.remote_document(
                            &cloud::unpack(&reply)?,
                            name.to_ascii_lowercase().ends_with(".ipynb"),
                            cx,
                        )?;
                        s.current().cloud_name = Some(name.into());
                        s.message = "Drive copy • Save As to keep locally".into();
                    } else {
                        s.cloud.browser.listed(reply)?;
                    }
                    Ok(())
                })();
                if let Err(e) = done {
                    s.cloud.browser.notice = e.to_string();
                    s.message = e.to_string();
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn sources(&self, cx: &Context<Self>) -> Div {
        let p = palette();
        let active = self.cloud.browser.source;
        let mut tabs = row().gap_0().bg(rgb(p.side)).rounded(px(7.));
        for source in ["Local", "Drive", "Colab"] {
            let selected = active == source || active.is_empty() && source == "Local";
            tabs = tabs.child(
                hit(format!("source-{source}"))
                    .flex_1()
                    .min_w_0()
                    .justify_center()
                    .px_1()
                    .when(selected, |b| b.bg(rgb(p.selected)))
                    .child(
                        label(source, if selected { p.accent } else { p.sub }).text_size(px(12.)),
                    )
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.cloud_files(
                            source,
                            if source == "Colab" {
                                "content".into()
                            } else {
                                String::new()
                            },
                            w,
                            cx,
                        )
                    })),
            );
        }
        tabs
    }

    fn cloud_explorer(&self, cx: &Context<Self>) -> AnyElement {
        let p = palette();
        let browser = &self.cloud.browser;
        let source = browser.source;
        let drive = source == "Drive";
        let folder = browser.folder.clone();
        let mut area = col()
            .id("cloud-files")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if !folder.is_empty() {
            let parent = folder.rsplit_once('/').map_or("", |x| x.0).to_owned();
            area = area.child(
                hit("cloud-parent")
                    .child(icon("chevron-up", p.sub))
                    .child(label(folder.clone(), p.sub).truncate())
                    .on_click(cx.listener(move |s, _, w, cx| {
                        s.cloud_files("Colab", parent.clone(), w, cx)
                    })),
            );
        }
        if !browser.notice.is_empty() {
            area = area.child(label(browser.notice.clone(), p.sub).text_size(px(12.)));
        }
        for (i, item) in browser.entries.iter().enumerate() {
            let item = item.clone();
            let name = item.name.replace(char::is_control, " ");
            let glyph = if item.folder {
                "folder"
            } else if name.to_lowercase().ends_with(".ipynb") {
                "notebook"
            } else {
                "file"
            };
            area = area.child(
                hit(format!("cloud-item-{i}"))
                    .h(px(29.))
                    .flex_none()
                    .overflow_hidden()
                    .child(icon(glyph, if item.folder { p.gold } else { p.accent }).size(px(15.)))
                    .child(label(name.clone(), p.text).truncate().flex_1())
                    .tooltip(move |w, cx| {
                        component::tooltip::Tooltip::new(name.clone()).build(w, cx)
                    })
                    .on_click(cx.listener(move |s, _, w, cx| {
                        if drive {
                            s.drive_files(Some(item.path.clone()), cx);
                        } else if item.folder {
                            s.cloud_files("Colab", item.path.clone(), w, cx);
                        } else {
                            s.gpu_request(
                                json!({"op":"fetch","path":item.path,"browser":true}),
                                w,
                                cx,
                            );
                        }
                        cx.notify();
                    })),
            );
        }
        island()
            .id("remote-explorer")
            .h_full()
            .flex_none()
            .w(px(self.settings.left))
            .p_2()
            .gap_1()
            .child(self.sources(cx))
            .child(
                row()
                    .child(
                        label(if drive { "Google Drive" } else { "Colab files" }, p.text)
                            .flex_1()
                            .truncate(),
                    )
                    .child(
                        hit("cloud-refresh")
                            .child(icon("refresh-cw", p.sub))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                s.cloud_files(source, folder.clone(), w, cx)
                            })),
                    ),
            )
            .child(
                label(
                    if self.drive_busy || self.cloud.working() {
                        "Working…"
                    } else if drive {
                        "Shared with AXON"
                    } else {
                        "Temporary storage"
                    },
                    p.sub,
                )
                .text_size(px(11.)),
            )
            .when(!drive && self.cloud.connected(), |b| {
                b.child(label(self.cloud.connection_label(), p.text).text_size(px(11.)))
                    .child(label("Compute may use units", p.gold).text_size(px(11.)))
            })
            .child(area)
            .when(drive, |b| {
                b.child(button(
                    "Colab: Upload active tab as a new Drive copy",
                    "file-plus",
                    "Upload copy",
                    p.text,
                    cx,
                ))
                .child(if self.cloud.sync_active() {
                    button("Colab: Stop Drive sync", "square", "Stop sync", p.gold, cx)
                } else {
                    button(
                        "Colab: Start two-way Drive sync",
                        "refresh-cw",
                        "Open with sync",
                        p.text,
                        cx,
                    )
                })
                .child(button(
                    "Colab: Import notebook from Google Drive",
                    "folder-open",
                    "Choose notebook",
                    p.accent,
                    cx,
                ))
                .child(button(
                    "Colab: Remember Drive sign-in",
                    "key",
                    "Remember sign-in",
                    p.sub,
                    cx,
                ))
            })
            .when(!drive, |b| {
                b.child(button(
                    "Colab: Choose runtime",
                    "braces",
                    if self.cloud.connected() {
                        "Manage runtime"
                    } else {
                        "Choose runtime"
                    },
                    p.accent,
                    cx,
                ))
            })
            .into_any_element()
    }
}
#[derive(Clone)]
struct FileDrag(PathBuf);
impl Render for FileDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        label(
            self.0
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            palette().text,
        )
        .p_2()
        .rounded(px(8.))
        .bg(rgb(palette().raised))
    }
}
pub fn file_icon(path: &Path) -> (&'static str, u32) {
    let p = palette();
    match path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
    {
        "ipynb" if p.name == theme::CARBON => ("notebook", p.gold),
        "ipynb" => ("notebook", p.blue),
        "py" | "pyi" => ("file-code", p.gold),
        "md" | "rst" => ("book-open", p.cyan),
        "toml" | "yaml" | "yml" | "json" => ("braces", p.purple),
        "jpg" | "png" | "svg" => ("image", p.green),
        "csv" | "tsv" => ("table", p.green),
        _ => ("file-text", p.sub),
    }
}
impl Axon {
    fn visit_entry(&mut self, entry: &files::Entry, w: &mut Window, cx: &mut Context<Self>) {
        self.project.selected = entry.path.clone();
        self.current().editing = false;
        if entry.folder {
            self.project.focus.focus(w, cx);
            if !self.project.expanded.remove(&entry.path) {
                self.project.expanded.insert(entry.path.clone());
            }
            self.refresh_project(false, cx)
        } else if entry.link {
            self.message = "Symbolic link • use Show in file manager".into()
        } else {
            self.focus.focus(w, cx);
            self.open(entry.path.clone(), cx);
        }
        cx.notify()
    }
    pub fn explorer_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        #[cfg(windows)]
        if matches!(self.cloud.browser.source, "Colab" | "Drive") {
            return false;
        }
        if !self.project.focus.is_focused(w) || self.side != 1 || self.zen {
            return false;
        }
        let item = self
            .project
            .rows
            .iter()
            .position(|e| e.path == self.project.selected)
            .unwrap_or(0);
        let cmd = match key {
            "ctrl-c" => "Copy",
            "ctrl-x" => "Cut",
            "ctrl-v" => "Paste",
            "ctrl-d" => "Duplicate item",
            "ctrl-shift-c" => "Copy path",
            "ctrl-n" => "New file",
            "ctrl-shift-n" => "New folder",
            "f2" => "Rename",
            "delete" => "Move to Trash",
            "f5" => "Refresh explorer",
            "escape" => {
                self.focus.focus(w, cx);
                return true;
            }
            "left" | "right" | "up" | "down" | "enter" | "space" | "home" | "end" => {
                let Some(e) = self.project.rows.get(item).cloned() else {
                    return true;
                };
                let expanded = self.project.expanded.contains(&e.path);
                match key {
                    "enter" | "space" => self.visit_entry(&e, w, cx),
                    "right" if e.folder && !expanded => self.visit_entry(&e, w, cx),
                    "left" if expanded => self.visit_entry(&e, w, cx),
                    "left" if e.depth > 0 => {
                        self.project.selected = e.path.parent().unwrap().into()
                    }
                    "left" => {}
                    "right"
                        if !e.folder
                            || !self
                                .project
                                .rows
                                .get(item + 1)
                                .is_some_and(|r| r.depth > e.depth) => {}
                    _ => {
                        let i = match key {
                            "home" => 0,
                            "up" => item.saturating_sub(1),
                            "end" => self.project.rows.len() - 1,
                            _ => (item + 1).min(self.project.rows.len() - 1),
                        };
                        self.project.selected = self.project.rows[i].path.clone();
                    }
                }
                self.project.scroll_to_selection();
                return true;
            }
            _ => return false,
        };
        self.action(cmd, w, cx);
        true
    }
    fn tree_entry(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let Some(e) = self.project.rows.get(index).cloned() else {
            return div().into_any_element();
        };
        let p = palette();
        let path = e.path.clone();
        let title = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let root = e.depth == 0;
        let selected = self.project.selected == path;
        let active = self.tab().path.as_ref() == Some(&path);
        let expanded = self.project.expanded.contains(&path);
        let tooltip = display_path(&path);
        let destination = if e.folder {
            path.clone()
        } else {
            path.parent().unwrap_or(&self.dir).to_owned()
        };
        let entry = e.clone();
        let mut item = hit(format!("tree-{}", path.display()))
            .h(px(29.))
            .w_full()
            .pl(px(5. + e.depth.min(10) as f32 * 13.))
            .pr_1()
            .gap_1()
            .overflow_hidden()
            .when(selected, |r| r.bg(rgb(p.selected)))
            .when(active && !selected, |r| r.bg(rgb(p.raised)))
            .when(root, |r| r.font_weight(FontWeight::SEMIBOLD))
            .tooltip(move |w, cx| component::tooltip::Tooltip::new(tooltip.clone()).build(w, cx))
            .child(div().w(px(14.)).flex_none().when(e.folder, |r| {
                r.child(
                    icon(
                        if expanded {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        },
                        p.sub,
                    )
                    .size(px(13.)),
                )
            }))
            .child(if e.link {
                icon("link", p.sub).into_any_element()
            } else {
                symbols::icon(
                    &self.settings.icon_theme,
                    &path,
                    e.folder.then_some(expanded),
                )
            })
            .child(
                label(
                    if title.is_empty() { "/".into() } else { title },
                    if e.error {
                        p.red
                    } else if active {
                        p.accent
                    } else {
                        p.text
                    },
                )
                .ml_1()
                .flex_1()
                .truncate(),
            )
            .when(
                self.tabs
                    .iter()
                    .any(|t| t.dirty && t.path.as_ref() == Some(&path)),
                |r| r.child(label("•", p.gold)),
            )
            .on_click(cx.listener(move |s, _, w, cx| s.visit_entry(&entry, w, cx)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |s, ev: &MouseDownEvent, w, cx| {
                    s.project.focus.focus(w, cx);
                    s.current().editing = false;
                    s.project.selected = e.path.clone();
                    s.project.menu = Some(ev.position);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_drop(cx.listener(move |s, drag: &FileDrag, _, cx| {
                if let Err(e) = s.paste_entry(drag.0.clone(), true, destination.clone(), cx) {
                    s.message = format!("{e:#}")
                }
                cx.notify()
            }));
        if !root {
            item = item.on_drag(FileDrag(path), |v, _, _, cx| cx.new(|_| v.clone()))
        }
        item.into_any_element()
    }
    pub fn explorer(&self, cx: &Context<Self>) -> AnyElement {
        #[cfg(windows)]
        if matches!(self.cloud.browser.source, "Colab" | "Drive") {
            return self.cloud_explorer(cx);
        }
        let p = palette();
        let tree = uniform_list(
            "project-files",
            self.project.rows.len(),
            cx.processor(|s, range: std::ops::Range<usize>, _, cx| {
                range.map(|i| s.tree_entry(i, cx)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.project.scroll)
        .flex_1()
        .min_h_0();
        island()
            .id("explorer")
            .children({
                #[cfg(windows)]
                let tabs = Some(self.sources(cx));
                #[cfg(not(windows))]
                let tabs: Option<Div> = None;
                tabs
            })
            .track_focus(&self.project.focus)
            .h_full()
            .flex_none()
            .w(px(self.settings.left))
            .p_2()
            .gap_1()
            .child(
                row()
                    .h(px(28.))
                    .pl_1()
                    .gap_0()
                    .child(
                        label("EXPLORER", p.sub)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(11.))
                            .flex_1()
                            .truncate(),
                    )
                    .child(button("Recent folders", "clock", "", p.sub, cx).px_1())
                    .child(button("Refresh explorer", "refresh-cw", "", p.sub, cx).px_1())
                    .child(button("Collapse folders", "chevrons-up", "", p.sub, cx).px_1())
                    .child(button("Workspace actions", "ellipsis", "", p.sub, cx).px_1()),
            )
            .child(
                row()
                    .gap_0()
                    .h(px(34.))
                    .child(
                        button("Open folder", "folder-open", "Open Folder", p.accent, cx)
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .bg(rgb(p.raised)),
                    )
                    .child(button("New file", "file-plus", "", p.sub, cx).px_1())
                    .child(button("New folder", "folder-plus", "", p.sub, cx).px_1())
                    .child(button("New notebook", "notebook-pen", "", p.sub, cx).px_1()),
            )
            .child(tree)
            .child(
                button("Quick open", "search", "Quick Open", p.sub, cx)
                    .child(div().flex_1())
                    .child(label("Ctrl P", p.comment).text_size(px(11.))),
            )
            .into_any_element()
    }
    pub fn file_menu(&self, pos: Point<Pixels>, w: &Window, cx: &Context<Self>) -> AnyElement {
        let p = palette();
        let root = self.project.roots.contains(&self.project.selected);
        let mut entries = vec![
            ("New file", "file-plus", ""),
            ("New folder", "folder-plus", ""),
            ("New notebook", "notebook", ""),
            ("Open in terminal", "terminal", ""),
            ("Show in file manager", "folder-open", ""),
        ];
        if !root {
            entries.extend([("Cut", "scissors", "Ctrl X"), ("Copy", "copy", "Ctrl C")]);
        }
        if self.project.clipboard.is_some() {
            entries.push(("Paste", "clipboard", "Ctrl V"))
        }
        entries.extend([
            ("Copy path", "link", ""),
            ("Copy relative path", "link", ""),
        ]);
        if !root {
            entries.extend([
                ("Duplicate item", "copy-plus", "Ctrl D"),
                ("Rename", "pencil", "F2"),
                ("Move to Trash", "trash", "Del"),
            ])
        } else if self.project.roots.len() > 1 {
            entries.push(("Remove folder from workspace", "minus", ""))
        }
        let height =
            (entries.len() as f32 * 29. + 14.).min(f32::from(w.viewport_size().height) - 12.);
        let x = f32::from(pos.x)
            .min(f32::from(w.viewport_size().width) - 266.)
            .max(0.);
        let y = f32::from(pos.y)
            .min(f32::from(w.viewport_size().height) - height - 6.)
            .max(0.);
        let mut menu = col()
            .id("project-menu")
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(260.))
            .max_h(px(height))
            .rounded(px(12.))
            .bg(rgb(p.raised))
            .border_1()
            .border_color(rgb(p.border))
            .p(px(6.))
            .shadow_lg()
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for (cmd, symbol, keys) in entries {
            menu = menu.child(
                button(
                    cmd,
                    symbol,
                    cmd,
                    if cmd == "Move to Trash" {
                        p.red
                    } else {
                        p.text
                    },
                    cx,
                )
                .gap_2()
                .h(px(29.))
                .child(div().flex_1())
                .child(label(keys, p.sub).text_size(px(11.))),
            );
        }
        div()
            .id("project-dismiss")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.project.menu = None;
                    cx.notify()
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, _, _, cx| {
                    s.project.menu = None;
                    cx.notify()
                }),
            )
            .child(menu)
            .into_any_element()
    }
}
