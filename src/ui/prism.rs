//! Prism Launcher style layout. The colors come from the main theme in `ui.rs`.

use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Margin, RichText, Rounding, Stroke, Ui,
};

use crate::app::{
    Action, App, CreateCategory, CreateDialog, Dialog, ExploreKind, ExploreSource, ExportDialog,
    VersionTab, INST_TAB_LOG, INST_TAB_MODS, INST_TAB_OTHER_LOGS, INST_TAB_RESOURCE_PACKS,
    INST_TAB_SHADER_PACKS, INST_TAB_VERSION, INST_TAB_WORLDS,
};
use crate::export::{self, ExportTarget};
use crate::instances::Instance;

use super::*;

// ---------- icons ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ic {
    None,
    Plus,
    Folder,
    Settings,
    Help,
    User,
    Play,
    Stop,
    Edit,
    Export,
    Copy,
    Delete,
    Close,
    Search,
    Download,
    File,
    Version,
    Mods,
    Image,
    Star,
    Globe,
    Logs,
    Check,
    Refresh,
    ChevronDown,
    ChevronRight,
}

fn p_icon(p: &egui::Painter, c: egui::Pos2, s: f32, ic: Ic, col: Color32) {
    let st = Stroke::new(1.5, col);
    let h = s * 0.5;
    let v = |x: f32, y: f32| c + egui::vec2(x * h, y * h);
    match ic {
        Ic::None => {}
        Ic::Plus => {
            p.line_segment([v(-0.7, 0.0), v(0.7, 0.0)], st);
            p.line_segment([v(0.0, -0.7), v(0.0, 0.7)], st);
        }
        Ic::Folder => {
            let r = egui::Rect::from_center_size(c + egui::vec2(0.0, h * 0.1), egui::vec2(s * 0.9, s * 0.68));
            p.rect_stroke(r, Rounding::same(2.0), st);
            p.line_segment([v(-0.45, -0.32), v(-0.15, -0.32)], st);
            p.line_segment([v(-0.15, -0.32), v(-0.05, -0.48)], st);
            p.line_segment([v(-0.05, -0.48), v(0.3, -0.48)], st);
        }
        Ic::Settings => {
            p.circle_stroke(c, s * 0.24, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let d = egui::vec2(a.cos(), a.sin());
                p.line_segment([c + d * (s * 0.34), c + d * (s * 0.48)], st);
            }
        }
        Ic::Help => {
            p.circle_stroke(c, s * 0.45, st);
            p.text(c, Align2::CENTER_CENTER, "?", FontId::new(s * 0.9, FontFamily::Proportional), col);
        }
        Ic::User => {
            p.circle_stroke(c + egui::vec2(0.0, -h * 0.35), h * 0.3, st);
            let r = egui::Rect::from_center_size(c + egui::vec2(0.0, h * 0.55), egui::vec2(s * 0.75, s * 0.45));
            p.rect_stroke(r, Rounding::same(s * 0.2), st);
        }
        Ic::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![v(-0.45, -0.62), v(-0.45, 0.62), v(0.65, 0.0)],
                col,
                Stroke::NONE,
            ));
        }
        Ic::Stop => {
            let r = egui::Rect::from_center_size(c, egui::vec2(s * 0.55, s * 0.55));
            p.rect_filled(r, Rounding::same(1.0), col);
        }
        Ic::Edit => {
            p.line_segment([v(-0.55, 0.6), v(0.3, -0.45)], st);
            p.line_segment([v(0.3, -0.45), v(0.6, -0.6)], st);
            p.line_segment([v(0.6, -0.6), v(0.58, -0.22)], st);
        }
        Ic::Export => {
            p.line_segment([v(0.0, 0.35), v(0.0, -0.65)], st);
            p.line_segment([v(-0.35, -0.3), v(0.0, -0.65)], st);
            p.line_segment([v(0.35, -0.3), v(0.0, -0.65)], st);
            p.line_segment([v(-0.6, 0.4), v(-0.6, 0.65)], st);
            p.line_segment([v(-0.6, 0.65), v(0.6, 0.65)], st);
            p.line_segment([v(0.6, 0.65), v(0.6, 0.4)], st);
        }
        Ic::Copy => {
            let a = egui::Rect::from_center_size(c + egui::vec2(-h * 0.18, -h * 0.18), egui::vec2(s * 0.62, s * 0.62));
            let b = egui::Rect::from_center_size(c + egui::vec2(h * 0.18, h * 0.18), egui::vec2(s * 0.62, s * 0.62));
            p.rect_stroke(a, Rounding::same(1.5), st);
            p.rect_stroke(b, Rounding::same(1.5), st);
        }
        Ic::Delete => {
            p.line_segment([v(-0.55, -0.45), v(0.55, -0.45)], st);
            p.line_segment([v(-0.3, -0.6), v(0.3, -0.6)], st);
            p.line_segment([v(-0.42, -0.45), v(-0.32, 0.62)], st);
            p.line_segment([v(-0.32, 0.62), v(0.32, 0.62)], st);
            p.line_segment([v(0.32, 0.62), v(0.42, -0.45)], st);
            p.line_segment([v(-0.15, -0.25), v(-0.15, 0.4)], st);
            p.line_segment([v(0.15, -0.25), v(0.15, 0.4)], st);
        }
        Ic::Close => {
            p.line_segment([v(-0.55, -0.55), v(0.55, 0.55)], st);
            p.line_segment([v(-0.55, 0.55), v(0.55, -0.55)], st);
        }
        Ic::Search => {
            p.circle_stroke(c + egui::vec2(-h * 0.18, -h * 0.18), s * 0.28, st);
            p.line_segment([v(0.12, 0.12), v(0.55, 0.55)], st);
        }
        Ic::Download => {
            p.line_segment([v(0.0, -0.65), v(0.0, 0.3)], st);
            p.line_segment([v(-0.35, 0.0), v(0.0, 0.35)], st);
            p.line_segment([v(0.35, 0.0), v(0.0, 0.35)], st);
            p.line_segment([v(-0.55, 0.62), v(0.55, 0.62)], st);
        }
        Ic::File | Ic::Logs => {
            let r = egui::Rect::from_center_size(c, egui::vec2(s * 0.7, s * 0.86));
            p.rect_stroke(r, Rounding::same(1.5), st);
            if ic == Ic::Logs {
                for dy in [-0.22_f32, 0.0, 0.22] {
                    p.line_segment([v(-0.22, dy), v(0.22, dy)], st);
                }
            }
        }
        Ic::Version => {
            for dy in [-0.4_f32, 0.0, 0.4] {
                p.line_segment([v(-0.55, dy), v(0.55, dy)], st);
            }
        }
        Ic::Mods => {
            for (dx, dy) in [(-0.32_f32, -0.32_f32), (0.32, -0.32), (-0.32, 0.32), (0.32, 0.32)] {
                let r = egui::Rect::from_center_size(c + egui::vec2(dx * h, dy * h), egui::vec2(s * 0.32, s * 0.32));
                p.rect_stroke(r, Rounding::same(1.5), st);
            }
        }
        Ic::Image => {
            let r = egui::Rect::from_center_size(c, egui::vec2(s * 0.86, s * 0.7));
            p.rect_stroke(r, Rounding::same(1.5), st);
            p.circle_filled(v(-0.22, -0.15), s * 0.08, col);
            p.line_segment([v(-0.38, 0.28), v(-0.05, -0.02)], st);
            p.line_segment([v(-0.05, -0.02), v(0.18, 0.2)], st);
            p.line_segment([v(0.18, 0.2), v(0.38, 0.02)], st);
        }
        Ic::Star => {
            let pts = vec![v(0.0, -0.65), v(0.18, -0.18), v(0.65, 0.0), v(0.18, 0.18), v(0.0, 0.65), v(-0.18, 0.18), v(-0.65, 0.0), v(-0.18, -0.18)];
            p.add(egui::Shape::closed_line(pts, st));
        }
        Ic::Globe => {
            p.circle_stroke(c, s * 0.45, st);
            p.line_segment([v(-0.45, 0.0), v(0.45, 0.0)], st);
            p.line_segment([v(0.0, -0.45), v(0.0, 0.45)], st);
            p.line_segment([v(-0.32, -0.28), v(0.32, -0.28)], st);
            p.line_segment([v(-0.32, 0.28), v(0.32, 0.28)], st);
        }
        Ic::Check => {
            p.line_segment([v(-0.5, 0.0), v(-0.12, 0.38)], Stroke::new(1.7, col));
            p.line_segment([v(-0.12, 0.38), v(0.55, -0.4)], Stroke::new(1.7, col));
        }
        Ic::Refresh => {
            p.circle_stroke(c, s * 0.38, st);
            p.line_segment([v(0.12, -0.58), v(0.42, -0.38)], st);
            p.line_segment([v(0.12, -0.58), v(0.1, -0.2)], st);
        }
        Ic::ChevronDown => {
            p.line_segment([v(-0.45, -0.2), v(0.0, 0.25)], st);
            p.line_segment([v(0.0, 0.25), v(0.45, -0.2)], st);
        }
        Ic::ChevronRight => {
            p.line_segment([v(-0.2, -0.45), v(0.25, 0.0)], st);
            p.line_segment([v(0.25, 0.0), v(-0.2, 0.45)], st);
        }
    }
}

fn p_flat(
    ui: &mut Ui,
    ic: Ic,
    label: &str,
    enabled: bool,
    active: bool,
    height: f32,
    font_size: f32,
    full_width: bool,
    arrow: bool,
) -> egui::Response {
    let tcol = if enabled { TEXT } else { TEXT_DIM };
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::new(font_size, FontFamily::Proportional),
        tcol,
    );
    let icon_w = if ic == Ic::None { 0.0 } else { 20.0 };
    let arrow_w = if arrow { 16.0 } else { 0.0 };
    let content_w = icon_w + galley.size().x + arrow_w;
    let w = if full_width {
        ui.available_width()
    } else {
        content_w + 20.0
    };
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, height), sense);
    let hovered = enabled && resp.hovered();
    if active || hovered {
        let fill = if active {
            ACCENT
        } else {
            Color32::from_rgb(28, 28, 28)
        };
        ui.painter()
            .rect_filled(rect.shrink2(egui::vec2(0.0, 1.0)), Rounding::same(4.0), fill);
    }
    let start_x = if full_width {
        rect.min.x + 9.0
    } else {
        rect.center().x - content_w * 0.5
    };
    if ic != Ic::None {
        p_icon(ui.painter(), egui::pos2(start_x + 7.0, rect.center().y), 14.0, ic, tcol);
    }
    ui.painter().galley(
        egui::pos2(start_x + icon_w, rect.center().y - galley.size().y * 0.5),
        galley,
        tcol,
    );
    if arrow {
        p_icon(
            ui.painter(),
            egui::pos2(rect.max.x - 12.0, rect.center().y),
            10.0,
            Ic::ChevronDown,
            TEXT_MUTED,
        );
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn p_wide(ui: &mut Ui, ic: Ic, label: &str, enabled: bool) -> egui::Response {
    p_flat(ui, ic, label, enabled, false, 26.0, 13.5, true, false)
}

fn p_sep(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 24.0), egui::Sense::hover());
    ui.painter()
        .vline(rect.center().x, rect.y_range(), Stroke::new(1.0, BORDER));
}

fn p_vsep(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, height), egui::Sense::hover());
    ui.painter()
        .vline(rect.center().x, rect.y_range(), Stroke::new(1.0, BORDER));
}

fn p_menu(ui: &mut Ui, ic: Ic, label: &str, add: impl FnOnce(&mut Ui)) {
    let resp = p_flat(ui, ic, label, true, false, 30.0, 14.0, false, true);
    let id = ui.make_persistent_id(("p_menu", label));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let _ = egui::popup::popup_below_widget(
        ui,
        id,
        &resp,
        egui::popup::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(200.0);
            add(ui);
        },
    );
}

fn p_checkbox(ui: &mut Ui, checked: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
    let fill = if checked { SELECTION } else { BG_ELEVATED };
    ui.painter().rect_filled(rect, Rounding::same(3.0), fill);
    ui.painter().rect_stroke(
        rect,
        Rounding::same(3.0),
        Stroke::new(1.0, if checked { SELECTION } else { INPUT_BORDER }),
    );
    if checked {
        p_icon(ui.painter(), rect.center(), 12.0, Ic::Check, Color32::WHITE);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn p_page_item(ui: &mut Ui, ic: Ic, label: &str, active: bool) -> egui::Response {
    p_flat(ui, ic, label, true, active, 32.0, 13.5, true, false)
}

// ---------- draw ----------

pub fn draw(ctx: &egui::Context, app: &mut App) {
    if app.instance_open && app.selected.is_some() {
        p_instance_window(ctx, app);
    } else {
        p_status_bar(ctx, app);
        p_toolbar(ctx, app);
        p_instances(ctx, app);
    }
    if app.explore_open {
        p_explore_dialog(ctx, app);
    }
    super::dialogs(ctx, app);
    super::tasks_popup(ctx, app);
}

// ---------- main window ----------

fn p_status_bar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::bottom("p_status_bar")
        .frame(
            egui::Frame::none()
                .fill(BG_ELEVATED)
                .inner_margin(Margin {
                    left: 10.0,
                    right: 10.0,
                    top: 3.0,
                    bottom: 3.0,
                }),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(app.status.as_str()).size(12.0).color(TEXT_SOFT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let summary = app.java_summary();
                    ui.label(RichText::new(summary).size(12.0).color(TEXT_MUTED));
                });
            });
        });
}

fn p_toolbar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("p_main_toolbar")
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 8.0,
                right: 8.0,
                top: 5.0,
                bottom: 5.0,
            }),
        )
        .show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter()
                .hline(r.x_range(), r.max.y + 4.0, Stroke::new(1.0, BORDER));
            let acc_label = app
                .accounts
                .active_account()
                .map(|a| a.username.clone())
                .unwrap_or_else(|| "No Account".to_string());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                if p_flat(ui, Ic::Plus, "Add Instance", true, false, 30.0, 14.0, false, false)
                    .on_hover_text("Add a new instance.")
                    .clicked()
                {
                    app.open_create_dialog();
                }
                p_sep(ui);
                p_menu(ui, Ic::Folder, "Folders", |ui| {
                    if ui.button("Instances folder").clicked() {
                        crate::app::open_path(&app.dirs.instances);
                    }
                    if ui.button("Data folder").clicked() {
                        crate::app::open_path(&app.dirs.data);
                    }
                    if ui.button("Logs folder").clicked() {
                        crate::app::open_path(&app.dirs.logs);
                    }
                    if ui.button("Assets and libraries").clicked() {
                        crate::app::open_path(&app.dirs.assets);
                    }
                });
                if p_flat(ui, Ic::Settings, "Settings", true, false, 30.0, 14.0, false, false)
                    .on_hover_text("Java, memory and JVM defaults.")
                    .clicked()
                {
                    app.open_settings_dialog();
                }
                p_menu(ui, Ic::Help, "Help", |ui| {
                    if ui.button("About remc").clicked() {
                        app.dialog = Dialog::About;
                    }
                    if ui.button("Open logs folder").clicked() {
                        crate::app::open_path(&app.dirs.logs);
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    p_menu(ui, Ic::User, &acc_label, |ui| {
                        for acc in &app.accounts.list {
                            let active = app.accounts.active.as_deref() == Some(acc.id.as_str());
                            let text = if active {
                                format!("{}  (active)", acc.username)
                            } else {
                                acc.username.clone()
                            };
                            if ui.selectable_label(active, text).clicked() {
                                app.accounts.active = Some(acc.id.clone());
                                app.accounts.save(&app.dirs.data);
                            }
                        }
                        ui.separator();
                        if ui.button("Manage Accounts...").clicked() {
                            app.open_accounts_dialog();
                        }
                    });
                });
            });
        });
}

fn p_instances(ctx: &egui::Context, app: &mut App) {
    let mut action: Option<Action> = None;
    let inst: Option<Instance> = app
        .selected
        .as_ref()
        .and_then(|k| app.instances.iter().find(|i| &i.key == k))
        .cloned();

    egui::SidePanel::right("p_instance_toolbar")
        .resizable(false)
        .exact_width(132.0)
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 8.0,
                right: 8.0,
                top: 12.0,
                bottom: 12.0,
            }),
        )
        .show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter()
                .vline(r.min.x - 8.0, r.y_range(), Stroke::new(1.0, BORDER));
            match &inst {
                Some(i) => {
                    let (irect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 86.0),
                        egui::Sense::hover(),
                    );
                    let irect = egui::Rect::from_center_size(
                        egui::pos2(irect.center().x, irect.min.y + 40.0),
                        egui::vec2(80.0, 80.0),
                    );
                    paint_block(ui.painter(), irect, &i.icon);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 24.0),
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.label(
                                RichText::new(short_text(&i.name, 18))
                                    .size(13.5)
                                    .color(TEXT),
                            );
                        },
                    );
                    let (brect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 20.0),
                        egui::Sense::hover(),
                    );
                    paint_badge(ui.painter(), brect.center(), i, 116.0);
                }
                None => {
                    let _ = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 114.0),
                        egui::Sense::hover(),
                    );
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("No Instance Selected")
                                .size(12.5)
                                .color(TEXT_MUTED),
                        );
                    });
                }
            }
            ui.add_space(4.0);
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            let can_launch = inst.as_ref().map(|i| app.can_launch(i)).unwrap_or(false);
            let running = inst
                .as_ref()
                .map(|i| app.running.contains_key(&i.key))
                .unwrap_or(false);
            if p_wide(ui, Ic::Play, "Launch", can_launch).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Launch(i.key.clone()));
                }
            }
            if p_wide(ui, Ic::Stop, "Kill", running).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Kill(i.key.clone()));
                }
            }
            ui.add_space(4.0);
            if p_wide(ui, Ic::Edit, "Edit", inst.is_some()).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Edit(i.key.clone()));
                }
            }
            if p_wide(ui, Ic::Folder, "Folder", inst.is_some()).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::OpenFolder(i.key.clone()));
                }
            }
            if p_wide(ui, Ic::Export, "Export", inst.is_some()).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Export(i.key.clone()));
                }
            }
            if p_wide(ui, Ic::Copy, "Copy", inst.is_some()).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Copy(i.key.clone()));
                }
            }
            if p_wide(ui, Ic::Delete, "Delete", inst.is_some()).clicked() {
                if let Some(i) = &inst {
                    action = Some(Action::Delete(i.key.clone()));
                }
            }
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 14.0,
                right: 10.0,
                top: 10.0,
                bottom: 10.0,
            }),
        )
        .show(ctx, |ui| {
            if app.instances.is_empty() {
                ui.add_space(80.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("No instances yet.").size(15.0).color(TEXT_MUTED));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Create an instance to start playing Minecraft.")
                            .size(13.0)
                            .color(TEXT_DIM),
                    );
                    ui.add_space(12.0);
                    if btn_primary_icon(ui, BtnIcon::Plus, "Add Instance").clicked() {
                        app.open_create_dialog();
                    }
                });
                return;
            }
            let instances = app.instances.clone();
            let mut groups: Vec<String> = vec![String::new()];
            let mut others: Vec<String> = instances
                .iter()
                .filter(|i| !i.group.is_empty())
                .map(|i| i.group.clone())
                .collect();
            others.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
            others.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            groups.extend(others);

            egui::ScrollArea::vertical()
                .id_salt("p_instances_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for gname in groups {
                        let list: Vec<&Instance> =
                            instances.iter().filter(|i| i.group == gname).collect();
                        if list.is_empty() {
                            continue;
                        }
                        let title = if gname.is_empty() {
                            "Ungrouped".to_string()
                        } else {
                            gname.clone()
                        };
                        let gid = ui.make_persistent_id(("p_group", &gname));
                        let mut open = ui.memory(|m| m.data.get_temp::<bool>(gid)).unwrap_or(true);
                        let (hrect, hresp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 26.0),
                            egui::Sense::click(),
                        );
                        let col = if hresp.hovered() { TEXT } else { TEXT_SOFT };
                        p_icon(
                            ui.painter(),
                            egui::pos2(hrect.min.x + 7.0, hrect.center().y),
                            11.0,
                            if open { Ic::ChevronDown } else { Ic::ChevronRight },
                            TEXT_MUTED,
                        );
                        let galley = ui.painter().layout_no_wrap(
                            title,
                            FontId::new(13.5, FontFamily::Proportional),
                            col,
                        );
                        ui.painter().galley(
                            egui::pos2(hrect.min.x + 20.0, hrect.center().y - galley.size().y * 0.5),
                            galley.clone(),
                            col,
                        );
                        ui.painter().hline(
                            (hrect.min.x + 26.0 + galley.size().x)..=hrect.max.x,
                            hrect.center().y,
                            Stroke::new(1.0, BORDER),
                        );
                        if hresp.clicked() {
                            open = !open;
                            ui.memory_mut(|m| m.data.insert_temp(gid, open));
                        }
                        if hresp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if open {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 8.0);
                                for i in list {
                                    if let Some(a) = p_tile(ui, app, i) {
                                        action = Some(a);
                                    }
                                }
                            });
                        }
                        ui.add_space(6.0);
                    }
                });
        });

    if let Some(a) = action {
        app.apply_action(a);
    }
}

/// Text and color of the small type/version badge, for example "1.21.1 - NeoForge".
fn inst_badge_text(inst: &Instance) -> String {
    let version = if inst.mc_version.is_empty() {
        "No version".to_string()
    } else {
        inst.mc_version.clone()
    };
    let kind = if inst.is_horizon() {
        "Horizon"
    } else if inst.is_neoforge() {
        "NeoForge"
    } else if inst.is_quilt() {
        "Quilt"
    } else if inst.is_fabric() {
        "Fabric"
    } else {
        "Vanilla"
    };
    format!("{version} - {kind}")
}

fn inst_badge_color(inst: &Instance) -> Color32 {
    if inst.is_horizon() {
        Color32::from_rgb(90, 215, 170)
    } else if inst.is_neoforge() {
        Color32::from_rgb(255, 158, 70)
    } else if inst.is_quilt() {
        Color32::from_rgb(190, 140, 255)
    } else if inst.is_fabric() {
        Color32::from_rgb(235, 205, 140)
    } else {
        Color32::from_rgb(125, 175, 255)
    }
}

fn paint_badge(painter: &egui::Painter, center: egui::Pos2, inst: &Instance, max_w: f32) {
    let color = inst_badge_color(inst);
    let text = short_text(&inst_badge_text(inst), 22);
    let galley = painter.layout_no_wrap(
        text,
        FontId::new(10.0, FontFamily::Proportional),
        color,
    );
    let w = (galley.size().x + 12.0).min(max_w);
    let rect = egui::Rect::from_center_size(center, egui::vec2(w, 17.0));
    painter.rect_filled(
        rect,
        Rounding::same(3.0),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(3.0),
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 130),
        ),
    );
    painter.galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
}

fn p_tile(ui: &mut Ui, app: &App, inst: &Instance) -> Option<Action> {
    let mut out: Option<Action> = None;
    let selected = app.selected.as_deref() == Some(inst.key.as_str());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(140.0, 136.0), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered && !selected {
        ui.painter()
            .rect_filled(rect.shrink(2.0), Rounding::same(6.0), Color32::from_rgb(18, 18, 18));
    }
    let irect = egui::Rect::from_min_size(
        egui::pos2(rect.center().x - 32.0, rect.min.y + 6.0),
        egui::vec2(64.0, 64.0),
    );
    paint_block(ui.painter(), irect, &inst.icon);
    if app.running.contains_key(&inst.key) {
        ui.painter()
            .circle_filled(irect.right_top() + egui::vec2(-2.0, 2.0), 4.0, GREEN);
    }
    if let Some(st) = app.installs.get(&inst.key) {
        if st.error.is_none() {
            let bar = egui::Rect::from_min_size(
                egui::pos2(irect.min.x, irect.max.y + 4.0),
                egui::vec2(64.0, 3.0),
            );
            ui.painter().rect_filled(bar, Rounding::same(2.0), ACCENT);
            let fill = egui::Rect::from_min_size(
                bar.min,
                egui::vec2(64.0 * st.frac.clamp(0.0, 1.0), 3.0),
            );
            ui.painter().rect_filled(fill, Rounding::same(2.0), GREEN);
        }
    }
    let name = short_text(&inst.name, 20);
    let color = if selected { Color32::WHITE } else { TEXT };
    let galley = ui.painter().layout_no_wrap(
        name,
        FontId::new(13.0, FontFamily::Proportional),
        color,
    );
    let cy = rect.min.y + 86.0;
    if selected {
        let lr = egui::Rect::from_center_size(
            egui::pos2(rect.center().x, cy),
            egui::vec2(galley.size().x + 12.0, 20.0),
        );
        ui.painter().rect_filled(lr, Rounding::same(2.0), SELECTION);
    }
    ui.painter().galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            cy - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    paint_badge(
        ui.painter(),
        egui::pos2(rect.center().x, rect.min.y + 112.0),
        inst,
        126.0,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.double_clicked() {
        out = Some(Action::Launch(inst.key.clone()));
    } else if resp.clicked() {
        out = Some(Action::Select(inst.key.clone()));
    }
    resp.context_menu(|ui| {
        if ui.button("Launch").clicked() {
            out = Some(Action::Launch(inst.key.clone()));
            ui.close_menu();
        }
        if ui.button("Kill").clicked() {
            out = Some(Action::Kill(inst.key.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Edit").clicked() {
            out = Some(Action::Edit(inst.key.clone()));
            ui.close_menu();
        }
        if ui.button("Folder").clicked() {
            out = Some(Action::OpenFolder(inst.key.clone()));
            ui.close_menu();
        }
        if ui.button("Export...").clicked() {
            out = Some(Action::Export(inst.key.clone()));
            ui.close_menu();
        }
        if ui.button("Copy...").clicked() {
            out = Some(Action::Copy(inst.key.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Delete").clicked() {
            out = Some(Action::Delete(inst.key.clone()));
            ui.close_menu();
        }
    });
    out
}

// ---------- instance window ----------

fn p_human_size(n: u64) -> String {
    if n >= 1_048_576 {
        format!("{:.1} MB", n as f64 / 1_048_576.0)
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

fn p_instance_window(ctx: &egui::Context, app: &mut App) {
    let Some(key) = app.selected.clone() else {
        return;
    };
    let Some(inst) = app.instances.iter().find(|i| i.key == key).cloned() else {
        return;
    };
    let mut close = false;
    let mut open_settings = false;
    let mut open_settings_version = false;
    let mut open_explore: Option<ExploreKind> = None;
    let mut switch_tab: Option<usize> = None;
    let mut reload_mods = false;
    let mut reload_worlds = false;

    egui::TopBottomPanel::bottom("p_inst_bottom")
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 10.0,
                right: 10.0,
                top: 6.0,
                bottom: 6.0,
            }),
        )
        .show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter()
                .hline(r.x_range(), r.min.y - 5.0, Stroke::new(1.0, BORDER));
            ui.horizontal(|ui| {
                if btn_ghost(ui, "Help").clicked() {
                    app.dialog = Dialog::About;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Close").clicked() {
                        close = true;
                    }
                    let running = app.running.contains_key(&key);
                    if btn_danger_enabled_icon(ui, running, BtnIcon::Stop, "Kill").clicked() {
                        app.kill_instance(&key);
                    }
                    let can = app.can_launch(&inst);
                    if btn_primary_enabled_icon(ui, can, BtnIcon::Play, "Launch").clicked() {
                        app.start_launch(key.clone());
                    }
                });
            });
        });

    egui::SidePanel::left("p_inst_pages")
        .resizable(false)
        .exact_width(176.0)
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 6.0,
                right: 6.0,
                top: 8.0,
                bottom: 8.0,
            }),
        )
        .show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter()
                .vline(r.max.x + 5.0, r.y_range(), Stroke::new(1.0, BORDER));
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            let pages: [(&str, Ic, usize); 7] = [
                ("Minecraft Log", Ic::Logs, INST_TAB_LOG),
                ("Version", Ic::Version, INST_TAB_VERSION),
                ("Mods", Ic::Mods, INST_TAB_MODS),
                ("Resource Packs", Ic::Image, INST_TAB_RESOURCE_PACKS),
                ("Shader packs", Ic::Star, INST_TAB_SHADER_PACKS),
                ("Worlds", Ic::Globe, INST_TAB_WORLDS),
                ("Other logs", Ic::File, INST_TAB_OTHER_LOGS),
            ];
            for (label, ic, idx) in pages {
                if p_page_item(ui, ic, label, app.tab == idx).clicked() {
                    switch_tab = Some(idx);
                }
                if idx == INST_TAB_VERSION && p_page_item(ui, Ic::Download, "Modrinth", false).clicked() {
                    open_explore = Some(ExploreKind::Mod);
                }
            }
            ui.add_space(6.0);
            if p_page_item(ui, Ic::Settings, "Settings", false).clicked() {
                open_settings = true;
            }
        });

    egui::SidePanel::right("p_inst_actions")
        .resizable(false)
        .exact_width(148.0)
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 8.0,
                right: 8.0,
                top: 12.0,
                bottom: 12.0,
            }),
        )
        .show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter()
                .vline(r.min.x - 8.0, r.y_range(), Stroke::new(1.0, BORDER));
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            match app.tab {
                INST_TAB_VERSION => {
                    if p_wide(ui, Ic::Edit, "Change Version", true).clicked() {
                        open_settings_version = true;
                    }
                    if p_wide(ui, Ic::Folder, "Open .minecraft", true).clicked() {
                        crate::app::open_path(&inst.minecraft_dir());
                    }
                }
                INST_TAB_MODS => {
                    if p_wide(ui, Ic::Download, "Download Mods", true).clicked() {
                        open_explore = Some(ExploreKind::Mod);
                    }
                    if p_wide(ui, Ic::Refresh, "Refresh", true).clicked() {
                        reload_mods = true;
                    }
                    if p_wide(ui, Ic::Folder, "View Folder", true).clicked() {
                        crate::app::open_path(&modrinth::mods_dir(&inst));
                    }
                }
                INST_TAB_RESOURCE_PACKS => {
                    if p_wide(ui, Ic::Download, "Download...", true).clicked() {
                        open_explore = Some(ExploreKind::ResourcePack);
                    }
                    if p_wide(ui, Ic::Folder, "View Folder", true).clicked() {
                        crate::app::open_path(&inst.minecraft_dir().join("resourcepacks"));
                    }
                }
                INST_TAB_SHADER_PACKS => {
                    if p_wide(ui, Ic::Download, "Download...", true).clicked() {
                        open_explore = Some(ExploreKind::ShaderPack);
                    }
                    if p_wide(ui, Ic::Folder, "View Folder", true).clicked() {
                        crate::app::open_path(&inst.minecraft_dir().join("shaderpacks"));
                    }
                }
                INST_TAB_WORLDS => {
                    if p_wide(ui, Ic::Folder, "View Folder", true).clicked() {
                        crate::app::open_path(&inst.saves_dir());
                    }
                    if p_wide(ui, Ic::Refresh, "Refresh", true).clicked() {
                        reload_worlds = true;
                    }
                }
                INST_TAB_LOG | INST_TAB_OTHER_LOGS => {
                    if p_wide(ui, Ic::Folder, "Logs Folder", true).clicked() {
                        crate::app::open_path(&app.dirs.logs);
                    }
                    if app.tab == INST_TAB_LOG
                        && p_wide(ui, Ic::Delete, "Clear Log", true).clicked()
                    {
                        if let Some(dq) = app.logs.get_mut(&key) {
                            dq.clear();
                        }
                    }
                }
                _ => {}
            }
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::none().fill(BG).inner_margin(Margin {
                left: 14.0,
                right: 12.0,
                top: 10.0,
                bottom: 10.0,
            }),
        )
        .show(ctx, |ui| {
            let title = match app.tab {
                INST_TAB_LOG => "Minecraft Log",
                INST_TAB_VERSION => "Version",
                INST_TAB_MODS => "Mods",
                INST_TAB_RESOURCE_PACKS => "Resource Packs",
                INST_TAB_SHADER_PACKS => "Shader packs",
                INST_TAB_WORLDS => "Worlds",
                INST_TAB_OTHER_LOGS => "Other logs",
                _ => "",
            };
            ui.label(RichText::new(title).size(17.0).strong().color(TEXT));
            ui.add_space(8.0);
            let inner_h = (ui.available_height() - 4.0).max(80.0);
            match app.tab {
                INST_TAB_LOG => p_log_page(ui, app, &inst, inner_h),
                INST_TAB_VERSION => p_version_page(ui, &inst),
                INST_TAB_MODS => super::mods_tab(ui, app, &inst, inner_h),
                INST_TAB_RESOURCE_PACKS => p_pack_files_page(
                    ui,
                    &inst,
                    "resourcepacks",
                    "No resource packs installed.",
                    inner_h,
                ),
                INST_TAB_SHADER_PACKS => p_pack_files_page(
                    ui,
                    &inst,
                    "shaderpacks",
                    "No shader packs installed.",
                    inner_h,
                ),
                INST_TAB_WORLDS => super::worlds_tab(ui, app, &inst, inner_h),
                INST_TAB_OTHER_LOGS => p_other_logs_page(ui, app, &inst, inner_h),
                _ => {}
            }
        });

    if let Some(t) = switch_tab {
        app.tab = t;
        if t == INST_TAB_WORLDS {
            app.load_worlds();
        }
        if t == INST_TAB_MODS {
            app.load_mods();
        }
    }
    if reload_mods {
        app.mods_for = None;
        app.load_mods();
    }
    if reload_worlds {
        app.worlds_for = None;
        app.load_worlds();
    }
    if open_settings {
        app.open_instance_settings(&key);
    }
    if open_settings_version {
        app.open_instance_settings(&key);
        if let Dialog::InstanceSettings(d) = &mut app.dialog {
            d.tab = 3;
        }
    }
    if let Some(kind) = open_explore {
        app.explore.target = Some(key.clone());
        app.open_explore(kind, app.explore.source);
    }
    if close {
        app.close_instance();
    }
}

fn p_log_page(ui: &mut Ui, app: &mut App, inst: &Instance, inner_h: f32) {
    let key = inst.key.clone();
    let install_state = app.installs.get(&key).cloned();
    let pid = app.running.get(&key).copied();
    ui.horizontal(|ui| {
        if let Some(st) = &install_state {
            if let Some(err) = &st.error {
                ui.label(RichText::new(format!("Install failed: {err}")).size(13.0).color(RED));
                if btn_secondary_small(ui, "Dismiss").clicked() {
                    app.installs.remove(&key);
                }
            } else {
                ui.label(RichText::new(st.status.as_str()).size(13.0).color(TEXT_MUTED));
                progress_bar(ui, st.frac);
                ui.label(
                    RichText::new(format!("{}%", (st.frac.clamp(0.0, 1.0) * 100.0).round() as i32))
                        .size(12.0)
                        .color(TEXT_MUTED),
                );
            }
        } else if let Some(pid) = pid {
            ui.label(RichText::new(format!("Running  (PID {pid})")).size(13.0).color(GREEN));
        } else if inst.mc_version.is_empty() {
            ui.label(
                RichText::new("No version selected. Use Settings > Version to pick one.")
                    .size(13.0)
                    .color(YELLOW),
            );
        } else if app.accounts.active_account().is_none() {
            ui.label(RichText::new("Add an offline account to play.").size(13.0).color(YELLOW));
        } else {
            let acc = app
                .accounts
                .active_account()
                .map(|a| a.username.clone())
                .unwrap_or_default();
            ui.label(
                RichText::new(format!("{}  |  Offline player: {acc}", inst.version_summary()))
                    .size(13.0)
                    .color(TEXT_MUTED),
            );
        }
    });
    ui.add_space(6.0);
    let console_h = (inner_h - 34.0).max(60.0);
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_height(console_h);
            ui.set_max_height(console_h);
            egui::ScrollArea::vertical()
                .id_salt("p_log_scroll")
                .max_height(console_h - 16.0)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if let Some(dq) = app.logs.get(&key) {
                        if dq.is_empty() {
                            ui.label(
                                RichText::new("No output yet.")
                                    .monospace()
                                    .size(12.5)
                                    .color(TEXT_DIM),
                            );
                        }
                        for line in dq {
                            ui.label(
                                RichText::new(line.text.as_str())
                                    .monospace()
                                    .size(12.5)
                                    .color(line.color.unwrap_or(TEXT_SOFT)),
                            );
                        }
                    }
                });
        });
}

fn p_version_page(ui: &mut Ui, inst: &Instance) {
    let mut rows: Vec<(String, String)> = Vec::new();
    rows.push((
        "Minecraft".to_string(),
        if inst.mc_version.is_empty() {
            "(not selected)".to_string()
        } else {
            inst.mc_version.clone()
        },
    ));
    if inst.is_fabric() {
        rows.push(("Fabric Loader".to_string(), inst.fabric_loader.clone()));
    } else if inst.is_quilt() {
        rows.push(("Quilt Loader".to_string(), inst.quilt_loader.clone()));
    } else if inst.is_neoforge() {
        rows.push(("NeoForge".to_string(), inst.neoforge_version.clone()));
    } else if inst.is_horizon() {
        rows.push((
            "Horizon".to_string(),
            if inst.horizon_version.is_empty() {
                "(not installed)".to_string()
            } else {
                inst.horizon_version.clone()
            },
        ));
        rows.push(("Mode".to_string(), "Offline single-player".to_string()));
    }
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(240.0, 22.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(RichText::new("Name").size(12.5).color(TEXT_MUTED));
                    },
                );
                ui.label(RichText::new("Version").size(12.5).color(TEXT_MUTED));
            });
            for (name, ver) in rows {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(240.0, 26.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(RichText::new(name).size(14.0).color(TEXT));
                        },
                    );
                    ui.label(RichText::new(ver).size(14.0).color(TEXT_SOFT));
                });
                ui.separator();
            }
        });
    ui.add_space(8.0);
    ui.label(
        RichText::new("Use Change Version to install or repair the version files.")
            .size(12.0)
            .color(TEXT_DIM),
    );
}

fn p_pack_files_page(ui: &mut Ui, inst: &Instance, folder: &str, empty: &str, inner_h: f32) {
    let dir = inst.minecraft_dir().join(folder);
    let mut files: Vec<(String, u64)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    files.push((name, m.len()));
                }
            }
        }
    }
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_height(inner_h);
            ui.set_max_height(inner_h);
            egui::ScrollArea::vertical()
                .id_salt(format!("p_pack_files_{folder}"))
                .max_height(inner_h - 16.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if files.is_empty() {
                        ui.label(RichText::new(empty).size(13.0).color(TEXT_MUTED));
                    }
                    for (name, size) in &files {
                        ui.horizontal(|ui| {
                            p_icon(
                                ui.painter(),
                                ui.cursor().min + egui::vec2(8.0, 11.0),
                                14.0,
                                Ic::File,
                                TEXT_MUTED,
                            );
                            let _ = ui.allocate_space(egui::vec2(20.0, 22.0));
                            ui.label(RichText::new(name.as_str()).size(13.5).color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(p_human_size(*size)).size(12.0).color(TEXT_DIM),
                                );
                            });
                        });
                        ui.separator();
                    }
                });
        });
}

fn p_other_logs_page(ui: &mut Ui, app: &App, inst: &Instance, inner_h: f32) {
    let mut files: Vec<(String, u64, bool)> = Vec::new();
    let log_file = app.dirs.logs.join(format!("{}.log", inst.key));
    if let Ok(m) = std::fs::metadata(&log_file) {
        files.push(("Latest launch log".to_string(), m.len(), true));
    }
    let crash_dir = inst.minecraft_dir().join("crash-reports");
    if let Ok(rd) = std::fs::read_dir(&crash_dir) {
        let mut crashes: Vec<(String, u64)> = Vec::new();
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    crashes.push((name, m.len()));
                }
            }
        }
        crashes.sort_by(|a, b| b.0.cmp(&a.0));
        for (n, s) in crashes {
            files.push((n, s, false));
        }
    }
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(Rounding::same(4.0))
        .inner_margin(Margin::same(8.0))
        .show(ui, |ui| {
            ui.set_min_height(inner_h);
            ui.set_max_height(inner_h);
            egui::ScrollArea::vertical()
                .id_salt("p_other_logs")
                .max_height(inner_h - 16.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if files.is_empty() {
                        ui.label(
                            RichText::new("No logs or crash reports yet.")
                                .size(13.0)
                                .color(TEXT_MUTED),
                        );
                    }
                    for (name, size, latest) in &files {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(name.as_str()).size(13.5).color(TEXT));
                            if *latest {
                                ui.label(RichText::new("(current)").size(11.5).color(GREEN));
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(p_human_size(*size)).size(12.0).color(TEXT_DIM),
                                );
                            });
                        });
                        ui.separator();
                    }
                });
        });
}

// ---------- download dialog (Modrinth / CurseForge) ----------

enum ExploreAction {
    Close,
    Kind(ExploreKind),
    Source(ExploreSource),
    Target(String),
    Search,
    Open(modrinth::SearchHit),
    Version(usize),
    OpenFile {
        project_id: String,
        title: String,
        version: modrinth::ModVersion,
    },
    CreateInstance,
}

fn p_source_row(
    ui: &mut Ui,
    source: ExploreSource,
    label: &str,
    color: Color32,
    active: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
    if active {
        ui.painter().rect_filled(rect, Rounding::same(4.0), ACCENT);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(22, 22, 22));
    }
    let c = egui::pos2(rect.min.x + 18.0, rect.center().y);
    ui.painter().circle_stroke(c, 8.0, Stroke::new(2.0, color));
    if source == ExploreSource::Modrinth {
        ui.painter().circle_filled(c, 3.0, color);
    } else {
        ui.painter().rect_filled(
            egui::Rect::from_center_size(c, egui::vec2(8.0, 6.0)),
            Rounding::same(1.0),
            color,
        );
    }
    ui.painter().text(
        egui::pos2(rect.min.x + 34.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(13.5, FontFamily::Proportional),
        if active { TEXT } else { TEXT_SOFT },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn p_explore_dialog(ctx: &egui::Context, app: &mut App) {
    let mut act: Option<ExploreAction> = None;
    let explore = app.explore.clone();
    let kind = explore.mode;
    let source = explore.source;
    let needs_mods = kind == ExploreKind::Mod;
    let targets: Vec<(String, String)> = app
        .instances
        .iter()
        .filter(|i| {
            if needs_mods {
                i.is_modded()
            } else {
                !i.mc_version.is_empty()
            }
        })
        .map(|i| (i.key.clone(), i.name.clone()))
        .collect();
    let target = app.explore_target_instance().cloned();
    let current_key = target.as_ref().map(|i| i.key.clone());
    let icons: Vec<Option<egui::TextureHandle>> = explore
        .results
        .iter()
        .map(|h| app.ensure_mod_icon(&h.icon_url))
        .collect();
    let open_icon = explore
        .open
        .as_ref()
        .and_then(|p| app.ensure_mod_icon(&p.hit.icon_url));
    let title = format!("Download {} — remc", kind.plural());
    let src_color = if source == ExploreSource::Modrinth {
        GREEN
    } else {
        Color32::from_rgb(241, 100, 50)
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(true)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_size([920.0, 600.0])
        .min_width(820.0)
        .max_width(1000.0)
        .show(ctx, |ui| {
            ui.set_min_height(540.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(124.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 4.0);
                    ui.add_space(2.0);
                    if p_source_row(ui, ExploreSource::Modrinth, "Modrinth", GREEN, source == ExploreSource::Modrinth).clicked() {
                        act = Some(ExploreAction::Source(ExploreSource::Modrinth));
                    }
                    if p_source_row(ui, ExploreSource::CurseForge, "CurseForge", Color32::from_rgb(241, 100, 50), source == ExploreSource::CurseForge).clicked() {
                        act = Some(ExploreAction::Source(ExploreSource::CurseForge));
                    }
                    ui.add_space(14.0);
                    for k in [ExploreKind::Mod, ExploreKind::Modpack, ExploreKind::ResourcePack, ExploreKind::ShaderPack] {
                        if p_page_item(ui, Ic::None, k.label(), kind == k).clicked() {
                            act = Some(ExploreAction::Kind(k));
                        }
                    }
                });
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(source.label()).size(18.0).strong().color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                            let c = r.center();
                            ui.painter().circle_stroke(c, 10.0, Stroke::new(2.2, src_color));
                            if source == ExploreSource::Modrinth {
                                ui.painter().circle_filled(c, 4.0, src_color);
                            } else {
                                ui.painter().rect_filled(egui::Rect::from_center_size(c, egui::vec2(10.0, 7.0)), Rounding::same(1.0), src_color);
                            }
                        });
                    });
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        let search_w = if kind == ExploreKind::Modpack {
                            (ui.available_width() - 110.0).max(240.0)
                        } else {
                            (ui.available_width() - 360.0).max(220.0)
                        };
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut app.explore.query)
                                .hint_text(format!("Search {} for {}...", source.label(), kind.plural()))
                                .desired_width(search_w),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            act = Some(ExploreAction::Search);
                        }
                        if btn_primary(ui, "Search").clicked() {
                            act = Some(ExploreAction::Search);
                        }
                        if kind != ExploreKind::Modpack && !targets.is_empty() {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let current_name = target.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| "None".to_string());
                                egui::ComboBox::from_id_salt("p_explore_target")
                                    .width(220.0)
                                    .selected_text(RichText::new(format!("Install to: {current_name}")).size(12.5))
                                    .show_ui(ui, |ui| {
                                        for (k, n) in &targets {
                                            if ui.selectable_label(current_key.as_deref() == Some(k.as_str()), n).clicked() {
                                                act = Some(ExploreAction::Target(k.clone()));
                                            }
                                        }
                                    });
                            });
                        }
                    });
                    ui.add_space(6.0);
                    if kind != ExploreKind::Modpack && target.is_none() {
                        ui.add_space(40.0);
                        let (t, d) = if kind == ExploreKind::Mod {
                            ("No Fabric, Quilt or NeoForge instance yet.", "Mods need a Fabric, Quilt or NeoForge instance.")
                        } else {
                            ("No instance with a Minecraft version yet.", "Resource packs and shader packs install into an instance.")
                        };
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(t).size(15.0).color(TEXT_MUTED));
                            ui.add_space(4.0);
                            ui.label(RichText::new(d).size(13.0).color(TEXT_DIM));
                            ui.add_space(12.0);
                            if btn_primary_icon(ui, BtnIcon::Plus, "Add Instance").clicked() {
                                act = Some(ExploreAction::CreateInstance);
                            }
                        });
                        return;
                    }
                    let body_h = (ui.available_height() - 76.0).max(240.0);
                    ui.horizontal_top(|ui| {
                        let total_w = ui.available_width();
                        let left_w = 388.0;
                        let right_w = (total_w - left_w - 8.0).max(240.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(left_w, body_h),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                        egui::Frame::none()
                            .fill(BG_ELEVATED)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::same(4.0))
                            .show(ui, |ui| {
                                ui.set_width(left_w - 8.0);
                                ui.set_height(body_h);
                                egui::ScrollArea::vertical()
                                    .id_salt("p_explore_results")
                                    .max_height(body_h - 12.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if explore.loading {
                                            ui.add_space(8.0);
                                            ui.horizontal(|ui| {
                                                ui.spinner();
                                                ui.label(RichText::new(format!("Searching {}...", source.label())).size(13.0).color(TEXT_MUTED));
                                            });
                                        }
                                        if let Some(err) = &explore.error {
                                            ui.label(RichText::new(format!("Search failed: {err}")).size(13.0).color(RED));
                                        }
                                        if !explore.loading && explore.error.is_none() {
                                            if explore.searched && explore.results.is_empty() {
                                                ui.add_space(8.0);
                                                ui.label(
                                                    RichText::new(format!(
                                                        "No {} found. Try another search{}.",
                                                        kind.plural(),
                                                        if kind == ExploreKind::Modpack { " or check the other source" } else { " or check the instance version and loader" }
                                                    ))
                                                    .size(13.0)
                                                    .color(TEXT_MUTED),
                                                );
                                            }
                                            let open_id = explore.open.as_ref().map(|p| p.hit.project_id.clone());
                                            for (i, hit) in explore.results.iter().enumerate() {
                                                let selected = open_id.as_deref() == Some(hit.project_id.as_str());
                                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::click());
                                                if selected {
                                                    ui.painter().rect_filled(rect, Rounding::same(4.0), SELECTION);
                                                } else if resp.hovered() {
                                                    ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(30, 30, 32));
                                                }
                                                let irect = egui::Rect::from_min_size(rect.min + egui::vec2(6.0, 6.0), egui::vec2(40.0, 40.0));
                                                match icons.get(i).and_then(|x| x.clone()) {
                                                    Some(t) => {
                                                        ui.painter().image(t.id(), irect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                                                    }
                                                    None => {
                                                        ui.painter().rect_filled(irect, Rounding::same(4.0), mod_color(&hit.project_id));
                                                        let ch = hit.title.chars().next().unwrap_or('?').to_uppercase().next().unwrap_or('?');
                                                        ui.painter().text(irect.center(), Align2::CENTER_CENTER, ch.to_string(), FontId::proportional(18.0), Color32::from_rgb(10, 10, 10));
                                                    }
                                                }
                                                let tcol = if selected { Color32::WHITE } else { TEXT };
                                                let dcol = if selected { Color32::from_rgb(219, 234, 254) } else { TEXT_MUTED };
                                                ui.painter().text(egui::pos2(rect.min.x + 54.0, rect.min.y + 8.0), Align2::LEFT_TOP, short_text(&hit.title, 34), FontId::new(14.0, FontFamily::Proportional), tcol);
                                                ui.painter().text(egui::pos2(rect.min.x + 54.0, rect.min.y + 28.0), Align2::LEFT_TOP, short_text(&hit.description, 44), FontId::new(11.5, FontFamily::Proportional), dcol);
                                                if resp.clicked() {
                                                    act = Some(ExploreAction::Open(hit.clone()));
                                                }
                                                if resp.hovered() {
                                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                }
                                            }
                                        }
                                    });
                            });
                            },
                        );
                        ui.add_space(4.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(right_w, body_h),
                            Layout::top_down(Align::LEFT),
                            |ui| {
                        egui::Frame::none()
                            .fill(BG_ELEVATED)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.set_width(right_w - 16.0);
                                ui.set_height(body_h);
                                egui::ScrollArea::vertical()
                                    .id_salt("p_explore_details")
                                    .max_height(body_h - 16.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if let Some(open) = &explore.open {
                                            ui.horizontal(|ui| {
                                                let (irect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                                                match &open_icon {
                                                    Some(t) => {
                                                        ui.painter().image(t.id(), irect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                                                    }
                                                    None => {
                                                        ui.painter().rect_filled(irect, Rounding::same(4.0), mod_color(&open.hit.project_id));
                                                    }
                                                }
                                                ui.vertical(|ui| {
                                                    ui.label(RichText::new(open.hit.title.as_str()).size(16.0).strong().color(TEXT));
                                                    let mut meta = format!("by {}", if open.hit.author.is_empty() { "unknown" } else { &open.hit.author });
                                                    meta.push_str(&format!("  |  {} downloads", format_count(open.hit.downloads)));
                                                    ui.label(RichText::new(meta).size(12.0).color(TEXT_MUTED));
                                                    if !open.hit.description.is_empty() {
                                                        ui.label(RichText::new(short_text(&open.hit.description, 120)).size(12.0).color(TEXT_SOFT));
                                                    }
                                                });
                                            });
                                            ui.add_space(8.0);
                                            ui.label(RichText::new("Versions").size(13.0).color(TEXT_MUTED));
                                            ui.add_space(2.0);
                                            if open.loading {
                                                ui.horizontal(|ui| {
                                                    ui.spinner();
                                                    ui.label(RichText::new("Loading versions...").size(12.5).color(TEXT_MUTED));
                                                });
                                            } else if let Some(err) = &open.error {
                                                ui.label(RichText::new(format!("Could not load versions: {err}")).size(12.5).color(RED));
                                            } else if open.versions.is_empty() {
                                                ui.label(RichText::new("No matching versions found for this instance.").size(12.5).color(TEXT_MUTED));
                                            } else {
                                                for (i, v) in open.versions.iter().enumerate() {
                                                    let sel = explore.version_idx == i;
                                                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
                                                    if sel {
                                                        ui.painter().rect_filled(rect, Rounding::same(3.0), SELECTION);
                                                    } else if resp.hovered() {
                                                        ui.painter().rect_filled(rect, Rounding::same(3.0), ACCENT);
                                                    }
                                                    let col = if sel { Color32::WHITE } else { TEXT };
                                                    ui.painter().text(egui::pos2(rect.min.x + 8.0, rect.center().y), Align2::LEFT_CENTER, short_text(&version_label(v), 42), FontId::new(13.0, FontFamily::Proportional), col);
                                                    let date = v.date_published.get(0..10).unwrap_or("");
                                                    ui.painter().text(egui::pos2(rect.max.x - 8.0, rect.center().y), Align2::RIGHT_CENTER, date, FontId::new(11.5, FontFamily::Proportional), if sel { Color32::from_rgb(219, 234, 254) } else { TEXT_DIM });
                                                    if resp.clicked() {
                                                        act = Some(ExploreAction::Version(i));
                                                    }
                                                    if resp.hovered() {
                                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                    }
                                                }
                                            }
                                        } else {
                                            ui.add_space(12.0);
                                            ui.label(RichText::new("Select a project to see its versions.").size(13.0).color(TEXT_MUTED));
                                        }
                                    });
                            });
                            },
                        );
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if explore.installing.is_some() {
                            ui.label(RichText::new(short_text(&explore.install_status, 34)).size(12.5).color(GREEN));
                            progress_bar(ui, explore.install_frac);
                        } else {
                            ui.label(RichText::new("Version selected:").size(13.0).color(TEXT_SOFT));
                            let open = explore.open.as_ref();
                            let idx = open.map(|o| explore.version_idx.min(o.versions.len().saturating_sub(1)));
                            let label = open
                                .and_then(|o| idx.and_then(|i| o.versions.get(i)))
                                .map(version_label)
                                .unwrap_or_else(|| "None".to_string());
                            egui::ComboBox::from_id_salt("p_explore_version")
                                .width(230.0)
                                .selected_text(RichText::new(short_text(&label, 40)).size(13.0))
                                .show_ui(ui, |ui| {
                                    if let Some(o) = open {
                                        for (i, v) in o.versions.iter().enumerate() {
                                            if ui.selectable_label(explore.version_idx == i, version_label(v)).clicked() {
                                                act = Some(ExploreAction::Version(i));
                                            }
                                        }
                                    }
                                });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if btn_secondary(ui, "Cancel").clicked() {
                                act = Some(ExploreAction::Close);
                            }
                            let chosen_ok = explore
                                .open
                                .as_ref()
                                .map(|o| o.versions.get(explore.version_idx).is_some())
                                .unwrap_or(false);
                            let enabled = chosen_ok && explore.installing.is_none();
                            if btn_primary_enabled(ui, enabled, "Review and confirm").clicked() {
                                if let Some(o) = &explore.open {
                                    if let Some(v) = o.versions.get(explore.version_idx).cloned() {
                                        act = Some(ExploreAction::OpenFile {
                                            project_id: o.hit.project_id.clone(),
                                            title: o.hit.title.clone(),
                                            version: v,
                                        });
                                    }
                                }
                            }
                        });
                    });
                });
            });
        });

    match act {
        Some(ExploreAction::Close) => app.explore_open = false,
        Some(ExploreAction::Kind(k)) => {
            app.explore.mode = k;
            app.explore.results.clear();
            app.explore.total = 0;
            app.explore.searched = false;
            app.explore.loading = false;
            app.explore.error = None;
            app.explore.open = None;
            app.explore.version_idx = 0;
            app.explore_search();
        }
        Some(ExploreAction::Source(s)) => {
            app.explore.source = s;
            app.explore.results.clear();
            app.explore.total = 0;
            app.explore.searched = false;
            app.explore.loading = false;
            app.explore.error = None;
            app.explore.open = None;
            app.explore.version_idx = 0;
            app.explore_search();
        }
        Some(ExploreAction::Target(k)) => {
            app.explore.target = Some(k);
            app.explore.results.clear();
            app.explore.total = 0;
            app.explore.searched = false;
            app.explore.loading = false;
            app.explore.error = None;
            app.explore.open = None;
            app.explore.version_idx = 0;
            app.explore_search();
        }
        Some(ExploreAction::Search) => {
            app.explore.open = None;
            app.explore.version_idx = 0;
            app.explore_search();
        }
        Some(ExploreAction::Open(hit)) => app.explore_open_project(hit),
        Some(ExploreAction::Version(i)) => app.explore.version_idx = i,
        Some(ExploreAction::OpenFile {
            project_id,
            title,
            version,
        }) => {
            if app.explore.mode == ExploreKind::Modpack {
                app.download_modpack(&project_id, &title, version);
            } else {
                app.open_mod_file_dialog(&project_id, &title, version);
            }
        }
        Some(ExploreAction::CreateInstance) => {
            app.explore_open = false;
            app.open_create_dialog();
        }
        None => {}
    }
}

// ---------- dialogs ----------

pub fn create_dialog(ctx: &egui::Context, app: &mut App, d: &mut CreateDialog) {
    let mut submit = false;
    let mut cancel = false;
    let mut refresh = false;
    let mut browse_pack: Option<ExploreSource> = None;
    let mut import_pack = false;
    let cats = [
        CreateCategory::Vanilla,
        CreateCategory::Fabric,
        CreateCategory::Quilt,
        CreateCategory::NeoForge,
        CreateCategory::Horizon,
        CreateCategory::Modrinth,
        CreateCategory::CurseForge,
        CreateCategory::Import,
    ];
    egui::Window::new("Add Instance")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(790.0)
        .show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(150.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    for cat in cats {
                        if p_page_item(ui, Ic::None, cat.label(), d.category == cat).clicked() {
                            d.category = cat;
                            if let Some(l) = cat.loader() {
                                d.loader = l;
                            }
                        }
                    }
                });
                p_vsep(ui, 470.0);
                ui.vertical(|ui| {
                    ui.set_width(570.0);
                    if d.category.loader().is_some() {
                        egui::Grid::new("p_create_grid")
                            .num_columns(2)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Name:");
                                ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(320.0));
                                ui.end_row();
                                ui.label("Group:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut d.group)
                                        .desired_width(320.0)
                                        .hint_text("Optional"),
                                );
                                ui.end_row();
                                ui.label("Icon:");
                                icon_picker(ui, &mut d.icon);
                                ui.end_row();
                            });
                        ui.add_space(8.0);
                        if d.category == CreateCategory::Horizon {
                            ui.label(RichText::new("Horizon (Minecraft in Rust)").size(14.0).strong().color(TEXT));
                            ui.add_space(4.0);
                            ui.label(RichText::new("Horizon is a native Rust rewrite of Minecraft Java Edition. remc downloads the latest Horizon Nightly and prepares it from your Minecraft files.").size(13.0).color(TEXT_MUTED));
                            ui.add_space(8.0);
                            ui.label(RichText::new("Offline mode: Horizon starts in single-player only, under your active offline account. Microsoft sign-in and online servers are off.").size(13.0).color(GREEN));
                            ui.add_space(8.0);
                            ui.label(RichText::new("Selected: Horizon Nightly  (downloaded on OK)").size(13.0).color(TEXT_SOFT));
                        } else {
                        ui.label(RichText::new("Minecraft Version").size(14.0).strong().color(TEXT));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label("Search:");
                            ui.add(egui::TextEdit::singleline(&mut d.query).desired_width(170.0));
                            if btn_secondary_small(ui, "Refresh").clicked() {
                                refresh = true;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            for (t, label) in [
                                (VersionTab::Release, "Releases"),
                                (VersionTab::Snapshot, "Snapshots"),
                                (VersionTab::Old, "Old"),
                                (VersionTab::All, "All"),
                            ] {
                                if tab_button(ui, label, d.version_tab == t).clicked() {
                                    d.version_tab = t;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        egui::Frame::none()
                            .fill(BG_ELEVATED)
                            .stroke(Stroke::new(1.0, BORDER))
                            .rounding(Rounding::same(4.0))
                            .inner_margin(Margin::same(4.0))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt("p_version_list")
                                    .max_height(160.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if let Some(m) = &app.manifest {
                                            let q = d.query.trim().to_lowercase();
                                            let mut shown = 0usize;
                                            for v in &m.versions {
                                                if !q.is_empty() && !v.id.to_lowercase().contains(&q) {
                                                    continue;
                                                }
                                                let kind_ok = match d.version_tab {
                                                    VersionTab::All => true,
                                                    VersionTab::Release => v.kind == "release",
                                                    VersionTab::Snapshot => v.kind == "snapshot",
                                                    VersionTab::Old => v.kind != "release" && v.kind != "snapshot",
                                                };
                                                if !kind_ok {
                                                    continue;
                                                }
                                                shown += 1;
                                                if shown > 600 {
                                                    break;
                                                }
                                                let sel = d.version == v.id;
                                                let tag = match v.kind.as_str() {
                                                    "release" => ("release", GREEN),
                                                    "snapshot" => ("snapshot", YELLOW),
                                                    _ => ("old", TEXT_DIM),
                                                };
                                                ui.horizontal(|ui| {
                                                    let text = format!("{:<14}", v.id);
                                                    if list_row(ui, sel, &text, 150.0).clicked() {
                                                        d.version = v.id.clone();
                                                    }
                                                    ui.label(RichText::new(tag.0).size(11.5).color(tag.1));
                                                });
                                            }
                                        } else if app.manifest_loading {
                                            ui.label(RichText::new("Loading version list...").color(TEXT_MUTED));
                                        } else {
                                            ui.label(RichText::new("Version list is not available. Check your internet connection and click Refresh.").color(TEXT_MUTED));
                                        }
                                    });
                            });
                        ui.add_space(4.0);
                        let sel = if d.version.is_empty() {
                            "(none)".to_string()
                        } else if d.category == CreateCategory::Vanilla {
                            d.version.clone()
                        } else {
                            format!("{}  with  {}", d.version, d.category.label())
                        };
                        ui.label(RichText::new(format!("Selected: {sel}")).size(13.0).color(TEXT_SOFT));
                        }
                    } else if d.category == CreateCategory::Modrinth || d.category == CreateCategory::CurseForge {
                        let src = if d.category == CreateCategory::Modrinth {
                            ExploreSource::Modrinth
                        } else {
                            ExploreSource::CurseForge
                        };
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("{} ModPacks", src.label())).size(16.0).strong().color(TEXT));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Browse and install modpacks from this source. The pack goes into a new instance.").size(13.0).color(TEXT_MUTED));
                        ui.add_space(12.0);
                        if btn_primary(ui, "Browse ModPacks").clicked() {
                            browse_pack = Some(src);
                        }
                    } else {
                        ui.add_space(10.0);
                        ui.label(RichText::new("Import Modpack").size(16.0).strong().color(TEXT));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Choose a Modrinth modpack (.mrpack) or a CurseForge modpack zip file.").size(13.0).color(TEXT_MUTED));
                        ui.add_space(12.0);
                        if btn_primary(ui, "Choose Modpack File...").clicked() {
                            import_pack = true;
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                    let can = d.category.loader().is_some()
                        && !d.name.trim().is_empty()
                        && (!d.version.trim().is_empty()
                            || d.category == CreateCategory::Horizon);
                    if btn_primary_enabled(ui, can, "OK").clicked() {
                        submit = true;
                    }
                    if app.manifest_loading {
                        ui.label(RichText::new("Loading versions...").size(12.5).color(TEXT_MUTED));
                        ui.spinner();
                    }
                });
            });
        });

    if refresh {
        app.spawn_manifest_fetch();
    }
    if let Some(src) = browse_pack {
        app.dialog = Dialog::None;
        app.open_explore(ExploreKind::Modpack, src);
    } else if import_pack {
        app.dialog = Dialog::None;
        app.open_modpack_picker();
    } else if submit {
        app.dialog = Dialog::Create(d.clone());
        app.create_from_dialog(d);
    } else if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::Create(_)) {
        app.dialog = Dialog::Create(d.clone());
    }
}

#[allow(dead_code)]
fn settings_dialog_old(ctx: &egui::Context, app: &mut App, s: &mut crate::settings::Settings) {
    let mut submit = false;
    let mut cancel = false;
    let mut redetect = false;
    let mut open_java = false;
    egui::Window::new("Settings")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(660.0)
        .show(ctx, |ui| {
            let tid = ui.make_persistent_id("p_settings_tab");
            let mut tab = ui.memory(|m| m.data.get_temp::<usize>(tid)).unwrap_or(0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(160.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    if p_page_item(ui, Ic::Settings, "Java", tab == 0).clicked() {
                        tab = 0;
                    }
                    if p_page_item(ui, Ic::Version, "Memory and JVM", tab == 1).clicked() {
                        tab = 1;
                    }
                });
                p_vsep(ui, 250.0);
                ui.vertical(|ui| {
                    ui.set_width(450.0);
                    match tab {
                        0 => {
                            ui.label(RichText::new("Java").size(15.0).strong().color(TEXT));
                            ui.add_space(6.0);
                            egui::Grid::new("p_set_java_grid")
                                .num_columns(2)
                                .spacing([10.0, 8.0])
                                .show(ui, |ui| {
                                    ui.label("Java runtime:");
                                    egui::ComboBox::from_id_salt("p_global_java_combo")
                                        .width(320.0)
                                        .selected_text(java_label(app, &s.java_path))
                                        .show_ui(ui, |ui| {
                                            if ui.selectable_label(s.java_path.is_empty(), "Automatic (newest Java found)").clicked() {
                                                s.java_path.clear();
                                            }
                                            for j in &app.javas {
                                                let p = j.path.clone();
                                                let label = format!("Java {}  —  {}", j.version, p);
                                                if ui.selectable_label(s.java_path == p, label).clicked() {
                                                    s.java_path = p;
                                                }
                                            }
                                        });
                                    ui.end_row();
                                    ui.label("Java path:");
                                    ui.add(egui::TextEdit::singleline(&mut s.java_path).desired_width(320.0).hint_text("Leave empty for automatic"));
                                    ui.end_row();
                                });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if btn_secondary_small(ui, "Detect Java Again").clicked() {
                                    redetect = true;
                                }
                                if btn_secondary_small(ui, "Open Data Folder").clicked() {
                                    open_java = true;
                                }
                            });
                            if !app.javas_loaded {
                                ui.add_space(4.0);
                                ui.label(RichText::new("Looking for Java installations...").size(13.0).color(TEXT_MUTED));
                            } else if app.javas.is_empty() {
                                ui.add_space(4.0);
                                ui.label(RichText::new("No Java found. Install Java 17 or 21, or type the path to java.exe.").size(13.0).color(YELLOW));
                            }
                        }
                        _ => {
                            ui.label(RichText::new("Memory and JVM defaults").size(15.0).strong().color(TEXT));
                            ui.add_space(6.0);
                            egui::Grid::new("p_set_mem_grid")
                                .num_columns(2)
                                .spacing([10.0, 8.0])
                                .show(ui, |ui| {
                                    ui.label("Minimum memory (MB):");
                                    ui.add(egui::DragValue::new(&mut s.min_mem_mb).range(128..=65536));
                                    ui.end_row();
                                    ui.label("Maximum memory (MB):");
                                    ui.add(egui::DragValue::new(&mut s.max_mem_mb).range(128..=65536));
                                    ui.end_row();
                                    ui.label("JVM arguments:");
                                    ui.add(egui::TextEdit::singleline(&mut s.jvm_args).desired_width(320.0));
                                    ui.end_row();
                                });
                        }
                    }
                });
            });
            ui.memory_mut(|m| m.data.insert_temp(tid, tab));
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                    if btn_primary(ui, "OK").clicked() {
                        submit = true;
                    }
                });
            });
        });

    if redetect {
        app.javas_loaded = false;
        let tx = app.tx.clone();
        std::thread::spawn(move || {
            let list = crate::java::detect();
            let _ = tx.send(Event::Javas(list));
        });
    }
    if open_java {
        crate::app::open_path(&app.dirs.java);
    }
    if submit {
        if s.min_mem_mb > s.max_mem_mb {
            s.max_mem_mb = s.min_mem_mb;
        }
        app.settings = s.clone();
        app.settings.save(&app.dirs.data);
        app.dialog = Dialog::None;
    } else if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::GlobalSettings(_)) {
        app.dialog = Dialog::GlobalSettings(s.clone());
    }
}

pub fn accounts_dialog(
    ctx: &egui::Context,
    app: &mut App,
    input: &mut String,
    editing: &mut Option<String>,
    error: &mut Option<String>,
) {
    let mut accs = app.accounts.clone();
    let mut close = false;
    let mut set_active: Option<String> = None;
    let mut remove_id: Option<String> = None;
    let mut start_edit: Option<String> = None;
    egui::Window::new("Accounts")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(650.0)
        .show(ctx, |ui| {
            let sid = ui.make_persistent_id("p_acc_selected");
            let mut selected = ui
                .memory(|m| m.data.get_temp::<String>(sid))
                .or_else(|| accs.active.clone())
                .or_else(|| accs.list.first().map(|a| a.id.clone()))
                .unwrap_or_default();
            if !accs.list.iter().any(|a| a.id == selected) {
                selected = accs
                    .active
                    .clone()
                    .or_else(|| accs.list.first().map(|a| a.id.clone()))
                    .unwrap_or_default();
            }
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(190.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    egui::ScrollArea::vertical()
                        .id_salt("p_acc_scroll")
                        .max_height(300.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if accs.list.is_empty() {
                                ui.label(RichText::new("No accounts yet.").size(13.0).color(TEXT_MUTED));
                            }
                            for acc in &accs.list {
                                let is_sel = acc.id == selected;
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
                                if is_sel {
                                    ui.painter().rect_filled(rect, Rounding::same(4.0), ACCENT);
                                } else if resp.hovered() {
                                    ui.painter().rect_filled(rect, Rounding::same(4.0), BG_ELEVATED);
                                }
                                let av = egui::Rect::from_min_size(rect.min + egui::vec2(6.0, 5.0), egui::vec2(26.0, 26.0));
                                paint_avatar(ui.painter(), av, acc.username.as_str());
                                ui.painter().text(egui::pos2(rect.min.x + 40.0, rect.center().y), Align2::LEFT_CENTER, short_text(&acc.username, 16), FontId::proportional(13.5), TEXT);
                                if accs.active.as_deref() == Some(acc.id.as_str()) {
                                    ui.painter().circle_filled(egui::pos2(rect.max.x - 10.0, rect.center().y), 3.5, GREEN);
                                }
                                if resp.clicked() {
                                    selected = acc.id.clone();
                                }
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                            }
                        });
                });
                p_vsep(ui, 320.0);
                ui.vertical(|ui| {
                    ui.set_width(400.0);
                    if let Some(acc) = accs.list.iter().find(|a| a.id == selected).cloned() {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                            paint_avatar(ui.painter(), r, acc.username.as_str());
                            ui.vertical(|ui| {
                                ui.label(RichText::new(acc.username.as_str()).size(16.0).strong().color(TEXT));
                                let active = accs.active.as_deref() == Some(acc.id.as_str());
                                ui.label(RichText::new(if active { "Offline account  |  active" } else { "Offline account" }).size(12.0).color(if active { GREEN } else { TEXT_MUTED }));
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if accs.active.as_deref() != Some(acc.id.as_str()) && btn_primary_small(ui, "Set Active").clicked() {
                                set_active = Some(acc.id.clone());
                            }
                            if btn_secondary_small(ui, "Edit").clicked() {
                                start_edit = Some(acc.username.clone());
                            }
                            if btn_danger_small(ui, "Remove").clicked() {
                                remove_id = Some(acc.id.clone());
                            }
                        });
                    } else {
                        ui.label(RichText::new("No account selected.").size(13.0).color(TEXT_MUTED));
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let title = if editing.is_some() { "Edit account" } else { "Add offline account" };
                    ui.label(RichText::new(title).size(14.0).strong().color(TEXT));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Player name:");
                        ui.add(egui::TextEdit::singleline(input).desired_width(200.0).char_limit(16));
                        if let Some(edit_name) = editing.clone() {
                            if btn_primary_small(ui, "Save").clicked() {
                                let name = input.trim().to_string();
                                match accounts::valid_username(&name) {
                                    Err(e) => *error = Some(e),
                                    Ok(()) => {
                                        let clash = accs.list.iter().any(|a| a.username.eq_ignore_ascii_case(&name) && a.username != edit_name);
                                        if clash {
                                            *error = Some("An account with this name already exists.".to_string());
                                        } else {
                                            if let Some(acc) = accs.list.iter_mut().find(|a| a.username == edit_name) {
                                                acc.username = name;
                                            }
                                            *editing = None;
                                            input.clear();
                                            *error = None;
                                        }
                                    }
                                }
                            }
                            if btn_secondary_small(ui, "Cancel").clicked() {
                                *editing = None;
                                input.clear();
                                *error = None;
                            }
                        } else if btn_primary_small(ui, "Add").clicked() {
                            let name = input.trim().to_string();
                            match accounts::valid_username(&name) {
                                Err(e) => *error = Some(e),
                                Ok(()) => {
                                    if accs.list.iter().any(|a| a.username.eq_ignore_ascii_case(&name)) {
                                        *error = Some("An account with this name already exists.".to_string());
                                    } else {
                                        let acc = accs.add_offline(&name);
                                        selected = acc.id.clone();
                                        input.clear();
                                        *error = None;
                                    }
                                }
                            }
                        }
                    });
                    if let Some(err) = error.as_deref() {
                        ui.add_space(2.0);
                        ui.label(RichText::new(err).size(13.0).color(RED));
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new("Offline accounts play without a Microsoft login. The UUID is made from the player name.").size(12.0).color(TEXT_MUTED));
                });
            });
            ui.memory_mut(|m| m.data.insert_temp(sid, selected.clone()));
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Close").clicked() {
                        close = true;
                    }
                });
            });
        });

    if let Some(id) = set_active {
        accs.active = Some(id);
    }
    if let Some(id) = remove_id {
        accs.remove(&id);
    }
    if let Some(name) = start_edit {
        *input = name.clone();
        *editing = Some(name);
        *error = None;
    }
    app.accounts = accs;
    app.accounts.save(&app.dirs.data);
    if close {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::Accounts { .. }) {
        app.dialog = Dialog::Accounts {
            input: input.clone(),
            editing: editing.clone(),
            error: error.clone(),
        };
    }
}

pub fn export_dialog(ctx: &egui::Context, app: &mut App, d: &mut ExportDialog) {
    let mut do_export = false;
    let mut cancel = false;
    let mut browse = false;
    let mut open_folder = false;
    egui::Window::new(format!("Export {} — remc", d.name))
        .collapsible(false)
        .resizable(true)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_size([860.0, 560.0])
        .min_width(760.0)
        .show(ctx, |ui| {
            ui.label(RichText::new("Export as Modrinth modpack (.mrpack)").size(16.0).strong().color(TEXT));
            ui.add_space(4.0);
            ui.label(RichText::new("Files on Modrinth go into the pack index with download URLs. Files not found on Modrinth can be bundled in overrides.").size(12.0).color(TEXT_MUTED));
            ui.add_space(8.0);
            egui::Grid::new("p_export_meta")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Pack name:");
                    ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(320.0));
                    ui.end_row();
                    ui.label("Pack version:");
                    ui.add(egui::TextEdit::singleline(&mut d.version_id).desired_width(180.0));
                    ui.end_row();
                    ui.label("Output file:");
                    let mut out_str = d.out_path.to_string_lossy().to_string();
                    let resp = ui.add(egui::TextEdit::singleline(&mut out_str).desired_width(440.0));
                    if resp.changed() {
                        d.out_path = std::path::PathBuf::from(out_str);
                    }
                    ui.end_row();
                });
            ui.horizontal(|ui| {
                ui.add_space(80.0);
                if btn_secondary_small(ui, "Browse...").clicked() {
                    browse = true;
                }
            });
            ui.add_space(8.0);
            if d.loading {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Hashing files and checking Modrinth...").size(13.0).color(TEXT_MUTED));
                });
                return;
            }
            if let Some(err) = &d.error {
                ui.label(RichText::new(format!("Error: {err}")).size(13.0).color(RED));
                ui.add_space(4.0);
            }
            let idx_count = d.entries.iter().filter(|e| e.target == ExportTarget::Index).count();
            let ovr_count = d.entries.iter().filter(|e| e.target == ExportTarget::Override).count();
            let skip_count = d.entries.iter().filter(|e| e.target == ExportTarget::Skip).count();
            ui.label(RichText::new(format!("Index (Modrinth downloads): {idx_count}   |   Overrides (bundled): {ovr_count}   |   Skipped: {skip_count}")).size(12.5).color(TEXT_SOFT));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if btn_secondary_small(ui, "Include all on Modrinth").clicked() {
                    for e in d.entries.iter_mut() {
                        if e.found && e.target == ExportTarget::Skip {
                            e.target = ExportTarget::Index;
                        }
                    }
                }
                if btn_secondary_small(ui, "Skip all").clicked() {
                    for e in d.entries.iter_mut() {
                        e.target = ExportTarget::Skip;
                    }
                }
            });
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(BG_ELEVATED)
                .stroke(Stroke::new(1.0, BORDER))
                .rounding(Rounding::same(4.0))
                .inner_margin(Margin::same(6.0))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add_space(24.0);
                        ui.label(RichText::new("File and hash match").size(11.5).color(TEXT_MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("Where it goes").size(11.5).color(TEXT_MUTED));
                        });
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt("p_export_files")
                        .max_height(190.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if d.entries.is_empty() {
                                ui.label(RichText::new("No mods, resource packs or shader packs to export.").size(13.0).color(TEXT_MUTED));
                            }
                            for e in d.entries.iter_mut() {
                                ui.horizontal(|ui| {
                                    let included = e.target != ExportTarget::Skip;
                                    if p_checkbox(ui, included).clicked() {
                                        e.target = if included {
                                            ExportTarget::Skip
                                        } else if e.found {
                                            ExportTarget::Index
                                        } else {
                                            ExportTarget::Override
                                        };
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(e.filename.as_str()).size(13.0).color(if included { TEXT } else { TEXT_MUTED }));
                                        let mut sub = format!("{}  |  {}", e.rel_path, p_human_size(e.size));
                                        if e.found {
                                            sub.push_str("  |  Match on Modrinth");
                                        } else {
                                            sub.push_str("  |  NOT FOUND on Modrinth");
                                        }
                                        ui.label(RichText::new(sub).size(11.5).color(if e.found { TEXT_DIM } else { YELLOW }));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if e.found {
                                            let label = if e.target == ExportTarget::Override { "Overrides" } else { "Index" };
                                            if btn_secondary_small(ui, label).on_hover_text("Click to change where this file goes.").clicked() {
                                                e.target = if e.target == ExportTarget::Index {
                                                    ExportTarget::Override
                                                } else {
                                                    ExportTarget::Index
                                                };
                                            }
                                        } else if e.target == ExportTarget::Override {
                                            if btn_secondary_small(ui, "In overrides").on_hover_text("Click to remove from overrides.").clicked() {
                                                e.target = ExportTarget::Skip;
                                            }
                                        } else if btn_info(ui, "Bundle in overrides").clicked() {
                                            e.target = ExportTarget::Override;
                                        }
                                    });
                                });
                                ui.separator();
                            }
                        });
                });
            ui.add_space(6.0);
            if let Some(path) = &d.result {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Exported to {}", path.display())).size(13.0).color(GREEN));
                    if btn_secondary_small(ui, "Open Folder").clicked() {
                        open_folder = true;
                    }
                });
            } else if d.exporting {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Writing the modpack...").size(13.0).color(TEXT_MUTED));
                });
            }
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, if d.result.is_some() { "Close" } else { "Cancel" }).clicked() {
                        cancel = true;
                    }
                    let can = !d.loading
                        && !d.exporting
                        && !d.name.trim().is_empty()
                        && !d.version_id.trim().is_empty()
                        && !d.out_path.as_os_str().is_empty()
                        && (idx_count + ovr_count) > 0;
                    if btn_primary_enabled(ui, can, if d.exporting { "Exporting..." } else { "Export" }).clicked() {
                        do_export = true;
                    }
                });
            });
        });

    if browse {
        let name = format!("{}.mrpack", export::safe_name(&d.name));
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter("Modrinth modpack", &["mrpack"])
            .set_file_name(&name)
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("mrpack");
            }
            d.out_path = path;
        }
    }
    if do_export {
        d.exporting = true;
        d.error = None;
        d.result = None;
        d.status = "Writing the modpack...".to_string();
        let clone = d.clone();
        app.start_export(&clone);
        app.dialog = Dialog::Export(d.clone());
        return;
    }
    if open_folder {
        if let Some(p) = d.out_path.parent() {
            crate::app::open_path(p);
        }
    }
    if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::Export(_)) {
        app.dialog = Dialog::Export(d.clone());
    }
}

pub fn about_dialog(ctx: &egui::Context, app: &mut App) {
    let mut close = false;
    egui::Window::new("About remc")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(430.0)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("remc").size(20.0).strong().color(TEXT));
            ui.label(RichText::new("A small Minecraft launcher. It uses MultiMC-style instance folders.").size(13.0).color(TEXT_MUTED));
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Data folder: {}", app.dirs.data.display())).size(12.0).color(TEXT_DIM));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if btn_primary(ui, "OK").clicked() {
                    close = true;
                }
            });
        });
    if close && matches!(app.dialog, Dialog::About) {
        app.dialog = Dialog::None;
    }
}

// ---------- settings dialogs ----------

fn p_setting_head(ui: &mut Ui, title: &str, desc: &str) {
    ui.label(RichText::new(title).size(17.0).strong().color(TEXT));
    ui.add_space(3.0);
    ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
    ui.add_space(10.0);
}

fn p_setting_card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::none()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui);
        });
}

fn p_field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.5).color(TEXT_SOFT));
}

pub fn settings_dialog(ctx: &egui::Context, app: &mut App, s: &mut crate::settings::Settings) {
    let mut submit = false;
    let mut cancel = false;
    let mut redetect = false;
    let mut open_java = false;
    egui::Window::new("Settings")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(760.0)
        .show(ctx, |ui| {
            let tid = ui.make_persistent_id("p_settings_tab");
            let mut tab = ui.memory(|m| m.data.get_temp::<usize>(tid)).unwrap_or(0);
            ui.add_space(2.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(172.0);
                    ui.label(RichText::new("GLOBAL SETTINGS").size(10.0).color(TEXT_DIM));
                    ui.add_space(6.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    if p_page_item(ui, Ic::Settings, "Java", tab == 0).clicked() {
                        tab = 0;
                    }
                    if p_page_item(ui, Ic::Version, "Memory", tab == 1).clicked() {
                        tab = 1;
                    }
                    if p_page_item(ui, Ic::File, "JVM arguments", tab == 2).clicked() {
                        tab = 2;
                    }
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!("Java: {}", app.java_summary()))
                            .size(11.5)
                            .color(TEXT_DIM),
                    );
                });
                p_vsep(ui, 330.0);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_width(530.0);
                    match tab {
                        0 => {
                            p_setting_head(
                                ui,
                                "Java",
                                "Choose the Java runtime that remc uses to start Minecraft.",
                            );
                            p_setting_card(ui, |ui| {
                                p_field_label(ui, "Java runtime");
                                ui.add_space(3.0);
                                egui::ComboBox::from_id_salt("p_global_java_combo")
                                    .width(480.0)
                                    .selected_text(java_label(app, &s.java_path))
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(s.java_path.is_empty(), "Automatic (newest Java found)")
                                            .clicked()
                                        {
                                            s.java_path.clear();
                                        }
                                        for j in &app.javas {
                                            let p = j.path.clone();
                                            let label = format!(
                                                "Java {}  —  {}",
                                                j.version,
                                                short_text(&p, 42)
                                            );
                                            if ui.selectable_label(s.java_path == p, label).clicked() {
                                                s.java_path = p;
                                            }
                                        }
                                    });
                                ui.add_space(10.0);
                                p_field_label(ui, "Java path");
                                ui.add_space(3.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut s.java_path)
                                        .desired_width(480.0)
                                        .hint_text("Leave empty to use the newest Java"),
                                );
                                ui.add_space(10.0);
                                if !app.javas_loaded {
                                    ui.label(RichText::new("Searching for Java installations...").size(12.5).color(TEXT_MUTED));
                                } else if app.javas.is_empty() {
                                    ui.label(RichText::new("No Java found. Install Java 21 or 25, or type the path to java.exe.").size(12.5).color(YELLOW));
                                } else {
                                    let newest = &app.javas[0];
                                    ui.label(
                                        RichText::new(format!(
                                            "{} Java installation(s) found. Newest: Java {}.",
                                            app.javas.len(),
                                            newest.version
                                        ))
                                        .size(12.5)
                                        .color(TEXT_MUTED),
                                    );
                                }
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    if btn_secondary_small(ui, "Detect Java Again").clicked() {
                                        redetect = true;
                                    }
                                    if btn_secondary_small(ui, "Open Java Folder").clicked() {
                                        open_java = true;
                                    }
                                });
                            });
                        }
                        1 => {
                            p_setting_head(
                                ui,
                                "Memory",
                                "Default memory for every instance. An instance can override it in its own settings.",
                            );
                            p_setting_card(ui, |ui| {
                                ui.label(RichText::new("Minimum memory").size(12.5).color(TEXT_SOFT));
                                ui.add_space(3.0);
                                ui.add(
                                    egui::DragValue::new(&mut s.min_mem_mb)
                                        .range(128..=65536)
                                        .speed(16.0)
                                        .suffix(" MB"),
                                );
                                ui.add_space(10.0);
                                ui.label(RichText::new("Maximum memory").size(12.5).color(TEXT_SOFT));
                                ui.add_space(3.0);
                                ui.add(
                                    egui::DragValue::new(&mut s.max_mem_mb)
                                        .range(128..=65536)
                                        .speed(16.0)
                                        .suffix(" MB"),
                                );
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Current range: {} MB to {} MB.",
                                        s.min_mem_mb, s.max_mem_mb
                                    ))
                                    .size(12.5)
                                    .color(TEXT_MUTED),
                                );
                            });
                        }
                        _ => {
                            p_setting_head(
                                ui,
                                "JVM arguments",
                                "Extra arguments for the Java runtime. Leave empty for the default.",
                            );
                            p_setting_card(ui, |ui| {
                                p_field_label(ui, "Arguments");
                                ui.add_space(3.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut s.jvm_args)
                                        .desired_width(480.0)
                                        .hint_text("-XX:+UseG1GC ..."),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("These arguments apply to every instance unless the instance sets its own.")
                                        .size(12.5)
                                        .color(TEXT_MUTED),
                                );
                            });
                        }
                    }
                });
            });
            ui.memory_mut(|m| m.data.insert_temp(tid, tab));
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                    if btn_primary(ui, "OK").clicked() {
                        submit = true;
                    }
                });
            });
        });

    if redetect {
        app.javas_loaded = false;
        let tx = app.tx.clone();
        std::thread::spawn(move || {
            let list = crate::java::detect();
            let _ = tx.send(Event::Javas(list));
        });
    }
    if open_java {
        crate::app::open_path(&app.dirs.java);
    }
    if submit {
        if s.min_mem_mb > s.max_mem_mb {
            s.max_mem_mb = s.min_mem_mb;
        }
        app.settings = s.clone();
        app.settings.save(&app.dirs.data);
        app.dialog = Dialog::None;
    } else if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::GlobalSettings(_)) {
        app.dialog = Dialog::GlobalSettings(s.clone());
    }
}

pub fn instance_settings_dialog(
    ctx: &egui::Context,
    app: &mut App,
    dlg: &mut InstanceSettingsDialog,
) {
    let mut submit = false;
    let mut cancel = false;
    let mut open_dir = false;
    let has_manifest = app.manifest.is_some();
    let inst_name = dlg.edit.name.clone();
    egui::Window::new("Instance Settings")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(800.0)
        .show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(178.0);
                    ui.label(RichText::new("INSTANCE").size(10.0).color(TEXT_DIM));
                    ui.add_space(4.0);
                    ui.label(RichText::new(short_text(&inst_name, 22)).size(13.5).strong().color(TEXT));
                    ui.add_space(10.0);
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    for (i, icon, label) in [
                        (0usize, Ic::Edit, "General"),
                        (1, Ic::Settings, "Java"),
                        (2, Ic::Image, "Game"),
                        (3, Ic::Version, "Version"),
                    ] {
                        if p_page_item(ui, icon, label, dlg.tab == i).clicked() {
                            dlg.tab = i;
                        }
                    }
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(inst_badge_text(&dlg.edit))
                            .size(11.0)
                            .color(inst_badge_color(&dlg.edit)),
                    );
                });
                p_vsep(ui, 400.0);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.set_width(555.0);
                    match dlg.tab {
                        0 => {
                            p_setting_head(ui, "General", "Name, group and icon of this instance.");
                            p_setting_card(ui, |ui| {
                                egui::Grid::new("p_is_general")
                                    .num_columns(2)
                                    .spacing([10.0, 8.0])
                                    .show(ui, |ui| {
                                        p_field_label(ui, "Name");
                                        ui.add(egui::TextEdit::singleline(&mut dlg.edit.name).desired_width(340.0));
                                        ui.end_row();
                                        p_field_label(ui, "Group");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut dlg.edit.group)
                                                .desired_width(340.0)
                                                .hint_text("Optional"),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "Icon");
                                        icon_picker(ui, &mut dlg.edit.icon);
                                        ui.end_row();
                                    });
                                ui.add_space(10.0);
                                p_field_label(ui, "Folder");
                                ui.add_space(3.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(short_text(&dlg.edit.dir.to_string_lossy(), 54))
                                            .size(12.0)
                                            .color(TEXT_MUTED),
                                    );
                                    if btn_secondary_small(ui, "Open Folder").clicked() {
                                        open_dir = true;
                                    }
                                });
                            });
                        }
                        1 => {
                            p_setting_head(
                                ui,
                                "Java",
                                "Java runtime, memory and JVM arguments for this instance. Empty fields use the global settings.",
                            );
                            p_setting_card(ui, |ui| {
                                egui::Grid::new("p_is_java")
                                    .num_columns(2)
                                    .spacing([10.0, 8.0])
                                    .show(ui, |ui| {
                                        p_field_label(ui, "Java runtime");
                                        egui::ComboBox::from_id_salt("inst_java_combo")
                                            .width(360.0)
                                            .selected_text(java_label(app, &dlg.edit.java_path))
                                            .show_ui(ui, |ui| {
                                                if ui
                                                    .selectable_label(dlg.edit.java_path.is_empty(), "Use global Java")
                                                    .clicked()
                                                {
                                                    dlg.edit.java_path.clear();
                                                }
                                                for j in &app.javas {
                                                    let p = j.path.clone();
                                                    let label = format!("Java {}  —  {}", j.version, short_text(&p, 38));
                                                    if ui.selectable_label(dlg.edit.java_path == p, label).clicked() {
                                                        dlg.edit.java_path = p;
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                        p_field_label(ui, "Java path");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut dlg.edit.java_path)
                                                .desired_width(360.0)
                                                .hint_text("Leave empty to use the global Java"),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "Minimum memory");
                                        ui.add(
                                            egui::DragValue::new(&mut dlg.edit.min_mem)
                                                .range(0..=65536)
                                                .speed(16.0)
                                                .suffix(" MB"),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "Maximum memory");
                                        ui.add(
                                            egui::DragValue::new(&mut dlg.edit.max_mem)
                                                .range(0..=65536)
                                                .speed(16.0)
                                                .suffix(" MB"),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "JVM arguments");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut dlg.edit.jvm_args)
                                                .desired_width(360.0)
                                                .hint_text("Empty = use the global arguments"),
                                        );
                                        ui.end_row();
                                    });
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("Memory values of 0 use the global setting. Empty JVM arguments use the global setting.")
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                        }
                        2 => {
                            p_setting_head(ui, "Game", "Window size and extra arguments for this instance.");
                            p_setting_card(ui, |ui| {
                                egui::Grid::new("p_is_game")
                                    .num_columns(2)
                                    .spacing([10.0, 8.0])
                                    .show(ui, |ui| {
                                        p_field_label(ui, "Window width");
                                        ui.add(
                                            egui::DragValue::new(&mut dlg.edit.win_width)
                                                .range(0..=10000)
                                                .speed(4.0),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "Window height");
                                        ui.add(
                                            egui::DragValue::new(&mut dlg.edit.win_height)
                                                .range(0..=10000)
                                                .speed(4.0),
                                        );
                                        ui.end_row();
                                        p_field_label(ui, "Game arguments");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut dlg.edit.game_args)
                                                .desired_width(360.0)
                                                .hint_text("Optional"),
                                        );
                                        ui.end_row();
                                    });
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("A window size of 0 uses the default size. Extra arguments are added after the game arguments.")
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                        }
                        _ => {
                            p_setting_head(ui, "Version", "Version and version files of this instance.");
                            p_setting_card(ui, |ui| {
                                ui.label(RichText::new("Current").size(12.5).color(TEXT_SOFT));
                                ui.add_space(2.0);
                                ui.label(RichText::new(dlg.edit.version_summary()).size(13.5).color(TEXT));
                                ui.add_space(10.0);
                                egui::Grid::new("p_is_version")
                                    .num_columns(2)
                                    .spacing([10.0, 8.0])
                                    .show(ui, |ui| {
                                        if dlg.loader != LoaderKind::Horizon {
                                            p_field_label(ui, "Minecraft version");
                                            egui::ComboBox::from_id_salt("inst_mc_combo")
                                                .width(300.0)
                                                .height(300.0)
                                                .selected_text(if dlg.mc_version.is_empty() {
                                                    "(none)".to_string()
                                                } else {
                                                    dlg.mc_version.clone()
                                                })
                                                .show_ui(ui, |ui| {
                                                    if let Some(m) = &app.manifest {
                                                        let mut n = 0usize;
                                                        for v in &m.versions {
                                                            n += 1;
                                                            if n > 600 {
                                                                break;
                                                            }
                                                            if ui
                                                                .selectable_label(
                                                                    dlg.mc_version == v.id,
                                                                    format!("{}  ({})", v.id, v.kind),
                                                                )
                                                                .clicked()
                                                            {
                                                                dlg.mc_version = v.id.clone();
                                                            }
                                                        }
                                                    } else {
                                                        ui.label("Version list is loading...");
                                                    }
                                                });
                                            ui.end_row();
                                        }
                                        p_field_label(ui, "Type");
                                        egui::ComboBox::from_id_salt("inst_loader")
                                            .width(300.0)
                                            .selected_text(RichText::new(dlg.loader.label()).size(13.0))
                                            .show_ui(ui, |ui| {
                                                for l in [
                                                    LoaderKind::Vanilla,
                                                    LoaderKind::Fabric,
                                                    LoaderKind::Quilt,
                                                    LoaderKind::NeoForge,
                                                    LoaderKind::Horizon,
                                                ] {
                                                    if ui.selectable_label(dlg.loader == l, l.label()).clicked() {
                                                        dlg.loader = l;
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                    });
                                ui.add_space(10.0);
                                let target = match dlg.loader {
                                    LoaderKind::Vanilla => format!("{}  (Vanilla)", dlg.mc_version),
                                    LoaderKind::Fabric => format!("{}  with  Fabric loader", dlg.mc_version),
                                    LoaderKind::Quilt => format!("{}  with  Quilt loader", dlg.mc_version),
                                    LoaderKind::NeoForge => format!("{}  with  NeoForge (newest version)", dlg.mc_version),
                                    LoaderKind::Horizon => "Horizon Nightly  (offline, latest build)".to_string(),
                                };
                                ui.label(RichText::new(format!("Target: {target}")).size(13.0).color(TEXT_SOFT));
                                ui.add_space(10.0);
                                let can_install = dlg.loader == LoaderKind::Horizon || !dlg.mc_version.is_empty();
                                ui.horizontal(|ui| {
                                    if btn_primary_enabled(ui, can_install, "Install / Repair Version").clicked() {
                                        dlg.apply_version = true;
                                    }
                                    if !has_manifest && dlg.loader != LoaderKind::Horizon {
                                        ui.label(RichText::new("Version list loading...").size(12.0).color(TEXT_DIM));
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("This downloads the version files again. Changed files are replaced; valid files are kept.")
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if btn_secondary(ui, "Cancel").clicked() {
                        cancel = true;
                    }
                    if btn_primary(ui, "OK").clicked() {
                        submit = true;
                    }
                });
            });
        });

    if open_dir {
        crate::app::open_path(&dlg.edit.dir);
    }
    if submit {
        match app.apply_instance_settings(&dlg.edit) {
            Ok(final_key) => {
                if dlg.apply_version {
                    let mc = dlg.mc_version.clone();
                    let loader = dlg.loader;
                    app.dialog = Dialog::None;
                    app.status = format!("Installing {mc}...");
                    app.start_install(final_key, mc, loader, None);
                } else {
                    app.dialog = Dialog::None;
                    app.status = "Instance settings saved.".to_string();
                }
            }
            Err(e) => {
                app.status = format!("Save failed: {e}");
                app.dialog = Dialog::InstanceSettings(dlg.clone());
            }
        }
    } else if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::InstanceSettings(_)) {
        app.dialog = Dialog::InstanceSettings(dlg.clone());
    }
}
