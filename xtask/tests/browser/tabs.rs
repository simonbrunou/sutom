use super::{NEXT_MIDNIGHT, continuity::deny_reads, dictionary::waiting};
use serde_json::json;
use xtask::browser::Page;

pub(super) fn win(page: &mut Page, letters: &str) {
    page.type_letters(letters);
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
}

#[test]
fn typing_in_an_older_tab_keeps_a_saved_win_without_replaying_it() {
    let mut page = waiting();
    page.pause();
    page.in_another_tab(|other| {
        other.media(false, true);
        other.open();
        win(other, "alle");
    });
    let won = page.state();
    let stats = page.eval("localStorage['sutom-stats']");
    assert_eq!(won["gameStatus"], "won");
    page.key("a");
    assert_eq!(page.state(), won);
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    page.advance(3000);
    assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    assert_eq!(
        page.eval("document.querySelectorAll('.confetti-piece,.animate').length"),
        0
    );
    assert_eq!(page.eval("localStorage['sutom-stats']"), stats);
    page.click(".end [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "1"
    );
}

#[test]
fn open_statistics_follow_another_tabs_result_without_losing_focus() {
    let mut page = waiting();
    page.pause();
    page.click("header [data-action=stats]");
    page.in_another_tab(|other| {
        other.media(false, true);
        other.open();
        win(other, "alle");
    });
    page.advance(1100);
    assert_eq!(
        page.eval("document.querySelector('#pill').innerText"),
        "Gagné"
    );
    assert_eq!(page.eval("document.activeElement.id"), "close");
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "1"
    );
}

#[test]
fn opening_statistics_recovers_a_finished_game_before_the_next_key() {
    let mut page = waiting();
    // Simulate a result becoming visible before its statistics write or storage event.
    page.eval(r#"
        localStorage['sutom-state'] = JSON.stringify({
            solution:'SALLE', guesses:['salep','salle'], currentGuess:'', gameStatus:'won', maxAttempts:6
        });
        localStorage['sutom-stats'] = JSON.stringify({
            played:4, won:3, lastDayIndex:-1, maxStreak:2, currentStreak:2, distribution:[1,1,1,0,0,0]
        });
    "#);
    page.click("header [data-action=stats]");
    assert_eq!(
        page.eval(
            "['pill','tries','played','streak'].map(id => document.getElementById(id).innerText)"
        ),
        json!(["Gagné", "2", "5", "3"])
    );
    page.key("Escape");
    page.reload();
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        5
    );
}

#[test]
fn adopting_a_win_keeps_totals_without_a_last_day() {
    let mut page = waiting();
    page.eval(r#"
        localStorage['sutom-state'] = JSON.stringify({
            solution:'SALLE', guesses:['SALEP','SALLE'], currentGuess:'', gameStatus:'won', maxAttempts:6
        });
        localStorage['sutom-stats'] = JSON.stringify({
            played:4, won:3, lastDayIndex:null, maxStreak:2, currentStreak:0, distribution:[1,1,1,0,0,0]
        });
    "#);
    page.key("a");
    let expected = json!({"played":5,"won":4,"currentStreak":1,"maxStreak":2,"lastDayIndex":0,"distribution":[1,2,1,0,0,0]});
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        expected
    );
    page.reload();
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        expected
    );
}

fn win_without_storage() -> Page {
    let mut page = Page::scenario();
    page.media(false, true);
    page.init(r#"
        localStorage['sutom-stats'] = JSON.stringify({
            played:4, won:3, lastDayIndex:-1, maxStreak:2, currentStreak:2, distribution:[1,1,1,0,0,0]
        });
        const store = window.localStorage;
        window.denied = true;
        Object.defineProperty(window, 'localStorage', { get() {
            if (window.denied) throw new DOMException('Denied', 'SecurityError');
            return store;
        }});
    "#);
    page.open();
    page.pause_after_dictionary();
    win(&mut page, "alle");
    page
}

#[test]
fn retrying_a_finish_preserves_the_next_puzzles_draft_or_result() {
    for finish in [false, true] {
        for retry_first in [false, true] {
            let mut page = win_without_storage();
            page.advance(100);
            page.in_another_tab(|other| {
                other.init(NEXT_MIDNIGHT);
                other.media(false, true);
                other.open();
                if finish {
                    win(other, "ictime");
                } else {
                    other.type_letters("ic");
                }
            });
            page.eval("window.denied = false");
            let next = page.state();
            assert_eq!(next["solution"], "VICTIME");
            if finish {
                assert_eq!(next["gameStatus"], "won");
            } else {
                assert_eq!(next["currentGuess"], "VIC");
            }
            if retry_first {
                page.advance(1100);
                assert_eq!(page.state(), next);
            }
            page.eval(NEXT_MIDNIGHT);
            page.advance(1100);
            assert_eq!(page.state(), next);
            if !finish {
                page.key("t");
                assert_eq!(page.state()["currentGuess"], "VICT");
            }
        }
    }
}

fn start_next_draft(page: &mut Page) {
    page.in_another_tab(|other| {
        other.init(NEXT_MIDNIGHT);
        other.open();
        other.type_letters("ic");
        assert_eq!(other.state()["currentGuess"], "VIC");
    });
}

#[test]
fn a_recovered_win_counts_before_the_next_tab_finishes_its_draft() {
    let stats = "JSON.parse(localStorage['sutom-stats'])";
    for draft_first in [false, true] {
        let mut page = win_without_storage();
        page.advance(100);
        if draft_first {
            start_next_draft(&mut page);
        }
        page.eval("window.denied = false");
        assert_eq!(page.eval(stats)["played"], 4);
        page.advance(1100);
        assert_eq!(
            page.eval(stats),
            json!({"played":5,"won":4,"currentStreak":3,"maxStreak":3,"lastDayIndex":0,"distribution":[2,1,1,0,0,0]}),
            "draft before recovery = {draft_first}"
        );
        page.in_another_tab(|other| {
            other.init(NEXT_MIDNIGHT);
            other.media(false, true);
            other.open();
            if !draft_first {
                other.type_letters("ic");
            }
            assert_eq!(other.state()["currentGuess"], "VIC");
            win(other, "time");
        });
        page.eval(NEXT_MIDNIGHT);
        page.advance(1100);
        assert_eq!(page.state()["guesses"], json!(["VICTIME"]));
        assert_eq!(
            page.eval(stats),
            json!({"played":6,"won":5,"currentStreak":4,"maxStreak":4,"lastDayIndex":1,"distribution":[3,1,1,0,0,0]})
        );
    }
}

#[test]
fn a_saved_loss_before_statistics_recover_overrides_the_pending_win() {
    for saved_loss in [false, true] {
        let mut page = win_without_storage();
        page.click("#open-stats");
        start_next_draft(&mut page);
        page.eval("window.denied = false");
        page.eval(&deny_reads("sutom-stats"));
        let stats = "JSON.parse(localStorage['sutom-stats'])";
        page.advance(1100);
        assert_eq!(page.state()["currentGuess"], "VIC");
        assert_eq!(page.eval(stats)["played"], 4);
        if saved_loss {
            page.eval(r#"
                localStorage['sutom-state'] = JSON.stringify({
                    solution:'SALLE', guesses:Array(6).fill('SALEP'), currentGuess:'', gameStatus:'lost', maxAttempts:6
                });
            "#);
        }
        let mut saved = page.state();
        if saved_loss {
            saved["completedDayIndex"] = json!(0);
        }
        page.eval("allowReads()");
        page.advance(1100);
        assert_eq!(page.state(), saved);
        let (outcome, won, streak) = if saved_loss {
            ("Perdu", 3, 0)
        } else {
            ("Gagné", 4, 3)
        };
        assert_eq!(
            page.eval("document.querySelector('#pill').innerText"),
            outcome
        );
        let totals = page.eval(stats);
        assert_eq!(totals["played"], 5);
        assert_eq!(totals["won"], won);
        assert_eq!(totals["currentStreak"], streak);
    }
}

fn win_in_both_tabs(identical: bool) -> Page {
    let mut page = win_without_storage();
    page.in_another_tab(|other| {
        other.media(false, true);
        other.open();
        if !identical {
            other.type_letters("alep");
            other.key("Enter");
            other.wait("document.title.startsWith('Essai 2')");
        }
        win(other, "alle");
    });
    page.eval(
        r#"
        window.actions = [];
        navigator.share = ({text}) => new Promise((_, reject) => {
            actions.push('share');
            window.shared = text;
            window.fail = () => reject(Error('unavailable'));
        });
        Object.defineProperty(navigator,'clipboard',{value:{
            writeText: async text => { actions.push('copy'); window.copied = text; }
        }});
    "#,
    );
    page
}

fn recover_storage(page: &mut Page, tick_first: bool) {
    page.eval("window.denied = false");
    if tick_first {
        page.advance(1100);
    }
}

#[test]
fn a_share_click_after_recovery_requires_the_displayed_result() {
    for identical in [false, true] {
        for tick_first in [false, true] {
            let mut page = win_in_both_tabs(identical);
            recover_storage(&mut page, tick_first);
            page.click(".share-link");
            if !identical && !tick_first {
                // This click discovered a different score. Require a fresh click.
                assert_eq!(page.eval("actions"), json!([]));
                page.click(".share-link");
            }
            assert_eq!(page.eval("actions"), json!(["share"]));
            page.eval("fail()");
            assert_eq!(page.eval("actions"), json!(["share", "copy"]));
            assert_eq!(page.eval("shared === copied"), true);
            assert_eq!(
                page.eval("copied.split('\\n')[1]"),
                if identical { "1/6" } else { "2/6" }
            );
            assert_eq!(
                page.eval("JSON.parse(localStorage['sutom-stats']).played"),
                5
            );
        }
    }
}

#[test]
fn recovery_during_sharing_keeps_the_fallback_only_for_the_same_guesses() {
    for identical in [false, true] {
        for tick_first in [false, true] {
            let mut page = win_in_both_tabs(identical);
            page.click(".share-link");
            assert_eq!(page.eval("actions"), json!(["share"]));
            recover_storage(&mut page, tick_first);
            page.eval("fail()");
            if identical {
                assert_eq!(page.eval("actions"), json!(["share", "copy"]));
                assert_eq!(page.eval("shared === copied"), true);
            } else {
                assert_eq!(page.eval("actions"), json!(["share"]));
            }
            assert_eq!(
                page.eval("JSON.parse(localStorage['sutom-stats']).played"),
                5
            );
        }
    }
}

#[test]
fn storage_recovery_combines_prior_games_and_unwritten_wins_without_duplicates() {
    for other_won in [false, true] {
        let mut page = win_without_storage();
        if other_won {
            page.in_another_tab(|other| {
                other.media(false, true);
                other.open();
                win(other, "alle");
            });
        }
        page.eval("window.denied = false");
        assert_eq!(
            page.eval("JSON.parse(localStorage['sutom-stats']).played"),
            if other_won { 5 } else { 4 }
        );
        page.click(".end [data-action=stats]");
        assert_eq!(
            page.eval("['played','streak'].map(id => document.getElementById(id).innerText)"),
            json!(["5", "3"]),
            "other tab won = {other_won}"
        );
        page.key("Escape");
        page.eval(NEXT_MIDNIGHT);
        page.advance(1100);
        win(&mut page, "ictime");
        assert_eq!(
            page.eval("JSON.parse(localStorage['sutom-stats'])"),
            json!({"played":6,"won":5,"currentStreak":4,"maxStreak":4,"lastDayIndex":1,"distribution":[3,1,1,0,0,0]}),
            "other tab won = {other_won}"
        );
    }
}

#[test]
fn only_a_valid_completion_for_this_puzzle_displaces_a_draft() {
    let mut page = waiting();
    for (state, letter, expected) in [
        ("localStorage.removeItem('sutom-state')", "a", "SA"),
        ("localStorage['sutom-state'] = '{'", "l", "SAL"),
        (
            "localStorage['sutom-state'] = JSON.stringify({solution:'SALLE', guesses:[], currentGuess:'SO', gameStatus:'playing', maxAttempts:6})",
            "l",
            "SALL",
        ),
        (
            "localStorage['sutom-state'] = JSON.stringify({solution:'SALLE', guesses:[], currentGuess:'', gameStatus:'won', maxAttempts:6})",
            "e",
            "SALLE",
        ),
    ] {
        page.eval(state);
        page.key(letter);
        assert_eq!(page.state()["currentGuess"], expected);
    }
    page.eval("localStorage['sutom-state'] = JSON.stringify({solution:'VICTIME', guesses:['VICTIME'], currentGuess:'', gameStatus:'won', maxAttempts:6})");
    page.key("Enter");
    page.eval("finishDownload()");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(page.state()["guesses"], json!(["SALLE"]));
}

#[test]
fn a_pending_guess_respects_a_loss_in_another_tab_and_reuses_the_download() {
    let mut page = waiting();
    page.pause();
    page.type_letters("alle");
    page.key("Enter");
    page.click("header [data-action=stats]");
    page.in_another_tab(|other| {
        other.media(false, true);
        other.open();
        assert_eq!(other.state()["currentGuess"], "SALLE");
        other.key("Backspace");
        other.key("Backspace");
        other.type_letters("ep");
        other.key("Enter");
        other.wait("document.title.startsWith('Essai 2')");
        for _ in 2..=6 {
            other.type_letters("alep");
            other.key("Enter");
        }
        assert_eq!(other.state()["gameStatus"], "lost");
    });
    let lost = page.state();
    let stats = page.eval("localStorage['sutom-stats']");
    page.eval("finishDownload()");
    page.wait("!document.querySelector('#end').hidden");
    assert_eq!(page.state(), lost);
    assert_eq!(page.eval("localStorage['sutom-stats']"), stats);
    assert_eq!(
        page.eval(
            "['pill','tries','played','rate'].map(id => document.getElementById(id).innerText)"
        ),
        json!(["Perdu", "6", "1", "0"])
    );
    assert_eq!(page.eval("document.activeElement.id"), "close");
    page.key("Escape");
    page.advance(3000);
    assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    page.eval(NEXT_MIDNIGHT);
    win(&mut page, "ictime");
    assert_eq!(page.eval("window.requests"), 1);
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        2
    );
}

#[test]
fn consecutive_wins_in_different_tabs_count_toward_one_streak() {
    let mut page = waiting();
    page.pause();
    page.in_another_tab(|other| {
        other.media(false, true);
        other.open();
        win(other, "alle");
    });
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        1
    );
    page.eval(NEXT_MIDNIGHT);
    page.advance(1100);
    page.click("header [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "1"
    );
    page.key("Escape");
    page.eval("finishDownload()");
    win(&mut page, "ictime");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        json!({"played":2,"won":2,"currentStreak":2,"maxStreak":2,"lastDayIndex":1,"distribution":[2,0,0,0,0,0]})
    );
}

#[test]
fn old_result_timers_cannot_celebrate_a_win_saved_in_another_tab() {
    // Let either the win announcement or the automatic dialog be the first
    // callback to see tomorrow. Submit between the regular clock ticks.
    for before_midnight in [0, 1900] {
        let mut page = Page::scenario();
        page.media(false, true);
        page.open();
        page.pause_after_dictionary();
        page.advance(400);
        win(&mut page, "alle");
        if before_midnight != 0 {
            page.advance(before_midnight);
        }
        page.in_another_tab(|other| {
            other.init(NEXT_MIDNIGHT);
            other.media(false, true);
            other.open();
            win(other, "ictime");
        });
        let saved = page.state();
        let totals = page.eval("localStorage['sutom-stats']");
        assert_eq!(saved["guesses"], json!(["VICTIME"]));
        page.eval(NEXT_MIDNIGHT);
        page.advance(250);
        assert_eq!(page.state(), saved);
        assert_eq!(page.eval("localStorage['sutom-stats']"), totals);
        assert_eq!(
            page.eval("document.querySelector('#result').innerText"),
            "VICTIME en 1 essai"
        );
        assert_eq!(
            page.eval("[document.querySelector('#toast').textContent, document.querySelectorAll('.confetti-piece').length, document.querySelector('#modal').hidden]"),
            json!(["", 0, true]),
            "elapsed before midnight = {before_midnight}"
        );
        page.advance(3000);
        assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    }
}

#[test]
fn rollover_restores_a_draft_already_started_in_another_tab() {
    let mut page = waiting();
    page.pause();
    start_next_draft(&mut page);
    assert_eq!(page.state()["currentGuess"], "VIC");
    page.eval(NEXT_MIDNIGHT);
    page.advance(1100);
    assert_eq!(page.state()["currentGuess"], "VIC");
    page.key("t");
    assert_eq!(page.state()["currentGuess"], "VICT");
}
