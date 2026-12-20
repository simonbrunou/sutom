use serde_json::{Value, json};
use sutom_game::{FinishRecovery, Game, GuessList, Stats, StatsHistory, Status};

fn saved() -> Value {
    json!({"solution":"SALLE","guesses":["SALEP"],"currentGuess":"S.","gameStatus":"playing","maxAttempts":6})
}

#[test]
fn legacy_drafts_round_trip_and_completed_games_gain_a_day_index() {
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
    let mut won = json!({"solution":"SALLE","guesses":["SALEP","SALLE"],"currentGuess":"","gameStatus":"won","maxAttempts":6});
    assert_eq!(Game::restore(0, &won.to_string()), Some(game.clone()));
    won["completedDayIndex"] = json!(0);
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
    for game in [
        Game::new(1),
        finished(2, false),
        finished(-1, true),
        finished(2536, true),
    ] {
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
fn a_completed_board_cannot_win_the_next_occurrence_of_the_same_word() {
    let first = finished(0, true);
    let next = finished(2536, true);
    assert_eq!(first.solution(), next.solution());
    assert_eq!(Game::restore(0, &first.save()), Some(first.clone()));
    assert_eq!(Game::restore(2536, &next.save()), Some(next.clone()));
    assert!(Game::restore(2536, &first.save()).is_none());
    assert!(Game::restore(0, &next.save()).is_none());
}

#[test]
fn a_game_restored_after_a_clock_reversal_precedes_later_unwritten_results() {
    let mut history = StatsHistory::default();
    assert!(history.record(&finished(-1, true)));
    history.mark_saved();
    assert!(history.record(&finished(2, true)));
    assert!(history.record(&finished(0, true)));
    assert!(history.record(&finished(1, false)));
    assert!(!history.record(&finished(1, true)));
    assert!(!history.record(&finished(-2, true)));
    assert!(!history.record(&Game::new(3)));
    assert_eq!(history.totals().played(), 4);
    assert_eq!(history.totals().win_percent(), 75);
    assert_eq!(history.totals().max_streak(), 2);
    assert_eq!(history.totals().current_streak(), 1);
    history.mark_saved();
    assert!(!history.record(&finished(1, true)));
    assert!(!history.has_pending());
}

#[test]
fn a_clock_before_both_games_still_counts_the_earlier_board() {
    let mut history = StatsHistory::default();
    history.record(&finished(1, true));
    history.recover_game(&finished(2, true).save(), -1);
    assert_eq!(history.totals().played(), 1);
    let loss = finished(0, false).save();
    for today in [-1, 0, 1] {
        history.recover_game(&loss, today);
        assert_eq!(history.totals().played(), 2);
        assert_eq!(history.totals().win_percent(), 50);
        assert_eq!(history.totals().current_streak(), 1);
    }
}

#[test]
fn reaching_a_later_day_counts_displaced_boards_in_order_even_without_a_new_save() {
    let mut history = StatsHistory::default();
    for day in [3, 1, 2, 1] {
        history.recover_game(&finished(day, day != 2).save(), 0);
    }
    assert!(!history.has_pending());
    assert!(history.record(&finished(0, true)));
    history.mark_saved();
    assert_eq!(history.totals().played(), 1);
    history.record(&Game::new(1));
    assert_eq!(history.totals().current_streak(), 2);
    history.mark_saved();
    assert!(history.record(&finished(4, true)));
    assert_eq!(history.totals().played(), 5);
    assert_eq!(history.totals().win_percent(), 80);
    assert_eq!(history.totals().current_streak(), 2);
    assert_eq!(history.totals().max_streak(), 2);
    history.mark_saved();
    history.record(&Game::new(5));
    assert!(!history.has_pending());
}

#[test]
fn a_reload_keeps_only_the_displaced_boards_still_missing_from_persisted_totals() {
    let mut history = StatsHistory::default();
    let first = finished(1, false);
    let second = finished(2, true);
    history.recover_game(&second.save(), 0);
    history.recover_game(&first.save(), 0);
    let draft = Game::new(0);
    let snapshot = history.save_game(&draft);
    assert_eq!(Game::restore(0, &snapshot), Some(draft.clone()));

    let mut restored = StatsHistory::default();
    restored.recover_game(&snapshot, 1);
    assert_eq!(
        restored.restore_game(1, Some(&snapshot)),
        Some(first.clone())
    );
    assert!(restored.record(&first));
    let replayed = restored.save_game(&draft);
    assert_eq!(replayed, snapshot);
    restored.mark_saved();
    assert_eq!(restored.save_game(&second), second.save());
    let remaining = restored.save_game(&draft);
    let raw: Value = serde_json::from_str(&remaining).unwrap();
    assert_eq!(
        raw["unrecordedResults"],
        json!([serde_json::from_str::<Value>(&second.save()).unwrap()])
    );
    restored.recover_game(&remaining, 3);
    assert_eq!(restored.totals().played(), 2);
    assert_eq!(restored.totals().win_percent(), 50);
    restored.mark_saved();
    assert_eq!(restored.save_game(&draft), draft.save());
}

#[test]
fn recording_statistics_does_not_hide_displaced_rows_still_in_the_save() {
    // On day 2536 the stored draft and the completed board share an answer.
    for (day, won) in [(1, true), (1, false), (2536, true), (2536, false)] {
        let result = finished(day, won);
        let draft = Game::new(0);
        let mut history = StatsHistory::default();
        history.recover_game(&result.save(), 0);
        let snapshot = history.save_game(&draft);

        let mut totals = Stats::default();
        assert!(totals.record(&result));
        let mut reloaded = StatsHistory::default();
        reloaded.reconcile(totals.clone());
        reloaded.recover_game(&snapshot, day);
        assert_eq!(
            reloaded.restore_game(day, Some(&snapshot)),
            Some(result.clone())
        );
        assert_eq!(
            reloaded.finish_recovery(&finished(day, !won), Some(&snapshot)),
            FinishRecovery::Adopt(result.clone())
        );
        assert_eq!(
            reloaded.finish_recovery(&result, Some(&snapshot)),
            FinishRecovery::Confirmed
        );
        assert!(!reloaded.record(&result));
        assert_eq!(reloaded.totals(), &totals);
        assert!(!reloaded.has_pending());
        assert_eq!(reloaded.save_game(&draft), draft.save());
    }
}

#[test]
fn only_dated_valid_displaced_finishes_contribute_to_recovered_totals() {
    let mut draft = saved();
    let as_json = |game: Game| serde_json::from_str::<Value>(&game.save()).unwrap();
    let mut undated = as_json(finished(2, true));
    undated.as_object_mut().unwrap().remove("completedDayIndex");
    let mut wrong_day = as_json(finished(3, true));
    wrong_day["completedDayIndex"] = json!(4);
    let win = as_json(finished(1, true));
    draft["unrecordedResults"] = json!([null, "bad", win, undated, wrong_day, saved(), win]);
    let raw = draft.to_string();
    assert_eq!(Game::restore(0, &raw).unwrap().draft(), "S.");
    let mut history = StatsHistory::default();
    history.recover_game(&raw, 5);
    assert_eq!(history.totals().played(), 1);
    assert_eq!(history.totals().win_percent(), 100);
    let mut saved_loss = Stats::default();
    saved_loss.record(&finished(1, false));
    history.reconcile(saved_loss.clone());
    history.recover_game(&raw, 6);
    assert_eq!(history.totals(), &saved_loss);
    assert!(!history.has_pending());
}

#[test]
fn an_unreadable_entry_does_not_discard_other_dated_results() {
    let draft = Game::new(0);
    let mut history = StatsHistory::default();
    history.recover_game(&finished(1, true).save(), 0);
    history.recover_game(&finished(2, false).save(), 0);
    let original = history.save_game(&draft);

    // Keep the invalid string and number in their original JSON spelling.
    for damaged in [
        r#"{"guesses":["P\ud800REMIER"]}"#,
        r#"{"completedDayIndex":1e400}"#,
        r#"{"guesses":["\udfff"]}"#,
    ] {
        for index in 0..=2 {
            let mut board: Value = serde_json::from_str(&original).unwrap();
            board["unrecordedResults"]
                .as_array_mut()
                .unwrap()
                .insert(index, json!("DAMAGED"));
            let raw = board.to_string().replace(r#""DAMAGED""#, damaged);
            assert_eq!(Game::restore(0, &raw), Some(draft.clone()));
            let mut restored = StatsHistory::default();
            restored.recover_game(&raw, 0);
            assert_eq!(restored.save_game(&draft), original, "{damaged} at {index}");
        }
    }
}

#[test]
fn a_recovered_result_goes_between_pending_days_and_only_counts_once() {
    for won in [false, true] {
        let mut history = StatsHistory::default();
        history.record(&finished(0, true));
        history.record(&finished(2, true));
        let middle = finished(1, won).save();
        for _ in 0..2 {
            history.recover_game(&middle, 2);
            assert_eq!(history.totals().played(), 3);
            assert_eq!(history.totals().current_streak(), if won { 3 } else { 1 });
            assert_eq!(history.totals().win_percent(), if won { 100 } else { 67 });
        }
        history.mark_saved();
        history.recover_game(&middle, 3);
        assert!(!history.has_pending());
        assert_eq!(history.totals().played(), 3);
    }
}

#[test]
fn an_undated_board_only_corrects_an_existing_pending_result() {
    let mut history = StatsHistory::default();
    let mut loss: Value = serde_json::from_str(&finished(0, false).save()).unwrap();
    loss.as_object_mut().unwrap().remove("completedDayIndex");
    history.recover_game(&loss.to_string(), 1);
    assert!(!history.has_pending());
    history.record(&finished(0, true));
    history.record(&finished(1, true));
    history.recover_game(&loss.to_string(), 1);
    assert_eq!(history.totals().played(), 2);
    assert_eq!(history.totals().current_streak(), 1);
}

#[test]
fn an_undated_finish_matches_today_before_a_pending_repeat_of_the_word() {
    for won in [true, false] {
        let earlier = finished(0, won);
        let repeated = finished(2536, !won);
        assert_eq!(earlier.solution(), repeated.solution());
        let mut legacy: Value = serde_json::from_str(&earlier.save()).unwrap();
        legacy.as_object_mut().unwrap().remove("completedDayIndex");
        let raw = legacy.to_string();
        let mut history = StatsHistory::default();
        history.record(&repeated);
        for _ in 0..2 {
            history.recover_game(&raw, 0);
            history.record(&Game::restore(0, &raw).unwrap());
            assert_eq!(history.totals().played(), 2);
            assert_eq!(history.totals().win_percent(), 50);
            assert_eq!(history.totals().current_streak(), u32::from(!won));
        }
    }
}

#[test]
fn only_a_valid_earlier_completion_can_add_a_missing_result() {
    let mut history = StatsHistory::default();
    let mut draft = saved();
    draft["completedDayIndex"] = json!(0);
    let mut wrong_day: Value = serde_json::from_str(&finished(0, true).save()).unwrap();
    wrong_day["completedDayIndex"] = json!(-1);
    for raw in [
        draft.to_string(),
        wrong_day.to_string(),
        finished(1, true).save(),
        finished(2, true).save(),
    ] {
        history.recover_game(&raw, 1);
        assert!(!history.has_pending());
    }
    assert!(Game::restore(0, &draft.to_string()).is_none());
    assert!(Game::restore(0, &wrong_day.to_string()).is_none());
    let prior = Stats::restore(r#"{"played":4,"won":3,"lastDayIndex":null,"currentStreak":0,"maxStreak":2,"distribution":[1,1,1,0,0,0]}"#).unwrap();
    history.recover_game(&finished(0, true).save(), 1);
    history.reconcile(prior);
    assert_eq!(history.totals().played(), 5);
    assert_eq!(history.totals().current_streak(), 1);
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
        history.recover_game(&raw, 1);
        assert_eq!(history.totals().current_streak(), 2);
    }
    let loss = finished(0, false).save();
    for _ in 0..2 {
        history.recover_game(&loss, 1);
        assert_eq!(history.totals().played(), 2);
        assert_eq!(history.totals().current_streak(), 1);
        assert_eq!(history.totals().win_percent(), 50);
    }
    history.mark_saved();
    history.recover_game(&finished(0, true).save(), 1);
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
