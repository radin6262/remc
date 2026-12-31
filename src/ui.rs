use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Layout, Margin, RichText, Rounding, Stroke,
    Ui,
};

use crate::accounts;
use crate::app::{App, Dialog, Event, ExploreKind, ModpackDialog};
use crate::instances::{Instance, LoaderKind};
use crate::modrinth;

mod prism;

// Pandora Launcher palette (gpui-component "Default Dark" theme).
pub const BG: Color32 = Color32::from_rgb(10, 10, 10);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(23, 23, 23);
pub const ACCENT: Color32 = Color32::from_rgb(38, 38, 38);
pub const BORDER: Color32 = Color32::from_rgb(38, 38, 38);
pub const INPUT_BORDER: Color32 = Color32::from_rgb(47, 47, 47);
pub const TEXT: Color32 = Color32::from_rgb(250, 250, 250);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(212, 212, 212);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(161, 161, 161);
pub const TEXT_DIM: Color32 = Color32::from_rgb(115, 115, 115);
pub const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
pub const GREEN_BG: Color32 = Color32::from_rgb(20, 83, 45);
pub const GREEN_TEXT: Color32 = Color32::from_rgb(240, 253, 244);
pub const RED: Color32 = Color32::from_rgb(248, 113, 113);
pub const RED_BG: Color32 = Color32::from_rgb(127, 29, 29);
pub const RED_TEXT: Color32 = Color32::from_rgb(254, 242, 242);
pub const YELLOW: Color32 = Color32::from_rgb(250, 204, 21);
pub const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
pub const SELECTION: Color32 = Color32::from_rgb(29, 78, 216);

pub const ICON_KEYS: &[&str] = &[
    "default",
    "grass",
    "stone",
    "sand",
    "oak_planks",
    "book",
    "diamond",
    "gold_ingot",
    "iron_ingot",
    "emerald",
    "redstone",
    "coal",
    "apple",
    "tnt",
    "obsidian",
];

// ---------- style ----------

pub fn setup_style(ctx: &egui::Context) {
    // Fonts: same family as Pandora (Inter + Roboto Mono).
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "RobotoMono".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/RobotoMono-Regular.ttf")).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "RobotoMono".to_owned());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);

    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = BG;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_rounding = Rounding::same(8.0);
    v.menu_rounding = Rounding::same(6.0);
    v.window_shadow = egui::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = egui::Shadow {
        offset: egui::vec2(0.0, 4.0),
        blur: 16.0,
        spread: 0.0,
        color: Color32::from_black_alpha(110),
    };
    v.faint_bg_color = BG_ELEVATED;
    v.extreme_bg_color = BG;
    v.code_bg_color = BG_ELEVATED;
    v.selection.bg_fill = SELECTION;
    v.selection.stroke = Stroke::new(1.0_f32, TEXT);
    v.hyperlink_color = BLUE;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = BG;
    w.noninteractive.weak_bg_fill = BG;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.noninteractive.rounding = Rounding::same(6.0);

    w.inactive.bg_fill = ACCENT;
    w.inactive.weak_bg_fill = ACCENT;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, INPUT_BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.inactive.rounding = Rounding::same(6.0);

    w.hovered.bg_fill = Color32::from_rgb(41, 41, 41);
    w.hovered.weak_bg_fill = Color32::from_rgb(41, 41, 41);
    w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(63, 63, 63));
    w.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.hovered.rounding = Rounding::same(6.0);

    w.active.bg_fill = Color32::from_rgb(33, 33, 33);
    w.active.weak_bg_fill = Color32::from_rgb(33, 33, 33);
    w.active.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(63, 63, 63));
    w.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.active.rounding = Rounding::same(6.0);

    w.open.bg_fill = Color32::from_rgb(33, 33, 33);
    w.open.weak_bg_fill = Color32::from_rgb(33, 33, 33);
    w.open.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(63, 63, 63));
    w.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    w.open.rounding = Rounding::same(6.0);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 5.0);
    style.spacing.interact_size = egui::vec2(28.0, 28.0);
    style.spacing.menu_margin = Margin::same(4.0);
    style.spacing.window_margin = Margin::same(14.0);
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.floating = false;
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(14.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(17.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        FontId::new(13.0, FontFamily::Monospace),
    );
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style.clone());
    ctx.set_style(style);
}

// ---------- buttons ----------

#[derive(Clone, Copy)]
struct Btn {
    bg: Color32,
    hover: Color32,
    active: Color32,
    fg: Color32,
}

const BTN_GREEN: Btn = Btn {
    bg: GREEN_BG,
    hover: Color32::from_rgb(22, 101, 52),
    active: Color32::from_rgb(21, 128, 61),
    fg: GREEN_TEXT,
};
const BTN_RED: Btn = Btn {
    bg: RED_BG,
    hover: Color32::from_rgb(153, 27, 27),
    active: Color32::from_rgb(185, 28, 28),
    fg: RED_TEXT,
};
const BTN_SECONDARY: Btn = Btn {
    bg: ACCENT,
    hover: Color32::from_rgb(41, 41, 41),
    active: Color32::from_rgb(33, 33, 33),
    fg: TEXT,
};
const BTN_GHOST: Btn = Btn {
    bg: BG,
    hover: ACCENT,
    active: Color32::from_rgb(33, 33, 33),
    fg: TEXT_MUTED,
};
const BTN_INFO: Btn = Btn {
    bg: Color32::from_rgb(13, 52, 62),
    hover: Color32::from_rgb(17, 69, 83),
    active: Color32::from_rgb(22, 86, 104),
    fg: Color32::from_rgb(34, 211, 238),
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BtnIcon {
    None,
    Plus,
    Play,
    Stop,
}

fn draw_btn_icon(painter: &egui::Painter, center: egui::Pos2, icon: BtnIcon, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    match icon {
        BtnIcon::None => {}
        BtnIcon::Plus => {
            painter.line_segment(
                [center + egui::vec2(-5.0, 0.0), center + egui::vec2(5.0, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + egui::vec2(0.0, -5.0), center + egui::vec2(0.0, 5.0)],
                stroke,
            );
        }
        BtnIcon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(-4.0, -5.5),
                    center + egui::vec2(-4.0, 5.5),
                    center + egui::vec2(5.5, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        BtnIcon::Stop => {
            painter.line_segment(
                [center + egui::vec2(-4.0, -4.0), center + egui::vec2(4.0, 4.0)],
                stroke,
            );
            painter.line_segment(
                [center + egui::vec2(-4.0, 4.0), center + egui::vec2(4.0, -4.0)],
                stroke,
            );
        }
    }
}

fn button_icon(
    ui: &mut Ui,
    label: &str,
    pal: Btn,
    enabled: bool,
    icon: BtnIcon,
    font_size: f32,
    pad_x: f32,
    pad_y: f32,
    min_w: f32,
    min_h: f32,
) -> egui::Response {
    let tcol = if enabled { pal.fg } else { TEXT_DIM };
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::new(font_size, FontFamily::Proportional),
        tcol,
    );
    let icon_w = if icon == BtnIcon::None { 0.0 } else { 18.0 };
    let content_w = icon_w + galley.size().x;
    let w = (content_w + pad_x * 2.0).max(min_w);
    let h = (galley.size().y + pad_y * 2.0).max(min_h);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    let hovered = enabled && resp.hovered();
    let down = enabled && resp.is_pointer_button_down_on();
    let fill = if !enabled {
        BG_ELEVATED
    } else if down {
        pal.active
    } else if hovered {
        pal.hover
    } else {
        pal.bg
    };
    ui.painter().rect_filled(rect, Rounding::same(6.0), fill);
    let start_x = rect.center().x - content_w * 0.5;
    if icon != BtnIcon::None {
        draw_btn_icon(
            ui.painter(),
            egui::pos2(start_x + 5.0, rect.center().y),
            icon,
            tcol,
        );
    }
    ui.painter().galley(
        egui::pos2(
            start_x + icon_w,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        tcol,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn button(
    ui: &mut Ui,
    label: &str,
    pal: Btn,
    enabled: bool,
    font_size: f32,
    pad_x: f32,
    pad_y: f32,
    min_w: f32,
    min_h: f32,
) -> egui::Response {
    button_icon(
        ui,
        label,
        pal,
        enabled,
        BtnIcon::None,
        font_size,
        pad_x,
        pad_y,
        min_w,
        min_h,
    )
}

fn btn_primary(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_GREEN, true, 14.0, 16.0, 8.0, 0.0, 34.0)
}

fn btn_primary_icon(ui: &mut Ui, icon: BtnIcon, label: &str) -> egui::Response {
    button_icon(ui, label, BTN_GREEN, true, icon, 14.0, 16.0, 8.0, 0.0, 34.0)
}

fn btn_primary_enabled(ui: &mut Ui, enabled: bool, label: &str) -> egui::Response {
    button(ui, label, BTN_GREEN, enabled, 14.0, 16.0, 8.0, 96.0, 34.0)
}

fn btn_primary_enabled_icon(
    ui: &mut Ui,
    enabled: bool,
    icon: BtnIcon,
    label: &str,
) -> egui::Response {
    button_icon(ui, label, BTN_GREEN, enabled, icon, 14.0, 16.0, 8.0, 96.0, 34.0)
}

fn btn_primary_small(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_GREEN, true, 13.0, 10.0, 5.0, 0.0, 26.0)
}

fn btn_danger_enabled_icon(
    ui: &mut Ui,
    enabled: bool,
    icon: BtnIcon,
    label: &str,
) -> egui::Response {
    button_icon(ui, label, BTN_RED, enabled, icon, 14.0, 16.0, 8.0, 80.0, 34.0)
}

fn btn_danger_small(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_RED, true, 13.0, 10.0, 5.0, 0.0, 26.0)
}

fn btn_info(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_INFO, true, 14.0, 14.0, 8.0, 0.0, 34.0)
}

fn btn_secondary(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_SECONDARY, true, 14.0, 14.0, 7.0, 70.0, 32.0)
}

fn btn_secondary_small(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_SECONDARY, true, 13.0, 10.0, 5.0, 0.0, 28.0)
}

fn btn_ghost(ui: &mut Ui, label: &str) -> egui::Response {
    button(ui, label, BTN_GHOST, true, 13.0, 10.0, 5.0, 0.0, 28.0)
}

fn tab_button(ui: &mut Ui, label: &str, selected: bool) -> egui::Response {
    let base = if selected { TEXT } else { TEXT_SOFT };
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::new(14.5, FontFamily::Proportional),
        base,
    );
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + 24.0, 34.0), egui::Sense::click());
    let color = if selected { TEXT } else if resp.hovered() { TEXT } else { base };
    if resp.hovered() && !selected {
        ui.painter().rect_filled(
            egui::Rect::from_min_max(rect.min + egui::vec2(4.0, 4.0), rect.max - egui::vec2(4.0, 4.0)),
            Rounding::same(6.0),
            ACCENT,
        );
    }
    ui.painter().text(
        rect.center() - egui::vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        label,
        FontId::new(14.5, FontFamily::Proportional),
        color,
    );
    if selected {
        let bar = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + 6.0, rect.max.y - 2.0),
            egui::vec2(rect.width() - 12.0, 2.0),
        );
        ui.painter().rect_filled(bar, Rounding::same(1.0), TEXT);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn list_row(ui: &mut Ui, selected: bool, text: &str, width: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::click());
    if selected {
        ui.painter().rect_filled(
            rect,
            Rounding::same(4.0),
            Color32::from_rgba_unmultiplied(30, 64, 175, 51),
        );
        ui.painter()
            .rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0_f32, SELECTION));
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(4.0), BG_ELEVATED);
    }
    ui.painter().text(
        rect.left_center() + egui::vec2(8.0, 0.0),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.5),
        TEXT,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn progress_bar(ui: &mut Ui, frac: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 6.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(3.0), ACCENT);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill = egui::Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * f, rect.height()),
        );
        ui.painter()
            .rect_filled(fill, Rounding::same(3.0), GREEN);
    }
}

// ---------- shared drawing helpers ----------

pub fn paint_block(painter: &egui::Painter, rect: egui::Rect, key: &str) {
    let px = rect.width() / 8.0;
    for y in 0..8 {
        for x in 0..8 {
            let r = egui::Rect::from_min_size(
                rect.min + egui::vec2(x as f32 * px, y as f32 * px),
                egui::vec2(px + 0.4, px + 0.4),
            );
            painter.rect_filled(r, Rounding::same(0.0), pixel_color(key, x, y));
        }
    }
    painter.rect_stroke(
        rect,
        Rounding::same(4.0),
        Stroke::new(1.0_f32, Color32::from_rgb(63, 63, 63)),
    );
}

fn pixel_color(key: &str, x: usize, y: usize) -> Color32 {
    let r = (x * 37 + y * 91 + x * y * 7 + key.len() * 13) % 11;
    let pick = |b: (u8, u8, u8), l: (u8, u8, u8), d: (u8, u8, u8)| -> Color32 {
        let c = if r < 3 {
            l
        } else if r < 5 {
            d
        } else {
            b
        };
        Color32::from_rgb(c.0, c.1, c.2)
    };
    match key {
        "default" => {
            if y < 3 {
                pick((88, 165, 62), (104, 185, 74), (72, 142, 50))
            } else {
                pick((134, 96, 67), (150, 110, 78), (116, 82, 56))
            }
        }
        "grass" => pick((88, 165, 62), (104, 185, 74), (72, 142, 50)),
        "stone" | "cobblestone" => pick((128, 128, 128), (142, 142, 142), (112, 112, 112)),
        "diamond" => pick((74, 210, 220), (120, 232, 240), (52, 176, 190)),
        "gold" | "gold_ingot" => pick((245, 200, 50), (255, 224, 96), (212, 164, 30)),
        "iron" | "iron_ingot" => pick((205, 205, 210), (228, 228, 232), (170, 170, 176)),
        "redstone" | "redstone_dust" => pick((200, 40, 40), (235, 70, 60), (160, 25, 25)),
        "emerald" => pick((40, 190, 90), (80, 230, 120), (25, 150, 65)),
        "coal" => pick((45, 45, 48), (70, 70, 74), (25, 25, 28)),
        "apple" => pick((205, 40, 45), (235, 80, 70), (165, 25, 32)),
        "book" => pick((150, 105, 65), (175, 130, 85), (120, 82, 48)),
        "tnt" => {
            if y == 3 || y == 4 {
                pick((238, 238, 230), (250, 250, 245), (214, 214, 205))
            } else if y == 0 {
                pick((150, 40, 35), (170, 55, 48), (125, 30, 26))
            } else {
                pick((205, 45, 40), (232, 70, 62), (172, 32, 30))
            }
        }
        "obsidian" => pick((40, 28, 62), (62, 45, 90), (26, 18, 42)),
        "sand" => pick((219, 205, 150), (235, 222, 170), (196, 180, 126)),
        "oak_planks" | "oak" | "wood" => pick((162, 130, 78), (180, 148, 95), (138, 108, 62)),
        _ => pick((128, 128, 128), (150, 150, 150), (105, 105, 105)),
    }
}

pub fn paint_avatar(painter: &egui::Painter, rect: egui::Rect, name: &str) {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let bg = [
        Color32::from_rgb(70, 110, 170),
        Color32::from_rgb(80, 140, 90),
        Color32::from_rgb(150, 90, 60),
        Color32::from_rgb(120, 80, 150),
        Color32::from_rgb(60, 140, 150),
        Color32::from_rgb(170, 120, 50),
    ][(h % 6) as usize];
    painter.rect_filled(rect, Rounding::same(6.0), bg);
    let head = egui::Rect::from_center_size(
        rect.center() + egui::vec2(0.0, rect.height() * 0.07),
        egui::vec2(rect.width() * 0.62, rect.height() * 0.62),
    );
    let skin = Color32::from_rgb(236, 192, 152);
    painter.rect_filled(head, Rounding::same(0.0), skin);
    let hair = [
        Color32::from_rgb(60, 40, 25),
        Color32::from_rgb(35, 30, 30),
        Color32::from_rgb(190, 150, 70),
        Color32::from_rgb(120, 60, 30),
    ][((h >> 3) % 4) as usize];
    painter.rect_filled(
        egui::Rect::from_min_size(head.min, egui::vec2(head.width(), head.height() * 0.34)),
        Rounding::same(0.0),
        hair,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(head.min, egui::vec2(head.width() * 0.14, head.height() * 0.62)),
        Rounding::same(0.0),
        hair,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(head.max.x - head.width() * 0.14, head.min.y),
            egui::vec2(head.width() * 0.14, head.height() * 0.62),
        ),
        Rounding::same(0.0),
        hair,
    );
    let ew = head.width() * 0.16;
    let ey = head.min.y + head.height() * 0.52;
    let eye = Color32::from_rgb(50, 70, 110);
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(head.min.x + head.width() * 0.2, ey),
            egui::vec2(ew, ew),
        ),
        Rounding::same(0.0),
        eye,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(head.min.x + head.width() * 0.64, ey),
            egui::vec2(ew, ew),
        ),
        Rounding::same(0.0),
        eye,
    );
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(
                head.min.x + head.width() * 0.36,
                head.min.y + head.height() * 0.76,
            ),
            egui::vec2(head.width() * 0.28, head.height() * 0.07),
        ),
        Rounding::same(0.0),
        Color32::from_rgb(150, 90, 80),
    );
    painter.rect_stroke(rect, Rounding::same(6.0), Stroke::new(1.0_f32, BORDER));
}

fn group_box<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin {
            left: 12.0,
            right: 12.0,
            top: 10.0,
            bottom: 10.0,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).size(13.0).color(TEXT_MUTED));
            ui.add_space(6.0);
            add(ui)
        })
        .inner
}

fn icon_picker(ui: &mut Ui, current: &mut String) {
    ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
    ui.horizontal_wrapped(|ui| {
        for key in ICON_KEYS {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
            if *current == *key {
                ui.painter().rect_stroke(
                    rect.expand(3.0),
                    Rounding::same(4.0),
                    Stroke::new(2.0_f32, GREEN),
                );
            } else if resp.hovered() {
                ui.painter()
                    .rect_filled(rect.expand(3.0), Rounding::same(4.0), ACCENT);
            }
            paint_block(ui.painter(), rect, key);
            if resp.clicked() {
                *current = key.to_string();
            }
        }
    });
}

fn java_label(app: &App, path: &str) -> String {
    if path.is_empty() {
        return "Automatic (newest Java found)".to_string();
    }
    match app.javas.iter().find(|j| j.path == path) {
        Some(j) => format!("Java {}  —  {}", j.version, path),
        None => path.to_string(),
    }
}

// ---------- main draw ----------

pub fn draw(ctx: &egui::Context, app: &mut App) {
    prism::draw(ctx, app);
}

// ---------- shared page helpers ----------

fn short_text(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn mods_tab(ui: &mut Ui, app: &mut App, inst: &Instance, inner_h: f32) {
    if app.mods_for.as_deref() != Some(inst.key.as_str()) {
        app.load_mods();
    }
    let mut remove: Option<String> = None;
    egui::Frame::none()
        .fill(BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_min_height(inner_h);
            ui.set_max_height(inner_h);
            egui::ScrollArea::vertical()
                .id_salt("mods_scroll")
                .max_height(inner_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.mods.is_empty() {
                        ui.label(
                            RichText::new(
                                "No mods installed in this instance. Use Explore to download mods.",
                            )
                            .size(13.0)
                            .color(TEXT_MUTED),
                        );
                    }
                    for m in &app.mods {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(m.title.as_str()).size(14.0).color(TEXT));
                                let mut sub = m.filename.clone();
                                if !m.version.is_empty() {
                                    sub.push_str(&format!("  |  {}", m.version));
                                }
                                ui.label(RichText::new(sub).size(11.5).color(TEXT_MUTED));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if btn_danger_small(ui, "Remove").clicked() {
                                    remove = Some(m.filename.clone());
                                }
                            });
                        });
                        ui.separator();
                    }
                });
        });
    if let Some(f) = remove {
        app.remove_mod(&inst.key, &f);
    }
}

fn worlds_tab(ui: &mut Ui, app: &mut App, inst: &Instance, inner_h: f32) {
    if app.worlds_for.as_deref() != Some(inst.key.as_str()) {
        app.load_worlds();
    }
    let mut open: Option<std::path::PathBuf> = None;
    let mut del: Option<(String, std::path::PathBuf)> = None;
    egui::Frame::none()
        .fill(BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(8.0))
        .inner_margin(Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_min_height(inner_h);
            ui.set_max_height(inner_h);
            egui::ScrollArea::vertical()
                .id_salt("worlds_scroll")
                .max_height(inner_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.worlds.is_empty() {
                        ui.label(
                            RichText::new("No worlds yet. Start the game and create one.")
                                .size(13.0)
                                .color(TEXT_MUTED),
                        );
                    }
                    for w in &app.worlds {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(w.folder.as_str()).size(14.0).color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if btn_danger_small(ui, "Delete").clicked() {
                                    del = Some((w.folder.clone(), w.dir.clone()));
                                }
                                if btn_secondary_small(ui, "Open").clicked() {
                                    open = Some(w.dir.clone());
                                }
                            });
                        });
                        ui.separator();
                    }
                });
        });
    if let Some(p) = open {
        crate::app::open_path(&p);
    }
    if let Some((name, dir)) = del {
        app.dialog = Dialog::DeleteWorld {
            key: inst.key.clone(),
            name,
            dir,
        };
    }
}

fn format_count(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn mod_color(id: &str) -> Color32 {
    let palette = [
        Color32::from_rgb(74, 222, 128),
        Color32::from_rgb(96, 165, 250),
        Color32::from_rgb(250, 204, 21),
        Color32::from_rgb(244, 114, 182),
        Color32::from_rgb(167, 139, 250),
        Color32::from_rgb(45, 212, 191),
        Color32::from_rgb(251, 146, 60),
    ];
    let sum: usize = id.bytes().map(|b| b as usize).sum();
    palette[sum % palette.len()]
}

fn version_label(v: &crate::modrinth::ModVersion) -> String {
    if v.name.is_empty() {
        v.version_number.clone()
    } else {
        v.name.clone()
    }
}

fn task_bar(ui: &mut Ui, width: f32, frac: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, Rounding::same(3.0), ACCENT);
    let f = frac.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill = egui::Rect::from_min_size(
            rect.min,
            egui::vec2(rect.width() * f, rect.height()),
        );
        ui.painter().rect_filled(fill, Rounding::same(3.0), GREEN);
    }
}

fn tasks_popup(ctx: &egui::Context, app: &mut App) {
    let mod_task = app.explore.installing.is_some();
    let installs: Vec<(String, String, f32)> = app
        .instances
        .iter()
        .filter_map(|i| {
            app.installs
                .get(&i.key)
                .filter(|s| s.error.is_none())
                .map(|s| (i.name.clone(), s.status.clone(), s.frac))
        })
        .collect();
    if installs.is_empty() && !mod_task {
        return;
    }
    egui::Window::new("active_tasks")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .anchor(Align2::RIGHT_BOTTOM, [-18.0, -38.0])
        .frame(
            egui::Frame::none()
                .fill(Color32::from_rgb(23, 23, 23))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(52, 52, 52)))
                .rounding(Rounding::same(10.0))
                .inner_margin(Margin::same(14.0)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(330.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Active tasks").size(14.0).color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if mod_task { "Downloading" } else { "Installing" })
                            .size(11.5)
                            .color(GREEN),
                    );
                });
            });
            ui.add_space(2.0);
            for (name, status, frac) in &installs {
                ui.add_space(6.0);
                ui.label(RichText::new(format!("Installing {name}")).size(13.0).color(TEXT));
                ui.label(
                    RichText::new(short_text(status, 60))
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    task_bar(ui, 266.0, *frac);
                    ui.label(
                        RichText::new(format!("{}%", (*frac * 100.0).round() as i32))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                });
            }
            if mod_task {
                ui.add_space(6.0);
                let title = if app.explore.install_title.is_empty() {
                    "mod".to_string()
                } else {
                    app.explore.install_title.clone()
                };
                ui.label(RichText::new(format!("Downloading {title}")).size(13.0).color(TEXT));
                ui.label(
                    RichText::new(short_text(&app.explore.install_status, 60))
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    task_bar(ui, 266.0, app.explore.install_frac);
                    ui.label(
                        RichText::new(format!(
                            "{}%",
                            (app.explore.install_frac * 100.0).round() as i32
                        ))
                        .size(11.0)
                        .color(TEXT_MUTED),
                    );
                });
            }
        });
}

fn mod_file_dialog(ctx: &egui::Context, app: &mut App, d: &mut crate::app::ModFileDialog) {
    let mut submit = false;
    let mut cancel = false;
    let window_title = match d.kind {
        ExploreKind::Mod => "Install mod",
        ExploreKind::ResourcePack => "Install resource pack",
        ExploreKind::ShaderPack => "Install shader pack",
        ExploreKind::Modpack => "Install modpack",
    };
    egui::Window::new(window_title)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(470.0)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new(d.title.as_str()).size(16.0).color(TEXT));
            let mut sub = d.version.version_number.clone();
            if let Some(first) = d.version.game_versions.first() {
                sub.push_str(&format!("  |  Minecraft {first}"));
            }
            ui.label(RichText::new(sub).size(12.5).color(TEXT_MUTED));
            ui.add_space(8.0);
            group_box(ui, "File", |ui| {
                if d.version.files.len() > 1 {
                    let current = d
                        .version
                        .files
                        .get(d.file_idx)
                        .map(|f| f.filename.clone())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("mod_file_pick")
                        .width(360.0)
                        .selected_text(RichText::new(current).size(13.0))
                        .show_ui(ui, |ui| {
                            for (i, f) in d.version.files.iter().enumerate() {
                                if ui
                                    .selectable_label(d.file_idx == i, f.filename.as_str())
                                    .clicked()
                                {
                                    d.file_idx = i;
                                    d.filename = f.filename.clone();
                                }
                            }
                        });
                    ui.add_space(4.0);
                } else if let Some(f) = d.version.files.get(d.file_idx) {
                    ui.label(RichText::new(f.filename.as_str()).size(12.5).color(TEXT_MUTED));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    ui.label("Save as:");
                    let out = ui.add(
                        egui::TextEdit::singleline(&mut d.filename)
                            .desired_width(360.0)
                            .hint_text("file name.jar"),
                    );
                    if !d.focused_once {
                        out.request_focus();
                        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), out.id) {
                            let n = d.filename.chars().count();
                            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(n),
                            )));
                            state.store(ui.ctx(), out.id);
                        }
                        d.focused_once = true;
                    }
                });
            });
            ui.add_space(6.0);
            let target = app
                .explore_target_instance()
                .map(|i| i.name.clone())
                .unwrap_or_else(|| "no instance".to_string());
            let note = match d.kind {
                ExploreKind::Mod => "Missing dependencies are added at their latest version.",
                ExploreKind::ResourcePack => "The zip file goes into the resourcepacks folder.",
                ExploreKind::ShaderPack => "The zip file goes into the shaderpacks folder.",
                ExploreKind::Modpack => "The modpack goes into a new instance.",
            };
            ui.label(
                RichText::new(format!("Install to: {target}   |   {note}"))
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if btn_primary_enabled(ui, !d.filename.trim().is_empty(), "Install").clicked() {
                    submit = true;
                }
                if btn_secondary(ui, "Cancel").clicked() {
                    cancel = true;
                }
            });
        });
    if submit {
        let dlg = d.clone();
        app.install_mod_file(&dlg);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn modpack_dialog(ctx: &egui::Context, app: &mut App, d: &mut ModpackDialog) {
    let mut submit = false;
    let mut cancel = false;
    egui::Window::new("Install Modpack")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(500.0)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            group_box(ui, "Modpack", |ui| {
                egui::Grid::new("pack_grid")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("File:");
                        let file = d
                            .path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();
                        ui.label(RichText::new(file).size(13.0).color(TEXT_SOFT));
                        ui.end_row();
                        ui.label("Instance name:");
                        ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(320.0));
                        ui.end_row();
                        ui.label("Minecraft:");
                        ui.label(
                            RichText::new(if d.mc_version.is_empty() {
                                "(none)".to_string()
                            } else {
                                d.mc_version.clone()
                            })
                            .size(13.0)
                            .color(TEXT_SOFT),
                        );
                        ui.end_row();
                        ui.label("Mod loader:");
                        let loader = if d.loader == LoaderKind::Vanilla {
                            "Vanilla".to_string()
                        } else {
                            format!("{} {}", d.loader.label(), d.loader_version)
                        };
                        ui.label(RichText::new(loader).size(13.0).color(TEXT_SOFT));
                        ui.end_row();
                        ui.label("Files:");
                        ui.label(RichText::new(d.files.to_string()).size(13.0).color(TEXT_SOFT));
                        ui.end_row();
                    });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "A new instance is created. The loader, pack files and overrides are downloaded into it.",
                )
                .size(12.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if btn_primary_enabled(
                    ui,
                    !d.name.trim().is_empty() && !d.mc_version.is_empty(),
                    "Install",
                )
                .clicked()
                {
                    submit = true;
                }
                if btn_secondary(ui, "Cancel").clicked() {
                    cancel = true;
                }
            });
        });
    if submit {
        let dlg = d.clone();
        app.start_modpack_install(&dlg);
    } else if cancel {
        app.dialog = Dialog::None;
    } else if matches!(app.dialog, Dialog::Modpack(_)) {
        app.dialog = Dialog::Modpack(d.clone());
    }
}

// ---------- dialogs ----------

fn dialogs(ctx: &egui::Context, app: &mut App) {
    match app.dialog.clone() {
        Dialog::None => {}
        Dialog::Create(mut d) => prism::create_dialog(ctx, app, &mut d),
        Dialog::ModFile(mut d) => mod_file_dialog(ctx, app, &mut d),
        Dialog::Modpack(mut d) => modpack_dialog(ctx, app, &mut d),
        Dialog::GlobalSettings(mut s) => prism::settings_dialog(ctx, app, &mut s),
        Dialog::Export(mut d) => prism::export_dialog(ctx, app, &mut d),
        Dialog::About => prism::about_dialog(ctx, app),
        Dialog::Accounts {
            mut input,
            mut editing,
            mut error,
        } => prism::accounts_dialog(ctx, app, &mut input, &mut editing, &mut error),
        Dialog::InstanceSettings(mut dlg) => prism::instance_settings_dialog(ctx, app, &mut dlg),
        Dialog::Delete { key } => delete_dialog(ctx, app, &key),
        Dialog::DeleteWorld { key, name, dir } => delete_world_dialog(ctx, app, &key, &name, &dir),
        Dialog::CrashReport {
            key,
            title,
            dir,
            text,
        } => crash_report_dialog(ctx, app, &key, &title, &dir, &text),
    }
}

fn delete_dialog(ctx: &egui::Context, app: &mut App, key: &str) {
    let inst = app.instances.iter().find(|i| i.key == key);
    let name = inst
        .map(|i| i.name.clone())
        .unwrap_or_else(|| key.to_string());
    let linked = inst.map(|i| i.linked).unwrap_or(false);
    let mut close = false;
    egui::Window::new(if linked { "Remove Link" } else { "Delete Instance" })
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            if linked {
                ui.label(RichText::new(format!("Remove the link to \"{name}\"?")).strong());
                ui.label(
                    RichText::new("The instance folder stays in place. No files are deleted.")
                        .color(TEXT_MUTED),
                );
            } else {
                ui.label(RichText::new(format!("Delete instance \"{name}\"?")).strong());
                ui.label(
                    RichText::new("This removes the instance folder, including its worlds and settings.")
                        .color(TEXT_MUTED),
                );
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let label = if linked { "Remove Link" } else { "Delete" };
                if button(ui, label, BTN_RED, true, 14.0, 16.0, 8.0, 70.0, 34.0).clicked() {
                    app.delete_instance(key);
                    close = true;
                }
                if btn_secondary(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    if close && matches!(app.dialog, Dialog::Delete { .. }) {
        app.dialog = Dialog::None;
    }
}

fn crash_report_dialog(
    ctx: &egui::Context,
    app: &mut App,
    _key: &str,
    title: &str,
    dir: &std::path::Path,
    text: &str,
) {
    let mut close = false;
    let mut open = false;
    egui::Window::new("Minecraft Crashed")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(780.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!("Crash report: {title}"))
                    .size(15.0)
                    .color(TEXT),
            );
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(BG)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::same(8.0))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("crash_scroll")
                        .max_height(400.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for line in text.lines() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(line).monospace().size(12.5).color(TEXT_SOFT),
                                    )
                                    .selectable(true),
                                );
                            }
                        });
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if btn_primary(ui, "Open Crash Reports Folder").clicked() {
                    open = true;
                }
                if btn_secondary(ui, "Close").clicked() {
                    close = true;
                }
            });
        });
    if open {
        crate::app::open_path(dir);
    }
    if close && matches!(app.dialog, Dialog::CrashReport { .. }) {
        app.dialog = Dialog::None;
    }
}

fn delete_world_dialog(
    ctx: &egui::Context,
    app: &mut App,
    _key: &str,
    name: &str,
    dir: &std::path::Path,
) {
    let mut action = 0u8;
    egui::Window::new("Delete World")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                RichText::new(format!("Delete world \"{name}\"?")).strong(),
            );
            ui.label(RichText::new("This cannot be undone.").color(TEXT_MUTED));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if button(ui, "Delete", BTN_RED, true, 14.0, 16.0, 8.0, 70.0, 34.0).clicked() {
                    action = 1;
                }
                if btn_secondary(ui, "Cancel").clicked() {
                    action = 2;
                }
            });
        });
    if action == 1 {
        match std::fs::remove_dir_all(dir) {
            Ok(()) => {
                app.worlds.retain(|w| w.dir != dir);
                app.status = "World deleted.".to_string();
            }
            Err(e) => {
                app.status = format!("Delete failed: {e}");
            }
        }
        app.dialog = Dialog::None;
    } else if action == 2 {
        app.dialog = Dialog::None;
    }
}
