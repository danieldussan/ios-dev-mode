//! Drawing primitives for the cartoon iPhone. Coordinates are relative to the canvas.

use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2,
};

pub const SIZE: Vec2 = vec2(200.0, 316.0);
pub const BLUE: Color32 = Color32::from_rgb(0, 122, 255);
pub const GREEN: Color32 = Color32::from_rgb(52, 199, 89);
pub const INK: Color32 = Color32::from_rgb(28, 28, 30);
pub const MUTED: Color32 = Color32::from_rgb(142, 142, 147);
pub const SCREEN: Color32 = Color32::from_rgb(242, 242, 247);
const BEZEL: Color32 = Color32::from_rgb(58, 58, 62);

pub struct Phone {
    painter: Painter,
    origin: Pos2,
}

impl Phone {
    pub fn new(painter: Painter, canvas: Rect) -> Self {
        Self {
            painter,
            origin: canvas.min,
        }
    }

    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y)
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: u8, fill: Color32) {
        let r = Rect::from_min_size(self.at(x, y), vec2(w, h));
        self.painter.rect_filled(r, radius, fill);
    }

    pub fn circle(&self, x: f32, y: f32, radius: f32, fill: Color32) {
        self.painter.circle_filled(self.at(x, y), radius, fill);
    }

    pub fn line(&self, from: (f32, f32), to: (f32, f32), width: f32, color: Color32) {
        self.painter.line_segment(
            [self.at(from.0, from.1), self.at(to.0, to.1)],
            Stroke::new(width, color),
        );
    }

    pub fn text(&self, x: f32, y: f32, anchor: Align2, size: f32, color: Color32, text: &str) {
        self.painter.text(
            self.at(x, y),
            anchor,
            text,
            FontId::proportional(size),
            color,
        );
    }

    pub fn label(&self, x: f32, y: f32, size: f32, color: Color32, text: &str) {
        self.text(x, y, Align2::CENTER_CENTER, size, color, text);
    }

    /// Body with an empty screen of the given color.
    pub fn frame(&self, screen: Color32) {
        self.rect(20.0, 4.0, 160.0, 308.0, 28, BEZEL);
        self.rect(26.0, 10.0, 148.0, 296.0, 22, screen);
        self.rect(75.0, 16.0, 50.0, 14.0, 7, Color32::BLACK);
    }

    /// A Settings list row; `focus` (0..1) pulses a blue outline around it.
    pub fn row(&self, y: f32, text: &str, focus: Option<f32>) {
        self.rect(32.0, y, 136.0, 30.0, 8, Color32::WHITE);
        self.text(40.0, y + 15.0, Align2::LEFT_CENTER, 9.5, INK, text);
        if let Some(p) = focus {
            let grow = 2.0 + pulse(p) * 2.0;
            let r = Rect::from_min_size(self.at(32.0, y), vec2(136.0, 30.0)).expand(grow);
            self.painter
                .rect_stroke(r, 10, Stroke::new(2.0, BLUE), StrokeKind::Middle);
        }
    }

    pub fn switch(&self, x: f32, y: f32, on: f32) {
        let fill = if on > 0.5 { GREEN } else { MUTED };
        self.rect(x, y, 30.0, 18.0, 9, fill);
        self.circle(x + 9.0 + 12.0 * on, y + 9.0, 7.5, Color32::WHITE);
    }

    /// Alert with two buttons; the right one is the one to tap.
    pub fn dialog(&self, title: &str, body: &str, left: &str, right: &str) {
        self.rect(34.0, 110.0, 132.0, 104.0, 14, Color32::WHITE);
        self.label(100.0, 130.0, 10.0, INK, title);
        self.label(100.0, 150.0, 8.5, MUTED, body);
        self.line((34.0, 180.0), (166.0, 180.0), 1.0, SCREEN);
        self.line((100.0, 180.0), (100.0, 214.0), 1.0, SCREEN);
        self.label(67.0, 197.0, 10.0, MUTED, left);
        self.label(133.0, 197.0, 11.0, BLUE, right);
    }

    /// Finger tap: a ripple that grows and fades during the second half of a beat.
    pub fn tap(&self, x: f32, y: f32, p: f32) {
        if p < 0.45 {
            return;
        }
        let k = ((p - 0.45) / 0.55).min(1.0);
        self.painter.circle_stroke(
            self.at(x, y),
            8.0 + 16.0 * k,
            Stroke::new(3.0, BLUE.gamma_multiply(1.0 - k)),
        );
        self.circle(x, y, 8.0, BLUE.gamma_multiply(0.55));
    }

    /// Passcode screen: dots fill up as `p` advances.
    pub fn keypad(&self, p: f32) {
        for i in 0..6 {
            let filled = (p * 7.0) as usize > i;
            let c = if filled {
                INK
            } else {
                MUTED.gamma_multiply(0.4)
            };
            self.circle(70.0 + 12.0 * i as f32, 80.0, 4.0, c);
        }
        let digits = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "", "0", ""];
        for (i, d) in digits.iter().enumerate().filter(|(_, d)| !d.is_empty()) {
            let p = pos2(62.0 + 38.0 * (i % 3) as f32, 130.0 + 38.0 * (i / 3) as f32);
            self.circle(p.x, p.y, 15.0, Color32::WHITE);
            self.label(p.x, p.y, 13.0, INK, d);
        }
    }
}

/// 0 → 1 → 0 twice per beat.
pub fn pulse(p: f32) -> f32 {
    (p * std::f32::consts::TAU * 2.0).sin().abs()
}
