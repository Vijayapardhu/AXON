//! Changes preview live and save on close. Only Cancel restores the last applied settings.
use super::*;
use ui::*;

type Page = (&'static str, &'static [(&'static str, usize)], &'static str);
const PAGES: [Page; 6] = [
    (
        "Appearance",
        &[
            ("Theme", 0),
            ("Typography", if cfg!(windows) { 5 } else { 4 }),
            ("Notebook cells", if cfg!(windows) { 8 } else { 7 }),
        ],
        "color theme colors editor font family size corner corners radius syntax typography icons file folder",
    ),
    (
        "Editor",
        &[
            ("Editing", 0),
            ("Auto save", 2),
            ("Notebooks", 5),
            ("Writing", 8),
        ],
        "word wrap notebook auto save autosave delay minimap plots style matplotlib seaborn harper grammar spelling proofreading",
    ),
    (
        "Search & Files",
        &[("Explorer", 0), ("Open folders", 3)],
        "workspace files explorer hidden directory sidebar width",
    ),
    (
        "Terminal",
        &[("Sessions", 0), ("Layout", 3)],
        "default shell scrollback history height panel",
    ),
    (
        "Neural Lens",
        &[("Recording", 0)],
        "recording memory events limit snapshot budget operations",
    ),
    (
        "Keymap",
        &[("Shortcuts", 0)],
        "keyboard shortcuts keybindings",
    ),
];
const BINDINGS: &[(&str, &str)] = &[
    ("Open folder", "Ctrl K   Ctrl O"),
    ("Open file", "Ctrl O"),
    ("Focus explorer", "Ctrl Shift E"),
    ("Quick open", "Ctrl P"),
    ("Search in files", "Ctrl Shift F"),
    ("Git source control", "Ctrl Shift G"),
    ("Commit staged files in Git message field", "Ctrl Enter"),
    ("Toggle sidebar", "Ctrl B"),
    ("Rename item", "F2"),
    ("Move to Trash", "Delete"),
    ("Next / previous tab", "Ctrl Tab  /  Ctrl Shift Tab"),
    ("Reopen tab", "Ctrl Shift T"),
    ("Save all", "Ctrl K   S"),
    ("Keyboard shortcuts", "Ctrl K   Ctrl S"),
    ("Terminal", "Ctrl `"),
    ("Settings", "Ctrl ,"),
    ("Format", "Ctrl Shift I"),
    ("Run cell", "Ctrl Enter"),
    ("Markdown preview", "Ctrl Shift V"),
    ("Markdown preview to side", "Ctrl K   V"),
    ("Harper suggestions", "Ctrl ."),
    ("Visualize", "Ctrl Shift V"),
];

fn pages(query: &str) -> Vec<usize> {
    PAGES
        .iter()
        .enumerate()
        .filter_map(|(index, (name, _, terms))| {
            let mut keywords = format!("{} {terms}", name.to_lowercase());
            if index == 0 {
                #[cfg(windows)]
                keywords.push_str(" accent");
                keywords.push(' ');
                keywords.push_str(&theme::THEMES.join(" ").to_lowercase());
                keywords.push(' ');
                keywords.push_str(&symbols::THEMES.join(" ").to_lowercase());
            }
            let hit = query.split_whitespace().all(|word| keywords.contains(word))
                || index == 5
                    && BINDINGS
                        .iter()
                        .any(|(name, keys)| binding_match(name, keys, query));
            hit.then_some(index)
        })
        .collect()
}
fn binding_match(name: &str, keys: &str, query: &str) -> bool {
    let text = format!("{name} {keys}").to_lowercase();
    query.split_whitespace().all(|word| text.contains(word))
}
pub struct Preferences {
    sample: Entity<EditorState>,
    expanded: Option<usize>,
    pub(super) scroll: ScrollHandle,
    baseline: Settings,
    original_mini: bool,
    pub(super) page: usize,
    filter: Entity<InputState>,
}
fn section(name: &'static str) -> Div {
    let p = palette();
    label(name, p.sub)
        .text_size(px(12.))
        .pt_4()
        .pb_2()
        .flex_none()
        .border_b_1()
        .border_color(rgb(p.border))
}
fn setting(name: &'static str, detail: &'static str, control: impl IntoElement) -> Div {
    let p = palette();
    row()
        .flex_none()
        .min_h(px(73.))
        .py_3()
        .gap_5()
        .border_b_1()
        .border_color(rgb(p.border))
        .child(
            col().flex_1().gap_1().child(label(name, p.text)).child(
                label(detail, p.sub)
                    .text_size(px(12.))
                    .line_height(px(19.))
                    .max_w(px(395.)),
            ),
        )
        .child(control)
}
fn field() -> Div {
    let p = palette();
    row()
        .gap_2()
        .px_2()
        .h(px(28.))
        .rounded(px(4.))
        .bg(rgb(p.raised))
        .border_1()
        .border_color(rgb(p.border))
        .flex_none()
}
fn choose(cmd: &'static str, value: &str, cx: &Context<Axon>) -> Stateful<Div> {
    let p = palette();
    field()
        .id(cmd)
        .cursor_pointer()
        .hover(move |r| r.border_color(rgb(p.sub)))
        .child(label(value.to_owned(), p.text).max_w(px(185.)).truncate())
        .child(
            col()
                .gap_0()
                .child(icon("chevron-up", p.sub).size(px(10.)))
                .child(icon("chevron-down", p.sub).size(px(10.))),
        )
        .on_click(cx.listener(move |s, _, w, cx| s.action(cmd, w, cx)))
}
fn toggle(key: &'static str, on: bool, cx: &Context<Axon>) -> Stateful<Div> {
    let p = palette();
    field()
        .id(key)
        .cursor_pointer()
        .hover(move |r| r.border_color(rgb(p.sub)))
        .child(label(
            if on { "On" } else { "Off" },
            if on { p.accent } else { p.sub },
        ))
        .child(
            icon(
                if on { "check" } else { "minus" },
                if on { p.accent } else { p.sub },
            )
            .size(px(13.)),
        )
        .on_click(cx.listener(move |s, _, w, cx| s.adjust(key, 1, w, cx)))
}
fn stepper(key: &'static str, value: String, cx: &Context<Axon>) -> Div {
    let p = palette();
    let step = |delta: i32| {
        hit(format!("{key}-{delta}"))
            .size(px(25.))
            .p_0()
            .rounded(px(3.))
            .justify_center()
            .child(icon(if delta < 0 { "minus" } else { "plus" }, p.sub).size(px(12.)))
            .on_click(cx.listener(move |s, _, w, cx| s.adjust(key, delta, w, cx)))
    };
    field()
        .px_0()
        .gap_1()
        .child(step(-1))
        .child(label(value, p.text).min_w(px(48.)).text_center())
        .child(step(1))
}
impl Axon {
    pub fn show_settings(&mut self, keymap: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.message.clear();
        let sample = cx.new(|cx| EditorState::new(w, cx)
            .language("python").line_number(true).folding(true).soft_wrap(false)
            .default_value("def forward(self, x):\n    h = torch.tanh(self.hidden(x))\n    logits = self.output(h) / 0.8\n    return logits.softmax(dim=-1)"));
        let field = cx.new(|cx| InputState::new(w, cx).placeholder("Search settings…"));
        cx.subscribe(&field, |s, field, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(prefs) = &mut s.prefs
            {
                let q = field.read(cx).value().to_lowercase();
                let matches = pages(&q);
                if let Some(&first) = matches.first()
                    && !matches.contains(&prefs.page)
                {
                    prefs.page = first;
                    prefs.scroll.set_offset(point(px(0.), px(0.)));
                }
                cx.notify()
            }
        })
        .detach();
        self.prefs = Some(Preferences {
            sample,
            expanded: None,
            scroll: ScrollHandle::new(),
            baseline: self.settings.clone(),
            original_mini: self.mini,
            page: if keymap { 5 } else { 0 },
            filter: field,
        });
        self.current().editing = false;
        self.focus.focus(w, cx);
        cx.notify();
    }
    pub fn apply_interface(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        theme::apply(&self.settings, cx);
        for t in &mut self.tabs {
            t.list.remeasure();
            t.mini_cache.borrow_mut().clear();
        }
        w.refresh();
        cx.notify()
    }
    pub fn save_settings(&mut self) -> bool {
        let saved = toml::to_string_pretty(&self.settings)
            .map_err(anyhow::Error::from)
            .and_then(|s| atomic(&home().join("settings.toml"), s.as_bytes(), None));
        match saved {
            Ok(()) => {
                self.message = "Settings saved".into();
                true
            }
            Err(e) => {
                self.message = format!("Could not save settings • {e}");
                false
            }
        }
    }
    pub fn finish_settings(&mut self, cmd: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(mut prefs) = self.prefs.take() else {
            return;
        };
        if cmd == "Cancel" {
            self.settings = prefs.baseline;
            self.mini = prefs.original_mini;
            self.message.clear();
        } else if self.settings != prefs.baseline && !self.save_settings() {
            self.prefs = Some(prefs);
            cx.notify();
            return;
        } else if cmd == "Apply" {
            prefs.baseline = self.settings.clone();
            prefs.original_mini = self.mini;
            self.prefs = Some(prefs);
        }
        self.apply_interface(w, cx);
        self.update_wrap(w, cx);
        self.refresh_project(false, cx);
        self.focus.focus(w, cx);
    }
    fn update_wrap(&self, w: &mut Window, cx: &mut Context<Self>) {
        for tab in &self.tabs {
            for cell in &tab.book.cells {
                if let Some(editor) = tab.editors.get(&cell.key) {
                    let wrap = self.settings.wrap || (!tab.is_text() && cell.kind() != "code");
                    editor.update(cx, |e, cx| e.set_soft_wrap(wrap, w, cx));
                }
            }
        }
    }
    pub fn adjust(&mut self, key: &str, delta: i32, w: &mut Window, cx: &mut Context<Self>) {
        self.message.clear();
        let d = delta as f32;
        let cfg = &mut self.settings;
        match key {
            "Font size" => cfg.font_size = (cfg.font_size + d).clamp(9., 32.),
            "Corners" => cfg.cell_radius = (cfg.cell_radius + 2. * d).clamp(0., 24.),
            "Explorer width" => cfg.left = (cfg.left + d * 12.).clamp(170., 460.),
            "Autosave" => cfg.autosave_ms = if cfg.autosave_ms == 0 { 1800 } else { 0 },
            "Delay" => {
                cfg.autosave_ms = cfg
                    .autosave_ms
                    .saturating_add_signed(delta as i64 * 200)
                    .clamp(200, 60000)
            }
            "Minimap" => {
                self.mini = !self.mini;
                cfg.show_minimap = self.mini
            }
            "Wrap" => {
                cfg.wrap = !cfg.wrap;
                self.update_wrap(w, cx)
            }
            "Harper" => cfg.harper = !cfg.harper,
            "Hidden" => {
                cfg.hidden = !cfg.hidden;
                self.refresh_project(false, cx)
            }
            "Scrollback" => {
                cfg.scrollback = cfg
                    .scrollback
                    .saturating_add_signed(delta as isize * 1000)
                    .clamp(0, 100_000)
            }
            "Height" => cfg.terminal_height = (cfg.terminal_height + d * 20.).clamp(115., 1200.),
            "Events" => {
                cfg.trace_ops = cfg
                    .trace_ops
                    .saturating_add_signed(delta as isize * 64)
                    .clamp(64, 4096)
            }
            "Memory" => {
                cfg.trace_mb = cfg
                    .trace_mb
                    .saturating_add_signed(delta as isize * 32)
                    .clamp(32, 2048)
            }
            "Reset colors" => cfg.syntax.clear(),
            "Reset page" => {
                let defaults = Settings::default();
                match self.prefs.as_ref().map(|p| p.page) {
                    Some(0) => {
                        cfg.theme = defaults.theme;
                        cfg.icon_theme = defaults.icon_theme;
                        cfg.font_family = defaults.font_family;
                        cfg.font_size = defaults.font_size;
                        cfg.cell_radius = defaults.cell_radius;
                        cfg.syntax.clear();
                        cfg.primary = defaults.primary;
                    }
                    Some(1) => {
                        cfg.plot_style = defaults.plot_style;
                        cfg.wrap = defaults.wrap;
                        cfg.harper = defaults.harper;
                        cfg.autosave_ms = defaults.autosave_ms;
                        self.mini = true;
                        cfg.show_minimap = true;
                        self.update_wrap(w, cx)
                    }
                    Some(2) => {
                        cfg.left = defaults.left;
                        cfg.hidden = false;
                        self.refresh_project(false, cx)
                    }
                    Some(3) => {
                        cfg.shell.clear();
                        cfg.terminal_height = defaults.terminal_height;
                        cfg.scrollback = defaults.scrollback;
                    }
                    Some(4) => {
                        cfg.trace_mb = defaults.trace_mb;
                        cfg.trace_ops = defaults.trace_ops;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.apply_interface(w, cx)
    }
    pub fn settings_key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        let m = e.keystroke.modifiers;
        let prefs = self.prefs.as_mut().unwrap();
        let query = prefs.filter.read(cx).value().to_lowercase();
        let matches = pages(&query);
        match key {
            "escape" if !query.is_empty() => {
                prefs.filter.update(cx, |f, cx| f.set_value("", w, cx))
            }
            "escape" => self.finish_settings("OK", w, cx),
            "enter" if prefs.filter.focus_handle(cx).is_focused(w) => self.focus.focus(w, cx),
            "enter" if !matches.is_empty() => self.finish_settings("OK", w, cx),
            "s" if m.control => self.finish_settings("Apply", w, cx),
            "f" if m.control => prefs.filter.update(cx, |f, cx| f.focus(w, cx)),
            "e" if m.control && m.shift => self.focus.focus(w, cx),
            "down" | "up" if !matches.is_empty() => {
                let i = matches.iter().position(|i| *i == prefs.page).unwrap_or(0);
                let n = matches.len();
                prefs.page = matches[(i + if key == "up" { n - 1 } else { 1 }) % n];
                prefs.scroll.set_offset(point(px(0.), px(0.)));
            }
            _ => return,
        }
        cx.stop_propagation();
        w.prevent_default();
        cx.notify();
    }
    pub fn preferences(&self, w: &Window, cx: &Context<Self>) -> AnyElement {
        let p = palette();
        let prefs = self.prefs.as_ref().unwrap();
        let cfg = &self.settings;
        let changed = cfg != &prefs.baseline || prefs.original_mini != self.mini;
        let query = prefs.filter.read(cx).value().to_lowercase();
        let matches = pages(&query);
        let dims = w.viewport_size();
        let compact = dims.width < px(820.);
        let mut tree = col()
            .id("settings-tree")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        for &i in &matches {
            let (name, groups, _) = PAGES[i];
            let expanded = prefs.expanded == Some(i);
            tree = tree.child(
                row()
                    .id(("category", i))
                    .flex_none()
                    .gap_2()
                    .h(px(29.))
                    .px_2()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_color(rgb(p.sub))
                    .hover(move |r| r.bg(rgb(p.raised)).text_color(rgb(p.text)))
                    .when(i == prefs.page, |r| {
                        r.bg(rgb(p.selected)).text_color(rgb(p.accent))
                    })
                    .child(
                        icon(
                            if expanded {
                                "chevron-down"
                            } else {
                                "chevron-right"
                            },
                            if prefs.page == i { p.accent } else { p.sub },
                        )
                        .size(px(13.)),
                    )
                    .child(name)
                    .on_click(cx.listener(move |s, _, w, cx| {
                        let prefs = s.prefs.as_mut().unwrap();
                        prefs.page = i;
                        prefs.expanded = (!expanded).then_some(i);
                        prefs.scroll.set_offset(point(px(0.), px(0.)));
                        s.focus.focus(w, cx);
                        s.message.clear();
                        cx.notify();
                    })),
            );
            if expanded {
                for &(group, index) in groups {
                    tree = tree.child(
                        hit(format!("group-{group}"))
                            .h(px(27.))
                            .pl_8()
                            .rounded(px(4.))
                            .flex_none()
                            .child(label(group, p.sub).text_size(px(12.)))
                            .on_click(cx.listener(move |s, _, w, cx| {
                                let prefs = s.prefs.as_mut().unwrap();
                                prefs.page = i;
                                prefs.scroll.scroll_to_top_of_item(
                                    if i == 1 && index >= 5 && s.settings.autosave_ms == 0 {
                                        index - 1
                                    } else {
                                        index
                                    },
                                );
                                s.focus.focus(w, cx);
                                cx.notify();
                            })),
                    );
                }
            }
        }
        let nav = col()
            .h_full()
            .w(px(if compact { 180. } else { 226. }))
            .flex_none()
            .bg(rgb(p.side))
            .border_r_1()
            .border_color(rgb(p.border))
            .p(px(10.))
            .gap_3()
            .child(
                row()
                    .bg(rgb(p.bg))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(p.border))
                    .h(px(29.))
                    .flex_none()
                    .child(
                        Input::new(&prefs.filter)
                            .appearance(false)
                            .bordered(false)
                            .prefix(icon("search", p.sub).size(px(13.)))
                            .cleanable(true),
                    ),
            )
            .child(tree)
            .child(
                row()
                    .border_t_1()
                    .border_color(rgb(p.border))
                    .pt_2()
                    .gap_2()
                    .child(
                        label("Ctrl-Shift-E", p.sub)
                            .bg(rgb(p.raised))
                            .rounded(px(3.))
                            .px_1()
                            .text_size(px(11.)),
                    )
                    .child(label("Focus Navbar", p.sub).text_size(px(11.))),
            );
        let mut content = col()
            .id(("preference-page", prefs.page))
            .overflow_y_scroll()
            .track_scroll(&prefs.scroll)
            .flex_1()
            .min_h_0()
            .pb_5();
        if matches.is_empty() {
            content =
                content.child(label("Try another search or press Esc to clear it.", p.sub).pt_3());
        } else {
            match prefs.page {
                0 => {
                    content = content
                        .child(section("Theme"))
                        .child(setting(
                            "Color Theme",
                            "The theme used for the workspace, notebook editor and terminal.",
                            choose("Color theme", &cfg.theme, cx),
                        ))
                        .map(|r| {
                            #[cfg(windows)]
                            let r = r.child(setting(
                                "Accent color",
                                "Highlight buttons, selections and focus across the workspace.",
                                choose(
                                    "Accent color",
                                    theme::ACCENTS
                                        .iter()
                                        .find(|(_, c)| *c == cfg.primary)
                                        .map_or("Custom", |(name, _)| *name),
                                    cx,
                                ),
                            ));
                            r
                        })
                        .child(
                            setting(
                                "Syntax Colors",
                                "Override individual token colors across themes.",
                                choose(
                                    "Syntax colors",
                                    if cfg.syntax.is_empty() {
                                        "Default"
                                    } else {
                                        "Custom"
                                    },
                                    cx,
                                ),
                            )
                            .bg(rgb(p.side))
                            .px_4(),
                        )
                        .child(setting(
                            "Icon Theme",
                            "File and folder icons in Explorer, tabs and search.",
                            choose("Icon theme", &cfg.icon_theme, cx),
                        ))
                        .child(section("Typography"))
                        .child(setting(
                            "Font Family",
                            "The monospace font used in cells, files and terminal sessions.",
                            choose("Font family", &cfg.font_family, cx),
                        ))
                        .child(setting(
                            "Font Size",
                            "Set the size of editor and terminal text in pixels.",
                            stepper("Font size", format!("{} px", cfg.font_size), cx),
                        ))
                        .child(section("Notebook cells"))
                        .child(setting(
                            "Corner Radius",
                            "Round the corners of notebook cells. Set to zero for square corners.",
                            stepper("Corners", format!("{} px", cfg.cell_radius), cx),
                        ))
                        .child(
                            col()
                                .relative()
                                .flex_none()
                                .mt_4()
                                .rounded(px(cfg.cell_radius))
                                .overflow_hidden()
                                .bg(rgb(p.paper))
                                .border_1()
                                .border_color(rgb(p.border))
                                .p_2()
                                .child(
                                    Editor::new(&prefs.sample)
                                        .appearance(false)
                                        .bordered(false)
                                        .text_size(px(cfg.font_size))
                                        .h(px((cfg.font_size * 6. + 14.).clamp(84., 168.))),
                                )
                                .child(div().absolute().inset_0().occlude()),
                        );
                }
                1 => {
                    content = content
                        .child(section("Editing"))
                        .child(setting(
                            "Word Wrap",
                            "Wrap long lines in files and code cells at the edge of the editor.",
                            toggle("Wrap", cfg.wrap, cx),
                        ))
                        .child(section("Auto save"))
                        .child(setting(
                            "Auto Save",
                            "Save named files automatically after you stop typing.",
                            toggle("Autosave", cfg.autosave_ms != 0, cx),
                        ))
                        .when(cfg.autosave_ms != 0, |r| {
                            r.child(
                                setting(
                                    "Save Delay",
                                    "Wait this long after the last change before saving.",
                                    stepper("Delay", format!("{} ms", cfg.autosave_ms), cx),
                                )
                                .bg(rgb(p.side))
                                .px_4(),
                            )
                        })
                        .child(section("Notebooks"))
                        .child(setting(
                            "Minimap",
                            "Show an overview of the notebook beside the cells.",
                            toggle("Minimap", self.mini, cx),
                        ))
                        .child(setting(
                            "Plot Style",
                            "Style Matplotlib and Seaborn figures on the next run.",
                            choose("Plot style", &cfg.plot_style, cx),
                        ))
                        .child(section("Writing"))
                        .child(setting(
                            "Harper",
                            "Check English spelling and grammar locally. Press Ctrl+. for suggestions.",
                            toggle("Harper", cfg.harper, cx),
                        ));
                }
                2 => {
                    content = content
                        .child(section("Explorer"))
                        .child(setting(
                            "Show Hidden Files",
                            "Include dotfiles in the explorer and workspace search.",
                            toggle("Hidden", cfg.hidden, cx),
                        ))
                        .child(setting(
                            "Explorer Width",
                            "Set the width of the project panel in pixels.",
                            stepper("Explorer width", format!("{} px", cfg.left as u32), cx),
                        ))
                        .child(section("Open folders"))
                        .when(self.project.roots.is_empty(), |r| {
                            r.child(label("No folders open", p.sub).pt_3())
                        })
                        .children(self.project.roots.iter().map(|root| {
                            let title = ui::display_path(root);
                            label(title, p.text).pt_3().truncate()
                        }));
                }
                3 => {
                    let shell = if cfg.shell.is_empty() {
                        "Login shell"
                    } else {
                        &cfg.shell
                    };
                    content = content
                        .child(section("Sessions"))
                        .child(setting(
                            "Default Shell",
                            "Start new terminal sessions with this shell.",
                            choose("Terminal shell", shell, cx),
                        ))
                        .child(setting(
                            "Scrollback",
                            "The number of lines to keep in each new session.",
                            stepper("Scrollback", cfg.scrollback.to_string(), cx),
                        ))
                        .child(section("Layout"))
                        .child(setting(
                            "Panel Height",
                            "The height of the docked terminal in pixels.",
                            stepper("Height", format!("{} px", cfg.terminal_height as u32), cx),
                        ));
                }
                4 => {
                    content = content
                        .child(section("Recording"))
                        .child(setting(
                            "Operations",
                            "Limit the number of operations in each recording.",
                            stepper("Events", cfg.trace_ops.to_string(), cx),
                        ))
                        .child(setting(
                            "Snapshot Budget",
                            "Limit memory reserved for snapshots per recording.",
                            stepper("Memory", format!("{} MiB", cfg.trace_mb), cx),
                        ));
                }
                _ => {
                    content = content.child(section("Default shortcuts"));
                    let filter = BINDINGS
                        .iter()
                        .any(|(name, keys)| binding_match(name, keys, &query));
                    for &(name, keys) in BINDINGS {
                        if filter && !binding_match(name, keys, &query) {
                            continue;
                        }
                        content = content.child(
                            row()
                                .flex_none()
                                .h(px(38.))
                                .border_b_1()
                                .border_color(rgb(p.border))
                                .child(name)
                                .child(div().flex_1())
                                .child(label(keys, p.sub).text_size(px(12.))),
                        );
                    }
                }
            }
        }
        let toolbar = row()
            .pt_5()
            .pb_5()
            .flex_none()
            .gap_2()
            .child(
                label("User", p.accent)
                    .bg(rgba((p.accent << 8) | 0x20))
                    .px_1()
                    .py(px(2.))
                    .rounded(px(4.)),
            )
            .child("AXON")
            .child(div().flex_1())
            .child(
                hit("edit-settings-file")
                    .py(px(2.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(p.border))
                    .child(if changed {
                        "Apply and edit settings.toml"
                    } else {
                        "Edit in settings.toml"
                    })
                    .on_click(cx.listener(|s, _, w, cx| {
                        s.finish_settings("OK", w, cx);
                        if s.prefs.is_none() {
                            s.open(home().join("settings.toml"), cx);
                        }
                    })),
            );
        let action = |cmd: &'static str| {
            let enabled = cmd != "Apply" || changed;
            field()
                .id(format!("pref-{cmd}"))
                .justify_center()
                .w(px(74.))
                .when(!enabled, |b| b.opacity(0.45))
                .when(cmd == "OK", |b| {
                    b.bg(rgb(p.accent))
                        .border_color(rgb(p.accent))
                        .text_color(rgb(p.bg))
                })
                .when(enabled, |b| {
                    b.cursor_pointer()
                        .hover(move |r| r.border_color(rgb(p.sub)))
                        .on_click(cx.listener(move |s, _, w, cx| s.finish_settings(cmd, w, cx)))
                })
                .child(cmd)
        };
        let pane = col()
            .h_full()
            .flex_1()
            .px(px(if compact { 16. } else { 32. }))
            .child(toolbar)
            .child(
                label(
                    if matches.is_empty() {
                        "No matching settings"
                    } else {
                        PAGES[prefs.page].0
                    },
                    p.text,
                )
                .text_size(px(16.))
                .pt_1()
                .flex_none(),
            )
            .child(content)
            .child(
                row()
                    .border_t_1()
                    .border_color(rgb(p.border))
                    .h(px(51.))
                    .flex_none()
                    .gap_2()
                    .when(prefs.page != 5 && !matches.is_empty(), |r| {
                        r.child(
                            hit("pref-default")
                                .px_1()
                                .child(label("Reset page", p.sub).text_size(px(12.)))
                                .on_click(
                                    cx.listener(|s, _, w, cx| s.adjust("Reset page", 1, w, cx)),
                                ),
                        )
                    })
                    .child(
                        label(
                            if changed && self.message.is_empty() {
                                "Changes save on close".to_owned()
                            } else {
                                self.message.clone()
                            },
                            p.sub,
                        )
                        .text_size(px(11.))
                        .truncate()
                        .flex_1(),
                    )
                    .child(action("Cancel"))
                    .child(action("Apply"))
                    .child(action("OK")),
            );
        let modal = col()
            .rounded(px(13.))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(p.border))
            .shadow_lg()
            .bg(rgb(p.paper))
            .font_family(theme::FONT)
            .text_size(px(13.))
            .text_color(rgb(p.text))
            .w(px((f32::from(dims.width) - 36.).clamp(320., 886.)))
            .h(px((f32::from(dims.height) - 48.).clamp(280., 726.)))
            .child(
                row()
                    .bg(rgb(p.raised))
                    .h(px(32.))
                    .flex_none()
                    .pl_3()
                    .pr_1()
                    .child(label("Settings", p.text).text_size(px(12.)))
                    .child(div().flex_1())
                    .child(
                        hit("pref-close")
                            .child(icon("x", p.text).size(px(13.)))
                            .tooltip(|w, cx| {
                                component::tooltip::Tooltip::new("Save and close").build(w, cx)
                            })
                            .on_click(cx.listener(|s, _, w, cx| s.finish_settings("OK", w, cx))),
                    ),
            )
            .child(row().gap_0().flex_1().min_h_0().child(nav).child(pane));
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba((p.bg << 8) | 0x99))
            .flex()
            .items_center()
            .justify_center()
            .map(|r| {
                #[cfg(windows)]
                let (r, modal) = (
                    r.child(backdrop("preferences-backdrop", cx)),
                    modal.occlude(),
                );
                r.child(modal)
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_matches_commands_and_settings() {
        assert_eq!(super::pages("font family"), [0]);
        assert_eq!(super::pages("ayu dark"), [0]);
        assert_eq!(super::pages("symbols"), [0]);
        assert_eq!(super::pages("open folder"), [5]);
        assert!(super::pages("xyz123").is_empty());
        assert_eq!(super::pages(""), [0, 1, 2, 3, 4, 5]);
    }
}
