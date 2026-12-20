use sha2::{Digest, Sha256};
use sutom_game::{Dictionary, Game, Mark, answer};

#[test]
fn matches_every_puzzle_and_one_scored_guess_per_day_at_66113bd() {
    // Each line is a day. The old app scored the first matching guess other
    // than the answer. Keep those inputs fixed even if the guess list changes.
    let fixture = include_str!("fixtures/66113bd.txt");
    let list = Dictionary::parse(include_str!("../../../data/valid-guesses.txt")).unwrap();
    assert_eq!(fixture.lines().count(), 2536);
    for (day, line) in fixture.lines().enumerate() {
        let [solution, guess, marks] = line.split(' ').collect::<Vec<_>>().try_into().unwrap();
        let mut game = Game::new(day as i32);
        assert_eq!(game.solution(), solution, "answer changed on day {day}");
        for ch in guess.chars().skip(1) {
            game.type_letter(ch);
        }
        assert_eq!(game.draft(), guess, "wrong first letter on day {day}");
        game.submit(&list).unwrap();
        let feedback: String = game.feedback().rows[0]
            .iter()
            .map(|t| match t.mark {
                Mark::Absent => 'a',
                Mark::Correct => 'c',
                Mark::Misplaced => 'm',
            })
            .collect();
        assert_eq!(feedback, marks, "day {day}, {guess} against {solution}");
    }
    assert_eq!(answer(2536), "SALLE");
}

#[test]
fn the_legacy_puzzle_clock_counts_elapsed_time_between_local_midnights() {
    // Paris at the start of 2024, then 29 and 30 March and 25 and 26 October 2026.
    let epoch = 1_704_063_600_000;
    for (midnight, expected, word) in [
        (1_774_738_800_000, 818, "MANCHE"),
        (1_774_821_600_000, 818, "MANCHE"),
        (1_792_879_200_000, 1027, "RADAR"),
        (1_792_969_200_000, 1029, "TRISTE"),
    ] {
        let day = sutom_game::day_index(midnight, epoch);
        assert_eq!(day, expected);
        assert_eq!(answer(day), word);
    }
    assert_eq!(sutom_game::day_index(epoch - 1, epoch), -1);
}

#[test]
fn the_guess_list_accepts_every_answer_and_keeps_non_answers() {
    let source = include_str!("../../../data/valid-guesses.txt");
    let list = sutom_game::Dictionary::parse(source).unwrap();
    assert_eq!(source.lines().count(), 85_602);
    assert_eq!(
        hex::encode(Sha256::digest(source)),
        "4453e7dc8f6486e8908e603c9eff85e1a51a32ae0d0b7daf7a0a2035dd414d27"
    );
    for day in 0..2536 {
        assert!(list.contains(answer(day)), "missing answer for day {day}");
    }
    assert!(list.contains("abacule"));
    assert!(!list.contains("XYZXYZ"));
}

#[test]
fn dictionary_filters_normalizes_and_rejects_an_empty_response() {
    let list = sutom_game::Dictionary::parse("maison\nabc\nCHAT-ON\n  Jardin \nANTICONSTITUTION\n")
        .unwrap();
    for word in ["maison", "JARDIN"] {
        assert!(list.contains(word));
    }
    for word in ["", "abc", "CHAT-ON", "M.ISON", "ANTICONSTITUTION", "🍎"] {
        assert!(!list.contains(word));
    }
    assert!(sutom_game::Dictionary::parse("<html></html>").is_none());
}
