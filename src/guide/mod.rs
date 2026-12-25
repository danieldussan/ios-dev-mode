//! Animated "what to do on the iPhone" tutorial. egui only rasterizes static SVG, so the
//! animations are painted directly.

mod phone;
mod scenes;
pub mod stepper;

use crate::i18n::{Key, Lang, t};
use crate::model::{AppState, ErrorKind, Phase};
use eframe::egui::{self, RichText, Sense, WidgetInfo, WidgetType};
use std::time::Duration;

/// Seconds each instruction stays on screen.
const BEAT: f64 = 2.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Plug,
    Trust,
    Settings,
    /// Reveal failed: only look for the switch, it may not be there.
    Search,
    Reboot,
    Unlock,
    Confirm,
    Done,
}

impl Scene {
    pub fn of(s: &AppState) -> Option<Scene> {
        Some(match s {
            AppState::Idle | AppState::NoDevice => Scene::Plug,
            AppState::NotTrusted(_) => Scene::Trust,
            AppState::PhoneLocked
            | AppState::Error(ErrorKind::Locked)
            | AppState::Waiting(Phase::Locked) => Scene::Unlock,
            AppState::Waiting(Phase::Settings) | AppState::Error(ErrorKind::WatchTimeout) => {
                Scene::Settings
            }
            AppState::Waiting(Phase::NoToggle) => Scene::Search,
            AppState::Waiting(Phase::Rebooting) => Scene::Reboot,
            AppState::Waiting(Phase::Confirm) => Scene::Confirm,
            AppState::Success => Scene::Done,
            _ => return None,
        })
    }

    /// One caption per animation beat, in order.
    pub fn captions(self) -> &'static [Key] {
        match self {
            Scene::Plug => &[Key::CapPlug, Key::CapPasscode],
            Scene::Trust => &[Key::CapPasscode, Key::CapTrust],
            Scene::Settings => &[
                Key::CapOpenSettings,
                Key::CapPrivacy,
                Key::CapDevMode,
                Key::CapSwitchOn,
                Key::CapRestart,
            ],
            Scene::Search => &[Key::CapOpenSettings, Key::CapPrivacy, Key::CapDevMode],
            Scene::Reboot => &[Key::CapWait],
            Scene::Unlock => &[Key::CapPasscode],
            Scene::Confirm => &[Key::CapTurnOn, Key::CapPasscode],
            Scene::Done => &[Key::CapDone],
        }
    }
}

/// (beat index, progress 0..1 inside the beat) at `elapsed` seconds, looping.
fn beat_at(elapsed: f64, beats: usize) -> (usize, f32) {
    let x = (elapsed / BEAT).rem_euclid(beats as f64);
    (x as usize, x.fract() as f32)
}

pub fn show(ui: &mut egui::Ui, scene: Scene, lang: Lang) {
    let now = ui.input(|i| i.time);
    // Every new scene starts from its first instruction.
    let start = ui.data_mut(|d| {
        let slot = d.get_temp_mut_or(egui::Id::new("guide"), (scene, now));
        if slot.0 != scene {
            *slot = (scene, now);
        }
        slot.1
    });
    let captions = scene.captions();
    let (beat, p) = beat_at(now - start, captions.len());

    let caption = t(lang, captions[beat]);
    let (rect, response) = ui.allocate_exact_size(phone::SIZE, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, caption));
    scenes::draw(
        &phone::Phone::new(ui.painter_at(rect), rect),
        scene,
        beat,
        p,
        now as f32,
        lang,
    );

    ui.add_space(6.0);
    let text = if captions.len() > 1 {
        format!("{}/{}  {caption}", beat + 1, captions.len())
    } else {
        caption.to_string()
    };
    ui.label(RichText::new(text).size(16.0).strong());
    ui.ctx().request_repaint_after(Duration::from_millis(33));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beats_loop() {
        assert_eq!(beat_at(0.0, 3).0, 0);
        assert_eq!(beat_at(BEAT * 1.5, 3), (1, 0.5));
        assert_eq!(beat_at(BEAT * 3.0, 3).0, 0);
    }

    #[test]
    fn every_waiting_phase_has_an_animation() {
        for p in [
            Phase::Settings,
            Phase::NoToggle,
            Phase::Rebooting,
            Phase::Locked,
            Phase::Confirm,
        ] {
            assert!(Scene::of(&AppState::Waiting(p)).is_some(), "{p:?}");
        }
    }
}
