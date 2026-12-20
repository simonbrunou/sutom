use crate::{ATTEMPTS, Game, Status};
use serde::{Deserialize, Serialize};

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
        if self.played == 0 {
            return 0;
        }
        (f64::from(self.won) / f64::from(self.played) * 100.0).round() as u32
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
}
