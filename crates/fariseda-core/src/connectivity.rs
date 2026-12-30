//! Copper connectivity: components, ratsnest, shorts, open nets.

use std::collections::{BTreeMap, HashMap};

use crate::geometry::{self, Pt};
use crate::library::get_def;
use crate::model::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Pad,
    Track,
    Via,
}

#[derive(Clone, Debug)]
pub struct CopperItem {
    pub key: String,
    pub kind: ItemKind,
    pub layers: &'static [&'static str],
    pub net: Option<String>,
    pub geom: Vec<Pt>,
    pub center: Pt,
    pub fp_id: Option<String>,
    pub pad_num: Option<String>,
}

const BOTH: &[&str] = &["F.Cu", "B.Cu"];
const TOP: &[&str] = &["F.Cu"];
const BOTTOM: &[&str] = &["B.Cu"];

pub struct Connectivity {
    pub items: Vec<CopperItem>,
    pub component_of: HashMap<String, usize>,
    /// (root, item indices) in deterministic root order.
    pub groups: Vec<(usize, Vec<usize>)>,
}

impl Connectivity {
    pub fn comp(&self, key: &str) -> Option<usize> {
        self.component_of.get(key).copied()
    }
    pub fn group(&self, root: usize) -> Option<&[usize]> {
        self.groups
            .iter()
            .find(|(r, _)| *r == root)
            .map(|(_, v)| v.as_slice())
    }
}

pub fn build_items(board: &Board) -> Vec<CopperItem> {
    let mut items = Vec::new();
    for fp in &board.footprints {
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        for pad in &d.pads {
            let layers = if pad.is_tht() {
                BOTH
            } else if fp.is_bottom() {
                BOTTOM
            } else {
                TOP
            };
            items.push(CopperItem {
                key: format!("pad:{}:{}", fp.id, pad.num),
                kind: ItemKind::Pad,
                layers,
                net: board.pad_net(&fp.id, &pad.num),
                geom: geometry::pad_world_polygon(fp, pad),
                center: geometry::pad_center(fp, pad),
                fp_id: Some(fp.id.clone()),
                pad_num: Some(pad.num.clone()),
            });
        }
    }
    for t in &board.tracks {
        items.push(CopperItem {
            key: format!("track:{}", t.id),
            kind: ItemKind::Track,
            layers: if t.layer == "B.Cu" { BOTTOM } else { TOP },
            net: t.net.clone(),
            geom: geometry::track_polygon(t),
            center: ((t.x1 + t.x2) / 2.0, (t.y1 + t.y2) / 2.0),
            fp_id: None,
            pad_num: None,
        });
    }
    for v in &board.vias {
        items.push(CopperItem {
            key: format!("via:{}", v.id),
            kind: ItemKind::Via,
            layers: BOTH,
            net: v.net.clone(),
            geom: geometry::via_polygon(v),
            center: (v.x, v.y),
            fp_id: None,
            pad_num: None,
        });
    }
    items
}

fn layers_intersect(a: &[&str], b: &[&str]) -> bool {
    a.iter().any(|l| b.contains(l))
}

fn touching(a: &CopperItem, b: &CopperItem) -> bool {
    if !layers_intersect(a.layers, b.layers) {
        return false;
    }
    geometry::convex_distance(&a.geom, &b.geom) <= 1e-3
}

pub fn analyze(board: &Board) -> Connectivity {
    let items = build_items(board);
    let n = items.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for i in 0..n {
        for j in (i + 1)..n {
            if touching(&items[i], &items[j]) {
                let ri = find(&mut parent, i);
                let rj = find(&mut parent, j);
                if ri != rj {
                    parent[rj] = ri;
                }
            }
        }
    }
    let mut component_of = HashMap::new();
    let mut buckets: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let root = find(&mut parent, i);
        component_of.insert(items[i].key.clone(), root);
        buckets.entry(root).or_default().push(i);
    }
    let groups = buckets.into_iter().collect();
    Connectivity {
        items,
        component_of,
        groups,
    }
}

/// Group the net's pad centers by electrical component.
pub fn pad_groups_for_net(board: &Board, net_id: &str, conn: &Connectivity) -> Vec<Vec<Pt>> {
    let Some(net) = board.net(Some(net_id)) else {
        return Vec::new();
    };
    let mut buckets: BTreeMap<usize, Vec<Pt>> = BTreeMap::new();
    for (fp_id, num) in &net.pads {
        let Some(fp) = board.footprint(fp_id) else {
            continue;
        };
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        let Some(pad) = d.pads.iter().find(|p| &p.num == num) else {
            continue;
        };
        let key = format!("pad:{fp_id}:{num}");
        if let Some(c) = conn.comp(&key) {
            buckets
                .entry(c)
                .or_default()
                .push(geometry::pad_center(fp, pad));
        }
    }
    buckets.into_values().collect()
}

/// Ratline segments (net_id, start, end) linking unconnected pad groups.
pub fn ratsnest(board: &Board, conn: &Connectivity) -> Vec<(String, Pt, Pt)> {
    let mut lines = Vec::new();
    for net in &board.nets {
        let groups = pad_groups_for_net(board, &net.id, conn);
        if groups.len() <= 1 {
            continue;
        }
        let mut connected: Vec<&Vec<Pt>> = vec![&groups[0]];
        let mut remaining: Vec<usize> = (1..groups.len()).collect();
        while !remaining.is_empty() {
            let mut best: Option<(f64, Pt, Pt, usize)> = None;
            for a_pts in &connected {
                for &gi in &remaining {
                    for &pa in a_pts.iter() {
                        for &pb in &groups[gi] {
                            let d = (pa.0 - pb.0).powi(2) + (pa.1 - pb.1).powi(2);
                            if best.map_or(true, |b| d < b.0) {
                                best = Some((d, pa, pb, gi));
                            }
                        }
                    }
                }
            }
            let Some((_, pa, pb, gi)) = best else {
                break;
            };
            lines.push((net.id.clone(), pa, pb));
            connected.push(&groups[gi]);
            remaining.retain(|&r| r != gi);
        }
    }
    lines
}

/// Components that electrically join two or more different nets: (sorted net ids, item indices).
pub fn find_shorts(conn: &Connectivity) -> Vec<(Vec<String>, Vec<usize>)> {
    let mut out = Vec::new();
    for (_, idxs) in &conn.groups {
        let nets: std::collections::BTreeSet<String> = idxs
            .iter()
            .filter_map(|&i| conn.items[i].net.clone())
            .collect();
        if nets.len() >= 2 {
            out.push((nets.into_iter().collect(), idxs.clone()));
        }
    }
    out
}

/// Nets whose pads are not all in one component: (net_id, pad_group_count).
pub fn open_nets(board: &Board, conn: &Connectivity) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for net in &board.nets {
        let groups = pad_groups_for_net(board, &net.id, conn);
        if groups.len() > 1 {
            out.push((net.id.clone(), groups.len()));
        }
    }
    out
}
