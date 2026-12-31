//! Headless UI tests: drive the full egui interface (panels, canvas, dialogs) through a real
//! `egui::Context` without opening a window, and interact with the canvas using synthetic
//! pointer / keyboard events.

use eframe::egui::{
    self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2,
};
use fariseda_app::app::{
    App, ConfirmState, ExportResultState, NetDialogState, NewBoardDialog, PendingAction, RightTab,
    Sel, Tool,
};
use fariseda_app::theme::ThemeMode;
use fariseda_core::geometry;
use fariseda_core::library::get_def;

struct Harness {
    ctx: egui::Context,
    app: App,
    t: f64,
}

impl Harness {
    fn new() -> Self {
        let mut h = Harness {
            ctx: egui::Context::default(),
            app: App::new(None),
            t: 0.0,
        };
        h.app.theme_mode = ThemeMode::Light;
        h.app.apply_language("en");
        h.frame(vec![]);
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.016;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0))),
            time: Some(self.t),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let _ = self.ctx.run(raw, |ctx| app.ui(ctx));
    }

    fn world_to_screen(&self, x: f64, y: f64) -> Pos2 {
        self.app.w2s(x, y)
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![]);
    }

    fn click_world(&mut self, x: f64, y: f64) {
        let p = self.world_to_screen(x, y);
        self.click(p);
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.frame(vec![]);
    }
}

fn fp_center(app: &App, reference: &str) -> (String, f64, f64) {
    let fp = app
        .board
        .footprints
        .iter()
        .find(|f| f.reference == reference)
        .expect("footprint exists");
    (fp.id.clone(), fp.x, fp.y)
}

fn pad_world(app: &App, reference: &str, num: &str) -> (f64, f64) {
    let fp = app
        .board
        .footprints
        .iter()
        .find(|f| f.reference == reference)
        .expect("footprint exists");
    let def = get_def(&fp.def_name).expect("def exists");
    let pad = def
        .pads
        .iter()
        .find(|p| p.num == num)
        .expect("pad exists");
    geometry::pad_center(fp, pad)
}

#[test]
fn headless_ui_renders_all_states() {
    let mut h = Harness::new();

    for tool in Tool::ALL {
        h.app.activate_tool(tool);
        h.frame(vec![]);
    }
    h.app.activate_tool(Tool::Select);

    for tab in [RightTab::Properties, RightTab::Nets, RightTab::Drc] {
        h.app.right_tab = tab;
        h.frame(vec![]);
    }

    h.app.theme_mode = ThemeMode::Dark;
    h.frame(vec![]);
    h.app.theme_mode = ThemeMode::Light;
    h.frame(vec![]);

    let id = h.app.board.footprints[0].id.clone();
    h.app.set_selection(vec![Sel::Fp(id)]);
    h.frame(vec![]);
    h.app.set_selection(vec![]);

    h.app.show_shortcuts = true;
    h.frame(vec![]);
    h.app.show_shortcuts = false;

    h.app.show_about = true;
    h.frame(vec![]);
    h.app.show_about = false;

    h.app.new_dialog = Some(NewBoardDialog {
        name: "Test".to_string(),
        w: 50.0,
        h: 30.0,
    });
    h.frame(vec![]);
    h.app.new_dialog = None;

    h.app.open_board_setup();
    assert!(h.app.setup_dialog.is_some());
    h.frame(vec![]);
    h.app.setup_dialog = None;

    h.app.open_export_dialog();
    assert!(h.app.export_dialog.is_some());
    h.frame(vec![]);
    h.app.export_dialog = None;

    h.app.export_result = Some(ExportResultState {
        path: std::path::PathBuf::from("/tmp/fariseda-test.zip"),
        entries: vec![("F_Cu.gbr".to_string(), 1234, "copper top")],
    });
    h.frame(vec![]);
    h.app.export_result = None;

    h.app.net_dialog = Some(NetDialogState {
        rename_id: None,
        name: "NETX".to_string(),
        error: None,
    });
    h.frame(vec![]);
    h.app.net_dialog = None;

    let net_id = h.app.board.nets[0].id.clone();
    h.app.confirm_net_delete = Some(net_id);
    h.frame(vec![]);
    h.app.confirm_net_delete = None;

    h.app.confirm_dialog = Some(ConfirmState {
        action: PendingAction::NewBoard,
        error: None,
    });
    h.frame(vec![]);
    h.app.confirm_dialog = None;

    h.app.error_dialog = Some(("Error".to_string(), "Something failed.".to_string()));
    h.frame(vec![]);
    h.app.error_dialog = None;
}

#[test]
fn click_selects_and_drag_moves_footprint() {
    let mut h = Harness::new();
    let (r1_id, x0, y0) = fp_center(&h.app, "R1");
    let center = h.world_to_screen(x0, y0);
    h.click(center);
    assert_eq!(h.app.selection, vec![Sel::Fp(r1_id.clone())]);

    let from = h.world_to_screen(x0, y0);
    let to = Pos2::new(from.x + 40.0, from.y - 20.0);
    h.frame(vec![Event::PointerMoved(from)]);
    h.frame(vec![Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(Pos2::new(from.x + 20.0, from.y - 10.0))]);
    h.frame(vec![Event::PointerMoved(to)]);
    h.frame(vec![Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![]);

    let fp = h.app.board.footprint(&r1_id).unwrap();
    assert_ne!((fp.x, fp.y), (x0, y0), "footprint should have moved");
    assert!(fp.x > x0, "moved right: {} -> {}", x0, fp.x);
    assert!(fp.y > y0, "moved up on screen (larger world y): {} -> {}", y0, fp.y);
    assert!(h.app.dirty);
    assert_eq!(h.app.undo_stack.len(), 1);

    h.app.undo();
    let fp = h.app.board.footprint(&r1_id).unwrap();
    assert_eq!((fp.x, fp.y), (x0, y0));
    h.app.redo();
    assert!(h.app.board.footprint(&r1_id).unwrap().x > x0);
}

#[test]
fn route_track_between_same_net_pads() {
    let mut h = Harness::new();
    let start = pad_world(&h.app, "J1", "1");
    let end = pad_world(&h.app, "R1", "1");
    let vcc = h
        .app
        .board
        .nets
        .iter()
        .find(|n| n.name == "VCC")
        .map(|n| n.id.clone())
        .unwrap();

    let tracks_before = h.app.board.tracks.len();
    h.app.activate_tool(Tool::Route);
    h.click_world(start.0, start.1);
    assert!(h.app.canvas.route.is_some(), "route should be active after clicking a pad");
    assert_eq!(h.app.active_net.as_deref(), Some(vcc.as_str()));

    // invalid click on another-net or plain area keeps routing going
    h.click_world(11.0, 4.0);
    assert!(h.app.canvas.route.is_some());

    h.click_world(end.0, end.1);
    assert!(h.app.canvas.route.is_none(), "clicking same-net pad finishes the route");
    let tracks_after = h.app.board.tracks.len();
    assert!(tracks_after > tracks_before, "new tracks should be created");
    for t in &h.app.board.tracks[tracks_before..] {
        assert_eq!(t.net.as_deref(), Some(vcc.as_str()));
    }
    let last = h.app.board.tracks.last().unwrap();
    assert!(
        ((last.x2 - end.0).abs() < 1e-6 && (last.y2 - end.1).abs() < 1e-6)
            || ((last.x1 - end.0).abs() < 1e-6 && (last.y1 - end.1).abs() < 1e-6),
        "final track should end on the target pad"
    );
    // each routing click is its own undo step (same as the prototype)
    h.app.undo();
    assert!(h.app.board.tracks.len() < tracks_after);
    while h.app.board.tracks.len() > tracks_before && !h.app.undo_stack.is_empty() {
        h.app.undo();
    }
    assert_eq!(h.app.board.tracks.len(), tracks_before);
}

#[test]
fn route_layer_switch_adds_via() {
    let mut h = Harness::new();
    let start = pad_world(&h.app, "J1", "1");
    h.app.activate_tool(Tool::Route);
    h.click_world(start.0, start.1);
    assert!(h.app.canvas.route.is_some());
    let vias_before = h.app.board.vias.len();
    h.key(Key::X, Modifiers::NONE);
    assert_eq!(h.app.board.vias.len(), vias_before + 1);
    assert_eq!(h.app.current_layer, "B.Cu");
    assert_eq!(h.app.canvas.route.as_ref().unwrap().layer, "B.Cu");
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.canvas.route.is_none());
}

#[test]
fn via_and_net_and_place_tools() {
    let mut h = Harness::new();

    // Via tool
    let net_id = h.app.board.nets[0].id.clone();
    h.app.set_active_net(Some(net_id.clone()));
    h.app.activate_tool(Tool::Via);
    let vias = h.app.board.vias.len();
    h.click_world(10.0, 4.0);
    assert_eq!(h.app.board.vias.len(), vias + 1);
    assert_eq!(h.app.board.vias.last().unwrap().net.as_deref(), Some(net_id.as_str()));

    // Net tool: assign a pad to the active net, then toggle it off again
    let target_fp = h
        .app
        .board
        .footprints
        .iter()
        .find(|f| f.reference == "J1")
        .unwrap()
        .id
        .clone();
    let pad = pad_world(&h.app, "J1", "2");
    h.app.activate_tool(Tool::Net);
    h.click_world(pad.0, pad.1);
    assert_eq!(h.app.board.pad_net(&target_fp, "2").as_deref(), Some(net_id.as_str()));
    h.click_world(pad.0, pad.1);
    assert_eq!(h.app.board.pad_net(&target_fp, "2"), None);

    // Place tool
    let fps = h.app.board.footprints.len();
    h.app.start_place("R_0603");
    h.click_world(33.0, 19.0);
    assert_eq!(h.app.board.footprints.len(), fps + 1);
    let placed = h.app.board.footprints.last().unwrap();
    assert_eq!(placed.def_name, "R_0603");
    assert_eq!(placed.reference, "R2");
    h.key(Key::Escape, Modifiers::NONE);
    assert_eq!(h.app.tool, Tool::Select);

    // Measure tool
    h.app.activate_tool(Tool::Measure);
    h.click_world(4.0, 4.0);
    h.click_world(14.0, 4.0);
    assert!(h.app.canvas.measure.is_some());
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.canvas.measure.is_none());
}

#[test]
fn outline_poly_tool_enter_closes() {
    let mut h = Harness::new();
    h.app.activate_tool(Tool::OutlinePoly);
    h.click_world(2.0, 2.0);
    h.click_world(22.0, 2.0);
    h.click_world(22.0, 12.0);
    h.click_world(2.0, 12.0);
    assert_eq!(h.app.canvas.poly_pts.len(), 4);
    h.key(Key::Enter, Modifiers::NONE);
    assert_eq!(h.app.board.outline.len(), 4);
    assert_eq!(h.app.board.outline[0], [2.0, 2.0]);
    assert_eq!(h.app.tool, Tool::Select);
    assert!(h.app.undo_stack.len() >= 1);
}

#[test]
fn keyboard_delete_undo_redo_and_select_all() {
    let mut h = Harness::new();
    let (r1_id, _, _) = fp_center(&h.app, "R1");
    let fps = h.app.board.footprints.len();
    let center = h.world_to_screen(16.0, 9.0);
    h.click(center);
    assert_eq!(h.app.selection, vec![Sel::Fp(r1_id)]);
    h.key(Key::Delete, Modifiers::NONE);
    assert_eq!(h.app.board.footprints.len(), fps - 1);
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.app.board.footprints.len(), fps);
    h.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(h.app.board.footprints.len(), fps - 1);
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.app.board.footprints.len(), fps);

    h.key(Key::A, Modifiers::COMMAND);
    let expected = h.app.board.footprints.len()
        + h.app.board.tracks.len()
        + h.app.board.vias.len();
    assert_eq!(h.app.selection.len(), expected);
}

#[test]
fn escape_closes_dialog_and_shortcuts_open_export() {
    let mut h = Harness::new();
    h.app.show_about = true;
    h.frame(vec![]);
    h.key(Key::Escape, Modifiers::NONE);
    assert!(!h.app.show_about);

    h.key(Key::E, Modifiers::COMMAND);
    assert!(h.app.export_dialog.is_some());
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.export_dialog.is_none());

    h.key(Key::N, Modifiers::COMMAND);
    assert!(h.app.new_dialog.is_some());
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.new_dialog.is_none());

    h.key(Key::F9, Modifiers::NONE);
    assert!(h.app.drc_issues.is_some());
    assert_eq!(h.app.right_tab, RightTab::Drc);
}

fn on(point: (f64, f64), x: f64, y: f64) -> bool {
    (point.0 - x).abs() <= 1e-3 && (point.1 - y).abs() <= 1e-3
}

#[test]
fn drag_footprint_stretches_attached_tracks() {
    let mut h = Harness::new();
    let (r1_id, x0, y0) = fp_center(&h.app, "R1");
    let p1 = pad_world(&h.app, "R1", "1");
    let p2 = pad_world(&h.app, "R1", "2");
    let before = h.app.board.clone();

    let from = h.world_to_screen(x0, y0);
    let to = Pos2::new(from.x + (2.0 * h.app.canvas.zoom) as f32, from.y);
    h.frame(vec![Event::PointerMoved(from)]);
    h.frame(vec![Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(Pos2::new(
        from.x + h.app.canvas.zoom as f32,
        from.y,
    ))]);
    h.frame(vec![Event::PointerMoved(to)]);
    h.frame(vec![Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![]);

    let fp = h.app.board.footprint(&r1_id).unwrap();
    let dx = fp.x - x0;
    let dy = fp.y - y0;
    assert!(
        (dx - 2.0).abs() < 1e-9 && dy.abs() < 1e-9,
        "snapped +2mm drag expected, got ({dx}, {dy})"
    );
    assert_eq!(h.app.selection, vec![Sel::Fp(r1_id.clone())]);

    let mut attached = 0;
    for (old, new) in before.tracks.iter().zip(h.app.board.tracks.iter()) {
        let e1 = if on((old.x1, old.y1), p1.0, p1.1) || on((old.x1, old.y1), p2.0, p2.1) {
            dx
        } else {
            0.0
        };
        let e2 = if on((old.x2, old.y2), p1.0, p1.1) || on((old.x2, old.y2), p2.0, p2.1) {
            dx
        } else {
            0.0
        };
        if e1 != 0.0 || e2 != 0.0 {
            attached += 1;
        }
        assert!(
            (new.x1 - (old.x1 + e1)).abs() < 1e-9 && (new.y1 - old.y1).abs() < 1e-9,
            "track start should follow the moved pad: ({}, {}) -> ({}, {})",
            old.x1,
            old.y1,
            new.x1,
            new.y1
        );
        assert!(
            (new.x2 - (old.x2 + e2)).abs() < 1e-9 && (new.y2 - old.y2).abs() < 1e-9,
            "track end should follow the moved pad: ({}, {}) -> ({}, {})",
            old.x2,
            old.y2,
            new.x2,
            new.y2
        );
    }
    assert_eq!(attached, 3, "R1.1 has two attached tracks, R1.2 has one");

    let np1 = pad_world(&h.app, "R1", "1");
    let np2 = pad_world(&h.app, "R1", "2");
    assert!(h
        .app
        .board
        .tracks
        .iter()
        .any(|t| on((t.x2, t.y2), np1.0, np1.1)));
    assert!(h
        .app
        .board
        .tracks
        .iter()
        .any(|t| on((t.x1, t.y1), np2.0, np2.1)));
    for (a, b) in before.vias.iter().zip(h.app.board.vias.iter()) {
        assert_eq!((a.x, a.y), (b.x, b.y), "vias are not pad-attached and stay put");
    }

    h.app.undo();
    assert_eq!(h.app.board.footprint(&r1_id).unwrap().x, x0);
    for (a, b) in before.tracks.iter().zip(h.app.board.tracks.iter()) {
        assert_eq!(
            (a.x1, a.y1, a.x2, a.y2),
            (b.x1, b.y1, b.x2, b.y2),
            "undo restores every track endpoint"
        );
    }
}

#[test]
fn nudge_footprint_drags_attached_tracks() {
    let mut h = Harness::new();
    let (c1_id, x0, y0) = fp_center(&h.app, "C1");
    let before = h.app.board.clone();
    let g = h.app.grid_mm;

    h.click_world(x0, y0);
    assert_eq!(h.app.selection, vec![Sel::Fp(c1_id.clone())]);
    h.key(Key::ArrowRight, Modifiers::NONE);

    let fp = h.app.board.footprint(&c1_id).unwrap();
    assert!((fp.x - (x0 + g)).abs() < 1e-9 && (fp.y - y0).abs() < 1e-9);

    // the VCC stub that ended on C1.1 now ends on the moved pad, other end stays
    let old_stub = before
        .tracks
        .iter()
        .find(|t| on((t.x2, t.y2), 15.2, 17.0))
        .expect("stub attached to C1.1");
    let stub = h.app.board.tracks.iter().find(|t| t.id == old_stub.id).unwrap();
    assert!(on((stub.x2, stub.y2), 15.2 + g, 17.0), "stub end follows C1.1");
    assert!(
        on((stub.x1, stub.y1), old_stub.x1, old_stub.y1),
        "stub start (corner) stays"
    );

    // the GND track stretches between the moved pad and the fixed via
    let gnd = h
        .app
        .board
        .tracks
        .iter()
        .find(|t| on((t.x1, t.y1), 16.8 + g, 17.0) && on((t.x2, t.y2), 18.2, 17.0))
        .expect("GND track from C1.2 to the via");
    assert!(on((gnd.x1, gnd.y1), 16.8 + g, 17.0), "pad end follows C1.2");
    assert!(on((gnd.x2, gnd.y2), 18.2, 17.0), "via end stays put");
    for (a, b) in before.vias.iter().zip(h.app.board.vias.iter()) {
        assert_eq!((a.x, a.y), (b.x, b.y));
    }

    h.app.undo();
    assert_eq!(h.app.board.footprint(&c1_id).unwrap().x, x0);
    for (a, b) in before.tracks.iter().zip(h.app.board.tracks.iter()) {
        assert_eq!(
            (a.x1, a.y1, a.x2, a.y2),
            (b.x1, b.y1, b.x2, b.y2),
            "undo restores every track endpoint"
        );
    }
}

#[test]
fn selected_track_moves_once_with_footprint() {
    let mut h = Harness::new();
    let (c1_id, _, _) = fp_center(&h.app, "C1");
    let before = h.app.board.clone();
    let stub = before
        .tracks
        .iter()
        .find(|t| on((t.x2, t.y2), 15.2, 17.0))
        .unwrap()
        .clone();
    let g = h.app.grid_mm;

    h.app
        .set_selection(vec![Sel::Fp(c1_id.clone()), Sel::Track(stub.id.clone())]);
    h.key(Key::ArrowRight, Modifiers::NONE);

    let now = h.app.board.tracks.iter().find(|t| t.id == stub.id).unwrap();
    assert!(
        (now.x1 - (stub.x1 + g)).abs() < 1e-9,
        "selected track start moved once"
    );
    assert!(
        (now.x2 - (stub.x2 + g)).abs() < 1e-9,
        "selected track end moved once, not shifted again as a pad-attached track"
    );
    assert_eq!(h.app.undo_stack.len(), 1);
}

#[test]
fn drag_out_and_back_restores_exactly() {
    fn drag(h: &mut Harness, from: Pos2, to: Pos2) {
        h.frame(vec![Event::PointerMoved(from)]);
        h.frame(vec![Event::PointerButton {
            pos: from,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        let mid = Pos2::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
        h.frame(vec![Event::PointerMoved(mid)]);
        h.frame(vec![Event::PointerMoved(to)]);
        h.frame(vec![Event::PointerButton {
            pos: to,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        h.frame(vec![]);
    }
    let mut h = Harness::new();
    let (r1_id, x0, y0) = fp_center(&h.app, "R1");
    let before = h.app.board.clone();
    let z = h.app.canvas.zoom as f32;
    let c0 = h.world_to_screen(x0, y0);
    drag(&mut h, c0, Pos2::new(c0.x, c0.y + 0.5 * z));
    let p1 = h.app.board.footprint(&r1_id).unwrap().clone();
    println!("after drag down: ({}, {})", p1.x, p1.y);
    assert_eq!((p1.x, p1.y), (x0, y0 - 0.5));
    let c1 = h.world_to_screen(p1.x, p1.y);
    drag(&mut h, c1, Pos2::new(c1.x, c1.y - 0.5 * z));
    let p2 = h.app.board.footprint(&r1_id).unwrap().clone();
    println!("after drag back: ({}, {})", p2.x, p2.y);
    assert_eq!((p2.x, p2.y), (x0, y0));
    for (a, b) in before.tracks.iter().zip(h.app.board.tracks.iter()) {
        assert_eq!((a.x1, a.y1, a.x2, a.y2), (b.x1, b.y1, b.x2, b.y2));
    }
}

#[test]
fn drag_back_to_start_within_one_drag_restores() {
    let mut h = Harness::new();
    let (r1_id, x0, y0) = fp_center(&h.app, "R1");
    let before = h.app.board.clone();
    let z = h.app.canvas.zoom as f32;
    let c0 = h.world_to_screen(x0, y0);
    let down = Pos2::new(c0.x, c0.y + 0.5 * z);

    h.frame(vec![Event::PointerMoved(c0)]);
    h.frame(vec![Event::PointerButton {
        pos: c0,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![Event::PointerMoved(Pos2::new(c0.x, c0.y + 0.25 * z))]);
    h.frame(vec![Event::PointerMoved(down)]);
    assert_eq!(
        h.app.board.footprint(&r1_id).unwrap().y,
        y0 - 0.5,
        "moved one grid step down mid-drag"
    );
    // drag the cursor back to where the drag started, then release
    h.frame(vec![Event::PointerMoved(Pos2::new(c0.x, c0.y + 0.25 * z))]);
    h.frame(vec![Event::PointerMoved(c0)]);
    h.frame(vec![Event::PointerButton {
        pos: c0,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![]);

    let fp = h.app.board.footprint(&r1_id).unwrap();
    assert_eq!(
        (fp.x, fp.y),
        (x0, y0),
        "returning the cursor to the press point must snap the footprint back"
    );
    for (a, b) in before.tracks.iter().zip(h.app.board.tracks.iter()) {
        assert_eq!(
            (a.x1, a.y1, a.x2, a.y2),
            (b.x1, b.y1, b.x2, b.y2),
            "attached tracks back at their original endpoints"
        );
    }
}

#[test]
fn all_languages_render_every_panel_and_dialog() {
    use fariseda_app::i18n::{Lang, t};
    for lang in Lang::ALL {
        let mut h = Harness::new();
        h.app.apply_language(lang.code());
        assert_eq!(h.app.lang, lang);
        h.frame(vec![]);
        for tab in [RightTab::Properties, RightTab::Nets, RightTab::Drc] {
            h.app.right_tab = tab;
            h.frame(vec![]);
        }
        h.app.right_tab = RightTab::Properties;
        let (r1_id, _, _) = fp_center(&h.app, "R1");
        h.app.set_selection(vec![Sel::Fp(r1_id.clone())]);
        h.frame(vec![]);
        h.app.set_selection(vec![Sel::Fp(r1_id.clone()), Sel::Fp(r1_id)]);
        h.frame(vec![]);
        h.app.set_selection(vec![]);
        for open in [
            |a: &mut App| a.show_shortcuts = true,
            |a: &mut App| a.show_about = true,
            |a: &mut App| a.open_export_dialog(),
            |a: &mut App| a.open_board_setup(),
            |a: &mut App| {
                a.new_dialog = Some(NewBoardDialog {
                    name: t(a.lang, "Untitled"),
                    w: 40.0,
                    h: 30.0,
                })
            },
        ] {
            if !h.app.any_dialog_open() {
                open(&mut h.app);
                h.frame(vec![]);
                h.frame(vec![]);
                if h.app.any_dialog_open() {
                    h.frame(vec![Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }]);
                    h.frame(vec![]);
                }
            }
        }
        // Hints are translated; Arabic hints are fully shaped to presentation forms.
        let hint = h.app.hint_text();
        if lang != Lang::En {
            assert_ne!(hint, "Select: click or drag a box · drag to move · R rotate · F flip · Del delete · X switch layer · G snap");
        }
        if lang == Lang::Ar {
            assert!(
                !hint.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)),
                "unshaped Arabic in hint: {hint}"
            );
        }
    }
}
