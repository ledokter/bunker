//! Disk usage page (Location::DiskUsage): where the space under a folder or drive goes.
//! The walk is [`rf_win::diskusage`] (below-normal priority, closing the tab stops it); this
//! file draws the result: the current folder's children as a list, biggest first, and as a
//! squarified treemap (folders show their own children inside them, one level deep). A second tab finds duplicate files under the
//! folder shown (`disk_dupes`, issue 1378).
//!
//! The page is also where the space is won back, as in WinDirStat or TreeSize: an item is deleted from its menu or with Delete,
//! its Properties open with Alt+Enter, the preview pane (Alt+P) shows the one selected, and rows and tiles drag out to another
//! window or onto a folder tile, which moves them there. What leaves the disk that way is taken out of the sizes at once
//! ([`Edits`]): the page does not have to walk the disk again to show the space it gave back.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rf_core::format;
use rf_core::treemap::{Rect, squarify};
use rf_win::diskusage::{DiskScan, DiskTree, Metric};

use crate::fluent_menu::{self, Item, Menu, MenuIcon};
use crate::icons;
use crate::t;
use crate::theme::{self, Palette};

/// Rows in the list (the biggest ones; the treemap shows the rest by area).
const LIST_MAX: usize = 400;
/// Rectangles smaller than this (either side) are not drawn.
const MIN_RECT: f32 = 3.;
/// Height of a folder's name strip inside the treemap.
const HEAD_H: f32 = 17.;
/// A folder rectangle shows its children when it is at least this big.
const NEST_MIN: (f32, f32) = (70., 46.);

/// Tab and breadcrumb title: "Disk usage — Windows".
pub fn title(root: &std::path::Path) -> String {
    format!("{} — {}", t!("Disk usage"), rf_core::history::display_name(root))
}

#[derive(Clone)]
pub enum DiskEvent {
    /// Open this path's folder in a normal view with the item selected.
    ShowInFolder(PathBuf),
    /// Open this folder in a new tab, and leave this tab on the analysis (issue 35: "investigating a large subfolder ruins your
    /// current analysis progress because you lose the broader disk usage view and have to trigger a rescan all over again").
    OpenInNewTab(PathBuf),
    /// Delete these items the way a folder's selection is deleted (the same question, the same Status Center work); `true`: for good.
    Delete(Vec<PathBuf>, bool),
    /// Our Properties window for this item.
    Properties(PathBuf),
}

/// How long the page looks for an item it handed over (deleted, dragged out) to leave the disk: past that, the question was
/// cancelled or the drop copied it, and the item stays.
const WATCH_FOR: std::time::Duration = std::time::Duration::from_secs(600);

/// What left the disk from this page since the walk: the tree itself is never changed (the Duplicates tab shares it), so the
/// items gone are hidden and the sizes of the folders above them carry a correction.
#[derive(Default)]
struct Edits {
    gone: HashSet<u32>,
    /// Per folder: bytes, bytes on disk, files, to add to what the walk found (negative once something left it).
    delta: HashMap<u32, [i64; 3]>,
}

impl Edits {
    fn weight(&self, t: &DiskTree, id: u32, m: Metric) -> u64 {
        let d = self.delta.get(&id).map_or(0, |d| if m == Metric::Logical { d[0] } else { d[1] });
        (t.weight(id, m) as i64 + d).max(0) as u64
    }

    fn files(&self, t: &DiskTree, id: u32) -> u32 {
        let d = self.delta.get(&id).map_or(0, |d| d[2]);
        (t.files(id) as i64 + d).max(0) as u32
    }

    /// `id`'s children still there, biggest first.
    fn children(&self, t: &DiskTree, id: u32, m: Metric) -> Vec<u32> {
        let mut v: Vec<u32> = t.sorted_children(id, m).into_iter().filter(|c| !self.gone.contains(c)).collect();
        if !self.delta.is_empty() {
            v.sort_by_key(|&c| std::cmp::Reverse(self.weight(t, c, m)));
        }
        v
    }

    /// `id` left its folder; moved into the folder `into` of the same tree when that is where it went.
    fn remove(&mut self, t: &DiskTree, id: u32, into: Option<u32>) {
        if id == 0 || self.gone.contains(&id) {
            return;
        }
        let amount = [self.weight(t, id, Metric::Logical) as i64, self.weight(t, id, Metric::OnDisk) as i64, self.files(t, id) as i64];
        self.gone.insert(id);
        self.shift(t, t.parent(id), amount, -1);
        if let Some(d) = into.filter(|d| !self.gone.contains(d)) {
            self.shift(t, Some(d), amount, 1);
        }
    }

    /// Adds `amount` (times `sign`) to `at` and every folder above it.
    fn shift(&mut self, t: &DiskTree, mut at: Option<u32>, amount: [i64; 3], sign: i64) {
        while let Some(i) = at {
            let d = self.delta.entry(i).or_default();
            for k in 0..3 {
                d[k] += sign * amount[k];
            }
            at = t.parent(i);
        }
    }
}

/// An item handed over to a delete or a drag, watched until it is no longer on the disk.
struct Pending {
    id: u32,
    path: PathBuf,
    /// The folder of the tree it was dropped on.
    into: Option<u32>,
    since: std::time::Instant,
}

/// Modified, created (Unix ms) and attributes of `p`, for the preview pane (a disk call: never on the interface's thread).
fn file_meta(p: &Path) -> Option<(i64, i64, u32)> {
    use std::os::windows::fs::MetadataExt;
    let md = std::fs::symlink_metadata(p).ok()?;
    Some((format::filetime_to_unix_ms(md.last_write_time()), format::filetime_to_unix_ms(md.creation_time()), md.file_attributes()))
}

impl EventEmitter<DiskEvent> for DiskUsageView {}

/// The page's two tabs: where the space goes, and the files that are there twice (issue 1378).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Usage,
    Duplicates,
}

/// One drawn rectangle of the treemap.
struct Cell {
    id: u32,
    rect: Rect,
    /// A folder's name strip (its children are separate cells inside it).
    head: bool,
    nested: bool,
}

pub struct DiskUsageView {
    root: PathBuf,
    scan: Option<DiskScan>,
    /// (entries, bytes) while walking.
    progress: (u64, u64),
    /// (shared: the Duplicates tab's search reads it on its own thread)
    tree: Option<Arc<DiskTree>>,
    tab: Tab,
    dupes: Option<Entity<crate::disk_dupes::DupesView>>,
    _dupes_sub: Option<Subscription>,
    cur: u32,
    metric: Metric,
    /// Children of `cur`, biggest first.
    kids: Vec<u32>,
    selected: Option<u32>,
    hover: Option<u32>,
    /// Size of the treemap area, measured while drawing.
    area: Size<Pixels>,
    cells: Option<((u32, Metric, i32, i32), Vec<Cell>)>,
    started: std::time::Instant,
    /// The folders the mouse's Back button came up from, the last one first: its Forward button goes down them again (issue 1495).
    ahead: Vec<u32>,
    _poll: Option<Task<()>>,
    edits: Edits,
    pending: Vec<Pending>,
    watching: bool,
    /// A left press on a row or tile (its item, where): moved far enough, it becomes a drag out of the window.
    drag_from: Option<(u32, Point<Pixels>)>,
    /// The last drop taken: a drop on a folder tile reaches the tiles below it too, and only the first one acts.
    last_drop: Option<(Vec<PathBuf>, std::time::Instant)>,
    /// The selected item's dates and attributes, read off the interface's thread, for the preview pane.
    sel_meta: Option<(u32, i64, i64, u32)>,
    _meta_task: Option<Task<()>>,
    /// The folder shown when Scan again was pressed, opened again once the new walk is done.
    reopen: Option<PathBuf>,
    focus: FocusHandle,
}

impl DiskUsageView {
    pub fn new(root: PathBuf, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            // on a spinning NTFS disk with the administrator switch on, the file table comes first (#1155); the walk is the fallback
            scan: Some(DiskScan::start_with(root.clone(), crate::admin_helper::fast_tree)),
            root,
            progress: (0, 0),
            tree: None,
            tab: Tab::Usage,
            dupes: None,
            _dupes_sub: None,
            cur: 0,
            metric: Metric::Logical,
            kids: Vec::new(),
            selected: None,
            hover: None,
            area: size(px(600.), px(400.)),
            cells: None,
            started: std::time::Instant::now(),
            ahead: Vec::new(),
            _poll: None,
            edits: Edits::default(),
            pending: Vec::new(),
            watching: false,
            drag_from: None,
            last_drop: None,
            sel_meta: None,
            _meta_task: None,
            reopen: None,
            focus: cx.focus_handle(),
        };
        this.poll(cx);
        this
    }

    /// The item the preview pane shows: the one selected.
    pub fn preview_target(&self) -> Option<(PathBuf, rf_core::Entry)> {
        let t = self.tree.as_ref()?;
        let id = self.selected?;
        let (m, c, a) = match self.sel_meta {
            Some((i, m, c, a)) if i == id => (m, c, a),
            _ => (0, 0, 0),
        };
        let kind = if t.is_dir(id) { rf_core::EntryKind::Dir } else { rf_core::EntryKind::File };
        Some((t.path(id), rf_core::Entry::new(t.name(id), kind, self.edits.weight(t, id, Metric::Logical), m, c, a)))
    }

    fn select(&mut self, id: Option<u32>, cx: &mut Context<Self>) {
        self.selected = id;
        cx.notify();
        let (Some(id), Some(t)) = (id, &self.tree) else { return };
        if self.sel_meta.is_some_and(|m| m.0 == id) {
            return;
        }
        let path = t.path(id);
        self._meta_task = Some(cx.spawn(async move |this, cx| {
            let meta = cx.background_spawn(async move { file_meta(&path) }).await;
            let _ = this.update(cx, |v, cx| {
                if let Some((m, c, a)) = meta {
                    v.sel_meta = Some((id, m, c, a));
                    cx.notify();
                }
            });
        }));
    }

    /// Walks the disk again (Scan again), back on the folder shown once it is done.
    fn rescan(&mut self, cx: &mut Context<Self>) {
        if self.scan.is_some() {
            return;
        }
        self.reopen = self.tree.as_ref().map(|t| t.path(self.cur));
        self.scan = Some(DiskScan::start_with(self.root.clone(), crate::admin_helper::fast_tree));
        self.tree = None;
        self.edits = Edits::default();
        self.pending.clear();
        self.selected = None;
        self.hover = None;
        self.ahead.clear();
        self.progress = (0, 0);
        self.started = std::time::Instant::now();
        self.poll(cx);
        cx.notify();
    }

    /// Watches `paths` (items of the tree) until they leave the disk, then takes them out of the sizes; `into`: the folder of the
    /// tree they were dropped on, which gains them.
    fn watch(&mut self, paths: &[PathBuf], into: Option<u32>, cx: &mut Context<Self>) {
        let Some(t) = &self.tree else { return };
        for p in paths {
            let Some(id) = t.find(p).filter(|&id| id != 0) else { continue };
            match self.pending.iter_mut().find(|q| q.id == id) {
                // dragged out, then dropped on one of our own folders: that is where it goes
                Some(q) => {
                    if into.is_some() {
                        q.into = into;
                    }
                }
                None => self.pending.push(Pending { id, path: p.clone(), into, since: std::time::Instant::now() }),
            }
        }
        if self.pending.is_empty() || self.watching {
            return;
        }
        self.watching = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                let Ok(paths) = this.update(cx, |v, _| v.pending.iter().map(|q| q.path.clone()).collect::<Vec<_>>()) else { return };
                let gone: Vec<bool> = cx.background_spawn(async move { paths.iter().map(|p| std::fs::symlink_metadata(p).is_err()).collect() }).await;
                if !this.update(cx, |v, cx| v.settle(&gone, cx)).unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Takes out what `gone` says left the disk (in the order of `pending` when it was read); `false` once nothing is watched.
    fn settle(&mut self, gone: &[bool], cx: &mut Context<Self>) -> bool {
        let Some(t) = self.tree.clone() else {
            self.pending.clear();
            self.watching = false;
            return false;
        };
        let mut changed = false;
        let mut keep = Vec::new();
        for (i, q) in std::mem::take(&mut self.pending).into_iter().enumerate() {
            if gone.get(i).copied().unwrap_or(false) {
                self.edits.remove(&t, q.id, q.into);
                if self.selected == Some(q.id) {
                    self.selected = None;
                }
                if self.hover == Some(q.id) {
                    self.hover = None;
                }
                changed = true;
            } else if q.since.elapsed() < WATCH_FOR {
                keep.push(q);
            }
        }
        self.pending = keep;
        if changed {
            self.refresh_kids();
            cx.notify();
        }
        self.watching = !self.pending.is_empty();
        self.watching
    }

    fn delete(&mut self, id: u32, permanent: bool, cx: &mut Context<Self>) {
        let Some(t) = &self.tree else { return };
        if id == 0 {
            return;
        }
        let path = t.path(id);
        self.watch(std::slice::from_ref(&path), None, cx);
        cx.emit(DiskEvent::Delete(vec![path], permanent));
    }

    fn properties(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(t) = &self.tree {
            cx.emit(DiskEvent::Properties(t.path(id)));
        }
    }

    fn copy_path(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(t) = &self.tree {
            cx.write_to_clipboard(ClipboardItem::new_string(t.path(id).display().to_string()));
        }
    }

    /// The pointer moved with the left button down since a press on a row or tile: past a few pixels, the item is dragged out of
    /// the window (to File Explorer, another tab, or back onto one of this page's folders), as from a folder's list.
    fn drag_motion(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some((id, at)) = self.drag_from else { return };
        if ev.pressed_button != Some(MouseButton::Left) {
            self.drag_from = None;
            return;
        }
        let d = ev.position - at;
        if d.x.abs() + d.y.abs() <= px(8.) {
            return;
        }
        self.drag_from = None;
        let Some(t) = &self.tree else { return };
        if id == 0 {
            return;
        }
        let path = t.path(id);
        crate::ops::drag_paths_out(vec![path.clone()]);
        // a move takes it off this disk (or into another of its folders): it leaves the sizes once it has gone
        self.watch(&[path], None, cx);
    }

    /// Files dropped on the folder `id`: moved (or copied, across drives) there by the same engine as a drop on a folder's list.
    fn drop_on(&mut self, id: u32, paths: &gpui::ExternalPaths, cx: &mut Context<Self>) {
        let list = paths.paths().to_vec();
        if self.last_drop.as_ref().is_some_and(|(p, when)| *p == list && when.elapsed() < std::time::Duration::from_millis(400)) {
            return;
        }
        self.last_drop = Some((list.clone(), std::time::Instant::now()));
        let Some(t) = &self.tree else { return };
        let dest = t.path(id);
        // on itself, or on the folder it is already in: nothing to do
        if list.iter().all(|p| *p == dest || p.parent() == Some(dest.as_path())) {
            return;
        }
        crate::workspace::drop_files(paths, dest, cx);
        self.watch(&list, Some(id), cx);
    }

    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    /// Watches the walk: the counters 20 times a second (they are atomics: reading them costs nothing, and four updates a second
    /// looked stuck next to the copy cards, a Discord report), the finished tree when it arrives.
    fn poll(&mut self, cx: &mut Context<Self>) {
        self._poll = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                let Ok(done) = this.update(cx, |v, cx| {
                    let Some(scan) = &v.scan else { return true };
                    v.progress = scan.progress();
                    if let Some(t) = scan.take() {
                        v.cur = v.reopen.take().and_then(|p| t.find(&p)).unwrap_or(0);
                        v.tree = Some(Arc::new(t));
                        v.scan = None;
                        v.refresh_kids();
                        cx.notify();
                        return true;
                    }
                    cx.notify();
                    false
                }) else {
                    return;
                };
                if done {
                    return;
                }
            }
        }));
    }

    /// What the Duplicates tab searches: the tree, the folder shown, and its path.
    pub(crate) fn search_target(&self) -> Option<(Arc<DiskTree>, u32, PathBuf)> {
        let t = self.tree.as_ref()?;
        Some((t.clone(), self.cur, t.path(self.cur)))
    }

    fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if tab == Tab::Duplicates && self.dupes.is_none() {
            let me = cx.entity().downgrade();
            let view = cx.new(|_| crate::disk_dupes::DupesView::new(me));
            self._dupes_sub = Some(cx.subscribe(&view, |_, _, ev: &DiskEvent, cx| cx.emit(ev.clone())));
            self.dupes = Some(view);
        }
        self.tab = tab;
        cx.notify();
    }

    fn refresh_kids(&mut self) {
        self.cells = None;
        self.kids = self.tree.as_ref().map(|t| self.edits.children(t, self.cur, self.metric)).unwrap_or_default();
    }

    fn go(&mut self, id: u32, cx: &mut Context<Self>) {
        // a folder picked by hand: the way Back came up no longer leads anywhere
        self.ahead.clear();
        self.cur = id;
        self.selected = None;
        self.refresh_kids();
        cx.notify();
    }

    fn up(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.tree.as_ref().and_then(|t| t.parent(self.cur)) {
            let from = self.cur;
            self.go(p, cx);
            self.select(Some(from), cx);
        }
    }

    /// The mouse's Back button: up one folder, as the Up button (issue 1495: it did nothing here, while it goes back in a folder view).
    fn back(&mut self, cx: &mut Context<Self>) {
        let from = self.cur;
        let mut ahead = std::mem::take(&mut self.ahead);
        self.up(cx);
        if self.cur != from {
            ahead.push(from);
        }
        self.ahead = ahead;
    }

    /// The mouse's Forward button: down again into the folder Back came up from.
    fn forward(&mut self, cx: &mut Context<Self>) {
        let Some(&next) = self.ahead.last() else { return };
        if self.tree.as_ref().and_then(|t| t.parent(next)) != Some(self.cur) {
            self.ahead.clear();
            return;
        }
        let mut ahead = std::mem::take(&mut self.ahead);
        ahead.pop();
        self.go(next, cx);
        self.ahead = ahead;
    }

    fn set_metric(&mut self, m: Metric, cx: &mut Context<Self>) {
        if self.metric != m {
            self.metric = m;
            self.refresh_kids();
            cx.notify();
        }
    }

    /// Click on a row or rectangle: folders open, files get selected; a double click on a
    /// file opens it.
    fn activate(&mut self, id: u32, clicks: usize, cx: &mut Context<Self>) {
        let Some(t) = &self.tree else { return };
        if t.is_dir(id) {
            self.go(id, cx);
        } else if clicks >= 2 {
            crate::folder_view::open_in_background(t.path(id), cx);
        } else {
            self.select(Some(id), cx);
        }
    }

    fn show_in_folder(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(t) = &self.tree {
            cx.emit(DiskEvent::ShowInFolder(t.path(id)));
        }
    }

    /// A folder of the analysis in a tab of its own: from its menu, or a middle click on its row or rectangle. A file has no tab to
    /// open; its folder is what "show in folder" is for.
    fn open_in_new_tab(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(t) = &self.tree
            && t.is_dir(id)
        {
            cx.emit(DiskEvent::OpenInNewTab(t.path(id)));
        }
    }

    fn context_menu(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = &self.tree else { return };
        let is_dir = t.is_dir(id);
        self.select(Some(id), cx);
        let me = cx.entity().downgrade();
        let mut items = Vec::new();
        {
            let me = me.clone();
            let label = if is_dir { t!("Go to this folder") } else { t!("Open") };
            items.push(Item::action(label, MenuIcon::Lucide(if is_dir { L::FolderOpen } else { L::SquareArrowOutUpRight }), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.activate(id, 2, cx));
            }));
        }
        if is_dir {
            let me = me.clone();
            items.push(Item::action(t!("Open in new tab"), MenuIcon::Lucide(L::SquarePlus), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.open_in_new_tab(id, cx));
            }));
        }
        {
            let me = me.clone();
            items.push(Item::action(t!("Show in folder"), MenuIcon::Lucide(L::FolderSearch), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.show_in_folder(id, cx));
            }));
        }
        {
            let me = me.clone();
            items.push(Item::action(t!("Copy path"), MenuIcon::Lucide(L::Copy), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.copy_path(id, cx));
            }));
        }
        items.push(Item::Separator);
        {
            let me = me.clone();
            items.push(Item::action(t!("Delete"), MenuIcon::Lucide(L::Trash), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.delete(id, false, cx));
            }));
        }
        {
            let me = me.clone();
            items.push(Item::action(t!("Delete permanently"), MenuIcon::Lucide(L::TrashOff), move |_, cx| {
                let _ = me.update(cx, |v, cx| v.delete(id, true, cx));
            }));
        }
        items.push(Item::Separator);
        items.push(Item::action(t!("Properties"), MenuIcon::Lucide(L::Info), move |_, cx| {
            let _ = me.update(cx, |v, cx| v.properties(id, cx));
        }));
        fluent_menu::show(Menu { quick: Vec::new(), items }, window.mouse_position(), window, cx);
    }

    // ---------- treemap layout

    /// Rectangles for the current folder inside `w` x `h`.
    fn layout(&mut self, w: f32, h: f32) -> &[Cell] {
        let key = (self.cur, self.metric, w as i32, h as i32);
        if self.cells.as_ref().is_none_or(|(k, _)| *k != key) {
            let cells = self.tree.as_ref().map(|t| build_cells(t, &self.edits, self.metric, &self.kids, w, h)).unwrap_or_default();
            self.cells = Some((key, cells));
        }
        self.cells.as_ref().map(|(_, c)| c.as_slice()).unwrap_or(&[])
    }
}

fn build_cells(t: &DiskTree, e: &Edits, m: Metric, kids: &[u32], w: f32, h: f32) -> Vec<Cell> {
    let mut out = Vec::new();
    let weights: Vec<u64> = kids.iter().map(|&k| e.weight(t, k, m)).collect();
    let rects = squarify(&weights, Rect::new(0., 0., w, h));
    for (&id, r) in kids.iter().zip(rects) {
        if r.w < MIN_RECT || r.h < MIN_RECT {
            continue;
        }
        let r = r.inset(1.);
        out.push(Cell { id, rect: r, head: false, nested: false });
        if !t.is_dir(id) || r.w < NEST_MIN.0 || r.h < NEST_MIN.1 {
            continue;
        }
        // the folder's children inside it, below its name strip
        let inner = Rect::new(r.x + 3., r.y + HEAD_H, (r.w - 6.).max(0.), (r.h - HEAD_H - 3.).max(0.));
        let sub = e.children(t, id, m);
        let sw: Vec<u64> = sub.iter().map(|&k| e.weight(t, k, m)).collect();
        out.push(Cell { id, rect: Rect::new(r.x, r.y, r.w, HEAD_H), head: true, nested: false });
        for (&c, cr) in sub.iter().zip(squarify(&sw, inner)) {
            if cr.w >= MIN_RECT && cr.h >= MIN_RECT {
                out.push(Cell { id: c, rect: cr.inset(0.5), head: false, nested: true });
            }
        }
    }
    out
}

fn category_of(t: &DiskTree, id: u32) -> icons::Category {
    if t.is_dir(id) {
        return icons::Category::Folder;
    }
    let name = t.name(id);
    name.rsplit_once('.').map_or(icons::Category::Other, |(_, e)| icons::category_for_ext(&e.to_ascii_lowercase()))
}

fn count(n: u64) -> String {
    crate::bench_view::count(n)
}

impl Render for DiskUsageView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let Some(t) = self.tree.as_ref() else {
            return self.render_scanning(&p).into_any_element();
        };
        let metric = self.metric;
        let cur = self.cur;
        let total = self.edits.weight(t, cur, metric).max(1);

        // ---- header: up button, path, size, metric switch
        let mut crumbs = Vec::new();
        let mut c = cur;
        loop {
            crumbs.push(c);
            match t.parent(c) {
                Some(par) => c = par,
                None => break,
            }
        }
        crumbs.reverse();
        let root_name = {
            let n = rf_core::history::display_name(&self.root);
            if n.is_empty() { self.root.to_string_lossy().into_owned() } else { n }
        };
        let mut path_row = h_flex().gap_1().items_center().min_w_0().overflow_hidden();
        for (i, &c) in crumbs.iter().enumerate() {
            let label = if i == 0 { root_name.clone() } else { t.name(c).to_string() };
            let last = i + 1 == crumbs.len();
            if i > 0 {
                path_row = path_row.child(Icon::new(L::ChevronRight).size(px(12.)).text_color(p.text_tertiary));
            }
            path_row = path_row.child(
                div()
                    .id(("crumb", i))
                    .px_1p5()
                    .py_0p5()
                    .rounded(theme::RADIUS_SM)
                    .text_sm()
                    .whitespace_nowrap()
                    .when(last, |d| d.font_weight(FontWeight::SEMIBOLD).text_color(p.text))
                    .when(!last, |d| d.text_color(p.text_secondary).cursor_pointer().hover(|s| s.bg(p.hover)).on_click(cx.listener(move |v, _, _, cx| v.go(c, cx))))
                    .child(label),
            );
        }
        let can_up = t.parent(cur).is_some();
        let up_btn = div()
            .id("du-up")
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .when(can_up, |d| d.cursor_pointer().hover(|s| s.bg(p.hover)).on_click(cx.listener(|v, _, _, cx| v.up(cx))))
            .child(Icon::new(L::ArrowUp).size(px(16.)).text_color(if can_up { p.text } else { p.text_tertiary }));
        let rescan_btn = div()
            .id("du-rescan")
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .cursor_pointer()
            .hover(|s| s.bg(p.hover))
            .on_click(cx.listener(|v, _, _, cx| v.rescan(cx)))
            .tooltip(|w, cx| gpui_kit::component::tooltip::Tooltip::new(t!("Scan again")).build(w, cx))
            .child(Icon::new(L::RefreshCw).size(px(15.)).text_color(p.text));
        let seg = |id: &'static str, label: &'static str, m: Metric| {
            let on = metric == m;
            div()
                .id(id)
                .px_2()
                .py_0p5()
                .rounded(theme::RADIUS_SM)
                .text_xs()
                .cursor_pointer()
                .when(on, |d| d.bg(p.selection).text_color(p.text))
                .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                .on_click(cx.listener(move |v, _, _, cx| v.set_metric(m, cx)))
                .child(label)
        };
        let tab = self.tab;
        let tab_seg = |id: &'static str, label: &'static str, which: Tab| {
            let on = tab == which;
            div()
                .id(id)
                .px_2()
                .py_0p5()
                .rounded(theme::RADIUS_SM)
                .text_xs()
                .cursor_pointer()
                .when(on, |d| d.bg(p.selection).text_color(p.text))
                .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                .on_click(cx.listener(move |v, _, _, cx| v.set_tab(which, cx)))
                .child(label)
        };
        let tabs = h_flex()
            .gap_0p5()
            .p_0p5()
            .rounded(theme::RADIUS_SM)
            .bg(p.pressed)
            .child(tab_seg("t-usage", t!("Usage"), Tab::Usage))
            .child(tab_seg("t-dupes", t!("Duplicates"), Tab::Duplicates));
        let summary = format!(
            "{} · {}",
            format::size(self.edits.weight(t, cur, metric)),
            format!("{} {}", count(self.edits.files(t, cur) as u64), t!("files"))
        );
        let header = h_flex()
            .px_3()
            .py_2()
            .gap_2()
            .items_center()
            .border_b_1()
            .border_color(p.divider)
            .child(tabs)
            .child(up_btn)
            .child(rescan_btn)
            .child(div().flex_1().min_w_0().child(path_row))
            .child(div().text_xs().text_color(p.text_secondary).whitespace_nowrap().child(summary))
            .when(tab == Tab::Usage, |d| d.child(
                h_flex()
                    .gap_0p5()
                    .p_0p5()
                    .rounded(theme::RADIUS_SM)
                    .bg(p.pressed)
                    .child(seg("m-logical", t!("Size"), Metric::Logical))
                    .child(seg("m-disk", t!("Size on disk"), Metric::OnDisk)),
            ));
        // the Duplicates tab: the same header (its path is the folder searched), the tab's own view below
        if tab == Tab::Duplicates
            && let Some(d) = self.dupes.clone()
        {
            return v_flex()
                .size_full()
                .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|v, _: &MouseDownEvent, _, cx| v.back(cx)))
                .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), cx.listener(|v, _: &MouseDownEvent, _, cx| v.forward(cx)))
                .child(header)
                .child(div().flex_1().min_h_0().child(d))
                .into_any_element();
        }

        let (drop_bg, drop_edge) = (p.selection, p.accent);
        // ---- list
        let mut list = v_flex().id("du-list").flex_1().min_h_0().overflow_y_scroll().p_1();
        for (i, &id) in self.kids.iter().take(LIST_MAX).enumerate() {
            let w = self.edits.weight(t, id, metric);
            let frac = w as f32 / total as f32;
            let cat = category_of(t, id);
            let is_dir = t.is_dir(id);
            let sel = self.selected == Some(id);
            let hov = self.hover == Some(id);
            list = list.child(
                h_flex()
                    .id(("du-row", i))
                    .relative()
                    .h(theme::ROW_H)
                    .px_2()
                    .gap_2()
                    .items_center()
                    .flex_shrink_0()
                    .rounded(theme::RADIUS_SM)
                    .text_sm()
                    .cursor_pointer()
                    .when(sel, |d| d.bg(p.selection).child(theme::selection_pill(&p)))
                    .when(!sel && hov, |d| d.bg(p.hover))
                    .on_hover(cx.listener(move |v, on: &bool, _, cx| {
                        let want = on.then_some(id);
                        if *on && v.hover != want || !*on && v.hover == Some(id) {
                            v.hover = want;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |v, ev: &ClickEvent, _, cx| v.activate(id, ev.click_count(), cx)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |v, ev: &MouseDownEvent, _, _| v.drag_from = Some((id, ev.position))))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |v, _, window, cx| v.context_menu(id, window, cx)))
                    .on_mouse_down(MouseButton::Middle, cx.listener(move |v, _, _, cx| v.open_in_new_tab(id, cx)))
                    // a folder's row takes files dropped on it: they move into that folder
                    .when(is_dir, |d| {
                        d.drag_over::<gpui::ExternalPaths>(move |s, _, _, _| s.bg(drop_bg))
                            .on_drop(cx.listener(move |v, paths: &gpui::ExternalPaths, _, cx| v.drop_on(id, paths, cx)))
                    })
                    .child(Icon::new(icons::icon_for(cat)).size(px(16.)).text_color(theme::kind_color(cat, p.dark)))
                    .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(t.name(id).to_string()))
                    .child(div().w(px(76.)).flex_shrink_0().text_right().text_color(p.text_secondary).child(format::size(w)))
                    .child(
                        div()
                            .w(px(64.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(div().h(px(4.)).flex_1().rounded_full().bg(p.pressed).child(div().h_full().rounded_full().bg(p.accent).w(relative(frac.clamp(0.0, 1.0)))))
                            .child(div().w(px(34.)).text_xs().text_right().text_color(p.text_tertiary).child(crate::i18n::pct(frac * 100.))),
                    )
                    .child(div().w(px(54.)).flex_shrink_0().text_xs().text_right().text_color(p.text_tertiary).when(is_dir, |d| d.child(count(self.edits.files(t, id) as u64)))),
            );
        }
        let hidden = self.kids.len().saturating_sub(LIST_MAX);
        if hidden > 0 {
            list = list.child(div().px_2().py_1().text_xs().text_color(p.text_tertiary).child(format!("+{} {}", count(hidden as u64), t!("more items"))));
        }
        if self.kids.is_empty() {
            list = list.child(div().p_4().text_sm().text_color(p.text_tertiary).child(t!("This folder is empty")));
        }

        // ---- treemap
        let (aw, ah) = (f32::from(self.area.width), f32::from(self.area.height));
        let hover = self.hover;
        let selected = self.selected;
        let dark = p.dark;
        let folder_bg = if dark { hsla(0., 0., 1., 0.07) } else { hsla(0., 0., 0., 0.06) };
        let folder_head = if dark { hsla(0., 0., 1., 0.12) } else { hsla(0., 0., 0., 0.10) };
        let cells: Vec<(u32, Rect, bool, bool)> = self.layout(aw, ah).iter().map(|c| (c.id, c.rect, c.head, c.nested)).collect();
        let t = self.tree.as_ref().expect("tree");
        let mut map = div().relative().size_full().overflow_hidden();
        // a folder's label is measured as it is drawn, to tell how much of "name  size  share" fits (issue 1217)
        let xs = px(f32::from(window.rem_size()) * 0.75);
        let style = window.text_style();
        let measure = |s: &str| f32::from(window.text_system().layout_line(s, xs, &[style.to_run(s.len())], None).width);
        for (i, &(id, r, head, nested)) in cells.iter().enumerate() {
            let is_dir = t.is_dir(id);
            let cat = category_of(t, id);
            let lit = hover == Some(id) || selected == Some(id);
            let base = if is_dir {
                if head { folder_head } else { folder_bg }
            } else {
                let mut c = theme::kind_color(cat, dark);
                c.a = if lit { 1.0 } else { 0.82 };
                c
            };
            let mut cell = div()
                .id(("du-cell", i))
                .absolute()
                .left(px(r.x))
                .top(px(r.y))
                .w(px(r.w))
                .h(px(r.h))
                .rounded(px(if r.w > 14. && r.h > 14. { 4. } else { 1.5 }))
                .overflow_hidden()
                .bg(base)
                // every tile has its 1 px border, clear when it shows none: one added only under the pointer moved the text by a pixel
                // (a Discord report)
                .when(!head, |d| {
                    d.border_1().border_color(if lit {
                        p.text_secondary
                    } else if is_dir && !nested {
                        p.border
                    } else {
                        gpui_kit::transparent_black()
                    })
                })
                .cursor_pointer()
                .on_hover(cx.listener(move |v, on: &bool, _, cx| {
                    let want = on.then_some(id);
                    if *on && v.hover != want || !*on && v.hover == Some(id) {
                        v.hover = want;
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |v, ev: &ClickEvent, _, cx| v.activate(id, ev.click_count(), cx)))
                .on_mouse_down(MouseButton::Left, cx.listener(move |v, ev: &MouseDownEvent, _, _| v.drag_from = Some((id, ev.position))))
                .on_mouse_down(MouseButton::Right, cx.listener(move |v, _, window, cx| v.context_menu(id, window, cx)))
                .on_mouse_down(MouseButton::Middle, cx.listener(move |v, _, _, cx| v.open_in_new_tab(id, cx)))
                // a folder's tile takes files dropped on it, from this page or from another window: they move into that folder
                .when(is_dir, |d| {
                    d.drag_over::<gpui::ExternalPaths>(move |s, _, _, _| s.bg(drop_bg).border_color(drop_edge))
                        .on_drop(cx.listener(move |v, paths: &gpui::ExternalPaths, _, cx| v.drop_on(id, paths, cx)))
                });
            // a folder's body sits behind its children: only its strip and the empty part take
            // clicks, which is the same folder either way
            let label_color = if is_dir { p.text } else { gpui::white() };
            let weight = self.edits.weight(t, id, metric);
            let share = t.parent(id).map(|up| self.edits.weight(t, up, metric)).and_then(|whole| share_text(weight, whole));
            // a folder shows its size and share after its name as far as they fit, the share first to go (issue 1217); the strip is
            // semibold, measured in the regular weight, hence the slack
            let fits = |room: f32| {
                let (name, size) = (measure(t.name(id)), measure(&format::size(weight)));
                label_parts(name + 4., size, share.as_deref().map_or(f32::INFINITY, measure), 6., room)
            };
            if head {
                let (_, with_share) = fits(r.w - 12.);
                cell = cell.px_1p5().flex().items_center().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(label_color).whitespace_nowrap().child(div().min_w_0().overflow_hidden().text_ellipsis().child(t.name(id).to_string()))
                    // (the size keeps its room: in a narrow column it was the part cut off, issue 1217)
                    .child(div().flex_shrink_0().ml_1p5().child(format::size(weight)))
                    .when_some(share.clone().filter(|_| with_share), |d, s| d.child(div().flex_shrink_0().ml_1p5().opacity(0.7).child(s)));
            } else if !is_dir && r.w > 44. && r.h > 20. {
                // the size first and the name under it when there is room: a small tile showed a cut name and no size (issue 1217)
                let two = r.h > 36.;
                cell = cell
                    .p_1()
                    .text_xs()
                    .text_color(label_color)
                    .child(div().overflow_hidden().whitespace_nowrap().child(format::size(self.edits.weight(t, id, metric))))
                    .when(two, |d| d.child(div().overflow_hidden().text_ellipsis().whitespace_nowrap().opacity(0.85).child(t.name(id).to_string())));
            } else if is_dir && !head && !cells.iter().any(|&(i2, _, h2, _)| h2 && i2 == id) && r.w > 44. && r.h > 20. {
                // a folder without room for its children (or one inside another folder): its name, and its size and share when they fit
                // (issue 1217: a 40 px high folder read just "z")
                let (with_size, with_share) = fits(r.w - 10.);
                cell = cell
                    .p_1()
                    .flex()
                    .items_start()
                    .text_xs()
                    .text_color(label_color)
                    .whitespace_nowrap()
                    .child(div().min_w_0().overflow_hidden().text_ellipsis().child(t.name(id).to_string()))
                    .when(with_size, |d| d.child(div().flex_shrink_0().ml_1p5().child(format::size(weight))))
                    .when_some(share.clone().filter(|_| with_share), |d, s| d.child(div().flex_shrink_0().ml_1p5().opacity(0.7).child(s)));
            }
            // every tile tells its name, size and share of its folder under the pointer, however small it is (issue 1217)
            let tip = match share {
                Some(share) => format!("{}\n{}  ·  {share}", t.name(id), format::size(weight)),
                None => format!("{}\n{}", t.name(id), format::size(weight)),
            };
            cell = cell.tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(w, cx));
            map = map.child(cell);
        }
        let this = cx.entity();
        let probe = canvas(
            move |bounds, window, cx| {
                let changed = this.update(cx, |v, cx| {
                    let ch = v.area != bounds.size;
                    if ch {
                        v.area = bounds.size;
                        cx.notify();
                    }
                    ch
                });
                if changed {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        // ---- footer: what is under the pointer
        let focus = hover.or(selected).unwrap_or(cur);
        let foot = {
            let path = t.path(focus);
            let mut s = format!("{}  ·  {}", path.to_string_lossy(), format::size(self.edits.weight(t, focus, metric)));
            if t.is_dir(focus) {
                s.push_str(&format!("  ·  {}", format!("{} {}", count(self.edits.files(t, focus) as u64), t!("files"))));
            }
            if t.skipped() > 0 && focus == 0 {
                s.push_str(&format!("  ·  {} {}", t.skipped(), t!("folders could not be read")));
            }
            s
        };

        v_flex()
            .size_full()
            .track_focus(&self.focus)
            // the page takes the keyboard when clicked: Delete, Alt+Enter and Ctrl+Shift+C act on its selected item
            .on_mouse_down(MouseButton::Left, cx.listener(|v, _: &MouseDownEvent, window, cx| window.focus(&v.focus, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|v, _: &MouseUpEvent, _, _| v.drag_from = None))
            .on_mouse_move(cx.listener(|v, ev: &MouseMoveEvent, _, cx| v.drag_motion(ev, cx)))
            .on_action(cx.listener(|v, _: &crate::actions::DeleteItems, _, cx| {
                if let Some(id) = v.selected {
                    v.delete(id, false, cx);
                }
            }))
            .on_action(cx.listener(|v, _: &crate::actions::DeletePermanently, _, cx| {
                if let Some(id) = v.selected {
                    v.delete(id, true, cx);
                }
            }))
            .on_action(cx.listener(|v, _: &crate::actions::Properties, _, cx| {
                let id = v.selected.unwrap_or(v.cur);
                v.properties(id, cx);
            }))
            .on_action(cx.listener(|v, _: &crate::actions::CopyPath, _, cx| {
                let id = v.selected.unwrap_or(v.cur);
                v.copy_path(id, cx);
            }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|v, _: &MouseDownEvent, _, cx| v.back(cx)))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), cx.listener(|v, _: &MouseDownEvent, _, cx| v.forward(cx)))
            .child(header)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(v_flex().w(px(430.)).flex_shrink_0().h_full().border_r_1().border_color(p.divider).child(list))
                    .child(div().relative().flex_1().min_w_0().h_full().p_2().child(div().relative().size_full().child(probe).child(map))),
            )
            .child(
                div()
                    .px_3()
                    .py_1p5()
                    .border_t_1()
                    .border_color(p.divider)
                    .text_xs()
                    .text_color(p.text_secondary)
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(foot),
            )
            .into_any_element()
    }
}

impl DiskUsageView {
    fn render_scanning(&self, p: &Palette) -> impl IntoElement {
        let (entries, bytes) = self.progress;
        let secs = self.started.elapsed().as_secs();
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Icon::new(L::ChartPie).size(px(40.)).text_color(p.accent))
            .child(div().text_color(p.text).child(t!("Working out disk usage…")))
            .child(div().text_sm().text_color(p.text_secondary).child(format!("{} {} · {} · {} s", count(entries), t!("items"), format::size(bytes), secs)))
            .child(div().text_xs().text_color(p.text_tertiary).child(t!("Closing the tab stops the scan")))
    }
}

/// Which of a folder label's size and share fit in `room` px after its name (widths in px, `gap` before each): the size when the
/// name and it fit, the share only when all three do; a label too short for the size keeps just the name (issue 1217). Pure.
fn label_parts(name: f32, size: f32, share: f32, gap: f32, room: f32) -> (bool, bool) {
    let with_size = name + gap + size;
    let size_fits = with_size <= room;
    (size_fits, size_fits && with_size + gap + share <= room)
}

/// The share `part` has of `whole`, for a tile's tooltip: whole percents written as the list beside writes them (`i18n::pct`), and
/// "<1%" for a sliver that would read 0%.
fn share_text(part: u64, whole: u64) -> Option<String> {
    if whole == 0 {
        return None;
    }
    let pct = part as f64 * 100.0 / whole as f64;
    Some(if part > 0 && pct < 1.0 { format!("<{}", crate::i18n::pct(1.0)) } else { crate::i18n::pct(pct.round() as f32) })
}

#[cfg(test)]
mod share_tests {
    #[test]
    fn a_tile_share_is_in_whole_percents_and_a_sliver_is_not_zero() {
        use super::share_text;
        use crate::i18n::pct;
        assert_eq!(share_text(9, 100), Some(pct(9.0)));
        assert_eq!(share_text(1, 1000), Some(format!("<{}", pct(1.0))));
        assert_eq!(share_text(0, 1000), Some(pct(0.0)));
        assert_eq!(share_text(5, 5), Some(pct(100.0)));
        assert_eq!(share_text(994, 1000), Some(pct(99.0)), "rounded, not cut");
        assert_eq!(share_text(5, 0), None);
    }

    #[test]
    fn a_folder_label_drops_the_share_then_the_size_and_keeps_the_name() {
        use super::label_parts;
        // name 20, size 40, share 20, gaps 6: name+size needs 66, all three 92
        assert_eq!(label_parts(20., 40., 20., 6., 200.), (true, true));
        assert_eq!(label_parts(20., 40., 20., 6., 92.), (true, true), "exactly enough");
        assert_eq!(label_parts(20., 40., 20., 6., 91.), (true, false));
        assert_eq!(label_parts(20., 40., 20., 6., 66.), (true, false));
        assert_eq!(label_parts(20., 40., 20., 6., 65.), (false, false), "too short for both keeps the name");
        assert_eq!(label_parts(20., 40., f32::INFINITY, 6., 1000.), (true, false), "no share to show");
    }
}

#[cfg(test)]
mod edit_tests {
    use super::Edits;
    use rf_win::diskusage::{DiskTree, Metric, Progress};
    use std::sync::atomic::AtomicBool;

    /// root/a/x (10 bytes), root/a/y (20), root/b/ (empty), root/z (5)
    fn tree() -> (std::path::PathBuf, DiskTree) {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("bunker-du-edits-{stamp:x}"));
        std::fs::create_dir_all(root.join("a")).unwrap();
        std::fs::create_dir_all(root.join("b")).unwrap();
        std::fs::write(root.join("a").join("x"), [0u8; 10]).unwrap();
        std::fs::write(root.join("a").join("y"), [0u8; 20]).unwrap();
        std::fs::write(root.join("z"), [0u8; 5]).unwrap();
        let t = DiskTree::build(&root, &AtomicBool::new(false), &Progress::default());
        (root, t)
    }

    #[test]
    fn a_deleted_file_leaves_its_folders_sizes_and_the_lists() {
        let (root, t) = tree();
        let (a, y) = (t.find(&root.join("a")).unwrap(), t.find(&root.join("a").join("y")).unwrap());
        let mut e = Edits::default();
        assert_eq!(e.weight(&t, 0, Metric::Logical), 35);
        e.remove(&t, y, None);
        assert_eq!(e.weight(&t, a, Metric::Logical), 10);
        assert_eq!(e.weight(&t, 0, Metric::Logical), 15);
        assert_eq!(e.files(&t, 0), 2);
        assert!(!e.children(&t, a, Metric::Logical).contains(&y));
        // removed twice (a second notice): counted once
        e.remove(&t, y, None);
        assert_eq!(e.weight(&t, 0, Metric::Logical), 15);
        // the root itself is never taken out
        e.remove(&t, 0, None);
        assert_eq!(e.weight(&t, 0, Metric::Logical), 15);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_file_moved_into_another_folder_of_the_tree_changes_folders_not_the_total() {
        let (root, t) = tree();
        let (a, b, y) = (t.find(&root.join("a")).unwrap(), t.find(&root.join("b")).unwrap(), t.find(&root.join("a").join("y")).unwrap());
        let mut e = Edits::default();
        e.remove(&t, y, Some(b));
        assert_eq!(e.weight(&t, a, Metric::Logical), 10);
        assert_eq!(e.weight(&t, b, Metric::Logical), 20);
        assert_eq!(e.weight(&t, 0, Metric::Logical), 35);
        assert_eq!(e.files(&t, b), 1);
        // the list is sorted again by the new sizes: b (20) now before a (10)
        let kids = e.children(&t, 0, Metric::Logical);
        assert!(kids.iter().position(|&k| k == b) < kids.iter().position(|&k| k == a));
        let _ = std::fs::remove_dir_all(root);
    }
}
