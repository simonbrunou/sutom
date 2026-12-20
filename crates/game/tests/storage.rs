use serde_json::{Value, json};
use sutom_game::{FinishRecovery, Game, GuessList, Stats, StatsHistory, Status};

fn saved() -> Value {
    json!({"solution":"SALLE","guesses":["SALEP"],"currentGuess":"S.","gameStatus":"playing","maxAttempts":6})
}

#[test]
fn the_legacy_format_round_trips_partial_and_completed_games() {
    let mut game = Game::restore(0, &saved().to_string()).unwrap();
    assert_eq!(game.draft(), "S.");
    assert_eq!(
        serde_json::from_str::<Value>(&game.save()).unwrap(),
        saved()
    );
    game.erase();
    for letter in "ALLE".chars() {
        game.type_letter(letter);
    }
    game.submit(&GuessList::parse("SALLE").unwrap()).unwrap();
    let won = json!({"solution":"SALLE","guesses":["SALEP","SALLE"],"currentGuess":"","gameStatus":"won","maxAttempts":6});
    assert_eq!(serde_json::from_str::<Value>(&game.save()).unwrap(), won);
    assert_eq!(
        Game::restore(0, &won.to_string()).unwrap().status(),
        Status::Won
    );
}

#[test]
fn an_old_lowercase_draft_can_be_submitted() {
    let mut state = saved();
    state["currentGuess"] = json!("salle");
    state["guesses"] = json!(["salep"]);
    let mut game = Game::restore(0, &state.to_string()).unwrap();
    assert_eq!(game.guesses(), ["SALEP"]);
    assert_eq!(
        game.submit(&GuessList::parse("SALLE").unwrap()),
        Ok(Status::Won)
    );
}

#[test]
fn stale_and_impossible_saves_are_discarded_before_rendering() {
    assert!(Game::restore(0, "{").is_none());
    assert!(Game::restore(1, &saved().to_string()).is_none());
    for (field, value) in [
        ("maxAttempts", json!(7)),
        ("currentGuess", json!("")),
        ("currentGuess", json!("SPÈC")),
        ("currentGuess", json!("SALLER")),
        ("currentGuess", json!("A")),
        ("guesses", json!(["S...E"])),
        ("guesses", json!(["SE"])),
        ("guesses", json!(["TARTE"])),
        ("guesses", json!(["SALLE", "SALEP"])),
        ("guesses", json!(["SALLE"])),
        ("guesses", json!(["SALÉE"])),
        ("guesses", json!(["S🍎"])),
        ("guesses", json!(vec!["SALEP"; 7])),
        ("gameStatus", json!("won")),
        ("gameStatus", json!("bad")),
    ] {
        let mut state = saved();
        state[field] = value;
        assert!(Game::restore(0, &state.to_string()).is_none(), "{state}");
    }
}

fn finished(day: i32, won: bool) -> Game {
    let solution = sutom_game::answer(day);
    let miss = format!("{}{}", &solution[..1], "X".repeat(solution.len() - 1));
    Game::restore(day, &json!({
        "solution":solution, "guesses":if won {vec![miss,solution.to_owned()]} else {vec![miss;6]},
        "currentGuess":"", "gameStatus":if won {"won"} else {"lost"}, "maxAttempts":6
    }).to_string()).unwrap()
}

#[test]
fn retrying_a_finish_distinguishes_other_puzzles_from_invalid_saves() {
    let local = finished(0, true);
    for game in [Game::new(1), finished(2, false), finished(-1, true)] {
        assert_eq!(
            local.finish_recovery(Some(&game.save())),
            FinishRecovery::OtherPuzzle
        );
    }
    let mut broken = serde_json::from_str::<Value>(&finished(1, true).save()).unwrap();
    broken["guesses"] = json!([]);
    for raw in [
        None,
        Some("{"),
        Some(broken.to_string().as_str()),
        Some(&Game::new(0).save()),
    ] {
        assert_eq!(local.finish_recovery(raw), FinishRecovery::Save);
    }
}

#[test]
fn a_recovered_finish_confirms_the_same_rows_and_adopts_a_different_result() {
    let local = finished(0, true);
    let lowercase = local.save().replace("SXXXX", "sxxxx");
    assert_eq!(
        local.finish_recovery(Some(&lowercase)),
        FinishRecovery::Confirmed
    );
    let loss = finished(0, false);
    assert_eq!(
        local.finish_recovery(Some(&loss.save())),
        FinishRecovery::Adopt(loss)
    );
}

#[test]
fn statistics_only_record_finished_games_newer_than_the_last_result() {
    let mut stats = Stats::default();
    assert_eq!(stats.win_percent(), 0);
    assert!(!stats.record(&Game::new(0)));
    assert!(stats.record(&finished(0, true)));
    assert!(!stats.record(&finished(0, false)));
    assert!(stats.record(&finished(1, true)));
    assert!(!stats.record(&finished(0, true)));
    assert!(stats.record(&finished(3, true)));
    assert_eq!(stats.current_streak(), 1);
    assert!(stats.record(&finished(4, false)));
    assert_eq!(stats.current_streak(), 0);
    assert!(stats.record(&finished(5, true)));
    assert_eq!(stats.win_percent(), 80);
    let expected = json!({"played":5,"won":4,"lastDayIndex":5,"maxStreak":2,"currentStreak":1,"distribution":[0,4,0,0,0,0]});
    assert_eq!(
        serde_json::from_str::<Value>(&stats.save()).unwrap(),
        expected
    );
    assert_eq!(Stats::restore(&expected.to_string()).unwrap(), stats);
}

#[test]
fn older_statistics_cannot_undo_a_result_still_in_memory() {
    let mut history = StatsHistory::default();
    assert!(history.record(&finished(1, true)));
    let saved = Stats::restore(&history.totals().save()).unwrap();
    history.mark_saved();
    assert!(history.record(&finished(2, true)));
    history.reconcile(saved);
    assert_eq!(history.totals().played(), 2);
    assert_eq!(history.totals().current_streak(), 2);
    assert!(!history.record(&finished(2, true)));
}

#[test]
fn recovery_replays_unwritten_days_once_and_respects_a_stored_loss() {
    let mut history = StatsHistory::default();
    for day in 1..=3 {
        assert!(history.record(&finished(day, true)));
    }
    let mut saved = Stats::default();
    assert!(saved.record(&finished(0, true)));
    assert!(saved.record(&finished(1, false)));
    for _ in 0..2 {
        history.reconcile(Stats::restore(&saved.save()).unwrap());
        assert_eq!(history.totals().played(), 4);
        assert_eq!(history.totals().win_percent(), 75);
        assert_eq!(history.totals().current_streak(), 2);
        assert_eq!(history.totals().max_streak(), 2);
        assert_eq!(history.totals().distribution(), &[0, 3, 0, 0, 0, 0]);
    }
    history.mark_saved();
    history.reconcile(Stats::default());
    assert_eq!(history.totals().played(), 4);
}

#[test]
fn a_saved_loss_takes_priority_even_when_the_tab_has_more_unwritten_wins() {
    let mut history = StatsHistory::default();
    assert!(history.record(&finished(0, true)));
    assert!(history.record(&finished(1, true)));
    let mut saved = Stats::default();
    assert!(saved.record(&finished(1, false)));
    history.reconcile(saved);
    assert!(history.record(&finished(2, true)));
    assert_eq!(history.totals().played(), 2);
    assert_eq!(history.totals().win_percent(), 50);
    assert_eq!(history.totals().current_streak(), 1);
    assert_eq!(history.totals().max_streak(), 1);
}

#[test]
fn a_recovered_game_corrects_its_unwritten_result_before_statistics_catch_up() {
    let mut history = StatsHistory::default();
    assert!(history.record(&finished(0, true)));
    assert!(history.record(&finished(1, true)));
    for raw in [
        "{".to_string(),
        Game::new(0).save(),
        finished(2, false).save(),
    ] {
        history.recover_game(&raw);
        assert_eq!(history.totals().current_streak(), 2);
    }
    let loss = finished(0, false).save();
    for _ in 0..2 {
        history.recover_game(&loss);
        assert_eq!(history.totals().played(), 2);
        assert_eq!(history.totals().current_streak(), 1);
        assert_eq!(history.totals().win_percent(), 50);
    }
    history.mark_saved();
    history.recover_game(&finished(0, true).save());
    assert_eq!(history.totals().win_percent(), 50);
}

#[test]
fn win_rates_round_exact_halves_up_even_for_large_saves() {
    for (won, played, expected) in [
        (29, 200, 15),
        (57, 200, 29),
        (23, 40, 58),
        (1, 8, 13),
        (29, 201, 14),
        (29, 199, 15),
        (0, 0, 0),
        (u32::MAX, u32::MAX, 100),
        (2_147_483_647, u32::MAX, 50),
    ] {
        let saved = json!({
            "played": played, "won": won, "lastDayIndex": null,
            "currentStreak": 0, "maxStreak": 0, "distribution": [won, 0, 0, 0, 0, 0]
        });
        let stats = Stats::restore(&saved.to_string()).unwrap();
        assert_eq!(stats.win_percent(), expected, "{won}/{played}");
    }
}

#[test]
fn stats_drop_corrupt_values_and_round_the_percentage() {
    let valid = json!({"played":3,"won":2,"lastDayIndex":3,"maxStreak":1,"currentStreak":0,"distribution":[0,0,1,1,0,0]});
    assert_eq!(
        Stats::restore(&valid.to_string()).unwrap().win_percent(),
        67
    );
    assert!(Stats::restore("not json").is_none());
    assert!(Stats::restore("{}").is_none());
    let mut missing = valid.clone();
    missing.as_object_mut().unwrap().remove("lastDayIndex");
    assert!(Stats::restore(&missing.to_string()).is_none());
    let empty = Stats::default();
    assert_eq!(Stats::restore(&empty.save()), Some(empty));
    for (field, value) in [
        ("won", json!(4)),
        ("played", json!(-1)),
        ("distribution", json!([0, 2])),
    ] {
        let mut bad = valid.clone();
        bad[field] = value;
        assert!(Stats::restore(&bad.to_string()).is_none());
    }
}
