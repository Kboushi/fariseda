//! Application state and logic for FarisEDA (egui/eframe front-end).

use std::path::PathBuf;

use eframe::egui::{self, Context, Rect, ViewportCommand};
use fariseda_core::connectivity;
use fariseda_core::drc::{self, Issue};
use fariseda_core::examples;
use fariseda_core::geometry;
use fariseda_core::gerber;
use fariseda_core::library::get_def;
use fariseda_core::model::{new_id, r4, Board, Net, COPPER_LAYERS};
use fariseda_core::project::{load_project, save_project};
use serde::{Deserialize, Serialize};

use crate::i18n::{self, Lang};
use crate::theme::{self, Palette, ThemeMode};

pub type Pt = (f64, f64);

// ---------------------------------------------------------------- tools / selection

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Route,
    Via,
    Net,
    Measure,
    OutlineRect,
    OutlinePoly,
    Place,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Select,
        Tool::Route,
        Tool::Via,
        Tool::Net,
        Tool::Measure,
        Tool::OutlineRect,
        Tool::OutlinePoly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::Route => "Route",
            Tool::Via => "Via",
            Tool::Net => "Net",
            Tool::Measure => "Measure",
            Tool::OutlineRect => "Rect",
            Tool::OutlinePoly => "Poly",
            Tool::Place => "Place",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Tool::Select => "1",
            Tool::Route => "2",
            Tool::Via => "3",
            Tool::Net => "4",
            Tool::Measure => "5",
            Tool::OutlineRect => "6",
            Tool::OutlinePoly => "7",
            Tool::Place => "",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tool::Select => "Select: click or drag a box · drag to move · R rotate · F flip · Del delete · X switch layer · G snap",
            Tool::Route => "Route: click a net pad or start point · click to place · X switch layer + via · Enter/right-click finish · Esc cancel",
            Tool::Via => "Via: click to place a via on the active net · Esc cancel",
            Tool::Net => "Assign net: click pads to add / remove them from the active net",
            Tool::Measure => "Measure: click two points · Esc to clear",
            Tool::OutlineRect => "Board outline: drag to draw a rectangular outline",
            Tool::OutlinePoly => "Board outline: click to add vertices · double-click / Enter to close · Esc cancel",
            Tool::Place => "Place: click to place · R rotate · F flip side · Esc cancel",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Sel {
    Fp(String),
    Track(String),
    Via(String),
    Vertex(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Mm,
    Mil,
}

impl Unit {
    pub fn as_str(&self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Mil => "mil",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RightTab {
    Properties,
    Nets,
    Drc,
}

// ---------------------------------------------------------------- canvas state

pub enum DragOp {
    Move {
        start: Pt,
        snapshot: Board,
        moved: bool,
    },
    Band {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        shift: bool,
    },
}

pub struct RouteState {
    pub net: String,
    pub layer: String,
    pub anchor: Pt,
    pub created: Vec<String>,
}

pub struct CanvasState {
    pub zoom: f64,
    pub cx: f64,
    pub cy: f64,
    pub cursor: Pt,
    pub rect: Rect,
    pub needs_fit: bool,
    pub panning: bool,
    pub drag: Option<DragOp>,
    pub route: Option<RouteState>,
    pub rect_start: Option<Pt>,
    pub poly_pts: Vec<Pt>,
    pub place_rot: i32,
    pub place_side: String,
    pub measure: Option<(Pt, Option<Pt>)>,
    pub last_click_pos: Option<egui::Pos2>,
}

impl Default for CanvasState {
    fn default() -> Self {
        CanvasState {
            zoom: 14.0,
            cx: 0.0,
            cy: 0.0,
            cursor: (0.0, 0.0),
            rect: Rect::NOTHING,
            needs_fit: true,
            panning: false,
            drag: None,
            route: None,
            rect_start: None,
            poly_pts: Vec::new(),
            place_rot: 0,
            place_side: "top".to_string(),
            measure: None,
            last_click_pos: None,
        }
    }
}

impl CanvasState {
    pub fn reset_tool_state(&mut self) {
        self.drag = None;
        self.route = None;
        self.rect_start = None;
        self.poly_pts.clear();
        self.measure = None;
        self.last_click_pos = None;
    }
}

// ---------------------------------------------------------------- dialogs

pub struct NewBoardDialog {
    pub name: String,
    pub w: f64,
    pub h: f64,
}

pub struct SetupDialog {
    pub name: String,
    pub w: f64,
    pub h: f64,
    pub rect_outline: bool,
    pub vertex_count: usize,
    pub min_width: f64,
    pub min_clearance: f64,
    pub min_hole: f64,
    pub edge_clearance: f64,
}

pub struct ExportDialogState {
    pub layers: [bool; 8],
    pub path: String,
    pub error: Option<String>,
}

pub struct ExportResultState {
    pub path: PathBuf,
    pub entries: Vec<(String, usize, &'static str)>,
}

pub struct NetDialogState {
    pub rename_id: Option<String>,
    pub name: String,
    pub error: Option<String>,
}

#[derive(Clone)]
pub enum PendingAction {
    NewBoard,
    OpenDialog,
    OpenExample,
    Quit,
}

pub struct ConfirmState {
    pub action: PendingAction,
    pub error: Option<String>,
}

// ---------------------------------------------------------------- settings

fn default_language() -> String {
    "system".to_string()
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub theme: String,
    pub snap_enabled: bool,
    pub grid_mm: f64,
    pub unit: String,
    pub show_ratsnest: bool,
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "system".to_string(),
            snap_enabled: true,
            grid_mm: 0.5,
            unit: "mm".to_string(),
            show_ratsnest: true,
            language: default_language(),
        }
    }
}

pub fn settings_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("FARISEDA_SETTINGS_PATH") {
        if !p.is_empty() {
            return Some(PathBuf::from(p));
        }
    }
    let home = std::env::var("HOME").ok()?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("FarisEDA")
            .join("settings.json"),
    )
}

impl Settings {
    fn load() -> Settings {
        let Some(path) = settings_path() else {
            return Settings::default();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return Settings::default();
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    fn save(&self) {
        let Some(path) = settings_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}

// ---------------------------------------------------------------- App

pub struct App {
    pub board: Board,
    pub current_file: Option<PathBuf>,
    pub dirty: bool,
    pub undo_stack: Vec<Board>,
    pub redo_stack: Vec<Board>,
    pub selection: Vec<Sel>,
    pub tool: Tool,
    pub pending_def: Option<String>,
    pub current_layer: String,
    pub active_net: Option<String>,
    pub layer_visible: [bool; 4],
    pub grid_mm: f64,
    pub snap_enabled: bool,
    pub unit: Unit,
    pub track_width: f64,
    pub via_diameter: f64,
    pub via_drill: f64,
    pub show_ratsnest: bool,
    pub ratsnest_cache: Option<Vec<(String, Pt, Pt)>>,
    pub drc_issues: Option<Vec<Issue>>,
    pub drc_stale: bool,
    pub now: f64,
    pub status_msg: String,
    pub status_until: f64,
    pub canvas: CanvasState,
    pub right_tab: RightTab,
    pub theme_mode: ThemeMode,
    pub lang: Lang,
    pub lang_pref: String,
    pub dark: bool,
    pub system_dark: bool,
    pub last_applied_theme: Option<bool>,
    pub last_title: String,
    pub lib_category: usize,
    pub lib_selected: Option<String>,

    pub new_dialog: Option<NewBoardDialog>,
    pub setup_dialog: Option<SetupDialog>,
    pub export_dialog: Option<ExportDialogState>,
    pub export_result: Option<ExportResultState>,
    pub net_dialog: Option<NetDialogState>,
    pub confirm_dialog: Option<ConfirmState>,
    pub confirm_net_delete: Option<String>,
    pub error_dialog: Option<(String, String)>,
    pub show_shortcuts: bool,
    pub show_about: bool,
    pub allow_close: bool,
    pub shot_stage: u8,
}

impl App {
    pub fn new(initial_path: Option<PathBuf>) -> Self {
        let settings = Settings::load();
        let system_dark = theme::system_dark();
        let theme_mode = ThemeMode::from_str(&settings.theme);
        let lang_pref = settings.language.clone();
        let lang = Lang::resolve(&lang_pref);
        let app = App {
            board: examples::led_blinker(),
            current_file: None,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selection: Vec::new(),
            tool: Tool::Select,
            pending_def: None,
            current_layer: "F.Cu".to_string(),
            active_net: None,
            layer_visible: [true; 4],
            grid_mm: settings.grid_mm,
            snap_enabled: settings.snap_enabled,
            unit: if settings.unit == "mil" {
                Unit::Mil
            } else {
                Unit::Mm
            },
            track_width: 0.25,
            via_diameter: 0.6,
            via_drill: 0.3,
            show_ratsnest: settings.show_ratsnest,
            ratsnest_cache: None,
            drc_issues: None,
            drc_stale: false,
            now: 0.0,
            status_msg: String::new(),
            status_until: 0.0,
            canvas: CanvasState::default(),
            right_tab: RightTab::Properties,
            theme_mode,
            lang,
            lang_pref,
            dark: matches!(theme_mode, ThemeMode::Dark)
                || (matches!(theme_mode, ThemeMode::System) && system_dark),
            system_dark,
            last_applied_theme: None,
            last_title: String::new(),
            lib_category: 0,
            lib_selected: None,
            new_dialog: None,
            setup_dialog: None,
            export_dialog: None,
            export_result: None,
            net_dialog: None,
            confirm_dialog: None,
            confirm_net_delete: None,
            error_dialog: None,
            show_shortcuts: false,
            show_about: false,
            allow_close: false,
            shot_stage: 0,
        };
        let mut app = app;
        if let Some(path) = initial_path {
            app.open_path(&path);
        }
        app
    }

    pub fn pal(&self) -> Palette {
        if self.dark {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    // ------------------------------------------------------------ settings

    pub fn save_settings(&self) {
        let settings = Settings {
            theme: self.theme_mode.as_str().to_string(),
            snap_enabled: self.snap_enabled,
            grid_mm: self.grid_mm,
            unit: self.unit.as_str().to_string(),
            show_ratsnest: self.show_ratsnest,
            language: self.lang_pref.clone(),
        };
        settings.save();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.save_settings();
    }

    // ------------------------------------------------------------ status / title

    pub fn set_status(&mut self, text: impl Into<String>) {
        self.set_status_for(text, 5.0);
    }

    pub fn set_status_for(&mut self, text: impl Into<String>, secs: f64) {
        self.status_msg = text.into();
        self.status_until = self.now + secs;
    }

    pub fn hint_text(&self) -> String {
        if self.now < self.status_until && !self.status_msg.is_empty() {
            self.status_msg.clone()
        } else {
            i18n::tool_hint(self.lang, self.tool)
        }
    }

    pub fn update_title(&mut self, ctx: &Context) {
        let mut base = format!("FarisEDA — {}", self.board.name);
        if let Some(f) = &self.current_file {
            if let Some(name) = f.file_name() {
                base.push_str("  ·  ");
                base.push_str(&name.to_string_lossy());
            }
        }
        if self.dirty {
            base = format!("• {base}");
        }
        if base != self.last_title {
            self.last_title = base.clone();
            ctx.send_viewport_cmd(ViewportCommand::Title(base));
        }
    }

    // ------------------------------------------------------------ state helpers

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        if self.drc_issues.is_some() {
            self.drc_stale = true;
        }
    }

    pub fn invalidate_connectivity(&mut self) {
        self.ratsnest_cache = None;
    }

    pub fn ratsnest(&mut self) -> &Vec<(String, Pt, Pt)> {
        if self.ratsnest_cache.is_none() {
            let conn = connectivity::analyze(&self.board);
            self.ratsnest_cache = Some(connectivity::ratsnest(&self.board, &conn));
        }
        self.ratsnest_cache.as_ref().unwrap()
    }

    pub fn restore_state(&mut self, state: Board, keep_selection: bool) {
        self.board = state;
        if !keep_selection {
            let board = &self.board;
            self.selection.retain(|s| match s {
                Sel::Fp(id) => board.footprint(id).is_some(),
                Sel::Track(id) => board.track(id).is_some(),
                Sel::Via(id) => board.via(id).is_some(),
                Sel::Vertex(i) => *i < board.outline.len(),
            });
        }
        if let Some(nid) = &self.active_net {
            if self.board.net(Some(nid)).is_none() {
                self.active_net = None;
            }
        }
        self.invalidate_connectivity();
    }

    pub fn push_undo(&mut self, snapshot: Board) {
        self.undo_stack.push(snapshot);
        if self.undo_stack.len() > 200 {
            let extra = self.undo_stack.len() - 200;
            self.undo_stack.drain(0..extra);
        }
        self.redo_stack.clear();
        self.mark_dirty();
    }

    pub fn apply_edit(&mut self, f: impl FnOnce(&mut Board)) {
        let snapshot = self.board.clone();
        f(&mut self.board);
        self.push_undo(snapshot);
        self.invalidate_connectivity();
    }

    pub fn undo(&mut self) {
        let Some(state) = self.undo_stack.pop() else {
            return;
        };
        let cur = self.board.clone();
        self.redo_stack.push(cur);
        self.restore_state(state, false);
        self.canvas.reset_tool_state();
        self.mark_dirty();
    }

    pub fn redo(&mut self) {
        let Some(state) = self.redo_stack.pop() else {
            return;
        };
        let cur = self.board.clone();
        self.undo_stack.push(cur);
        self.restore_state(state, false);
        self.canvas.reset_tool_state();
        self.mark_dirty();
    }

    // ------------------------------------------------------------ selection / layers / nets

    pub fn set_selection(&mut self, items: Vec<Sel>) {
        self.selection = items;
    }

    pub fn select_all(&mut self) {
        let mut sel: Vec<Sel> = Vec::new();
        for fp in &self.board.footprints {
            sel.push(Sel::Fp(fp.id.clone()));
        }
        for t in &self.board.tracks {
            sel.push(Sel::Track(t.id.clone()));
        }
        for v in &self.board.vias {
            sel.push(Sel::Via(v.id.clone()));
        }
        self.set_selection(sel);
    }

    pub fn set_current_layer(&mut self, layer: &str) {
        if COPPER_LAYERS.contains(&layer) {
            self.current_layer = layer.to_string();
        }
    }

    pub fn set_active_net(&mut self, net_id: Option<String>) {
        let net_id = match net_id {
            Some(id) if self.board.net(Some(&id)).is_some() => Some(id),
            Some(_) => None,
            None => None,
        };
        self.active_net = net_id;
    }

    // ------------------------------------------------------------ tools

    pub fn activate_tool(&mut self, tool: Tool) {
        self.tool = tool;
        if tool != Tool::Place {
            self.pending_def = None;
            self.lib_selected = None;
        }
        self.canvas.drag = None;
        self.canvas.route = None;
        self.canvas.rect_start = None;
        self.canvas.poly_pts.clear();
        if tool != Tool::Measure {
            self.canvas.measure = None;
        }
        self.status_until = 0.0;
        self.status_msg.clear();
    }

    pub fn start_place(&mut self, def_name: &str) {
        self.tool = Tool::Place;
        self.pending_def = Some(def_name.to_string());
        self.lib_selected = Some(def_name.to_string());
        self.canvas.place_rot = 0;
        self.canvas.place_side = "top".to_string();
        self.status_until = 0.0;
        self.status_msg.clear();
    }

    // ------------------------------------------------------------ editing ops

    pub fn selection_centroid(&self) -> Pt {
        let mut xs: Vec<f64> = Vec::new();
        let mut ys: Vec<f64> = Vec::new();
        for s in &self.selection {
            match s {
                Sel::Fp(id) => {
                    if let Some(fp) = self.board.footprint(id) {
                        xs.push(fp.x);
                        ys.push(fp.y);
                    }
                }
                Sel::Track(id) => {
                    if let Some(t) = self.board.track(id) {
                        xs.push(t.x1);
                        xs.push(t.x2);
                        ys.push(t.y1);
                        ys.push(t.y2);
                    }
                }
                Sel::Via(id) => {
                    if let Some(v) = self.board.via(id) {
                        xs.push(v.x);
                        ys.push(v.y);
                    }
                }
                Sel::Vertex(i) => {
                    if let Some(p) = self.board.outline.get(*i) {
                        xs.push(p[0]);
                        ys.push(p[1]);
                    }
                }
            }
        }
        if xs.is_empty() {
            return (0.0, 0.0);
        }
        let n = xs.len() as f64;
        (
            xs.iter().sum::<f64>() / n,
            ys.iter().sum::<f64>() / n,
        )
    }

    pub fn flip_selection(&mut self) {
        let fp_ids: Vec<String> = self
            .selection
            .iter()
            .filter_map(|s| match s {
                Sel::Fp(id) if self.board.footprint(id).is_some() => Some(id.clone()),
                _ => None,
            })
            .collect();
        if fp_ids.is_empty() {
            return;
        }
        self.apply_edit(|b| {
            for id in &fp_ids {
                if let Some(fp) = b.footprint_mut(id) {
                    fp.side = if fp.side == "top" {
                        "bottom".to_string()
                    } else {
                        "top".to_string()
                    };
                    fp.rotation = (-fp.rotation).rem_euclid(360);
                }
            }
        });
    }

    pub fn nudge_selection(&mut self, dx: f64, dy: f64) {
        if self.selection.is_empty() {
            return;
        }
        let snapshot = self.board.clone();
        let sel = self.selection.clone();
        self.apply_edit(|b| {
            for s in &sel {
                match s {
                    Sel::Fp(id) => {
                        if let Some(fp) = b.footprint_mut(id) {
                            fp.x = r4(fp.x + dx);
                            fp.y = r4(fp.y + dy);
                        }
                    }
                    Sel::Track(id) => {
                        if let Some(t) = b.track_mut(id) {
                            t.x1 = r4(t.x1 + dx);
                            t.y1 = r4(t.y1 + dy);
                            t.x2 = r4(t.x2 + dx);
                            t.y2 = r4(t.y2 + dy);
                        }
                    }
                    Sel::Via(id) => {
                        if let Some(v) = b.via_mut(id) {
                            v.x = r4(v.x + dx);
                            v.y = r4(v.y + dy);
                        }
                    }
                    Sel::Vertex(i) => {
                        if let Some(p) = b.outline.get_mut(*i) {
                            p[0] = r4(p[0] + dx);
                            p[1] = r4(p[1] + dy);
                        }
                    }
                }
            }
        });
        self.drag_attached_tracks(&snapshot, dx, dy);
    }

    /// Stretch tracks attached to pads of moved footprints: a track endpoint sitting on a pad
    /// center in `snapshot` follows the pad by (dx, dy). Tracks selected alongside the footprint
    /// have already been moved as a whole and are left alone.
    pub fn drag_attached_tracks(&mut self, snapshot: &Board, dx: f64, dy: f64) {
        let mut pads: Vec<Pt> = Vec::new();
        for s in &self.selection {
            if let Sel::Fp(id) = s {
                if let Some(fp) = snapshot.footprint(id) {
                    if let Some(def) = get_def(&fp.def_name) {
                        for pad in &def.pads {
                            pads.push(geometry::pad_center(fp, pad));
                        }
                    }
                }
            }
        }
        if pads.is_empty() {
            return;
        }
        let on_pad = |x: f64, y: f64| {
            pads.iter()
                .any(|(px, py)| (x - px).abs() <= 1e-2 && (y - py).abs() <= 1e-2)
        };
        let selected = |id: &str| {
            self.selection
                .iter()
                .any(|s| matches!(s, Sel::Track(t) if t == id))
        };
        for t in &mut self.board.tracks {
            if selected(&t.id) {
                continue;
            }
            if on_pad(t.x1, t.y1) {
                t.x1 = r4(t.x1 + dx);
                t.y1 = r4(t.y1 + dy);
            }
            if on_pad(t.x2, t.y2) {
                t.x2 = r4(t.x2 + dx);
                t.y2 = r4(t.y2 + dy);
            }
        }
    }

    pub fn delete_selection(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        let vertex_items: Vec<usize> = self
            .selection
            .iter()
            .filter_map(|s| match s {
                Sel::Vertex(i) => Some(*i),
                _ => None,
            })
            .collect();
        if !vertex_items.is_empty() && self.board.outline.len() < vertex_items.len() + 3 {
            self.set_status(self.t("A board outline needs at least 3 vertices."));
            return;
        }
        let sel = self.selection.clone();
        let snapshot = self.board.clone();
        let mut removed = 0usize;
        let mut vlist = vertex_items.clone();
        vlist.sort_unstable();
        vlist.reverse();
        {
            let board = &mut self.board;
            for s in &sel {
                match s {
                    Sel::Fp(id) => {
                        if board.footprint(id).is_some() {
                            board.remove_footprint(id);
                            removed += 1;
                        }
                    }
                    Sel::Track(id) => {
                        if board.track(id).is_some() {
                            board.remove_track(id);
                            removed += 1;
                        }
                    }
                    Sel::Via(id) => {
                        if board.via(id).is_some() {
                            board.remove_via(id);
                            removed += 1;
                        }
                    }
                    Sel::Vertex(_) => {}
                }
            }
            for i in vlist {
                if i < board.outline.len() {
                    board.outline.remove(i);
                    removed += 1;
                }
            }
        }
        self.selection.clear();
        if removed > 0 {
            self.push_undo(snapshot);
            self.invalidate_connectivity();
            let key = if removed == 1 {
                "Deleted {} item"
            } else {
                "Deleted {} items"
            };
            self.set_status(self.tf(key, &[&removed.to_string()]));
        }
    }

    // ------------------------------------------------------------ DRC

    pub fn run_drc(&mut self) {
        let issues = drc::run_drc(&self.board);
        let (errors, warnings) = drc::summarize(&issues);
        self.drc_issues = Some(issues);
        self.drc_stale = false;
        self.right_tab = RightTab::Drc;
        self.set_status(
            self.tf(
                "DRC finished — {} errors, {} warnings",
                &[&errors.to_string(), &warnings.to_string()],
            ),
        );
    }

    pub fn select_issue(&mut self, idx: usize) {
        let Some(issues) = &self.drc_issues else { return };
        let Some(issue) = issues.get(idx).cloned() else { return };
        if !issue.items.is_empty() || issue.rule == "open" {
            self.center_on(issue.x, issue.y);
            if self.canvas.zoom < 12.0 {
                self.canvas.zoom = 14.0;
            }
        }
        let mut sel: Vec<Sel> = Vec::new();
        for (kind, id) in drc::issue_selection(&issue) {
            let s = match kind.as_str() {
                "fp" => Sel::Fp(id),
                "track" => Sel::Track(id),
                "via" => Sel::Via(id),
                _ => continue,
            };
            if !sel.contains(&s) {
                sel.push(s);
            }
        }
        if !sel.is_empty() {
            self.set_selection(sel);
        }
    }

    // ------------------------------------------------------------ nets

    pub fn new_net(&mut self) {
        let mut base = self.board.nets.len() + 1;
        let mut suggestion = format!("NET{base}");
        while self.board.net_by_name(&suggestion).is_some() {
            base += 1;
            suggestion = format!("NET{base}");
        }
        self.net_dialog = Some(NetDialogState {
            rename_id: None,
            name: suggestion,
            error: None,
        });
    }

    pub fn apply_net_dialog(&mut self, dlg: NetDialogState) -> bool {
        let name = dlg.name.trim().to_string();
        if name.is_empty() {
            self.net_dialog = Some(NetDialogState {
                error: Some(self.t("Net name cannot be empty.")),
                ..dlg
            });
            return false;
        }
        match &dlg.rename_id {
            None => {
                if self.board.net_by_name(&name).is_some() {
                    self.net_dialog = Some(NetDialogState {
                        error: Some(self.tf("A net named “{}” already exists.", &[&name])),
                        ..dlg
                    });
                    return false;
                }
                let state = self.board.clone();
                let net = Net {
                    id: new_id(),
                    name,
                    pads: Vec::new(),
                };
                let nid = net.id.clone();
                self.board.nets.push(net);
                self.push_undo(state);
                self.active_net = Some(nid);
                self.invalidate_connectivity();
                self.right_tab = RightTab::Nets;
                true
            }
            Some(rename_id) => {
                let Some(cur) = self.board.net(Some(rename_id)) else {
                    return true;
                };
                if cur.name == name {
                    return true;
                }
                if let Some(other) = self.board.net_by_name(&name) {
                    if other.id != *rename_id {
                        self.net_dialog = Some(NetDialogState {
                            error: Some(self.tf("A net named “{}” already exists.", &[&name])),
                            ..dlg
                        });
                        return false;
                    }
                }
                let rid = rename_id.clone();
                self.apply_edit(|b| {
                    if let Some(n) = b.nets.iter_mut().find(|n| n.id == rid) {
                        n.name = name;
                    }
                });
                true
            }
        }
    }

    pub fn delete_net(&mut self, nid: &str) {
        let Some(net) = self.board.net(Some(nid)) else {
            return;
        };
        let nid = net.id.clone();
        self.apply_edit(|b| {
            b.nets.retain(|n| n.id != nid);
            for t in &mut b.tracks {
                if t.net.as_deref() == Some(nid.as_str()) {
                    t.net = None;
                }
            }
            for v in &mut b.vias {
                if v.net.as_deref() == Some(nid.as_str()) {
                    v.net = None;
                }
            }
        });
        if self.active_net.as_deref() == Some(nid.as_str()) {
            self.active_net = None;
        }
    }

    // ------------------------------------------------------------ file ops

    pub fn any_dialog_open(&self) -> bool {
        self.new_dialog.is_some()
            || self.setup_dialog.is_some()
            || self.export_dialog.is_some()
            || self.export_result.is_some()
            || self.net_dialog.is_some()
            || self.confirm_dialog.is_some()
            || self.confirm_net_delete.is_some()
            || self.error_dialog.is_some()
            || self.show_shortcuts
            || self.show_about
    }

    pub fn request_action(&mut self, action: PendingAction) {
        if self.dirty {
            self.confirm_dialog = Some(ConfirmState {
                action,
                error: None,
            });
        } else {
            self.perform_action_placeholder(action);
        }
    }

    fn perform_action_placeholder(&mut self, action: PendingAction) {
        // Actions that do not need a context handle are performed directly; Quit and
        // file dialogs go through perform_action with a context from the UI layer.
        match action {
            PendingAction::NewBoard => {
                self.new_dialog = Some(NewBoardDialog {
                    name: self.t("Untitled"),
                    w: 50.0,
                    h: 30.0,
                });
            }
            PendingAction::OpenExample => {
                self.load_board(examples::led_blinker(), None);
            }
            PendingAction::OpenDialog => {
                self.open_file_dialog();
            }
            PendingAction::Quit => {
                self.allow_close = true;
            }
        }
    }

    pub fn perform_action(&mut self, ctx: &Context, action: PendingAction) {
        match action {
            PendingAction::Quit => {
                self.save_settings();
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            other => self.perform_action_placeholder(other),
        }
    }

    pub fn quit_action(&mut self, ctx: &Context) {
        if self.dirty {
            self.confirm_dialog = Some(ConfirmState {
                action: PendingAction::Quit,
                error: None,
            });
        } else {
            self.perform_action(ctx, PendingAction::Quit);
        }
    }

    pub fn load_board(&mut self, board: Board, path: Option<PathBuf>) {
        self.board = board;
        self.current_file = path;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.selection.clear();
        self.active_net = None;
        self.drc_issues = None;
        self.drc_stale = false;
        self.pending_def = None;
        self.lib_selected = None;
        self.invalidate_connectivity();
        self.canvas.reset_tool_state();
        self.activate_tool(Tool::Select);
        self.dirty = false;
        self.canvas.needs_fit = true;
    }

    pub fn open_file_dialog(&mut self) {
        let start = self
            .current_file
            .as_ref()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join("Desktop")))
            .unwrap_or_else(|| PathBuf::from("."));
        let title = self.t("Open Board");
        let project_filter = self.t("FarisEDA project");
        let all_filter = self.t("All files");
        let picked = rfd::FileDialog::new()
            .set_title(title)
            .set_directory(start)
            .add_filter(project_filter, &["fedproj"])
            .add_filter(all_filter, &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.open_path(&path);
        }
    }

    pub fn open_path(&mut self, path: &std::path::Path) -> bool {
        match load_project(path) {
            Ok(board) => {
                self.load_board(board, Some(path.to_path_buf()));
                true
            }
            Err(err) => {
                let name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.display().to_string());
                self.error_dialog = Some((
                    self.t("Open Board"),
                    self.tf("Could not open {}:\n{}", &[&name, &err.to_string()]),
                ));
                false
            }
        }
    }

    pub fn save(&mut self, ctx: &Context) -> bool {
        if self.current_file.is_none() {
            return self.save_as(ctx);
        }
        let Some(path) = self.current_file.clone() else {
            return false;
        };
        match save_project(&self.board, &path) {
            Ok(()) => {
                self.dirty = false;
                self.set_status(self.tf("Saved {}", &[&path.display().to_string()]));
                true
            }
            Err(err) => {
                self.error_dialog = Some((
                    self.t("Save"),
                    self.tf("Could not save:\n{}", &[&err.to_string()]),
                ));
                false
            }
        }
    }

    pub fn save_as(&mut self, _ctx: &Context) -> bool {
        let (start_dir, default_name) = match &self.current_file {
            Some(p) => (
                p.parent().map(|p| p.to_path_buf()).unwrap_or_default(),
                p.file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "board.fedproj".to_string()),
            ),
            None => {
                let stem = if self.board.name.trim().is_empty() {
                    "board".to_string()
                } else {
                    self.board.name.replace(' ', "_")
                };
                (
                    std::env::var("HOME")
                        .ok()
                        .map(|h| PathBuf::from(h).join("Desktop"))
                        .unwrap_or_default(),
                    format!("{stem}.fedproj"),
                )
            }
        };
        let title = self.t("Save Board As");
        let project_filter = self.t("FarisEDA project");
        let Some(path) = rfd::FileDialog::new()
            .set_title(title)
            .set_directory(start_dir)
            .set_file_name(default_name)
            .add_filter(project_filter, &["fedproj"])
            .save_file()
        else {
            return false;
        };
        let mut p = path;
        if p.extension().map(|e| e.to_ascii_lowercase() != "fedproj").unwrap_or(true) {
            p.set_extension("fedproj");
        }
        self.current_file = Some(p);
        self.save(_ctx)
    }

    pub fn open_export_dialog(&mut self) {
        let stem = gerber::safe_stem(&self.board.name);
        let dir = self
            .current_file
            .as_ref()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .or_else(|| std::env::var("HOME").ok().map(|h| PathBuf::from(h).join("Desktop")))
            .unwrap_or_default();
        let path = dir.join(format!("{stem}-gerbers.zip"));
        self.export_dialog = Some(ExportDialogState {
            layers: [true; 8],
            path: path.display().to_string(),
            error: None,
        });
    }

    pub fn run_export(&mut self) -> bool {
        let Some(mut dlg) = self.export_dialog.take() else {
            return false;
        };
        let keys: Vec<&str> = gerber::LAYER_EXPORTS
            .iter()
            .enumerate()
            .filter(|(i, _)| dlg.layers[*i])
            .map(|(_, (key, _, _))| *key)
            .collect();
        if keys.is_empty() {
            dlg.error = Some(self.t("Select at least one layer to export."));
            self.export_dialog = Some(dlg);
            return false;
        }
        let text = dlg.path.trim().to_string();
        if text.is_empty() {
            dlg.error = Some(self.t("Choose an output file."));
            self.export_dialog = Some(dlg);
            return false;
        }
        let mut path = PathBuf::from(text);
        if path.extension().map(|e| e.to_ascii_lowercase() != "zip").unwrap_or(true) {
            path.set_extension("zip");
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match gerber::export_gerber_zip(&self.board, &path, Some(&keys)) {
            Ok(entries) => {
                let entries = entries
                    .into_iter()
                    .map(|e| (e.name, e.size, e.desc))
                    .collect();
                self.export_result = Some(ExportResultState {
                    path: path.clone(),
                    entries,
                });
                self.set_status(self.tf("Exported Gerber package: {}", &[&path.display().to_string()]));
                true
            }
            Err(err) => {
                dlg.error = Some(self.tf("Export failed: {}", &[&err.to_string()]));
                self.export_dialog = Some(dlg);
                false
            }
        }
    }

    pub fn open_board_setup(&mut self) {
        let bbox = self.board.outline_bbox();
        let is_rect = self.board.outline_is_rect() && bbox.is_some();
        let (w, h) = match bbox {
            Some(b) => (b.2 - b.0, b.3 - b.1),
            None => (50.0, 30.0),
        };
        let r = self.board.rules.clone();
        self.setup_dialog = Some(SetupDialog {
            name: self.board.name.clone(),
            w,
            h,
            rect_outline: is_rect,
            vertex_count: self.board.outline.len(),
            min_width: r.min_width,
            min_clearance: r.min_clearance,
            min_hole: r.min_hole,
            edge_clearance: r.edge_clearance,
        });
    }

    pub fn apply_setup_dialog(&mut self, dlg: &SetupDialog) {
        let name = if dlg.name.trim().is_empty() {
            self.t("Untitled")
        } else {
            dlg.name.trim().to_string()
        };
        let w = dlg.w;
        let h = dlg.h;
        let rect_outline = dlg.rect_outline;
        let rules = fariseda_core::model::Rules {
            min_width: dlg.min_width,
            min_clearance: dlg.min_clearance,
            min_hole: dlg.min_hole,
            edge_clearance: dlg.edge_clearance,
        };
        let state = self.board.clone();
        self.board.name = name;
        if rect_outline {
            if let Some(bbox) = self.board.outline_bbox() {
                self.board.outline = geometry::rect_polygon(bbox.0, bbox.1, bbox.0 + w, bbox.1 + h)
                    .into_iter()
                    .map(|(x, y)| [x, y])
                    .collect();
            }
        }
        self.board.rules = rules;
        self.push_undo(state);
        self.invalidate_connectivity();
    }

    // ------------------------------------------------------------ shortcuts

    pub fn handle_shortcuts(&mut self, ctx: &Context) {
        if self.any_dialog_open() {
            return;
        }
        let typing = ctx.wants_keyboard_input();
        let cmd = egui::Modifiers::COMMAND;
        let shift = egui::Modifiers::SHIFT;
        if ctx.input_mut(|i| i.consume_key(cmd | shift, egui::Key::S)) {
            self.save_as(ctx);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::S)) {
            self.save(ctx);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::N)) {
            self.request_action(PendingAction::NewBoard);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::O)) {
            if self.dirty {
                self.confirm_dialog = Some(ConfirmState {
                    action: PendingAction::OpenDialog,
                    error: None,
                });
            } else {
                self.open_file_dialog();
            }
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::E)) {
            self.open_export_dialog();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Q)) {
            self.quit_action(ctx);
            return;
        }
        if typing {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd | shift, egui::Key::Z)) {
            self.redo();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Z)) {
            self.undo();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Y)) {
            self.redo();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::A)) {
            self.select_all();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Equals))
            || ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Plus))
        {
            self.zoom_step(1.25);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(cmd, egui::Key::Minus)) {
            self.zoom_step(0.8);
            return;
        }

        let none = egui::Modifiers::NONE;
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::F9)) {
            self.run_drc();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Escape)) {
            self.canvas_cancel();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Enter)) {
            match self.tool {
                Tool::Route if self.canvas.route.is_some() => self.finish_route(),
                Tool::OutlinePoly if self.canvas.poly_pts.len() >= 3 => self.close_outline(),
                _ => {}
            }
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::X)) {
            self.toggle_layer_action();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::R)) {
            match self.tool {
                Tool::Place => {
                    self.canvas.place_rot = (self.canvas.place_rot + 90) % 360;
                }
                Tool::Select => self.rotate_selection(),
                _ => {}
            }
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::F)) {
            match self.tool {
                Tool::Place => {
                    self.canvas.place_side = if self.canvas.place_side == "top" {
                        "bottom".to_string()
                    } else {
                        "top".to_string()
                    };
                }
                Tool::Select => self.flip_selection(),
                _ => {}
            }
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Delete))
            || ctx.input_mut(|i| i.consume_key(none, egui::Key::Backspace))
        {
            self.delete_selection();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Home))
            || ctx.input_mut(|i| i.consume_key(none, egui::Key::Num0))
        {
            self.fit_view();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::G)) {
            self.snap_enabled = !self.snap_enabled;
            self.save_settings();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Plus))
            || ctx.input_mut(|i| i.consume_key(none, egui::Key::Equals))
        {
            self.zoom_step(1.25);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(none, egui::Key::Minus)) {
            self.zoom_step(0.8);
            return;
        }

        // arrow nudge
        let is_shift = ctx.input(|i| i.modifiers.shift);
        let mut g = if self.snap_enabled { self.grid_mm } else { 0.5 };
        if is_shift {
            g *= 5.0;
        }
        let mods = if is_shift { shift } else { none };
        let (mut dx, mut dy) = (0.0, 0.0);
        if ctx.input_mut(|i| i.consume_key(mods, egui::Key::ArrowLeft)) {
            dx = -g;
        } else if ctx.input_mut(|i| i.consume_key(mods, egui::Key::ArrowRight)) {
            dx = g;
        } else if ctx.input_mut(|i| i.consume_key(mods, egui::Key::ArrowUp)) {
            dy = g;
        } else if ctx.input_mut(|i| i.consume_key(mods, egui::Key::ArrowDown)) {
            dy = -g;
        }
        if dx != 0.0 || dy != 0.0 {
            self.nudge_selection(dx, dy);
            return;
        }

        let tool_keys = [
            (egui::Key::Num1, Tool::Select),
            (egui::Key::Num2, Tool::Route),
            (egui::Key::Num3, Tool::Via),
            (egui::Key::Num4, Tool::Net),
            (egui::Key::Num5, Tool::Measure),
            (egui::Key::Num6, Tool::OutlineRect),
            (egui::Key::Num7, Tool::OutlinePoly),
        ];
        for (key, tool) in tool_keys {
            if ctx.input_mut(|i| i.consume_key(none, key)) {
                self.activate_tool(tool);
                return;
            }
        }
    }

    pub fn rotate_selection(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        let (cx, cy) = self.selection_centroid();
        let sel = self.selection.clone();
        let snapshot = self.board.clone();
        let mut changed = false;
        {
            let board = &mut self.board;
            for s in &sel {
                match s {
                    Sel::Fp(id) => {
                        if let Some(fp) = board.footprint_mut(id) {
                            fp.rotation = (fp.rotation + 90) % 360;
                            changed = true;
                        }
                    }
                    Sel::Track(id) => {
                        if let Some(t) = board.track_mut(id) {
                            let (x1, y1) = geometry::rotate_point(t.x1, t.y1, cx, cy, 90.0);
                            let (x2, y2) = geometry::rotate_point(t.x2, t.y2, cx, cy, 90.0);
                            t.x1 = r4(x1);
                            t.y1 = r4(y1);
                            t.x2 = r4(x2);
                            t.y2 = r4(y2);
                            changed = true;
                        }
                    }
                    Sel::Via(id) => {
                        if let Some(v) = board.via_mut(id) {
                            let (x, y) = geometry::rotate_point(v.x, v.y, cx, cy, 90.0);
                            v.x = r4(x);
                            v.y = r4(y);
                            changed = true;
                        }
                    }
                    Sel::Vertex(_) => {}
                }
            }
        }
        if changed {
            self.push_undo(snapshot);
            self.invalidate_connectivity();
        }
    }

    // ------------------------------------------------------------ eframe glue

    pub fn ui(&mut self, ctx: &Context) {
        self.now = ctx.input(|i| i.time);
        self.sync_theme(ctx);

        if ctx.input(|i| i.viewport().close_requested())
            && self.dirty
            && !self.allow_close
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.confirm_dialog.is_none() {
                self.confirm_dialog = Some(ConfirmState {
                    action: PendingAction::Quit,
                    error: None,
                });
            }
        }

        self.handle_shortcuts(ctx);
        self.panels_ui(ctx);
        self.dialogs_ui(ctx);
        self.update_title(ctx);
        self.autoshot(ctx);
    }

    fn autoshot(&mut self, ctx: &Context) {
        let Ok(path) = std::env::var("FARISEDA_AUTOSHOT") else {
            return;
        };
        if self.shot_stage == 1 {
            let image = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = image {
                let [w, h] = image.size;
                let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                    let _ = buf.save(&path);
                }
                self.shot_stage = 2;
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        } else if self.shot_stage == 0 {
            if ctx.cumulative_pass_nr() >= 2 && self.now > 0.3 {
                self.shot_stage = 1;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot);
            }
            ctx.request_repaint();
        }
    }

    fn sync_theme(&mut self, ctx: &Context) {
        let dark = match self.theme_mode {
            ThemeMode::System => self.system_dark,
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        };
        if self.last_applied_theme != Some(dark) {
            theme::apply_theme(ctx, dark);
            self.dark = dark;
            self.last_applied_theme = Some(dark);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let c = self.pal().window;
        [
            c.r() as f32 / 255.0,
            c.g() as f32 / 255.0,
            c.b() as f32 / 255.0,
            1.0,
        ]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_settings();
    }
}
