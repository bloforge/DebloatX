//! Background work for the window: reading settings, applying, and undoing. The window
//! never waits on any of it, so it keeps responding and redrawing. Results come back over
//! a channel, and each message wakes the window.

use crate::catalog::{self, Tweak};
use crate::engine;
use crate::journal::Journal;
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;

pub enum Event {
    Log(String),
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

    fn log(&self, line: impl Into<String>) {
        self.send(Event::Log(line.into()));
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
                report.log(format!("error: {err:#}"));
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
                        report.log(format!("error: {err:#}"));
                    }
                    report.log(format!("applied {id}"));
                }
                Err(err) => {
                    report.log(format!("failed {id}: {err:#}"));
                }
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
                report.log(format!("error: {err:#}"));
                report.send(Event::Done);
                return;
            }
        };
        while let Some(entry) = journal.entries.pop() {
            match engine::revert_one(&entry) {
                Ok(Some(note)) => report.log(note),
                Ok(None) => report.log(format!("reverted {}", entry.id)),
                Err(err) => report.log(format!("failed {}: {err:#}", entry.id)),
            }
            if let Err(err) = journal.save(&journal_path) {
                report.log(format!("error: {err:#}"));
            }
        }
        report.send(Event::Done);
    });
}
