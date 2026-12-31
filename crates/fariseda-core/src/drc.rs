//! Design rule checks for FarisEDA.

use crate::connectivity::{self, CopperItem, ItemKind};
use crate::geometry;
use crate::library::get_def;
use crate::model::Board;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// A copper object referenced by an issue (used for localized messages in the UI).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrcItem {
    Pad { reference: String, pad: String },
    Track,
    Via,
}

/// Structured issue data so the UI can render the message in any language.
#[derive(Clone, Debug, PartialEq)]
pub enum IssueDetail {
    TrackWidth { width: f64, min: f64 },
    ViaDrill { drill: f64, min: f64 },
    PadDrill { reference: String, pad: String, drill: f64, min: f64 },
    NoOutline,
    OutsideOutline,
    EdgeClearance { dist: f64, min: f64 },
    Clearance { dist: f64, min: f64, a: DrcItem, b: DrcItem },
    Short { nets: Vec<String> },
    OpenNet { name: String, groups: usize },
    TrackNoNet,
    ViaNoNet,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub severity: Severity,
    pub rule: &'static str,
    pub message: String,
    pub detail: IssueDetail,
    pub x: f64,
    pub y: f64,
    pub items: Vec<String>,
}

fn item_label(item: &CopperItem, board: &Board) -> String {
    item_ref(item, board).label()
}

fn item_ref(item: &CopperItem, board: &Board) -> DrcItem {
    match item.kind {
        ItemKind::Pad => {
            let reference = item
                .fp_id
                .as_deref()
                .and_then(|id| board.footprint(id))
                .map(|f| f.reference.clone())
                .unwrap_or_else(|| "?".to_string());
            DrcItem::Pad {
                reference,
                pad: item.pad_num.clone().unwrap_or_else(|| "?".to_string()),
            }
        }
        ItemKind::Track => DrcItem::Track,
        ItemKind::Via => DrcItem::Via,
    }
}

impl DrcItem {
    pub fn label(&self) -> String {
        match self {
            DrcItem::Pad { reference, pad } => format!("Pad {}.{}", reference, pad),
            DrcItem::Track => "Track".to_string(),
            DrcItem::Via => "Via".to_string(),
        }
    }
}

fn net_key(item: &CopperItem) -> (u8, String) {
    match &item.net {
        Some(n) => (1, n.clone()),
        None => (0, item.key.clone()),
    }
}

pub fn run_drc(board: &Board) -> Vec<Issue> {
    let rules = &board.rules;
    let mut issues: Vec<Issue> = Vec::new();
    let items = connectivity::build_items(board);
    let conn = connectivity::analyze(board);
    let outline = geometry::outline_polygon(&board.outline);

    // --- minimum track width ------------------------------------------
    for t in &board.tracks {
        if t.width < rules.min_width - 1e-9 {
            issues.push(Issue {
                severity: Severity::Error,
                rule: "width",
                message: format!(
                    "Track width {:.3} mm is below minimum {:.3} mm",
                    t.width, rules.min_width
                ),
                detail: IssueDetail::TrackWidth { width: t.width, min: rules.min_width },
                x: (t.x1 + t.x2) / 2.0,
                y: (t.y1 + t.y2) / 2.0,
                items: vec![format!("track:{}", t.id)],
            });
        }
    }

    // --- minimum hole size --------------------------------------------
    for v in &board.vias {
        if v.drill < rules.min_hole - 1e-9 {
            issues.push(Issue {
                severity: Severity::Error,
                rule: "hole",
                message: format!(
                    "Via drill {:.3} mm is below minimum {:.3} mm",
                    v.drill, rules.min_hole
                ),
                detail: IssueDetail::ViaDrill { drill: v.drill, min: rules.min_hole },
                x: v.x,
                y: v.y,
                items: vec![format!("via:{}", v.id)],
            });
        }
    }
    for fp in &board.footprints {
        let Some(d) = get_def(&fp.def_name) else {
            continue;
        };
        for pad in &d.pads {
            if pad.is_tht() && pad.drill < rules.min_hole - 1e-9 {
                let (x, y) = geometry::pad_center(fp, pad);
                issues.push(Issue {
                    severity: Severity::Error,
                    rule: "hole",
                    message: format!(
                        "Pad {}.{} drill {:.3} mm is below minimum {:.3} mm",
                        fp.reference, pad.num, pad.drill, rules.min_hole
                    ),
                    detail: IssueDetail::PadDrill {
                        reference: fp.reference.clone(),
                        pad: pad.num.clone(),
                        drill: pad.drill,
                        min: rules.min_hole,
                    },
                    x,
                    y,
                    items: vec![format!("pad:{}:{}", fp.id, pad.num)],
                });
            }
        }
    }

    // --- board outline -------------------------------------------------
    match &outline {
        None => issues.push(Issue {
            severity: Severity::Warning,
            rule: "outline",
            message: "Board outline is not defined".to_string(),
            detail: IssueDetail::NoOutline,
            x: 0.0,
            y: 0.0,
            items: Vec::new(),
        }),
        Some(outline) => {
            for item in &items {
                let dist = geometry::boundary_distance(&item.geom, outline);
                let covered = geometry::polygon_covers(outline, &item.geom);
                if !covered || dist < rules.edge_clearance - 1e-9 {
                    let (msg, detail) = if !covered {
                        (
                            "Copper extends outside the board outline".to_string(),
                            IssueDetail::OutsideOutline,
                        )
                    } else {
                        (
                            format!(
                                "Copper is {:.3} mm from the board edge (minimum {:.3} mm)",
                                dist, rules.edge_clearance
                            ),
                            IssueDetail::EdgeClearance { dist, min: rules.edge_clearance },
                        )
                    };
                    issues.push(Issue {
                        severity: Severity::Error,
                        rule: "edge",
                        message: msg,
                        detail,
                        x: item.center.0,
                        y: item.center.1,
                        items: vec![item.key.clone()],
                    });
                }
            }
        }
    }

    // --- copper clearance ---------------------------------------------
    let min_clr = rules.min_clearance;
    for i in 0..items.len() {
        let a = &items[i];
        for j in (i + 1)..items.len() {
            let b = &items[j];
            if !a.layers.iter().any(|l| b.layers.contains(l)) {
                continue;
            }
            if a.kind == ItemKind::Pad && b.kind == ItemKind::Pad && a.fp_id == b.fp_id {
                continue;
            }
            if net_key(a) == net_key(b) {
                continue;
            }
            let (d, pa, pb) = geometry::convex_nearest(&a.geom, &b.geom);
            if d <= 1e-3 {
                continue; // electrical short; reported by connectivity
            }
            if d < min_clr - 1e-9 {
                issues.push(Issue {
                    severity: Severity::Error,
                    rule: "clearance",
                    message: format!(
                        "Clearance {:.3} mm < {:.3} mm between {} and {}",
                        d,
                        min_clr,
                        item_label(a, board),
                        item_label(b, board)
                    ),
                    detail: IssueDetail::Clearance {
                        dist: d,
                        min: min_clr,
                        a: item_ref(a, board),
                        b: item_ref(b, board),
                    },
                    x: (pa.0 + pb.0) / 2.0,
                    y: (pa.1 + pb.1) / 2.0,
                    items: vec![a.key.clone(), b.key.clone()],
                });
            }
        }
    }

    // --- shorts ---------------------------------------------------------
    for (nets, idxs) in connectivity::find_shorts(&conn) {
        let names: Vec<String> = nets.iter().map(|n| board.net_name(Some(n))).collect();
        let cx = idxs.iter().map(|&i| conn.items[i].center.0).sum::<f64>() / idxs.len() as f64;
        let cy = idxs.iter().map(|&i| conn.items[i].center.1).sum::<f64>() / idxs.len() as f64;
        let mut short_items: Vec<String> = idxs
            .iter()
            .map(|&i| &conn.items[i])
            .filter(|it| it.net.as_ref().map_or(false, |n| nets.contains(n)) && it.kind != ItemKind::Pad)
            .map(|it| it.key.clone())
            .collect();
        if short_items.is_empty() {
            short_items = idxs.iter().map(|&i| conn.items[i].key.clone()).collect();
        }
        issues.push(Issue {
            severity: Severity::Error,
            rule: "short",
            message: format!("Short circuit: nets {} are connected together", names.join(", ")),
            detail: IssueDetail::Short { nets: names.clone() },
            x: cx,
            y: cy,
            items: short_items,
        });
    }

    // --- open nets ------------------------------------------------------
    for (nid, groups) in connectivity::open_nets(board, &conn) {
        let name = board
            .net(Some(&nid))
            .map(|n| n.name.clone())
            .unwrap_or_else(|| "?".to_string());
        let pad_groups = connectivity::pad_groups_for_net(board, &nid, &conn);
        let (x, y) = if pad_groups.len() >= 2 && !pad_groups[0].is_empty() && !pad_groups[1].is_empty() {
            let a = pad_groups[0][0];
            let b = pad_groups[1][0];
            ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
        } else {
            (0.0, 0.0)
        };
        issues.push(Issue {
            severity: Severity::Error,
            rule: "open",
            message: format!("Open net '{}': {} unconnected pad groups", name, groups),
            detail: IssueDetail::OpenNet { name: name.clone(), groups },
            x,
            y,
            items: Vec::new(),
        });
    }

    // --- tracks / vias without a net -----------------------------------
    for t in &board.tracks {
        if t.net.is_none() {
            issues.push(Issue {
                severity: Severity::Warning,
                rule: "net",
                message: "Track is not assigned to a net".to_string(),
                detail: IssueDetail::TrackNoNet,
                x: (t.x1 + t.x2) / 2.0,
                y: (t.y1 + t.y2) / 2.0,
                items: vec![format!("track:{}", t.id)],
            });
        }
    }
    for v in &board.vias {
        if v.net.is_none() {
            issues.push(Issue {
                severity: Severity::Warning,
                rule: "net",
                message: "Via is not assigned to a net".to_string(),
                detail: IssueDetail::ViaNoNet,
                x: v.x,
                y: v.y,
                items: vec![format!("via:{}", v.id)],
            });
        }
    }

    issues.sort_by(|a, b| {
        (a.severity == Severity::Warning)
            .cmp(&(b.severity == Severity::Warning))
            .then(a.rule.cmp(b.rule))
            .then(a.message.cmp(&b.message))
    });
    issues
}

pub fn summarize(issues: &[Issue]) -> (usize, usize) {
    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    (errors, issues.len() - errors)
}

/// Map issue item keys back to selection ids: ("fp"|"track"|"via", id).
pub fn issue_selection(issue: &Issue) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for key in &issue.items {
        let parts: Vec<&str> = key.split(':').collect();
        match parts.as_slice() {
            ["pad", fp, _num] => out.push(("fp".to_string(), fp.to_string())),
            ["track", id] => out.push(("track".to_string(), id.to_string())),
            ["via", id] => out.push(("via".to_string(), id.to_string())),
            _ => {}
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|x| seen.insert(x.clone()));
    out
}
