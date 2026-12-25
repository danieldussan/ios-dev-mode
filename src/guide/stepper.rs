//! The four things the user lives through, as a horizontal progress line.

use crate::i18n::{Key, Lang, t};
use eframe::egui::{self, Align2, Color32, FontId, Sense, Stroke, vec2};

const STAGES: [Key; 4] = [
    Key::StageSettings,
    Key::StageRestart,
    Key::StageUnlock,
    Key::StageConfirm,
];

/// `current` is the active stage; `STAGES.len()` means everything is done.
pub fn show(ui: &mut egui::Ui, current: usize, lang: Lang) {
    let green = Color32::from_rgb(46, 160, 67);
    let amber = Color32::from_rgb(214, 148, 24);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let painter = ui.painter();
    let slot = rect.width() / STAGES.len() as f32;
    let y = rect.top() + 13.0;
    for (i, key) in STAGES.iter().enumerate() {
        let x = rect.left() + slot * (i as f32 + 0.5);
        let color = if i < current {
            green
        } else if i == current {
            amber
        } else {
            Color32::GRAY
        };
        if i + 1 < STAGES.len() {
            painter.line_segment(
                [egui::pos2(x + 16.0, y), egui::pos2(x + slot - 16.0, y)],
                Stroke::new(2.0, if i < current { green } else { Color32::GRAY }),
            );
        }
        painter.circle_filled(egui::pos2(x, y), 12.0, color);
        if i < current {
            let white = Stroke::new(2.5, Color32::WHITE);
            let p = |dx, dy| egui::pos2(x + dx, y + dy);
            painter.line_segment([p(-5.0, 0.0), p(-1.0, 4.0)], white);
            painter.line_segment([p(-1.5, 4.0), p(5.0, -4.0)], white);
        } else {
            painter.text(
                egui::pos2(x, y),
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                FontId::proportional(13.0),
                Color32::WHITE,
            );
        }
        painter.text(
            egui::pos2(x, y + 24.0),
            Align2::CENTER_CENTER,
            t(lang, *key),
            FontId::proportional(12.0),
            ui.visuals().text_color(),
        );
    }
    let now = STAGES.get(current).map_or("", |k| t(lang, *k));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, now));
}
