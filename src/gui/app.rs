//! The window itself: a list of tweaks grouped by category, a header with the actions and the
//! language picker, a footer with the log, a confirm dialog before anything changes, and an
//! About window.
//!
//! Nothing slow runs on this thread. Reading settings, applying, and undoing happen in
//! `worker`, and the window only redraws with the results.

use super::worker::{self, Event, Reading};
use crate::catalog::{self, Action, Category, Level, Tweak};
use crate::export::reg;
use crate::i18n::{self, Translator};
use crate::journal;
use crate::settings::{self, Settings};
use eframe::egui::{self, Align2, Color32, RichText};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const LOG_LIMIT: usize = 300;
const GREEN: Color32 = Color32::from_rgb(166, 227, 161);
const AMBER: Color32 = Color32::from_rgb(249, 226, 175);
const GREY: Color32 = Color32::from_rgb(127, 132, 156);
const PROJECT_URL: &str = env!("CARGO_PKG_REPOSITORY");
const STAR_URL: &str = "https://github.com/bloforge/debloatx?utm_source=theactualapp";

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
    settings_path: PathBuf,
    settings: Settings,
    t: Translator,
    languages: Vec<(&'static str, String)>,
    log: Vec<String>,
    /// Set while a background job runs. The buttons are disabled until it finishes.
    events: Option<Receiver<Event>>,
    confirm: Option<Confirm>,
    show_advanced: bool,
    show_about: bool,
    /// Whether the next reading keeps the ticks the person already made.
    keep_selection_on_read: bool,
    needs_first_read: bool,
}

impl DebloatxApp {
    pub fn new() -> Self {
        let settings_path = settings::default_path();
        let settings = settings::load(&settings_path);
        let code = settings
            .language
            .clone()
            .unwrap_or_else(|| i18n::system_language().to_string());
        let t = Translator::new(&code);
        let log = vec![t.ui("ready").to_string()];
        Self {
            rows: catalog::all()
                .map(|tweak| Row {
                    tweak,
                    selected: false,
                    applied: None,
                })
                .collect(),
            journal_path: journal::default_path(),
            settings_path,
            settings,
            t,
            languages: i18n::available(),
            log,
            events: None,
            confirm: None,
            show_advanced: false,
            show_about: false,
            keep_selection_on_read: false,
            needs_first_read: true,
        }
    }

    fn busy(&self) -> bool {
        self.events.is_some()
    }

    fn push_log(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > LOG_LIMIT {
            let excess = self.log.len() - LOG_LIMIT;
            self.log.drain(..excess);
        }
    }

    fn set_language(&mut self, code: &str) {
        self.t = Translator::new(code);
        self.settings.language = Some(self.t.code().to_string());
        if let Err(err) = settings::save(&self.settings_path, &self.settings) {
            let line = self
                .t
                .ui_with("error_line", &[("error", &format!("{err:#}"))]);
            self.push_log(line);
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
        let line = match first_error {
            Some(err) => self.t.ui_with("could_not_read", &[("error", &err)]),
            None => self.t.ui("settings_read").to_string(),
        };
        self.push_log(line);
    }

    fn pending_selected(&self) -> Vec<&'static str> {
        self.rows
            .iter()
            .filter(|row| row.selected && row.applied == Some(false))
            .map(|row| row.tweak.id)
            .collect()
    }

    fn start_apply(&mut self, ids: Vec<&'static str>, ctx: &egui::Context) {
        let line = self
            .t
            .ui_with("applying", &[("count", &ids.len().to_string())]);
        self.push_log(line);
        let (tx, rx) = mpsc::channel();
        worker::apply(ids, self.journal_path.clone(), tx, ctx.clone());
        self.events = Some(rx);
    }

    fn start_undo(&mut self, ctx: &egui::Context) {
        let line = self.t.ui("reverting").to_string();
        self.push_log(line);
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
            let line = match event {
                Event::Applied(id) => self.t.ui_with("applied_line", &[("id", id)]),
                Event::Failed { id, error } => self
                    .t
                    .ui_with("failed_line", &[("id", id), ("error", &error)]),
                Event::Reverted(id) => self.t.ui_with("reverted_line", &[("id", id)]),
                Event::NotRestorable(package) => {
                    self.t.ui_with("not_restorable", &[("package", &package)])
                }
                Event::Error(error) => self.t.ui_with("error_line", &[("error", &error)]),
                Event::Readings(readings) => {
                    self.events = None;
                    self.apply_readings(readings);
                    continue;
                }
                Event::Done => {
                    self.events = None;
                    let done = self.t.ui("done").to_string();
                    self.push_log(done);
                    // Read the settings again, keeping the ticks as they are.
                    self.start_read(true, ctx);
                    continue;
                }
            };
            self.push_log(line);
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
        let line = match reg::write(&path, &text) {
            Ok(()) => self.t.ui_with(
                "saved_selection",
                &[
                    ("count", &tweaks.len().to_string()),
                    ("path", &path.display().to_string()),
                ],
            ),
            Err(err) => self
                .t
                .ui_with("error_line", &[("error", &format!("{err:#}"))]),
        };
        self.push_log(line);
    }

    fn star_banner(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.t.ui("star_banner"))
                    .strong()
                    .color(AMBER),
            );
            ui.hyperlink_to(self.t.ui("star_link"), STAR_URL);
        });
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let ctx = ui.ctx().clone();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.heading("debloatx");
            ui.label(RichText::new(self.t.ui("subtitle")).color(GREY));
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!busy, egui::Button::new(self.t.ui("select_safe")))
                .clicked()
            {
                for row in &mut self.rows {
                    row.selected = default_pick(row.tweak, row.applied);
                }
            }
            if ui
                .add_enabled(!busy, egui::Button::new(self.t.ui("select_none")))
                .clicked()
            {
                for row in &mut self.rows {
                    row.selected = false;
                }
            }
            ui.checkbox(&mut self.show_advanced, self.t.ui("show_advanced"));
            ui.separator();
            if ui
                .add_enabled(!busy, egui::Button::new(self.t.ui("refresh")))
                .clicked()
            {
                self.start_read(true, &ctx);
            }
            if ui
                .add_enabled(!busy, egui::Button::new(self.t.ui("save_selection")))
                .clicked()
            {
                self.save_selection();
            }
            if ui
                .add_enabled(!busy, egui::Button::new(self.t.ui("undo_everything")))
                .clicked()
            {
                self.confirm = Some(Confirm::Undo);
            }
            ui.separator();
            if ui.button(self.t.ui("about")).clicked() {
                self.show_about = true;
            }
            ui.label(self.t.ui("language"));
            let current = self.t.code();
            let mut chosen = None;
            egui::ComboBox::from_id_salt("language")
                .selected_text(self.t.native_name())
                .show_ui(ui, |ui| {
                    for (code, name) in &self.languages {
                        if ui.selectable_label(*code == current, name).clicked() {
                            chosen = Some(*code);
                        }
                    }
                });
            if let Some(code) = chosen.filter(|code| *code != current) {
                self.set_language(code);
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let ids = self.pending_selected();
            let label = self
                .t
                .ui_with("apply_selected", &[("count", &ids.len().to_string())]);
            if ui
                .add_enabled(!busy && !ids.is_empty(), egui::Button::new(label))
                .clicked()
            {
                self.confirm = Some(Confirm::Apply(ids));
            }
            if busy {
                ui.spinner();
                ui.label(self.t.ui("working"));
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
                ui.label(
                    RichText::new(self.t.ui(category_key(category)))
                        .strong()
                        .size(15.0),
                );
                ui.separator();
                for row in &mut self.rows {
                    if row.tweak.category != category {
                        continue;
                    }
                    if !show_advanced && row.tweak.level == Level::Advanced {
                        continue;
                    }
                    tweak_row(ui, row, busy, &self.t);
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
        egui::Window::new(self.t.ui("confirm_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| match &confirm {
                Confirm::Apply(ids) => {
                    ui.label(
                        self.t
                            .ui_with("confirm_apply", &[("count", &ids.len().to_string())]),
                    );
                    ui.add_space(4.0);
                    for id in ids {
                        if let Some(tweak) = catalog::find(id) {
                            ui.label(format!("- {}", self.t.tweak(tweak.id)));
                        }
                    }
                    if ids
                        .iter()
                        .filter_map(|id| catalog::find(id))
                        .any(|tweak| tweak.needs_admin())
                    {
                        ui.add_space(4.0);
                        ui.label(RichText::new(self.t.ui("confirm_admin")).color(AMBER));
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(self.t.ui("confirm_app_removal")).color(GREY));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(self.t.ui("apply")).clicked() {
                            decision = Some(true);
                        }
                        if ui.button(self.t.ui("cancel")).clicked() {
                            decision = Some(false);
                        }
                    });
                }
                Confirm::Undo => {
                    ui.label(self.t.ui("confirm_undo"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(self.t.ui("undo")).clicked() {
                            decision = Some(true);
                        }
                        if ui.button(self.t.ui("cancel")).clicked() {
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

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let version = env!("CARGO_PKG_VERSION");
        egui::Window::new(self.t.ui("about"))
            .open(&mut self.show_about)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.heading("debloatx");
                ui.label(self.t.ui("tagline"));
                ui.add_space(6.0);
                ui.label(self.t.ui_with("about_version", &[("version", version)]));
                ui.label(self.t.ui("about_license"));
                ui.add_space(6.0);
                ui.hyperlink_to(self.t.ui("about_source"), PROJECT_URL);
                ui.hyperlink_to(
                    self.t.ui("about_help_translate"),
                    format!("{PROJECT_URL}/tree/main/locales"),
                );
                ui.add_space(8.0);
                ui.label(RichText::new(self.t.ui("about_disclaimer")).color(GREY));
                ui.label(RichText::new(self.t.ui("about_translations")).color(GREY));
            });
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
            let line = self.t.ui("reading_settings").to_string();
            self.push_log(line);
            self.start_read(false, &ctx);
        }
        self.poll_events(&ctx);
        // Look for worker messages a few times a second, even when nothing is clicked.
        ctx.request_repaint_after(Duration::from_millis(250));
        egui::Panel::top("star").show(ui, |ui| self.star_banner(ui));
        egui::Panel::top("header").show(ui, |ui| self.header(ui));
        egui::Panel::bottom("footer")
            .resizable(true)
            .default_size(170.0)
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default().show(ui, |ui| self.tweak_list(ui));
        self.confirm_dialog(&ctx);
        self.about_window(&ctx);
    }
}

fn tweak_row(ui: &mut egui::Ui, row: &mut Row, busy: bool, t: &Translator) {
    ui.horizontal(|ui| {
        let can_select = !busy && row.applied == Some(false);
        ui.add_enabled(
            can_select,
            egui::Checkbox::new(&mut row.selected, t.tweak(row.tweak.id)),
        )
        .on_hover_text(row.tweak.id);

        let (text, color) = match row.applied {
            Some(true) => (t.ui("applied"), GREEN),
            Some(false) => (t.ui("pending"), GREY),
            None if busy => (t.ui("reading"), GREY),
            None => (t.ui("unknown"), GREY),
        };
        ui.label(RichText::new(text).color(color).small());
        if row.tweak.level == Level::Advanced {
            ui.label(RichText::new(t.ui("advanced")).color(AMBER).small());
        }
        if row.tweak.needs_admin() {
            ui.label(RichText::new(t.ui("admin")).color(AMBER).small());
        }
        if matches!(row.tweak.action, Action::RemoveApp { .. }) {
            ui.label(RichText::new(t.ui("removes_app")).color(GREY).small());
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

fn category_key(category: Category) -> &'static str {
    match category {
        Category::Privacy => "category_privacy",
        Category::Ai => "category_ai",
        Category::Ui => "category_ui",
        Category::Apps => "category_apps",
    }
}
