//! The window itself: a list of tweaks grouped by category, a footer with the
//! apply button and a log, and a confirm dialog before anything changes.
//!
//! Nothing slow runs on this thread. Reading settings, applying, and undoing all happen in
//! `worker`, and the window only redraws with the results.

use super::worker::{self, Event, Reading};
use crate::catalog::{self, Action, Category, Level, Tweak};
use crate::export::reg;
use crate::journal;
use eframe::egui::{self, Align2, Color32, RichText};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const LOG_LIMIT: usize = 300;
const GREEN: Color32 = Color32::from_rgb(166, 227, 161);
const AMBER: Color32 = Color32::from_rgb(249, 226, 175);
const GREY: Color32 = Color32::from_rgb(127, 132, 156);

/// One tweak as the window shows it.
struct Row {
    tweak: &'static Tweak,
    selected: bool,
    /// None until the setting has been read, or when it couldn't be read.
    applied: Option<bool>,
}

#[derive(Clone)]
enum Confirm {
    Apply(Vec<&'static str>),
    Undo,
}

pub struct DebloatxApp {
    rows: Vec<Row>,
    journal_path: PathBuf,
    log: Vec<String>,
    /// Set while a background job runs. The buttons are disabled until it finishes.
    events: Option<Receiver<Event>>,
    confirm: Option<Confirm>,
    show_advanced: bool,
    /// Whether the next reading keeps the ticks the person already made.
    keep_selection_on_read: bool,
    needs_first_read: bool,
}

impl DebloatxApp {
    pub fn new() -> Self {
        Self {
            rows: catalog::all()
                .map(|tweak| Row {
                    tweak,
                    selected: false,
                    applied: None,
                })
                .collect(),
            journal_path: journal::default_path(),
            log: vec!["ready. nothing changes until you press apply and confirm.".to_string()],
            events: None,
            confirm: None,
            show_advanced: false,
            keep_selection_on_read: false,
            needs_first_read: true,
        }
    }

    fn busy(&self) -> bool {
        self.events.is_some()
    }

    fn push_log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > LOG_LIMIT {
            let excess = self.log.len() - LOG_LIMIT;
            self.log.drain(..excess);
        }
    }

    /// Starts reading every setting on the background thread. When `keep_selection` is set,
    /// the ticks the person made stay put. Otherwise the reversible safe picks are ticked.
    fn start_read(&mut self, keep_selection: bool, ctx: &egui::Context) {
        self.keep_selection_on_read = keep_selection;
        let (tx, rx) = mpsc::channel();
        let tweaks: Vec<&'static Tweak> = catalog::all().collect();
        worker::read_states(tweaks, tx, ctx.clone());
        self.events = Some(rx);
    }

    fn apply_readings(&mut self, readings: Vec<Reading>) {
        let keep = self.keep_selection_on_read;
        let mut first_error = None;
        let by_id: HashMap<&'static str, Result<bool, String>> = readings
            .into_iter()
            .map(|reading| (reading.id, reading.applied))
            .collect();
        for row in &mut self.rows {
            let applied = match by_id.get(&row.tweak.id) {
                Some(Ok(value)) => Some(*value),
                Some(Err(err)) => {
                    first_error.get_or_insert_with(|| err.clone());
                    None
                }
                None => row.applied,
            };
            let selected = if keep {
                row.selected
            } else {
                default_pick(row.tweak, applied)
            };
            row.applied = applied;
            // Applied rows can't be ticked, so they never stay selected.
            row.selected = selected && applied != Some(true);
        }
        match first_error {
            Some(err) => self.push_log(format!("could not read settings: {err}")),
            None => self.push_log("settings read"),
        }
    }

    fn pending_selected(&self) -> Vec<&'static str> {
        self.rows
            .iter()
            .filter(|row| row.selected && row.applied == Some(false))
            .map(|row| row.tweak.id)
            .collect()
    }

    fn start_apply(&mut self, ids: Vec<&'static str>, ctx: &egui::Context) {
        self.push_log(format!("applying {} tweak(s)", ids.len()));
        let (tx, rx) = mpsc::channel();
        worker::apply(ids, self.journal_path.clone(), tx, ctx.clone());
        self.events = Some(rx);
    }

    fn start_undo(&mut self, ctx: &egui::Context) {
        self.push_log("reverting the journal, newest change first");
        let (tx, rx) = mpsc::channel();
        worker::undo(self.journal_path.clone(), tx, ctx.clone());
        self.events = Some(rx);
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        let mut incoming = Vec::new();
        if let Some(rx) = &self.events {
            while let Ok(event) = rx.try_recv() {
                incoming.push(event);
            }
        }
        for event in incoming {
            match event {
                Event::Log(line) => self.push_log(line),
                Event::Readings(readings) => {
                    self.events = None;
                    self.apply_readings(readings);
                }
                Event::Done => {
                    self.events = None;
                    self.push_log("done");
                    // Read the settings again, keeping the ticks as they are.
                    self.start_read(true, ctx);
                }
            }
        }
    }

    fn save_selection(&mut self) {
        let tweaks: Vec<&Tweak> = self
            .rows
            .iter()
            .filter(|row| row.selected)
            .map(|row| row.tweak)
            .collect();
        let path = PathBuf::from("debloatx-selection.reg");
        let text = reg::preset_text(&tweaks);
        match reg::write(&path, &text) {
            Ok(()) => self.push_log(format!(
                "saved {} tweak(s) to {}",
                tweaks.len(),
                path.display()
            )),
            Err(err) => self.push_log(format!("error: {err:#}")),
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let ctx = ui.ctx().clone();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading("debloatx");
            ui.label(
                RichText::new(
                    "turn off telemetry, ads and bundled apps. every change can be undone.",
                )
                .color(GREY),
            );
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!busy, egui::Button::new("select safe"))
                .clicked()
            {
                for row in &mut self.rows {
                    row.selected = default_pick(row.tweak, row.applied);
                }
            }
            if ui
                .add_enabled(!busy, egui::Button::new("select none"))
                .clicked()
            {
                for row in &mut self.rows {
                    row.selected = false;
                }
            }
            ui.checkbox(&mut self.show_advanced, "show advanced");
            ui.separator();
            if ui
                .add_enabled(!busy, egui::Button::new("refresh"))
                .clicked()
            {
                self.start_read(true, &ctx);
            }
            if ui
                .add_enabled(!busy, egui::Button::new("save selection as .reg"))
                .clicked()
            {
                self.save_selection();
            }
            if ui
                .add_enabled(!busy, egui::Button::new("undo everything"))
                .clicked()
            {
                self.confirm = Some(Confirm::Undo);
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let ids = self.pending_selected();
            let label = format!("apply {} selected", ids.len());
            if ui
                .add_enabled(!busy && !ids.is_empty(), egui::Button::new(label))
                .clicked()
            {
                self.confirm = Some(Confirm::Apply(ids));
            }
            if busy {
                ui.spinner();
                ui.label("working...");
            }
        });
        ui.add_space(4.0);
    }

    fn tweak_list(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let show_advanced = self.show_advanced;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for category in [
                Category::Privacy,
                Category::Ai,
                Category::Ui,
                Category::Apps,
            ] {
                ui.add_space(8.0);
                ui.label(RichText::new(category_title(category)).strong().size(15.0));
                ui.separator();
                for row in &mut self.rows {
                    if row.tweak.category != category {
                        continue;
                    }
                    if !show_advanced && row.tweak.level == Level::Advanced {
                        continue;
                    }
                    tweak_row(ui, row, busy);
                }
            }
        });
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.separator();
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.log {
                    ui.monospace(line);
                }
            });
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(confirm) = self.confirm.clone() else {
            return;
        };
        let mut decision = None;
        egui::Window::new("are you sure?")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| match &confirm {
                Confirm::Apply(ids) => {
                    ui.label(format!("apply {} change(s)?", ids.len()));
                    ui.add_space(4.0);
                    for id in ids {
                        if let Some(tweak) = catalog::find(id) {
                            ui.label(format!("- {}", tweak.title));
                        }
                    }
                    if ids
                        .iter()
                        .filter_map(|id| catalog::find(id))
                        .any(|tweak| tweak.needs_admin())
                    {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("machine-wide settings need debloatx to run as administrator. those lines will fail without it.")
                                .color(AMBER),
                        );
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("app removals can't be undone here. reinstall them from the store.")
                            .color(GREY),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("apply").clicked() {
                            decision = Some(true);
                        }
                        if ui.button("cancel").clicked() {
                            decision = Some(false);
                        }
                    });
                }
                Confirm::Undo => {
                    ui.label("revert every change in the journal, newest first?");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("undo").clicked() {
                            decision = Some(true);
                        }
                        if ui.button("cancel").clicked() {
                            decision = Some(false);
                        }
                    });
                }
            });
        match decision {
            Some(true) => {
                self.confirm = None;
                match confirm {
                    Confirm::Apply(ids) => self.start_apply(ids, ctx),
                    Confirm::Undo => self.start_undo(ctx),
                }
            }
            Some(false) => self.confirm = None,
            None => {}
        }
    }
}

impl Default for DebloatxApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for DebloatxApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.needs_first_read {
            self.needs_first_read = false;
            self.push_log("reading settings...");
            self.start_read(false, &ctx);
        }
        self.poll_events(&ctx);
        // Look for worker messages a few times a second, even when nothing is clicked.
        ctx.request_repaint_after(Duration::from_millis(250));
        egui::Panel::top("header").show(ui, |ui| self.header(ui));
        egui::Panel::bottom("footer")
            .resizable(true)
            .default_size(170.0)
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default().show(ui, |ui| self.tweak_list(ui));
        self.confirm_dialog(&ctx);
    }
}

fn tweak_row(ui: &mut egui::Ui, row: &mut Row, busy: bool) {
    ui.horizontal(|ui| {
        let can_select = !busy && row.applied == Some(false);
        ui.add_enabled(
            can_select,
            egui::Checkbox::new(&mut row.selected, row.tweak.title),
        )
        .on_hover_text(row.tweak.id);

        let (text, color) = match row.applied {
            Some(true) => ("applied", GREEN),
            Some(false) => ("pending", GREY),
            None if busy => ("reading...", GREY),
            None => ("unknown", GREY),
        };
        ui.label(RichText::new(text).color(color).small());
        if row.tweak.level == Level::Advanced {
            ui.label(RichText::new("advanced").color(AMBER).small());
        }
        if row.tweak.needs_admin() {
            ui.label(RichText::new("admin").color(AMBER).small());
        }
        if matches!(row.tweak.action, Action::RemoveApp { .. }) {
            ui.label(RichText::new("removes an app").color(GREY).small());
        }
    });
}

/// What the window ticks on its own. Only reversible settings: app removals can't be
/// undone here, so they're left for the person to tick.
fn default_pick(tweak: &Tweak, applied: Option<bool>) -> bool {
    tweak.level == Level::Safe
        && applied == Some(false)
        && !matches!(tweak.action, Action::RemoveApp { .. })
}

fn category_title(category: Category) -> &'static str {
    match category {
        Category::Privacy => "privacy",
        Category::Ai => "ai",
        Category::Ui => "explorer and taskbar",
        Category::Apps => "bundled apps",
    }
}
