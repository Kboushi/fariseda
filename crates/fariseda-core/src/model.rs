//! Core PCB data model: board, footprints, tracks, vias, nets, rules.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const COPPER_LAYERS: [&str; 2] = ["F.Cu", "B.Cu"];
pub const LAYERS: [&str; 4] = ["F.Cu", "B.Cu", "F.Silk", "Edge.Cuts"];

pub fn layer_name(layer: &str) -> &'static str {
    match layer {
        "F.Cu" => "Top Copper",
        "B.Cu" => "Bottom Copper",
        "F.Silk" => "Top Silkscreen",
        "Edge.Cuts" => "Board Outline",
        _ => "",
    }
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..8].to_string()
}

/// Round to 4 decimals (0.1 µm) — coordinates are stored at this precision.
pub fn r4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PadShape {
    Rect,
    RoundRect,
    Circle,
    Oval,
}

impl Default for PadShape {
    fn default() -> Self {
        PadShape::Rect
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pad {
    pub num: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub shape: PadShape,
    #[serde(default)]
    pub drill: f64,
    #[serde(default = "default_rratio")]
    pub rratio: f64,
}

fn default_rratio() -> f64 {
    0.25
}

impl Pad {
    pub fn is_tht(&self) -> bool {
        self.drill > 0.0
    }
}

/// A library footprint definition (local coordinates in mm).
#[derive(Clone, Debug)]
pub struct FootprintDef {
    pub name: String,
    pub desc: String,
    pub category: String,
    pub ref_prefix: String,
    pub pads: Vec<Pad>,
    pub silk: Vec<(f64, f64, f64, f64)>,
}

impl FootprintDef {
    pub fn bbox(&self) -> (f64, f64, f64, f64) {
        let mut xs: Vec<f64> = Vec::new();
        let mut ys: Vec<f64> = Vec::new();
        for p in &self.pads {
            xs.extend([p.x - p.w / 2.0, p.x + p.w / 2.0]);
            ys.extend([p.y - p.h / 2.0, p.y + p.h / 2.0]);
        }
        for &(x1, y1, x2, y2) in &self.silk {
            xs.extend([x1, x2]);
            ys.extend([y1, y2]);
        }
        if xs.is_empty() {
            return (-1.0, -1.0, 1.0, 1.0);
        }
        (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

fn default_ref_value() -> String {
    "U?".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Footprint {
    pub id: String,
    #[serde(rename = "def")]
    pub def_name: String,
    #[serde(rename = "ref", default = "default_ref_value")]
    pub reference: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub rotation: i32,
    #[serde(default = "default_side")]
    pub side: String,
}

fn default_side() -> String {
    "top".to_string()
}

impl Footprint {
    pub fn rotation(&self) -> i32 {
        self.rotation.rem_euclid(360)
    }
    pub fn is_bottom(&self) -> bool {
        self.side == "bottom"
    }
}

fn default_layer() -> String {
    "F.Cu".to_string()
}
fn default_width() -> f64 {
    0.25
}
fn default_via_diameter() -> f64 {
    0.6
}
fn default_drill() -> f64 {
    0.3
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    #[serde(default = "default_layer")]
    pub layer: String,
    #[serde(default = "default_width")]
    pub width: f64,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    #[serde(default)]
    pub net: Option<String>,
}

impl Track {
    pub fn length(&self) -> f64 {
        (self.x2 - self.x1).hypot(self.y2 - self.y1)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Via {
    pub id: String,
    pub x: f64,
    pub y: f64,
    #[serde(default = "default_via_diameter")]
    pub diameter: f64,
    #[serde(default = "default_drill")]
    pub drill: f64,
    #[serde(default)]
    pub net: Option<String>,
}

fn default_net_name() -> String {
    "Net".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Net {
    pub id: String,
    #[serde(default = "default_net_name")]
    pub name: String,
    #[serde(default)]
    pub pads: Vec<(String, String)>,
}

fn d_min_width() -> f64 {
    0.15
}
fn d_min_clearance() -> f64 {
    0.15
}
fn d_min_hole() -> f64 {
    0.3
}
fn d_edge_clearance() -> f64 {
    0.3
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rules {
    #[serde(default = "d_min_width")]
    pub min_width: f64,
    #[serde(default = "d_min_clearance")]
    pub min_clearance: f64,
    #[serde(default = "d_min_hole")]
    pub min_hole: f64,
    #[serde(default = "d_edge_clearance")]
    pub edge_clearance: f64,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            min_width: d_min_width(),
            min_clearance: d_min_clearance(),
            min_hole: d_min_hole(),
            edge_clearance: d_edge_clearance(),
        }
    }
}

fn default_board_name() -> String {
    "Untitled".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    #[serde(default = "default_board_name")]
    pub name: String,
    #[serde(default)]
    pub outline: Vec<[f64; 2]>,
    #[serde(default)]
    pub footprints: Vec<Footprint>,
    #[serde(default)]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub vias: Vec<Via>,
    #[serde(default)]
    pub nets: Vec<Net>,
    #[serde(default)]
    pub rules: Rules,
}

impl Default for Board {
    fn default() -> Self {
        Board {
            name: default_board_name(),
            outline: Vec::new(),
            footprints: Vec::new(),
            tracks: Vec::new(),
            vias: Vec::new(),
            nets: Vec::new(),
            rules: Rules::default(),
        }
    }
}

impl Board {
    // ---- lookups ------------------------------------------------------
    pub fn footprint(&self, fid: &str) -> Option<&Footprint> {
        self.footprints.iter().find(|f| f.id == fid)
    }
    pub fn footprint_mut(&mut self, fid: &str) -> Option<&mut Footprint> {
        self.footprints.iter_mut().find(|f| f.id == fid)
    }
    pub fn track(&self, tid: &str) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == tid)
    }
    pub fn track_mut(&mut self, tid: &str) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|t| t.id == tid)
    }
    pub fn via(&self, vid: &str) -> Option<&Via> {
        self.vias.iter().find(|v| v.id == vid)
    }
    pub fn via_mut(&mut self, vid: &str) -> Option<&mut Via> {
        self.vias.iter_mut().find(|v| v.id == vid)
    }
    pub fn net(&self, nid: Option<&str>) -> Option<&Net> {
        let nid = nid?;
        self.nets.iter().find(|n| n.id == nid)
    }
    pub fn net_name(&self, nid: Option<&str>) -> String {
        self.net(nid)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| "—".to_string())
    }
    pub fn net_by_name(&self, name: &str) -> Option<&Net> {
        self.nets.iter().find(|n| n.name == name)
    }
    pub fn ensure_net(&mut self, name: &str) -> String {
        if let Some(n) = self.nets.iter().find(|n| n.name == name) {
            return n.id.clone();
        }
        let id = new_id();
        self.nets.push(Net {
            id: id.clone(),
            name: name.to_string(),
            pads: Vec::new(),
        });
        id
    }
    pub fn pad_net(&self, fp_id: &str, pad_num: &str) -> Option<String> {
        for n in &self.nets {
            if n.pads.iter().any(|(f, p)| f == fp_id && p == pad_num) {
                return Some(n.id.clone());
            }
        }
        None
    }
    pub fn set_pad_net(&mut self, fp_id: &str, pad_num: &str, net_id: Option<&str>) {
        for n in &mut self.nets {
            n.pads.retain(|(f, p)| !(f == fp_id && p == pad_num));
        }
        if let Some(nid) = net_id {
            if let Some(n) = self.nets.iter_mut().find(|n| n.id == nid) {
                n.pads.push((fp_id.to_string(), pad_num.to_string()));
            }
        }
    }
    pub fn next_ref(&self, prefix: &str) -> String {
        let mut best: u32 = 0;
        for f in &self.footprints {
            if let Some(rest) = f.reference.strip_prefix(prefix) {
                if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(n) = rest.parse::<u32>() {
                        best = best.max(n);
                    }
                }
            }
        }
        format!("{prefix}{}", best + 1)
    }
    pub fn remove_footprint(&mut self, fid: &str) {
        self.footprints.retain(|f| f.id != fid);
        for n in &mut self.nets {
            n.pads.retain(|(f, _)| f != fid);
        }
    }
    pub fn remove_track(&mut self, tid: &str) {
        self.tracks.retain(|t| t.id != tid);
    }
    pub fn remove_via(&mut self, vid: &str) {
        self.vias.retain(|v| v.id != vid);
    }

    // ---- outline helpers ---------------------------------------------
    pub fn outline_is_rect(&self) -> bool {
        if self.outline.len() != 4 {
            return false;
        }
        let xs: BTreeSet<i64> = self
            .outline
            .iter()
            .map(|p| (p[0] * 1_000_000.0).round() as i64)
            .collect();
        let ys: BTreeSet<i64> = self
            .outline
            .iter()
            .map(|p| (p[1] * 1_000_000.0).round() as i64)
            .collect();
        xs.len() == 2 && ys.len() == 2
    }

    pub fn outline_bbox(&self) -> Option<(f64, f64, f64, f64)> {
        if self.outline.is_empty() {
            return None;
        }
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        for p in &self.outline {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        Some((x0, y0, x1, y1))
    }

    pub fn bbox(&self) -> (f64, f64, f64, f64) {
        let mut b: Option<(f64, f64, f64, f64)> = None;
        fn add(b: &mut Option<(f64, f64, f64, f64)>, x0: f64, y0: f64, x1: f64, y1: f64) {
            match b {
                Some(r) => {
                    r.0 = r.0.min(x0);
                    r.1 = r.1.min(y0);
                    r.2 = r.2.max(x1);
                    r.3 = r.3.max(y1);
                }
                None => *b = Some((x0, y0, x1, y1)),
            }
        }
        for p in &self.outline {
            add(&mut b, p[0], p[1], p[0], p[1]);
        }
        for f in &self.footprints {
            let (x0, y0, x1, y1) = crate::geometry::footprint_bbox(f);
            add(&mut b, x0, y0, x1, y1);
        }
        for t in &self.tracks {
            add(&mut b, t.x1.min(t.x2), t.y1.min(t.y2), t.x1.max(t.x2), t.y1.max(t.y2));
        }
        for v in &self.vias {
            add(
                &mut b,
                v.x - v.diameter / 2.0,
                v.y - v.diameter / 2.0,
                v.x + v.diameter / 2.0,
                v.y + v.diameter / 2.0,
            );
        }
        b.unwrap_or((-5.0, -5.0, 5.0, 5.0))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Result<Board, serde_json::Error> {
        serde_json::from_str(text)
    }
}
