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
use sutom_game::{
    Change, FinishRecovery, Game, GuessList, Key, Reject, Session, StatsHistory, Status,
};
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
        app.update_stats(true);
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

struct ShareRequest {
    generation: u64,
    text: String,
}

#[derive(PartialEq, Eq)]
enum BoardSync {
    Unchanged,
    Replaced,
    Unavailable,
}

struct App {
    session: Session,
    // The clock can leave an index and return to it during a native share.
    puzzle_generation: u64,
    stats: StatsHistory,
    boards: storage::Boards,
    // Recheck the board before committing an unverified local result.
    provisional: bool,
    board: Board,
    timers: Timers,
    dialog: Dialog,
}

impl App {
    fn new() -> Self {
        let day = Clock::now().day;
        let mut boards = storage::Boards::default();
        let state = boards.read();
        let mut stats = StatsHistory::default();
        if let Ok(Some(raw)) = &state {
            stats.recover_game(raw, day);
        }
        let game = boards.load_or_start(day, state);
        Self {
            board: Board::new(game.solution().len()),
            session: Session::new(game, false),
            puzzle_generation: 0,
            stats,
            boards,
            provisional: false,
            timers: Timers::default(),
            dialog: Dialog::default(),
        }
    }

    fn open_stats(&mut self) {
        self.timers.auto_stats = None;
        self.timers.reveal = None;
        self.finish_reveal();
        self.refresh_stats();
        dialog::paint_stats(self.session.game(), self.stats.totals());
        self.dialog.open(Panel::Stats);
    }

    fn refresh_stats(&mut self) -> bool {
        let Ok(saved) = storage::stats() else {
            return false;
        };
        if let Some(saved) = saved {
            self.stats.reconcile(saved);
        }
        true
    }

    fn update_stats(&mut self, can_save_stats: bool) {
        // A failed read can hide an existing history even if writes work.
        let stats_readable = self.refresh_stats();
        self.stats.record(self.session.game());
        if can_save_stats
            && stats_readable
            && self.stats.has_pending()
            && storage::write(storage::STATS, &self.stats.totals().save())
        {
            self.stats.mark_saved();
        }
    }

    fn tick(&mut self) {
        let now = self.update_clock();
        let refresh = self.dialog.is_open() || self.provisional || self.stats.has_pending();
        self.sync_day(now.day, refresh);
    }

    fn update_clock(&self) -> Clock {
        let now = Clock::now();
        text(&by_id("date"), &now.label);
        text(&by_id("next"), &now.countdown);
        text(&by_id("countdown"), &now.countdown);
        now
    }

    fn prepare_share(&mut self) -> Option<ShareRequest> {
        let generation = self.puzzle_generation;
        let now = self.update_clock();
        self.sync_day(now.day, true);
        if generation != self.puzzle_generation {
            return None;
        }
        let text = self.session.game().share_text(&now.share_date)?;
        Some(ShareRequest { generation, text })
    }

    fn refresh_and_check_puzzle(&mut self, generation: u64) -> bool {
        self.tick();
        generation == self.puzzle_generation
    }

    fn apply_game_change(&mut self, readable: bool) {
        self.puzzle_generation += 1;
        self.provisional = false;
        self.timers = Timers::default();
        outcome::clear_confetti();
        Self::clear_toast();
        self.update_stats(readable);
        self.board = Board::new(self.session.game().solution().len());
        self.board.paint(&self.session);
        self.dialog
            .refresh(self.session.game(), self.stats.totals());
    }

    // A storage event can arrive after a key or dictionary response. Only
    // allow that action to save if it could read the previous value.
    fn sync_game(&mut self) -> bool {
        let now = self.update_clock();
        self.sync_day(now.day, true)
    }

    fn sync_day(&mut self, day: i32, refresh: bool) -> bool {
        let rollover = self.session.game().day() != day;
        if !rollover && !refresh {
            return false;
        }
        let state = self.boards.read();
        let readable = state.is_ok();
        let previous = self.stats.totals().clone();
        if let Ok(Some(raw)) = &state {
            self.stats.recover_game(raw, day);
        }
        if rollover {
            self.session
                .replace_game(self.boards.load_or_start(day, state));
            self.apply_game_change(readable);
            return readable;
        }
        let board = match state {
            Ok(raw) => self.sync_board(raw.as_deref()),
            Err(_) => BoardSync::Unavailable,
        };
        if board == BoardSync::Replaced {
            self.apply_game_change(true);
            return true;
        }
        if self.dialog.is_open() || self.stats.has_pending() {
            self.update_stats(board != BoardSync::Unavailable);
            if self.stats.totals() != &previous {
                self.dialog
                    .refresh(self.session.game(), self.stats.totals());
            }
        }
        readable
    }

    // Only a different board invalidates a share already in progress.
    fn sync_board(&mut self, raw: Option<&str>) -> BoardSync {
        let current = self.session.game();
        if !self.provisional {
            let adopted = raw
                .and_then(|s| Game::restore(current.day(), s))
                .is_some_and(|game| self.session.adopt_completed(game));
            return if adopted {
                self.boards.normalize(self.session.game(), raw);
                BoardSync::Replaced
            } else {
                BoardSync::Unchanged
            };
        }
        match current.finish_recovery(raw) {
            FinishRecovery::Adopt(result) => {
                self.boards.normalize(&result, raw);
                self.session.replace_game(result);
                return BoardSync::Replaced;
            }
            // A different puzzle owns the board slot. Keep retrying this
            // board even after we have saved the totals.
            FinishRecovery::OtherPuzzle => return BoardSync::Unchanged,
            FinishRecovery::Save if !storage::write(storage::STATE, &current.save()) => {
                return BoardSync::Unavailable;
            }
            FinishRecovery::Confirmed => self.boards.normalize(current, raw),
            FinishRecovery::Save => {}
        }
        self.provisional = false;
        BoardSync::Unchanged
    }

    fn press(&mut self, key: Key) {
        let game_readable = self.sync_game();
        let change = self.session.press(key);
        if change != Change::Ignored {
            self.timers.reveal = None;
        }
        if matches!(change, Change::Draft { .. }) {
            platform::vibrate(if key == Key::Erase { &[8] } else { &[5] });
        }
        self.apply(change, game_readable);
    }

    fn loaded(&mut self, words: Option<GuessList>) {
        let game_readable = self.sync_game();
        let change = self.session.loaded(words);
        self.apply(change, game_readable);
    }

    fn apply(&mut self, change: Change, game_readable: bool) {
        let saved = game_readable
            && matches!(
                change,
                Change::Draft { changed: true } | Change::Submitted { .. }
            )
            && storage::write(storage::STATE, &self.session.game().save());
        match change {
            Change::Ignored | Change::Rejected(Reject::Finished) => return,
            Change::Draft { .. } | Change::Waiting => {}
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
                self.provisional = !saved && self.session.game().status() != Status::Playing;
                self.update_stats(saved);
                self.dialog
                    .refresh(self.session.game(), self.stats.totals());
                if reveal_ms > 0 {
                    self.timers.reveal = Some(self.puzzle_timer(reveal_ms, App::finish_reveal));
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
