//! Board canvas: view transform, painting and tool interaction (egui).

use eframe::egui::{
    Align2, Color32, FontId, Painter, PointerButton, Pos2, Rect, Response, Sense, Shape,
    Stroke, Ui, Vec2,
};
use fariseda_core::drc::Severity;
use fariseda_core::geometry;
use fariseda_core::library::{get_def, make_footprint};
use fariseda_core::model::{new_id, r4, Board, Footprint, Track, Via};

use crate::app::{App, DragOp, Pt, RouteState, Sel, Tool};
use crate::theme::*;

#[derive(Clone, Debug)]
pub enum CopperKind {
    Pad,
    Via,
    Track,
}

#[derive(Clone, Debug)]
pub struct CopperHit {
    pub kind: CopperKind,
    pub id: String,
    pub net: Option<String>,
    pub snap_pt: Option<Pt>,
    pub is_tht: bool,
    pub side: String,
    pub layer: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PadHit {
    pub fp_id: String,
    pub pad_num: String,
    pub center: Pt,
    pub net: Option<String>,
    pub is_tht: bool,
    pub side: String,
}

pub fn route_points(a: Pt, c: Pt) -> Vec<Pt> {
    let (ax, ay) = a;
    let (cx, cy) = c;
    let dx = cx - ax;
    let dy = cy - ay;
    if dx.abs() < 1e-9 || dy.abs() < 1e-9 || (dx.abs() - dy.abs()).abs() < 1e-9 {
        return vec![a, c];
    }
    let p1 = if dx.abs() > dy.abs() {
        (cx - dy.abs().copysign(dx), ay)
    } else {
        (ax, cy - dx.abs().copysign(dy))
    };
    vec![a, p1, c]
}

fn segment_intersects_rect(a: Pt, b: Pt, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
    let inside = |p: Pt| p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1;
    if inside(a) || inside(b) {
        return true;
    }
    let c = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    for i in 0..4 {
        if geometry::segments_intersect(a, b, c[i], c[(i + 1) % 4]) {
            return true;
        }
    }
    false
}

fn dashed_rect(p: &Painter, min: Pos2, max: Pos2, stroke: Stroke, dash: f32, gap: f32) {
    let r = Rect::from_two_pos(min, max);
    let c = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    for i in 0..4 {
        p.extend(Shape::dashed_line(&[c[i], c[(i + 1) % 4]], stroke, dash, gap));
    }
}

impl App {
    // ------------------------------------------------------------ view transform

    fn view_rect(&self) -> Rect {
        let r = self.canvas.rect;
        if r.width() > 10.0 && r.height() > 10.0 {
            r
        } else {
            Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 600.0))
        }
    }

    pub fn w2s(&self, x: f64, y: f64) -> Pos2 {
        let r = self.view_rect();
        let c = r.center();
        Pos2::new(
            c.x + ((x - self.canvas.cx) * self.canvas.zoom) as f32,
            c.y - ((y - self.canvas.cy) * self.canvas.zoom) as f32,
        )
    }

    pub fn s2w(&self, p: Pos2) -> Pt {
        let r = self.view_rect();
        let c = r.center();
        (
            self.canvas.cx + (p.x - c.x) as f64 / self.canvas.zoom,
            self.canvas.cy - (p.y - c.y) as f64 / self.canvas.zoom,
        )
    }

    pub fn fit_view(&mut self) {
        let (x0, y0, x1, y1) = self.board.bbox();
        let bw = (x1 - x0).max(1.0);
        let bh = (y1 - y0).max(1.0);
        let r = self.view_rect();
        let w = (r.width() as f64).max(200.0);
        let h = (r.height() as f64).max(200.0);
        self.canvas.zoom = ((w * 0.82 / bw).min(h * 0.82 / bh)).clamp(1.0, 600.0);
        self.canvas.cx = (x0 + x1) / 2.0;
        self.canvas.cy = (y0 + y1) / 2.0;
    }

    pub fn center_on(&mut self, x: f64, y: f64) {
        self.canvas.cx = x;
        self.canvas.cy = y;
    }

    pub fn zoom_at(&mut self, screen: Pos2, factor: f64) {
        let (wx, wy) = self.s2w(screen);
        let z = (self.canvas.zoom * factor).clamp(1.0, 600.0);
        if (z - self.canvas.zoom).abs() < 1e-9 {
            return;
        }
        self.canvas.zoom = z;
        let c = self.view_rect().center();
        self.canvas.cx = wx - (screen.x - c.x) as f64 / z;
        self.canvas.cy = wy + (screen.y - c.y) as f64 / z;
    }

    pub fn zoom_step(&mut self, factor: f64) {
        let c = self.view_rect().center();
        self.zoom_at(c, factor);
    }

    // ------------------------------------------------------------ snapping

    pub fn snap_candidates(&self) -> Vec<Pt> {
        let mut out: Vec<Pt> = Vec::new();
        for fp in &self.board.footprints {
            if let Some(d) = get_def(&fp.def_name) {
                for pad in &d.pads {
                    out.push(geometry::pad_center(fp, pad));
                }
            }
        }
        for t in &self.board.tracks {
            out.push((t.x1, t.y1));
            out.push((t.x2, t.y2));
        }
        for v in &self.board.vias {
            out.push((v.x, v.y));
        }
        for p in &self.board.outline {
            out.push((p[0], p[1]));
        }
        out
    }

    pub fn snap(&self, wx: f64, wy: f64) -> Pt {
        let tol = 9.0 / self.canvas.zoom;
        let mut best: Option<(f64, Pt)> = None;
        for (sx, sy) in self.snap_candidates() {
            let d = (wx - sx).hypot(wy - sy);
            if d <= tol && best.map(|b| d < b.0).unwrap_or(true) {
                best = Some((d, (sx, sy)));
            }
        }
        if let Some((_, p)) = best {
            return p;
        }
        if self.snap_enabled && self.grid_mm > 0.0 {
            let g = self.grid_mm;
            return (r4((wx / g).round() * g), r4((wy / g).round() * g));
        }
        (r4(wx), r4(wy))
    }

    // ------------------------------------------------------------ hit tests

    pub fn hit_test(&self, wx: f64, wy: f64) -> Option<Sel> {
        let tol = 6.0 / self.canvas.zoom;
        let vtol = 7.0 / self.canvas.zoom;
        for (i, p) in self.board.outline.iter().enumerate() {
            if (wx - p[0]).hypot(wy - p[1]) <= vtol {
                return Some(Sel::Vertex(i));
            }
        }
        for v in self.board.vias.iter().rev() {
            if (wx - v.x).hypot(wy - v.y) <= v.diameter / 2.0 + tol {
                return Some(Sel::Via(v.id.clone()));
            }
        }
        for fp in self.board.footprints.iter().rev() {
            if let Some(d) = get_def(&fp.def_name) {
                for pad in &d.pads {
                    let (cx, cy) = geometry::pad_center(fp, pad);
                    if (wx - cx).hypot(wy - cy) <= pad.w.max(pad.h) / 2.0 + tol {
                        return Some(Sel::Fp(fp.id.clone()));
                    }
                }
            }
        }
        let mut best: Option<(f64, &str)> = None;
        for t in &self.board.tracks {
            let dist = geometry::point_segment_distance((wx, wy), (t.x1, t.y1), (t.x2, t.y2));
            if dist <= t.width / 2.0 + tol {
                let score = dist - if t.layer == self.current_layer { 0.3 } else { 0.0 };
                if best.map(|b| score < b.0).unwrap_or(true) {
                    best = Some((score, t.id.as_str()));
                }
            }
        }
        if let Some((_, id)) = best {
            return Some(Sel::Track(id.to_string()));
        }
        for fp in self.board.footprints.iter().rev() {
            let (x0, y0, x1, y1) = geometry::footprint_bbox(fp);
            if x0 - tol <= wx && wx <= x1 + tol && y0 - tol <= wy && wy <= y1 + tol {
                return Some(Sel::Fp(fp.id.clone()));
            }
        }
        None
    }

    pub fn hit_pad(&self, wx: f64, wy: f64) -> Option<PadHit> {
        let tol = 6.0 / self.canvas.zoom;
        for fp in self.board.footprints.iter().rev() {
            let Some(d) = get_def(&fp.def_name) else {
                continue;
            };
            for pad in &d.pads {
                let (cx, cy) = geometry::pad_center(fp, pad);
                if (wx - cx).hypot(wy - cy) <= pad.w.max(pad.h) / 2.0 + tol {
                    return Some(PadHit {
                        fp_id: fp.id.clone(),
                        pad_num: pad.num.clone(),
                        center: (cx, cy),
                        net: self.board.pad_net(&fp.id, &pad.num),
                        is_tht: pad.is_tht(),
                        side: fp.side.clone(),
                    });
                }
            }
        }
        None
    }

    pub fn hit_copper(&self, wx: f64, wy: f64, exclude: &[String]) -> Option<CopperHit> {
        let tol = 7.0 / self.canvas.zoom;
        if let Some(p) = self.hit_pad(wx, wy) {
            return Some(CopperHit {
                kind: CopperKind::Pad,
                id: p.fp_id,
                net: p.net,
                snap_pt: Some(p.center),
                is_tht: p.is_tht,
                side: p.side,
                layer: None,
            });
        }
        for v in self.board.vias.iter().rev() {
            if (wx - v.x).hypot(wy - v.y) <= v.diameter / 2.0 + tol {
                return Some(CopperHit {
                    kind: CopperKind::Via,
                    id: v.id.clone(),
                    net: v.net.clone(),
                    snap_pt: Some((v.x, v.y)),
                    is_tht: true,
                    side: String::new(),
                    layer: None,
                });
            }
        }
        let mut best: Option<(f64, &Track)> = None;
        for t in &self.board.tracks {
            if exclude.contains(&t.id) {
                continue;
            }
            let d = geometry::point_segment_distance((wx, wy), (t.x1, t.y1), (t.x2, t.y2));
            if d <= t.width / 2.0 + tol && best.map(|b| d < b.0).unwrap_or(true) {
                best = Some((d, t));
            }
        }
        if let Some((_, t)) = best {
            let ep_tol = tol.max(0.5);
            let d1 = (wx - t.x1).hypot(wy - t.y1);
            let d2 = (wx - t.x2).hypot(wy - t.y2);
            let sp = if d1 <= ep_tol {
                Some((t.x1, t.y1))
            } else if d2 <= ep_tol {
                Some((t.x2, t.y2))
            } else {
                None
            };
            return Some(CopperHit {
                kind: CopperKind::Track,
                id: t.id.clone(),
                net: t.net.clone(),
                snap_pt: sp,
                is_tht: false,
                side: String::new(),
                layer: Some(t.layer.clone()),
            });
        }
        None
    }

    // ------------------------------------------------------------ tool actions

    fn canvas_cursor_click(&mut self, wx: f64, wy: f64) {
        match self.tool {
            Tool::Route => self.route_click(wx, wy),
            Tool::Via => self.place_via_at(wx, wy),
            Tool::Net => self.net_click(wx, wy),
            Tool::OutlinePoly => self.outline_poly_click(wx, wy),
            Tool::Measure => self.measure_click(wx, wy),
            Tool::Place => self.place_footprint_at(wx, wy),
            _ => {}
        }
    }

    fn canvas_double_click(&mut self) {
        match self.tool {
            Tool::Route if self.canvas.route.is_some() => self.finish_route(),
            Tool::OutlinePoly if self.canvas.poly_pts.len() >= 3 => self.close_outline(),
            _ => {}
        }
    }

    pub fn finish_route(&mut self) {
        self.canvas.route = None;
    }

    pub fn canvas_cancel(&mut self) {
        match self.tool {
            Tool::Route => {
                if self.canvas.route.is_some() {
                    self.finish_route();
                } else {
                    self.activate_tool(Tool::Select);
                }
            }
            Tool::OutlinePoly => {
                self.canvas.poly_pts.clear();
            }
            Tool::OutlineRect => {
                self.canvas.rect_start = None;
            }
            Tool::Measure => {
                self.canvas.measure = None;
            }
            Tool::Place => {
                self.pending_def = None;
                self.activate_tool(Tool::Select);
            }
            _ => {
                if !self.selection.is_empty() {
                    self.set_selection(Vec::new());
                }
            }
        }
    }

    pub fn toggle_layer_action(&mut self) {
        if self.tool == Tool::Route && self.canvas.route.is_some() {
            let mut route = self.canvas.route.take().unwrap();
            let new_layer = if route.layer == "F.Cu" { "B.Cu" } else { "F.Cu" }.to_string();
            let (ax, ay) = route.anchor;
            let existing = self.board.vias.iter().any(|v| {
                (v.x - ax).abs() < 1e-3
                    && (v.y - ay).abs() < 1e-3
                    && v.net.as_deref() == Some(route.net.as_str())
            });
            if !existing {
                let net = Some(route.net.clone());
                let (d, dr) = (self.via_diameter, self.via_drill);
                self.apply_edit(|b| {
                    b.vias.push(Via {
                        id: new_id(),
                        x: ax,
                        y: ay,
                        diameter: d,
                        drill: dr,
                        net,
                    })
                });
            }
            route.layer = new_layer.clone();
            self.canvas.route = Some(route);
            self.set_current_layer(&new_layer);
        } else {
            let new_layer = if self.current_layer == "F.Cu" {
                "B.Cu"
            } else {
                "F.Cu"
            };
            self.set_current_layer(new_layer);
        }
    }

    fn route_click(&mut self, wx: f64, wy: f64) {
        if self.canvas.route.is_none() {
            let obj = self.hit_copper(wx, wy, &[]);
            if let Some(obj) = obj {
                let Some(net) = obj.net.clone() else {
                    self.set_status(self.t("That pad has no net — assign one first (Net tool or Nets panel)."));
                    return;
                };
                self.set_active_net(Some(net.clone()));
                let mut anchor = obj.snap_pt.unwrap_or((r4(wx), r4(wy)));
                match obj.kind {
                    CopperKind::Track => {
                        if let Some(l) = &obj.layer {
                            self.set_current_layer(l);
                        }
                        if let Some(sp) = obj.snap_pt {
                            anchor = sp;
                        }
                    }
                    CopperKind::Pad => {
                        if !obj.is_tht {
                            let l = if obj.side == "top" { "F.Cu" } else { "B.Cu" };
                            self.set_current_layer(l);
                        }
                    }
                    CopperKind::Via => {}
                }
                let layer = self.current_layer.clone();
                self.canvas.route = Some(RouteState {
                    net,
                    layer,
                    anchor,
                    created: Vec::new(),
                });
            } else {
                let Some(net) = self.active_net.clone() else {
                    self.set_status(self.t("Select a net in the Nets panel, or click a pad that has a net."));
                    return;
                };
                let anchor = self.snap(wx, wy);
                let layer = self.current_layer.clone();
                self.canvas.route = Some(RouteState {
                    net,
                    layer,
                    anchor,
                    created: Vec::new(),
                });
            }
            return;
        }
        let mut route = self.canvas.route.take().unwrap();
        let mut cur = self.snap(wx, wy);
        let target = self.hit_copper(wx, wy, &route.created);
        let mut finish = false;
        if let Some(t) = &target {
            if t.net.as_deref() == Some(route.net.as_str()) {
                if let Some(sp) = t.snap_pt {
                    cur = sp;
                }
                finish = true;
            }
        }
        let pts = route_points(route.anchor, cur);
        let mut added: Vec<String> = Vec::new();
        let snapshot = self.board.clone();
        let mut mutated = false;
        for w in pts.windows(2) {
            let (x1, y1) = w[0];
            let (x2, y2) = w[1];
            if (x2 - x1).hypot(y2 - y1) < 1e-6 {
                continue;
            }
            if !mutated {
                self.push_undo(snapshot.clone());
                mutated = true;
            }
            let t = Track {
                id: new_id(),
                layer: route.layer.clone(),
                width: self.track_width,
                x1: r4(x1),
                y1: r4(y1),
                x2: r4(x2),
                y2: r4(y2),
                net: Some(route.net.clone()),
            };
            added.push(t.id.clone());
            self.board.tracks.push(t);
        }
        if mutated {
            route.created.extend(added);
            self.invalidate_connectivity();
        }
        if finish {
            self.canvas.route = None;
        } else {
            route.anchor = cur;
            self.canvas.route = Some(route);
        }
    }

    fn place_via_at(&mut self, wx: f64, wy: f64) {
        let pt = self.snap(wx, wy);
        let net = self.active_net.clone();
        let (d, dr) = (self.via_diameter, self.via_drill);
        self.apply_edit(|b| {
            b.vias.push(Via {
                id: new_id(),
                x: pt.0,
                y: pt.1,
                diameter: d,
                drill: dr,
                net,
            })
        });
        if self.active_net.is_none() {
            self.set_status(self.t("Via placed without a net — select a net first to route through vias."));
        }
    }

    fn net_click(&mut self, wx: f64, wy: f64) {
        let Some(hit) = self.hit_pad(wx, wy) else {
            return;
        };
        let Some(active) = self.active_net.clone() else {
            self.set_status(self.t("Create or select a net in the Nets panel first."));
            return;
        };
        let current = self.board.pad_net(&hit.fp_id, &hit.pad_num);
        let net_name = self.board.net_name(Some(&active));
        let ref_name = self
            .board
            .footprint(&hit.fp_id)
            .map(|f| f.reference.clone())
            .unwrap_or_else(|| "?".to_string());
        if current.as_deref() == Some(active.as_str()) {
            self.apply_edit(|b| b.set_pad_net(&hit.fp_id, &hit.pad_num, None));
            self.set_status(self.tf("Removed {}.{} from {}", &[&ref_name, &hit.pad_num, &net_name]));
        } else {
            self.apply_edit(|b| b.set_pad_net(&hit.fp_id, &hit.pad_num, Some(&active)));
            self.set_status(self.tf("Assigned {}.{} to {}", &[&ref_name, &hit.pad_num, &net_name]));
        }
    }

    fn place_footprint_at(&mut self, wx: f64, wy: f64) {
        let Some(def_name) = self.pending_def.clone() else {
            return;
        };
        let Some(d) = get_def(&def_name) else {
            return;
        };
        let pt = self.snap(wx, wy);
        let reference = self.board.next_ref(&d.ref_prefix);
        let fp = make_footprint(
            &def_name,
            Some(&reference),
            pt.0,
            pt.1,
            self.canvas.place_rot,
            &self.canvas.place_side,
        );
        let label = format!("{} ({})", fp.reference, def_name);
        self.apply_edit(|b| b.footprints.push(fp));
        self.set_status(self.tf(
            "Placed {} at {}, {} mm",
            &[&label, &format!("{:.2}", pt.0), &format!("{:.2}", pt.1)],
        ));
    }

    fn outline_poly_click(&mut self, wx: f64, wy: f64) {
        let pt = self.snap(wx, wy);
        if self.canvas.poly_pts.len() >= 3 {
            let first = self.canvas.poly_pts[0];
            if (pt.0 - first.0).hypot(pt.1 - first.1) * self.canvas.zoom <= 10.0 {
                self.close_outline();
                return;
            }
        }
        if let Some(&last) = self.canvas.poly_pts.last() {
            if (last.0 - pt.0).abs() < 1e-9 && (last.1 - pt.1).abs() < 1e-9 {
                return;
            }
        }
        self.canvas.poly_pts.push(pt);
    }

    pub fn close_outline(&mut self) {
        if self.canvas.poly_pts.len() < 3 {
            return;
        }
        let pts: Vec<[f64; 2]> = self.canvas.poly_pts.iter().map(|&(x, y)| [x, y]).collect();
        self.apply_edit(|b| b.outline = pts);
        self.canvas.poly_pts.clear();
        self.activate_tool(Tool::Select);
    }

    fn measure_click(&mut self, wx: f64, wy: f64) {
        let pt = self.snap(wx, wy);
        match self.canvas.measure {
            None => self.canvas.measure = Some((pt, None)),
            Some((a, None)) => {
                self.canvas.measure = Some((a, Some(pt)));
                let d = (pt.0 - a.0).hypot(pt.1 - a.1);
                self.set_status(self.tf("Distance: {} mm", &[&format!("{:.3}", d)]));
            }
            Some(_) => {
                self.canvas.measure = Some((pt, None));
            }
        }
    }

    fn finish_band(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, shift: bool) {
        let (rx0, rx1) = (x0.min(x1), x0.max(x1));
        let (ry0, ry1) = (y0.min(y1), y0.max(y1));
        let mut found: Vec<Sel> = Vec::new();
        for fp in &self.board.footprints {
            let (fx0, fy0, fx1, fy1) = geometry::footprint_bbox(fp);
            if fx0 <= rx1 && fx1 >= rx0 && fy0 <= ry1 && fy1 >= ry0 {
                found.push(Sel::Fp(fp.id.clone()));
            }
        }
        for t in &self.board.tracks {
            if segment_intersects_rect((t.x1, t.y1), (t.x2, t.y2), rx0, ry0, rx1, ry1) {
                found.push(Sel::Track(t.id.clone()));
            }
        }
        for v in &self.board.vias {
            if rx0 <= v.x && v.x <= rx1 && ry0 <= v.y && v.y <= ry1 {
                found.push(Sel::Via(v.id.clone()));
            }
        }
        if shift {
            for item in found {
                if !self.selection.contains(&item) {
                    self.selection.push(item);
                }
            }
        } else {
            self.set_selection(found);
        }
    }

    fn canvas_drag_move(&mut self, wx: f64, wy: f64) {
        let Some(mut drag) = self.canvas.drag.take() else {
            return;
        };
        match &mut drag {
            DragOp::Move {
                start,
                snapshot,
                moved,
            } => {
                let g = if self.snap_enabled { self.grid_mm } else { 0.0 };
                let mut dx = wx - start.0;
                let mut dy = wy - start.1;
                if g > 0.0 {
                    dx = (dx / g).round() * g;
                    dy = (dy / g).round() * g;
                }
                let moved_now = dx.abs() > 1e-12 || dy.abs() > 1e-12;
                // always reset to the pre-drag snapshot: dragging the cursor back to the press
                // point snaps the movement delta to zero, which must also undo earlier frames
                self.board = snapshot.clone();
                if moved_now {
                    *moved = true;
                    let sel = self.selection.clone();
                    {
                        let board = &mut self.board;
                        for s in &sel {
                            match s {
                                Sel::Fp(id) => {
                                    if let Some(fp) = board.footprint_mut(id) {
                                        fp.x = r4(fp.x + dx);
                                        fp.y = r4(fp.y + dy);
                                    }
                                }
                                Sel::Track(id) => {
                                    if let Some(t) = board.track_mut(id) {
                                        t.x1 = r4(t.x1 + dx);
                                        t.y1 = r4(t.y1 + dy);
                                        t.x2 = r4(t.x2 + dx);
                                        t.y2 = r4(t.y2 + dy);
                                    }
                                }
                                Sel::Via(id) => {
                                    if let Some(v) = board.via_mut(id) {
                                        v.x = r4(v.x + dx);
                                        v.y = r4(v.y + dy);
                                    }
                                }
                                Sel::Vertex(i) => {
                                    if let Some(p) = board.outline.get_mut(*i) {
                                        p[0] = r4(p[0] + dx);
                                        p[1] = r4(p[1] + dy);
                                    }
                                }
                            }
                        }
                    }
                    self.drag_attached_tracks(snapshot, dx, dy);
                    self.invalidate_connectivity();
                }
            }
            DragOp::Band { x1, y1, .. } => {
                *x1 = wx;
                *y1 = wy;
            }
        }
        self.canvas.drag = Some(drag);
    }

    fn canvas_drag_stop(&mut self) {
        let Some(drag) = self.canvas.drag.take() else {
            return;
        };
        match drag {
            DragOp::Move {
                moved, snapshot, ..
            } => {
                if moved {
                    self.push_undo(snapshot);
                    self.invalidate_connectivity();
                }
            }
            DragOp::Band {
                x0,
                y0,
                x1,
                y1,
                shift,
            } => {
                let bw = (x1 - x0).abs() * self.canvas.zoom;
                let bh = (y1 - y0).abs() * self.canvas.zoom;
                if bw > 3.0 || bh > 3.0 {
                    self.finish_band(x0, y0, x1, y1, shift);
                }
            }
        }
    }

    // ------------------------------------------------------------ egui canvas

    pub fn canvas_ui(&mut self, ui: &mut Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        self.canvas.rect = response.rect;
        if self.canvas.needs_fit {
            self.canvas.needs_fit = false;
            self.fit_view();
        }

        // pan with middle mouse button
        let (middle_down, middle_pressed, ptr_delta) = ui.input(|i| {
            (
                i.pointer.middle_down(),
                i.pointer.button_pressed(PointerButton::Middle),
                i.pointer.delta(),
            )
        });
        if middle_pressed && response.hovered() {
            self.canvas.panning = true;
        }
        if !middle_down {
            self.canvas.panning = false;
        }
        if self.canvas.panning && ptr_delta != Vec2::ZERO {
            self.canvas.cx -= ptr_delta.x as f64 / self.canvas.zoom;
            self.canvas.cy += ptr_delta.y as f64 / self.canvas.zoom;
        }

        if let Some(pos) = response.hover_pos() {
            self.canvas.cursor = self.s2w(pos);
        }

        // wheel / pinch zoom
        if response.hovered() && !self.canvas.panning {
            let (scroll, zoom_delta) =
                ui.input(|i| (i.raw_scroll_delta.y, i.zoom_delta()));
            if let Some(pos) = response.hover_pos() {
                if (zoom_delta - 1.0).abs() > 1e-4 {
                    self.zoom_at(pos, zoom_delta as f64);
                } else if scroll.abs() > 0.0 {
                    self.zoom_at(pos, (scroll as f64 * 0.0025).exp());
                }
            }
        }

        let shift = ui.input(|i| i.modifiers.shift);
        if !self.canvas.panning {
            match self.tool {
                Tool::Select => self.canvas_select_tool(&response, shift, ui),
                Tool::OutlineRect => self.canvas_outline_rect_tool(&response, ui),
                _ => {
                    if response.clicked() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            // egui treats any two clicks within 0.3 s as a double-click,
                            // even far apart; require the clicks to be on the same spot.
                            let same_spot = self
                                .canvas
                                .last_click_pos
                                .map(|p| p.distance(pos) <= 6.0)
                                .unwrap_or(false);
                            self.canvas.last_click_pos = Some(pos);
                            let (wx, wy) = self.s2w(pos);
                            self.canvas_cursor_click(wx, wy);
                            if same_spot && response.double_clicked() {
                                self.canvas_double_click();
                            }
                        }
                    }
                }
            }
            if response.secondary_clicked() {
                self.canvas_cancel();
            }
        }

        self.paint_canvas(&painter, response.rect);
    }

    fn canvas_select_tool(&mut self, response: &Response, shift: bool, ui: &Ui) {
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let (wx, wy) = self.s2w(pos);
                let hit = self.hit_test(wx, wy);
                if shift {
                    if let Some(h) = hit {
                        if let Some(idx) = self.selection.iter().position(|s| *s == h) {
                            self.selection.remove(idx);
                        } else {
                            self.selection.push(h);
                        }
                    }
                } else {
                    match hit {
                        Some(h) => self.set_selection(vec![h]),
                        None => self.set_selection(Vec::new()),
                    }
                }
            }
        }

        if response.drag_started_by(PointerButton::Primary) {
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or_else(|| response.interact_pointer_pos());
            if let Some(opos) = origin {
                let (wx, wy) = self.s2w(opos);
                let hit = self.hit_test(wx, wy);
                match hit {
                    Some(h) => {
                        if shift {
                            if let Some(idx) = self.selection.iter().position(|s| *s == h) {
                                self.selection.remove(idx);
                            } else {
                                self.selection.push(h);
                            }
                            self.canvas.drag = None;
                        } else {
                            let was_selected = self.selection.contains(&h);
                            let is_vertex = matches!(h, Sel::Vertex(_));
                            if !was_selected {
                                self.set_selection(vec![h]);
                            }
                            if is_vertex && !was_selected {
                                self.canvas.drag = None;
                            } else {
                                self.canvas.drag = Some(DragOp::Move {
                                    start: (wx, wy),
                                    snapshot: self.board.clone(),
                                    moved: false,
                                });
                            }
                        }
                    }
                    None => {
                        if !shift {
                            self.set_selection(Vec::new());
                        }
                        self.canvas.drag = Some(DragOp::Band {
                            x0: wx,
                            y0: wy,
                            x1: wx,
                            y1: wy,
                            shift,
                        });
                    }
                }
            }
        }

        if response.dragged_by(PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let (wx, wy) = self.s2w(pos);
                self.canvas_drag_move(wx, wy);
            }
        }

        if response.drag_stopped_by(PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let (wx, wy) = self.s2w(pos);
                self.canvas_drag_move(wx, wy);
            }
            self.canvas_drag_stop();
        }
    }

    fn canvas_outline_rect_tool(&mut self, response: &Response, ui: &Ui) {
        if response.drag_started_by(PointerButton::Primary) {
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or_else(|| response.interact_pointer_pos());
            if let Some(opos) = origin {
                let (wx, wy) = self.s2w(opos);
                self.canvas.rect_start = Some(self.snap(wx, wy));
            }
        }
        if response.drag_stopped_by(PointerButton::Primary) {
            if let Some(a) = self.canvas.rect_start.take() {
                let raw = response
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.interact_pos()))
                    .map(|p| self.s2w(p))
                    .unwrap_or(self.canvas.cursor);
                let b = self.snap(raw.0, raw.1);
                let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
                let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
                if x1 - x0 > 0.5 && y1 - y0 > 0.5 {
                    let outline: Vec<[f64; 2]> = geometry::rect_polygon(x0, y0, x1, y1)
                        .into_iter()
                        .map(|(x, y)| [x, y])
                        .collect();
                    self.apply_edit(|b| b.outline = outline);
                    self.activate_tool(Tool::Select);
                }
            }
        }
    }

    // ------------------------------------------------------------ painting

    pub fn paint_canvas(&mut self, painter: &Painter, rect: Rect) {
        let p = painter.with_clip_rect(rect);
        p.rect_filled(rect, 0.0, CANVAS_BG);
        self.draw_grid(&p, rect);

        if self.board.outline.len() >= 3 {
            let pts: Vec<Pos2> = self
                .board
                .outline
                .iter()
                .map(|q| self.w2s(q[0], q[1]))
                .collect();
            p.add(Shape::convex_polygon(pts, BOARD_FILL, Stroke::NONE));
        }
        if self.layer_visible[1] {
            self.draw_copper(&p, "B.Cu");
        }
        if self.layer_visible[0] {
            self.draw_copper(&p, "F.Cu");
        }
        self.draw_pads(&p);
        self.draw_vias(&p);
        if self.layer_visible[2] {
            self.draw_silk(&p);
        }
        if self.layer_visible[3] {
            self.draw_outline(&p);
        }
        if self.show_ratsnest {
            let lines = self.ratsnest().clone();
            self.draw_ratsnest(&p, &lines);
        }
        self.draw_highlights(&p);
        self.draw_drc(&p);
        self.draw_preview(&p);
    }

    fn draw_grid(&self, p: &Painter, rect: Rect) {
        let mut step = GRID_STEPS[GRID_STEPS.len() - 1];
        for s in GRID_STEPS {
            if s * self.canvas.zoom >= 11.0 {
                step = s;
                break;
            }
        }
        let (x0, y_top) = self.s2w(rect.left_top());
        let (x1, y_bottom) = self.s2w(rect.right_bottom());
        let minor = Stroke::new(1.0_f32, GRID_MINOR);
        let mut gx = (x0 / step).floor() * step;
        let mut guard = 0;
        while gx <= x1 + step && guard < 4000 {
            let sx = self.w2s(gx, 0.0).x;
            p.line_segment(
                [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                minor,
            );
            gx += step;
            guard += 1;
        }
        let mut gy = (y_bottom / step).floor() * step;
        guard = 0;
        while gy <= y_top + step && guard < 4000 {
            let sy = self.w2s(0.0, gy).y;
            p.line_segment(
                [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                minor,
            );
            gy += step;
            guard += 1;
        }
        let axis = Stroke::new(1.2_f32, GRID_AXIS);
        let o = self.w2s(0.0, 0.0);
        p.line_segment(
            [Pos2::new(o.x, rect.top()), Pos2::new(o.x, rect.bottom())],
            axis,
        );
        p.line_segment(
            [Pos2::new(rect.left(), o.y), Pos2::new(rect.right(), o.y)],
            axis,
        );
    }

    fn draw_copper(&self, p: &Painter, layer: &str) {
        let color = layer_color(layer);
        for t in &self.board.tracks {
            if t.layer != layer {
                continue;
            }
            let active = self.active_net.is_some() && self.active_net == t.net;
            let c = if active { lighten(color, 0.35) } else { color };
            let a = self.w2s(t.x1, t.y1);
            let b = self.w2s(t.x2, t.y2);
            let w = (t.width * self.canvas.zoom).max(1.6) as f32;
            p.line_segment([a, b], Stroke::new(w, c));
            p.circle_filled(a, w / 2.0, c);
            p.circle_filled(b, w / 2.0, c);
        }
    }

    fn draw_pads(&self, p: &Painter) {
        for fp in &self.board.footprints {
            let Some(d) = get_def(&fp.def_name) else {
                continue;
            };
            let bottom = fp.side == "bottom";
            for pad in &d.pads {
                let poly = geometry::pad_world_polygon(fp, pad);
                let pts: Vec<Pos2> = poly.iter().map(|&(x, y)| self.w2s(x, y)).collect();
                p.add(Shape::convex_polygon(
                    pts.clone(),
                    if bottom { PAD_COLOR_BOTTOM } else { PAD_COLOR },
                    Stroke::new(1.0_f32, PAD_OUTLINE),
                ));
                if let Some(active) = &self.active_net {
                    if self.board.pad_net(&fp.id, &pad.num).as_deref() == Some(active.as_str()) {
                        p.add(Shape::closed_line(pts, Stroke::new(2.0_f32, HIGHLIGHT)));
                    }
                }
                if pad.drill > 0.0 {
                    let (cx, cy) = geometry::pad_center(fp, pad);
                    let r = (pad.drill / 2.0 * self.canvas.zoom) as f32;
                    if r >= 0.8 {
                        p.circle_filled(self.w2s(cx, cy), r, HOLE_COLOR);
                    }
                }
            }
        }
    }

    fn draw_vias(&self, p: &Painter) {
        for v in &self.board.vias {
            let c = self.w2s(v.x, v.y);
            let r = (v.diameter / 2.0 * self.canvas.zoom).max(2.0) as f32;
            p.circle_filled(c, r, VIA_COLOR);
            let active = self.active_net.is_some() && self.active_net == v.net;
            let oc = if active { Color32::WHITE } else { VIA_OUTLINE };
            p.circle_stroke(c, r, Stroke::new(1.4_f32, oc));
            let hr = (v.drill / 2.0 * self.canvas.zoom) as f32;
            if hr >= 0.6 {
                p.circle_filled(c, hr, HOLE_COLOR);
            }
        }
    }

    fn draw_silk(&self, p: &Painter) {
        let lw = (0.12 * self.canvas.zoom).max(1.0) as f32;
        for fp in &self.board.footprints {
            for (x1, y1, x2, y2) in geometry::footprint_silk_world(fp) {
                p.line_segment(
                    [self.w2s(x1, y1), self.w2s(x2, y2)],
                    Stroke::new(lw, F_SILK),
                );
            }
        }
    }

    fn draw_outline(&self, p: &Painter) {
        let outline = &self.board.outline;
        if outline.len() < 2 {
            return;
        }
        let pts: Vec<Pos2> = outline.iter().map(|q| self.w2s(q[0], q[1])).collect();
        p.add(Shape::closed_line(pts, Stroke::new(2.0_f32, EDGE_CUTS)));
        for (i, q) in outline.iter().enumerate() {
            if self.selection.contains(&Sel::Vertex(i)) {
                let c = self.w2s(q[0], q[1]);
                p.circle_filled(c, 5.0, SELECT_COLOR);
                p.circle_stroke(c, 5.0, Stroke::new(1.5_f32, Color32::WHITE));
            }
        }
    }

    fn draw_ratsnest(&self, p: &Painter, lines: &[(String, Pt, Pt)]) {
        for (nid, a, b) in lines {
            let is_active = self.active_net.as_deref() == Some(nid.as_str());
            p.line_segment(
                [self.w2s(a.0, a.1), self.w2s(b.0, b.1)],
                Stroke::new(
                    if is_active { 1.6_f32 } else { 1.0_f32 },
                    if is_active { RATSNEST_ACTIVE } else { RATSNEST },
                ),
            );
        }
    }

    fn draw_highlights(&self, p: &Painter) {
        let z = self.canvas.zoom;
        for s in &self.selection {
            match s {
                Sel::Fp(id) => {
                    let Some(fp) = self.board.footprint(id) else {
                        continue;
                    };
                    let (x0, y0, x1, y1) = geometry::footprint_bbox(fp);
                    let r = Rect::from_two_pos(self.w2s(x0, y1), self.w2s(x1, y0)).expand(3.0);
                    dashed_rect(
                        p,
                        r.left_top(),
                        r.right_bottom(),
                        Stroke::new(1.6_f32, SELECT_COLOR),
                        5.0,
                        3.0,
                    );
                }
                Sel::Track(id) => {
                    let Some(t) = self.board.track(id) else {
                        continue;
                    };
                    let a = self.w2s(t.x1, t.y1);
                    let b = self.w2s(t.x2, t.y2);
                    let w = (t.width * z + 4.0).max(2.0) as f32;
                    let halo = Color32::from_rgba_unmultiplied(255, 255, 255, 120);
                    p.line_segment([a, b], Stroke::new(w, halo));
                    p.circle_filled(a, w / 2.0, halo);
                    p.circle_filled(b, w / 2.0, halo);
                    for c in [a, b] {
                        p.circle_filled(c, 3.2, SELECT_COLOR);
                        p.circle_stroke(c, 3.2, Stroke::new(1.0_f32, Color32::WHITE));
                    }
                }
                Sel::Via(id) => {
                    let Some(v) = self.board.via(id) else {
                        continue;
                    };
                    let c = self.w2s(v.x, v.y);
                    let r = (v.diameter / 2.0 * z).max(3.0) as f32 + 3.0;
                    p.circle_stroke(c, r, Stroke::new(2.0_f32, SELECT_COLOR));
                }
                Sel::Vertex(_) => {}
            }
        }
    }

    fn draw_drc(&self, p: &Painter) {
        let Some(issues) = &self.drc_issues else {
            return;
        };
        for issue in issues {
            let c = self.w2s(issue.x, issue.y);
            let color = match issue.severity {
                Severity::Error => DRC_ERROR,
                Severity::Warning => DRC_WARN,
            };
            p.circle_stroke(c, 9.0, Stroke::new(2.0_f32, color));
            p.line_segment(
                [c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)],
                Stroke::new(2.0_f32, color),
            );
            p.line_segment(
                [c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)],
                Stroke::new(2.0_f32, color),
            );
        }
    }

    fn draw_ghost(&self, p: &Painter, fp: &Footprint, color: Color32) {
        let Some(d) = get_def(&fp.def_name) else {
            return;
        };
        let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 150);
        let edge = lighten(color, 0.4);
        for pad in &d.pads {
            let poly = geometry::pad_world_polygon(fp, pad);
            let pts: Vec<Pos2> = poly.iter().map(|&(x, y)| self.w2s(x, y)).collect();
            p.add(Shape::convex_polygon(
                pts,
                fill,
                Stroke::new(1.0_f32, edge),
            ));
            if pad.drill > 0.0 {
                let (cx, cy) = geometry::pad_center(fp, pad);
                let r = (pad.drill / 2.0 * self.canvas.zoom) as f32;
                p.circle_filled(self.w2s(cx, cy), r, HOLE_COLOR);
            }
        }
        for (x1, y1, x2, y2) in geometry::footprint_silk_world(fp) {
            p.line_segment(
                [self.w2s(x1, y1), self.w2s(x2, y2)],
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(230, 235, 240, 200)),
            );
        }
        let (x0, y0, x1, y1) = geometry::footprint_bbox(fp);
        let r = Rect::from_two_pos(self.w2s(x0, y1), self.w2s(x1, y0)).expand(2.0);
        dashed_rect(
            p,
            r.left_top(),
            r.right_bottom(),
            Stroke::new(1.2_f32, color),
            5.0,
            4.0,
        );
    }

    fn draw_label(&self, p: &Painter, wx: f64, wy: f64, text: &str, color: Color32) {
        let s = self.w2s(wx, wy);
        p.text(
            s + Vec2::new(12.0, -10.0),
            Align2::LEFT_BOTTOM,
            text,
            FontId::proportional(12.0),
            color,
        );
    }

    fn draw_preview(&self, p: &Painter) {
        let cur = self.snap(self.canvas.cursor.0, self.canvas.cursor.1);
        let z = self.canvas.zoom;

        if let (Tool::Place, Some(def_name)) = (self.tool, &self.pending_def) {
            if let Some(d) = get_def(def_name) {
                let ghost = Footprint {
                    id: "ghost".to_string(),
                    def_name: def_name.clone(),
                    reference: self.board.next_ref(&d.ref_prefix),
                    value: String::new(),
                    x: cur.0,
                    y: cur.1,
                    rotation: self.canvas.place_rot,
                    side: self.canvas.place_side.clone(),
                };
                self.draw_ghost(p, &ghost, SELECT_COLOR);
                self.draw_label(
                    p,
                    cur.0,
                    cur.1,
                    &format!("{}  ({})", ghost.reference, def_name),
                    PREVIEW_TEXT,
                );
            }
        }

        if let (Tool::Route, Some(route)) = (self.tool, &self.canvas.route) {
            let color = layer_color(&route.layer);
            let pts = route_points(route.anchor, cur);
            let stroke_color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 190);
            let lw = (self.track_width * z).max(2.0) as f32;
            for w in pts.windows(2) {
                let a = self.w2s(w[0].0, w[0].1);
                let b = self.w2s(w[1].0, w[1].1);
                p.line_segment([a, b], Stroke::new(lw, stroke_color));
                p.circle_filled(a, lw / 2.0, stroke_color);
                p.circle_filled(b, lw / 2.0, stroke_color);
            }
            for &(x, y) in &pts[..pts.len().saturating_sub(1)] {
                p.circle_filled(self.w2s(x, y), 3.0, Color32::WHITE);
            }
            let c = self.w2s(cur.0, cur.1);
            p.circle_stroke(c, 4.0, Stroke::new(1.5_f32, Color32::WHITE));
            self.draw_label(p, cur.0, cur.1, &route.layer, color);
            let target = self.hit_copper(self.canvas.cursor.0, self.canvas.cursor.1, &route.created);
            if let Some(t) = target {
                if t.net.as_deref() == Some(route.net.as_str())
                    && matches!(t.kind, CopperKind::Pad)
                {
                    if let Some(sp) = t.snap_pt {
                        p.circle_stroke(self.w2s(sp.0, sp.1), 7.0, Stroke::new(2.0_f32, Color32::WHITE));
                    }
                }
            }
        }

        if self.tool == Tool::OutlineRect {
            if let Some(a) = self.canvas.rect_start {
                let b = cur;
                let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
                let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
                let r = Rect::from_two_pos(self.w2s(x0, y1), self.w2s(x1, y0));
                dashed_rect(
                    p,
                    r.left_top(),
                    r.right_bottom(),
                    Stroke::new(1.8_f32, EDGE_CUTS),
                    6.0,
                    4.0,
                );
                self.draw_label(
                    p,
                    b.0,
                    b.1,
                    &format!("{:.2} x {:.2} mm", x1 - x0, y1 - y0),
                    PREVIEW_TEXT,
                );
            }
        }

        if self.tool == Tool::OutlinePoly && !self.canvas.poly_pts.is_empty() {
            let mut pts = self.canvas.poly_pts.clone();
            pts.push(cur);
            for w in pts.windows(2) {
                p.line_segment(
                    [self.w2s(w[0].0, w[0].1), self.w2s(w[1].0, w[1].1)],
                    Stroke::new(1.8_f32, EDGE_CUTS),
                );
            }
            let last = pts[pts.len() - 1];
            let first = pts[0];
            p.extend(Shape::dashed_line(
                &[self.w2s(last.0, last.1), self.w2s(first.0, first.1)],
                Stroke::new(1.2_f32, EDGE_CUTS),
                6.0,
                4.0,
            ));
            for &(x, y) in &pts {
                p.circle_filled(self.w2s(x, y), 3.0, EDGE_CUTS);
            }
        }

        if self.tool == Tool::Via {
            let r = (self.via_diameter / 2.0 * z).max(2.0) as f32;
            let c = self.w2s(cur.0, cur.1);
            p.circle_filled(
                c,
                r,
                Color32::from_rgba_unmultiplied(VIA_COLOR.r(), VIA_COLOR.g(), VIA_COLOR.b(), 170),
            );
            p.circle_stroke(c, r, Stroke::new(1.5_f32, Color32::WHITE));
            let hr = (self.via_drill / 2.0 * z) as f32;
            p.circle_filled(c, hr, HOLE_COLOR);
        }

        if self.tool == Tool::Measure {
            if let Some((a, b_opt)) = self.canvas.measure {
                let b = b_opt.unwrap_or(cur);
                p.line_segment(
                    [self.w2s(a.0, a.1), self.w2s(b.0, b.1)],
                    Stroke::new(1.6_f32, MEASURE_COLOR),
                );
                for pt in [a, b] {
                    p.circle_filled(self.w2s(pt.0, pt.1), 3.5, MEASURE_COLOR);
                }
                let dist = (b.0 - a.0).hypot(b.1 - a.1);
                self.draw_label(
                    p,
                    (a.0 + b.0) / 2.0,
                    (a.1 + b.1) / 2.0,
                    &format!("{:.3} mm", dist),
                    MEASURE_COLOR,
                );
            }
        }

        if let Some(DragOp::Band {
            x0, y0, x1, y1, ..
        }) = &self.canvas.drag
        {
            let r = Rect::from_two_pos(self.w2s(*x0, *y1), self.w2s(*x1, *y0));
            p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(89, 167, 255, 28));
            dashed_rect(
                p,
                r.left_top(),
                r.right_bottom(),
                Stroke::new(1.2_f32, SELECT_COLOR),
                5.0,
                4.0,
            );
        }
    }

    // ------------------------------------------------------------ preview widgets

    pub fn paint_footprint_preview(
        painter: &Painter,
        rect: Rect,
        def_name: Option<&str>,
        lang: crate::i18n::Lang,
    ) {
        painter.rect_filled(rect, 6.0, CANVAS_BG);
        let Some(name) = def_name else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                crate::i18n::t(lang, "Select a footprint"),
                FontId::proportional(12.0),
                Color32::from_rgb(0x7a, 0x82, 0x8c),
            );
            return;
        };
        let Some(d) = get_def(name) else { return };
        let fp = Footprint {
            id: "preview".to_string(),
            def_name: name.to_string(),
            reference: String::new(),
            value: String::new(),
            x: 0.0,
            y: 0.0,
            rotation: 0,
            side: "top".to_string(),
        };
        let (x0, y0, x1, y1) = geometry::footprint_bbox(&fp);
        let bw = (x1 - x0).max(0.1);
        let bh = (y1 - y0).max(0.1);
        let s = (((rect.width() - 24.0) as f64 / bw).min((rect.height() - 24.0) as f64 / bh)).max(0.01);
        let cx = (x0 + x1) / 2.0;
        let cy = (y0 + y1) / 2.0;
        let w2s = |x: f64, y: f64| -> Pos2 {
            Pos2::new(
                rect.center().x + ((x - cx) * s) as f32,
                rect.center().y - ((y - cy) * s) as f32,
            )
        };
        for pad in &d.pads {
            let poly = geometry::pad_world_polygon(&fp, pad);
            let pts: Vec<Pos2> = poly.iter().map(|&(x, y)| w2s(x, y)).collect();
            painter.add(Shape::convex_polygon(
                pts,
                PAD_COLOR,
                Stroke::new(1.0_f32, PAD_OUTLINE),
            ));
            if pad.drill > 0.0 {
                let (px, py) = geometry::pad_center(&fp, pad);
                let r = (pad.drill / 2.0 * s).max(1.0) as f32;
                painter.circle_filled(w2s(px, py), r, CANVAS_BG);
            }
        }
        for (sx1, sy1, sx2, sy2) in geometry::footprint_silk_world(&fp) {
            painter.line_segment(
                [w2s(sx1, sy1), w2s(sx2, sy2)],
                Stroke::new(1.2_f32, F_SILK),
            );
        }
        for pad in &d.pads {
            let (px, py) = geometry::pad_center(&fp, pad);
            painter.text(
                w2s(px, py),
                Align2::CENTER_CENTER,
                &pad.num,
                FontId::proportional(9.5),
                Color32::from_rgb(0xaa, 0xb2, 0xbc),
            );
        }
    }

    pub fn paint_board_mini(painter: &Painter, rect: Rect, board: &Board) {
        painter.rect_filled(rect, 6.0, CANVAS_BG);
        let (x0, y0, x1, y1) = board.bbox();
        let bw = (x1 - x0).max(1.0);
        let bh = (y1 - y0).max(1.0);
        let s = (((rect.width() - 20.0) as f64 / bw).min((rect.height() - 20.0) as f64 / bh)).max(0.01);
        let cx = (x0 + x1) / 2.0;
        let cy = (y0 + y1) / 2.0;
        let w2s = |x: f64, y: f64| -> Pos2 {
            Pos2::new(
                rect.center().x + ((x - cx) * s) as f32,
                rect.center().y - ((y - cy) * s) as f32,
            )
        };
        if board.outline.len() >= 3 {
            let pts: Vec<Pos2> = board.outline.iter().map(|q| w2s(q[0], q[1])).collect();
            painter.add(Shape::convex_polygon(pts, BOARD_FILL, Stroke::NONE));
        }
        for (layer, color) in [("B.Cu", B_CU), ("F.Cu", F_CU)] {
            for t in &board.tracks {
                if t.layer != layer {
                    continue;
                }
                let w = (t.width * s).max(1.4) as f32;
                painter.line_segment(
                    [w2s(t.x1, t.y1), w2s(t.x2, t.y2)],
                    Stroke::new(w, color),
                );
            }
        }
        for fp in &board.footprints {
            let Some(d) = get_def(&fp.def_name) else {
                continue;
            };
            for pad in &d.pads {
                let poly = geometry::pad_world_polygon(fp, pad);
                let pts: Vec<Pos2> = poly.iter().map(|&(x, y)| w2s(x, y)).collect();
                painter.add(Shape::convex_polygon(
                    pts,
                    if fp.side == "bottom" {
                        PAD_COLOR_BOTTOM
                    } else {
                        PAD_COLOR
                    },
                    Stroke::new(0.8_f32, PAD_OUTLINE),
                ));
            }
        }
        for v in &board.vias {
            painter.circle_filled(
                w2s(v.x, v.y),
                (v.diameter / 2.0 * s).max(1.2) as f32,
                VIA_COLOR,
            );
        }
        if board.outline.len() >= 2 {
            let pts: Vec<Pos2> = board.outline.iter().map(|q| w2s(q[0], q[1])).collect();
            painter.add(Shape::closed_line(pts, Stroke::new(1.4_f32, EDGE_CUTS)));
        }
    }
}
