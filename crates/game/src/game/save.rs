use super::{ATTEMPTS, Game, Status, answer};
use crate::puzzle::{answer_position, is_word};
use serde::{Deserialize, Serialize};

// Keep the localStorage format readable by the previous release during a rollback.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Save {
    solution: String,
    guesses: Vec<String>,
    current_guess: String,
    game_status: Status,
    max_attempts: usize,
}

#[derive(Debug, Eq, PartialEq)]
pub enum FinishRecovery {
    Save,
    Confirmed,
    Adopt(Game),
    OtherPuzzle,
}

impl Game {
    pub fn save(&self) -> String {
        serde_json::to_string(&Save {
            solution: self.solution().to_owned(),
            guesses: self.guesses.clone(),
            current_guess: self.draft.clone(),
            game_status: self.status(),
            max_attempts: ATTEMPTS,
        })
        .expect("a game save contains only strings and numbers")
    }

    /// Restore before the guess list arrives. Historical guesses must have a valid
    /// shape, but later changes to the guess list must not invalidate a save.
    pub fn restore(day: i32, raw: &str) -> Option<Self> {
        Self::from_save(day, serde_json::from_str(raw).ok()?)
    }

    /// Retry a local finish after storage recovers. The legacy save has a
    /// solution but no date, so we cannot tell which tab's clock is ahead.
    pub fn finish_recovery(&self, raw: Option<&str>) -> FinishRecovery {
        let Some(saved) = raw.and_then(|s| serde_json::from_str::<Save>(s).ok()) else {
            return FinishRecovery::Save;
        };
        if saved.solution != self.solution() {
            return match answer_position(&saved.solution).and_then(|i| Self::from_save(i, saved)) {
                Some(_) => FinishRecovery::OtherPuzzle,
                None => FinishRecovery::Save,
            };
        }
        match Self::from_save(self.day(), saved) {
            Some(game) if game == *self => FinishRecovery::Confirmed,
            Some(game) if game.status() != Status::Playing => FinishRecovery::Adopt(game),
            _ => FinishRecovery::Save,
        }
    }

    fn from_save(day: i32, saved: Save) -> Option<Self> {
        let solution = answer(day);
        let initial = &solution[..1];
        if saved.solution != solution
            || saved.max_attempts != ATTEMPTS
            || saved.guesses.len() > ATTEMPTS
        {
            return None;
        }
        let mut game = Self::new(day);
        for mut guess in saved.guesses {
            guess.make_ascii_uppercase();
            if game.status() != Status::Playing
                || !is_word(&guess)
                || guess.len() != solution.len()
                || !guess.starts_with(initial)
            {
                return None;
            }
            game.guesses.push(guess);
        }
        if game.status() != saved.game_status {
            return None;
        }
        let draft = saved.current_guess.to_ascii_uppercase();
        let valid = match saved.game_status {
            Status::Playing => {
                draft.len() <= solution.len()
                    && draft.starts_with(initial)
                    && draft.bytes().all(|b| b.is_ascii_uppercase() || b == b'.')
            }
            Status::Won | Status::Lost => draft.is_empty(),
        };
        game.draft = draft;
        valid.then_some(game)
    }
}
