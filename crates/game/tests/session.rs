use sutom_game::{Change, Game, GuessList, Key, Reject, Session, Status};

fn draft(session: &mut Session, text: &str) {
    for ch in text.chars() {
        session.press(Key::Letter(ch));
    }
}

fn words() -> Option<GuessList> {
    GuessList::parse("SALEP\nSALLE\nVICTIME")
}

#[test]
fn erasing_the_locked_initial_finishes_a_reveal_without_editing_the_save() {
    let mut session = Session::new(Game::new(0), false);
    session.loaded(words());
    draft(&mut session, "alep");
    assert_eq!(
        session.press(Key::Letter('x')),
        Change::Draft { changed: false }
    );
    session.press(Key::Enter);
    assert!(session.displayed().guesses().is_empty());
    let save = session.game().save();
    assert_eq!(session.press(Key::Erase), Change::Draft { changed: false });
    assert_eq!(session.displayed().guesses(), ["SALEP"]);
    assert_eq!(session.game().save(), save);
    assert_eq!(
        session.press(Key::Letter('a')),
        Change::Draft { changed: true }
    );
    assert_eq!(session.press(Key::Erase), Change::Draft { changed: true });
    assert_eq!(session.game().draft(), "S");
}

#[test]
fn one_pending_submit_freezes_the_row_until_the_preload_completes() {
    let mut session = Session::new(Game::new(0), false);
    assert_eq!(
        session.press(Key::Enter),
        Change::Rejected(Reject::Incomplete)
    );
    draft(&mut session, "alep");
    assert_eq!(session.press(Key::Enter), Change::Waiting);
    for key in [Key::Erase, Key::Enter, Key::Letter('A')] {
        assert_eq!(session.press(key), Change::Ignored);
    }
    assert_eq!(session.game().draft(), "SALEP");
    assert_eq!(
        session.loaded(words()),
        Change::Submitted { reveal_ms: 715 }
    );
    assert_eq!(session.game().guesses(), ["SALEP"]);
}

#[test]
fn a_failed_preload_is_silent_and_each_explicit_retry_preserves_the_guess() {
    let mut session = Session::new(Game::new(0), false);
    assert_eq!(session.loaded(None), Change::Ignored);
    draft(&mut session, "alle");
    assert_eq!(session.press(Key::Enter), Change::Fetch);
    assert_eq!(session.loaded(None), Change::Unavailable);
    assert_eq!(session.game().draft(), "SALLE");
    assert_eq!(session.press(Key::Enter), Change::Fetch);
    assert_eq!(
        session.loaded(words()),
        Change::Submitted { reveal_ms: 715 }
    );
    assert_eq!(session.game().status(), Status::Won);
}

#[test]
fn midnight_cancels_the_waiting_guess_but_can_reuse_the_download() {
    let mut session = Session::new(Game::new(0), true);
    draft(&mut session, "alle");
    session.press(Key::Enter);
    assert!(!session.roll_over(0));
    assert!(session.roll_over(1));
    draft(&mut session, "ic");
    assert_eq!(session.loaded(words()), Change::Ignored);
    assert_eq!(session.game().draft(), "VIC");
    draft(&mut session, "time");
    assert_eq!(
        session.press(Key::Enter),
        Change::Submitted { reveal_ms: 0 }
    );
    assert_eq!(session.displayed().status(), Status::Won);
}

#[test]
fn adopting_a_result_during_a_reveal_keeps_the_ready_guess_list() {
    let mut session = Session::new(Game::new(0), false);
    session.loaded(words());
    draft(&mut session, "alep");
    session.press(Key::Enter);
    assert!(session.displayed().guesses().is_empty());

    let mut other = Session::new(Game::new(0), true);
    other.loaded(words());
    draft(&mut other, "alle");
    assert!(!session.adopt_completed(other.game().clone()));
    assert_eq!(session.game().guesses(), ["SALEP"]);
    other.press(Key::Enter);
    assert!(session.adopt_completed(other.game().clone()));
    assert!(!session.adopt_completed(other.game().clone()));
    assert_eq!(session.displayed().guesses(), ["SALLE"]);
    session.finish_reveal();
    assert!(!session.key_changed('A'));
    assert_eq!(session.press(Key::Erase), Change::Ignored);

    session.roll_over(1);
    assert!(!session.adopt_completed(other.game().clone()));
    draft(&mut session, "ictime");
    assert!(matches!(session.press(Key::Enter), Change::Submitted { reveal_ms } if reveal_ms > 0));
}

#[test]
fn the_save_advances_first_then_typing_ends_the_reveal_without_dropping_the_key() {
    let mut session = Session::new(Game::new(0), false);
    session.loaded(words());
    draft(&mut session, "alep");
    session.press(Key::Enter);
    assert_eq!(session.game().guesses(), ["SALEP"]);
    assert!(session.displayed().guesses().is_empty());
    assert!(session.displayed().feedback().keys.is_empty());
    assert!(
        session
            .displayed()
            .feedback()
            .hints
            .iter()
            .all(Option::is_none)
    );
    draft(&mut session, "a");
    session.finish_reveal();
    assert_eq!(session.displayed().draft(), "SA");
    assert_eq!(session.displayed().feedback().hints[2], Some('L'));
    assert!(session.key_changed('A'));
    draft(&mut session, "lep");
    session.press(Key::Enter);
    session.finish_reveal();
    assert!(!session.key_changed('A'));
}

#[test]
fn reduced_motion_clears_feedback_markers_and_never_replays_restored_guesses() {
    for timing in ["before", "during", "after"] {
        let mut session = Session::new(Game::new(0), timing == "before");
        session.loaded(words());
        draft(&mut session, "alep");
        session.press(Key::Enter);
        if timing == "after" {
            session.finish_reveal();
            assert!(session.key_changed('A'));
        }
        session.set_reduced_motion(true);
        session.set_reduced_motion(false);
        assert_eq!(session.displayed().guesses(), ["SALEP"]);
        assert!(!session.key_changed('A'));
        let restored = Session::new(Game::restore(0, &session.game().save()).unwrap(), false);
        assert!(!restored.key_changed('A'));
        draft(&mut session, "alle");
        assert_eq!(
            session.press(Key::Enter),
            Change::Submitted { reveal_ms: 715 }
        );
        session.finish_reveal();
        assert!(session.key_changed('E'));
        assert!(!session.key_changed('S'));
    }
}
