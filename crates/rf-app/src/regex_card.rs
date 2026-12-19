//! "Regex pattern" card: a regular expression made from a file name (the suggestions of `rf_core::regex_suggest`), edited by
//! hand, tried on examples (the names of the chosen folder and names typed in), copied to the clipboard, or searched for in a
//! folder and its subfolders (a `re:` search). The folder is chosen in a small explorer on the left of the card (its path,
//! the parent, the drives, its subfolders, or Windows' folder dialog).
//!
//! Embed: `cx.new(|cx| RegexCard::new(sample, dir, window, cx))`, subscribe to [`RegexCardEvent`]. The view renders only
//! the 920x600 card; the caller positions it as an overlay (as the bulk rename card).

use crate::t;

use gpui_kit::assets::IconName as L;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rf_core::regex_suggest::{self, Suggestion};

use crate::theme::{self, Palette};

/// How many names of the open folder the card tries the expression on (said under the list).
pub const MAX_EXAMPLES: usize = 500;

pub enum RegexCardEvent {
    Close,
    /// Search this folder and its subfolders with this text (`re:…`).
    Search(std::path::PathBuf, String),
}

pub struct RegexCard {
    /// The folder searched, whose names are the examples.
    dir: std::path::PathBuf,
    dir_input: Entity<InputState>,
    subdirs: Vec<String>,
    drives: Vec<std::path::PathBuf>,
    loading: bool,
    sample: Entity<InputState>,
    regex: Entity<InputState>,
    add: Entity<InputState>,
    suggestions: Vec<Suggestion>,
    /// Names typed in by the person, first in the list.
    mine: Vec<String>,
    /// Names of the open folder (at most [`MAX_EXAMPLES`]); `folder_total` is how many it has.
    folder: Vec<String>,
    folder_total: usize,
    compiled: Result<regex::Regex, String>,
    /// For every example (`mine` then `folder`): where the expression matches.
    ranges: Vec<Option<std::ops::Range<usize>>>,
    copied: Option<&'static str>,
    _subs: Vec<Subscription>,
    _copy_task: Option<Task<()>>,
    _list_task: Option<Task<()>>,
    _pick_task: Option<Task<()>>,
}

/// What the explorer reads of a folder: its subfolders (sorted, hidden ones left out) and the names of everything in it
/// (at most [`MAX_EXAMPLES`]) with how many there are.
fn read_folder(dir: &std::path::Path) -> (Vec<String>, Vec<String>, usize) {
    use std::os::windows::fs::MetadataExt;
    let (mut dirs, mut names, mut total) = (Vec::new(), Vec::new(), 0usize);
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            // (hidden and system: FILE_ATTRIBUTE_HIDDEN 0x2)
            if m.file_attributes() & 0x2 != 0 {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            if m.is_dir() {
                dirs.push(name.clone());
            }
            total += 1;
            if names.len() < MAX_EXAMPLES {
                names.push(name);
            }
        }
    }
    let key = |s: &String| s.to_lowercase();
    dirs.sort_by_key(key);
    names.sort_by_key(key);
    (dirs, names, total)
}

impl EventEmitter<RegexCardEvent> for RegexCard {}

/// The text of a search for `re`: in quotes when it holds a space, as the search reads it.
pub fn search_text(re: &str) -> String {
    if re.contains(char::is_whitespace) { format!("re:\"{re}\"") } else { format!("re:{re}") }
}

impl RegexCard {
    pub fn new(sample: String, dir: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let suggestions = regex_suggest::suggest(&sample);
        // the "same shape" one when there is one: the useful start (the exact name finds only itself)
        let first = suggestions.get(1).or(suggestions.first()).map(|s| s.regex.clone()).unwrap_or_default();
        let sample_in = cx.new(|cx| InputState::new(window, cx).placeholder(t!("IMG_20240512_1430.jpg")).default_value(sample));
        let regex = cx.new(|cx| InputState::new(window, cx).placeholder(t!("Regular expression")).default_value(first));
        let add = cx.new(|cx| InputState::new(window, cx).placeholder(t!("Type a name to try, then Enter")));
        let dir_input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("Folder")).default_value(dir.to_string_lossy().into_owned()));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&dir_input, window, |this, state, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                let typed = std::path::PathBuf::from(state.read(cx).value().trim());
                this.open_dir(typed, window, cx);
            }
        }));
        subs.push(cx.subscribe_in(&sample_in, window, |this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                let s = this.sample.read(cx).value().to_string();
                this.suggestions = regex_suggest::suggest(&s);
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&regex, window, |this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                this.recompute(cx);
            }
        }));
        subs.push(cx.subscribe_in(&add, window, |this, state, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                let v = state.read(cx).value().trim().to_string();
                if !v.is_empty() && !this.mine.contains(&v) {
                    this.mine.insert(0, v);
                }
                state.update(cx, |s, cx| s.set_value("", window, cx));
                this.recompute(cx);
            }
        }));
        regex.update(cx, |s, cx| s.focus(window, cx));
        let mut this = Self {
            dir: std::path::PathBuf::new(),
            dir_input,
            subdirs: Vec::new(),
            drives: Vec::new(),
            loading: false,
            sample: sample_in,
            regex,
            add,
            suggestions,
            mine: Vec::new(),
            folder: Vec::new(),
            folder_total: 0,
            compiled: Err(String::new()),
            ranges: Vec::new(),
            copied: None,
            _subs: subs,
            _copy_task: None,
            _list_task: None,
            _pick_task: None,
        };
        this.recompute(cx);
        this.open_dir(dir, window, cx);
        // the drives, read once (a disconnected network drive can be slow to answer)
        let drives = cx.background_spawn(async move {
            (b'A'..=b'Z').map(|l| std::path::PathBuf::from(format!("{}:\\", l as char))).filter(|p| p.exists()).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let d = drives.await;
            let _ = this.update(cx, |v, cx| {
                v.drives = d;
                cx.notify();
            });
        })
        .detach();
        this
    }

    /// Goes to `dir` in the explorer: its subfolders and names are read in the background, the examples follow.
    fn open_dir(&mut self, dir: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if !dir.as_os_str().is_empty() && !dir.is_dir() {
            return;
        }
        self.dir = dir.clone();
        let shown = dir.to_string_lossy().into_owned();
        self.dir_input.update(cx, |s, cx| s.set_value(shown, window, cx));
        self.loading = true;
        let work = cx.background_spawn(async move { read_folder(&dir) });
        self._list_task = Some(cx.spawn(async move |this, cx| {
            let (dirs, names, total) = work.await;
            let _ = this.update(cx, |v, cx| {
                v.subdirs = dirs;
                v.folder = names;
                v.folder_total = total;
                v.loading = false;
                v.recompute(cx);
            });
        }));
        cx.notify();
    }

    /// Windows' folder dialog, for a folder far from here.
    fn browse(&mut self, cx: &mut Context<Self>) {
        let (tx, rx) = futures::channel::oneshot::channel::<Option<std::path::PathBuf>>();
        let title = t!("Choose the folder to search");
        rf_win::sta::run(move |owner| {
            let _ = tx.send(rf_win::dialogs::pick(owner, title, rf_win::dialogs::Pick::Folder));
        });
        self._pick_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Some(path)) = rx.await else { return };
            let _ = this.update_in(cx, |v, window, cx| v.open_dir(path, window, cx));
        }));
    }

    fn pattern(&self, cx: &App) -> String {
        self.regex.read(cx).value().to_string()
    }

    fn recompute(&mut self, cx: &mut Context<Self>) {
        let p = self.pattern(cx);
        self.compiled = if p.trim().is_empty() { Err(String::new()) } else { rf_core::namefilter::name_regex(&p) };
        self.ranges = match &self.compiled {
            Ok(re) => self.mine.iter().chain(&self.folder).map(|n| regex_suggest::match_range(re, n)).collect(),
            Err(_) => vec![None; self.mine.len() + self.folder.len()],
        };
        cx.notify();
    }

    fn set_regex(&mut self, re: String, window: &mut Window, cx: &mut Context<Self>) {
        self.regex.update(cx, |s, cx| s.set_value(re, window, cx));
        self.recompute(cx);
    }

    fn copy(&mut self, text: String, which: &'static str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied = Some(which);
        self._copy_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
            let _ = this.update(cx, |v, cx| {
                v.copied = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn name_at(&self, i: usize) -> &str {
        if i < self.mine.len() { &self.mine[i] } else { &self.folder[i - self.mine.len()] }
    }
}

fn button(id: &'static str, icon: L, label: &'static str, primary: bool, enabled: bool, p: &Palette) -> Stateful<Div> {
    h_flex()
        .id(id)
        .h(px(32.))
        .px_3()
        .gap_1p5()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .text_sm()
        .when(primary, |d| d.bg(p.accent).text_color(p.accent_text))
        .when(!primary, |d| d.bg(p.hover))
        .when(enabled, |d| d.cursor_pointer().hover(|s| s.opacity(0.85)))
        .when(!enabled, |d| d.opacity(0.45))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
}

impl Render for RegexCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let valid = self.compiled.is_ok();
        let current = self.pattern(cx);
        let matched = self.ranges.iter().filter(|r| r.is_some()).count();
        let total = self.ranges.len();

        let header = h_flex()
            .px_4()
            .py_3()
            .gap_2()
            .items_center()
            .border_b_1()
            .border_color(p.divider)
            .child(Icon::new(L::Regex).size(px(18.)).text_color(p.text_secondary))
            .child(
                v_flex()
                    .flex_1()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(t!("Regex pattern")))
                    .child(div().text_xs().text_color(p.text_secondary).child(t!("A regular expression made from a name, to find the files named the same way"))),
            )
            .child(
                div()
                    .id("rx-close")
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_SM)
                    .cursor_pointer()
                    .hover(|s| s.bg(p.hover))
                    .child(Icon::new(L::X).size(px(14.)))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(RegexCardEvent::Close))),
            );

        let label = |s: &'static str| div().text_xs().text_color(p.text_secondary).child(s);

        let mut chips = h_flex().gap_1().flex_wrap();
        for (i, s) in self.suggestions.iter().enumerate() {
            let on = s.regex == current;
            let re = s.regex.clone();
            chips = chips.child(
                div()
                    .id(("rx-sug", i))
                    .px_2()
                    .py_0p5()
                    .rounded(theme::RADIUS_SM)
                    .text_xs()
                    .cursor_pointer()
                    .border_1()
                    .border_color(if on { p.accent } else { p.border })
                    .when(on, |d| d.bg(p.accent.opacity(0.12)))
                    .hover(|s| s.bg(p.hover))
                    .child(crate::i18n::td(s.label))
                    .on_click(cx.listener(move |this, _, window, cx| this.set_regex(re.clone(), window, cx))),
            );
        }

        let error = match &self.compiled {
            Err(e) if !e.is_empty() => Some(
                h_flex()
                    .gap_1()
                    .items_start()
                    .text_xs()
                    .text_color(p.danger)
                    .child(Icon::new(L::TriangleAlert).size(px(13.)))
                    .child(div().min_w_0().child(e.lines().last().unwrap_or(e).to_string())),
            ),
            _ => None,
        };

        let top = v_flex()
            .px_4()
            .py_3()
            .gap_2()
            .child(label(t!("Name to start from")))
            .child(crate::text_menu::input(&self.sample))
            .child(chips)
            .child(label(t!("Regular expression (case ignored)")))
            .child(div().font_family("Consolas").child(crate::text_menu::input(&self.regex)))
            .children(error)
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_tertiary)
                    .child(t!("^ start · $ end · \\d digit · \\d{4} four digits · \\p{L} letter · . any character · .* anything · (a|b) one or the other · \\. a dot")),
            );

        let list_head = h_flex()
            .px_4()
            .py_1()
            .gap_2()
            .items_center()
            .text_xs()
            .text_color(p.text_secondary)
            .border_t_1()
            .border_b_1()
            .border_color(p.divider)
            .child(div().flex_1().child(if valid { format!("{matched} / {total} {}", t!("names match")) } else { t!("Examples").to_string() }))
            .child(div().w(px(260.)).child(crate::text_menu::input(&self.add)));

        let list = uniform_list(
            "rx-rows",
            total,
            cx.processor(move |this, range: std::ops::Range<usize>, window, _cx| {
                let p = Palette::for_window(window);
                range
                    .map(|i| {
                        let name = this.name_at(i).to_string();
                        let hit = this.ranges.get(i).cloned().flatten();
                        let mine = i < this.mine.len();
                        let text: AnyElement = match hit.clone() {
                            Some(r) => h_flex()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(div().text_color(p.text_secondary).child(name[..r.start].to_string()))
                                .child(div().bg(p.accent.opacity(0.22)).rounded(px(3.)).text_color(p.text).font_weight(FontWeight::MEDIUM).child(name[r.clone()].to_string()))
                                .child(div().text_color(p.text_secondary).child(name[r.end..].to_string()))
                                .into_any_element(),
                            None => div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(p.text_tertiary).child(name).into_any_element(),
                        };
                        h_flex()
                            .id(("rx-row", i))
                            .w_full()
                            .h(px(26.))
                            .px_3()
                            .gap_2()
                            .items_center()
                            .text_sm()
                            .child(
                                Icon::new(if hit.is_some() { L::Check } else { L::Minus })
                                    .size(px(13.))
                                    .text_color(if hit.is_some() { p.accent } else { p.text_tertiary }),
                            )
                            .child(div().flex_1().min_w_0().child(text))
                            .when(mine, |d| d.child(div().text_xs().text_color(p.text_tertiary).child(t!("typed"))))
                            .into_any_element()
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .p_1();

        let limit = (self.folder_total > MAX_EXAMPLES).then(|| {
            div()
                .px_4()
                .py_1()
                .text_xs()
                .text_color(p.text_tertiary)
                .child(t!("Tried on the first 500 names of the folder; the search looks at them all"))
        });

        let small = |id: &'static str, icon: L, tip: &'static str| {
            div()
                .id(id)
                .size(px(28.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_SM)
                .cursor_pointer()
                .hover(|s| s.bg(p.hover))
                .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(w, cx))
                .child(Icon::new(icon).size(px(14.)))
        };
        let mut drives = h_flex().gap_1().flex_wrap();
        for (i, d) in self.drives.iter().enumerate() {
            let on = self.dir.starts_with(d);
            let go = d.clone();
            drives = drives.child(
                div()
                    .id(("rx-drive", i))
                    .px_1p5()
                    .rounded(theme::RADIUS_SM)
                    .text_xs()
                    .cursor_pointer()
                    .when(on, |d| d.bg(p.accent.opacity(0.15)).text_color(p.text))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                    .child(d.to_string_lossy().trim_end_matches('\\').to_string())
                    .on_click(cx.listener(move |this, _, window, cx| this.open_dir(go.clone(), window, cx))),
            );
        }
        let n_sub = self.subdirs.len();
        let subs = uniform_list(
            "rx-dirs",
            n_sub,
            cx.processor(move |this, range: std::ops::Range<usize>, window, cx| {
                let p = Palette::for_window(window);
                range
                    .map(|i| {
                        let name = this.subdirs[i].clone();
                        let go = this.dir.join(&name);
                        h_flex()
                            .id(("rx-dir", i))
                            .w_full()
                            .h(px(24.))
                            .px_2()
                            .gap_1p5()
                            .items_center()
                            .rounded(theme::RADIUS_SM)
                            .text_sm()
                            .cursor_pointer()
                            .hover(|s| s.bg(p.hover))
                            .child(Icon::new(L::Folder).size(px(14.)).text_color(p.text_secondary))
                            .child(div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(name))
                            .on_click(cx.listener(move |this, _, window, cx| this.open_dir(go.clone(), window, cx)))
                            .into_any_element()
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1()
        .p_1();
        let up_click = self.dir.parent().map(|d| d.to_path_buf()).map(|up| cx.listener(move |this: &mut Self, _: &ClickEvent, window, cx| this.open_dir(up.clone(), window, cx)));
        let explorer = v_flex()
            .w(px(250.))
            .flex_none()
            .border_r_1()
            .border_color(p.divider)
            .child(
                v_flex()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .gap_1p5()
                    .child(label(t!("Search in")))
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(small("rx-up", L::ArrowUp, t!("Parent folder")).when_some(up_click, |d, f| d.on_click(f)))
                            .child(div().flex_1().min_w_0().child(crate::text_menu::input(&self.dir_input)))
                            .child(small("rx-browse", L::FolderOpen, t!("Browse…")).on_click(cx.listener(|this, _, _, cx| this.browse(cx)))),
                    )
                    .child(drives),
            )
            .child(div().border_t_1().border_color(p.divider))
            .child(if n_sub == 0 && !self.loading {
                div().p_3().text_xs().text_color(p.text_tertiary).child(t!("No subfolder")).into_any_element()
            } else {
                subs.into_any_element()
            });

        let re_copy = current.clone();
        let search_copy = search_text(&current);
        let search_run = search_copy.clone();
        let search_dir = self.dir.clone();
        let footer = h_flex()
            .px_4()
            .py_3()
            .gap_2()
            .items_center()
            .border_t_1()
            .border_color(p.divider)
            .child(div().flex_1().text_sm().text_color(p.text_secondary).when_some(self.copied, |d, w| d.text_color(p.accent).child(w)))
            .child(button("rx-copy", L::Copy, t!("Copy"), false, valid, &p).when(valid, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.copy(re_copy.clone(), t!("Expression copied"), cx)))
            }))
            .child(button("rx-copy-search", L::ClipboardCopy, t!("Copy as a search"), false, valid, &p).when(valid, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.copy(search_copy.clone(), t!("Search copied"), cx)))
            }))
            .child(button("rx-search", L::Search, t!("Search"), true, valid && !self.dir.as_os_str().is_empty(), &p).when(valid && !self.dir.as_os_str().is_empty(), |b| {
                b.on_click(cx.listener(move |_, _, _, cx| cx.emit(RegexCardEvent::Search(search_dir.clone(), search_run.clone()))))
            }));

        let right = v_flex().flex_1().min_w_0().child(top).child(list_head).child(list).children(limit);
        v_flex()
            .w(px(920.))
            .h(px(600.))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(p.card_bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .text_color(p.text)
            .child(header)
            .child(h_flex().flex_1().min_h_0().items_stretch().child(explorer).child(right))
            .child(footer)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_search_text_quotes_an_expression_with_spaces() {
        assert_eq!(super::search_text(r"^IMG_\d+"), r"^IMG_\d+".replace('^', "re:^"));
        assert_eq!(super::search_text("a b"), "re:\"a b\"");
        let f = rf_core::namefilter::parse(&super::search_text(r"^Facture \d{4}\.pdf$"));
        assert_eq!(f.regex.as_deref(), Some(r"^Facture \d{4}\.pdf$"));
    }
}
