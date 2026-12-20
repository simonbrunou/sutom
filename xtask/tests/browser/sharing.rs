use super::NEXT_MIDNIGHT;
use serde_json::json;
use xtask::browser::Page;

fn completed(time: &str, attempts: &[&str]) -> Page {
    let mut page = Page::scenario();
    page.media(false, true);
    page.init(&format!("window.now = Date.parse('{time}')"));
    page.init(
        r#"
        window.actions = [];
        navigator.share = ({text}) => new Promise((_, reject) => {
            actions.push('share');
            window.shared = text;
            window.failShare = () => reject(Error('unavailable'));
        });
        Object.defineProperty(navigator, 'clipboard', {value: {
            writeText: text => new Promise((resolve, reject) => {
                actions.push('copy');
                window.copied = text;
                window.finishCopy = resolve;
                window.failCopy = () => reject(Error('denied'));
            })
        }});
        window.prompt = () => { actions.push('prompt'); return null; };
    "#,
    );
    page.open();
    page.pause();
    // Completing a real game settles the dictionary download before any clock change.
    for (i, letters) in attempts.iter().enumerate() {
        page.type_letters(letters);
        page.key("Enter");
        page.wait(&format!(
            "JSON.parse(localStorage['sutom-state']).guesses.length === {}",
            i + 1
        ));
    }
    page.advance(2100);
    assert_eq!(
        page.eval("document.querySelector('#pill').innerText"),
        "Gagné"
    );
    page
}

fn january_win() -> Page {
    completed("2024-01-01T22:59:59Z", &["alle"])
}

#[test]
fn a_share_click_after_midnight_checks_the_puzzle_before_the_next_tick() {
    let mut page = january_win();
    page.eval(NEXT_MIDNIGHT);
    page.click("#share");
    assert_eq!(page.eval("window.actions"), json!([]));
    assert_eq!(page.state()["solution"], "VICTIME");
}

#[test]
fn a_late_share_failure_cannot_start_a_copy_for_yesterday() {
    for tick in [false, true] {
        let mut page = january_win();
        page.key("Escape");
        page.click(".share-link");
        assert_eq!(page.eval("window.actions"), json!(["share"]));
        page.eval(NEXT_MIDNIGHT);
        if tick {
            page.advance(1100);
        }
        page.eval("failShare()");
        assert_eq!(
            page.eval("window.actions"),
            json!(["share"]),
            "tick = {tick}"
        );
        assert_eq!(page.state()["solution"], "VICTIME");
    }
}

#[test]
fn returning_to_the_same_puzzle_and_winning_again_cannot_revive_a_share() {
    let mut page = completed("2024-01-01T22:59:59Z", &["alep", "alle"]);
    page.click("#share");
    assert_eq!(page.eval("window.shared.split('\\n')[1]"), "2/6");
    page.eval(NEXT_MIDNIGHT);
    page.advance(1100);
    assert_eq!(page.state()["solution"], "VICTIME");
    page.eval("window.now -= 1000");
    page.advance(1100);
    page.key("Escape");
    page.type_letters("alle");
    page.key("Enter");
    assert_eq!(page.state()["guesses"], json!(["SALLE"]));
    page.eval("failShare()");
    assert_eq!(page.eval("window.actions"), json!(["share"]));
}

fn copy_across_midnight(tick: bool) -> Page {
    let mut page = january_win();
    page.click("#share");
    page.eval("failShare()");
    assert_eq!(page.eval("window.actions"), json!(["share", "copy"]));
    page.eval(NEXT_MIDNIGHT);
    if tick {
        page.advance(1100);
        assert_eq!(page.state()["solution"], "VICTIME");
    }
    page
}

#[test]
fn a_late_clipboard_success_cannot_confirm_on_the_next_puzzle() {
    for tick in [false, true] {
        let mut page = copy_across_midnight(tick);
        page.eval("finishCopy()");
        page.advance(10);
        assert_eq!(
            page.eval("document.querySelector('#toast').textContent"),
            "",
            "tick = {tick}"
        );
        assert_eq!(page.state()["solution"], "VICTIME");
    }
}

#[test]
fn a_late_clipboard_failure_cannot_prompt_on_the_next_puzzle() {
    for tick in [false, true] {
        let mut page = copy_across_midnight(tick);
        page.eval("failCopy()");
        page.advance(10);
        assert_eq!(
            page.eval("window.actions"),
            json!(["share", "copy"]),
            "tick = {tick}"
        );
        assert_eq!(page.state()["solution"], "VICTIME");
    }
}

#[test]
fn a_repeated_puzzle_keeps_the_date_of_the_original_share() {
    let mut page = completed("2026-03-29T21:59:59Z", &["anche"]);
    page.click("#share");
    page.eval("window.now = Date.parse('2026-03-29T22:00:00Z')");
    page.advance(1100);
    assert_eq!(page.state()["solution"], "MANCHE");
    page.eval("failShare()");
    assert_eq!(
        page.eval("window.copied"),
        "SUTOM - 29 mars 2026\n1/6\n\n🟦🟦🟦🟦🟦🟦"
    );
    page.eval("finishCopy()");
    assert_eq!(
        page.eval("document.querySelector('#toast').innerText"),
        "Copié dans le presse-papier"
    );
}
