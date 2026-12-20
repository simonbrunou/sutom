use super::{continuity::deny_reads, tabs::win};
use serde_json::{Value, json};
use xtask::browser::Page;

const DAY_ZERO: &str = "window.now = Date.parse('2024-01-01T11:00:00Z')";
const DAY_ONE: &str = "window.now = Date.parse('2024-01-02T11:00:00Z')";
const DAY_TWO: &str = "window.now = Date.parse('2024-01-03T11:00:00Z')";
const STATS: &str = "JSON.parse(localStorage['sutom-stats'] || 'null')";

fn open(page: &mut Page) {
    page.media(false, true);
    page.open();
    page.pause_after_dictionary();
}

fn reload_board(page: &mut Page) {
    page.call(
        "Emulation.setVirtualTimePolicy",
        json!({"policy":"advance"}),
    );
    page.reload();
    page.pause_after_dictionary();
}

#[test]
fn an_undated_loss_counts_once_when_the_same_word_returns() {
    for (read_first, full) in [(false, false), (true, false), (true, true)] {
        let mut page = Page::scenario();
        page.init(
            r#"
            window.now = Date.parse('2030-12-11T11:00:00Z');
            localStorage['sutom-state'] = JSON.stringify({
                solution:'SALLE', guesses:Array(6).fill('SALEP'), currentGuess:'',
                gameStatus:'lost', maxAttempts:6
            });
        "#,
        );
        page.init(&deny_reads("sutom-state"));
        open(&mut page);
        win(&mut page, "alle");
        assert_eq!(page.state()["gameStatus"], "lost");
        assert_eq!(page.eval(STATS), Value::Null);

        page.eval("allowReads()");
        if full {
            page.eval(r#"
                const set = Storage.prototype.setItem;
                Storage.prototype.setItem = () => { throw new DOMException('Full', 'QuotaExceededError'); };
                window.freeSpace = () => { Storage.prototype.setItem = set; };
            "#);
        }
        if read_first {
            page.advance(1100);
        }
        page.eval(DAY_ZERO);
        if full {
            assert_eq!(page.eval(STATS), Value::Null);
            assert!(page.state().get("completedDayIndex").is_none());
            page.eval("freeSpace()");
        }
        page.advance(2200);
        let stats = page.eval(STATS);
        assert_eq!(stats["lastDayIndex"], 2536);
        // A legacy board belongs to the matching day on the first successful read.
        let expected = if read_first {
            json!([1, 0])
        } else {
            json!([2, 1])
        };
        assert_eq!(json!([stats["played"], stats["won"]]), expected);
    }
}

fn leave_day_one_unrecorded(page: &mut Page) {
    page.in_another_tab(|other| {
        other.init(DAY_ONE);
        other.init(&deny_reads("sutom-stats"));
        open(other);
        win(other, "ictime");
        assert_eq!(other.state()["completedDayIndex"], 1);
        assert_eq!(other.eval(STATS), Value::Null);
    });
}

fn check_day_two(page: &mut Page, expected: u32) {
    assert_eq!(page.state()["solution"], "ARGENT");
    win(page, "rgent");
    page.click("#open-stats");
    assert_eq!(
        page.eval(STATS),
        json!({"played":expected, "won":expected, "currentStreak":expected,
               "maxStreak":expected, "lastDayIndex":2, "distribution":[expected,0,0,0,0,0]})
    );
    assert_eq!(
        page.eval("document.getElementById('streak').innerText"),
        expected.to_string()
    );
}

#[test]
fn a_backward_rollover_keeps_the_later_win_until_its_day_passes() {
    for read_first in [false, true] {
        let mut page = Page::scenario();
        open(&mut page);
        page.eval(DAY_ONE);
        page.advance(1100);
        leave_day_one_unrecorded(&mut page);
        if read_first {
            page.click("#open-stats");
            page.key("Escape");
            assert_eq!(page.eval(STATS)["played"], 1);
        }
        page.eval(DAY_ZERO);
        page.advance(1100);
        assert_eq!(page.state()["currentGuess"], "S");
        if !read_first {
            assert_eq!(page.eval(STATS), Value::Null);
        }
        page.eval(DAY_TWO);
        page.advance(1100);
        check_day_two(&mut page, 2);
    }
}

#[test]
fn playing_an_earlier_day_and_reloading_preserves_both_wins() {
    for reload in [false, true] {
        let mut page = Page::scenario();
        leave_day_one_unrecorded(&mut page);
        open(&mut page);
        assert_eq!(page.eval(STATS), Value::Null);
        win(&mut page, "alle");
        assert_eq!(page.eval(STATS)["lastDayIndex"], 0);
        assert_eq!(page.eval(STATS)["played"], 1);
        if reload {
            reload_board(&mut page);
            assert_eq!(page.state()["guesses"], json!(["SALLE"]));
        }
        page.eval(DAY_TWO);
        page.advance(1100);
        check_day_two(&mut page, 3);
    }
}

#[test]
fn the_draft_and_valid_results_survive_a_damaged_guess_and_reload() {
    let mut page = Page::scenario();
    open(&mut page);
    page.eval(
        r#"
        const win = {solution:'VICTIME', guesses:['VICTIME'], currentGuess:'',
            gameStatus:'won', maxAttempts:6, completedDayIndex:1};
        const damaged = {...win, solution:'PREMIERE', completedDayIndex:3,
            guesses:['P' + String.fromCharCode(0xd800) + 'REMIER']};
        const loss = {...win, solution:'ARGENT', guesses:Array(6).fill('ABSENT'),
            gameStatus:'lost', completedDayIndex:2};
        localStorage.setItem('sutom-state', JSON.stringify({
            solution:'SALLE', guesses:[], currentGuess:'SA', gameStatus:'playing',
            maxAttempts:6, unrecordedResults:[win, damaged, loss]
        }));
        "#,
    );
    reload_board(&mut page);
    let board = page.state();
    assert_eq!(board["currentGuess"], "SA");
    let results = &board["unrecordedResults"];
    assert_eq!(results[0]["completedDayIndex"], 1);
    assert_eq!(results[1]["completedDayIndex"], 2);
    assert_eq!(results.as_array().unwrap().len(), 2);
    reload_board(&mut page);
    assert_eq!(page.state(), board);
    assert_eq!(page.eval(STATS), Value::Null);

    page.eval("window.now = Date.parse('2024-01-04T11:00:00Z')");
    page.advance(1100);
    assert_eq!(
        page.eval(STATS),
        json!({"played":2, "won":1, "currentStreak":0, "maxStreak":1,
               "lastDayIndex":2, "distribution":[1,0,0,0,0,0]})
    );
}

#[test]
fn a_second_tab_restores_the_displaced_win_on_its_own_day() {
    let mut page = Page::scenario();
    leave_day_one_unrecorded(&mut page);
    open(&mut page);
    page.type_letters("a");
    assert_eq!(page.state()["currentGuess"], "SA");
    page.in_another_tab(|other| {
        other.init(DAY_ONE);
        open(other);
        assert_eq!(other.state()["guesses"], json!(["VICTIME"]));
        assert_eq!(other.eval("document.title"), "Gagné ! - SUTOM");
        assert_eq!(other.eval(STATS)["played"], 1);
        assert_eq!(other.eval(STATS)["lastDayIndex"], 1);
    });
    page.eval(DAY_TWO);
    page.advance(1100);
    check_day_two(&mut page, 2);
}

#[test]
fn an_open_tab_checks_displaced_results_before_editing_its_draft() {
    let mut page = Page::scenario();
    page.init(DAY_ONE);
    open(&mut page);
    leave_day_one_unrecorded(&mut page);
    page.in_another_tab(|earlier| {
        open(earlier);
        earlier.type_letters("a");
    });
    let earlier = page.state();
    assert_eq!(earlier["currentGuess"], "SA");
    page.key("i");
    assert_eq!(page.state(), earlier);
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    assert_eq!(page.eval(STATS)["played"], 1);
    let totals = page.eval(STATS);
    reload_board(&mut page);
    assert_eq!(page.state()["guesses"], json!(["VICTIME"]));
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    assert_eq!(page.eval(STATS), totals);
}

#[test]
fn a_displaced_loss_overrides_a_provisional_win_without_replacing_the_other_draft() {
    let mut page = Page::scenario();
    page.init(DAY_ONE);
    let denial = page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source":deny_reads("sutom-state")}),
    );
    open(&mut page);
    page.call("Page.removeScriptToEvaluateOnNewDocument", denial);
    win(&mut page, "ictime");
    page.in_another_tab(|earlier| {
        earlier.init(
            r#"
            localStorage['sutom-state'] = JSON.stringify({
                solution:'VICTIME', guesses:Array(6).fill('VILLAGE'), currentGuess:'',
                gameStatus:'lost', maxAttempts:6, completedDayIndex:1
            });
        "#,
        );
        open(earlier);
        earlier.type_letters("a");
    });
    let draft = page.state();
    assert_eq!(draft["currentGuess"], "SA");
    page.eval("allowReads()");
    page.advance(1100);
    assert_eq!(page.eval("document.title"), "Perdu - SUTOM");
    assert_eq!(page.eval(STATS)["won"], 0);
    assert_eq!(page.state(), draft);
    let totals = page.eval(STATS);
    reload_board(&mut page);
    assert_eq!(page.state()["guesses"], json!(vec!["VILLAGE"; 6]));
    assert_eq!(page.eval("document.title"), "Perdu - SUTOM");
    assert_eq!(page.eval(STATS), totals);
}
