use crate::i18n::{Key, Lang, t};
use crate::model::{AppState, AppleSvc, Command, Event};
use crate::ui;
use eframe::egui;
use std::sync::mpsc::Receiver;
use tokio::sync::mpsc::UnboundedSender;

const ITUNES_URL: &str = "https://www.apple.com/itunes/";
const DEVICES_URL: &str = "https://apps.microsoft.com/detail/9np83lwlpz9k";

pub struct App {
    pub state: AppState,
    pub log: Vec<String>,
    pub cmd_tx: UnboundedSender<Command>,
    pub ev_rx: Receiver<Event>,
    pub warned_usbmuxd: bool,
    pub lang: Lang,
}

impl App {
    pub fn new(cmd_tx: UnboundedSender<Command>, ev_rx: Receiver<Event>) -> Self {
        Self {
            state: AppState::Idle,
            log: Vec::new(),
            cmd_tx,
            ev_rx,
            warned_usbmuxd: false,
            lang: Lang::from_env(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        for ev in self.ev_rx.try_iter() {
            match ev {
                Event::State(s) => self.state = s,
                Event::Log(l) => self.log.push(l),
            }
        }

        let prev = self.lang;
        egui::Panel::bottom("footer").show(ui, |ui| ui::footer(ui, &mut self.lang));
        if self.lang != prev {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(
                t(self.lang, Key::WindowTitle).into(),
            ));
        }

        let mut cmd = None;
        egui::CentralPanel::default().show(ui, |ui| {
            cmd = ui::show(ui, &self.state, &self.log, self.lang);
        });
        if let Some(c) = cmd {
            let _ = self.cmd_tx.send(c);
        }

        if self.state == AppState::NoUsbmuxd(AppleSvc::NotInstalled) && !self.warned_usbmuxd {
            self.warned_usbmuxd = true;
            let (devices, itunes, close) = (
                t(self.lang, Key::PopupDevices).to_string(),
                t(self.lang, Key::PopupItunes).to_string(),
                t(self.lang, Key::PopupClose).to_string(),
            );
            let pick = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Warning)
                .set_title(t(self.lang, Key::TitleAppleMissing))
                .set_description(t(self.lang, Key::BodyAppleMissing))
                .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
                    devices.clone(),
                    itunes.clone(),
                    close,
                ))
                .show();
            if let rfd::MessageDialogResult::Custom(s) = pick {
                let url = if s == devices {
                    DEVICES_URL
                } else if s == itunes {
                    ITUNES_URL
                } else {
                    return;
                };
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    }
}
