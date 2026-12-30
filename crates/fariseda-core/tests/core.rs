use fariseda_core::connectivity;
use fariseda_core::drc::{self, Severity};
use fariseda_core::examples::{blank_board, led_blinker};
use fariseda_core::geometry;
use fariseda_core::gerber;
use fariseda_core::library::{get_def, library, make_footprint};
use fariseda_core::model::{Footprint, PadShape, Rules, Track, Via};
use fariseda_core::project::{load_project, save_project, ProjectError};

#[test]
fn board_roundtrip() {
    let b = led_blinker();
    let json = b.to_json();
    let b2 = fariseda_core::model::Board::from_json(&json).unwrap();
    assert_eq!(b2.to_json(), json);
    assert_eq!(b2.name, "LED Blinker");
    assert_eq!(b2.footprints.len(), 4);
    assert_eq!(b2.tracks.len(), b.tracks.len());
    assert_eq!(b2.vias.len(), 3);
}

#[test]
fn net_assignment_helpers() {
    let mut b = blank_board(50.0, 30.0, "Untitled");
    let n1 = b.ensure_net("VCC");
    let n2 = b.ensure_net("GND");
    assert_eq!(b.ensure_net("VCC"), n1);
    let fp = make_footprint("R_0603", Some("R1"), 10.0, 10.0, 0, "top");
    let fid = fp.id.clone();
    b.footprints.push(fp);
    b.set_pad_net(&fid, "1", Some(&n1));
    b.set_pad_net(&fid, "2", Some(&n2));
    assert_eq!(b.pad_net(&fid, "1"), Some(n1.clone()));
    b.set_pad_net(&fid, "1", Some(&n2));
    assert_eq!(b.pad_net(&fid, "1"), Some(n2.clone()));
    let net2 = b.net(Some(&n2)).unwrap();
    assert!(net2.pads.contains(&(fid.clone(), "1".to_string())));
    assert!(net2.pads.contains(&(fid.clone(), "2".to_string())));
    let net1 = b.net(Some(&n1)).unwrap();
    assert!(!net1.pads.iter().any(|(f, _)| *f == fid));
    b.set_pad_net(&fid, "1", None);
    assert_eq!(b.pad_net(&fid, "1"), None);
    b.remove_footprint(&fid);
    assert!(!b.nets.iter().any(|n| n.pads.iter().any(|(f, _)| *f == fid)));
}

#[test]
fn next_ref_counts() {
    let mut b = blank_board(50.0, 30.0, "Untitled");
    let mk = |r: &str| {
        let mut fp = make_footprint("R_0603", Some(r), 0.0, 0.0, 0, "top");
        fp.id = format!("id-{r}");
        fp
    };
    b.footprints.push(mk("R1"));
    b.footprints.push(mk("R5"));
    b.footprints
        .push(make_footprint("C_0603", Some("C2"), 0.0, 0.0, 0, "top"));
    assert_eq!(b.next_ref("R"), "R6");
    assert_eq!(b.next_ref("C"), "C3");
    assert_eq!(b.next_ref("U"), "U1");
}

#[test]
fn outline_rect_and_bbox() {
    let mut b = blank_board(50.0, 30.0, "Untitled");
    assert!(b.outline_is_rect());
    assert_eq!(b.outline_bbox(), Some((0.0, 0.0, 50.0, 30.0)));
    b.outline = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
    assert!(!b.outline_is_rect());
}

#[test]
fn library_defs_valid() {
    let lib = library();
    assert!(lib.defs.len() >= 10);
    for d in &lib.defs {
        assert!(!d.pads.is_empty(), "{}", d.name);
        let mut nums: Vec<&str> = d.pads.iter().map(|p| p.num.as_str()).collect();
        nums.sort();
        nums.dedup();
        assert_eq!(nums.len(), d.pads.len(), "{}", d.name);
        for p in &d.pads {
            assert!(p.w > 0.0 && p.h > 0.0);
        }
    }
    assert!(get_def("DoesNotExist").is_none());
}

#[test]
fn pad_geometry_rotation_and_mirror() {
    let fp = make_footprint("R_0603", Some("R1"), 10.0, 20.0, 90, "top");
    let (cx, cy) = geometry::local_to_world(&fp, -0.8, 0.0);
    assert!((cx - 10.0).abs() < 1e-9);
    assert!((cy - 19.2).abs() < 1e-9);
    let fb = make_footprint("SOIC-8", Some("U1"), 0.0, 0.0, 0, "bottom");
    let p1 = &get_def("SOIC-8").unwrap().pads[0];
    let (wx, wy) = geometry::local_to_world(&fb, p1.x, p1.y);
    assert!((wx + p1.x).abs() < 1e-9 && (wy - p1.y).abs() < 1e-9);
}

#[test]
fn pad_polygon_contains_center() {
    let fp = make_footprint("SOT-23", Some("U1"), 12.0, 8.0, 90, "top");
    for (_pad, center, poly) in geometry::footprint_pads_world(&fp) {
        assert!(geometry::point_in_polygon(center.0, center.1, &poly));
    }
}

#[test]
fn example_is_fully_connected() {
    let b = led_blinker();
    let conn = connectivity::analyze(&b);
    assert!(connectivity::ratsnest(&b, &conn).is_empty());
    assert!(connectivity::open_nets(&b, &conn).is_empty());
    assert!(connectivity::find_shorts(&conn).is_empty());
}

#[test]
fn open_net_reported() {
    let mut b = led_blinker();
    let led = b.net_by_name("LED").unwrap().id.clone();
    let tid = b.tracks.iter().find(|t| t.net.as_deref() == Some(&led)).unwrap().id.clone();
    b.remove_track(&tid);
    let conn = connectivity::analyze(&b);
    let lines = connectivity::ratsnest(&b, &conn);
    assert!(lines.iter().any(|(nid, _, _)| *nid == led));
    let opens = connectivity::open_nets(&b, &conn);
    assert!(opens.iter().any(|(nid, groups)| *nid == led && *groups == 2));
}

#[test]
fn short_detected() {
    let mut b = led_blinker();
    let vcc = b.net_by_name("VCC").unwrap().id.clone();
    let gnd = b.net_by_name("GND").unwrap().id.clone();
    b.tracks.push(Track {
        id: fariseda_core::model::new_id(),
        layer: "F.Cu".to_string(),
        width: 0.3,
        x1: 5.0,
        y1: 14.5,
        x2: 5.0,
        y2: 8.73,
        net: Some(gnd.clone()),
    });
    let conn = connectivity::analyze(&b);
    let shorts = connectivity::find_shorts(&conn);
    assert_eq!(shorts.len(), 1);
    let mut got = shorts[0].0.clone();
    got.sort();
    let mut want = vec![gnd, vcc];
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn example_drc_clean() {
    let issues = drc::run_drc(&led_blinker());
    let msgs: Vec<&str> = issues.iter().map(|i| i.message.as_str()).collect();
    assert!(issues.is_empty(), "{msgs:?}");
}

#[test]
fn drc_min_width() {
    let mut b = led_blinker();
    b.tracks[0].width = 0.1;
    let issues = drc::run_drc(&b);
    assert!(issues.iter().any(|i| i.rule == "width"));
}

#[test]
fn drc_clearance() {
    let mut b = led_blinker();
    let led = b.net_by_name("LED").unwrap().id.clone();
    b.tracks.push(Track {
        id: fariseda_core::model::new_id(),
        layer: "F.Cu".to_string(),
        width: 0.2,
        x1: 15.3,
        y1: 12.0,
        x2: 16.0,
        y2: 12.0,
        net: Some(led),
    });
    let issues = drc::run_drc(&b);
    let clr: Vec<_> = issues.iter().filter(|i| i.rule == "clearance").collect();
    assert!(!clr.is_empty(), "{:?}", issues.iter().map(|i| &i.message).collect::<Vec<_>>());
    assert!(clr[0].message.contains("Clearance"));
}

#[test]
fn drc_edge_clearance() {
    let mut b = led_blinker();
    b.tracks.push(Track {
        id: fariseda_core::model::new_id(),
        layer: "F.Cu".to_string(),
        width: 0.3,
        x1: 0.1,
        y1: 2.0,
        x2: 0.1,
        y2: 6.0,
        net: None,
    });
    let issues = drc::run_drc(&b);
    assert!(issues.iter().any(|i| i.rule == "edge"));
}

#[test]
fn drc_hole_size() {
    let mut b = led_blinker();
    b.vias[0].drill = 0.2;
    let issues = drc::run_drc(&b);
    assert!(issues.iter().any(|i| i.rule == "hole"));
}

#[test]
fn drc_missing_outline_warns() {
    let mut b = led_blinker();
    b.outline.clear();
    let issues = drc::run_drc(&b);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].rule, "outline");
    assert_eq!(issues[0].severity, Severity::Warning);
}

#[test]
fn drc_reports_open_and_short() {
    let mut b = led_blinker();
    let led = b.net_by_name("LED").unwrap().id.clone();
    let gnd = b.net_by_name("GND").unwrap().id.clone();
    let tid = b.tracks.iter().find(|t| t.net.as_deref() == Some(&led)).unwrap().id.clone();
    b.remove_track(&tid);
    b.tracks.push(Track {
        id: fariseda_core::model::new_id(),
        layer: "F.Cu".to_string(),
        width: 0.3,
        x1: 5.0,
        y1: 14.5,
        x2: 5.0,
        y2: 8.73,
        net: Some(gnd),
    });
    let issues = drc::run_drc(&b);
    let rules: std::collections::HashSet<&str> = issues.iter().map(|i| i.rule).collect();
    assert!(rules.contains("open") && rules.contains("short"));
}

#[test]
fn gerber_copper_layer_format() {
    let b = led_blinker();
    let g = gerber::gerber_copper(&b, "F.Cu");
    assert!(g.starts_with("G04 FarisEDA Gerber export*"));
    assert!(g.contains("%FSLAX46Y46*%"));
    assert!(g.contains("%MOMM*%"));
    assert!(g.contains("%LPD*%"));
    assert!(g.contains("G36*") && g.contains("G37*"));
    assert!(g.contains("D01*") && g.contains("D03*"));
    assert!(g.trim_end().ends_with("M02*"));
    assert!(g.contains("%ADD10C,0.1000*%"));
    for line in g.lines() {
        if line.starts_with('X') {
            assert!(
                line.ends_with("D01*") || line.ends_with("D02*") || line.ends_with("D03*"),
                "{line}"
            );
            let body = &line[..line.len() - 4];
            let (x, y) = body[1..].split_once('Y').unwrap();
            x.parse::<i64>().unwrap();
            y.parse::<i64>().unwrap();
        }
    }
}

#[test]
fn gerber_all_layers_and_zip() {
    let b = led_blinker();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("board-gerbers.zip");
    let entries = gerber::export_gerber_zip(&b, &out, None).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert!(names.contains(&"LED_Blinker-F_Cu.gbr"));
    assert!(names.contains(&"LED_Blinker-B_Cu.gbr"));
    assert!(names.contains(&"LED_Blinker-F_SilkS.gbr"));
    assert!(names.contains(&"LED_Blinker-PTH.drl"));
    assert!(names.contains(&"LED_Blinker-Edge_Cuts.gbr"));

    let raw = std::fs::read(&out).unwrap();
    assert_eq!(&raw[0..4], b"PK\x03\x04");
    let text = String::from_utf8_lossy(&raw);
    assert!(text.contains("LED_Blinker-F_Cu.gbr"));
    assert!(text.contains("README.txt"));
    assert!(text.contains("M48") && text.contains("METRIC"));
    assert!(text.contains("T1C0.300") && text.contains("T2C1.000"));
    assert!(text.contains("M30"));
    assert!(text.contains("%TF.FileFunction,Profile,NP*%"));
    assert!(text.contains("X0Y0D02*"));
    assert!(text.contains("X40000000Y0D01*"));
    assert!(text.contains("Legend,Top"));

    let out2 = dir.path().join("subset.zip");
    let e2 = gerber::export_gerber_zip(&b, &out2, Some(&["F.Cu", "Drill"])).unwrap();
    let n2: Vec<&str> = e2.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(n2, vec!["LED_Blinker-F_Cu.gbr", "LED_Blinker-PTH.drl"]);
}

#[test]
fn project_roundtrip() {
    let b = led_blinker();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("demo.fedproj");
    save_project(&b, &p).unwrap();
    let b2 = load_project(&p).unwrap();
    assert_eq!(b2.to_json(), b.to_json());
}

#[test]
fn project_rejects_bad_file() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("bad.fedproj");
    std::fs::write(&p, r#"{"format": "other"}"#).unwrap();
    let err = load_project(&p).unwrap_err();
    assert!(matches!(err, ProjectError(_)));
    std::fs::write(&p, "not json").unwrap();
    assert!(load_project(&p).is_err());
}

#[test]
fn serialized_schema_matches_expected_keys() {
    let b = led_blinker();
    let v: serde_json::Value = serde_json::from_str(&b.to_json()).unwrap();
    let fp = &v["footprints"][0];
    assert!(fp.get("def").is_some());
    assert!(fp.get("ref").is_some());
    assert!(fp.get("id").is_some());
    assert!(v["nets"][0]["pads"].is_array());
    let pad = &v["rules"];
    assert!(pad.get("min_clearance").is_some());
    // unknown footprint definition still loads and renders a fallback bbox
    let mut bad = b.clone();
    bad.footprints[0].def_name = "NOPE".to_string();
    let (x0, y0, x1, y1) = geometry::footprint_bbox(&bad.footprints[0]);
    assert!(x1 > x0 && y1 > y0);
    let _ = drc::run_drc(&bad);
}

#[test]
fn via_and_track_fields() {
    let v = Via {
        id: "v1".to_string(),
        x: 1.0,
        y: 2.0,
        diameter: 0.6,
        drill: 0.3,
        net: None,
    };
    assert_eq!(v.drill, 0.3);
    let p = fariseda_core::model::Pad {
        num: "1".to_string(),
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
        shape: PadShape::RoundRect,
        drill: 0.0,
        rratio: 0.25,
    };
    assert!(!p.is_tht());
    let _ = Rules::default();
    let _ = Footprint {
        id: "x".to_string(),
        def_name: "R_0603".to_string(),
        reference: "R1".to_string(),
        value: String::new(),
        x: 0.0,
        y: 0.0,
        rotation: 0,
        side: "top".to_string(),
    };
}
