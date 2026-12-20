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

#[derive(Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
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

    /// Another tab may have recorded a result. A failed write can also leave
    /// the in-memory statistics ahead of the saved copy.
    pub fn adopt_newer(&mut self, saved: Self) {
        if saved.last_day_index > self.last_day_index {
            *self = saved;
        }
    }

    /// Returns true only if the caller needs to persist a new result.
    pub fn record(&mut self, game: &Game) -> bool {
        let day = game.day();
        if game.status() == Status::Playing || self.last_day_index.is_some_and(|last| day <= last) {
            return false;
        }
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
