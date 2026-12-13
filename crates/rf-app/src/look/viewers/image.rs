//! Resim görüntüleyici: önce kabuk küçük resmi, sonra tam görüntü (arka planda çözülür);
//! tekerlekle %10 yakınlaştırma (sığdır ve %100'de yapışır), sürükle-kaydır, çift tık sığdır,
//! düzey göstergesi, saydamlıkta damalı zemin, animasyon, EXIF katmanı, kopyala, PNG kaydet,
//! renkleri ters çevir, koyu/açık zemin.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rf_win::look::decode::DecodedSource;
use rf_win::thumbs::Bgra;

use super::zoom;
use crate::i18n::tx;
use crate::look::viewer::{HelpButton, HelpItem, MoreItem, Prepared, Probe, ThemeChoice, Viewer};
use crate::look::config::LookSettings;
use crate::settings::LookImageTheme;
use crate::t;

/// QuickLook'un resim görüntüleyicisinin tanıdığı uzantılar.
pub const EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jfif", "jpe", "png", "apng", "gif", "bmp", "dib", "ico", "cur", "webp", "avif", "heic", "heif", "tif", "tiff", "svg",
    "svgz", "tga", "psd", "dds", "exr", "hdr", "jxl", "qoi", "pbm", "pgm", "ppm", "pnm", "wdp", "jxr", "arw", "cr2", "cr3", "crw", "dng",
    "erf", "kdc", "mef", "mos", "mrw", "nef", "nrw", "orf", "pef", "raf", "raw", "rw2", "rwl", "sr2", "srf", "srw", "x3f",
];

/// Tam görüntünün en uzun kenarı (GPU doku sınırının altında).
const MAX_SIDE: u32 = 8192;
const RAW_PREVIEW_SIDE: u32 = 2560;

#[derive(Default)]
pub struct ImageViewer {
    view: Option<Entity<ImageView>>,
    active: Option<Rc<Cell<bool>>>,
}

impl Viewer for ImageViewer {
    fn name(&self) -> &'static str {
        "image"
    }
    fn priority(&self) -> i32 {
        0
    }
    fn can_handle(&self, f: &Probe) -> bool {
        // design files (CorelDRAW, EPS, Krita…): the picture saved inside them
        f.is_file() && (EXTENSIONS.contains(&f.ext.as_str()) || rf_win::design::sniff(&f.ext, &f.head))
    }
    fn prepare(&mut self, f: &Probe, cx: &mut App) -> Prepared {
        let name = super::file_name(&f.path);
        let raw = rf_win::look::decode::is_raw(&f.ext);
        let dims = if raw { None } else { rf_win::look::decode::dimensions(&f.path) };
        let path = f.path.clone();
        self.cleanup();
        let active = Rc::new(Cell::new(true));
        self.active = Some(active.clone());
        self.view = Some(cx.new(|cx| ImageView::new(path, dims, raw, active, cx)));
        let (w, h) = dims.map_or((800.0, 600.0), |(w, h)| (w as f32, h as f32));
        let title = match dims {
            // (a design file's picture is its preview, not the design's size)
            _ if rf_win::design::is_design_ext(&f.ext) => name,
            Some((w, h)) => format!("{w}×{h}: {name}"),
            None => name,
        };
        let mut p = Prepared::new((w.max(240.0), h.max(160.0)), title);
        p.overlay_titlebar = true;
        p.drag_by_body = false;
        p.theme = Some(match cx.global::<LookSettings>().look_image_theme {
            LookImageTheme::Dark => ThemeChoice::Dark,
            LookImageTheme::Light => ThemeChoice::Light,
        });
        p
    }
    fn render(&mut self, _window: &mut Window, _cx: &mut App) -> AnyElement {
        self.view.as_ref().map_or_else(|| div().into_any_element(), |v| v.clone().into_any_element())
    }
    fn more_menu(&self) -> Vec<MoreItem> {
        let Some(v) = self.view.clone() else { return vec![] };
        let item = |label: &'static str, f: fn(&mut ImageView, &mut Window, &mut Context<ImageView>)| {
            let v = v.clone();
            MoreItem { label: label.into(), action: Rc::new(move |window: &mut Window, cx: &mut App| v.update(cx, |iv, cx| f(iv, window, cx))) }
        };
        vec![
            item(t!("Panoya kopyala"), |v, _, cx| v.copy(cx)),
            item(t!("PNG olarak kaydet…"), |v, _, cx| v.save_png(cx)),
            item(t!("Renkleri ters çevir"), |v, _, cx| v.toggle_invert(cx)),
            item(tx("90° sağa döndür", "Rotate 90° right"), |v, _, cx| v.rotate(true, cx)),
            item(tx("90° sola döndür", "Rotate 90° left"), |v, _, cx| v.rotate(false, cx)),
            item(tx("Hizalama ızgarası", "Alignment grid"), |v, _, cx| v.toggle_grid(cx)),
            item(t!("EXIF bilgisi"), |v, _, cx| {
                v.show_exif = !v.show_exif;
                cx.notify();
            }),
            item(tx("Tarihleri değiştir…", "Change the dates…"), |v, window, cx| v.open_dates(window, cx)),
            item(t!("Zemin: koyu/açık"), |_, _, cx| {
                crate::look::config::update(cx, |s| {
                    s.look_image_theme = match s.look_image_theme {
                        LookImageTheme::Dark => LookImageTheme::Light,
                        LookImageTheme::Light => LookImageTheme::Dark,
                    }
                });
                cx.notify();
            }),
        ]
    }
    fn help(&self) -> Vec<HelpItem> {
        let Some(v) = self.view.clone() else { return vec![] };
        let button = |icon, tip: &'static str, f: fn(&mut ImageView, &mut Window, &mut Context<ImageView>)| {
            let v = v.clone();
            HelpButton { icon, tip: tip.into(), action: Rc::new(move |window: &mut Window, cx: &mut App| v.update(cx, |iv, cx| f(iv, window, cx))) }
        };
        let row = |label: &'static str, keys: String, buttons: Vec<HelpButton>| HelpItem { label: label.into(), keys: keys.into(), buttons };
        let (zoom_in, zoom_out) = (tx("Yakınlaştır", "Zoom in"), tx("Uzaklaştır", "Zoom out"));
        let (fit, actual) = (tx("Pencereye sığdır", "Fit to window"), tx("Gerçek boyut (%100)", "Actual size (100%)"));
        let (right, left, grid) = (tx("90° sağa döndür", "Rotate 90° right"), tx("90° sola döndür", "Rotate 90° left"), tx("Hizalama ızgarası", "Alignment grid"));
        let shift = tx("Shift", "Shift");
        vec![
            row(zoom_in, format!("Ctrl + {} · Ctrl + +", tx("tekerlek yukarı", "wheel up")), vec![button(L::ZoomIn, zoom_in, |v, w, cx| v.zoom_by(1.0, w, cx))]),
            row(zoom_out, format!("Ctrl + {} · Ctrl + -", tx("tekerlek aşağı", "wheel down")), vec![button(L::ZoomOut, zoom_out, |v, w, cx| v.zoom_by(-1.0, w, cx))]),
            row(fit, format!("{} · Ctrl + 0", tx("Çift tık", "Double-click")), vec![button(L::Scan, fit, |v, _, cx| v.zoom_fit(cx))]),
            row(actual, "Ctrl + 1".into(), vec![button(L::Search, actual, |v, w, cx| v.zoom_actual(w, cx))]),
            row(tx("Yakınlaştırılmış resmi kaydır", "Move the zoomed picture"), tx("Tıkla ve sürükle", "Click and drag").into(), vec![]),
            row(right, "Ctrl + R".into(), vec![button(L::RotateCw, right, |v, _, cx| v.rotate(true, cx))]),
            row(left, format!("Ctrl + {shift} + R"), vec![button(L::RotateCcw, left, |v, _, cx| v.rotate(false, cx))]),
            row(grid, "Ctrl + G".into(), vec![button(L::Grid3x3, grid, |v, _, cx| v.toggle_grid(cx))]),
        ]
    }
    /// Ctrl with + - 0 1 (zoom), R (rotate; with Shift the other way) and G (the grid), as in the usual picture viewers. The window
    /// hands a viewer only the keys with a modifier.
    fn on_key(&mut self, key: &str, mods: &Modifiers, window: &mut Window, cx: &mut App) -> bool {
        let Some(v) = self.view.clone() else { return false };
        if !mods.control || mods.alt || mods.platform {
            return false;
        }
        match key {
            "+" | "=" | "plus" => v.update(cx, |v, cx| v.zoom_by(1.0, window, cx)),
            "-" | "minus" => v.update(cx, |v, cx| v.zoom_by(-1.0, window, cx)),
            "0" => v.update(cx, |v, cx| v.zoom_fit(cx)),
            "1" => v.update(cx, |v, cx| v.zoom_actual(window, cx)),
            "r" => v.update(cx, |v, cx| v.rotate(!mods.shift, cx)),
            "g" => v.update(cx, |v, cx| v.toggle_grid(cx)),
            _ => return false,
        }
        true
    }
    fn cleanup(&mut self) {
        if let Some(active) = self.active.take() {
            active.set(false);
        }
        self.view = None;
    }
}

impl Drop for ImageViewer {
    fn drop(&mut self) {
        self.cleanup();
    }
}

enum State {
    Loading,
    Ready,
    Failed(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageAction {
    Copy,
    SavePng,
}

#[derive(Default)]
struct PendingActions(Vec<ImageAction>);

impl PendingActions {
    fn push(&mut self, action: ImageAction) {
        if !self.0.contains(&action) {
            self.0.push(action);
        }
    }

    fn take(&mut self) -> Vec<ImageAction> {
        std::mem::take(&mut self.0)
    }
}

fn detail_improves(current: (u32, u32), candidate: (u32, u32)) -> bool {
    let (w, h) = current;
    let (nw, nh) = candidate;
    candidate != current && nw >= w && nh >= h && rf_win::look::decode::same_raw_aspect(current, candidate)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified: Option<std::time::SystemTime>,
    created: Option<std::time::SystemTime>,
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        Some(Self { len: metadata.len(), modified: metadata.modified().ok(), created: metadata.created().ok() })
    }
}

struct RawPreview {
    orientation: u8,
    size: (u32, u32),
    stamp: Option<FileStamp>,
}

pub struct ImageView {
    path: PathBuf,
    active: Rc<Cell<bool>>,
    /// Asıl boyut (döndürülmüş); yakınlaştırma buna göre.
    dims: Option<(f32, f32)>,
    thumb: Option<Arc<RenderImage>>,
    /// Each frame's delay (ms); the pixels live once, in `frames`.
    delays: Vec<u32>,
    frames: Vec<Arc<RenderImage>>,
    frame: usize,
    has_alpha: bool,
    exif: Vec<(String, String)>,
    state: State,
    /// None = sığdır.
    zoom: Option<f32>,
    offset: (f32, f32),
    drag: Option<((f32, f32), (f32, f32))>,
    label_until: Option<Instant>,
    label_task: Option<Task<()>>,
    inverted: bool,
    frames_inverted: bool,
    invert_task: Option<Task<()>>,
    invert_generation: u64,
    show_exif: bool,
    raw_detail: Option<Task<()>>,
    pending_actions: PendingActions,
    /// Quarter turns clockwise the user asked for (0 to 3): the preview only, the file is never changed.
    rotation: u8,
    /// Quarter turns the pixels in `frames` and `thumb` carry now; they catch up with `rotation` off the UI thread (a 24 MP
    /// photo is 96 MB to move), and new pixels (the full picture after the thumbnail, a RAW's detail) start again from 0.
    turned: u8,
    turn_task: Option<Task<()>>,
    turn_generation: u64,
    /// The alignment grid over the picture.
    grid: bool,
    /// The date editor over the picture, while open.
    dates: Option<(Entity<super::dates::DateEditor>, Subscription)>,
    /// "Erase the metadata" was pressed: the panel asks before doing it.
    confirm_strip: bool,
    /// What the last erase or date change did, said in the EXIF panel.
    meta_note: Option<String>,
    _tasks: Vec<Task<()>>,
}

fn render_image(b: &Bgra) -> Option<Arc<RenderImage>> {
    render_image_owned(Bgra { width: b.width, height: b.height, data: b.data.clone() })
}

/// [`render_image`] taking the pixels over (no copy: a 24 MP photo is a 96 MB buffer).
fn render_image_owned(b: Bgra) -> Option<Arc<RenderImage>> {
    let buf = image::RgbaImage::from_raw(b.width, b.height, b.data)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// A frame's pixels back out of the picture the GPU draws.
fn pixels_of(img: &RenderImage) -> Option<Bgra> {
    let s = img.size(0);
    Some(Bgra { width: s.width.0 as u32, height: s.height.0 as u32, data: img.as_bytes(0)?.to_vec() })
}

/// The decoded image as the view keeps it, made off the UI thread.
struct Ready {
    source: DecodedSource,
    width: u32,
    height: u32,
    exif: Vec<(String, String)>,
    has_alpha: bool,
    delays: Vec<u32>,
    frames: Vec<Arc<RenderImage>>,
}

fn ready(d: rf_win::look::decode::Decoded) -> Ready {
    let has_alpha = d.frames.first().is_some_and(|(b, _)| b.data.chunks_exact(4).any(|p| p[3] < 255));
    let delays = d.frames.iter().map(|(_, ms)| *ms).collect();
    let frames = d.frames.into_iter().filter_map(|(b, _)| render_image_owned(b)).collect();
    Ready { source: d.source, width: d.width, height: d.height, exif: d.exif, has_alpha, delays, frames }
}

fn invert_pixels(data: &mut [u8]) {
    for px in data.chunks_exact_mut(4) {
        px[0] = 255 - px[0];
        px[1] = 255 - px[1];
        px[2] = 255 - px[2];
    }
}

fn encode_png(b: Bgra, invert: bool) -> Option<Vec<u8>> {
    let mut rgba = b.data;
    if invert {
        invert_pixels(&mut rgba);
    }
    for px in rgba.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let img = image::RgbaImage::from_raw(b.width, b.height, rgba)?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// The checker texture's tiles covering a picture shown at `shown` (width, height) px.
fn checker_tiles(shown: (f32, f32), dark: bool) -> Vec<AnyElement> {
    const TILE: f32 = 1024.;
    let cols = (shown.0 / TILE).ceil().clamp(1., 64.) as u32;
    let rows = (shown.1 / TILE).ceil().clamp(1., 64.) as u32;
    let tex = checker(dark);
    (0..rows)
        .flat_map(|r| (0..cols).map(move |c| (r, c)))
        .map(|(r, c)| gpui_kit::img(tex.clone()).absolute().left(px(c as f32 * TILE)).top(px(r as f32 * TILE)).w(px(TILE)).h(px(TILE)).into_any_element())
        .collect()
}

/// Damalı zemin dokusu (bir kez üretilir; pencere iş parçacığında).
fn checker(dark: bool) -> Arc<RenderImage> {
    thread_local! {
        static C: std::cell::RefCell<[Option<Arc<RenderImage>>; 2]> = const { std::cell::RefCell::new([None, None]) };
    }
    C.with(|c| {
        let mut c = c.borrow_mut();
        let slot = &mut c[dark as usize];
        slot.get_or_insert_with(|| {
            let (n, cell) = (1024u32, 8u32);
            let (a, b) = if dark { (0x2a, 0x36) } else { (0xff, 0xe6) };
            let mut data = Vec::with_capacity((n * n * 4) as usize);
            for y in 0..n {
                for x in 0..n {
                    let v = if ((x / cell) + (y / cell)) % 2 == 0 { a } else { b };
                    data.extend_from_slice(&[v, v, v, 255]);
                }
            }
            render_image(&Bgra { width: n, height: n, data }).expect("checker")
        })
        .clone()
    })
}

impl ImageView {
    fn new(path: PathBuf, dims: Option<(u32, u32)>, raw: bool, active: Rc<Cell<bool>>, cx: &mut Context<Self>) -> Self {
        let mut v = Self {
            path: path.clone(),
            active,
            dims: dims.map(|(w, h)| (w as f32, h as f32)),
            thumb: None,
            delays: Vec::new(),
            frames: Vec::new(),
            frame: 0,
            has_alpha: false,
            exif: Vec::new(),
            state: State::Loading,
            zoom: None,
            offset: (0.0, 0.0),
            drag: None,
            label_until: None,
            label_task: None,
            inverted: false,
            frames_inverted: false,
            invert_task: None,
            invert_generation: 0,
            show_exif: false,
            raw_detail: None,
            pending_actions: PendingActions::default(),
            rotation: 0,
            turned: 0,
            turn_task: None,
            turn_generation: 0,
            grid: false,
            dates: None,
            confirm_strip: false,
            meta_note: None,
            _tasks: Vec::new(),
        };
        // pencere kapanınca ya da başka dosyaya geçilince GPU dokuları bırakılır
        cx.on_release(|v: &mut Self, cx| {
            for img in v.frames.drain(..).chain(v.thumb.take()) {
                cx.drop_image(img, None);
            }
        })
        .detach();
        if raw {
            let load = cx.background_spawn(async move {
                let stamp = FileStamp::read(&path);
                let preview = rf_win::look::decode::decode_raw_preview(&path, RAW_PREVIEW_SIDE)?;
                if stamp != FileStamp::read(&path) {
                    return None;
                }
                let raw_preview = RawPreview { orientation: preview.orientation, size: (preview.width, preview.height), stamp };
                Some((ready(preview), raw_preview))
            });
            v._tasks.push(cx.spawn(async move |this, cx| {
                let preview = load.await;
                let _ = this.update(cx, |v, cx| {
                    if !v.active.get() {
                        return;
                    }
                    match preview {
                        Some((image, preview)) => {
                            v.loaded(Ok(image), Some(preview), cx);
                        }
                        None => v.load_with_thumbnail(true, cx),
                    }
                });
            }));
        } else {
            v.load_with_thumbnail(false, cx);
        }
        v
    }

    fn load_with_thumbnail(&mut self, raw: bool, cx: &mut Context<Self>) {
        use rf_win::look::decode::{decode_full, decode_picture};
        use rf_win::thumbs::Kind;

        // önce kabuk küçük resmi (çoğunlukla önbellekte, anında)
        let p = self.path.clone();
        let kind = if raw { Kind::ThumbnailOnly } else { Kind::Thumbnail };
        let thumb = cx.background_spawn(async move { rf_win::thumbs::get_image(&p, 256, kind).ok() });
        self._tasks.push(cx.spawn(async move |this, cx| {
            if let Some(t) = thumb.await {
                let _ = this.update(cx, |v, cx| {
                    if v.active.get() && v.frames.is_empty() {
                        v.dims.get_or_insert((t.width as f32, t.height as f32));
                        v.thumb = render_image(&t);
                        v.turned = 0;
                        v.catch_up_rotation(cx);
                        cx.notify();
                    }
                });
            }
        }));
        let path = self.path.clone();
        let decode = if raw { decode_picture } else { decode_full };
        let full = cx.background_spawn(async move { decode(&path, MAX_SIDE).map(ready) });
        self._tasks.push(cx.spawn(async move |this, cx| {
            let r = full.await;
            let _ = this.update(cx, |v, cx| v.loaded(r, None, cx));
        }));
    }

    fn loaded(&mut self, r: anyhow::Result<Ready>, preview: Option<RawPreview>, cx: &mut Context<Self>) {
        if !self.active.get() {
            return;
        }
        match r {
            Ok(d) => {
                log::debug!("look image {} ready via {:?}", self.path.display(), d.source);
                log::debug!("look image display size: {}x{}", d.width, d.height);
                match d.source {
                    DecodedSource::WindowsCodec => crate::look::trace::mark("windows codec image"),
                    DecodedSource::EmbeddedJpeg => crate::look::trace::mark("embedded JPEG image"),
                    DecodedSource::ShellThumbnail => crate::look::trace::mark("shell photo thumbnail"),
                    _ => {}
                }
                crate::look::trace::mark(if preview.is_some() { "raw embedded preview" } else { "tam resim" });
                self.dims = Some((d.width as f32, d.height as f32));
                self.exif = d.exif;
                self.has_alpha = d.has_alpha;
                self.delays = d.delays;
                for img in std::mem::replace(&mut self.frames, d.frames) {
                    cx.drop_image(img, None);
                }
                self.frames_inverted = false;
                self.refresh_inversion(cx);
                if let Some(t) = self.thumb.take() {
                    cx.drop_image(t, None);
                }
                // new pixels, upright: the turn the user asked for is made again on them
                self.turned = 0;
                self.catch_up_rotation(cx);
                self.state = State::Ready;
                if self.frames.len() > 1 {
                    self.animate(cx);
                }
            }
            Err(e) => {
                log::warn!("look image {}: {e:#}", self.path.display());
                self.state = State::Failed(e.to_string());
            }
        }
        if let Some(preview) = preview {
            self.load_raw_detail(preview, cx);
        } else if self.raw_detail.is_none() {
            self.run_pending_actions(cx);
        }
        cx.notify();
    }

    fn load_raw_detail(&mut self, preview: RawPreview, cx: &mut Context<Self>) {
        let path = self.path.clone();
        self.raw_detail = Some(cx.spawn(async move |this, cx| {
            // Let the first image paint and avoid starting a full decode when stepping past this file.
            cx.background_executor().timer(Duration::from_millis(60)).await;
            if !this.read_with(cx, |v, _| v.active.get()).unwrap_or(false) {
                return;
            }
            let result = cx.background_spawn(async move {
                let before = FileStamp::read(&path);
                if preview.stamp.is_some() && preview.stamp != before {
                    anyhow::bail!("RAW file changed after the preview was loaded");
                }
                let decoded = rf_win::look::decode::decode_raw_detail(&path, MAX_SIDE, preview.orientation, preview.size)?;
                if before != FileStamp::read(&path) {
                    anyhow::bail!("RAW file changed while loading detail");
                }
                Ok(ready(decoded))
            }).await;
            let _ = this.update(cx, |v, cx| {
                if !v.active.get() {
                    return;
                }
                match result {
                    Ok(mut detail) => {
                        let frame_size = |f: &Arc<RenderImage>| {
                            let size = f.size(0);
                            (size.width.0 as u32, size.height.0 as u32)
                        };
                        if v.frames.first().zip(detail.frames.first()).is_some_and(|(preview, image)| {
                            detail_improves(frame_size(preview), frame_size(image))
                        }) {
                            if let (Some(zoom), Some((width, _))) = (v.zoom, v.dims) {
                                v.zoom = Some(zoom * width / detail.width as f32);
                            }
                            if detail.exif.is_empty() {
                                detail.exif = std::mem::take(&mut v.exif);
                            }
                            v.loaded(Ok(detail), None, cx);
                        }
                    }
                    Err(e) => log::warn!("look RAW detail {}: {e:#}", v.path.display()),
                }
                v.raw_detail = None;
                v.run_pending_actions(cx);
            });
        }));
    }

    fn run_pending_actions(&mut self, cx: &mut Context<Self>) {
        for action in self.pending_actions.take() {
            match action {
                ImageAction::Copy => self.copy(cx),
                ImageAction::SavePng => self.save_png(cx),
            }
        }
    }

    fn wait_for_image(&mut self, action: ImageAction) -> bool {
        if !self.active.get() {
            return true;
        }
        if matches!(self.state, State::Loading) || self.raw_detail.is_some() {
            self.pending_actions.push(action);
            return true;
        }
        false
    }

    fn animate(&mut self, cx: &mut Context<Self>) {
        let delays: Vec<u32> = self.delays.clone();
        self._tasks.push(cx.spawn(async move |this, cx| {
            let mut i = 0usize;
            loop {
                cx.background_executor().timer(Duration::from_millis(delays[i % delays.len()].max(20) as u64)).await;
                i += 1;
                if this
                    .update(cx, |v, cx| {
                        v.frame = i % v.frames.len().max(1);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    fn toggle_invert(&mut self, cx: &mut Context<Self>) {
        self.inverted = !self.inverted;
        self.refresh_inversion(cx);
        cx.notify();
    }

    fn refresh_inversion(&mut self, cx: &mut Context<Self>) {
        self.invert_generation = self.invert_generation.wrapping_add(1);
        self.invert_task = None;
        if self.inverted == self.frames_inverted || self.frames.is_empty() {
            return;
        }
        let frames = self.frames.clone();
        let generation = self.invert_generation;
        let inverted = self.inverted;
        let work = cx.background_spawn(async move {
            frames.iter().map(|f| {
                let mut b = pixels_of(f)?;
                invert_pixels(&mut b.data);
                render_image_owned(b)
            }).collect::<Option<Vec<_>>>()
        });
        self.invert_task = Some(cx.spawn(async move |this, cx| {
            let turned = work.await;
            let _ = this.update(cx, |v, cx| {
                if v.active.get() && v.invert_generation == generation {
                    v.invert_task = None;
                    if let Some(turned) = turned {
                        for img in std::mem::replace(&mut v.frames, turned) {
                            cx.drop_image(img, None);
                        }
                        v.frames_inverted = inverted;
                        cx.notify();
                    }
                }
            });
        }));
    }

    fn png_bytes(&self) -> Option<Vec<u8>> {
        let f = self.frames.get(self.frame.min(self.frames.len().saturating_sub(1)))?;
        encode_png(pixels_of(f)?, self.inverted != self.frames_inverted)
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if self.wait_for_image(ImageAction::Copy) {
            return;
        }
        if let Some(png) = self.png_bytes() {
            cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, png)));
        }
    }

    fn save_png(&mut self, cx: &mut Context<Self>) {
        if self.wait_for_image(ImageAction::SavePng) {
            return;
        }
        let Some(png) = self.png_bytes() else { return };
        let dir = self.path.parent().map(Path::to_path_buf).unwrap_or_default();
        let stem = self.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "resim".into());
        crate::look::app::png_save_started(cx);
        let rx = cx.prompt_for_new_path(&dir, Some(&format!("{stem}.png")));
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(target))) = rx.await {
                if let Err(e) = cx.background_spawn(async move { std::fs::write(target, png) }).await {
                    log::warn!("look save png: {e}");
                }
            }
            cx.update(crate::look::app::png_save_finished);
        })
        .detach();
    }

    /// The wheel's zoom from the keyboard or a button: the middle of the window stays where it is.
    pub fn zoom_by(&mut self, notches: f32, window: &mut Window, cx: &mut Context<Self>) {
        let area = area_of(window);
        let Some((z, fit, _)) = self.layout(area) else { return };
        let nz = zoom::step(z, fit, notches);
        self.offset = zoom::zoom_offset(self.offset, (area.0 / 2.0, area.1 / 2.0), z, nz);
        self.zoom = if (nz - fit).abs() < 1e-6 { None } else { Some(nz) };
        self.show_label(cx);
        cx.notify();
    }

    /// The whole picture in the window, as a double click does.
    pub fn zoom_fit(&mut self, cx: &mut Context<Self>) {
        self.zoom = None;
        self.show_label(cx);
        cx.notify();
    }

    /// One picture pixel to one screen pixel, around the middle of the window.
    pub fn zoom_actual(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let area = area_of(window);
        let Some((z, fit, _)) = self.layout(area) else { return };
        self.offset = zoom::zoom_offset(self.offset, (area.0 / 2.0, area.1 / 2.0), z, 1.0);
        self.zoom = if (1.0 - fit).abs() < 1e-6 { None } else { Some(1.0) };
        self.show_label(cx);
        cx.notify();
    }

    /// Opens the date editor (see `super::dates`); it closes itself, and a save reads the picture again for its new EXIF.
    pub fn open_dates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dates.is_some() {
            return;
        }
        let editor = cx.new(|cx| super::dates::DateEditor::new(self.path.clone(), window, cx));
        let sub = cx.subscribe(&editor, |v, _, ev: &super::dates::DateEditorEvent, cx| {
            if let super::dates::DateEditorEvent::Saved(note) = ev {
                v.meta_note = Some(note.clone());
                v.show_exif = true;
                v.read_again(cx);
            }
            v.dates = None;
            cx.notify();
        });
        self.dates = Some((editor, sub));
        cx.notify();
    }

    /// Takes the metadata away (after the panel's question), then reads the picture again: the panel shows what is left.
    fn strip_metadata(&mut self, cx: &mut Context<Self>) {
        self.confirm_strip = false;
        let path = self.path.clone();
        let work = cx.background_spawn(async move { rf_win::metadata::strip(&path) });
        self._tasks.push(cx.spawn(async move |this, cx| {
            let r = work.await;
            let _ = this.update(cx, |v, cx| {
                v.meta_note = Some(match r {
                    Ok(r) if r.removed.is_empty() => tx("Silinecek üst veri yoktu.", "There was no metadata to erase.").to_string(),
                    Ok(r) => {
                        let names: Vec<&str> = r.removed.iter().map(|n| removed_name(n)).collect();
                        format!("{} {}", tx("Silinen üst veriler:", "Metadata erased:"), names.join(", "))
                    }
                    Err(e) => format!("{e:#}"),
                });
                v.read_again(cx);
                cx.notify();
            });
        }));
    }

    /// The file decoded anew (its EXIF changed); the picture on the screen stays until the new one is ready.
    fn read_again(&mut self, cx: &mut Context<Self>) {
        if !rf_win::look::decode::is_raw(&crate::look::viewer::Probe::ext_of(&self.path)) {
            self.load_with_thumbnail(false, cx);
        }
    }

    pub fn toggle_grid(&mut self, cx: &mut Context<Self>) {
        self.grid = !self.grid;
        cx.notify();
    }

    /// A quarter turn of the shown picture (the file stays as it is; "Save as PNG" and "Copy" take the picture as shown).
    pub fn rotate(&mut self, clockwise: bool, cx: &mut Context<Self>) {
        self.rotation = (self.rotation + if clockwise { 1 } else { 3 }) % 4;
        self.catch_up_rotation(cx);
    }

    /// Turns the pixels from where they are (`turned`) to where the user wants them (`rotation`), off the UI thread. A newer turn
    /// asked meanwhile drops this one's result (the generation) and starts from the pixels as they are.
    fn catch_up_rotation(&mut self, cx: &mut Context<Self>) {
        self.turn_generation = self.turn_generation.wrapping_add(1);
        self.turn_task = None;
        let turns = (self.rotation + 4 - self.turned) % 4;
        if turns == 0 || (self.frames.is_empty() && self.thumb.is_none()) {
            return;
        }
        // an inversion on its way works on the unturned pixels: it is made again once they are turned
        self.invert_generation = self.invert_generation.wrapping_add(1);
        self.invert_task = None;
        let (frames, thumb) = (self.frames.clone(), self.thumb.clone());
        let (generation, target) = (self.turn_generation, self.rotation);
        let turn = move |img: &Arc<RenderImage>| {
            let b = pixels_of(img)?;
            let (data, width, height) = rotate_bgra(&b.data, b.width, b.height, turns);
            render_image_owned(Bgra { width, height, data })
        };
        let work = cx.background_spawn(async move {
            let frames = frames.iter().map(&turn).collect::<Option<Vec<_>>>();
            (frames, thumb.as_ref().and_then(turn))
        });
        self.turn_task = Some(cx.spawn(async move |this, cx| {
            let (frames, thumb) = work.await;
            let _ = this.update(cx, |v, cx| {
                if !v.active.get() || v.turn_generation != generation {
                    return;
                }
                v.turn_task = None;
                let Some(frames) = frames else { return };
                for img in std::mem::replace(&mut v.frames, frames).into_iter().chain(std::mem::replace(&mut v.thumb, thumb)) {
                    cx.drop_image(img, None);
                }
                if turns % 2 == 1 {
                    v.dims = v.dims.map(|(w, h)| (h, w));
                }
                v.turned = target;
                v.zoom = None;
                v.offset = (0.0, 0.0);
                v.refresh_inversion(cx);
                cx.notify();
            });
        }));
    }

    fn show_label(&mut self, cx: &mut Context<Self>) {
        self.label_until = Some(Instant::now() + Duration::from_millis(900));
        self.label_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(950)).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        }));
    }

    /// Şu anki ölçek, sığdırma ölçeği ve gösterilen boyut.
    fn layout(&self, area: (f32, f32)) -> Option<(f32, f32, (f32, f32))> {
        let dims = self.dims?;
        let fit = zoom::fit_zoom(dims, area);
        let z = self.zoom.unwrap_or(fit);
        Some((z, fit, (dims.0 * z, dims.1 * z)))
    }
}

fn area_of(window: &Window) -> (f32, f32) {
    let s = window.viewport_size();
    (f32::from(s.width), f32::from(s.height))
}

impl Render for ImageView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let light = cx.global::<LookSettings>().look_image_theme == LookImageTheme::Light;
        let (bg, fg) = if light { (rgb(0xf3f3f3), rgb(0x1a1a1a)) } else { (rgb(0x1c1c1c), rgb(0xf0f0f0)) };
        let area = area_of(window);
        let layout = self.layout(area);
        if let Some((_, _, shown)) = layout {
            self.offset = zoom::clamp_offset(self.offset, shown, area);
        }
        let (ox, oy) = self.offset;
        let image = self.frames.get(self.frame).cloned().or_else(|| self.thumb.clone());
        let label = self.label_until.filter(|t| Instant::now() < *t).and(layout).map(|(z, ..)| format!("{:.0}%", z * 100.0));

        let mut root = div()
            .id("look-image")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(bg)
            .on_scroll(cx.listener(|v, ev: &ScrollEvent, window, cx| {
                // çentik: Windows'ta 3 satır (yumuşak kaydırma bunu parçalara bölerek gönderir);
                // dokunmatik yüzeyin piksel kaydırmasında ~100 piksel
                let dy = match ev.delta {
                    ScrollDelta::Pixels(p) => f32::from(p.y) / 100.0,
                    ScrollDelta::Lines(l) => l.y / 3.0,
                };
                if dy == 0.0 {
                    return;
                }
                let area = area_of(window);
                let Some((z, fit, _)) = v.layout(area) else { return };
                let nz = zoom::step(z, fit, dy);
                let cursor = (f32::from(ev.position.x), f32::from(ev.position.y));
                v.offset = zoom::zoom_offset(v.offset, cursor, z, nz);
                v.zoom = if (nz - fit).abs() < 1e-6 { None } else { Some(nz) };
                v.show_label(cx);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|v, ev: &MouseDownEvent, _, cx| {
                if ev.click_count == 2 {
                    v.zoom = None;
                    v.show_label(cx);
                    cx.notify();
                    return;
                }
                v.drag = Some(((f32::from(ev.position.x), f32::from(ev.position.y)), v.offset));
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|v, _: &MouseUpEvent, _, _| v.drag = None))
            .on_mouse_move(cx.listener(|v, ev: &MouseMoveEvent, _, cx| {
                if let Some((start, from)) = v.drag {
                    if ev.pressed_button != Some(MouseButton::Left) {
                        v.drag = None;
                        return;
                    }
                    v.offset = (from.0 + f32::from(ev.position.x) - start.0, from.1 + f32::from(ev.position.y) - start.1);
                    cx.notify();
                }
            }));

        if let (Some(img_src), Some((_, _, shown))) = (image, layout) {
            if self.has_alpha && !self.inverted {
                root = root.child(
                    div()
                        .absolute()
                        .left(px(ox))
                        .top(px(oy))
                        .w(px(shown.0))
                        .h(px(shown.1))
                        .overflow_hidden()
                        // the 1024 px texture laid as tiles over the whole picture: placed once, a picture shown wider or taller than
                        // 1024 px had no checks on its far part (a wide transparent SVG logo, 2026-12-06)
                        .children(checker_tiles(shown, !light)),
                );
            }
            root = root.child(gpui_kit::img(img_src).absolute().left(px(ox)).top(px(oy)).w(px(shown.0)).h(px(shown.1)).object_fit(ObjectFit::Fill));
            if self.grid {
                root = root.child(grid_overlay(ox, oy, shown));
            }
        } else if let State::Failed(e) = &self.state {
            root = root.child(
                v_flex()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .text_color(fg)
                    .child(t!("Bu resim açılamadı"))
                    .child(div().text_xs().opacity(0.7).child(e.clone())),
            );
        }
        if let Some(l) = label {
            root = root.child(
                div().absolute().inset_0().flex().items_center().justify_center().child(
                    div().px_4().py_2().rounded(px(8.)).bg(hsla(0., 0., 0., 0.6)).text_color(white()).text_lg().child(l),
                ),
            );
        }
        if self.show_exif {
            root = root.child(self.exif_panel(area, cx));
        }
        if let Some((editor, _)) = &self.dates {
            root = root.child(
                div()
                    .id("look-dates-backdrop")
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(hsla(0., 0., 0., 0.35))
                    // the picture under the editor neither drags nor zooms
                    .occlude()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .child(editor.clone()),
            );
        }
        root.when(matches!(self.state, State::Loading) && self.thumb.is_none(), |d| {
            d.child(div().absolute().inset_0().flex().items_center().justify_center().text_color(fg).opacity(0.6).child(t!("Yükleniyor…")))
        })
    }
}

/// The name of what an erase took away, in the user's language.
fn removed_name(n: &str) -> &'static str {
    match n {
        "Comment" => tx("Yorum", "Comment"),
        "Thumbnail" => tx("Küçük resim", "Thumbnail"),
        "EXIF" => "EXIF",
        "GPS" => "GPS",
        "XMP" => "XMP",
        "IPTC" => "IPTC",
        _ => "?",
    }
}

impl ImageView {
    /// The EXIF panel: its two buttons (erase, change the dates; the user, 2026-12-13: an orange Erase button there), the question
    /// before an erase, what the last change did, and the fields read.
    fn exif_panel(&self, area: (f32, f32), cx: &mut Context<Self>) -> impl IntoElement {
        let orange = rgb(0xeb5a2e);
        let chip = |id: &'static str, icon: L, label: &'static str| {
            h_flex()
                .id(id)
                .gap_1()
                .px_2()
                .py_1()
                .rounded(px(6.))
                .items_center()
                .cursor_pointer()
                .hover(|s| s.opacity(0.85))
                .child(gpui_kit::component::Icon::new(icon).size(px(14.)))
                .child(label)
        };
        let can_strip = rf_win::metadata::supported(&self.path);
        v_flex()
            .id("look-exif")
            .absolute()
            .left(px(12.))
            .bottom(px(12.))
            .max_w(px((area.0 - 24.0).max(200.0)))
            .max_h(px((area.1 - 80.0).max(100.0)))
            .overflow_y_scroll()
            .p_3()
            .gap_0p5()
            .rounded(px(8.))
            .bg(hsla(0., 0., 0., 0.65))
            .text_color(white())
            .text_xs()
            // a press on the panel is not the start of a drag of the picture
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                h_flex()
                    .gap_2()
                    .pb_1()
                    .when(can_strip, |d| {
                        d.child(chip("exif-erase", L::Eraser, tx("Üst verileri sil", "Erase metadata")).bg(orange).on_click(cx.listener(|v, _, _, cx| {
                            v.confirm_strip = true;
                            cx.notify();
                        })))
                    })
                    .child(
                        chip("exif-dates", L::CalendarClock, tx("Tarihleri değiştir", "Change the dates"))
                            .border_1()
                            .border_color(hsla(0., 0., 1., 0.35))
                            .on_click(cx.listener(|v, _, window, cx| v.open_dates(window, cx))),
                    ),
            )
            .when(self.confirm_strip, |d| {
                d.child(
                    v_flex()
                        .gap_1()
                        .py_1()
                        .child(tx(
                            "Bu dosyadan EXIF, GPS, XMP ve IPTC silinsin mi? Yön ve renk profili korunur.",
                            "Remove EXIF, GPS, XMP and IPTC from this file? The orientation and the colour profile stay.",
                        ))
                        .child(
                            h_flex()
                                .gap_2()
                                .child(chip("exif-erase-yes", L::Eraser, tx("Sil", "Erase")).bg(orange).on_click(cx.listener(|v, _, _, cx| v.strip_metadata(cx))))
                                .child(chip("exif-erase-no", L::X, tx("İptal", "Cancel")).border_1().border_color(hsla(0., 0., 1., 0.35)).on_click(cx.listener(
                                    |v, _, _, cx| {
                                        v.confirm_strip = false;
                                        cx.notify();
                                    },
                                ))),
                        ),
                )
            })
            .when_some(self.meta_note.clone(), |d, note| d.child(div().py_1().text_color(rgb(0xf7cb4d)).child(note)))
            .when(self.exif.is_empty(), |d| d.child(div().opacity(0.7).child(tx("Bu dosyada EXIF bilgisi yok.", "This file has no EXIF information."))))
            .children(self.exif.iter().map(|(k, v)| h_flex().gap_2().child(div().opacity(0.7).child(k.clone())).child(v.clone())))
    }
}

/// `px` (BGRA, `w` × `h`) turned `turns` quarter turns clockwise; gives the pixels and their new width and height.
fn rotate_bgra(px: &[u8], w: u32, h: u32, turns: u8) -> (Vec<u8>, u32, u32) {
    let (w, h) = (w as usize, h as usize);
    let turns = turns % 4;
    let (nw, nh) = if turns % 2 == 1 { (h, w) } else { (w, h) };
    let mut out = vec![0u8; px.len()];
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = match turns {
                1 => (h - 1 - y, x),
                2 => (w - 1 - x, h - 1 - y),
                3 => (y, w - 1 - x),
                _ => (x, y),
            };
            let (from, to) = ((y * w + x) * 4, (ny * nw + nx) * 4);
            out[to..to + 4].copy_from_slice(&px[from..from + 4]);
        }
    }
    (out, nw as u32, nh as u32)
}

/// The alignment grid over a picture shown at (`ox`, `oy`), `shown` big: a line every twelfth, the thirds marked more (the rule of
/// thirds), each white line with a dark one beside it so it shows on a light picture too. Plain boxes without listeners: the
/// picture's own drag and wheel go on working through them.
fn grid_overlay(ox: f32, oy: f32, shown: (f32, f32)) -> Div {
    let mut d = div().absolute().left(px(ox)).top(px(oy)).w(px(shown.0)).h(px(shown.1)).overflow_hidden();
    for i in 1..12 {
        let alpha = if i % 4 == 0 { 0.55 } else { 0.22 };
        let (x, y) = ((shown.0 * i as f32 / 12.0).round(), (shown.1 * i as f32 / 12.0).round());
        d = d
            .child(div().absolute().left(px(x + 1.0)).top_0().bottom_0().w(px(1.)).bg(hsla(0., 0., 0., 0.25)))
            .child(div().absolute().left(px(x)).top_0().bottom_0().w(px(1.)).bg(hsla(0., 0., 1., alpha)))
            .child(div().absolute().top(px(y + 1.0)).left_0().right_0().h(px(1.)).bg(hsla(0., 0., 0., 0.25)))
            .child(div().absolute().top(px(y)).left_0().right_0().h(px(1.)).bg(hsla(0., 0., 1., alpha)));
    }
    d
}

#[cfg(test)]
mod tests {
    use std::fs;

    use rf_win::thumbs::Bgra;

    use super::{FileStamp, ImageAction, PendingActions, detail_improves, encode_png, invert_pixels, rotate_bgra};

    /// A 2 × 3 picture whose pixels carry their number: a quarter turn each way puts them where they belong, four bring it back.
    #[test]
    fn a_quarter_turn_moves_every_pixel_where_it_belongs() {
        // 0 1
        // 2 3
        // 4 5
        let px: Vec<u8> = (0u8..6).flat_map(|n| [n, n, n, 255]).collect();
        let first = |v: &[u8]| v.chunks(4).map(|p| p[0]).collect::<Vec<_>>();
        let (cw, w, h) = rotate_bgra(&px, 2, 3, 1);
        assert_eq!((w, h), (3, 2));
        assert_eq!(first(&cw), [4, 2, 0, 5, 3, 1], "clockwise: the left column becomes the top row, bottom first");
        let (ccw, _, _) = rotate_bgra(&px, 2, 3, 3);
        assert_eq!(first(&ccw), [1, 3, 5, 0, 2, 4], "anticlockwise: the right column becomes the top row");
        let (half, w, h) = rotate_bgra(&px, 2, 3, 2);
        assert_eq!((w, h), (2, 3));
        assert_eq!(first(&half), [5, 4, 3, 2, 1, 0]);
        let mut back = (px.clone(), 2, 3);
        for _ in 0..4 {
            back = rotate_bgra(&back.0, back.1, back.2, 1);
        }
        assert_eq!(back, (px, 2, 3), "four quarter turns give the picture back");
    }

    #[test]
    fn detail_must_add_pixels_without_changing_the_crop() {
        let preview = (1616, 1080);
        assert!(detail_improves(preview, (4608, 3072)));
        assert!(!detail_improves(preview, preview));
        assert!(!detail_improves(preview, (1024, 768)));
        assert!(!detail_improves(preview, (4000, 3000)));
        assert!(!detail_improves(preview, (1080, 1616)));
        assert!(!detail_improves(preview, (4000, 960)));
    }

    #[test]
    fn repeated_actions_during_decode_are_queued_once_in_order() {
        let mut pending = PendingActions::default();
        pending.push(ImageAction::SavePng);
        pending.push(ImageAction::Copy);
        pending.push(ImageAction::SavePng);
        pending.push(ImageAction::Copy);
        assert_eq!(pending.take(), vec![ImageAction::SavePng, ImageAction::Copy]);
        assert!(pending.take().is_empty());
        pending.push(ImageAction::Copy);
        assert_eq!(pending.take(), vec![ImageAction::Copy]);
    }

    #[test]
    fn inversion_preserves_alpha_and_is_reversible() {
        let original = [0, 64, 255, 118, 255, 1, 42, 254];
        let mut pixels = original;
        invert_pixels(&mut pixels);
        assert_eq!(pixels, [255, 191, 0, 118, 0, 254, 213, 254]);
        invert_pixels(&mut pixels);
        assert_eq!(pixels, original);
    }

    #[test]
    fn png_export_applies_an_inversion_that_has_not_been_rendered_yet() {
        let exported = encode_png(Bgra { width: 1, height: 1, data: vec![11, 37, 199, 127] }, true).unwrap();
        let pixels = image::load_from_memory_with_format(&exported, image::ImageFormat::Png).unwrap().into_rgba8();
        assert_eq!(pixels.as_raw(), &[56, 218, 244, 127]);
    }

    #[test]
    fn file_stamp_detects_a_raw_replaced_at_the_same_path() {
        let path = std::env::temp_dir().join(format!("rf-look-file-stamp-{}.arw", std::process::id()));
        fs::write(&path, b"initial").unwrap();
        let initial = FileStamp::read(&path);
        fs::write(&path, b"replacement").unwrap();
        let replacement = FileStamp::read(&path);
        fs::remove_file(&path).unwrap();
        assert!(initial.is_some() && replacement.is_some());
        assert_ne!(initial, replacement);
        assert!(FileStamp::read(&path).is_none());
    }
}
