use super::NEXT_MIDNIGHT;
use serde_json::json;
use xtask::browser::Page;

const OFFLINE: &str = "Dictionnaire indisponible, rechargez la page";

pub(super) fn waiting() -> Page {
    let mut page = Page::scenario();
    page.media(false, true);
    page.init(
        r#"
        const download = window.fetch;
        window.requests = 0;
        window.fetch = (...args) => {
            if (!String(args[0]).endsWith('/valid-guesses.txt')) return download(...args);
            window.requests++;
            window.mounted = document.querySelectorAll('[role=gridcell]').length;
            return new Promise((resolve,reject) => {
                window.finishDownload = () => resolve(download(...args));
                window.networkError = () => reject(new TypeError('offline'));
                window.reply = (status,body) => resolve(new Response(body,{status}));
            });
        };
    "#,
    );
    page.open();
    page.wait("window.requests === 1");
    assert_eq!(page.eval("window.mounted"), 30);
    page
}

#[test]
fn a_delayed_dictionary_finishes_before_the_test_clock_stops() {
    let mut page = waiting();
    page.type_letters("alle");
    page.key("Enter");
    page.eval("requestAnimationFrame(finishDownload)");
    page.pause_after_dictionary();
    assert_eq!(
        page.eval(
            "performance.getEntriesByType('resource').filter(r=>r.name.endsWith('/valid-guesses.txt')).map(r=>r.decodedBodySize)"
        ),
        json!([include_bytes!("../../../data/valid-guesses.txt").len()])
    );
    page.wait("document.title.startsWith('Gagné')");
}

#[test]
fn the_board_accepts_input_before_download_but_a_pending_submission_locks_the_row() {
    let mut page = waiting();
    page.type_letters("alep");
    page.key("Enter");
    page.key("Backspace");
    page.type_letters("x");
    page.key("Enter");
    assert_eq!(page.eval("window.requests"), 1);
    assert_eq!(page.state()["currentGuess"], "SALEP");
    assert_eq!(page.state()["guesses"], json!([]));
    page.eval("finishDownload()");
    page.wait("document.title.startsWith('Essai 2')");
    assert_eq!(page.state()["guesses"], json!(["SALEP"]));
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(page.eval("window.requests"), 1);
}

#[test]
fn retry_after_network_error_bad_status_and_truncated_body_keeps_the_guess() {
    let mut page = waiting();
    page.type_letters("alle");
    for (i, failure) in [
        "networkError()",
        "reply(503,'SALLE')",
        "reply(200,'<html>not a dictionary</html>')",
        "reply(200,'SALLE')",
    ]
    .iter()
    .enumerate()
    {
        page.key("Enter");
        page.wait(&format!("window.requests === {}", i + 1));
        page.eval(failure);
        page.wait(&format!(
            "document.querySelector('#toast').innerText === {OFFLINE:?}"
        ));
        assert_eq!(page.state()["currentGuess"], "SALLE");
        assert_eq!(page.state()["guesses"], json!([]));
        page.key("Backspace");
        page.key("Enter");
        assert_eq!(
            page.eval("document.querySelector('#toast').textContent"),
            "Pas assez de lettres"
        );
        page.key("e");
    }
    page.key("Enter");
    page.wait("window.requests === 5");
    page.eval("finishDownload()");
    page.wait("document.title.startsWith('Gagné')");
}

#[test]
fn a_guess_waiting_at_midnight_is_not_scored_against_the_new_word() {
    let mut page = waiting();
    page.type_letters("alle");
    page.key("Enter");
    page.eval(&format!("{NEXT_MIDNIGHT}; finishDownload()"));
    page.wait("document.querySelector('time').textContent === 'mardi 2 janvier'");
    assert_eq!(page.state()["solution"], "VICTIME");
    assert_eq!(page.state()["currentGuess"], "V");
    assert_eq!(page.state()["guesses"], json!([]));
    assert_eq!(
        page.eval("document.querySelectorAll('[role=gridcell]').length"),
        42
    );
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        ""
    );
    page.type_letters("ictime");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).lastDayIndex"),
        1
    );
    assert_eq!(page.eval("window.requests"), 1);
}

#[test]
fn the_guess_list_is_absent_from_the_initial_responses_including_the_wasm() {
    // Hold the app's fetch. A separate preload would still reach the browser.
    let mut page = waiting();
    page.wait("document.readyState === 'complete'");
    page.eval("document.fonts.ready.then(()=>true)");
    let urls =
        page.eval("performance.getEntriesByType('resource').map(e=>new URL(e.name).pathname)");
    let paths = urls
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect::<Vec<_>>();
    for file in ["game.css", "sutom.js", "sutom_bg.wasm"] {
        assert!(
            paths.iter().any(|url| url.ends_with(file)),
            "{file} missing in {paths:?}"
        );
    }
    assert!(
        !paths.iter().any(|url| url.ends_with("valid-guesses.txt")),
        "unexpected preload in {paths:?}"
    );
    // Capture the list before the probe adds requests. In a parallel replay
    // on loopback, four responses arrived and the fifth timed out.
    let startup =
        page.eval("[location.href,...performance.getEntriesByType('resource').map(e=>e.name)]");
    for url in startup.as_array().unwrap() {
        let response = page.eval(&format!(
            r#"download({url}).then(async r=>[r.ok,(await r.text()).includes('ABACULE')])"#
        ));
        assert_eq!(
            response,
            json!([true, false]),
            "expected a readable startup response without the guess-only word at {url}"
        );
    }
    let list = page.eval(
        r#"download(document.body.dataset.dictionary).then(async response=>{
        const words=await response.text();
        return [response.status,words.split('\n').includes('ABACULE'),words.length];
    })"#,
    );
    assert_eq!(
        list,
        json!([
            200,
            true,
            include_bytes!("../../../data/valid-guesses.txt").len()
        ])
    );
}

#[test]
fn statistics_opened_during_a_pending_guess_show_the_result_when_it_arrives() {
    let mut page = waiting();
    page.type_letters("alle");
    page.key("Enter");
    page.click("header [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#pill').innerText"),
        "En cours"
    );
    page.eval("finishDownload()");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(
        page.eval("document.querySelector('#pill').innerText"),
        "Gagné"
    );
    assert_eq!(
        page.eval("document.querySelector('#played').innerText"),
        "1"
    );
    assert_eq!(page.eval("document.activeElement.ariaLabel"), "Fermer");
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        ""
    );
}

#[test]
fn an_unavailable_fetch_on_startup_only_retries_after_a_complete_guess() {
    let mut page = Page::scenario();
    page.init(
        r#"
        const realFetch=window.fetch;
        window.requests=0;
        window.fetch=(...args)=>{
            if (String(args[0]).endsWith('/valid-guesses.txt') && ++window.requests===1) {
                throw new TypeError('Fetch disabled');
            }
            return realFetch(...args);
        };
    "#,
    );
    page.media(false, true);
    page.open();
    page.wait("window.requests === 1");
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        ""
    );
    page.key("Enter");
    assert_eq!(page.eval("window.requests"), 1);
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(page.eval("window.requests"), 2);
}
