use super::{NEXT_MIDNIGHT, continuity::deny_reads, dictionary::waiting, tabs::win};
use serde_json::json;
use xtask::browser::Page;

const STATS: &str = "JSON.parse(localStorage['sutom-stats'])";

fn yesterday(history: bool) -> Page {
    let mut tab = Page::scenario();
    tab.media(false, true);
    if history {
        tab.init(r#"
        localStorage['sutom-stats'] = JSON.stringify({
            played:4, won:3, lastDayIndex:-1, maxStreak:2, currentStreak:2, distribution:[1,1,1,0,0,0]
        });
    "#);
    }
    tab.open();
    tab.pause_after_dictionary();
    // Keep yesterday's tab suspended until today's tab asks it to resume.
    tab.eval(
        r#"
        const resume = new BroadcastChannel('resume');
        resume.onmessage = ({data}) => {
            if (data !== null) window.now = data;
            window.allowReads?.();
            document.getElementById('open-stats').click();
            resume.postMessage('ready');
        };
    "#,
    );
    tab
}

fn resume_yesterday(today: &mut Page, rollover: bool) {
    today.eval(&format!(
        r#"new Promise(resolve => {{
            const resume = new BroadcastChannel('resume');
            resume.onmessage = () => {{ resume.close(); resolve(true); }};
            resume.postMessage({rollover} ? window.now : null);
        }})"#
    ));
}

fn retry_today(tab: &mut Page, retry_first: bool, expected_games: u32) {
    let previous = tab.state();
    tab.in_another_tab(|today| {
        // Keep the reload on January 2 in both Paris and UTC.
        today.init("window.now = Date.parse('2024-01-02T11:00:00Z')");
        let denial = today.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source":deny_reads("sutom-state")}),
        );
        today.media(false, true);
        today.open();
        // Deny reads in the first document only. Reload with normal storage.
        today.call("Page.removeScriptToEvaluateOnNewDocument", denial);
        today.pause_after_dictionary();
        win(today, "ictime");
        today.advance(100);
        assert_eq!(today.state(), previous);
        if retry_first {
            today.eval("allowReads()");
            today.advance(1100);
            assert_eq!(today.state(), previous);
            assert_eq!(today.eval(STATS)["played"], expected_games);
        }
        resume_yesterday(today, true);
        assert_eq!(today.state()["currentGuess"], "V");
        if !retry_first {
            today.eval("allowReads()");
        }
        today.advance(1100);
        let saved = today.state();
        assert_eq!(saved["guesses"], json!(["VICTIME"]));
        today.call(
            "Emulation.setVirtualTimePolicy",
            json!({"policy":"advance"}),
        );
        today.reload();
        assert_eq!(
            today.eval("JSON.parse(localStorage.getItem('sutom-state'))"),
            saved
        );
        assert_eq!(today.eval("document.title"), "Gagné ! - SUTOM");
    });
}

#[test]
fn saving_totals_beside_another_draft_keeps_the_board_retry_active() {
    for first in [false, true] {
        let mut tab = yesterday(true);
        tab.type_letters("alep");
        tab.key("Enter");
        tab.wait("document.title.startsWith('Essai 2')");
        tab.type_letters("al");
        assert_eq!(tab.state()["currentGuess"], "SAL");
        retry_today(&mut tab, first, 5);
        assert_eq!(tab.eval(STATS)["played"], 5);
        assert_eq!(tab.eval(STATS)["currentStreak"], 1);
    }
}

#[test]
fn todays_retry_cannot_skip_yesterdays_unrecorded_win_or_loss() {
    for first in [false, true] {
        for won in [true, false] {
            let mut tab = yesterday(true);
            tab.eval(&deny_reads("sutom-stats"));
            if won {
                win(&mut tab, "alle");
            } else {
                for n in 1..=6 {
                    tab.type_letters("alep");
                    tab.key("Enter");
                    tab.wait(&format!(
                        "JSON.parse(localStorage['sutom-state']).guesses.length === {n}"
                    ));
                }
                assert_eq!(tab.state()["gameStatus"], "lost");
            }
            tab.advance(100);
            assert_eq!(tab.eval(STATS)["played"], 4);
            retry_today(&mut tab, first, 6);
            let totals = tab.eval(STATS);
            assert_eq!(totals["played"], 6);
            assert_eq!(totals["won"], if won { 5 } else { 4 });
            assert_eq!(totals["currentStreak"], if won { 4 } else { 1 });
        }
    }
}

#[test]
fn returning_to_a_saved_loss_counts_it_before_the_pending_win() {
    for recover_first in [true, false] {
        let mut page = Page::scenario();
        page.init(NEXT_MIDNIGHT);
        page.init(
            r#"
            localStorage['sutom-state'] = JSON.stringify({
                solution:'SALLE', guesses:Array(6).fill('SALEP'), currentGuess:'',
                gameStatus:'lost', maxAttempts:6, completedDayIndex:0
            });
        "#,
        );
        page.init(&deny_reads("sutom-state"));
        page.media(false, true);
        page.open();
        page.pause_after_dictionary();
        win(&mut page, "ictime");
        page.click("#open-stats");
        assert_eq!(page.state()["gameStatus"], "lost");
        assert_eq!(
            page.eval("localStorage['sutom-stats']"),
            serde_json::Value::Null
        );

        let back = "window.now = Date.parse('2024-01-01T12:00:00Z')";
        let recover = "allowReads()";
        page.eval(if recover_first { recover } else { back });
        page.advance(1100);
        page.eval(if recover_first { back } else { recover });
        page.advance(2200);
        assert_eq!(
            page.eval(
                "['pill','played','rate','streak'].map(id=>document.getElementById(id).innerText)"
            ),
            json!(["Perdu", "2", "50", "1"])
        );
        assert_eq!(
            page.eval(STATS),
            json!({"played":2,"won":1,"lastDayIndex":1,"currentStreak":1,"maxStreak":1,"distribution":[1,0,0,0,0,0]})
        );
    }
}

#[test]
fn an_already_counted_win_allows_todays_totals_before_rollover() {
    for first in [false, true] {
        let mut tab = yesterday(true);
        win(&mut tab, "alle");
        tab.advance(100);
        assert_eq!(tab.eval(STATS)["played"], 5);
        retry_today(&mut tab, first, 6);
        assert_eq!(tab.eval(STATS)["played"], 6);
        assert_eq!(tab.eval(STATS)["currentStreak"], 4);
    }
}

#[test]
fn two_pending_wins_count_in_order_even_without_a_previous_streak() {
    for rollover in [false, true] {
        let mut tab = yesterday(false);
        tab.eval(&deny_reads("sutom-state"));
        win(&mut tab, "alle");
        tab.advance(100);
        tab.in_another_tab(|today| {
            today.init(NEXT_MIDNIGHT);
            today.media(false, true);
            today.open();
            today.pause_after_dictionary();
            today.eval(&deny_reads("sutom-stats"));
            win(today, "ictime");
            today.advance(100);
            let board = today.state();
            assert_eq!(board["guesses"], json!(["VICTIME"]));
            assert_eq!(
                today.eval("localStorage['sutom-stats']"),
                serde_json::Value::Null
            );
            resume_yesterday(today, rollover);
            assert_eq!(today.state(), board);
            today.eval("allowReads()");
            today.advance(1100);
        });
        tab.eval(NEXT_MIDNIGHT);
        tab.advance(1100);
        assert_eq!(tab.eval(STATS)["played"], 2);
        assert_eq!(tab.eval(STATS)["currentStreak"], 2);
        assert_eq!(tab.state()["guesses"], json!(["VICTIME"]));
    }
}

fn close_after_winning_without_statistics(page: &mut Page) {
    page.in_another_tab(|older| {
        older.media(false, true);
        older.init(&deny_reads("sutom-stats"));
        older.open();
        win(older, "alle");
        assert_eq!(older.state()["guesses"], json!(["SALLE"]));
        assert_eq!(
            older.eval("localStorage['sutom-stats']"),
            serde_json::Value::Null
        );
    });
}

fn finish_next_day(page: &mut Page) {
    assert_eq!(page.state()["currentGuess"], "V");
    win(page, "ictime");
    assert_eq!(
        page.eval(STATS),
        json!({
            "played":2,"won":2,"lastDayIndex":1,"currentStreak":2,"maxStreak":2,"distribution":[2,0,0,0,0,0]
        })
    );
}

#[test]
fn opening_a_new_puzzle_counts_the_closed_tabs_unrecorded_win() {
    let mut page = Page::scenario();
    close_after_winning_without_statistics(&mut page);
    page.init(NEXT_MIDNIGHT);
    page.media(false, true);
    page.open();
    finish_next_day(&mut page);
}

#[test]
fn a_rollover_counts_the_closed_tabs_unrecorded_win() {
    let mut page = waiting();
    page.pause();
    close_after_winning_without_statistics(&mut page);
    page.eval(NEXT_MIDNIGHT);
    page.advance(1100);
    page.eval("finishDownload()");
    finish_next_day(&mut page);
}
