#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{App, Options, Ui};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Overview,
    Runs,
    Harness,
    Settings,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Runs => "Runs",
            Self::Harness => "Harness",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Default)]
struct HarnessStudio {
    page: Page,
    refresh_count: u32,
}

impl HarnessStudio {
    fn navigation(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().gap(8).children(|ui| {
            for page in [Page::Overview, Page::Runs, Page::Harness, Page::Settings] {
                if ui.button(page.label()).clicked() {
                    self.page = page;
                }
            }
        });
    }

    fn overview(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Workspace overview");
        ui.text("A native control center for Google's Harness² research framework.")
            .muted();

        ui.row().w_fill().gap(12).children(|ui| {
            ui.column().p(16).gap(6).children(|ui| {
                ui.text("ENGINE STATUS").muted();
                ui.heading("Not connected");
                ui.text("No backend configured").muted();
            });
            ui.column().p(16).gap(6).children(|ui| {
                ui.text("ACTIVE RUNS").muted();
                ui.heading("0");
                ui.text("No runs in progress").muted();
            });
            ui.column().p(16).gap(6).children(|ui| {
                ui.text("RECENT EXPERIMENTS").muted();
                ui.heading("0");
                ui.text("No experiment data yet").muted();
            });
        });

        ui.heading("Get started");
        ui.text(
            "Connect an execution backend to inspect benchmarks, launch runs and review results.",
        )
        .muted();

        ui.row().gap(8).children(|ui| {
            if ui.button("Configure backend").primary().clicked() {
                self.page = Page::Settings;
            }
            if ui.button("View run history").clicked() {
                self.page = Page::Runs;
            }
        });

        ui.text(format_args!("UI refresh actions: {}", self.refresh_count))
            .muted();
    }

    fn runs(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Run history");
        ui.text("Runs will appear here after an execution backend is connected.")
            .muted();
        ui.text("There are no demo or fabricated run records in this view.")
            .muted();
    }

    fn harness(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Harness workspace");
        ui.text("Inspect and compare Harness components without changing the upstream engine.")
            .muted();
        ui.text(
            "The editor is not enabled until the engine adapter can read and validate real configurations.",
        )
        .muted();
    }

    fn settings(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Execution backend");
        ui.text("Status: not configured").muted();
        ui.text(
            "The desktop client is designed to connect to a separately provisioned Linux host over SSH or a compatible remote adapter.",
        )
        .muted();
        ui.text(
            "No WSL dependency is required. Native Windows engine support will be evaluated separately.",
        )
        .muted();

        if ui.button("Refresh connection status").clicked() {
            self.refresh_count += 1;
        }
    }
}

impl App for HarnessStudio {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(24).gap(18).children(|ui| {
            ui.column().gap(3).children(|ui| {
                ui.heading("Harness Studio");
                ui.text("NATIVE DESKTOP CONTROL CENTER  /  HARNESS²")
                    .muted();
            });

            self.navigation(ui);

            ui.text(format_args!(
                "{}  /  DEVELOPMENT BUILD",
                self.page.label()
            ))
            .muted();

            match self.page {
                Page::Overview => self.overview(ui),
                Page::Runs => self.runs(ui),
                Page::Harness => self.harness(ui),
                Page::Settings => self.settings(ui),
            }
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    let options = Options::new("Harness Studio")
        .size(1180, 760)
        .min_size(900, 620);
    cpui::run(options, HarnessStudio::default())
}

#[cfg(test)]
mod tests {
    use super::Page;

    #[test]
    fn navigation_pages_have_stable_labels() {
        assert_eq!(Page::Overview.label(), "Overview");
        assert_eq!(Page::Runs.label(), "Runs");
        assert_eq!(Page::Harness.label(), "Harness");
        assert_eq!(Page::Settings.label(), "Settings");
    }

    #[test]
    fn overview_is_the_default_page() {
        assert_eq!(Page::default(), Page::Overview);
    }
}
