use super::dictionary::waiting;
use serde_json::json;
use xtask::browser::Page;

const TOMORROW: &str = "window.now = Date.parse('2024-01-01T23:00:00Z')";

fn win(page: &mut Page, letters: &str) {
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
    page.eval(TOMORROW);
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
    page.eval(TOMORROW);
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
        page.pause();
        page.advance(400);
        win(&mut page, "alle");
        if before_midnight != 0 {
            page.advance(before_midnight);
        }
        page.in_another_tab(|other| {
            other.init(TOMORROW);
            other.media(false, true);
            other.open();
            win(other, "ictime");
        });
        let saved = page.state();
        let totals = page.eval("localStorage['sutom-stats']");
        assert_eq!(saved["guesses"], json!(["VICTIME"]));
        page.eval(TOMORROW);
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
    page.in_another_tab(|other| {
        other.init(TOMORROW);
        other.open();
        other.type_letters("ic");
    });
    assert_eq!(page.state()["currentGuess"], "VIC");
    page.eval(TOMORROW);
    page.advance(1100);
    assert_eq!(page.state()["currentGuess"], "VIC");
    page.key("t");
    assert_eq!(page.state()["currentGuess"], "VICT");
}
