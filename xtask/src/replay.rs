use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};
use std::fs;
use sutom_game::{Dictionary, Game};

pub fn run(args: &[String]) -> Result<()> {
    let day = args
        .first()
        .context("usage: cargo xtask replay DAY [WORD ...]")?
        .parse::<i32>()
        .context("DAY must be a puzzle number, for example 0")?;
    let list = Dictionary::parse(&fs::read_to_string("data/valid-guesses.txt")?)
        .context("empty guess list")?;
    let mut game = Game::new(day);
    for input in &args[1..] {
        let word = input.to_ascii_uppercase();
        ensure!(
            word.len() == game.solution().len()
                && word.starts_with(&game.solution()[..1])
                && word.bytes().all(|b| b.is_ascii_uppercase()),
            "{input}: expected {} letters starting with {}",
            game.solution().len(),
            &game.solution()[..1]
        );
        for letter in word.chars().skip(1) {
            game.type_letter(letter);
        }
        game.submit(&list)
            .map_err(|why| anyhow!("{input}: {why:?}"))?;
    }
    let feedback = game.feedback();
    let state: Value = serde_json::from_str(&game.save())?;
    let hints: String = feedback
        .hints
        .iter()
        .map(|hint| hint.unwrap_or('.'))
        .collect();
    let result = json!({"day":day,"state":state,"rows":feedback.emoji_rows(),"hints":hints});
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
