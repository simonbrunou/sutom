use crate::{GuessList, answer};
use serde::{Deserialize, Serialize};

pub const ATTEMPTS: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reject {
    Incomplete,
    Unknown,
    Finished,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Game {
    day: i32,
    guesses: Vec<String>,
    draft: String,
}

impl Game {
    pub fn new(day: i32) -> Self {
        Self {
            day,
            guesses: Vec::new(),
            draft: answer(day)[..1].to_owned(),
        }
    }

    pub fn day(&self) -> i32 {
        self.day
    }

    pub fn solution(&self) -> &'static str {
        answer(self.day)
    }

    pub fn guesses(&self) -> &[String] {
        &self.guesses
    }

    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn status(&self) -> Status {
        if self
            .guesses
            .last()
            .is_some_and(|guess| guess == self.solution())
        {
            Status::Won
        } else if self.guesses.len() == ATTEMPTS {
            Status::Lost
        } else {
            Status::Playing
        }
    }

    pub fn type_letter(&mut self, letter: char) -> bool {
        if self.status() == Status::Playing
            && self.draft.len() < self.solution().len()
            && (letter.is_ascii_alphabetic() || letter == '.')
        {
            self.draft.push(letter.to_ascii_uppercase());
            true
        } else {
            false
        }
    }

    pub fn erase(&mut self) -> bool {
        self.draft.len() > 1 && self.draft.pop().is_some()
    }

    pub fn submit(&mut self, list: &GuessList) -> Result<Status, Reject> {
        if self.status() != Status::Playing {
            return Err(Reject::Finished);
        }
        if self.draft.len() != self.solution().len() {
            return Err(Reject::Incomplete);
        }
        if !list.contains(&self.draft) {
            return Err(Reject::Unknown);
        }
        self.guesses.push(std::mem::take(&mut self.draft));
        let status = self.status();
        if status == Status::Playing {
            self.draft.push_str(&self.solution()[..1]);
        }
        Ok(status)
    }
}

mod save;
pub use save::FinishRecovery;
