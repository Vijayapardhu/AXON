//! Drive pointer and keyboard input against isolated notebook copies. Never run cells.
use super::*;
use gpui_kit::InputEvent as _;
fn click(view: &Entity<Axon>, w: &mut Window, cx: &mut App, cell: usize, count: usize) {
    let bounds = view.read(cx).tab().list.bounds_for_item(cell).unwrap();
    let position = point(bounds.center().x, bounds.top() + px(69.));
    click_at(position, count, w, cx);
}
pub(crate) fn click_at(position: Point<Pixels>, count: usize, w: &mut Window, cx: &mut App) {
    w.dispatch_event(
        MouseMoveEvent {
            position,
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    w.dispatch_event(
        MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: count,
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    w.dispatch_event(
        MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: count,
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
}
async fn key(k: &'static str, cx: &mut AsyncWindowContext) {
    cx.update(|w, cx| {
        w.dispatch_keystroke(Keystroke::parse(k).unwrap(), cx);
    })
    .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(155))
        .await;
}
async fn wait_menu(view: &Entity<Axon>, label: &str, cx: &mut AsyncWindowContext) {
    for _ in 0..100 {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        if cx
            .update(|w, cx| {
                let s = view.read(cx);
                let t = s.tab();
                let e = t.editors[&t.book.cells[t.current].key].read(cx);
                s.completion_open(w, cx)
                    && e.completion_menu_state()
                        .items
                        .first()
                        .is_some_and(|m| m.label == label)
            })
            .unwrap()
        {
            cx.background_executor()
                .timer(Duration::from_millis(95))
                .await;
            return;
        }
    }
    cx.update(|_, cx| {
        let s = view.read(cx);
        let t = s.tab();
        panic!(
            "Missing {label} completion for {:?}: {}",
            t.book.cells[t.current].source(),
            s.message
        );
    })
    .unwrap();
}
async fn wait_shape(view: &Entity<Axon>, index: usize, shape: &str, cx: &mut AsyncWindowContext) {
    for _ in 0..100 {
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        if cx
            .update(|_, cx| {
                let t = view.read(cx).tab();
                t.editors[&t.book.cells[index].key]
                    .read(cx)
                    .hover_popover()
                    .is_some()
            })
            .unwrap()
        {
            break;
        }
    }
    cx.update(|_, cx| {
        let s = view.read(cx);
        let t = s.tab();
        let editor = t.editors[&t.book.cells[index].key].read(cx);
        let hover = editor
            .hover_popover()
            .map(|p| format!("{:?}", p.hover.contents))
            .unwrap_or_default();
        assert!(
            hover.contains(shape),
            "Pyrefly hover: {hover:?} {}",
            s.message
        );
        assert!(t.tx.is_none());
    })
    .unwrap();
}

pub fn start(view: Entity<Axon>, w: &mut Window, cx: &mut App) {
    w.spawn(cx, async move |cx| exercise(view, cx).await)
        .detach();
}
async fn exercise(view: Entity<Axon>, cx: &mut AsyncWindowContext) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("editing.ipynb");
    if std::env::var_os("AXON_RECOVERY_TEST").is_some() {
        conflicts(&view, cx, tmp.path()).await;
        cx.update(|_, cx| cx.quit()).unwrap();
        return;
    }
    let delay = |ms| Duration::from_millis(ms);
    let mut b = Book::default();
    b.cells = vec![
        Cell::new("code", "x = 14"),
        Cell::new("markdown", "# Training notes\n\n**Loss** and gradient"),
        Cell::new(
            "code",
            "import torch\nfeatures = torch.randn(32, 128)\nvalues = []",
        ),
    ];
    fs::write(&path, b.encode(false).unwrap()).unwrap();
    cx.background_executor().timer(delay(550)).await;
    cx.update(|_, cx| view.update(cx, |s, cx| s.open(path.clone(), cx)))
        .unwrap();
    cx.background_executor().timer(delay(500)).await;
    cx.update(|w, cx| {
        click(&view, w, cx, 0, 1);
    })
    .unwrap();
    cx.background_executor().timer(delay(230)).await;
    key("2", cx).await;
    cx.update(|w, cx| {
        let t = view.read(cx).tab();
        assert!(
            t.editing
                && t.editors[&t.book.cells[0].key]
                    .focus_handle(cx)
                    .is_focused(w)
        );
        assert_eq!(t.book.cells[0].source(), "x = 142");
        w.on_next_frame(|_, _| eprintln!("EDIT CODE"));
    })
    .unwrap();
    cx.background_executor().timer(delay(1200)).await;
    for count in 1..=2 {
        cx.update(|w, cx| click(&view, w, cx, 1, count)).unwrap();
        cx.background_executor().timer(delay(120)).await;
    }
    cx.background_executor().timer(delay(240)).await;
    key("ctrl-end", cx).await;
    key("s", cx).await;
    let expected = "# Training notes\n\n**Loss** and gradients";
    cx.update(|w, cx| {
        let t = view.read(cx).tab();
        assert!(
            t.editing
                && t.current == 1
                && t.editors[&t.book.cells[1].key]
                    .focus_handle(cx)
                    .is_focused(w)
        );
        assert_eq!(t.book.cells[1].source(), expected);
    })
    .unwrap();
    key("ctrl-enter", cx).await;
    key("ctrl-s", cx).await;
    cx.background_executor().timer(delay(450)).await;
    cx.update(|w, cx| {
        let t = view.read(cx).tab();
        assert!(!t.editing && t.tx.is_none() && view.read(cx).focus.is_focused(w));
        assert_eq!(t.current, 1);
    })
    .unwrap();
    let (saved, _) = read_book(&path).unwrap();
    assert_eq!(saved.cells[0].source(), "x = 142");
    assert_eq!(saved.cells[1].source(), expected);
    assert_eq!(
        saved.cells[2].source(),
        "import torch\nfeatures = torch.randn(32, 128)\nvalues = []"
    );
    // Both footer buttons must work even when another row has focus.
    for (kind, dx) in [("markdown", 39.), ("code", -56.)] {
        cx.update(|w, cx| {
            let bounds = view.read(cx).tab().list.bounds_for_item(2).unwrap();
            click_at(
                point(bounds.center().x + px(dx), bounds.bottom() - px(33.)),
                1,
                w,
                cx,
            );
        })
        .unwrap();
        cx.background_executor().timer(delay(260)).await;
        cx.update(|w, cx| {
            let t = view.read(cx).tab();
            assert_eq!(t.book.cells.len(), 4);
            assert_eq!(t.current, 3);
            assert_eq!(t.book.cells[3].kind(), kind);
            assert!(
                t.editing
                    && t.editors[&t.book.cells[3].key]
                        .focus_handle(cx)
                        .is_focused(w)
            );
        })
        .unwrap();
        if kind == "markdown" {
            key("x", cx).await;
            key("escape", cx).await;
            key("ctrl-z", cx).await;
        }
    }
    eprintln!("EDIT FOOTER");
    for k in ["v", "a", "l", "u"] {
        key(k, cx).await;
    }
    wait_menu(&view, "values", cx).await;
    key("tab", cx).await;
    cx.update(|_, cx| assert_eq!(view.read(cx).tab().book.cells[3].source(), "values"))
        .unwrap();
    key(".", cx).await;
    wait_menu(&view, "append", cx).await;
    eprintln!("EDIT SUGGESTIONS");
    cx.background_executor().timer(delay(900)).await;
    key("escape", cx).await;
    cx.update(|w, cx| {
        let s = view.read(cx);
        assert!(s.tab().editing && !s.completion_open(w, cx));
    })
    .unwrap();
    key("ctrl-space", cx).await;
    wait_menu(&view, "append", cx).await;
    key("down", cx).await;
    key("enter", cx).await;
    cx.update(|_, cx| {
        let t = view.read(cx).tab();
        assert_eq!(t.book.cells[3].source(), "values.clear");
        assert!(t.tx.is_none());
    })
    .unwrap();
    cx.update(|w, cx| {
        view.update(cx, |s, cx| {
            let editor = s.editor(w, cx).unwrap();
            editor.update(cx, |e, cx| {
                e.replace_all("logits = features @ torch.randn(128, 10)", w, cx);
            });
        })
    })
    .unwrap();
    key("ctrl-home", cx).await;
    key("right", cx).await;
    key("ctrl-k", cx).await;
    key("ctrl-i", cx).await;
    wait_shape(&view, 3, "Tensor[[32, 10]]", cx).await;
    eprintln!("EDIT SHAPE");
    cx.background_executor().timer(delay(950)).await;
    // Hover the input in the previous cell without changing focus.
    cx.update(|w, cx| {
        let bounds = view.read(cx).tab().list.bounds_for_item(2).unwrap();
        w.dispatch_event(
            MouseMoveEvent {
                position: point(bounds.left() + px(97.), bounds.top() + px(86.)),
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    wait_shape(&view, 2, "Tensor[[32, 128]]", cx).await;
    cx.update(|_, cx| assert_eq!(view.read(cx).tab().current, 3))
        .unwrap();
    eprintln!("EDIT POINTER TYPE");
    key("escape", cx).await;
    key("ctrl-z", cx).await;
    cx.update(|w, cx| {
        view.update(cx, |s, cx| {
            s.current().jump(1);
            s.action("Command mode", w, cx);
        })
    })
    .unwrap();
    eprintln!("EDIT PREVIEW");
    cx.background_executor().timer(delay(1100)).await;
    key("enter", cx).await;
    key("shift-enter", cx).await;
    cx.update(|_, cx| {
        let t = view.read(cx).tab();
        assert!(!t.editing && t.current == 2 && t.tx.is_none());
        assert_eq!(t.book.cells[1].source(), expected);
    })
    .unwrap();
    key("b", cx).await;
    key("j", cx).await;
    cx.update(|_, cx| {
        let t = view.read(cx).tab();
        assert!(t.editing);
        assert_eq!(t.book.cells[3].source(), "j");
    })
    .unwrap();
    key("enter", cx).await;
    key("ctrl-shift-p", cx).await;
    key("escape", cx).await;
    key("k", cx).await;
    key("escape", cx).await;
    cx.update(|_, cx| {
        let t = view.read(cx).tab();
        assert!(!t.editing);
        assert_eq!(t.book.cells[3].source(), "j\nk");
    })
    .unwrap();
    if let Some(dir) = std::env::var_os("AXON_NOTEBOOK_FIXTURES") {
        let mut checked = 0;
        for file in fs::read_dir(&dir).unwrap() {
            let file = file.unwrap().path();
            if file.extension().is_some_and(|ext| ext == "ipynb") {
                let (book, bytes) = read_book(&file).unwrap();
                let before: V = serde_json::from_slice(&bytes).unwrap();
                let after: V = serde_json::from_slice(&book.encode(false).unwrap()).unwrap();
                assert!(before == after, "Round trip changed {}", file.display());
                checked += 1;
            }
        }
        eprintln!("EDIT round-tripped {checked} notebooks");
        for (name, index, tag) in [
            ("bengio_mlp", 0, "BENGIO"),
            ("linear_reg", 4, "LINEAR"),
            ("backprop", 4, "GRAD"),
            ("mlp_batchnorm_cleaned_observations", 14, "TABLE"),
        ] {
            let p = PathBuf::from(&dir).join(format!("{name}.ipynb"));
            if !p.exists() {
                continue;
            }
            let copy = tmp.path().join(p.file_name().unwrap());
            fs::copy(p, &copy).unwrap();
            let (b, bytes) = read_book(&copy).unwrap();
            let original = b.cells[index].source();
            cx.update(|w, cx| {
                view.update(cx, |s, cx| {
                    s.add(b, Some(copy), Some(bytes));
                    s.current().jump(index);
                    s.focus.focus(w, cx);
                    cx.notify();
                })
            })
            .unwrap();
            cx.background_executor().timer(delay(2100)).await;
            cx.update(|_, cx| {
                let t = view.read(cx).tab();
                let row = t.list.bounds_for_item(index).unwrap();
                assert!(
                    row.intersects(&t.list.viewport_bounds()),
                    "Missing row {tag}"
                );
                assert!(t.tx.is_none());
            })
            .unwrap();
            eprintln!("EDIT {tag}");
            cx.background_executor().timer(delay(1450)).await;
            key("enter", cx).await;
            key("ctrl-end", cx).await;
            key("x", cx).await;
            cx.update(|_, cx| {
                let t = view.read(cx).tab();
                assert!(
                    t.editing && t.book.cells[index].source() == format!("{original}x"),
                    "Typing failed in {tag}"
                );
            })
            .unwrap();
            key("ctrl-z", cx).await;
            key("escape", cx).await;
            cx.update(|_, cx| {
                let t = view.read(cx).tab();
                assert!(
                    !t.editing && t.book.cells[index].source() == original,
                    "Undo failed in {tag}"
                );
                assert!(t.tx.is_none());
            })
            .unwrap();
        }
    }
    cx.update(|w, cx| view.update(cx, |s, cx| s.action("Settings", w, cx)))
        .unwrap();
    cx.background_executor().timer(delay(520)).await;
    eprintln!("EDIT SETTINGS");
    #[cfg(windows)]
    {
        cx.update(|w, cx| view.update(cx, |s, cx| s.action("Color theme", w, cx)))
            .unwrap();
        cx.background_executor().timer(delay(400)).await;
        cx.update(|w, cx| {
            assert!(view.read(cx).dialog.is_some());
            let center = w.viewport_size().width / 2.;
            click_at(point(center, px(80.)), 1, w, cx);
            assert!(view.read(cx).dialog.is_some());
            click_at(point(px(6.), px(100.)), 1, w, cx);
            assert!(
                view.read(cx).dialog.is_none(),
                "outside click left dialog open"
            );
            assert!(view.read(cx).prefs.is_some());
        })
        .unwrap();
        cx.background_executor().timer(delay(400)).await;
        cx.update(|w, cx| {
            click_at(point(px(6.), px(100.)), 1, w, cx);
            assert!(
                view.read(cx).prefs.is_none(),
                "outside click left settings open"
            );
            view.update(cx, |s, cx| s.action("Settings", w, cx));
        })
        .unwrap();
    }
    cx.background_executor().timer(delay(1400)).await;
    cx.update(|w, cx| {
        view.update(cx, |s, cx| {
            assert_eq!(theme::palette().name, theme::DEFAULT_THEME);
            #[cfg(windows)]
            {
                s.action("Accent color", w, cx);
                s.submit(Some("Mint".into()), w, cx);
                assert_eq!(theme::palette().accent, 0x66dfbd);
            }
            s.action("Color theme", w, cx);
            s.submit(Some("Nord".into()), w, cx);
            assert!(s.prefs.is_some());
            assert_eq!(theme::palette().name, "Nord");
        })
    })
    .unwrap();
    cx.background_executor().timer(delay(400)).await;
    eprintln!("EDIT NORD");
    cx.background_executor().timer(delay(1150)).await;
    key("ctrl-f", cx).await;
    for k in ["s", "h", "e", "l", "l"] {
        key(k, cx).await;
    }
    cx.update(|_, cx| assert_eq!(view.read(cx).prefs.as_ref().unwrap().page, 3))
        .unwrap();
    key("escape", cx).await;
    cx.update(|_, cx| assert!(view.read(cx).prefs.is_some()))
        .unwrap();
    key("escape", cx).await;
    cx.update(|w, cx| {
        assert!(view.read(cx).prefs.is_none());
        assert_eq!(theme::palette().name, "Nord");
        assert_eq!(Settings::load().theme, "Nord");
        view.update(cx, |s, cx| {
            s.add(Book::default(), None, None);
            s.action("Colab: Upload active tab as a new Drive copy", w, cx);
            let options = s.choices(cx);
            assert_eq!(options[0], "Cancel");
            assert!(options[1].starts_with(&format!("Upload {} (", s.tab().title())));
            s.submit(None, w, cx);
            assert!(s.dialog.is_none() && !s.drive_busy);
            s.action("Colab: Start two-way Drive sync", w, cx);
            assert_eq!(s.choices(cx)[0], "Cancel");
            s.submit(None, w, cx);
            assert!(!s.cloud.sync_active());
            #[cfg(windows)]
            for command in [
                "Colab: Remember Drive sign-in",
                "Colab: Remember runtime sign-in",
                "Colab: Forget Google sign-ins",
            ] {
                s.action(command, w, cx);
                assert_eq!(s.choices(cx)[0], "Cancel");
                s.submit(None, w, cx);
                assert!(s.dialog.is_none() && !s.drive_busy);
            }
            let previous = s.message.clone();
            s.cloud_submit(
                json!({"op":"eligibility"}),
                "Eligible • GPU T4 • STANDARD".into(),
                w,
                cx,
            );
            assert!(s.dialog.is_none() && s.message == previous);
            s.cloud_submit(json!({"op":"specs"}), "T4 • STANDARD".into(), w, cx);
            let options = s.choices(cx);
            assert_eq!(options[0], "Cancel");
            assert!(options[1].contains("accept usage charges"));
            s.submit(None, w, cx);
            assert!(s.dialog.is_none());
            #[cfg(windows)]
            {
                assert!(!s.tab().colab_run);
                s.action("Colab: Choose runtime", w, cx);
                assert!(s.choices(cx).iter().any(|o| o == "Connect existing CPU"));
                s.submit(None, w, cx);
                assert!(!s.tab().colab_run);
                s.cloud.fixture_runtime();
                let (id,rev)=(s.tab().id,s.tab().rev);
                s.cloud.fixture_sync(id,rev);
                assert_eq!(s.cloud.sync_label(s.tab()),"Drive synced");
                s.current().rev+=1;
                assert_eq!(s.cloud.sync_label(s.tab()),"Drive changes pending");
                s.action("Colab: Stop Drive sync",w,cx);
                assert_eq!(s.cloud.sync_label(s.tab()),"Unsaved copy");
                s.action("Colab: Choose runtime",w,cx);
                s.submit(Some("End runtime and erase temporary files…".into()),w,cx);
                let ending=s.choices(cx);
                assert_eq!(ending[0],"Cancel");
                assert!(ending[1].contains("runtimes/fixture"));
                let mut stale=s.dialog.as_ref().unwrap().cloud_job.clone().unwrap();
                s.submit(None,w,cx);
                assert!(s.cloud.connected() && !s.cloud.working());
                stale["runtime"]=json!("runtimes/different");
                s.cloud_submit(stale,ending[1].clone(),w,cx);
                assert!(s.message.contains("shutdown cancelled") && s.cloud.connected());
                assert_eq!(s.cloud.target(), "Colab GPU");
                assert!(!s.cloud.status(s.tab().id, "").contains("runtimes/"));
                s.action("Colab: Choose runtime", w, cx);
                s.submit(Some("Use connected Colab kernel".into()), w, cx);
                assert!(s.tab().colab_run);
                s.current().book.cells[0].set("print(285)");
                s.action("Run", w, cx);
                assert_eq!(s.choices(cx)[0], "Cancel");
                let job = s.dialog.as_ref().unwrap().cloud_job.clone().unwrap();
                assert_eq!(job["inline"], true);
                s.submit(None, w, cx);
                assert!(!s.tab().colab_approved);
                s.action("Run", w, cx);
                let confirm = s.choices(cx)[1].clone();
                s.submit(Some(confirm), w, cx);
                assert!(s.tab().colab_approved);
                s.action("Run", w, cx);
                assert!(s.dialog.is_none());
                assert!(s.tab().queue.is_empty() && s.tab().inflight.is_none());
                let png = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEklEQVR4nGNkYPjPwMDAxAAGAAsfAQMU4wsAAAAAAElFTkSuQmCC";
                s.colab_output(&job, &[json!("285"),json!({"png":png})], cx);
                assert_eq!(s.tab().book.cells[0].outputs()[1]["data"]["image/png"],png);
                assert!(s.rasters.get(&s.tabs[s.active].book.cells[0],1).is_some());
                assert_eq!(s.tab().book.cells[0].outputs()[0]["text"], "285");
                s.current().book.cells[0].set("print(45)");
                s.colab_output(&job, &[json!("late")], cx);
                assert_eq!(s.tab().book.cells[0].outputs()[0]["text"], "285");
                s.action("Colab: Choose runtime", w, cx);
                s.submit(Some("Local Python".into()), w, cx);
                assert!(!s.tab().colab_run);
                assert!(!s.tab().colab_approved);
                s.action("Colab: Choose runtime", w, cx);
                s.submit(Some("Make Colab the default".into()), w, cx);
                assert!(Settings::load().default_colab && !s.tab().colab_run);
                s.add(Book::default(), None, None);
                assert!(s.tab().colab_run && !s.tab().colab_approved && s.tab().inflight.is_none());
                s.action("Colab: Choose runtime", w, cx);
                s.submit(Some("Make Local the default".into()), w, cx);
                assert!(!Settings::load().default_colab && s.tab().colab_run);
                for source in ["Drive", "Colab"] {
                    s.cloud.browser.fixture(source);
                    let _ = s.explorer(cx);
                    assert!(!s.explorer_key("delete", w, cx));
                }
                s.action("Colab: Disconnect GPU", w, cx);
                assert_eq!(s.cloud.target(), "Connect Colab");
                s.action("Run", w, cx);
                assert!(s.choices(cx).iter().any(|o| o == "Connect existing CPU"));
                s.submit(None, w, cx);
                assert!(s.tab().queue.is_empty() && s.tab().colab_run);
                for lesson in ["Python basics", "Explore data", "Draw a plot"] {
                    s.action("Commands", w, cx);
                    assert!(s.choices(cx).iter().any(|o| o == "Get started"));
                    s.submit(Some("Get started".into()), w, cx);
                    assert!(s.choices(cx).iter().any(|o| o == lesson));
                    s.submit(Some(lesson.into()), w, cx);
                    let t = s.tab();
                    assert!(t.path.is_none() && t.dirty && !t.colab_run && t.queue.is_empty());
                    assert_eq!(t.book.cells.len(), 2);
                    assert!(t.book.cells[0].source().contains(lesson));
                    assert_eq!(t.book.cells[1].kind(), "code");
                }
            }
        });
    }).unwrap();
    #[cfg(windows)]
    remote_queue(&view, cx).await;
    cx.update(|_, cx| {
        eprintln!("AXON EDIT PASS");
        cx.quit()
    })
    .unwrap()
}

#[cfg(windows)]
async fn remote_queue(view: &Entity<Axon>, cx: &mut AsyncWindowContext) {
    for scenario in ["error", "wait", "changed", "restart"] {
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                let mut book = Book::default();
                book.cells = vec![
                    Cell::new("code", scenario),
                    Cell::new("markdown", "skip"),
                    Cell::new("code", "last"),
                ];
                s.add(book, None, None);
                s.cloud.fixture_queue();
                s.current().colab_run = true;
                s.action("Restart", w, cx);
                assert_eq!(s.choices(cx)[0], "Cancel");
                s.submit(None, w, cx);
                assert!(!s.cloud.working());
                s.action(
                    if scenario == "restart" {
                        "Restart and run all"
                    } else {
                        "Run all"
                    },
                    w,
                    cx,
                );
                let choices = s.choices(cx);
                assert_eq!(choices[0], "Cancel");
                assert!(choices[1].contains("2 code cells"));
                s.submit(Some(choices[1].clone()), w, cx);
                assert!(s.cloud.working());
                if scenario == "wait" {
                    s.action("Close tab", w, cx);
                    assert!(s.message.contains("Stop the running Colab cell"));
                    s.action("Interrupt", w, cx);
                }
                if scenario == "changed" {
                    s.current().book.cells[2].set("different");
                }
            })
        })
        .unwrap();
        for _ in 0..100 {
            if cx.update(|_, cx| !view.read(cx).cloud.working()).unwrap() {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        cx.update(|_, cx| {
            let s = view.read(cx);
            assert!(!s.cloud.working() && s.cloud.connected());
            let t = s.tab();
            let cells = &t.book.cells;
            assert_eq!(cells[0].outputs()[0]["text"], scenario);
            assert_eq!(cells[0].data["execution_count"], 3);
            assert_eq!(t.times.get(&cells[0].key), Some(&0.25));
            assert!(cells[1].outputs().is_empty());
            if scenario == "restart" {
                assert_eq!(cells[2].outputs()[0]["text"], "last");
            } else {
                assert!(cells[2].outputs().is_empty());
            }
        })
        .unwrap();
    }
}

// Exercise the same Save, Reload and Recover actions a user invokes, with a
// conflicting external writer and no user notebooks or kernels involved.
async fn conflicts(view: &Entity<Axon>, cx: &mut AsyncWindowContext, root: &Path) {
    let pause = Duration::from_millis(300);
    for name in ["training.ipynb", "notes.txt"] {
        let path = root.join(name);
        let content = |source: &str| {
            if project::files::notebook(&path) {
                let mut b = Book::default();
                b.cells[0].key = "stable".into();
                b.cells[0].set(source);
                b.encode(false).unwrap()
            } else {
                format!("{source}\r\n").into_bytes()
            }
        };
        fs::write(&path, content("original")).unwrap();
        let (book, bytes) = read_book(&path).unwrap();
        let snapshot = cx
            .update(|w, cx| {
                view.update(cx, |s, cx| {
                    s.settings.autosave_ms = 0;
                    s.add(book, Some(path.clone()), Some(bytes));
                    s.current().book.cells[0].set("local\n");
                    s.dirty(s.active, cx);
                    fs::write(&path, content("external")).unwrap();
                    s.action("Save", w, cx);
                    s.tab().snapshot.clone()
                })
            })
            .unwrap();
        cx.background_executor().timer(pause).await;
        assert_eq!(read_book(&snapshot).unwrap().0.cells[0].source(), "local\n");
        assert_eq!(fs::read(&path).unwrap(), content("external"));
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                assert!(s.tab().dirty && !s.tab().saving);
                s.action("Compare with disk", w, cx)
            })
        })
        .unwrap();
        cx.background_executor().timer(pause).await;
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                let lines = &s
                    .dialog
                    .as_ref()
                    .unwrap()
                    .comparison
                    .as_ref()
                    .unwrap()
                    .lines;
                assert!(
                    lines.iter().any(|l| l == "+local") && lines.iter().any(|l| l == "-external")
                );
                fs::write(&path, content("newer")).unwrap();
                s.submit(Some("Keep snapshot and reload".into()), w, cx);
                assert!(s.tab().saving);
            })
        })
        .unwrap();
        // Check the reload result before the periodic disk scan updates the status.
        let deadline = Instant::now() + pause;
        while cx.update(|_, cx| view.read(cx).tab().saving).unwrap() && Instant::now() < deadline {
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
        }
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                assert!(
                    s.tab().dirty && !s.tab().saving && s.message.contains("cancelled"),
                    "{}",
                    s.message
                );
                assert_eq!(s.tab().book.cells[0].source(), "local\n");
                s.action("Reload from disk", w, cx)
            })
        })
        .unwrap();
        cx.background_executor().timer(pause).await;
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                s.submit(Some("Keep snapshot and reload".into()), w, cx)
            })
        })
        .unwrap();
        cx.background_executor().timer(pause).await;
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                assert!(!s.tab().dirty && s.tab().tx.is_none());
                assert_eq!(s.tab().book.cells[0].source().trim(), "newer");
                s.action("Recover", w, cx);
                s.submit(
                    Some(snapshot.file_name().unwrap().to_str().unwrap().into()),
                    w,
                    cx,
                )
            })
        })
        .unwrap();
        cx.background_executor().timer(pause).await;
        let copy = root.join(format!("copy-{name}"));
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                s.submit(Some("Open recovery copy".into()), w, cx);
                assert_eq!(s.tab().book.cells[0].source(), "local\n");
                assert!(s.tab().dirty && s.tab().path.is_none() && s.tab().tx.is_none());
                s.action("Save As", w, cx);
                s.submit(Some(copy.display().to_string()), w, cx)
            })
        })
        .unwrap();
        cx.background_executor().timer(pause).await;
        assert_eq!(fs::read(&copy).unwrap(), fs::read(&snapshot).unwrap());
        assert_eq!(fs::read(&path).unwrap(), content("newer"));
    }
    eprintln!("AXON RECOVERY PASS");
}
