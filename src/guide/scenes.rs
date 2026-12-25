//! What each scene shows on the cartoon iPhone at a given beat.

use super::Scene;
use super::phone::{BLUE, GREEN, INK, MUTED, Phone, SCREEN, pulse};
use crate::i18n::{Key, Lang, t};
use eframe::egui::{Align2, Color32};

/// `beat`/`p` drive the instruction sequence, `time` the continuous motion.
pub fn draw(ph: &Phone, scene: Scene, beat: usize, p: f32, time: f32, lang: Lang) {
    let tr = |k| t(lang, k);
    match scene {
        Scene::Plug => {
            ph.frame(Color32::BLACK);
            // The cable slides in, then the phone lights up to be unlocked.
            let gap = if beat == 0 {
                (1.0 - p * 1.8).max(0.0) * 30.0
            } else {
                0.0
            };
            if beat == 1 {
                ph.rect(26.0, 10.0, 148.0, 296.0, 22, SCREEN);
                ph.keypad(p);
            }
            ph.rect(88.0, 292.0 + gap, 24.0, 14.0, 3, BLUE);
            ph.rect(95.0, 304.0 + gap, 10.0, 40.0, 3, BLUE);
        }
        Scene::Trust => {
            ph.frame(SCREEN);
            if beat == 0 {
                ph.keypad(p);
            } else {
                ph.dialog(
                    tr(Key::IosTrustTitle),
                    "",
                    tr(Key::IosDontTrust),
                    tr(Key::IosTrust),
                );
                ph.tap(133.0, 197.0, p);
            }
        }
        Scene::Settings | Scene::Search => settings(ph, beat, p, lang),
        Scene::Reboot => {
            ph.frame(Color32::BLACK);
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                let fade = (time * 1.2 - i as f32 / 8.0).rem_euclid(1.0);
                let c = Color32::WHITE.gamma_multiply(1.0 - fade * 0.85);
                ph.circle(100.0 + 22.0 * a.cos(), 158.0 + 22.0 * a.sin(), 4.0, c);
            }
        }
        Scene::Unlock => {
            ph.frame(SCREEN);
            ph.keypad(p);
        }
        Scene::Confirm => {
            ph.frame(SCREEN);
            if beat == 0 {
                ph.dialog(
                    tr(Key::IosDevMode),
                    "",
                    tr(Key::IosCancel),
                    tr(Key::IosTurnOn),
                );
                ph.tap(133.0, 197.0, p);
            } else {
                ph.keypad(p);
            }
        }
        Scene::Done => {
            ph.frame(SCREEN);
            ph.circle(100.0, 150.0, 34.0 + 3.0 * pulse(time / 4.0), GREEN);
            ph.line((84.0, 151.0), (96.0, 163.0), 6.0, Color32::WHITE);
            ph.line((95.0, 163.0), (118.0, 138.0), 6.0, Color32::WHITE);
        }
    }
}

/// Settings › Privacy & Security › Developer Mode › switch › Restart.
fn settings(ph: &Phone, beat: usize, p: f32, lang: Lang) {
    let tr = |k| t(lang, k);
    ph.frame(SCREEN);
    match beat {
        0 => {
            // Home screen with the gear icon.
            for i in 0..12 {
                let (x, y) = (38.0 + 34.0 * (i % 4) as f32, 50.0 + 42.0 * (i / 4) as f32);
                ph.rect(x, y, 24.0, 24.0, 6, MUTED.gamma_multiply(0.35));
            }
            ph.rect(72.0, 176.0, 56.0, 56.0, 14, MUTED);
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                ph.circle(
                    100.0 + 17.0 * a.cos(),
                    204.0 + 17.0 * a.sin(),
                    4.5,
                    Color32::WHITE,
                );
            }
            ph.circle(100.0, 204.0, 15.0, Color32::WHITE);
            ph.circle(100.0, 204.0, 7.0, MUTED);
            ph.label(100.0, 244.0, 11.0, INK, tr(Key::IosSettings));
            ph.tap(100.0, 204.0, p);
        }
        1 | 2 => {
            let title = if beat == 1 {
                Key::IosSettings
            } else {
                Key::IosPrivacy
            };
            ph.text(34.0, 48.0, Align2::LEFT_CENTER, 12.0, INK, tr(title));
            // The list scrolls down until the wanted row shows up.
            let scroll = (1.0 - p * 2.2).max(0.0) * 70.0;
            for i in 0..4 {
                let y = 66.0 + 36.0 * i as f32 + scroll;
                ph.rect(32.0, y, 136.0, 30.0, 8, Color32::WHITE);
                ph.rect(40.0, y + 12.0, 60.0 + 12.0 * (i % 2) as f32, 6.0, 3, SCREEN);
            }
            let row = if beat == 1 {
                Key::IosPrivacy
            } else {
                Key::IosDevMode
            };
            ph.row(214.0 + scroll, tr(row), (scroll == 0.0).then_some(p));
            ph.tap(140.0, 229.0 + scroll, p);
        }
        _ => {
            ph.text(
                34.0,
                48.0,
                Align2::LEFT_CENTER,
                11.0,
                INK,
                tr(Key::IosDevMode),
            );
            let on = if beat == 3 {
                ((p - 0.6) * 5.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            ph.rect(32.0, 70.0, 136.0, 30.0, 8, Color32::WHITE);
            let name = tr(Key::IosDevMode);
            ph.text(37.0, 85.0, Align2::LEFT_CENTER, 8.5, INK, name);
            ph.switch(135.0, 76.0, on);
            if beat == 3 {
                ph.tap(150.0, 85.0, p);
            } else {
                ph.dialog(
                    tr(Key::IosDevMode),
                    "",
                    tr(Key::IosCancel),
                    tr(Key::IosRestart),
                );
                ph.tap(133.0, 197.0, p);
            }
        }
    }
}
