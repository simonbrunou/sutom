use crate::{ATTEMPTS, Game, Status};
use std::collections::BTreeMap;

/// The order is also the priority of a letter's keyboard feedback.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Mark {
    Absent,
    Misplaced,
    Correct,
}

pub struct Tile {
    pub letter: char,
    pub mark: Mark,
}

pub struct Feedback {
    pub rows: Vec<Vec<Tile>>,
    pub keys: BTreeMap<char, Mark>,
    pub hints: Vec<Option<char>>,
}

impl Feedback {
    pub fn emoji_rows(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| match tile.mark {
                        Mark::Correct => '🟦',
                        Mark::Misplaced => '🟡',
                        Mark::Absent => '⬛',
                    })
                    .collect()
            })
            .collect()
    }
}

impl Game {
    pub fn feedback(&self) -> Feedback {
        let mut keys = BTreeMap::new();
        let mut hints = vec![None; self.solution().len()];
        let mut rows = Vec::new();
        for guess in self.guesses() {
            let row = score(guess, self.solution());
            for (i, tile) in row.iter().enumerate() {
                let key = keys.entry(tile.letter).or_insert(tile.mark);
                *key = tile.mark.max(*key);
                if tile.mark == Mark::Correct {
                    hints[i] = Some(tile.letter);
                }
            }
            rows.push(row);
        }
        Feedback { rows, keys, hints }
    }

    pub fn share_text(&self, french_date: &str) -> Option<String> {
        let result = match self.status() {
            Status::Playing => return None,
            Status::Won => self.guesses().len().to_string(),
            Status::Lost => "X".to_owned(),
        };
        let grid = self.feedback().emoji_rows().join("\n");
        Some(format!(
            "SUTOM - {french_date}\n{result}/{ATTEMPTS}\n\n{grid}"
        ))
    }
}

fn score(guess: &str, solution: &str) -> Vec<Tile> {
    let mut left = [0u8; 26];
    let mut row = Vec::with_capacity(solution.len());
    for (letter, expected) in guess.bytes().zip(solution.bytes()) {
        let mark = if letter == expected {
            Mark::Correct
        } else {
            left[(expected - b'A') as usize] += 1;
            Mark::Absent
        };
        row.push(Tile {
            letter: char::from(letter),
            mark,
        });
    }
    // Only unmatched answer letters are available for the yellow tiles.
    for tile in &mut row {
        let count = &mut left[(tile.letter as u8 - b'A') as usize];
        if tile.mark != Mark::Correct && *count > 0 {
            *count -= 1;
            tile.mark = Mark::Misplaced;
        }
    }
    row
}
