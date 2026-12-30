//! Built-in read-only footprint library for FarisEDA (dimensions in mm).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::model::{new_id, Footprint, FootprintDef, Pad, PadShape};

pub struct Library {
    pub defs: Vec<FootprintDef>,
    pub categories: Vec<String>,
    index: HashMap<String, usize>,
}

impl Library {
    pub fn get(&self, name: &str) -> Option<&FootprintDef> {
        self.index.get(name).map(|&i| &self.defs[i])
    }
    pub fn defs_in(&self, category: &str) -> Vec<&FootprintDef> {
        self.defs.iter().filter(|d| d.category == category).collect()
    }
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> (f64, f64, f64, f64) {
    (x1, y1, x2, y2)
}

fn rect_silk(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64, f64, f64)> {
    vec![
        line(x0, y0, x1, y0),
        line(x1, y0, x1, y1),
        line(x1, y1, x0, y1),
        line(x0, y1, x0, y0),
    ]
}

fn pad(num: &str, x: f64, y: f64, w: f64, h: f64, shape: PadShape) -> Pad {
    Pad {
        num: num.to_string(),
        x,
        y,
        w,
        h,
        shape,
        drill: 0.0,
        rratio: 0.25,
    }
}

fn chip(
    name: &str,
    desc: &str,
    category: &str,
    prefix: &str,
    pad_w: f64,
    pad_h: f64,
    pad_x: f64,
    silk_y: f64,
    silk_x: f64,
) -> FootprintDef {
    let mut p1 = pad("1", -pad_x, 0.0, pad_w, pad_h, PadShape::RoundRect);
    p1.rratio = 0.25;
    let mut p2 = pad("2", pad_x, 0.0, pad_w, pad_h, PadShape::RoundRect);
    p2.rratio = 0.25;
    FootprintDef {
        name: name.to_string(),
        desc: desc.to_string(),
        category: category.to_string(),
        ref_prefix: prefix.to_string(),
        pads: vec![p1, p2],
        silk: vec![
            line(-silk_x, silk_y, silk_x, silk_y),
            line(-silk_x, -silk_y, silk_x, -silk_y),
        ],
    }
}

fn soic8() -> FootprintDef {
    let xs = [-1.905, -0.635, 0.635, 1.905];
    let mut pads: Vec<Pad> = Vec::new();
    for (i, &x) in xs.iter().enumerate() {
        let mut p = pad(&(i + 1).to_string(), x, -2.7, 0.65, 1.5, PadShape::RoundRect);
        p.rratio = 0.2;
        pads.push(p);
    }
    for (i, &x) in xs.iter().rev().enumerate() {
        let mut p = pad(&(i + 5).to_string(), x, 2.7, 0.65, 1.5, PadShape::RoundRect);
        p.rratio = 0.2;
        pads.push(p);
    }
    let mut silk = rect_silk(-2.35, -1.85, 2.35, 1.85);
    silk.push(line(-2.35, -1.85, -2.75, -1.85));
    FootprintDef {
        name: "SOIC-8".to_string(),
        desc: "SOIC-8 package, 1.27 mm pitch, 3.9 mm body".to_string(),
        category: "ICs".to_string(),
        ref_prefix: "U".to_string(),
        pads,
        silk,
    }
}

fn dip8() -> FootprintDef {
    let xs = [-3.81, -1.27, 1.27, 3.81];
    let mut pads: Vec<Pad> = Vec::new();
    for (i, &x) in xs.iter().enumerate() {
        let mut p = pad(
            &(i + 1).to_string(),
            x,
            -3.81,
            1.7,
            1.7,
            if i == 0 { PadShape::Rect } else { PadShape::Circle },
        );
        p.drill = 0.8;
        pads.push(p);
    }
    for (i, &x) in xs.iter().rev().enumerate() {
        let mut p = pad(&(i + 5).to_string(), x, 3.81, 1.7, 1.7, PadShape::Circle);
        p.drill = 0.8;
        pads.push(p);
    }
    let silk = rect_silk(-4.75, -2.85, 4.75, 2.85);
    FootprintDef {
        name: "DIP-8".to_string(),
        desc: "DIP-8 through-hole package, 2.54 mm pitch, 7.62 mm row spacing".to_string(),
        category: "ICs".to_string(),
        ref_prefix: "U".to_string(),
        pads,
        silk,
    }
}

fn header(n: usize) -> FootprintDef {
    let pitch = 2.54;
    let span = (n as f64 - 1.0) * pitch;
    let mut pads: Vec<Pad> = Vec::new();
    for i in 0..n {
        let x = round4(-span / 2.0 + i as f64 * pitch);
        let mut p = pad(
            &(i + 1).to_string(),
            x,
            0.0,
            1.7,
            1.7,
            if i == 0 { PadShape::Rect } else { PadShape::Circle },
        );
        p.drill = 1.0;
        pads.push(p);
    }
    let ex = round4(span / 2.0 + 1.05);
    let silk = rect_silk(-ex, -1.12, ex, 1.12);
    FootprintDef {
        name: format!("PinHeader_1x{n:02}"),
        desc: format!("1x{n} pin header, 2.54 mm pitch, 1.0 mm drill"),
        category: "Connectors".to_string(),
        ref_prefix: "J".to_string(),
        pads,
        silk,
    }
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

fn led0603() -> FootprintDef {
    let mut p1 = pad("1", -0.8, 0.0, 0.9, 0.95, PadShape::RoundRect);
    p1.rratio = 0.25;
    let mut p2 = pad("2", 0.8, 0.0, 0.9, 0.95, PadShape::RoundRect);
    p2.rratio = 0.25;
    FootprintDef {
        name: "LED_0603".to_string(),
        desc: "0603 LED, pin 1 = anode, pin 2 = cathode (bar marked)".to_string(),
        category: "LEDs".to_string(),
        ref_prefix: "D".to_string(),
        pads: vec![p1, p2],
        silk: vec![
            line(-0.5, 0.62, 0.5, 0.62),
            line(-0.5, -0.62, 0.5, -0.62),
            line(0.3, 0.45, 0.3, -0.45),
        ],
    }
}

fn sot23() -> FootprintDef {
    let mk = |num: &str, x: f64, y: f64| {
        let mut p = pad(num, x, y, 1.0, 1.15, PadShape::RoundRect);
        p.rratio = 0.2;
        p
    };
    FootprintDef {
        name: "SOT-23".to_string(),
        desc: "SOT-23 transistor / small IC, 3 pins".to_string(),
        category: "ICs".to_string(),
        ref_prefix: "U".to_string(),
        pads: vec![mk("1", -0.95, -1.1), mk("2", 0.95, -1.1), mk("3", 0.0, 1.1)],
        silk: rect_silk(-1.1, -0.45, 1.1, 0.45),
    }
}

fn build() -> Library {
    let defs = vec![
        chip("R_0402", "0402 chip resistor", "Resistors", "R", 0.6, 0.7, 0.5, 0.55, 0.42),
        chip("R_0603", "0603 chip resistor", "Resistors", "R", 0.9, 0.95, 0.8, 0.62, 0.5),
        chip("R_0805", "0805 chip resistor", "Resistors", "R", 1.05, 1.45, 1.0, 0.82, 0.65),
        chip("C_0603", "0603 chip capacitor", "Capacitors", "C", 0.9, 0.95, 0.8, 0.62, 0.5),
        chip("C_0805", "0805 chip capacitor", "Capacitors", "C", 1.05, 1.45, 1.0, 0.82, 0.65),
        led0603(),
        sot23(),
        soic8(),
        dip8(),
        header(2),
        header(3),
        header(4),
    ];
    let mut categories: Vec<String> = Vec::new();
    let mut index = HashMap::new();
    for (i, d) in defs.iter().enumerate() {
        if !categories.contains(&d.category) {
            categories.push(d.category.clone());
        }
        index.insert(d.name.clone(), i);
    }
    Library {
        defs,
        categories,
        index,
    }
}

pub fn library() -> &'static Library {
    static LIB: OnceLock<Library> = OnceLock::new();
    LIB.get_or_init(build)
}

pub fn get_def(name: &str) -> Option<&'static FootprintDef> {
    library().get(name)
}

pub fn make_footprint(
    def_name: &str,
    reference: Option<&str>,
    x: f64,
    y: f64,
    rotation: i32,
    side: &str,
) -> Footprint {
    let prefix = get_def(def_name).map(|d| d.ref_prefix.as_str()).unwrap_or("U");
    Footprint {
        id: new_id(),
        def_name: def_name.to_string(),
        reference: reference
            .map(|r| r.to_string())
            .unwrap_or_else(|| format!("{prefix}?")),
        value: String::new(),
        x,
        y,
        rotation: rotation.rem_euclid(360),
        side: side.to_string(),
    }
}
