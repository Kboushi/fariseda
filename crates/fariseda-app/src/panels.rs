//! Panels: menu bar, toolbar, library, layers, right tabs and status bar.

use eframe::egui::{
    self, Align, Color32, ComboBox, Context, DragValue, Frame, Layout, Margin, RichText, ScrollArea,
    Sense, Stroke, TextEdit, Ui, Vec2,
};
use fariseda_core::drc::{self, Severity};
use fariseda_core::library::{get_def, library};
use fariseda_core::model::r4;

use crate::app::{
    App, NetDialogState, PendingAction, RightTab, Sel, Tool, Unit,
};
use crate::theme::{fmt_g, layer_color, Palette, CANVAS_BG, ThemeMode};

// ---------------------------------------------------------------- small widgets

fn section_header(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(text).size(11.0).strong().color(pal.secondary));
    ui.add_space(2.0);
}

fn accent_button(ui: &mut Ui, pal: &Palette, text: &str) -> egui::Response {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.override_text_color = Some(Color32::WHITE);
        let rows = [
            (&mut v.widgets.inactive, pal.accent),
            (&mut v.widgets.hovered, pal.accent_hover),
            (&mut v.widgets.active, pal.accent_pressed),
        ];
        for (w, fill) in rows {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0_f32, fill);
        }
        ui.add(egui::Button::new(text))
    })
    .inner
}

fn toggle_button(ui: &mut Ui, pal: &Palette, active: bool, text: &str) -> egui::Response {
    if active {
        accent_button(ui, pal, text)
    } else {
        ui.add(egui::Button::new(text))
    }
}

fn mbtn(ui: &mut Ui, text: &str, shortcut: &str) -> egui::Response {
    if shortcut.is_empty() {
        ui.button(text)
    } else {
        ui.add(egui::Button::new(text).shortcut_text(shortcut))
    }
}

fn mbtn_en(ui: &mut Ui, text: &str, shortcut: &str, enabled: bool) -> egui::Response {
    let b = if shortcut.is_empty() {
        egui::Button::new(text)
    } else {
        egui::Button::new(text).shortcut_text(shortcut)
    };
    ui.add_enabled(enabled, b)
}

fn info_row(ui: &mut Ui, pal: &Palette, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(pal.secondary));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(12.0).color(pal.text));
        });
    });
}

fn tip(ui: &mut Ui, pal: &Palette, lang: crate::i18n::Lang, text: &str) {
    ui.add_space(6.0);
    let text = crate::i18n::wrap_for(ui, lang, text, ui.available_width(), 11.0);
    ui.label(RichText::new(text).size(11.0).color(pal.secondary));
}

/// Localized label wrapped for the current width (Arabic wraps in logical order).
fn wrapped_label(ui: &mut Ui, lang: crate::i18n::Lang, text: &str, size: f32, color: Color32) {
    let text = crate::i18n::wrap_for(ui, lang, text, ui.available_width(), size);
    ui.label(RichText::new(text).size(size).color(color));
}

impl App {
    // ------------------------------------------------------------ top-level panels

    pub fn panels_ui(&mut self, ctx: &Context) {
        let pal = self.pal();

        let menu_frame = Frame::none()
            .fill(pal.menu_bg)
            .inner_margin(Margin::symmetric(6.0, 2.0));
        egui::TopBottomPanel::top("menubar")
            .frame(menu_frame)
            .show(ctx, |ui| self.menu_ui(ui, ctx));

        let tb_frame = Frame::none()
            .fill(pal.window)
            .inner_margin(Margin::symmetric(10.0, 6.0))
            .stroke(Stroke::new(1.0_f32, pal.border));
        egui::TopBottomPanel::top("toolbar")
            .frame(tb_frame)
            .show(ctx, |ui| self.toolbar_ui(ui));

        let status_frame = Frame::none()
            .fill(pal.menu_bg)
            .inner_margin(Margin::symmetric(10.0, 4.0))
            .stroke(Stroke::new(1.0_f32, pal.border));
        egui::TopBottomPanel::bottom("statusbar")
            .frame(status_frame)
            .show(ctx, |ui| self.status_ui(ui));

        let left_frame = Frame::none()
            .fill(pal.window)
            .inner_margin(Margin::same(10.0))
            .stroke(Stroke::new(1.0_f32, pal.border));
        let right_frame = Frame::none()
            .fill(pal.window)
            .inner_margin(Margin::same(10.0))
            .stroke(Stroke::new(1.0_f32, pal.border));
        if self.lang.is_rtl() {
            // Right-to-left: the library sits on the right and the properties panel on the left.
            egui::SidePanel::left("right_panel")
                .resizable(false)
                .exact_width(300.0)
                .frame(right_frame)
                .show(ctx, |ui| self.right_panel_ui(ui));
            egui::SidePanel::right("left_panel")
                .resizable(false)
                .exact_width(248.0)
                .frame(left_frame)
                .show(ctx, |ui| self.left_panel_ui(ui));
        } else {
            egui::SidePanel::left("left_panel")
                .resizable(false)
                .exact_width(248.0)
                .frame(left_frame)
                .show(ctx, |ui| self.left_panel_ui(ui));
            egui::SidePanel::right("right_panel")
                .resizable(false)
                .exact_width(300.0)
                .frame(right_frame)
                .show(ctx, |ui| self.right_panel_ui(ui));
        }

        egui::CentralPanel::default()
            .frame(Frame::none().fill(CANVAS_BG))
            .show(ctx, |ui| self.canvas_ui(ui));
    }

    // ------------------------------------------------------------ menu bar

    fn menu_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button(self.t("File"), |ui| {
                if mbtn(ui, &self.t("New Board…"), "Cmd+N").clicked() {
                    self.request_action(PendingAction::NewBoard);
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Open…"), "Cmd+O").clicked() {
                    self.request_action(PendingAction::OpenDialog);
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Save"), "Cmd+S").clicked() {
                    self.save(ctx);
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Save As…"), "Cmd+Shift+S").clicked() {
                    self.save_as(ctx);
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Export Gerber ZIP…"), "Cmd+E").clicked() {
                    self.open_export_dialog();
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Load Example: LED Blinker"), "").clicked() {
                    self.request_action(PendingAction::OpenExample);
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Quit FarisEDA"), "Cmd+Q").clicked() {
                    self.quit_action(ctx);
                    ui.close_menu();
                }
            });

            ui.menu_button(self.t("Edit"), |ui| {
                if mbtn_en(ui, &self.t("Undo"), "Cmd+Z", !self.undo_stack.is_empty()).clicked() {
                    self.undo();
                    ui.close_menu();
                }
                if mbtn_en(ui, &self.t("Redo"), "Cmd+Shift+Z", !self.redo_stack.is_empty()).clicked() {
                    self.redo();
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Select All"), "Cmd+A").clicked() {
                    self.select_all();
                    ui.close_menu();
                }
                if mbtn_en(ui, &self.t("Delete Selected"), "Delete", !self.selection.is_empty()).clicked() {
                    self.delete_selection();
                    ui.close_menu();
                }
                ui.separator();
                if mbtn_en(ui, &self.t("Rotate 90°"), "R", !self.selection.is_empty()).clicked() {
                    self.rotate_selection();
                    ui.close_menu();
                }
                if mbtn_en(ui, &self.t("Flip to Other Side"), "F", !self.selection.is_empty()).clicked() {
                    self.flip_selection();
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Switch Layer / Add Via"), "X").clicked() {
                    self.toggle_layer_action();
                    ui.close_menu();
                }
            });

            ui.menu_button(self.t("Board"), |ui| {
                if mbtn(ui, &self.t("New Board…"), "Cmd+N").clicked() {
                    self.request_action(PendingAction::NewBoard);
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Board Setup…"), "").clicked() {
                    self.open_board_setup();
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Run DRC"), "F9").clicked() {
                    self.run_drc();
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Export Gerber ZIP…"), "Cmd+E").clicked() {
                    self.open_export_dialog();
                    ui.close_menu();
                }
                ui.separator();
                if mbtn(ui, &self.t("Load Example: LED Blinker"), "").clicked() {
                    self.request_action(PendingAction::OpenExample);
                    ui.close_menu();
                }
            });

            ui.menu_button(self.t("View"), |ui| {
                if mbtn(ui, &self.t("Zoom In"), "Cmd++").clicked() {
                    self.zoom_step(1.25);
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Zoom Out"), "Cmd+-").clicked() {
                    self.zoom_step(0.8);
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("Fit Board"), "Home").clicked() {
                    self.fit_view();
                    ui.close_menu();
                }
                ui.separator();
                ui.menu_button(self.t("Theme"), |ui| {
                    for (mode, key) in [
                        (ThemeMode::System, "Follow System"),
                        (ThemeMode::Light, "Light"),
                        (ThemeMode::Dark, "Dark"),
                    ] {
                        if ui.radio(self.theme_mode == mode, self.t(key)).clicked() {
                            self.set_theme_mode(mode);
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button(self.t("Language"), |ui| {
                    let mut chosen: Option<String> = None;
                    if ui
                        .radio(self.lang_pref == "system", self.t("Follow System"))
                        .clicked()
                    {
                        chosen = Some("system".to_string());
                    }
                    ui.separator();
                    for lang in crate::i18n::Lang::ALL {
                        let name = lang.native_name_display();
                        if ui.radio(self.lang_pref == lang.code(), name).clicked() {
                            chosen = Some(lang.code().to_string());
                        }
                    }
                    if let Some(pref) = chosen {
                        self.set_language(ctx, &pref);
                        ui.close_menu();
                    }
                });
                ui.menu_button(self.t("Units"), |ui| {
                    let before = self.unit;
                    let mm_label = self.t("Millimetres (mm)");
                    let mil_label = self.t("Mils (0.001 in)");
                    ui.radio_value(&mut self.unit, Unit::Mm, mm_label);
                    ui.radio_value(&mut self.unit, Unit::Mil, mil_label);
                    if self.unit != before {
                        self.save_settings();
                    }
                });
                ui.separator();
                let snap_before = self.snap_enabled;
                let snap_label = self.t("Snap to Grid");
                ui.checkbox(&mut self.snap_enabled, snap_label);
                if snap_before != self.snap_enabled {
                    self.save_settings();
                }
                let rats_before = self.show_ratsnest;
                let rats_label = self.t("Show Ratsnest");
                ui.checkbox(&mut self.show_ratsnest, rats_label);
                if rats_before != self.show_ratsnest {
                    self.save_settings();
                }
                ui.menu_button(self.t("Visible Layers"), |ui| {
                    for (i, name) in ["F.Cu", "B.Cu", "F.Silk", "Edge.Cuts"].iter().enumerate() {
                        ui.checkbox(&mut self.layer_visible[i], *name);
                    }
                });
            });

            ui.menu_button(self.t("Help"), |ui| {
                if mbtn(ui, &self.t("Keyboard Shortcuts"), "").clicked() {
                    self.show_shortcuts = true;
                    ui.close_menu();
                }
                if mbtn(ui, &self.t("About FarisEDA"), "").clicked() {
                    self.show_about = true;
                    ui.close_menu();
                }
            });
        });
    }

    // ------------------------------------------------------------ toolbar

    fn toolbar_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            for t in Tool::ALL {
                let active = self.tool == t;
                let label = crate::i18n::tool_label(self.lang, t);
                let hover = if self.lang.is_rtl() {
                    format!("({}) {}", t.shortcut(), label)
                } else {
                    format!("{} ({})", label, t.shortcut())
                };
                let resp = toggle_button(ui, &pal, active, &label).on_hover_text(hover);
                if resp.clicked() {
                    self.activate_tool(t);
                }
            }
            ui.separator();

            for layer in ["F.Cu", "B.Cu"] {
                let active = self.current_layer == layer;
                let resp = if active {
                    accent_button(ui, &pal, layer)
                } else {
                    ui.add(egui::Button::new(
                        RichText::new(layer).color(layer_color(layer)),
                    ))
                };
                if resp.clicked() {
                    self.set_current_layer(layer);
                }
            }
            ui.separator();

            ui.label(RichText::new(self.t("Width")).size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut self.track_width)
                    .speed(0.05)
                    .range(0.05..=5.0)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
            ui.label(RichText::new(self.t("Grid")).size(12.0).color(pal.secondary));
            ComboBox::from_id_salt("grid_combo")
                .selected_text(format!("{} mm", fmt_g(self.grid_mm)))
                .width(76.0)
                .show_ui(ui, |ui| {
                    for g in crate::theme::GRID_STEPS {
                        ui.selectable_value(&mut self.grid_mm, g, format!("{} mm", fmt_g(g)));
                    }
                });
            let snap_before = self.snap_enabled;
            let snap_label = self.t("Snap");
            ui.checkbox(&mut self.snap_enabled, snap_label);
            if snap_before != self.snap_enabled {
                self.save_settings();
            }
            ComboBox::from_id_salt("unit_combo")
                .selected_text(self.unit.as_str())
                .width(56.0)
                .show_ui(ui, |ui| {
                    let before = self.unit;
                    ui.selectable_value(&mut self.unit, Unit::Mm, "mm");
                    ui.selectable_value(&mut self.unit, Unit::Mil, "mil");
                    if before != self.unit {
                        self.save_settings();
                    }
                });
            ui.separator();

            if ui
                .button(self.t("Fit"))
                .on_hover_text(self.t("Fit board to view (Home)"))
                .clicked()
            {
                self.fit_view();
            }
            if ui
                .add_enabled(!self.undo_stack.is_empty(), egui::Button::new(self.t("Undo")))
                .on_hover_text(self.t("Undo (Cmd+Z)"))
                .clicked()
            {
                self.undo();
            }
            if ui
                .add_enabled(!self.redo_stack.is_empty(), egui::Button::new(self.t("Redo")))
                .on_hover_text(self.t("Redo (Cmd+Shift+Z)"))
                .clicked()
            {
                self.redo();
            }
            ui.separator();
            if accent_button(ui, &pal, &self.t("Run DRC"))
                .on_hover_text(self.t("Run design rule check (F9)"))
                .clicked()
            {
                self.run_drc();
            }
            if ui.button(self.t("Export Gerbers…")).clicked() {
                self.open_export_dialog();
            }
        });
    }

    // ------------------------------------------------------------ left panel

    fn left_panel_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        let lib = library();
        let lang = self.lang;
        section_header(ui, &pal, &self.t("FOOTPRINT LIBRARY"));
        let cat = lib
            .categories
            .get(self.lib_category)
            .cloned()
            .unwrap_or_default();
        ComboBox::from_id_salt("lib_category")
            .selected_text(self.t(&cat))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (i, c) in lib.categories.iter().enumerate() {
                    let label = self.t(c);
                    ui.selectable_value(&mut self.lib_category, i, label);
                }
            });
        ui.add_space(4.0);

        let defs: Vec<&'static str> = lib
            .defs_in(&cat)
            .into_iter()
            .map(|d| d.name.as_str())
            .collect();
        let mut place_now: Option<String> = None;
        ScrollArea::vertical()
            .id_salt("lib_list")
            .max_height(168.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for name in &defs {
                    let selected = self.lib_selected.as_deref() == Some(*name);
                    let resp = ui.selectable_label(selected, *name);
                    if resp.clicked() {
                        self.lib_selected = Some(name.to_string());
                    }
                    if resp.double_clicked() {
                        place_now = Some(name.to_string());
                    }
                }
            });
        if let Some(name) = place_now {
            self.start_place(&name);
        }

        ui.add_space(4.0);
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 108.0),
            Sense::hover(),
        );
        let painter = ui.painter().with_clip_rect(rect);
        Self::paint_footprint_preview(&painter, rect, self.lib_selected.as_deref(), lang);

        ui.add_space(4.0);
        if let Some(name) = self.lib_selected.clone() {
            if let Some(d) = get_def(&name) {
                let desc = crate::i18n::lib_desc_logical(lang, &d.desc);
                wrapped_label(ui, lang, &desc, 11.5, pal.secondary);
            }
            if primary_button(ui, &pal, &self.t("Place Footprint")).clicked() {
                self.start_place(&name);
            }
        } else {
            let hint = self.logical("Select a footprint from the list, then double-click or press Place and click on the board. R rotates, F flips side.");
            wrapped_label(ui, lang, &hint, 11.0, pal.secondary);
        }

        ui.add_space(10.0);
        ui.separator();
        section_header(ui, &pal, &self.t("LAYERS"));
        let names = ["F.Cu", "B.Cu", "F.Silk", "Edge.Cuts"];
        for i in 0..4 {
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.layer_visible[i], "")
                    .on_hover_text(self.t("Show / hide layer"));
                let (sw, _) = ui.allocate_exact_size(Vec2::new(12.0, 12.0), Sense::hover());
                ui.painter().rect_filled(sw, 2.0, layer_color(names[i]));
                if i < 2 {
                    let active = self.current_layer == names[i];
                    let text = if active {
                        RichText::new(names[i]).strong().color(pal.accent)
                    } else {
                        RichText::new(names[i]).color(pal.text)
                    };
                    if ui.selectable_label(active, text).clicked() {
                        self.set_current_layer(names[i]);
                    }
                } else {
                    ui.label(RichText::new(names[i]));
                }
            });
        }
        ui.add_space(4.0);
        wrapped_label(
            ui,
            self.lang,
            &self.logical("Click F.Cu / B.Cu to choose the active routing layer."),
            11.0,
            pal.secondary,
        );
    }

    // ------------------------------------------------------------ right panel

    fn right_panel_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (tab, label) in [
                (RightTab::Properties, self.t("Properties")),
                (RightTab::Nets, self.t("Nets")),
                (RightTab::Drc, "DRC".to_string()),
            ] {
                let active = self.right_tab == tab;
                if toggle_button(ui, &pal, active, &label).clicked() {
                    self.right_tab = tab;
                }
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ScrollArea::vertical()
            .id_salt("right_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| match self.right_tab {
                RightTab::Properties => self.properties_ui(ui),
                RightTab::Nets => self.nets_ui(ui),
                RightTab::Drc => self.drc_ui(ui),
            });
    }

    fn properties_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        if self.selection.is_empty() {
            self.board_props_ui(ui, &pal);
            return;
        }
        if self.selection.len() > 1 {
            self.multi_props_ui(ui, &pal);
            return;
        }
        match self.selection[0].clone() {
            Sel::Fp(id) => {
                if self.board.footprint(&id).is_some() {
                    self.fp_props_ui(ui, &pal, &id);
                } else {
                    self.board_props_ui(ui, &pal);
                }
            }
            Sel::Track(id) => {
                if self.board.track(&id).is_some() {
                    self.track_props_ui(ui, &pal, &id);
                } else {
                    self.board_props_ui(ui, &pal);
                }
            }
            Sel::Via(id) => {
                if self.board.via(&id).is_some() {
                    self.via_props_ui(ui, &pal, &id);
                } else {
                    self.board_props_ui(ui, &pal);
                }
            }
            Sel::Vertex(i) => {
                if i < self.board.outline.len() {
                    self.vertex_props_ui(ui, &pal, i);
                } else {
                    self.board_props_ui(ui, &pal);
                }
            }
        }
    }

    fn board_props_ui(&mut self, ui: &mut Ui, pal: &Palette) {
        section_header(ui, pal, &self.t("BOARD"));
        ui.label(RichText::new(self.t("Name")).size(11.5).color(pal.secondary));
        let wid = ui.make_persistent_id("board_name_edit");
        let focused = ui.memory(|m| m.focused() == Some(wid));
        let mut name = self.board.name.clone();
        let resp = ui.add(
            TextEdit::singleline(&mut name)
                .id(wid)
                .desired_width(f32::INFINITY),
        );
        if resp.changed() {
            if !focused {
                let snap = self.board.clone();
                self.push_undo(snap);
            }
            self.board.name = name;
            self.mark_dirty();
        }
        ui.add_space(4.0);
        let bbox = self.board.outline_bbox();
        let size_text = match bbox {
            Some(b) => format!("{:.2} × {:.2} mm", b.2 - b.0, b.3 - b.1),
            None => self.t("not defined"),
        };
        info_row(ui, pal, &self.t("Size"), &size_text);
        let outline_text = if self.board.outline.is_empty() {
            "—".to_string()
        } else {
            self.tf("{} vertices", &[&self.board.outline.len().to_string()])
        };
        info_row(ui, pal, &self.t("Outline"), &outline_text);
        let contents = self.tf(
            "{} footprints · {} tracks · {} vias",
            &[
                &self.board.footprints.len().to_string(),
                &self.board.tracks.len().to_string(),
                &self.board.vias.len().to_string(),
            ],
        );
        info_row(ui, pal, &self.t("Contents"), &contents);
        let r = self.board.rules.clone();
        let rules1 = self.tf(
            "Width ≥ {} mm · Clearance ≥ {} mm",
            &[&format!("{:.3}", r.min_width), &format!("{:.3}", r.min_clearance)],
        );
        info_row(ui, pal, &self.t("Rules"), &rules1);
        let rules2 = self.tf(
            "Hole ≥ {} mm · Edge ≥ {} mm",
            &[&format!("{:.3}", r.min_hole), &format!("{:.3}", r.edge_clearance)],
        );
        info_row(ui, pal, "", &rules2);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary_button(ui, pal, &self.t("Board Setup…")).clicked() {
                self.open_board_setup();
            }
            if ui.button(self.t("Run DRC")).clicked() {
                self.run_drc();
            }
        });
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("Select an item on the board to edit its properties.\nSelect a footprint in the Library to place it."),
        );
    }

    fn multi_props_ui(&mut self, ui: &mut Ui, pal: &Palette) {
        section_header(ui, pal, &self.t("SELECTION"));
        let n = self.selection.len();
        let sel_text = if n == 1 {
            self.tf("{} item selected", &[&n.to_string()])
        } else {
            self.tf("{} items selected", &[&n.to_string()])
        };
        ui.label(RichText::new(sel_text).strong().size(13.0));
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("Drag to move · R rotate · F flip footprints · Del delete · Arrow keys nudge"),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(self.t("Rotate 90°")).clicked() {
                self.rotate_selection();
            }
            if ui.button(self.t("Flip")).clicked() {
                self.flip_selection();
            }
            if ui
                .add(egui::Button::new(RichText::new(self.t("Delete")).color(pal.danger)))
                .clicked()
            {
                self.delete_selection();
            }
        });
    }

    fn fp_props_ui(&mut self, ui: &mut Ui, pal: &Palette, id: &str) {
        let Some(fp) = self.board.footprint(id) else {
            return;
        };
        let def_name = fp.def_name.clone();
        section_header(ui, pal, &self.t("FOOTPRINT"));

        // Reference (undo grouped per editing session)
        ui.label(RichText::new(self.t("Reference")).size(11.5).color(pal.secondary));
        let wid = ui.make_persistent_id(("fp_ref", id));
        let focused = ui.memory(|m| m.focused() == Some(wid));
        let mut reference = self
            .board
            .footprint(id)
            .map(|f| f.reference.clone())
            .unwrap_or_default();
        let resp = ui.add(
            TextEdit::singleline(&mut reference)
                .id(wid)
                .desired_width(f32::INFINITY),
        );
        if resp.changed() {
            if !focused {
                let snap = self.board.clone();
                self.push_undo(snap);
            }
            if let Some(f) = self.board.footprint_mut(id) {
                f.reference = reference;
            }
            self.mark_dirty();
        }

        // Value
        ui.label(RichText::new(self.t("Value")).size(11.5).color(pal.secondary));
        let wid = ui.make_persistent_id(("fp_val", id));
        let focused = ui.memory(|m| m.focused() == Some(wid));
        let mut value = self
            .board
            .footprint(id)
            .map(|f| f.value.clone())
            .unwrap_or_default();
        let resp = ui.add(
            TextEdit::singleline(&mut value)
                .id(wid)
                .desired_width(f32::INFINITY),
        );
        if resp.changed() {
            if !focused {
                let snap = self.board.clone();
                self.push_undo(snap);
            }
            if let Some(f) = self.board.footprint_mut(id) {
                f.value = value;
            }
            self.mark_dirty();
        }

        ui.add_space(4.0);
        info_row(ui, pal, &self.t("Footprint"), &def_name);

        let (mut x, mut y) = self
            .board
            .footprint(id)
            .map(|f| (f.x, f.y))
            .unwrap_or((0.0, 0.0));
        let (ox, oy) = (x, y);
        ui.horizontal(|ui| {
            ui.label(RichText::new("X").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut x)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
            ui.label(RichText::new("Y").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut y)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
        });
        if (x - ox).abs() > 1e-9 || (y - oy).abs() > 1e-9 {
            let (nx, ny) = (r4(x), r4(y));
            self.apply_edit(|b| {
                if let Some(f) = b.footprint_mut(id) {
                    f.x = nx;
                    f.y = ny;
                }
            });
        }

        let mut rotation = self
            .board
            .footprint(id)
            .map(|f| f.rotation)
            .unwrap_or(0);
        let mut side = self
            .board
            .footprint(id)
            .map(|f| f.side.clone())
            .unwrap_or_else(|| "top".to_string());
        let (orig_rot, orig_side) = (rotation, side.clone());
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Rotation")).size(12.0).color(pal.secondary));
            ComboBox::from_id_salt(("fp_rot", id))
                .selected_text(format!("{}°", rotation))
                .width(70.0)
                .show_ui(ui, |ui| {
                    for r in [0, 90, 180, 270] {
                        ui.selectable_value(&mut rotation, r, format!("{}°", r));
                    }
                });
            ui.label(RichText::new(self.t("Side")).size(12.0).color(pal.secondary));
            let top_text = self.t("Top");
            let bottom_text = self.t("Bottom");
            ComboBox::from_id_salt(("fp_side", id))
                .selected_text(if side == "top" { top_text.clone() } else { bottom_text.clone() })
                .width(84.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut side, "top".to_string(), top_text);
                    ui.selectable_value(&mut side, "bottom".to_string(), bottom_text);
                });
        });
        if rotation != orig_rot || side != orig_side {
            let side2 = side.clone();
            self.apply_edit(|b| {
                if let Some(f) = b.footprint_mut(id) {
                    f.rotation = rotation;
                    f.side = side2;
                }
            });
        }

        let pads_text = get_def(&def_name)
            .map(|d| {
                d.pads
                    .iter()
                    .map(|p| {
                        format!(
                            "{}: {:?}{}",
                            p.num,
                            p.shape,
                            if p.is_tht() {
                                crate::i18n::tf(
                                    self.lang,
                                    " THT {} mm",
                                    &[&format!("{:.1}", p.drill)],
                                )
                            } else {
                                String::new()
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        ui.add_space(4.0);
        ui.label(RichText::new(self.t("Pads")).size(11.5).color(pal.secondary));
        ui.label(RichText::new(pads_text).size(12.0).color(pal.text));
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("R rotate · F flip side · drag to move · Del delete"),
        );
    }

    fn net_combo(&self, ui: &mut Ui, id_salt: impl std::hash::Hash, value: &mut Option<String>) {
        let nets: Vec<(String, String)> = self
            .board
            .nets
            .iter()
            .map(|n| (n.id.clone(), n.name.clone()))
            .collect();
        let cur_text = match value {
            Some(id) => nets
                .iter()
                .find(|(nid, _)| nid == id)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| "—".to_string()),
            None => "—".to_string(),
        };
        ComboBox::from_id_salt(id_salt)
            .selected_text(cur_text)
            .width(140.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(value, None, "—");
                for (nid, name) in &nets {
                    ui.selectable_value(value, Some(nid.clone()), name);
                }
            });
    }

    fn track_props_ui(&mut self, ui: &mut Ui, pal: &Palette, id: &str) {
        let Some(t) = self.board.track(id) else {
            return;
        };
        let layer = t.layer.clone();
        let width = t.width;
        let net = t.net.clone();
        let (x1, y1, x2, y2) = (t.x1, t.y1, t.x2, t.y2);
        let length = (x2 - x1).hypot(y2 - y1);
        section_header(ui, pal, &self.t("TRACK"));

        let mut new_layer = layer.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Layer")).size(12.0).color(pal.secondary));
            ComboBox::from_id_salt(("track_layer", id))
                .selected_text(
                    RichText::new(&layer).color(layer_color(&layer)),
                )
                .width(90.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut new_layer, "F.Cu".to_string(), "F.Cu");
                    ui.selectable_value(&mut new_layer, "B.Cu".to_string(), "B.Cu");
                });
        });
        if new_layer != layer {
            let nl = new_layer.clone();
            self.apply_edit(|b| {
                if let Some(t) = b.track_mut(id) {
                    t.layer = nl;
                }
            });
        }

        let mut new_width = width;
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Width")).size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut new_width)
                    .speed(0.05)
                    .range(0.02..=10.0)
                    .fixed_decimals(3)
                    .suffix(" mm"),
            );
        });
        if (new_width - width).abs() > 1e-9 {
            let nw = r4(new_width);
            self.apply_edit(|b| {
                if let Some(t) = b.track_mut(id) {
                    t.width = nw;
                }
            });
        }

        let mut new_net = net.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Net")).size(12.0).color(pal.secondary));
            self.net_combo(ui, ("track_net", id), &mut new_net);
        });
        if new_net != net {
            let nn = new_net.clone();
            self.apply_edit(|b| {
                if let Some(t) = b.track_mut(id) {
                    t.net = nn;
                }
            });
        }

        ui.add_space(4.0);
        info_row(ui, pal, &self.t("Length"), &format!("{:.3} mm", length));
        info_row(ui, pal, &self.t("Start"), &format!("({:.3}, {:.3})", x1, y1));
        info_row(ui, pal, &self.t("End"), &format!("({:.3}, {:.3})", x2, y2));
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("Drag to move · R rotates around the selection centre · Del delete"),
        );
    }

    fn via_props_ui(&mut self, ui: &mut Ui, pal: &Palette, id: &str) {
        let Some(v) = self.board.via(id) else {
            return;
        };
        let (x, y, diameter, drill) = (v.x, v.y, v.diameter, v.drill);
        let net = v.net.clone();
        section_header(ui, pal, &self.t("VIA"));

        let (mut nx, mut ny, mut nd, mut ndr) = (x, y, diameter, drill);
        ui.horizontal(|ui| {
            ui.label(RichText::new("X").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut nx)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
            ui.label(RichText::new("Y").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut ny)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
        });
        if (nx - x).abs() > 1e-9 || (ny - y).abs() > 1e-9 {
            let (rx, ry) = (r4(nx), r4(ny));
            self.apply_edit(|b| {
                if let Some(v) = b.via_mut(id) {
                    v.x = rx;
                    v.y = ry;
                }
            });
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Diameter")).size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut nd)
                    .speed(0.05)
                    .range(0.2..=5.0)
                    .fixed_decimals(3)
                    .suffix(" mm"),
            );
        });
        if (nd - diameter).abs() > 1e-9 {
            let d = r4(nd);
            self.apply_edit(|b| {
                if let Some(v) = b.via_mut(id) {
                    v.diameter = d;
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Drill")).size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut ndr)
                    .speed(0.05)
                    .range(0.05..=4.0)
                    .fixed_decimals(3)
                    .suffix(" mm"),
            );
        });
        if (ndr - drill).abs() > 1e-9 {
            let d = r4(ndr);
            self.apply_edit(|b| {
                if let Some(v) = b.via_mut(id) {
                    v.drill = d;
                }
            });
        }

        let mut new_net = net.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new(self.t("Net")).size(12.0).color(pal.secondary));
            self.net_combo(ui, ("via_net", id), &mut new_net);
        });
        if new_net != net {
            self.apply_edit(|b| {
                if let Some(v) = b.via_mut(id) {
                    v.net = new_net;
                }
            });
        }
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("Vias connect the top and bottom copper layers.\nDel delete"),
        );
    }

    fn vertex_props_ui(&mut self, ui: &mut Ui, pal: &Palette, i: usize) {
        let Some(p) = self.board.outline.get(i).copied() else {
            return;
        };
        section_header(
            ui,
            pal,
            &self.tf("OUTLINE VERTEX {}", &[&(i + 1).to_string()]),
        );
        let (mut x, mut y) = (p[0], p[1]);
        let (ox, oy) = (x, y);
        ui.horizontal(|ui| {
            ui.label(RichText::new("X").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut x)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
            ui.label(RichText::new("Y").size(12.0).color(pal.secondary));
            ui.add(
                DragValue::new(&mut y)
                    .speed(0.5)
                    .fixed_decimals(2)
                    .suffix(" mm"),
            );
        });
        if (x - ox).abs() > 1e-9 || (y - oy).abs() > 1e-9 {
            let (rx, ry) = (r4(x), r4(y));
            self.apply_edit(|b| {
                if let Some(v) = b.outline.get_mut(i) {
                    *v = [rx, ry];
                }
            });
        }
        tip(
            ui,
            pal,
            self.lang,
            &self.logical("Drag the vertex on the canvas to reshape the board outline.\nDel removes it."),
        );
    }

    fn nets_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        ui.horizontal(|ui| {
            if primary_button(ui, &pal, &self.t("+ New Net…")).clicked() {
                self.new_net();
            }
            let has_active = self.active_net.is_some();
            if ui
                .add_enabled(has_active, egui::Button::new(self.t("Rename…")))
                .clicked()
            {
                if let Some(nid) = self.active_net.clone() {
                    if let Some(n) = self.board.net(Some(&nid)) {
                        self.net_dialog = Some(NetDialogState {
                            rename_id: Some(nid),
                            name: n.name.clone(),
                            error: None,
                        });
                    }
                }
            }
            if ui
                .add_enabled(
                    has_active,
                    egui::Button::new(RichText::new(self.t("Delete")).color(pal.danger)),
                )
                .clicked()
            {
                if let Some(nid) = self.active_net.clone() {
                    self.confirm_net_delete = Some(nid);
                }
            }
        });
        ui.add_space(6.0);
        if self.board.nets.is_empty() {
            ui.label(
                RichText::new(self.t("No nets yet. Create one with “+ New Net…”, then use the Net tool to assign pads."))
                    .size(11.5)
                    .color(pal.secondary),
            );
            return;
        }
        let nets: Vec<(String, String, usize)> = self
            .board
            .nets
            .iter()
            .map(|n| (n.id.clone(), n.name.clone(), n.pads.len()))
            .collect();
        for (nid, name, count) in nets {
            let active = self.active_net.as_deref() == Some(nid.as_str());
            let count_text = self.tf("{} pads", &[&count.to_string()]);
            let text = format!(
                "{}{}    ({})",
                if active { "• " } else { "   " },
                name,
                count_text
            );
            let resp = ui.selectable_label(active, text);
            if resp.clicked() {
                self.set_active_net(Some(nid.clone()));
            }
            if resp.double_clicked() {
                self.net_dialog = Some(NetDialogState {
                    rename_id: Some(nid.clone()),
                    name: name.clone(),
                    error: None,
                });
            }
        }
        ui.add_space(6.0);
        wrapped_label(
            ui,
            self.lang,
            &self.logical("Click a net to make it active. Double-click to rename. The active net is highlighted on the board and used for new tracks, vias and pad assignment."),
            11.0,
            pal.secondary,
        );
    }

    fn drc_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        let run_label = format!("{}  (F9)", self.t("Run DRC"));
        if primary_button(ui, &pal, &run_label).clicked() {
            self.run_drc();
        }
        ui.add_space(6.0);
        let Some(issues) = self.drc_issues.clone() else {
            ui.label(RichText::new(self.t("Not run yet")).size(12.0).color(pal.secondary));
            tip(
                ui,
                &pal,
                self.lang,
                &self.logical("DRC checks track width, clearance, hole size, edge clearance, open nets and shorts."),
            );
            return;
        };
        let (e, w) = drc::summarize(&issues);
        let summary_key = if e <= 1 && w <= 1 {
            "{} error · {} warning"
        } else {
            "{} errors · {} warnings"
        };
        let mut summary = self.tf_logical(summary_key, &[&e.to_string(), &w.to_string()]);
        if self.drc_stale {
            summary.push_str("  ·  ");
            summary.push_str(&self.logical("out of date"));
        }
        let summary = crate::i18n::wrap_for(ui, self.lang, &summary, ui.available_width(), 12.5);
        ui.label(RichText::new(summary).strong().size(12.5).color(pal.text));
        ui.add_space(4.0);
        if issues.is_empty() {
            wrapped_label(
                ui,
                self.lang,
                &self.logical("No problems found. The board passes all design rules."),
                11.5,
                pal.secondary,
            );
            return;
        }
        let mut click: Option<usize> = None;
        for (i, issue) in issues.iter().enumerate() {
            let color = match issue.severity {
                Severity::Error => Color32::from_rgb(0xe0, 0x52, 0x52),
                Severity::Warning => Color32::from_rgb(0xd9, 0x9a, 0x2b),
            };
            let logical = format!(
                "{}  ·  {}",
                issue.rule.to_uppercase(),
                crate::i18n::issue_message_logical(self.lang, issue)
            );
            let text = crate::i18n::wrap_for(ui, self.lang, &logical, ui.available_width(), 12.0);
            let text = RichText::new(text).size(12.0).color(color);
            let resp = ui.add(egui::Label::new(text).sense(Sense::click()).wrap());
            if resp.clicked() {
                click = Some(i);
            }
        }
        if let Some(i) = click {
            self.select_issue(i);
        }
    }

    // ------------------------------------------------------------ status bar

    fn status_ui(&mut self, ui: &mut Ui) {
        let pal = self.pal();
        let hint = self.hint_text();
        let (cx, cy) = self.canvas.cursor;
        let coords = match self.unit {
            Unit::Mm => format!("X {:.2}  Y {:.2} mm", cx, cy),
            Unit::Mil => format!("X {:.1}  Y {:.1} mil", cx / 0.0254, cy / 0.0254),
        };
        let off = if self.snap_enabled {
            String::new()
        } else {
            self.t(" (off)")
        };
        let grid = match self.unit {
            Unit::Mm => self.tf("Grid: {} mm{}", &[&fmt_g(self.grid_mm), &off]),
            Unit::Mil => self.tf("Grid: {} mil{}", &[&fmt_g(self.grid_mm / 0.0254), &off]),
        };
        let layer = self.tf("Layer: {}", &[&self.current_layer]);
        let net_name = self.board.net_name(self.active_net.as_deref());
        let net = self.tf("Net: {}", &[&net_name]);
        let drc_text = match &self.drc_issues {
            Some(issues) => {
                let (e, w) = drc::summarize(issues);
                if e == 0 && w == 0 {
                    self.t("DRC: clean")
                } else {
                    format!(
                        "DRC: {}E · {}W{}",
                        e,
                        w,
                        if self.drc_stale { " *" } else { "" }
                    )
                }
            }
            None => String::new(),
        };
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(hint).size(12.0).color(pal.text)).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(coords)
                        .size(12.0)
                        .color(pal.secondary)
                        .monospace(),
                );
                ui.separator();
                ui.label(RichText::new(grid).size(12.0).color(pal.secondary));
                ui.separator();
                ui.label(RichText::new(net).size(12.0).color(pal.secondary));
                ui.separator();
                ui.label(RichText::new(layer).size(12.0).color(pal.secondary));
                if !drc_text.is_empty() {
                    ui.separator();
                    ui.label(RichText::new(drc_text).size(12.0).color(pal.secondary));
                }
            });
        });
    }
}

pub fn primary_button(ui: &mut Ui, pal: &Palette, text: &str) -> egui::Response {
    accent_button(ui, pal, text)
}
