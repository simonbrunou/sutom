use crate::{Game, GuessList, Reject, Status};
use std::collections::BTreeSet;

pub const REVEAL_STAGGER_MS: u32 = 105;
pub const REVEAL_DURATION_MS: u32 = 400;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Letter(char),
    Erase,
    Enter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Ignored,
    Draft { changed: bool },
    Waiting,
    Fetch,
    Unavailable,
    Rejected(Reject),
    Submitted { reveal_ms: u32 },
}

enum Words {
    Loading { submitted: bool },
    Ready(GuessList),
    Retry,
}

/// A session starts with one dictionary request in flight. Feed its result to
/// `loaded`, then repeat only when `press` returns `Change::Fetch`.
pub struct Session {
    game: Game,
    words: Words,
    reduced_motion: bool,
    before_reveal: Option<Game>,
    changed_keys: BTreeSet<char>,
}

impl Session {
    pub fn new(game: Game, reduced_motion: bool) -> Self {
        Self {
            game,
            reduced_motion,
            words: Words::Loading { submitted: false },
            before_reveal: None,
            changed_keys: BTreeSet::new(),
        }
    }

    /// The save and statistics use this game even while tiles turn.
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Use the previous game for hints, keyboard feedback and progress until the reveal ends.
    pub fn displayed(&self) -> &Game {
        self.before_reveal.as_ref().unwrap_or(&self.game)
    }

    pub fn roll_over(&mut self, day: i32) -> bool {
        if day == self.game.day() {
            return false;
        }
        self.replace_game(Game::new(day));
        true
    }

    /// Keep the guess list and motion preference. The pending submission
    /// and reveal belong to the game being replaced.
    pub fn replace_game(&mut self, game: Game) {
        self.game = game;
        self.before_reveal = None;
        self.changed_keys.clear();
        if let Words::Loading { submitted } = &mut self.words {
            *submitted = false;
        }
    }

    pub fn adopt_completed(&mut self, saved: Game) -> bool {
        if self.game.status() != Status::Playing
            || saved.day() != self.game.day()
            || saved.status() == Status::Playing
        {
            return false;
        }
        self.replace_game(saved);
        true
    }

    pub fn press(&mut self, key: Key) -> Change {
        if self.game.status() != Status::Playing
            || matches!(self.words, Words::Loading { submitted: true })
        {
            return Change::Ignored;
        }
        self.finish_reveal();
        let changed = match key {
            Key::Letter(ch) => self.game.type_letter(ch),
            Key::Erase => self.game.erase(),
            Key::Enter => return self.enter(),
        };
        Change::Draft { changed }
    }

    pub fn loaded(&mut self, words: Option<GuessList>) -> Change {
        let Words::Loading { submitted } = self.words else {
            return Change::Ignored;
        };
        self.words = words.map_or(Words::Retry, Words::Ready);
        if !submitted {
            Change::Ignored
        } else if matches!(self.words, Words::Retry) {
            Change::Unavailable
        } else {
            self.enter()
        }
    }

    fn enter(&mut self) -> Change {
        let len = self.game.solution().len();
        if self.game.draft().len() != len {
            return Change::Rejected(Reject::Incomplete);
        }
        let list = match &mut self.words {
            Words::Loading { submitted } => {
                *submitted = true;
                return Change::Waiting;
            }
            Words::Retry => {
                self.words = Words::Loading { submitted: true };
                return Change::Fetch;
            }
            Words::Ready(list) => list,
        };
        let before = (!self.reduced_motion).then(|| self.game.clone());
        if let Err(reason) = self.game.submit(list) {
            return Change::Rejected(reason);
        }
        self.before_reveal = before;
        self.changed_keys.clear();
        let reveal_ms = if self.reduced_motion {
            0
        } else {
            // The first letter is given. The second starts turning immediately.
            (len as u32 - 2) * REVEAL_STAGGER_MS + REVEAL_DURATION_MS
        };
        Change::Submitted { reveal_ms }
    }

    pub fn finish_reveal(&mut self) {
        if let Some(before) = self.before_reveal.take() {
            let previous = before.feedback().keys;
            for (letter, mark) in self.game.feedback().keys {
                if previous.get(&letter) != Some(&mark) {
                    self.changed_keys.insert(letter);
                }
            }
        }
    }

    pub fn key_changed(&self, letter: char) -> bool {
        self.changed_keys.contains(&letter)
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
        if reduced {
            self.before_reveal = None;
            self.changed_keys.clear();
        }
    }
}
