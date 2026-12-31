//! Modal dialogs: new board, board setup, Gerber export, nets, confirmations, help.

use std::path::PathBuf;

use eframe::egui::{
    self, Align, Align2, Color32, Context, DragValue, Frame, Key, Layout, Margin, Order,
    RichText, Sense, Stroke, TextEdit, Ui, Vec2,
};
use fariseda_core::examples;
use fariseda_core::gerber::LAYER_EXPORTS;

use crate::app::App;
use crate::panels::primary_button;
use crate::theme::Palette;

fn dim_screen(ctx: &Context) {
    egui::Area::new(egui::Id::new("modal_dim"))
        .order(Order::Middle)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| {
            let (rect, _resp) =
                ui.allocate_exact_size(ctx.screen_rect().size(), Sense::click_and_drag());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(115));
        });
}

fn modal_frame(ctx: &Context, pal: &Palette, id: &'static str, width: f32, add: impl FnOnce(&mut Ui)) {
    egui::Area::new(egui::Id::new(id))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::window(&ctx.style())
                .fill(pal.window)
                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                .rounding(10.0)
                .inner_margin(Margin::same(16.0))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.visuals_mut().window_stroke = Stroke::new(1.0_f32, pal.border);
                    add(ui);
                });
        });
}

fn field_label(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(pal.secondary));
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(16.0).strong());
}

fn error_text(ui: &mut Ui, pal: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(
        RichText::new(text)
            .size(12.0)
            .color(Color32::from_rgb(0xd9, 0x53, 0x53)),
    );
    let _ = pal;
}

fn danger_button(ui: &mut Ui, pal: &Palette, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(pal.danger)
            .stroke(Stroke::new(1.0_f32, pal.danger)),
    )
}

impl App {
    pub fn dialogs_ui(&mut self, ctx: &Context) {
        if !self.any_dialog_open() {
            return;
        }
        let pal = self.pal();
        let esc = ctx.input(|i| i.key_pressed(Key::Escape));
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        dim_screen(ctx);

        // ---------------------------------------------------------- New board
        if let Some(mut dlg) = self.new_dialog.take() {
            let mut create = false;
            let mut cancel = false;
            modal_frame(ctx, &pal, "dialog_new_board", 360.0, |ui| {
                heading(ui, &self.t("New Board"));
                ui.add_space(8.0);
                field_label(ui, &pal, &self.t("Board name"));
                ui.add(
                    TextEdit::singleline(&mut dlg.name)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.t("Width")).size(12.0).color(pal.secondary));
                    ui.add(
                        DragValue::new(&mut dlg.w)
                            .speed(1.0)
                            .range(5.0..=500.0)
                            .fixed_decimals(1)
                            .suffix(" mm"),
                    );
                    ui.label(RichText::new(self.t("Height")).size(12.0).color(pal.secondary));
                    ui.add(
                        DragValue::new(&mut dlg.h)
                            .speed(1.0)
                            .range(5.0..=500.0)
                            .fixed_decimals(1)
                            .suffix(" mm"),
                    );
                });
                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("Create Board")).clicked() {
                        create = true;
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if create || (enter && !cancel) {
                let name = if dlg.name.trim().is_empty() {
                    self.t("Untitled")
                } else {
                    dlg.name.trim().to_string()
                };
                let w = dlg.w.clamp(5.0, 500.0);
                let h = dlg.h.clamp(5.0, 500.0);
                let board = examples::blank_board(w, h, &name);
                self.load_board(board, None);
            } else if !(cancel || esc) {
                self.new_dialog = Some(dlg);
            }
        }

        // ---------------------------------------------------------- Board setup
        if let Some(mut dlg) = self.setup_dialog.take() {
            let mut apply = false;
            let mut cancel = false;
            modal_frame(ctx, &pal, "dialog_board_setup", 420.0, |ui| {
                heading(ui, &self.t("Board Setup"));
                ui.add_space(8.0);
                field_label(ui, &pal, &self.t("Board name"));
                ui.add(
                    TextEdit::singleline(&mut dlg.name)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                if dlg.rect_outline {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(self.t("Width")).size(12.0).color(pal.secondary));
                        ui.add(
                            DragValue::new(&mut dlg.w)
                                .speed(0.5)
                                .range(5.0..=1000.0)
                                .fixed_decimals(2)
                                .suffix(" mm"),
                        );
                        ui.label(RichText::new(self.t("Height")).size(12.0).color(pal.secondary));
                        ui.add(
                            DragValue::new(&mut dlg.h)
                                .speed(0.5)
                                .range(5.0..=1000.0)
                                .fixed_decimals(2)
                                .suffix(" mm"),
                        );
                    });
                } else {
                    ui.label(
                        RichText::new(self.tf(
                            "Outline has {} vertices (not a rectangle). Reshape it on the canvas with the Rect / Poly outline tools.",
                            &[&dlg.vertex_count.to_string()],
                        ))
                        .size(11.5)
                        .color(pal.secondary),
                    );
                }
                ui.add_space(10.0);
                ui.label(
                    RichText::new(self.t("DESIGN RULES"))
                        .size(11.0)
                        .strong()
                        .color(pal.secondary),
                );
                ui.add_space(4.0);
                egui::Grid::new("setup_rules_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        let row = |ui: &mut Ui, label: &str, v: &mut f64, lo: f64, hi: f64| {
                            ui.label(RichText::new(label).size(12.0).color(pal.text));
                            ui.add(
                                DragValue::new(v)
                                    .speed(0.01)
                                    .range(lo..=hi)
                                    .fixed_decimals(3)
                                    .suffix(" mm"),
                            );
                            ui.end_row();
                        };
                        row(ui, &self.t("Minimum track width"), &mut dlg.min_width, 0.05, 5.0);
                        row(ui, &self.t("Minimum clearance"), &mut dlg.min_clearance, 0.0, 5.0);
                        row(ui, &self.t("Minimum drill hole"), &mut dlg.min_hole, 0.05, 5.0);
                        row(ui, &self.t("Edge clearance"), &mut dlg.edge_clearance, 0.0, 5.0);
                    });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(self.t("Rules are checked by DRC (F9)."))
                        .size(11.0)
                        .color(pal.secondary),
                );
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("Apply")).clicked() {
                        apply = true;
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if apply && !esc {
                self.apply_setup_dialog(&dlg);
            } else if !(cancel || esc) {
                self.setup_dialog = Some(dlg);
            }
        }

        // ---------------------------------------------------------- Export Gerber ZIP
        if let Some(mut dlg) = self.export_dialog.take() {
            let mut export = false;
            let mut cancel = false;
            modal_frame(ctx, &pal, "dialog_export", 500.0, |ui| {
                heading(ui, &self.t("Export Gerber Package"));
                ui.add_space(4.0);
                let desc = self.wrap(
                    ui,
                    &self.logical("Selected layers are written as Gerber RS-274X / Excellon files into a single ZIP archive."),
                    11.5,
                );
                ui.label(RichText::new(desc).size(11.5).color(pal.secondary));
                ui.add_space(8.0);
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 170.0),
                    Sense::hover(),
                );
                let painter = ui.painter().with_clip_rect(rect);
                Self::paint_board_mini(&painter, rect, &self.board);
                ui.add_space(8.0);
                ui.label(
                    RichText::new(self.t("LAYERS"))
                        .size(11.0)
                        .strong()
                        .color(pal.secondary),
                );
                ui.add_space(2.0);
                let lang = self.lang;
                for (i, (key, suffix, desc)) in LAYER_EXPORTS.iter().enumerate() {
                    let label = crate::i18n::tf(
                        lang,
                        "{}  —  {}  ({})",
                        &[key, crate::i18n::plain(lang, desc), suffix],
                    );
                    ui.checkbox(&mut dlg.layers[i], label);
                }
                ui.add_space(8.0);
                field_label(ui, &pal, &self.t("Output file"));
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut dlg.path)
                            .desired_width(ui.available_width() - 92.0),
                    );
                    if ui.button(self.t("Browse…")).clicked() {
                        let cur = PathBuf::from(dlg.path.trim());
                        let name = cur
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "board-gerbers.zip".to_string());
                        let dir = cur
                            .parent()
                            .filter(|p| !p.as_os_str().is_empty())
                            .map(|p| p.to_path_buf())
                            .or_else(|| {
                                std::env::var("HOME")
                                    .ok()
                                    .map(|h| PathBuf::from(h).join("Desktop"))
                            })
                            .unwrap_or_default();
                        let title = crate::i18n::t(lang, "Export Gerber ZIP");
                        let zip_filter = crate::i18n::t(lang, "ZIP archive");
                        if let Some(p) = rfd::FileDialog::new()
                            .set_title(title)
                            .set_directory(dir)
                            .set_file_name(name)
                            .add_filter(zip_filter, &["zip"])
                            .save_file()
                        {
                            dlg.path = p.display().to_string();
                            dlg.error = None;
                        }
                    }
                });
                if let Some(err) = &dlg.error {
                    error_text(ui, &pal, err);
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("Export")).clicked() {
                        export = true;
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if export && !esc {
                self.export_dialog = Some(dlg);
                self.run_export();
            } else if !(cancel || esc) {
                self.export_dialog = Some(dlg);
            }
        }

        // ---------------------------------------------------------- Export result
        if let Some(res) = self.export_result.take() {
            let mut close = false;
            let mut reveal = false;
            modal_frame(ctx, &pal, "dialog_export_result", 480.0, |ui| {
                heading(ui, &self.t("Export Complete"));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(self.tf(
                        "Exported {} files to:\n{}",
                        &[&res.entries.len().to_string(), &res.path.display().to_string()],
                    ))
                    .size(12.0)
                    .color(pal.text),
                );
                ui.add_space(8.0);
                Frame::none()
                    .fill(pal.field)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(6.0)
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (name, size, desc) in &res.entries {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(name)
                                        .size(12.0)
                                        .monospace()
                                        .color(pal.text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(self.tf("{} bytes", &[&size.to_string()]))
                                            .size(11.0)
                                            .color(pal.secondary),
                                    );
                                });
                            });
                            ui.label(
                                RichText::new(self.t(desc))
                                    .size(10.5)
                                    .color(pal.secondary),
                            );
                        }
                    });
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("OK")).clicked() {
                        close = true;
                    }
                    if ui.button(self.t("Show in Finder")).clicked() {
                        reveal = true;
                    }
                });
            });
            if reveal {
                let _ = std::process::Command::new("open")
                    .arg("-R")
                    .arg(&res.path)
                    .spawn();
            }
            if !(close || esc) {
                self.export_result = Some(res);
            }
        }

        // ---------------------------------------------------------- New / rename net
        if let Some(mut dlg) = self.net_dialog.take() {
            let renaming = dlg.rename_id.is_some();
            let mut ok = false;
            let mut cancel = false;
            modal_frame(ctx, &pal, "dialog_net", 340.0, |ui| {
                heading(ui, &self.t(if renaming { "Rename Net" } else { "New Net" }));
                ui.add_space(8.0);
                field_label(ui, &pal, &self.t("Net name"));
                let resp = ui.add(
                    TextEdit::singleline(&mut dlg.name)
                        .desired_width(f32::INFINITY),
                );
                if ui.memory(|m| m.focused().is_none()) {
                    resp.request_focus();
                }
                if let Some(err) = &dlg.error {
                    error_text(ui, &pal, err);
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t(if renaming { "Rename" } else { "Create" })).clicked() {
                        ok = true;
                    }
                    if ui.button(self.t("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if (ok || enter) && !cancel && !esc {
                self.apply_net_dialog(dlg);
            } else if !(cancel || esc) {
                self.net_dialog = Some(dlg);
            }
        }

        // ---------------------------------------------------------- Confirm net delete
        if let Some(nid) = self.confirm_net_delete.clone() {
            let mut delete = false;
            let mut cancel = false;
            match self.board.net(Some(&nid)).map(|n| n.name.clone()) {
                None => {
                    self.confirm_net_delete = None;
                }
                Some(name) => {
                    modal_frame(ctx, &pal, "dialog_delete_net", 400.0, |ui| {
                        heading(ui, &self.t("Delete Net"));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(self.tf(
                                "Delete net “{}”? Its pads will be unassigned and tracks/vias stay but lose their net.",
                                &[&name],
                            ))
                            .size(12.5)
                            .color(pal.text),
                        );
                        ui.add_space(14.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_button(ui, &pal, &self.t("Delete")).clicked() {
                                delete = true;
                            }
                            if ui.button(self.t("Cancel")).clicked() {
                                cancel = true;
                            }
                        });
                    });
                    if delete && !esc {
                        self.delete_net(&nid);
                        self.confirm_net_delete = None;
                    } else if cancel || esc {
                        self.confirm_net_delete = None;
                    }
                }
            }
        }

        // ---------------------------------------------------------- Confirm unsaved changes
        if let Some(dlg) = self.confirm_dialog.take() {
            let mut save = false;
            let mut discard = false;
            let mut cancel = false;
            match &dlg.action {
                crate::app::PendingAction::Quit => {
                    modal_frame(ctx, &pal, "dialog_confirm", 420.0, |ui| {
                        heading(ui, &self.t("Unsaved Changes"));
                        ui.add_space(8.0);
                        let msg = self.wrap(
                            ui,
                            &self.tf_logical(
                                "“{}” has unsaved changes.\nSave them before quitting?",
                                &[&self.board.name],
                            ),
                            12.5,
                        );
                        ui.label(RichText::new(msg).size(12.5).color(pal.text));
                        if let Some(err) = &dlg.error {
                            error_text(ui, &pal, err);
                        }
                        ui.add_space(14.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, &pal, &self.t("Save")).clicked() {
                                save = true;
                            }
                            if ui.button(self.t("Discard")).clicked() {
                                discard = true;
                            }
                            if ui.button(self.t("Cancel")).clicked() {
                                cancel = true;
                            }
                        });
                    });
                }
                pending => {
                    let is_open = matches!(pending, crate::app::PendingAction::OpenDialog);
                    modal_frame(ctx, &pal, "dialog_confirm", 420.0, |ui| {
                        heading(ui, &self.t("Unsaved Changes"));
                        ui.add_space(8.0);
                        let reason = self.logical(if is_open { "opening another board" } else { "starting a new board" });
                        let msg = self.wrap(
                            ui,
                            &self.tf_logical(
                                "“{}” has unsaved changes.\nSave them before {}?",
                                &[&self.board.name, &reason],
                            ),
                            12.5,
                        );
                        ui.label(RichText::new(msg).size(12.5).color(pal.text));
                        if let Some(err) = &dlg.error {
                            error_text(ui, &pal, err);
                        }
                        ui.add_space(14.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, &pal, &self.t("Save")).clicked() {
                                save = true;
                            }
                            if ui.button(self.t("Discard")).clicked() {
                                discard = true;
                            }
                            if ui.button(self.t("Cancel")).clicked() {
                                cancel = true;
                            }
                        });
                    });
                }
            }
            if save {
                if self.save(ctx) {
                    let action = dlg.action.clone();
                    self.perform_action(ctx, action);
                } else if self.error_dialog.is_some() {
                    // the save error dialog takes over
                } else {
                    // user cancelled the file picker: keep this dialog open
                    self.confirm_dialog = Some(dlg);
                }
            } else if discard && !esc {
                self.dirty = false;
                let action = dlg.action.clone();
                self.perform_action(ctx, action);
            } else if !(cancel || esc) {
                self.confirm_dialog = Some(dlg);
            }
        }

        // ---------------------------------------------------------- Error message
        if let Some((title, msg)) = self.error_dialog.take() {
            let mut close = false;
            modal_frame(ctx, &pal, "dialog_error", 420.0, |ui| {
                heading(ui, &title);
                ui.add_space(8.0);
                ui.label(RichText::new(&msg).size(12.5).color(pal.text));
                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("OK")).clicked() {
                        close = true;
                    }
                });
            });
            if !(close || esc) {
                self.error_dialog = Some((title, msg));
            }
        }

        // ---------------------------------------------------------- Keyboard shortcuts
        if self.show_shortcuts {
            let mut close = false;
            modal_frame(ctx, &pal, "dialog_shortcuts", 580.0, |ui| {
                heading(ui, &self.t("Keyboard Shortcuts"));
                ui.add_space(8.0);
                let rows: [(&str, &str); 20] = [
                    ("1 – 7", "Select / Route / Via / Net / Measure / Rect / Poly tools"),
                    ("X", "Switch copper layer (drops a via while routing)"),
                    ("R", "Rotate selection, or rotate the footprint being placed"),
                    ("F", "Flip footprints to the other side, or flip the one being placed"),
                    ("Del", "Delete selection"),
                    ("Esc", "Cancel the current tool or clear selection"),
                    ("Enter", "Finish the route, or close a polygon outline"),
                    ("G", "Toggle grid snapping"),
                    ("Home / 0", "Fit the board in view"),
                    ("+ / -", "Zoom in / out"),
                    ("Wheel / pinch", "Zoom at the cursor"),
                    ("Middle drag", "Pan the view"),
                    ("Arrow keys", "Nudge selection by one grid step (Shift = 5×)"),
                    ("Cmd+Z / Cmd+Shift+Z", "Undo / Redo"),
                    ("Cmd+A", "Select all"),
                    ("Cmd+S / Cmd+Shift+S", "Save / Save As"),
                    ("Cmd+N / Cmd+O", "New Board / Open Board"),
                    ("Cmd+E", "Export Gerber ZIP"),
                    ("F9", "Run design rule check"),
                    ("Cmd+Q", "Quit FarisEDA"),
                ];
                for (key, desc) in rows {
                    let key_label = match key {
                        "Wheel / pinch" | "Middle drag" | "Arrow keys" => self.t(key),
                        _ => key.to_string(),
                    };
                    let desc_text = self.t(desc);
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(170.0, 18.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.label(RichText::new(key_label).size(12.0).strong().color(pal.gold));
                            },
                        );
                        ui.add(
                            egui::Label::new(RichText::new(desc_text).size(12.0).color(pal.text)).wrap(),
                        );
                    });
                }
                ui.add_space(8.0);
                let tip = self.wrap(
                    ui,
                    &self.logical("Routing: click a net pad or empty start point, click to place corners, press X to drop a via and switch layer, then click a pad on the same net (or press Enter / double-click) to finish. Assign nets to pads with the Net tool (4) and the Nets panel."),
                    11.0,
                );
                ui.label(RichText::new(tip).size(11.0).color(pal.secondary));
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("Close")).clicked() {
                        close = true;
                    }
                });
            });
            if close || esc {
                self.show_shortcuts = false;
            }
        }

        // ---------------------------------------------------------- About
        if self.show_about {
            let mut close = false;
            modal_frame(ctx, &pal, "dialog_about", 420.0, |ui| {
                heading(ui, "FarisEDA 0.1.0");
                ui.add_space(8.0);
                let about = self.wrap(
                    ui,
                    &self.logical("A desktop EDA app for PCB design: footprint library, 2-layer layout, interactive routing, DRC and Gerber export."),
                    12.5,
                );
                ui.label(RichText::new(about).size(12.5).color(pal.text));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(self.t("Built with Rust and egui."))
                        .size(12.0)
                        .color(pal.secondary),
                );
                let format = self.wrap(
                    ui,
                    &self.logical("Board format: .fedproj (JSON) · Export: Gerber RS-274X + Excellon drill"),
                    11.0,
                );
                ui.label(RichText::new(format).size(11.0).color(pal.secondary));
                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, &pal, &self.t("OK")).clicked() {
                        close = true;
                    }
                });
            });
            if close || esc {
                self.show_about = false;
            }
        }
    }
}
