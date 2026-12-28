#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{App, Options, Ui};

#[derive(Default)]
struct HarnessStudio {
    refresh_count: u32,
    connection_status: String,
}

impl App for HarnessStudio {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(16).children(|ui| {
            ui.heading("Harness Studio");
            ui.heading("Native control center for Harness²");

            if self.connection_status.is_empty() {
                self.connection_status = "Engine connection: not configured".to_owned();
            }

            ui.heading(self.connection_status.as_str());

            if ui.button("Refresh status").clicked() {
                self.refresh_count += 1;
            }

            ui.heading(format_args!("Refresh requests: {}", self.refresh_count));
            ui.heading("First milestone: desktop shell and automated Windows builds");
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), HarnessStudio::default())
}
