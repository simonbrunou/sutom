use super::{NEXT_MIDNIGHT, dictionary::waiting};
use serde_json::{Value, json};
use xtask::browser::Page;

#[test]
fn ignored_edits_preserve_a_win_saved_by_another_tab() {
    let won = json!({"solution":"SALLE","guesses":["SALLE"],"currentGuess":"","gameStatus":"won","maxAttempts":6});
    for (draft, key) in [("", "Backspace"), ("alep", "x")] {
        let mut page = Page::scenario();
        page.open();
        page.type_letters(draft);
        // Another tab has finished while this one still shows the old draft.
        page.eval(&format!(
            "localStorage['sutom-state']=JSON.stringify({won})"
        ));
        page.key(key);
        assert_eq!(page.state(), won, "{key}");
        page.reload();
        assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    }
}

#[test]
fn a_partial_draft_survives_reload_and_the_result_counts_once() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.type_letters("alep");
    page.key("Enter");
    page.wait("document.title.startsWith('Essai 2')");
    page.type_letters("a.");
    page.reload();
    assert_eq!(page.state()["guesses"], json!(["SALEP"]));
    assert_eq!(page.state()["currentGuess"], "SA.");
    page.key("Backspace");
    page.type_letters("lle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    page.reload();
    assert_eq!(page.state()["guesses"], json!(["SALEP", "SALLE"]));
    assert_eq!(page.state()["gameStatus"], "won");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        json!({"played":1,"won":1,"currentStreak":1,"maxStreak":1,"lastDayIndex":0,"distribution":[0,1,0,0,0,0]})
    );
}

#[test]
fn a_normalized_draft_keeps_lifetime_totals_and_the_win_is_shareable_after_reload() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.init(r#"
        navigator.share = ({text}) => window.shared=text;
        if(!localStorage['sutom-state']) {
            localStorage['sutom-state'] = JSON.stringify({solution:'SALLE',guesses:['salep'],currentGuess:'salle',gameStatus:'playing',maxAttempts:6});
            localStorage['sutom-stats'] = JSON.stringify({played:4,won:3,currentStreak:2,maxStreak:2,distribution:[1,1,1,0,0,0],lastDayIndex:-1});
            localStorage['sutom-theme']='dark';
        }
    "#);
    page.open();
    assert_eq!(page.state()["guesses"], json!(["SALEP"]));
    assert_eq!(page.state()["currentGuess"], "SALLE");
    assert_eq!(page.eval("document.documentElement.dataset.theme"), "dark");
    assert_eq!(page.eval("document.title"), "Essai 2 / 6 - SUTOM");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    page.reload();
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        json!({"played":5,"won":4,"currentStreak":3,"maxStreak":3,"distribution":[1,2,1,0,0,0],"lastDayIndex":0})
    );
    page.click(".share-link");
    assert_eq!(
        page.eval("window.shared"),
        "SUTOM - 1 janvier 2024\n2/6\n\n🟦🟦🟦🟡⬛\n🟦🟦🟦🟦🟦"
    );
    page.click(".end [data-action=stats]");
    assert_eq!(
        page.eval("Array.from(document.querySelectorAll('.dist-bar'),b=>b.style.width)"),
        json!(["50%", "100%", "50%", "0%", "0%", "0%"])
    );
}

#[test]
fn corrupt_game_and_stats_are_independent() {
    let mut page = Page::scenario();
    page.open();
    page.eval(r#"localStorage['sutom-state']='{'; localStorage['sutom-stats']=JSON.stringify({played:7,won:0,currentStreak:0,maxStreak:0,distribution:[0,0,0,0,0,0],lastDayIndex:-1})"#);
    page.reload();
    assert_eq!(page.state()["currentGuess"], "S");
    page.click("header [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "7"
    );
    page.key("Escape");
    page.type_letters("a.");
    page.eval("localStorage['sutom-stats']='broken'");
    page.reload();
    assert_eq!(page.state()["currentGuess"], "SA.");
    page.click("header [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "0"
    );
    assert_eq!(page.eval("document.querySelector('#share').hidden"), true);
}

#[test]
fn denied_storage_or_a_full_quota_does_not_block_the_game_or_theme_switch() {
    for denial in [
        "Object.defineProperty(window,'localStorage',{get(){throw new DOMException('Denied','SecurityError')}})",
        "Storage.prototype.setItem=()=>{throw new DOMException('Full','QuotaExceededError')}",
    ] {
        let mut page = Page::scenario();
        page.init(denial);
        page.init("Object.defineProperty(navigator,'vibrate',{value:undefined})");
        page.media(false, true);
        page.open();
        page.click("#theme");
        assert_eq!(page.eval("document.documentElement.dataset.theme"), "dark");
        page.type_letters("alle");
        page.key("Enter");
        page.wait("document.title.startsWith('Gagné')");
        page.click(".end [data-action=stats]");
        assert_eq!(
            page.eval("document.querySelector('#played').innerText"),
            "1"
        );
        page.key("Escape");
        page.eval(NEXT_MIDNIGHT);
        page.type_letters("ictime");
        page.key("Enter");
        assert_eq!(
            page.eval("document.querySelector('#result').innerText"),
            "VICTIME en 1 essai"
        );
        page.click(".end [data-action=stats]");
        assert_eq!(
            page.eval("['played','streak'].map(id => document.getElementById(id).innerText)"),
            json!(["2", "2"])
        );
    }
}

pub(super) fn deny_reads(key: &str) -> String {
    format!(
        r#"
        const getItem = Storage.prototype.getItem;
        Storage.prototype.getItem = function(key) {{
            if (key === {key:?}) throw new DOMException('Denied', 'SecurityError');
            return getItem.call(this, key);
        }};
        window.allowReads = () => {{ Storage.prototype.getItem = getItem; }};
    "#
    )
}

#[test]
fn a_failed_game_read_cannot_overwrite_a_saved_win() {
    let mut page = Page::scenario();
    page.init(
        r#"
        localStorage['sutom-state'] = JSON.stringify({
            solution:'SALLE', guesses:['SALLE'], currentGuess:'', gameStatus:'won', maxAttempts:6
        });
    "#,
    );
    page.init(&deny_reads("sutom-state"));
    page.open();
    page.key("a");
    assert_eq!(page.state()["gameStatus"], "won");
    page.eval("allowReads()");
    page.key("l");
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    assert_eq!(page.state()["guesses"], json!(["SALLE"]));
}

#[test]
fn a_failed_statistics_read_cannot_replace_unseen_totals() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.init(r#"
        localStorage['sutom-stats'] = JSON.stringify({
            played:4, won:3, lastDayIndex:-1, maxStreak:2, currentStreak:2, distribution:[1,1,1,0,0,0]
        });
    "#);
    page.init(&deny_reads("sutom-stats"));
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    page.eval("allowReads()");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        4
    );
    page.eval(NEXT_MIDNIGHT);
    page.type_letters("ictime");
    page.key("Enter");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        6
    );
}

#[test]
fn an_unreadable_game_cannot_advance_statistics_past_a_saved_loss() {
    for rollover in [false, true] {
        let mut page = waiting();
        page.pause();
        page.type_letters("alle");
        page.key("Enter");
        page.click("#open-stats");
        page.eval(r#"
            localStorage['sutom-state'] = JSON.stringify({
                solution:'SALLE', guesses:Array(6).fill('SALEP'), currentGuess:'', gameStatus:'lost', maxAttempts:6
            });
        "#);
        page.eval(&deny_reads("sutom-state"));
        page.eval("finishDownload()");
        page.wait("document.title.startsWith('Gagné')");
        assert_eq!(page.eval("localStorage['sutom-stats']"), Value::Null);
        assert_eq!(page.state()["gameStatus"], "lost");
        page.eval("allowReads()");
        if rollover {
            page.eval(NEXT_MIDNIGHT);
        }
        page.advance(1100);
        let label = if rollover { "En cours" } else { "Perdu" };
        assert_eq!(
            page.eval(
                "['pill','played','rate','streak'].map(id=>document.getElementById(id).innerText)"
            ),
            json!([label, "1", "0", "0"])
        );
        assert_eq!(page.eval("document.activeElement.id"), "close");
        assert_eq!(
            page.eval("JSON.parse(localStorage['sutom-stats'])"),
            json!({"played":1,"won":0,"lastDayIndex":0,"currentStreak":0,"maxStreak":0,"distribution":[0,0,0,0,0,0]})
        );
        assert_eq!(
            page.eval("document.querySelectorAll('.confetti-piece').length"),
            0
        );
    }
}

#[test]
fn a_local_win_survives_reload_after_the_game_key_recovers() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.eval(&deny_reads("sutom-state"));
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(page.state()["gameStatus"], "playing");
    assert_eq!(page.eval("localStorage['sutom-stats']"), Value::Null);
    page.eval("allowReads()");
    page.advance(1100);
    assert_eq!(page.state()["gameStatus"], "won");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        1
    );
    page.call(
        "Emulation.setVirtualTimePolicy",
        json!({"policy":"advance"}),
    );
    page.reload();
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        1
    );
}

#[test]
fn an_open_dialog_refreshes_totals_when_statistics_become_readable() {
    let mut page = waiting();
    page.pause();
    page.click("#open-stats");
    page.eval(&deny_reads("sutom-stats"));
    page.in_another_tab(|other| {
        other.init(r#"
            localStorage['sutom-stats'] = JSON.stringify({
                played:4, won:3, lastDayIndex:-1, maxStreak:2, currentStreak:2, distribution:[1,1,1,0,0,0]
            });
        "#);
        other.media(false,true);
        other.open();
        other.type_letters("alle");
        other.key("Enter");
        other.wait("document.title.startsWith('Gagné')");
    });
    page.advance(1100);
    let dialog = "['pill','played','rate','streak'].map(id=>document.getElementById(id).innerText)";
    assert_eq!(page.eval(dialog), json!(["Gagné", "1", "100", "1"]));
    page.key("Tab");
    page.eval("allowReads()");
    page.advance(1100);
    assert_eq!(page.eval(dialog), json!(["Gagné", "5", "80", "3"]));
    assert_eq!(page.eval("document.activeElement.id"), "share");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        5
    );
}

#[test]
fn paris_clock_changes_keep_the_existing_repeated_and_skipped_puzzle() {
    let mut page = Page::scenario();
    page.init("window.now = Date.parse('2026-03-28T23:00:00Z')");
    page.open();
    assert_eq!(page.state()["solution"], "MANCHE");
    page.type_letters("a.");
    page.click("header [data-action=stats]");
    page.pause_after_dictionary();
    assert_eq!(
        page.eval("document.querySelector('#countdown').innerText"),
        "23:00:00"
    );
    for (time, word, draft, countdown) in [
        ("2026-03-29T22:00:00Z", "MANCHE", "MA.", "24:00:00"),
        ("2026-10-24T22:00:00Z", "RADAR", "R", "25:00:00"),
        ("2026-10-25T23:00:00Z", "TRISTE", "T", "24:00:00"),
    ] {
        page.eval(&format!("window.now = Date.parse('{time}')"));
        page.advance(1100);
        assert_eq!(page.state()["solution"], word);
        assert_eq!(page.state()["currentGuess"], draft);
        assert_eq!(
            page.eval("document.querySelector('#countdown').innerText"),
            countdown
        );
    }
    assert_eq!(
        page.eval("localStorage.getItem('sutom-stats')"),
        Value::Null
    );
}

#[test]
fn midnight_moves_focus_to_close_when_share_disappears() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    page.click(".end [data-action=stats]");
    page.key("Tab");
    assert_eq!(page.eval("document.activeElement.id"), "share");
    page.eval(NEXT_MIDNIGHT);
    page.advance(1100);
    assert_eq!(
        page.eval(
            "['pill','letters','tries','played'].map(id => document.getElementById(id).innerText)"
        ),
        json!(["En cours", "7", "0", "1"])
    );
    assert_eq!(page.eval("document.querySelector('#share').hidden"), true);
    assert_eq!(page.eval("document.activeElement.id"), "close");
    page.key("Escape");
    assert_eq!(
        page.eval("document.activeElement.matches('header [data-action=stats]')"),
        true
    );
}

#[test]
fn changing_words_cancels_the_previous_result_and_keeps_lifetime_stats() {
    let mut page = Page::scenario();
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("JSON.parse(localStorage['sutom-state']).gameStatus==='won'");
    page.eval(NEXT_MIDNIGHT);
    page.advance(4000);
    assert_eq!(page.state()["solution"], "VICTIME");
    assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        ""
    );
    assert_eq!(
        page.eval("document.querySelector('#confetti').hidden"),
        true
    );
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        1
    );
}

#[test]
fn the_same_instant_uses_each_players_local_midnight() {
    // The original date and shuffle code at 66113bd selected these three words.
    for (zone, word) in [
        ("Europe/Paris", "MANCHE"),
        ("America/Los_Angeles", "CRAINDRE"),
        ("Asia/Tokyo", "ARNAQUE"),
    ] {
        let mut page = Page::scenario();
        page.call("Emulation.setTimezoneOverride", json!({"timezoneId":zone}));
        page.init("window.now = Date.parse('2026-03-30T00:00:00Z')");
        page.open();
        assert_eq!(page.state()["solution"], word, "{zone}");
    }
}
