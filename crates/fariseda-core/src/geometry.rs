//! Geometry helpers: footprint transforms, pad shapes (convex polygons),
//! distances, hit-test helpers.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::library::get_def;
use crate::model::{Footprint, Pad, PadShape, Track, Via};

pub type Pt = (f64, f64);

pub fn dist(a: Pt, b: Pt) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn footprint_cs(fp: &Footprint) -> (f64, f64) {
    let a = (fp.rotation().rem_euclid(360) as f64).to_radians();
    (a.cos(), a.sin())
}

pub fn local_to_world(fp: &Footprint, lx: f64, ly: f64) -> Pt {
    let (c, s) = footprint_cs(fp);
    let lx = if fp.is_bottom() { -lx } else { lx };
    (fp.x + c * lx - s * ly, fp.y + s * lx + c * ly)
}

pub fn pad_center(fp: &Footprint, pad: &Pad) -> Pt {
    local_to_world(fp, pad.x, pad.y)
}

fn rect_pts(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Pt> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn circle_pts(cx: f64, cy: f64, r: f64) -> Vec<Pt> {
    let n = 48;
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * TAU;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn capsule_pts(a: Pt, b: Pt, r: f64) -> Vec<Pt> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    if dx.hypot(dy) < 1e-12 {
        return circle_pts(a.0, a.1, r);
    }
    let base = dy.atan2(dx);
    let steps = 12;
    let mut pts = Vec::with_capacity(2 * (steps + 1));
    for i in 0..=steps {
        let ang = base + FRAC_PI_2 - (i as f64 / steps as f64) * PI;
        pts.push((b.0 + r * ang.cos(), b.1 + r * ang.sin()));
    }
    for i in 0..=steps {
        let ang = base - FRAC_PI_2 - (i as f64 / steps as f64) * PI;
        pts.push((a.0 + r * ang.cos(), a.1 + r * ang.sin()));
    }
    pts
}

fn round_rect_pts(cx: f64, cy: f64, w: f64, h: f64, r: f64) -> Vec<Pt> {
    let r = r.clamp(0.0, w.min(h) / 2.0);
    if r <= 1e-12 {
        return rect_pts(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0);
    }
    let hw = w / 2.0 - r;
    let hh = h / 2.0 - r;
    let corners = [
        (cx + hw, cy - hh, -FRAC_PI_2),
        (cx + hw, cy + hh, 0.0),
        (cx - hw, cy + hh, FRAC_PI_2),
        (cx - hw, cy - hh, PI),
    ];
    let steps = 6;
    let mut pts = Vec::with_capacity(4 * (steps + 1));
    for &(ox, oy, start) in &corners {
        for i in 0..=steps {
            let ang = start + (i as f64 / steps as f64) * FRAC_PI_2;
            pts.push((ox + r * ang.cos(), oy + r * ang.sin()));
        }
    }
    pts
}

/// Convex polygon of a pad in footprint-local coordinates, optionally inflated by `inflate` mm.
pub fn local_pad_polygon(pad: &Pad, inflate: f64) -> Vec<Pt> {
    let cx = pad.x;
    let cy = pad.y;
    let w = pad.w + 2.0 * inflate;
    let h = pad.h + 2.0 * inflate;
    match pad.shape {
        PadShape::Circle => circle_pts(cx, cy, w.max(h) / 2.0),
        PadShape::Oval => {
            if w >= h {
                let r = h / 2.0;
                let half = (w / 2.0 - r).max(0.0);
                capsule_pts((cx - half, cy), (cx + half, cy), r)
            } else {
                let r = w / 2.0;
                let half = (h / 2.0 - r).max(0.0);
                capsule_pts((cx, cy - half), (cx, cy + half), r)
            }
        }
        PadShape::RoundRect => {
            let base = pad.w.min(pad.h);
            let r0 = (pad.rratio * base).clamp(0.0, base / 2.0);
            round_rect_pts(cx, cy, w, h, (r0 + inflate).min(w.min(h) / 2.0))
        }
        PadShape::Rect => rect_pts(cx - w / 2.0, cy - h / 2.0, cx + w / 2.0, cy + h / 2.0),
    }
}

/// World-space convex polygon of a pad, optionally inflated by `inflate` mm.
pub fn pad_world_polygon_inflated(fp: &Footprint, pad: &Pad, inflate: f64) -> Vec<Pt> {
    let (c, s) = footprint_cs(fp);
    let bottom = fp.is_bottom();
    local_pad_polygon(pad, inflate)
        .into_iter()
        .map(|(lx, ly)| {
            let lx = if bottom { -lx } else { lx };
            (fp.x + c * lx - s * ly, fp.y + s * lx + c * ly)
        })
        .collect()
}

pub fn pad_world_polygon(fp: &Footprint, pad: &Pad) -> Vec<Pt> {
    pad_world_polygon_inflated(fp, pad, 0.0)
}

/// (pad, center, world polygon) for each pad of a footprint.
pub fn footprint_pads_world(fp: &Footprint) -> Vec<(&'static Pad, Pt, Vec<Pt>)> {
    let Some(d) = get_def(&fp.def_name) else {
        return Vec::new();
    };
    d.pads
        .iter()
        .map(|pad| (pad, pad_center(fp, pad), pad_world_polygon(fp, pad)))
        .collect()
}

pub fn footprint_bbox(fp: &Footprint) -> (f64, f64, f64, f64) {
    let Some(d) = get_def(&fp.def_name) else {
        return (fp.x - 1.0, fp.y - 1.0, fp.x + 1.0, fp.y + 1.0);
    };
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for pad in &d.pads {
        let (wx, wy) = pad_center(fp, pad);
        let r = pad.w.max(pad.h) / 2.0;
        x0 = x0.min(wx - r);
        x1 = x1.max(wx + r);
        y0 = y0.min(wy - r);
        y1 = y1.max(wy + r);
    }
    for &(sx1, sy1, sx2, sy2) in &d.silk {
        for (lx, ly) in [(sx1, sy1), (sx2, sy2)] {
            let (wx, wy) = local_to_world(fp, lx, ly);
            x0 = x0.min(wx);
            x1 = x1.max(wx);
            y0 = y0.min(wy);
            y1 = y1.max(wy);
        }
    }
    if !x0.is_finite() {
        return (fp.x - 1.0, fp.y - 1.0, fp.x + 1.0, fp.y + 1.0);
    }
    (x0, y0, x1, y1)
}

pub fn footprint_silk_world(fp: &Footprint) -> Vec<(f64, f64, f64, f64)> {
    let Some(d) = get_def(&fp.def_name) else {
        return Vec::new();
    };
    d.silk
        .iter()
        .map(|&(x1, y1, x2, y2)| {
            let (ax, ay) = local_to_world(fp, x1, y1);
            let (bx, by) = local_to_world(fp, x2, y2);
            (ax, ay, bx, by)
        })
        .collect()
}

pub fn track_polygon(t: &Track) -> Vec<Pt> {
    capsule_pts((t.x1, t.y1), (t.x2, t.y2), t.width / 2.0)
}

pub fn via_polygon(v: &Via) -> Vec<Pt> {
    circle_pts(v.x, v.y, v.diameter / 2.0)
}

pub fn point_in_polygon(px: f64, py: f64, poly: &[Pt]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > py) != (yj > py) {
            let xcross = (xj - xi) * (py - yi) / (yj - yi) + xi;
            if px < xcross {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub fn closest_on_segment(p: Pt, a: Pt, b: Pt) -> Pt {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let ll = dx * dx + dy * dy;
    if ll <= 1e-18 {
        return a;
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / ll).clamp(0.0, 1.0);
    (a.0 + t * dx, a.1 + t * dy)
}

pub fn point_segment_distance(p: Pt, a: Pt, b: Pt) -> f64 {
    dist(p, closest_on_segment(p, a, b))
}

fn cross(o: Pt, a: Pt, b: Pt) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

fn on_segment(a: Pt, b: Pt, p: Pt) -> bool {
    p.0 >= a.0.min(b.0) - 1e-12
        && p.0 <= a.0.max(b.0) + 1e-12
        && p.1 >= a.1.min(b.1) - 1e-12
        && p.1 <= a.1.max(b.1) + 1e-12
}

/// Intersection point of two segments when they cross or touch.
pub fn segment_intersection(a1: Pt, a2: Pt, b1: Pt, b2: Pt) -> Option<Pt> {
    let eps = 1e-12;
    let d1 = cross(b1, b2, a1);
    let d2 = cross(b1, b2, a2);
    let d3 = cross(a1, a2, b1);
    let d4 = cross(a1, a2, b2);
    let proper = ((d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps))
        && ((d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps));
    if proper {
        let r = (a2.0 - a1.0, a2.1 - a1.1);
        let s = (b2.0 - b1.0, b2.1 - b1.1);
        let denom = r.0 * s.1 - r.1 * s.0;
        if denom.abs() < 1e-18 {
            return None;
        }
        let t = ((b1.0 - a1.0) * s.1 - (b1.1 - a1.1) * s.0) / denom;
        let t = t.clamp(0.0, 1.0);
        return Some((a1.0 + t * r.0, a1.1 + t * r.1));
    }
    if d1.abs() <= eps && on_segment(b1, b2, a1) {
        return Some(a1);
    }
    if d2.abs() <= eps && on_segment(b1, b2, a2) {
        return Some(a2);
    }
    if d3.abs() <= eps && on_segment(a1, a2, b1) {
        return Some(b1);
    }
    if d4.abs() <= eps && on_segment(a1, a2, b2) {
        return Some(b2);
    }
    None
}

pub fn segments_intersect(a1: Pt, a2: Pt, b1: Pt, b2: Pt) -> bool {
    segment_intersection(a1, a2, b1, b2).is_some()
}

/// Closest points between two segments: (distance, point on A, point on B).
pub fn segments_closest(a1: Pt, a2: Pt, b1: Pt, b2: Pt) -> (f64, Pt, Pt) {
    if let Some(p) = segment_intersection(a1, a2, b1, b2) {
        return (0.0, p, p);
    }
    let mut best = (f64::INFINITY, a1, b1);
    for &a in &[a1, a2] {
        let q = closest_on_segment(a, b1, b2);
        let d = dist(a, q);
        if d < best.0 {
            best = (d, a, q);
        }
    }
    for &b in &[b1, b2] {
        let p = closest_on_segment(b, a1, a2);
        let d = dist(b, p);
        if d < best.0 {
            best = (d, p, b);
        }
    }
    best
}

/// Minimum distance between two convex polygons (0 when overlapping/touching),
/// plus the nearest points.
pub fn convex_nearest(a: &[Pt], b: &[Pt]) -> (f64, Pt, Pt) {
    if a.is_empty() || b.is_empty() {
        return (f64::INFINITY, (0.0, 0.0), (0.0, 0.0));
    }
    if a.len() >= 3 && point_in_polygon(a[0].0, a[0].1, b) {
        return (0.0, a[0], a[0]);
    }
    if b.len() >= 3 && point_in_polygon(b[0].0, b[0].1, a) {
        return (0.0, b[0], b[0]);
    }
    let mut best = (f64::INFINITY, a[0], b[0]);
    for i in 0..a.len() {
        let a1 = a[i];
        let a2 = a[(i + 1) % a.len()];
        for j in 0..b.len() {
            let b1 = b[j];
            let b2 = b[(j + 1) % b.len()];
            let r = segments_closest(a1, a2, b1, b2);
            if r.0 < best.0 {
                best = r;
                if best.0 <= 0.0 {
                    return best;
                }
            }
        }
    }
    best
}

pub fn convex_distance(a: &[Pt], b: &[Pt]) -> f64 {
    convex_nearest(a, b).0
}

/// Minimum distance between the boundaries (rings) of two polygons (no containment test).
pub fn boundary_distance(a: &[Pt], b: &[Pt]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return f64::INFINITY;
    }
    let mut best = f64::INFINITY;
    for i in 0..a.len() {
        let a1 = a[i];
        let a2 = a[(i + 1) % a.len()];
        for j in 0..b.len() {
            let b1 = b[j];
            let b2 = b[(j + 1) % b.len()];
            let d = segments_closest(a1, a2, b1, b2).0;
            if d < best {
                best = d;
                if best <= 0.0 {
                    return 0.0;
                }
            }
        }
    }
    best
}

/// True when `inner` lies completely inside `outer` and does not cross its boundary.
pub fn polygon_covers(outer: &[Pt], inner: &[Pt]) -> bool {
    if outer.len() < 3 || inner.is_empty() {
        return false;
    }
    for &p in inner {
        if !point_in_polygon(p.0, p.1, outer) {
            return false;
        }
    }
    for i in 0..inner.len() {
        let a1 = inner[i];
        let a2 = inner[(i + 1) % inner.len()];
        for j in 0..outer.len() {
            let b1 = outer[j];
            let b2 = outer[(j + 1) % outer.len()];
            if segments_intersect(a1, a2, b1, b2) {
                return false;
            }
        }
    }
    true
}

pub fn rotate_point(x: f64, y: f64, cx: f64, cy: f64, deg: f64) -> Pt {
    let a = deg.to_radians();
    let (c, s) = (a.cos(), a.sin());
    let dx = x - cx;
    let dy = y - cy;
    (cx + c * dx - s * dy, cy + s * dx + c * dy)
}

pub fn rect_polygon(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Pt> {
    let (ax, bx) = (x0.min(x1), x0.max(x1));
    let (ay, by) = (y0.min(y1), y0.max(y1));
    vec![(ax, ay), (bx, ay), (bx, by), (ax, by)]
}

pub fn outline_polygon(outline: &[[f64; 2]]) -> Option<Vec<Pt>> {
    if outline.len() < 3 {
        return None;
    }
    Some(outline.iter().map(|p| (p[0], p[1])).collect())
}
