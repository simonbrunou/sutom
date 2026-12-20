use super::{ATTEMPTS, Game, Status, answer};
use crate::puzzle::{answer_position, is_word};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

// Keep the localStorage format readable by the previous release during a rollback.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Save {
    solution: String,
    guesses: Vec<String>,
    current_guess: String,
    game_status: Status,
    max_attempts: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    completed_day_index: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Board {
    #[serde(flatten)]
    active: Save,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unrecorded_results: Vec<Save>,
}

impl From<&Game> for Save {
    fn from(game: &Game) -> Self {
        Self {
            solution: game.solution().to_owned(),
            guesses: game.guesses.clone(),
            current_guess: game.draft.clone(),
            game_status: game.status(),
            max_attempts: ATTEMPTS,
            completed_day_index: (game.status() != Status::Playing).then_some(game.day()),
        }
    }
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
        self.save_with_results(std::iter::empty())
    }

    pub(crate) fn save_with_results<'a>(&self, results: impl Iterator<Item = &'a Game>) -> String {
        let board = Board {
            active: self.into(),
            unrecorded_results: results.map(Save::from).collect(),
        };
        serde_json::to_string(&board).expect("a game save contains only strings and numbers")
    }

    // Split the array before decoding strings or numbers. One invalid
    // UTF-16 escape or oversized number can otherwise hide every result.
    pub(crate) fn displaced_results(raw: &str) -> impl Iterator<Item = Self> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Results<'a> {
            #[serde(borrow)]
            unrecorded_results: Vec<&'a RawValue>,
        }
        serde_json::from_str::<Results>(raw)
            .into_iter()
            .flat_map(|saved| saved.unrecorded_results)
            .filter_map(|value| {
                let result: Save = serde_json::from_str(value.get()).ok()?;
                Self::from_save(result.completed_day_index?, result)
            })
    }

    /// Restore before the guess list arrives. Historical guesses must have a valid
    /// shape, but later changes to the guess list must not invalidate a save.
    pub fn restore(day: i32, raw: &str) -> Option<Self> {
        Self::from_save(day, serde_json::from_str(raw).ok()?)
    }

    /// An undated board must agree with today's restore. Only look for
    /// another matching day if today's puzzle has a different answer.
    pub(crate) fn recovered_completion<'a>(
        raw: &str,
        today: i32,
        pending: impl DoubleEndedIterator<Item = &'a Self>,
    ) -> Option<(Self, bool)> {
        let saved: Save = serde_json::from_str(raw).ok()?;
        if saved.game_status == Status::Playing {
            return None;
        }
        let day = match saved.completed_day_index {
            Some(day) => day,
            None if saved.solution == answer(today) => today,
            None => pending
                .rev()
                .find(|game| game.solution() == saved.solution)
                .map(Self::day)?,
        };
        let undated = saved.completed_day_index.is_none();
        Some((Self::from_save(day, saved)?, undated))
    }

    /// Preserve a valid board for another puzzle during automatic retries.
    pub fn finish_recovery(&self, raw: Option<&str>) -> FinishRecovery {
        let Some(saved) = raw.and_then(|s| serde_json::from_str::<Save>(s).ok()) else {
            return FinishRecovery::Save;
        };
        if saved.solution != self.solution()
            || saved
                .completed_day_index
                .is_some_and(|day| day != self.day())
        {
            let other_day = saved
                .completed_day_index
                .or_else(|| answer_position(&saved.solution));
            return match other_day.and_then(|day| Self::from_save(day, saved)) {
                Some(_) => FinishRecovery::OtherPuzzle,
                None => FinishRecovery::Save,
            };
        }
        match Self::from_save(self.day(), saved) {
            Some(game) => self.recovery_for_same_puzzle(game),
            None => FinishRecovery::Save,
        }
    }

    pub(crate) fn recovery_for_same_puzzle(&self, saved: Self) -> FinishRecovery {
        if saved == *self {
            FinishRecovery::Confirmed
        } else if saved.status() == Status::Playing {
            FinishRecovery::Save
        } else {
            FinishRecovery::Adopt(saved)
        }
    }

    fn from_save(day: i32, saved: Save) -> Option<Self> {
        let solution = answer(day);
        let initial = &solution[..1];
        if saved.solution != solution
            || saved
                .completed_day_index
                .is_some_and(|recorded| recorded != day || saved.game_status == Status::Playing)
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
