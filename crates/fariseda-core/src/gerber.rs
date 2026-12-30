//! Gerber (RS-274X), Excellon drill and ZIP export for FarisEDA.

use std::fs;
use std::io;
use std::path::Path;

use crate::geometry;
use crate::library::get_def;
use crate::model::Board;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const SCALE: f64 = 1_000_000.0; // 4.6 mm format
const MASK_MARGIN: f64 = 0.05;
const SILK_WIDTH: f64 = 0.12;
const EDGE_WIDTH: f64 = 0.10;

// ---------------------------------------------------------------- stroke font
// Simple vector font on a 4x6 grid (y up). Enough for reference designators.
type Stroke = &'static [(f64, f64)];

fn glyph(ch: char) -> &'static [Stroke] {
    match ch {
        '0' => &[&[(0., 0.), (0., 6.), (4., 6.), (4., 0.), (0., 0.)]],
        '1' => &[&[(1., 5.), (2., 6.), (2., 0.)], &[(1., 0.), (3., 0.)]],
        '2' => &[&[(0., 5.), (1., 6.), (3., 6.), (4., 5.), (4., 4.), (0., 0.), (4., 0.)]],
        '3' => &[
            &[(0., 5.), (1., 6.), (3., 6.), (4., 5.), (4., 4.), (3., 3.), (1., 3.)],
            &[(3., 3.), (4., 2.), (4., 1.), (3., 0.), (1., 0.), (0., 1.)],
        ],
        '4' => &[&[(3., 0.), (3., 6.), (0., 2.), (4., 2.)]],
        '5' => &[&[(4., 6.), (0., 6.), (0., 3.), (3., 3.), (4., 2.), (4., 1.), (3., 0.), (1., 0.), (0., 1.)]],
        '6' => &[&[(4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 1.), (1., 0.), (3., 0.), (4., 1.), (4., 2.), (3., 3.), (0., 3.)]],
        '7' => &[&[(0., 6.), (4., 6.), (2., 0.)]],
        '8' => &[&[(1., 3.), (0., 4.), (0., 5.), (1., 6.), (3., 6.), (4., 5.), (4., 4.), (3., 3.), (1., 3.), (0., 2.), (0., 1.), (1., 0.), (3., 0.), (4., 1.), (4., 2.), (3., 3.)]],
        '9' => &[&[(0., 1.), (1., 0.), (3., 0.), (4., 1.), (4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 4.), (1., 3.), (4., 3.)]],
        'A' => &[&[(0., 0.), (0., 4.), (2., 6.), (4., 4.), (4., 0.)], &[(0., 2.), (4., 2.)]],
        'B' => &[&[(0., 0.), (0., 6.), (3., 6.), (4., 5.), (4., 4.), (3., 3.), (0., 3.)], &[(3., 3.), (4., 2.), (4., 1.), (3., 0.), (0., 0.)]],
        'C' => &[&[(4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 1.), (1., 0.), (3., 0.), (4., 1.)]],
        'D' => &[&[(0., 0.), (0., 6.), (2., 6.), (4., 4.), (4., 2.), (2., 0.), (0., 0.)]],
        'E' => &[&[(4., 6.), (0., 6.), (0., 0.), (4., 0.)], &[(0., 3.), (3., 3.)]],
        'F' => &[&[(4., 6.), (0., 6.), (0., 0.)], &[(0., 3.), (3., 3.)]],
        'G' => &[&[(4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 1.), (1., 0.), (3., 0.), (4., 1.), (4., 3.), (2., 3.)]],
        'H' => &[&[(0., 0.), (0., 6.)], &[(4., 0.), (4., 6.)], &[(0., 3.), (4., 3.)]],
        'I' => &[&[(0., 6.), (4., 6.)], &[(2., 6.), (2., 0.)], &[(0., 0.), (4., 0.)]],
        'J' => &[&[(4., 6.), (4., 1.), (3., 0.), (1., 0.), (0., 1.)]],
        'K' => &[&[(0., 0.), (0., 6.)], &[(4., 6.), (0., 2.)], &[(1., 3.), (4., 0.)]],
        'L' => &[&[(0., 6.), (0., 0.), (4., 0.)]],
        'M' => &[&[(0., 0.), (0., 6.), (2., 3.), (4., 6.), (4., 0.)]],
        'N' => &[&[(0., 0.), (0., 6.), (4., 0.), (4., 6.)]],
        'O' => &[&[(0., 0.), (0., 6.), (4., 6.), (4., 0.), (0., 0.)]],
        'P' => &[&[(0., 0.), (0., 6.), (3., 6.), (4., 5.), (4., 4.), (3., 3.), (0., 3.)]],
        'Q' => &[&[(0., 0.), (0., 6.), (4., 6.), (4., 0.), (0., 0.)], &[(2., 2.), (4., 0.)]],
        'R' => &[&[(0., 0.), (0., 6.), (3., 6.), (4., 5.), (4., 4.), (3., 3.), (0., 3.)], &[(2., 3.), (4., 0.)]],
        'S' => &[&[(4., 5.), (3., 6.), (1., 6.), (0., 5.), (0., 4.), (1., 3.), (3., 3.), (4., 2.), (4., 1.), (3., 0.), (1., 0.), (0., 1.)]],
        'T' => &[&[(0., 6.), (4., 6.)], &[(2., 6.), (2., 0.)]],
        'U' => &[&[(0., 6.), (0., 1.), (1., 0.), (3., 0.), (4., 1.), (4., 6.)]],
        'V' => &[&[(0., 6.), (2., 0.), (4., 6.)]],
        'W' => &[&[(0., 6.), (1., 0.), (2., 3.), (3., 0.), (4., 6.)]],
        'X' => &[&[(0., 0.), (4., 6.)], &[(0., 6.), (4., 0.)]],
        'Y' => &[&[(0., 6.), (2., 3.), (4., 6.)], &[(2., 3.), (2., 0.)]],
        'Z' => &[&[(0., 6.), (4., 6.), (0., 0.), (4., 0.)]],
        '-' => &[&[(0., 3.), (4., 3.)]],
        '_' => &[&[(0., 0.), (4., 0.)]],
        '.' => &[&[(2., 0.), (2., 0.5)]],
        '+' => &[&[(0., 3.), (4., 3.)], &[(2., 1.), (2., 5.)]],
        '/' => &[&[(0., 0.), (4., 6.)]],
        _ => &[],
    }
}

/// Line segments (x1, y1, x2, y2) for a centred string.
pub fn text_strokes(text: &str, cx: f64, baseline_y: f64, size: f64) -> Vec<(f64, f64, f64, f64)> {
    let unit = size / 6.0;
    let advance = 5.0 * unit;
    let chars: Vec<char> = text.to_uppercase().chars().collect();
    let total = chars.len() as f64 * advance - unit;
    let x0 = cx - total / 2.0;
    let mut out = Vec::new();
    for (i, ch) in chars.iter().enumerate() {
        let g = glyph(*ch);
        let gx = x0 + i as f64 * advance;
        for stroke in g {
            let pts: Vec<(f64, f64)> = stroke
                .iter()
                .map(|&(px, py)| (gx + px * unit, baseline_y + py * unit))
                .collect();
            for w in pts.windows(2) {
                out.push((w[0].0, w[0].1, w[1].0, w[1].1));
            }
        }
    }
    out
}

// ---------------------------------------------------------------- writer
fn coord(v: f64) -> i64 {
    (v * SCALE).round() as i64
}

struct GerberWriter {
    function: String,
    apertures: Vec<(f64, u32)>,
    body: Vec<String>,
    current_ap: Option<u32>,
}

impl GerberWriter {
    fn new(function: &str) -> Self {
        GerberWriter {
            function: function.to_string(),
            apertures: vec![(0.1, 10)],
            body: Vec::new(),
            current_ap: None,
        }
    }

    fn ap(&mut self, diameter: f64) -> u32 {
        let d = (diameter * 10_000.0).round() / 10_000.0;
        if let Some(&(_, code)) = self.apertures.iter().find(|(dd, _)| (dd - d).abs() < 1e-9) {
            return code;
        }
        let code = 10 + self.apertures.len() as u32;
        self.apertures.push((d, code));
        code
    }

    fn select(&mut self, diameter: f64) {
        let code = self.ap(diameter);
        if self.current_ap != Some(code) {
            self.body.push(format!("D{code}*"));
            self.current_ap = Some(code);
        }
    }

    fn draw(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, width: f64) {
        self.select(width);
        self.body.push(format!("X{}Y{}D02*", coord(x1), coord(y1)));
        self.body.push(format!("X{}Y{}D01*", coord(x2), coord(y2)));
    }

    fn flash(&mut self, x: f64, y: f64, diameter: f64) {
        self.select(diameter);
        self.body.push(format!("X{}Y{}D03*", coord(x), coord(y)));
    }

    fn region(&mut self, pts: &[geometry::Pt]) {
        if pts.len() < 3 {
            return;
        }
        self.select(0.1);
        self.body.push("G36*".to_string());
        self.body
            .push(format!("X{}Y{}D02*", coord(pts[0].0), coord(pts[0].1)));
        for &(x, y) in &pts[1..] {
            self.body.push(format!("X{}Y{}D01*", coord(x), coord(y)));
        }
        self.body
            .push(format!("X{}Y{}D01*", coord(pts[0].0), coord(pts[0].1)));
        self.body.push("G37*".to_string());
    }

    fn text(&self) -> String {
        let mut lines = vec![
            "G04 FarisEDA Gerber export*".to_string(),
            format!("%TF.GenerationSoftware,FarisEDA,{VERSION}*%"),
            format!("%TF.FileFunction,{}*%", self.function),
            "%FSLAX46Y46*%".to_string(),
            "%MOMM*%".to_string(),
            "%LPD*%".to_string(),
        ];
        let mut aps = self.apertures.clone();
        aps.sort_by_key(|&(_, code)| code);
        for (d, code) in aps {
            lines.push(format!("%ADD{code}C,{d:.4}*%"));
        }
        lines.push("G01*".to_string());
        lines.extend(self.body.iter().cloned());
        lines.push("M02*".to_string());
        let mut s = lines.join("\n");
        s.push('\n');
        s
    }
}

fn pad_on_layer(fp: &crate::model::Footprint, pad: &crate::model::Pad, layer: &str) -> bool {
    if pad.is_tht() {
        return layer == "F.Cu" || layer == "B.Cu";
    }
    let side = if layer == "F.Cu" || layer == "F.Silk" || layer == "F.Mask" {
        "top"
    } else if layer == "B.Cu" || layer == "B.Silk" || layer == "B.Mask" {
        "bottom"
    } else {
        return false;
    };
    fp.side == side
}

pub fn gerber_copper(board: &Board, layer: &str) -> String {
    let fn_name = if layer == "F.Cu" {
        "Copper,L1,Top"
    } else {
        "Copper,L2,Bot"
    };
    let mut w = GerberWriter::new(fn_name);
    for fp in &board.footprints {
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        for pad in &d.pads {
            if pad_on_layer(fp, pad, layer) {
                let poly = geometry::pad_world_polygon(fp, pad);
                w.region(&poly);
            }
        }
    }
    for t in &board.tracks {
        if t.layer == layer {
            w.draw(t.x1, t.y1, t.x2, t.y2, t.width);
        }
    }
    for v in &board.vias {
        w.flash(v.x, v.y, v.diameter);
    }
    w.text()
}

fn silk_items(board: &Board, layer: &str) -> Vec<(f64, f64, f64, f64)> {
    let top = layer == "F.Silk";
    let mut items = Vec::new();
    for fp in &board.footprints {
        if (fp.side == "top") != top {
            continue;
        }
        items.extend(geometry::footprint_silk_world(fp));
        let (x0, _y0, x1, y1) = geometry::footprint_bbox(fp);
        let cx = (x0 + x1) / 2.0;
        let baseline = y1 + 0.25;
        items.extend(text_strokes(&fp.reference, cx, baseline, 1.0));
    }
    items
}

pub fn gerber_silk(board: &Board, layer: &str) -> String {
    let mut w = GerberWriter::new(if layer == "F.Silk" {
        "Legend,Top"
    } else {
        "Legend,Bot"
    });
    for (x1, y1, x2, y2) in silk_items(board, layer) {
        if (x2 - x1).abs() < 1e-9 && (y2 - y1).abs() < 1e-9 {
            continue;
        }
        w.draw(x1, y1, x2, y2, SILK_WIDTH);
    }
    w.text()
}

pub fn gerber_mask(board: &Board, layer: &str) -> String {
    let top = layer == "F.Mask";
    let mut w = GerberWriter::new(if top {
        "Soldermask,Top"
    } else {
        "Soldermask,Bot"
    });
    for fp in &board.footprints {
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        for pad in &d.pads {
            if !pad_on_layer(fp, pad, layer) {
                continue;
            }
            let poly = geometry::pad_world_polygon_inflated(fp, pad, MASK_MARGIN);
            w.region(&poly);
        }
    }
    for v in &board.vias {
        w.flash(v.x, v.y, v.diameter + 2.0 * MASK_MARGIN);
    }
    w.text()
}

pub fn gerber_edge(board: &Board) -> String {
    let mut w = GerberWriter::new("Profile,NP");
    let pts = &board.outline;
    if pts.len() >= 3 {
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            w.draw(a[0], a[1], b[0], b[1], EDGE_WIDTH);
        }
    }
    w.text()
}

pub fn excellon(board: &Board) -> String {
    let mut holes: Vec<(f64, f64, f64)> = Vec::new();
    for v in &board.vias {
        holes.push((v.x, v.y, v.drill));
    }
    for fp in &board.footprints {
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        for pad in &d.pads {
            if pad.is_tht() {
                let (x, y) = geometry::pad_center(fp, pad);
                holes.push((x, y, pad.drill));
            }
        }
    }
    // (diameter rounded to 0.001, tool number)
    let mut tools: Vec<u32> = holes
        .iter()
        .map(|h| (h.2 * 1000.0).round() as u32)
        .collect();
    tools.sort_unstable();
    tools.dedup();
    let mut lines = vec![
        "M48".to_string(),
        format!(";DRILL file {{FarisEDA {VERSION}}}"),
        ";FORMAT={-:-/ absolute / metric / decimal}".to_string(),
        "FMAT,2".to_string(),
        "METRIC".to_string(),
    ];
    for t in &tools {
        lines.push(format!("T{}C{:.3}", tools.iter().position(|x| x == t).unwrap_or(0) + 1, *t as f64 / 1000.0));
    }
    lines.push("%".to_string());
    lines.push("G90".to_string());
    lines.push("G05".to_string());
    for t in &tools {
        let n = tools.iter().position(|x| x == t).unwrap_or(0) + 1;
        lines.push(format!("T{n}"));
        for (x, y, dd) in &holes {
            if ((dd * 1000.0).round() as u32) == *t {
                lines.push(format!("X{x:.3}Y{y:.3}"));
            }
        }
    }
    lines.push("M30".to_string());
    lines.push(String::new());
    lines.join("\n")
}

pub const LAYER_EXPORTS: [(&str, &str, &str); 8] = [
    ("F.Cu", "F_Cu.gbr", "copper top"),
    ("B.Cu", "B_Cu.gbr", "copper bottom"),
    ("F.Silk", "F_SilkS.gbr", "top silkscreen"),
    ("B.Silk", "B_SilkS.gbr", "bottom silkscreen"),
    ("F.Mask", "F_Mask.gbr", "top solder mask openings"),
    ("B.Mask", "B_Mask.gbr", "bottom solder mask openings"),
    ("Edge.Cuts", "Edge_Cuts.gbr", "board outline"),
    ("Drill", "PTH.drl", "drill file (Excellon)"),
];

pub fn render_layer(board: &Board, key: &str) -> Option<String> {
    Some(match key {
        "F.Cu" => gerber_copper(board, "F.Cu"),
        "B.Cu" => gerber_copper(board, "B.Cu"),
        "F.Silk" => gerber_silk(board, "F.Silk"),
        "B.Silk" => gerber_silk(board, "B.Silk"),
        "F.Mask" => gerber_mask(board, "F.Mask"),
        "B.Mask" => gerber_mask(board, "B.Mask"),
        "Edge.Cuts" => gerber_edge(board),
        "Drill" => excellon(board),
        _ => return None,
    })
}

pub fn safe_stem(name: &str) -> String {
    let stem: String = name
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if stem.is_empty() {
        "board".to_string()
    } else {
        stem
    }
}

pub struct ExportEntry {
    pub name: String,
    pub size: usize,
    pub desc: &'static str,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Minimal ZIP archive writer (stored entries, no compression).
fn write_zip(path: &Path, files: &[(String, Vec<u8>)]) -> io::Result<()> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    const DOS_TIME: u16 = 0;
    const DOS_DATE: u16 = 0x0021; // 1980-01-01
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let name_bytes = name.as_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // stored
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&0x031Eu16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&DOS_TIME.to_le_bytes());
        central.extend_from_slice(&DOS_DATE.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    fs::write(path, out)
}

/// Write selected layers into a zip; returns the exported entries.
pub fn export_gerber_zip(
    board: &Board,
    zip_path: &Path,
    layers: Option<&[&str]>,
) -> io::Result<Vec<ExportEntry>> {
    let stem = safe_stem(&board.name);
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut entries: Vec<ExportEntry> = Vec::new();
    let mut readme = vec![
        format!("FarisEDA Gerber package — {}", board.name),
        format!("Generated by FarisEDA {VERSION}"),
        String::new(),
        "Files:".to_string(),
    ];
    for (key, suffix, desc) in LAYER_EXPORTS {
        if let Some(keys) = layers {
            if !keys.contains(&key) {
                continue;
            }
        }
        let Some(text) = render_layer(board, key) else {
            continue;
        };
        let data = text.into_bytes();
        let name = format!("{stem}-{suffix}");
        entries.push(ExportEntry {
            name: name.clone(),
            size: data.len(),
            desc,
        });
        readme.push(format!("  {name:<28} {desc}"));
        files.push((name, data));
    }
    if let Some(b) = board.outline_bbox() {
        readme.push(String::new());
        readme.push(format!("Board size: {:.2} x {:.2} mm", b.2 - b.0, b.3 - b.1));
    }
    let readme_text = format!("{}\n", readme.join("\n"));
    files.push(("README.txt".to_string(), readme_text.into_bytes()));
    write_zip(zip_path, &files)?;
    Ok(entries)
}
