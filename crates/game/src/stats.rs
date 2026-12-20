use crate::{ATTEMPTS, FinishRecovery, Game, Status};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

/// Pending games contribute to the displayed totals. Saved boards can also
/// include later, uncounted games when the clock has moved back.
#[derive(Default)]
pub struct StatsHistory {
    saved: Stats,
    pending: BTreeMap<i32, Game>,
    unrecorded: BTreeMap<i32, Game>,
    totals: Stats,
}

impl StatsHistory {
    pub fn totals(&self) -> &Stats {
        &self.totals
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Keep displaced finishes with the active board until their statistics
    /// reach storage. Provisional results in this tab stay in memory.
    pub fn save_game(&self, active: &Game) -> String {
        active.save_with_results(self.unrecorded.values().filter(|g| g.day() != active.day()))
    }

    pub fn restore_game(&self, day: i32, raw: Option<&str>) -> Option<Game> {
        if let Some(result) = self.unrecorded.get(&day) {
            return Some(result.clone());
        }
        let raw = raw?;
        // Another tab can record the statistics while the rows are still
        // stored alongside a different draft. A dated finish beats a draft.
        match Game::restore(day, raw) {
            Some(game) if game.status() != Status::Playing => Some(game),
            draft => Game::displaced_results(raw)
                .find(|g| g.day() == day)
                .or(draft),
        }
    }

    pub fn finish_recovery(&self, game: &Game, raw: Option<&str>) -> FinishRecovery {
        match self.restore_game(game.day(), raw) {
            Some(saved) if saved == *game => FinishRecovery::Confirmed,
            Some(saved) if saved.status() != Status::Playing => FinishRecovery::Adopt(saved),
            Some(_) => FinishRecovery::Save,
            None => game.finish_recovery(raw),
        }
    }

    /// Return the dated form of a recognized legacy result so repeated
    /// reads in this tab agree without having to rewrite another tab's save.
    pub fn recover_game(&mut self, raw: &str, today: i32) -> Option<String> {
        for game in Game::displaced_results(raw) {
            if self.saved.can_record(&game) {
                self.unrecorded.entry(game.day()).or_insert(game);
            }
        }
        let mut dated = None;
        if let Some((game, undated)) = Game::recovered_completion(raw, today, self.pending.values())
        {
            if undated {
                dated = Some(self.save_game(&game));
            }
            if self.saved.can_record(&game) {
                self.unrecorded.insert(game.day(), game);
            }
        }
        // Today's board is recorded by the caller after restore. A later
        // pending finish can make an earlier board due before the clock does.
        self.include_through(today.checked_sub(1));
        dated
    }

    fn include_through(&mut self, day: Option<i32>) {
        let last_pending = self.pending.last_key_value().map(|(&key, _)| key);
        if let Some(through) = day.max(last_pending) {
            for (&day, board) in self.unrecorded.range(..=through) {
                self.pending.insert(day, board.clone());
            }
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
        self.unrecorded
            .retain(|_, game| self.saved.can_record(game));
        self.pending.retain(|_, game| self.totals.record(game));
    }

    /// Return whether this finish is new. Even a draft can make a displaced
    /// result due, so check `has_pending` after changing the puzzle.
    pub fn record(&mut self, game: &Game) -> bool {
        let new = self.saved.can_record(game) && !self.pending.contains_key(&game.day());
        if new {
            self.pending.insert(game.day(), game.clone());
        }
        self.include_through(Some(game.day()));
        new
    }

    pub fn mark_saved(&mut self) {
        self.saved.clone_from(&self.totals);
        self.replay();
    }
}
