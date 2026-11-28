//! Background work for the window: reading settings, applying, and undoing. The window never
//! waits on any of it, so it keeps responding and redrawing. Results come back over a channel
//! as plain data, and the window turns them into text in the chosen language.

use crate::catalog::{self, Tweak};
use crate::engine;
use crate::journal::{Journal, Kind};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

pub enum Event {
    Applied(&'static str),
    Failed { id: &'static str, error: String },
    Reverted(&'static str),
    NotRestorable(String),
    Error(String),
    Done,
    Readings(Vec<Reading>),
}

/// The state of one tweak as read on the background thread.
pub struct Reading {
    pub id: &'static str,
    pub applied: Result<bool, String>,
}

/// Sends events to the window and asks egui to draw a frame for each one.
struct Reporter {
    events: Sender<Event>,
    ctx: egui::Context,
}

impl Reporter {
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
        self.ctx.request_repaint();
    }
}

pub fn read_states(tweaks: Vec<&'static Tweak>, events: Sender<Event>, ctx: egui::Context) {
    let report = Reporter { events, ctx };
    thread::spawn(move || {
        let results = engine::read_states(&tweaks);
        let readings = tweaks
            .iter()
            .zip(results)
            .map(|(tweak, result)| Reading {
                id: tweak.id,
                applied: result.map_err(|err| format!("{err:#}")),
            })
            .collect();
        report.send(Event::Readings(readings));
    });
}

pub fn apply(
    ids: Vec<&'static str>,
    journal_path: PathBuf,
    events: Sender<Event>,
    ctx: egui::Context,
) {
    let report = Reporter { events, ctx };
    thread::spawn(move || {
        let mut journal = match Journal::load(&journal_path) {
            Ok(journal) => journal,
            Err(err) => {
                report.send(Event::Error(format!("{err:#}")));
                report.send(Event::Done);
                return;
            }
        };
        for id in ids {
            let Some(tweak) = catalog::find(id) else {
                continue;
            };
            match engine::apply_one(tweak) {
                Ok(entry) => {
                    journal.entries.push(entry);
                    // Save after each change, so an interrupted run can still be undone.
                    if let Err(err) = journal.save(&journal_path) {
                        report.send(Event::Error(format!("{err:#}")));
                    }
                    report.send(Event::Applied(id));
                }
                Err(err) => report.send(Event::Failed {
                    id,
                    error: format!("{err:#}"),
                }),
            }
        }
        report.send(Event::Done);
    });
}

pub fn undo(journal_path: PathBuf, events: Sender<Event>, ctx: egui::Context) {
    let report = Reporter { events, ctx };
    thread::spawn(move || {
        let mut journal = match Journal::load(&journal_path) {
            Ok(journal) => journal,
            Err(err) => {
                report.send(Event::Error(format!("{err:#}")));
                report.send(Event::Done);
                return;
            }
        };
        while let Some(entry) = journal.entries.pop() {
            let id = tweak_id(&entry.id);
            match &entry.kind {
                Kind::Removed { package } => report.send(Event::NotRestorable(package.clone())),
                Kind::Dword { .. } => match engine::revert_one(&entry) {
                    Ok(_) => report.send(Event::Reverted(id)),
                    Err(err) => report.send(Event::Failed {
                        id,
                        error: format!("{err:#}"),
                    }),
                },
            }
            if let Err(err) = journal.save(&journal_path) {
                report.send(Event::Error(format!("{err:#}")));
            }
        }
        report.send(Event::Done);
    });
}

/// Journal entries store ids as text. Map them back to the catalog's static id when there's
/// a match, so events can carry `&'static str`. Unknown ids come back as-is, leaked once.
fn tweak_id(id: &str) -> &'static str {
    match catalog::find(id) {
        Some(tweak) => tweak.id,
        None => Box::leak(id.to_string().into_boxed_str()),
    }
}
