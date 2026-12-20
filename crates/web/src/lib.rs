//! Single-page browser adapter. Game transitions live in sutom-game.
mod board;
mod clock;
mod dialog;
mod dom;
mod events;
mod outcome;
mod platform;
mod storage;
mod theme;

use board::Board;
use clock::Clock;
use dialog::{Dialog, Panel};
use dom::{by_id, show, text};
use gloo_timers::callback::Timeout;
use std::cell::RefCell;
use sutom_game::{Change, Game, GuessList, Key, Reject, Session, Stats, Status};
use wasm_bindgen::prelude::*;

thread_local! {
    static APP: RefCell<App> = RefCell::new(App::new());
}

fn update<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(f)
}

#[wasm_bindgen(start)]
pub fn start() {
    update(|app| {
        app.save();
        app.tick();
        app.board.paint(&app.session);
        show("startup", false);
        show("app", true);
    });
    events::install();
    platform::fetch_words();
}

#[derive(Default)]
struct Timers {
    reveal: Option<Timeout>,
    shake: Option<Timeout>,
    toast: Option<Timeout>,
    outcome: Option<Timeout>,
    auto_stats: Option<Timeout>,
    confetti: Option<Timeout>,
}

enum Toast {
    Success,
    Info,
    Error,
}

struct App {
    session: Session,
    stats: Stats,
    board: Board,
    timers: Timers,
    dialog: Dialog,
}

impl App {
    fn new() -> Self {
        let day = Clock::now().day;
        let game = storage::read(storage::STATE)
            .and_then(|raw| Game::restore(day, &raw))
            .unwrap_or_else(|| Game::new(day));
        let stats = storage::read(storage::STATS)
            .and_then(|raw| Stats::restore(&raw))
            .unwrap_or_default();
        Self {
            board: Board::new(game.solution().len()),
            session: Session::new(game, false),
            stats,
            timers: Timers::default(),
            dialog: Dialog::default(),
        }
    }

    fn open_stats(&mut self) {
        self.timers.auto_stats = None;
        self.timers.reveal = None;
        self.finish_reveal();
        dialog::paint_stats(self.session.game(), &self.stats);
        self.dialog.open(Panel::Stats);
    }

    fn save(&mut self) {
        storage::write(storage::STATE, &self.session.game().save());
        if self.stats.record(self.session.game()) {
            storage::write(storage::STATS, &self.stats.save());
        }
    }

    fn tick(&mut self) {
        let now = Clock::now();
        text(&by_id("date"), &now.label);
        text(&by_id("next"), &now.countdown);
        text(&by_id("countdown"), &now.countdown);
        if self.session.roll_over(now.day) {
            self.timers = Timers::default();
            outcome::clear_confetti();
            self.dialog.refresh(self.session.game(), &self.stats);
            Self::clear_toast();
            self.board = Board::new(self.session.game().solution().len());
            self.save();
            self.board.paint(&self.session);
        }
    }

    fn press(&mut self, key: Key) {
        self.tick();
        let change = self.session.press(key);
        if change != Change::Ignored {
            self.timers.reveal = None;
        }
        if matches!(change, Change::Draft { .. }) {
            platform::vibrate(if key == Key::Erase { &[8] } else { &[5] });
        }
        self.apply(change);
    }

    fn loaded(&mut self, words: Option<GuessList>) {
        self.tick();
        let change = self.session.loaded(words);
        self.apply(change);
    }

    fn apply(&mut self, change: Change) {
        match change {
            Change::Ignored | Change::Rejected(Reject::Finished) => return,
            Change::Draft { changed: true } => self.save(),
            Change::Draft { changed: false } | Change::Waiting => {}
            Change::Fetch => platform::fetch_words(),
            Change::Unavailable => self.toast(
                "Dictionnaire indisponible, rechargez la page",
                Toast::Error,
                4000,
            ),
            Change::Rejected(reason) => {
                if reason == Reject::Incomplete {
                    self.toast("Pas assez de lettres", Toast::Info, 1800);
                    platform::vibrate(&[40]);
                } else {
                    self.toast("Mot non reconnu", Toast::Error, 1800);
                    platform::vibrate(&[30, 40, 30]);
                }
                self.board.shake(Some(self.session.game().guesses().len()));
                self.timers.shake = Some(Timeout::new(600, || update(|app| app.board.shake(None))));
            }
            Change::Submitted { reveal_ms } => {
                self.save();
                self.dialog.refresh(self.session.game(), &self.stats);
                if reveal_ms > 0 {
                    self.timers.reveal =
                        Some(Timeout::new(reveal_ms, || update(App::finish_reveal)));
                }
                if self.session.game().status() == Status::Playing {
                    platform::vibrate(&[15]);
                } else {
                    self.schedule_outcome(reveal_ms);
                }
            }
        }
        self.board.paint(&self.session);
    }

    fn finish_reveal(&mut self) {
        self.session.finish_reveal();
        self.board.paint(&self.session);
    }

    fn motion(&mut self, reduced: bool) {
        self.session.set_reduced_motion(reduced);
        if reduced {
            self.timers.reveal = None;
            self.board.paint(&self.session);
        }
    }

    fn toast(&mut self, message: &str, variant: Toast, ms: u32) {
        let toast = by_id("toast");
        toast.set_class_name(match variant {
            Toast::Success => "toast toast-success",
            Toast::Info => "toast toast-info",
            Toast::Error => "toast toast-error",
        });
        text(&toast, message);
        self.timers.toast = Some(Timeout::new(ms, Self::clear_toast));
    }

    fn clear_toast() {
        let toast = by_id("toast");
        toast.set_class_name("toast toast-hidden");
        text(&toast, "");
    }
}
