use sutom_game::{Dictionary, Game, Reject, Status};

fn type_word(game: &mut Game, word: &str) {
    for letter in word.chars().skip(1) {
        game.type_letter(letter);
    }
}

fn words() -> Dictionary {
    Dictionary::parse("SALEP\nSALLE\nSABLE\nSALSA\n").unwrap()
}

#[test]
fn the_initial_is_locked_and_invalid_attempts_preserve_the_draft() {
    let mut game = Game::new(0);
    game.erase();
    assert_eq!(game.draft(), "S");
    assert_eq!(game.submit(&words()), Err(Reject::Incomplete));
    type_word(&mut game, "sa.ép");
    assert_eq!(game.draft(), "SA.P");
    game.type_letter('e');
    game.type_letter('X');
    assert_eq!(game.submit(&words()), Err(Reject::Unknown));
    assert_eq!(game.draft(), "SA.PE");
    assert!(game.guesses().is_empty());
    for _ in 0..3 {
        game.erase();
    }
    for letter in "ble".chars() {
        game.type_letter(letter);
    }
    assert_eq!(game.submit(&words()), Ok(Status::Playing));
    assert_eq!(game.guesses(), ["SABLE"]);
    assert_eq!(game.draft(), "S");
}

#[test]
fn winning_on_the_sixth_try_beats_losing_and_both_results_lock_input() {
    for (last, status) in [("SALLE", Status::Won), ("SALEP", Status::Lost)] {
        let mut game = Game::new(0);
        let list = words();
        for _ in 0..5 {
            type_word(&mut game, "SALEP");
            assert_eq!(game.submit(&list), Ok(Status::Playing));
        }
        type_word(&mut game, last);
        assert_eq!(game.submit(&list), Ok(status));
        game.type_letter('S');
        game.erase();
        assert_eq!(game.submit(&list), Err(Reject::Finished));
        assert_eq!(game.guesses().len(), 6);
        assert_eq!(game.draft(), "");
        assert_eq!(game.status(), status);
    }
}

#[test]
fn duplicate_letters_spend_exact_matches_first_and_keep_the_best_key() {
    use sutom_game::Mark::{Absent, Correct, Misplaced};
    let mut game = Game::new(0);
    let list = Dictionary::parse("SEELS\nSELLE\nSALSA\nSALLE").unwrap();
    for (word, expected) in [
        ("SEELS", [Correct, Misplaced, Absent, Correct, Absent]),
        ("SELLE", [Correct, Absent, Correct, Correct, Correct]),
        ("SALSA", [Correct, Correct, Correct, Absent, Absent]),
    ] {
        type_word(&mut game, word);
        game.submit(&list).unwrap();
        let feedback = game.feedback();
        assert_eq!(
            feedback
                .rows
                .last()
                .unwrap()
                .iter()
                .map(|t| t.mark)
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(feedback.keys[&'S'], Correct);
        assert_eq!(
            feedback.keys[&'E'],
            if word == "SEELS" { Misplaced } else { Correct }
        );
    }
    assert_eq!(
        game.feedback().hints,
        [Some('S'), Some('A'), Some('L'), Some('L'), Some('E')]
    );
}

#[test]
fn sharing_a_finished_game_uses_exact_french_text_without_spoilers() {
    let mut game = Game::new(0);
    let date = "1 janvier 2024";
    assert!(game.share_text(date).is_none());
    type_word(&mut game, "SALEP");
    game.submit(&words()).unwrap();
    type_word(&mut game, "SALLE");
    game.submit(&words()).unwrap();
    assert_eq!(
        game.share_text(date).unwrap(),
        "SUTOM - 1 janvier 2024\n2/6\n\n🟦🟦🟦🟡⬛\n🟦🟦🟦🟦🟦"
    );
}
