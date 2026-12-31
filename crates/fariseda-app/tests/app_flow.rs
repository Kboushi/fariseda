//! Logic-level tests for the app state: editing ops, undo/redo, nets, dialogs and Gerber export.

use fariseda_app::app::{App, ExportDialogState, NetDialogState, RightTab, Sel};
use fariseda_app::theme::ThemeMode;
use fariseda_core::examples;

fn fresh() -> App {
    let mut app = App::new(None);
    app.theme_mode = ThemeMode::Light;
    app.apply_language("en");
    app
}

fn sel_fp(app: &App, reference: &str) -> Sel {
    let fp = app
        .board
        .footprints
        .iter()
        .find(|f| f.reference == reference)
        .expect("footprint exists");
    Sel::Fp(fp.id.clone())
}

#[test]
fn nudge_rotate_flip_and_undo() {
    let mut app = fresh();
    let sel = sel_fp(&app, "R1");
    app.set_selection(vec![sel.clone()]);

    app.nudge_selection(0.5, 0.0);
    let x1 = app.board.footprints.iter().find(|f| f.reference == "R1").unwrap().x;
    assert!((x1 - 16.5).abs() < 1e-9);
    assert_eq!(app.undo_stack.len(), 1);

    app.rotate_selection();
    let fp = app.board.footprints.iter().find(|f| f.reference == "R1").unwrap();
    assert_eq!(fp.rotation, 90);

    app.rotate_selection();
    app.rotate_selection();
    app.rotate_selection();
    let fp = app.board.footprints.iter().find(|f| f.reference == "R1").unwrap();
    assert_eq!(fp.rotation, 0);

    app.flip_selection();
    let fp = app.board.footprints.iter().find(|f| f.reference == "R1").unwrap();
    assert_eq!(fp.side, "bottom");

    let n = app.undo_stack.len();
    assert!(n >= 4);
    for _ in 0..n {
        app.undo();
    }
    let fp = app.board.footprints.iter().find(|f| f.reference == "R1").unwrap();
    assert_eq!(fp.side, "top");
    assert_eq!(fp.rotation, 0);
    assert!((fp.x - 16.0).abs() < 1e-9);
    assert!(app.board.footprints.iter().any(|f| f.reference == "R1"));
}

#[test]
fn delete_footprint_and_undo_restores() {
    let mut app = fresh();
    let tracks = app.board.tracks.len();
    let vias = app.board.vias.len();
    let fps = app.board.footprints.len();
    let sel = sel_fp(&app, "C1");
    app.set_selection(vec![sel]);
    app.delete_selection();
    assert_eq!(app.board.footprints.len(), fps - 1);
    assert_eq!(app.board.tracks.len(), tracks, "tracks are separate items and stay");
    assert_eq!(app.board.vias.len(), vias);
    app.undo();
    assert_eq!(app.board.footprints.len(), fps);
    assert_eq!(app.board.tracks.len(), tracks);
}

#[test]
fn drc_reports_and_selects_issue() {
    let mut app = fresh();
    app.board.rules.min_width = 0.5;
    app.run_drc();
    assert_eq!(app.right_tab, RightTab::Drc);
    let issues = app.drc_issues.as_ref().expect("drc ran");
    assert!(!issues.is_empty());
    let rules: std::collections::BTreeSet<&str> = issues.iter().map(|i| i.rule).collect();
    assert!(rules.iter().any(|r| r.eq_ignore_ascii_case("width")), "rules: {rules:?}");
    assert!(!app.drc_stale);
    app.select_issue(0);
    assert!(!app.selection.is_empty(), "selecting an issue selects its items");
    app.board.rules.min_width = 0.15;
    app.run_drc();
    assert!(app.drc_issues.as_ref().unwrap().is_empty());
    assert!(app.status_msg.starts_with("DRC finished"));
}

#[test]
fn nets_create_rename_reject_duplicate_and_delete() {
    let mut app = fresh();
    app.new_net();
    let dlg = app.net_dialog.take().unwrap();
    assert!(dlg.name.starts_with("NET"));
    let n = app.board.nets.len();
    let mut dlg = dlg;
    dlg.name = "  +3V3 ".to_string();
    assert!(app.apply_net_dialog(dlg));
    assert_eq!(app.board.nets.len(), n + 1);
    let created = app.board.net_by_name("+3V3").unwrap().id.clone();
    assert_eq!(app.active_net.as_deref(), Some(created.as_str()));

    // duplicate name is rejected and keeps dialog open with error
    assert!(!app.apply_net_dialog(NetDialogState {
        rename_id: None,
        name: "+3V3".to_string(),
        error: None,
    }));
    assert!(app.net_dialog.as_ref().unwrap().error.is_some());
    app.net_dialog = None;

    // empty name rejected
    assert!(!app.apply_net_dialog(NetDialogState {
        rename_id: None,
        name: "   ".to_string(),
        error: None,
    }));
    app.net_dialog = None;

    // rename
    assert!(app.apply_net_dialog(NetDialogState {
        rename_id: Some(created.clone()),
        name: "3V3".to_string(),
        error: None,
    }));
    assert_eq!(app.board.net_name(Some(&created)), "3V3");

    // delete: pads unassigned, tracks/vias keep geometry but lose net
    let gnd = app.board.net_by_name("GND").unwrap().id.clone();
    let gnd_tracks = app.board.tracks.iter().filter(|t| t.net.as_deref() == Some(gnd.as_str())).count();
    assert!(gnd_tracks > 0);
    app.delete_net(&gnd);
    assert!(app.board.net_by_name("GND").is_none());
    assert!(app.board.tracks.iter().all(|t| t.net.as_deref() != Some(gnd.as_str())));
    assert!(app.board.vias.iter().all(|v| v.net.as_deref() != Some(gnd.as_str())));
    assert!(app.board.footprints.iter().all(|fp| {
        app.board.pad_net(&fp.id, "1").as_deref() != Some(gnd.as_str())
    }));
}

#[test]
fn setup_dialog_updates_board_and_rules() {
    let mut app = fresh();
    app.open_board_setup();
    let mut dlg = app.setup_dialog.take().unwrap();
    assert!(dlg.rect_outline);
    assert!((dlg.w - 40.0).abs() < 1e-9 && (dlg.h - 24.0).abs() < 1e-9);
    dlg.name = "Renamed".to_string();
    dlg.w = 60.0;
    dlg.h = 35.0;
    dlg.min_width = 0.2;
    app.apply_setup_dialog(&dlg);
    assert_eq!(app.board.name, "Renamed");
    assert_eq!(app.board.outline.len(), 4);
    let bb = app.board.outline_bbox().unwrap();
    assert!((bb.2 - bb.0 - 60.0).abs() < 1e-9);
    assert!((bb.3 - bb.1 - 35.0).abs() < 1e-9);
    assert!((app.board.rules.min_width - 0.2).abs() < 1e-9);
    app.undo();
    assert_eq!(app.board.name, "LED Blinker");
    assert!((app.board.rules.min_width - 0.15).abs() < 1e-9);
}

#[test]
fn export_writes_zip_with_selected_layers() {
    let mut app = fresh();
    let dir = std::env::temp_dir().join(format!("fariseda_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    app.open_export_dialog();
    let mut dlg: ExportDialogState = app.export_dialog.take().unwrap();
    assert!(dlg.layers.iter().all(|&b| b));

    // no layers selected -> error, dialog re-opened
    dlg.layers = [false; 8];
    app.export_dialog = Some(dlg);
    assert!(!app.run_export());
    assert!(app.export_dialog.as_ref().unwrap().error.is_some());

    // export only F.Cu + Edge.Cuts, path without extension gets ".zip" appended
    let mut dlg = app.export_dialog.take().unwrap();
    dlg.layers = [true, false, false, false, false, false, true, false];
    dlg.path = dir.join("out").display().to_string();
    app.export_dialog = Some(dlg);
    assert!(app.run_export());
    let res = app.export_result.as_ref().unwrap();
    assert_eq!(res.path, dir.join("out.zip"));
    assert_eq!(res.entries.len(), 2);
    assert!(res.entries.iter().any(|(n, _, _)| n.ends_with("-F_Cu.gbr")), "entries: {:?}", res.entries);
    assert!(res.entries.iter().any(|(n, _, _)| n.ends_with("-Edge_Cuts.gbr")));
    let meta = std::fs::metadata(&res.path).unwrap();
    assert!(meta.len() > 100);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn load_board_resets_history_and_example_loads() {
    let mut app = fresh();
    app.set_selection(vec![Sel::Fp("x".to_string())]);
    let blank = examples::blank_board(30.0, 20.0, "Blank");
    app.load_board(blank, None);
    assert_eq!(app.board.name, "Blank");
    assert!(app.selection.is_empty());
    assert!(app.undo_stack.is_empty());
    assert!(!app.dirty);
    assert_eq!(app.board.footprints.len(), 0);
    assert_eq!(app.board.outline.len(), 4);
}
