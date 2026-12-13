//! The date editor of the preview's EXIF panel: every date the file carries (EXIF, GPS, XMP, the file's own three), each in a
//! box as "YYYY-MM-DD HH:MM:SS", with "shift them all" and "the shooting date to all the others", written by
//! `rf_win::metadata::write_dates` (only the dates changed; the file is replaced safely).
//!
//! WHY A BOX OVER THE PICTURE, NOT A WINDOW OF ITS OWN: a second window takes the focus, and the preview closes when it loses it
//! (Settings › DirectLook). While the box is open the preview's own keys are off ([`editing`]): a space typed in a date must not
//! close the window, nor an arrow go to the next file.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::NaiveDateTime;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rf_win::metadata::{DateField, DateKey};

use crate::i18n::tx;

const FORMAT: &str = "%Y-%m-%d %H:%M:%S";

static EDITING: AtomicBool = AtomicBool::new(false);

/// Whether a date editor is open: the preview window leaves the keys to it then.
pub fn editing() -> bool {
    EDITING.load(Ordering::Relaxed)
}

pub fn label(k: DateKey) -> &'static str {
    match k {
        DateKey::ExifOriginal => tx("Çekim (EXIF)", "Taken (EXIF)"),
        DateKey::ExifDigitized => tx("Sayısallaştırma (EXIF)", "Digitized (EXIF)"),
        DateKey::ExifModified => tx("Değiştirilme (EXIF)", "Modified (EXIF)"),
        DateKey::GpsDate => "GPS (UTC)",
        DateKey::XmpCreate => tx("Oluşturulma (XMP)", "Created (XMP)"),
        DateKey::XmpModify => tx("Değiştirilme (XMP)", "Modified (XMP)"),
        DateKey::XmpMetadata => tx("Üst veri (XMP)", "Metadata (XMP)"),
        DateKey::PhotoshopCreated => tx("Oluşturulma (Photoshop)", "Created (Photoshop)"),
        DateKey::FileCreated => tx("Dosya oluşturulma", "File created"),
        DateKey::FileModified => tx("Dosya değiştirilme", "File modified"),
        DateKey::FileAccessed => tx("Dosyaya son erişim", "File last opened"),
    }
}

fn parse(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s.trim(), FORMAT).ok()
}

pub enum DateEditorEvent {
    Close,
    /// Written: what to say under the EXIF panel.
    Saved(String),
}

pub struct DateEditor {
    path: PathBuf,
    /// The dates as read, each with its box.
    rows: Vec<(DateField, Entity<InputState>)>,
    shift_h: Entity<InputState>,
    shift_m: Entity<InputState>,
    loading: bool,
    saving: bool,
    error: Option<String>,
    focus: FocusHandle,
}

impl EventEmitter<DateEditorEvent> for DateEditor {}

impl DateEditor {
    pub fn new(path: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        EDITING.store(true, Ordering::Relaxed);
        cx.on_release(|_, _| EDITING.store(false, Ordering::Relaxed)).detach();
        let p = path.clone();
        let read = cx.background_spawn(async move { rf_win::metadata::read_dates(&p) });
        cx.spawn_in(window, async move |this, cx| {
            let r = read.await;
            let _ = this.update_in(cx, |e, window, cx| {
                e.loading = false;
                match r {
                    Ok(fields) => {
                        e.rows = fields
                            .into_iter()
                            .map(|f| {
                                let v = f.value.format(FORMAT).to_string();
                                let input = cx.new(|cx| InputState::new(window, cx).default_value(v));
                                cx.observe(&input, |_, _, cx| cx.notify()).detach();
                                (f, input)
                            })
                            .collect();
                        if let Some((_, first)) = e.rows.first() {
                            first.update(cx, |s, cx| s.focus(window, cx));
                        }
                    }
                    Err(err) => e.error = Some(format!("{err:#}")),
                }
                cx.notify();
            });
        })
        .detach();
        let shift_h = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let shift_m = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self { path, rows: Vec::new(), shift_h, shift_m, loading: true, saving: false, error: None, focus }
    }

    /// The dates in the boxes: `None` for a box that does not hold a date.
    fn values(&self, cx: &App) -> Vec<Option<NaiveDateTime>> {
        self.rows.iter().map(|(_, i)| parse(&i.read(cx).value())).collect()
    }

    fn set_all(&mut self, values: Vec<Option<NaiveDateTime>>, window: &mut Window, cx: &mut Context<Self>) {
        for ((_, input), v) in self.rows.iter().zip(values) {
            if let Some(v) = v {
                input.update(cx, |s, cx| s.set_value(v.format(FORMAT).to_string(), window, cx));
            }
        }
        cx.notify();
    }

    fn shift(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let num = |i: &Entity<InputState>| i.read(cx).value().trim().parse::<i64>().unwrap_or(0);
        let by = chrono::Duration::hours(num(&self.shift_h)) + chrono::Duration::minutes(num(&self.shift_m));
        let moved = self.values(cx).into_iter().map(|v| v.and_then(|v| v.checked_add_signed(by))).collect();
        self.set_all(moved, window, cx);
    }

    fn copy_taken(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let values = self.values(cx);
        let taken = self.rows.iter().zip(&values).find(|((f, _), _)| f.key == DateKey::ExifOriginal).and_then(|(_, v)| *v);
        if let Some(t) = taken {
            let all = values.iter().map(|_| Some(t)).collect();
            self.set_all(all, window, cx);
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let values = self.values(cx);
        if self.saving || values.iter().any(Option::is_none) {
            return;
        }
        // only what changed: a date written back as it was would still rewrite the file
        let changes: Vec<(DateKey, NaiveDateTime)> =
            self.rows.iter().zip(values).filter_map(|((f, _), v)| v.filter(|v| *v != f.value).map(|v| (f.key, v))).collect();
        if changes.is_empty() {
            cx.emit(DateEditorEvent::Close);
            return;
        }
        self.saving = true;
        self.error = None;
        let path = self.path.clone();
        let n = changes.len();
        let work = cx.background_spawn(async move { rf_win::metadata::write_dates(&path, &changes) });
        cx.spawn(async move |this, cx| {
            let r = work.await;
            let _ = this.update(cx, |e, cx| {
                e.saving = false;
                match r {
                    Ok(()) => cx.emit(DateEditorEvent::Saved(tx("{n} tarih kaydedildi.", "{n} dates saved.").replace("{n}", &n.to_string()))),
                    Err(err) => e.error = Some(format!("{err:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn button(id: &'static str, label: &'static str, primary: bool, enabled: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded(px(6.))
        .text_sm()
        .whitespace_nowrap()
        .when(primary, |d| d.bg(rgb(0xeb5a2e)).text_color(white()))
        .when(!primary, |d| d.border_1().border_color(hsla(0., 0., 1., 0.35)))
        .when(enabled, |d| d.cursor_pointer().hover(|s| s.opacity(0.85)))
        .when(!enabled, |d| d.opacity(0.45))
        .child(label)
}

impl Render for DateEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.values(cx);
        let all_valid = !self.rows.is_empty() && values.iter().all(Option::is_some);
        let only_file = !rf_win::metadata::supported(&self.path);
        let has_taken = self.rows.iter().any(|(f, _)| f.key == DateKey::ExifOriginal);
        let field = |input: &Entity<InputState>, valid: bool| {
            div().flex_1().rounded(px(4.)).border_1().border_color(if valid { hsla(0., 0., 1., 0.25) } else { rgb(0xe5484d).into() }).child(Input::new(input).small())
        };
        v_flex()
            .id("look-dates")
            .track_focus(&self.focus)
            .w(px(560.))
            .max_h(relative(0.9))
            .overflow_y_scroll()
            .p_4()
            .gap_2()
            .rounded(px(8.))
            .bg(hsla(0., 0., 0.1, 0.97))
            .border_1()
            .border_color(hsla(0., 0., 1., 0.15))
            .shadow_lg()
            .text_color(white())
            .text_sm()
            // the box's presses and wheel are its own: the picture under it does not move
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|e, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "escape" => {
                    cx.stop_propagation();
                    cx.emit(DateEditorEvent::Close);
                }
                "enter" if !ev.keystroke.modifiers.modified() => {
                    cx.stop_propagation();
                    e.save(cx);
                }
                _ => {}
            }))
            .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(tx("Dosyanın ve üst verilerin tarihleri", "Dates of the file and its metadata")))
            .child(div().text_xs().opacity(0.7).child(tx("Biçim: YYYY-AA-GG SS:DD:ss", "Format: YYYY-MM-DD HH:MM:SS")))
            .when(self.loading, |d| d.child(div().opacity(0.7).child(tx("Okunuyor…", "Reading…"))))
            .children(self.rows.iter().zip(&values).map(|((f, input), v)| {
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().w(px(200.)).flex_shrink_0().child(label(f.key)).when_some(f.offset.clone().filter(|o| o != "UTC"), |d, o| {
                        d.child(div().text_xs().opacity(0.6).child(o))
                    }))
                    .child(field(input, v.is_some()))
            }))
            .when(only_file, |d| d.child(div().text_xs().opacity(0.7).child(tx("Bu biçimde yalnızca dosyanın tarihleri değiştirilebilir.", "This format: only the file's dates can be changed."))))
            .when(!self.rows.is_empty(), |d| {
                d.child(
                    h_flex()
                        .pt_2()
                        .gap_2()
                        .items_center()
                        .child(tx("Hepsini kaydır:", "Shift them all by:"))
                        .child(div().w(px(56.)).child(field(&self.shift_h, true)))
                        .child(tx("sa", "h"))
                        .child(div().w(px(56.)).child(field(&self.shift_m, true)))
                        .child("min")
                        .child(button("dates-shift", tx("Uygula", "Apply"), false, true).on_click(cx.listener(|e, _, window, cx| e.shift(window, cx)))),
                )
                .when(has_taken, |d| {
                    d.child(
                        h_flex().child(
                            button("dates-copy", tx("Çekim tarihini diğerlerine kopyala", "Copy the shooting date to all the others"), false, true)
                                .on_click(cx.listener(|e, _, window, cx| e.copy_taken(window, cx))),
                        ),
                    )
                })
            })
            .when_some(self.error.clone(), |d, err| d.child(div().text_color(rgb(0xff8a80)).child(err)))
            .child(
                h_flex()
                    .pt_2()
                    .gap_2()
                    .justify_end()
                    .child(button("dates-cancel", tx("İptal", "Cancel"), false, true).on_click(cx.listener(|_, _, _, cx| cx.emit(DateEditorEvent::Close))))
                    .child(
                        button("dates-save", if self.saving { tx("Kaydediliyor…", "Saving…") } else { tx("Kaydet", "Save") }, true, all_valid && !self.saving)
                            .on_click(cx.listener(|e, _, _, cx| e.save(cx))),
                    ),
            )
    }
}
