#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Read;
use std::path::PathBuf;

use cpui::{App, Options, Ui};

#[derive(serde::Deserialize)]
struct Record {
    task_id: String,
    #[serde(alias = "arm")]
    mode: String,
    k: u32,
    run_id: String,
    chosen_is_base: bool,
    n_passed: Option<u64>,
    n_criteria: Option<u64>,
    #[serde(default)]
    error: String,
}

impl Record {
    fn score(&self) -> Option<f64> {
        match (self.n_passed, self.n_criteria) {
            (Some(p), Some(n)) if n > 0 && p <= n => Some(p as f64 / n as f64),
            _ => None,
        }
    }
}

fn parse(data: &[u8]) -> Result<Vec<Record>, String> {
    serde_json::from_slice(data).map_err(|e| format!("Invalid judged.json: {e}"))
}

fn read_report(path: &std::path::Path) -> Result<Vec<Record>, String> {
    const LIMIT: u64 = 32 * 1024 * 1024;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > LIMIT {
        return Err("Report exceeds 32 MiB".into());
    }
    parse(&data)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    path: Option<PathBuf>,
    records: Vec<Record>,
    visible: Vec<usize>,
    cursor: usize,
    ungraded: bool,
    status: String,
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

    fn filter(&mut self, ungraded: bool) {
        self.ungraded = ungraded;
        self.cursor = 0;
        self.visible = (0..self.records.len())
            .filter(|&i| !ungraded || self.records[i].score().is_none())
            .collect();
    }

    fn open(&mut self, path: PathBuf) {
        self.status = match read_report(&path) {
            Ok(rows) => {
                self.records = rows;
                String::new()
            }
            Err(message) => {
                self.records.clear();
                message
            }
        };
        self.page = Page::Runs;
        self.path = Some(path);
        self.filter(false);
    }

    fn details(&mut self, ui: &mut Ui<'_>) {
        if self.visible.is_empty() {
            ui.text("No matching records.");
            return;
        }
        let count = self.visible.len();
        ui.row().gap(12).children(|ui| {
            if ui.button("Previous").clicked() {
                self.cursor = self.cursor.saturating_sub(1);
            }
            ui.text(format_args!("{} / {count}", self.cursor + 1));
            if ui.button("Next").clicked() {
                self.cursor = (self.cursor + 1).min(count - 1);
            }
        });
        let row = &self.records[self.visible[self.cursor]];
        ui.heading(row.task_id.as_str());
        ui.text(format_args!("{}   /   k = {}", row.mode, row.k));
        ui.text(format_args!("Run   {}", row.run_id));
        let origin = if row.chosen_is_base {
            "Base"
        } else {
            "Refined"
        };
        ui.text(format_args!("Selection   {origin}"));
        if let Some(score) = row.score() {
            let passed = row.n_passed.unwrap_or_default();
            let total = row.n_criteria.unwrap_or_default();
            let percent = score * 100.0;
            ui.text(format_args!("{passed}/{total}   {percent:.1}%"));
        } else {
            ui.heading("Ungraded");
            ui.text(row.error.as_str());
        }
    }
}

impl App for HarnessStudio {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().w_fill().p(24).gap(14).children(|ui| {
            ui.heading("Harness Studio");
            ui.text("EVALUATION RESULTS   /   OFFLINE   /   READ ONLY")
                .muted();
            self.navigation(ui);
            ui.row().gap(8).children(|ui| {
                if ui.button("Open judged.json").primary().clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("Harness results", &["json"])
                        .pick_file()
                {
                    self.open(path);
                }
                if let Some(path) = self.path.clone()
                    && ui.button("Reload").clicked()
                {
                    self.open(path);
                }
            });
            if self.page == Page::Settings {
                ui.heading("Portable mode");
                ui.text("Reports are read in memory. No preferences or file history are saved.");
                ui.text("No execution backend is connected.");
                return;
            }
            if self.page == Page::Harness {
                ui.heading("Harness selections");
                let base = self.records.iter().filter(|r| r.chosen_is_base).count();
                let refined = self.records.len() - base;
                ui.text(format_args!("Base   {base}   /   Refined   {refined}"));
                ui.text("Open Runs to inspect each selection.").muted();
                return;
            }
            let Some(path) = &self.path else {
                ui.heading("Inspect a local evaluation");
                ui.text("Choose judged.json from a Harness² run or drop it onto the executable.");
                ui.text("No execution backend is connected.").muted();
                return;
            };
            ui.text(format_args!("{}", path.display())).muted();
            if !self.status.is_empty() {
                ui.text(self.status.as_str());
                return;
            }
            let total = self.records.len();
            let graded = self.records.iter().filter(|r| r.score().is_some()).count();
            let missing = total - graded;
            let summary = format!("{total} records / {graded} graded / {missing} ungraded");
            ui.heading(summary.as_str());
            if self.page == Page::Overview {
                return;
            }
            ui.row().gap(8).children(|ui| {
                if ui.button("All records").clicked() {
                    self.filter(false);
                }
                if ui.button("Ungraded only").clicked() {
                    self.filter(true);
                }
            });
            if self.ungraded {
                ui.text("Showing ungraded records only").muted();
            }
            self.details(ui);
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    let mut studio = HarnessStudio::default();
    if let Some(path) = std::env::args_os().nth(1) {
        studio.open(path.into());
    }
    let options = Options::new("Harness Studio")
        .size(1180, 760)
        .min_size(900, 620);
    cpui::run(options, studio)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn distinguishes_zero_from_missing_and_accepts_legacy_arm() {
        let data = br#"[
            {"task_id":"a","arm":"p","k":1,"run_id":"0","chosen_is_base":true,
             "n_passed":0,"n_criteria":3},
            {"task_id":"b","mode":"s","k":2,"run_id":"1","chosen_is_base":false,
             "n_passed":null,"n_criteria":null,"error":"timeout"}
        ]"#;
        let mut app = HarnessStudio {
            records: parse(data).unwrap(),
            ..Default::default()
        };
        assert_eq!(app.records[0].score(), Some(0.0));
        app.filter(true);
        assert_eq!(app.visible, [1]);
        app.filter(false);
        assert_eq!(app.visible, [0, 1]);
    }

    #[test]
    fn rejects_incompatible_input() {
        assert!(parse(b"[{}]").is_err());
        assert!(parse(b"{}").is_err());
        assert!(parse(b"[]").unwrap().is_empty());
    }
}
