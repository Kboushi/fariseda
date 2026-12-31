//! Visual smoke-test helper: opens the app in a given state and writes a PNG screenshot
//! when FARISEDA_AUTOSHOT is set, then exits.
//!
//! Usage: FARISEDA_AUTOSHOT=/tmp/out.png cargo run -p fariseda-app --example shot -- [lang:<code>:]<scenario>

use std::sync::Arc;

use eframe::egui;
use fariseda_app::app::{App, NetDialogState, NewBoardDialog, RightTab, RouteState, Sel, Tool};
use fariseda_app::theme::{self, ThemeMode};
use fariseda_core::geometry;
use fariseda_core::library::get_def;

fn main() -> eframe::Result<()> {
    let mut scenario = std::env::args().nth(1).unwrap_or_default();
    let mut lang_code: Option<String> = None;
    if let Some(rest) = scenario.strip_prefix("lang:") {
        let (code, base) = match rest.split_once(':') {
            Some((c, b)) => (c.to_string(), b.to_string()),
            None => (rest.to_string(), String::new()),
        };
        lang_code = Some(code);
        scenario = base;
    }
    let bytes = include_bytes!("../assets/icon.png");
    let icon = image::load_from_memory(bytes).ok().map(|i| {
        let img = i.to_rgba8();
        let (width, height) = img.dimensions();
        Arc::new(egui::IconData {
            rgba: img.into_raw(),
            width,
            height,
        })
    });
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FarisEDA")
        .with_app_id("FarisEDA")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1100.0, 720.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "FarisEDA",
        options,
        Box::new(move |cc| {
            let mut app = App::new(None);
            if let Some(code) = &lang_code {
                app.apply_language(code);
            }
            theme::install_fonts(&cc.egui_ctx, app.lang);
            match scenario.as_str() {
                "dark" => app.theme_mode = ThemeMode::Dark,
                "shortcuts" => app.show_shortcuts = true,
                "about" => app.show_about = true,
                "setup" => app.open_board_setup(),
                "new" => {
                    app.new_dialog = Some(NewBoardDialog {
                        name: "Sensor Board".to_string(),
                        w: 60.0,
                        h: 40.0,
                    })
                }
                "export" => app.open_export_dialog(),
                "netdlg" => {
                    app.net_dialog = Some(NetDialogState {
                        rename_id: None,
                        name: "+3V3".to_string(),
                        error: None,
                    })
                }
                "drc" => {
                    app.right_tab = RightTab::Drc;
                    app.board.rules.min_width = 0.5;
                    app.run_drc();
                }
                "fp" => {
                    if let Some(fp) = app.board.footprints.first() {
                        let id = fp.id.clone();
                        app.set_selection(vec![Sel::Fp(id)]);
                    }
                }
                "nets" => {
                    app.right_tab = RightTab::Nets;
                    if let Some(net) = app.board.nets.first() {
                        let id = net.id.clone();
                        app.set_active_net(Some(id));
                    }
                }
                "route" => {
                    if let Some(fp) = app.board.footprints.first().cloned() {
                        if let Some(d) = get_def(&fp.def_name) {
                            if let Some(pad) = d.pads.first() {
                                let c = geometry::pad_center(&fp, pad);
                                let net = app
                                    .board
                                    .pad_net(&fp.id, &pad.num)
                                    .unwrap_or_default();
                                app.activate_tool(Tool::Route);
                                app.canvas.route = Some(RouteState {
                                    net,
                                    layer: "F.Cu".to_string(),
                                    anchor: c,
                                    created: Vec::new(),
                                });
                                app.canvas.cursor = (c.0 + 7.0, c.1 - 5.0);
                            }
                        }
                    }
                }
                _ => {}
            }
            Ok(Box::new(app))
        }),
    )
}
