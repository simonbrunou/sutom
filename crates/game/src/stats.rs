use crate::{ATTEMPTS, Game, Status};
use serde::{Deserialize, Serialize};

// Keep exact half points until the final division, even at u32::MAX games.
fn percent(part: u32, total: u32) -> u32 {
    if total == 0 {
        return 0;
    }
    let total = u64::from(total);
    ((100 * u64::from(part) + total / 2) / total) as u32
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    played: u32,
    won: u32,
    current_streak: u32,
    max_streak: u32,
    // The old format requires this field even when the value is null.
    #[serde(deserialize_with = "Option::deserialize")]
    last_day_index: Option<i32>,
    distribution: [u32; ATTEMPTS],
}

impl Stats {
    pub fn restore(raw: &str) -> Option<Self> {
        let saved: Self = serde_json::from_str(raw).ok()?;
        (saved.won <= saved.played).then_some(saved)
    }

    pub fn save(&self) -> String {
        serde_json::to_string(self).expect("all stats fields are numeric or null")
    }

    fn can_record(&self, game: &Game) -> bool {
        game.status() != Status::Playing && self.last_day_index.is_none_or(|last| game.day() > last)
    }

    /// Returns true only if the caller needs to persist a new result.
    pub fn record(&mut self, game: &Game) -> bool {
        if !self.can_record(game) {
            return false;
        }
        let day = game.day();
        self.played = self.played.saturating_add(1);
        if game.status() == Status::Won {
            self.won = self.won.saturating_add(1);
            let wins = &mut self.distribution[game.guesses().len() - 1];
            *wins = wins.saturating_add(1);
            self.current_streak = if self.last_day_index.is_some_and(|last| last + 1 == day) {
                self.current_streak.saturating_add(1)
            } else {
                1
            };
            self.max_streak = self.max_streak.max(self.current_streak);
        } else {
            self.current_streak = 0;
        }
        self.last_day_index = Some(day);
        true
    }

    pub fn played(&self) -> u32 {
        self.played
    }

    fn progress(&self) -> (Option<i32>, u32) {
        (self.last_day_index, self.played)
    }

    pub fn win_percent(&self) -> u32 {
        percent(self.won, self.played)
    }

    pub fn current_streak(&self) -> u32 {
        self.current_streak
    }

    pub fn max_streak(&self) -> u32 {
        self.max_streak
    }

    pub fn distribution(&self) -> &[u32; ATTEMPTS] {
        &self.distribution
    }

    /// Each attempt's wins and its percentage of the largest count.
    pub fn distribution_bars(&self) -> impl Iterator<Item = (u32, u32)> {
        let max = self.distribution.iter().copied().max().unwrap_or_default();
        self.distribution
            .iter()
            .map(move |&wins| (wins, percent(wins, max)))
    }
}

/// Only the totals are serialized. While a save is unavailable, keep each
/// result so it can be counted against the history recovered from storage.
#[derive(Default)]
pub struct StatsHistory {
    saved: Stats,
    pending: Vec<Game>,
    totals: Stats,
}

impl StatsHistory {
    pub fn totals(&self) -> &Stats {
        &self.totals
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// A board can reach storage before its statistics. Recover earlier
    /// results in day order before recording today or replacing the board.
    pub fn recover_game(&mut self, raw: &str, today: i32) {
        let Some(game) = Game::recovered_completion(raw, today, &self.pending) else {
            return;
        };
        if !self.saved.can_record(&game) {
            return;
        }
        match self.pending.binary_search_by_key(&game.day(), Game::day) {
            Ok(i) => self.pending[i] = game,
            // The clock can move back before both the board and a later pending finish.
            Err(i) if game.day() < today || i < self.pending.len() => self.pending.insert(i, game),
            Err(_) => return,
        }
        self.replay();
    }

    pub fn reconcile(&mut self, saved: Stats) {
        // Compare persisted histories before replay. Unwritten wins can
        // outnumber the saved games and conceal a loss on the same day.
        if saved.progress() < self.saved.progress() {
            return;
        }
        self.saved = saved;
        self.replay();
    }

    fn replay(&mut self) {
        self.totals.clone_from(&self.saved);
        self.pending.retain(|game| self.totals.record(game));
    }

    /// A restored game can precede pending results. Use the last saved
    /// day for deduplication and rebuild the streak in puzzle order.
    pub fn record(&mut self, game: &Game) -> bool {
        if !self.saved.can_record(game) {
            return false;
        }
        let Err(i) = self.pending.binary_search_by_key(&game.day(), Game::day) else {
            return false;
        };
        self.pending.insert(i, game.clone());
        self.replay();
        true
    }

    pub fn mark_saved(&mut self) {
        self.saved.clone_from(&self.totals);
        self.pending.clear();
    }
}
