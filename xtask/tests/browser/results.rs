use serde_json::{Value, json};
use xtask::browser::Page;

#[test]
fn win_updates_statistics_once_and_traps_focus_across_both_controls() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(
        page.eval("document.querySelector('.end strong').innerText"),
        "SALLE en 1 essai"
    );
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats'])"),
        json!({"played":1,"won":1,"currentStreak":1,"maxStreak":1,"lastDayIndex":0,"distribution":[1,0,0,0,0,0]})
    );
    page.click(".end [data-action=stats]");
    assert_eq!(page.eval("document.activeElement.ariaLabel"), "Fermer");
    assert_eq!(
        page.eval("document.querySelector('.dist-bar-today').innerText"),
        "1"
    );
    assert_eq!(
        page.eval("document.querySelector('.countdown-value').innerText"),
        "12:00:00"
    );
    page.modified_key("Tab", 8);
    assert_eq!(page.eval("document.activeElement.innerText"), "Partager");
    page.key("Tab");
    assert_eq!(page.eval("document.activeElement.ariaLabel"), "Fermer");
    page.key("Escape");
    assert_eq!(
        page.eval("document.activeElement.innerText"),
        "Voir mes statistiques"
    );
    page.reload();
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-stats']).played"),
        1
    );
    assert_eq!(page.eval("document.querySelector('.animate')"), Value::Null);
}

#[test]
fn statistics_round_the_win_rate_and_the_distribution_to_the_nearest_percent() {
    let mut page = Page::scenario();
    page.init(
        r#"
        localStorage['sutom-stats'] = JSON.stringify({
            played: 400, won: 230, lastDayIndex: -1, maxStreak: 7, currentStreak: 0,
            distribution: [200, 29, 1, 0, 0, 0]
        });
    "#,
    );
    page.open();
    page.click("header [data-action=stats]");
    assert_eq!(page.eval("document.querySelector('#rate').innerText"), "58");
    assert_eq!(
        page.eval("Array.from(document.querySelectorAll('.dist-bar'), b => b.style.width)"),
        json!(["100%", "15%", "1%", "0%", "0%", "0%"])
    );
}

#[test]
fn the_win_reveal_precedes_confetti_and_automatic_statistics() {
    let mut page = Page::scenario();
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("JSON.parse(localStorage['sutom-state']).gameStatus==='won'");
    assert_eq!(page.eval("document.title"), "Essai 1 / 6 - SUTOM");
    assert_eq!(
        page.eval("getComputedStyle(document.querySelector('[role=gridcell]')).animationName"),
        "none"
    );
    assert_eq!(
        page.eval(
            "getComputedStyle(document.querySelectorAll('[role=gridcell]')[4]).animationDelay"
        ),
        "0.315s"
    );
    page.advance(650);
    assert_eq!(page.eval("document.querySelector('.end').hidden"), true);
    page.advance(150);
    assert_eq!(page.eval("document.title"), "Gagné ! - SUTOM");
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        "Génial !"
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.confetti-piece').length"),
        60
    );
    page.advance(1800);
    assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    page.advance(200);
    assert_eq!(page.eval("document.querySelector('#modal').hidden"), false);
    assert_eq!(
        page.eval("document.querySelector('#modal-title').textContent"),
        "Statistiques"
    );
    page.advance(2200);
    assert_eq!(
        page.eval("document.querySelector('#confetti').hidden"),
        true
    );
}

#[test]
fn either_statistics_button_cancels_the_scheduled_open() {
    for selector in ["header [data-action=stats]", ".end [data-action=stats]"] {
        let mut page = Page::scenario();
        page.open();
        page.pause_after_dictionary();
        page.type_letters("alle");
        page.key("Enter");
        page.wait("JSON.parse(localStorage['sutom-state']).gameStatus==='won'");
        if selector.starts_with('.') {
            page.advance(800);
        }
        page.click(selector);
        assert_eq!(page.eval("document.querySelector('#modal').hidden"), false);
        page.key("Escape");
        page.advance(4000);
        assert_eq!(page.eval("document.querySelector('#modal').hidden"), true);
    }
}

#[test]
fn six_misses_show_the_word_but_only_share_feedback() {
    let mut page = Page::scenario();
    page.init(
        r#"
        navigator.share = async ({text}) => window.shared = text;
        navigator.vibrate = pattern => window.vibration = pattern;
    "#,
    );
    page.media(true, true);
    page.open();
    for attempt in 1..=6 {
        page.type_letters("alep");
        page.key("Enter");
        page.wait(&format!(
            "JSON.parse(localStorage['sutom-state']).guesses.length === {attempt}"
        ));
    }
    page.wait("document.querySelector('#toast').innerText === 'Le mot était : SALLE'");
    assert_eq!(page.eval("window.vibration"), json!([100, 50, 100]));
    assert_eq!(
        page.eval("document.querySelector('#result').innerText"),
        "Le mot du jour était SALLE"
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.confetti-piece').length"),
        0
    );
    page.click(".end [data-action=stats]");
    assert_eq!(
        page.eval("document.querySelector('#summary').innerText"),
        "SALLE"
    );
    assert_eq!(
        page.eval("document.querySelector('#pill').innerText"),
        "Perdu"
    );
    assert_eq!(page.eval("document.querySelector('#rate').innerText"), "0");
    assert_eq!(
        page.eval("document.querySelectorAll('.dist-bar-today').length"),
        0
    );
    page.click("#share");
    assert_eq!(
        page.eval("window.shared"),
        format!(
            "SUTOM - 1 janvier 2024\nX/6\n\n{}",
            ["🟦🟦🟦🟡⬛"; 6].join("\n")
        )
    );
}

#[test]
fn an_early_copy_confirmation_survives_the_win_announcement() {
    for reduced in [true, false] {
        let mut page = Page::scenario();
        page.init(
            r#"
            navigator.share = undefined;
            Object.defineProperty(navigator, 'clipboard', {
                value: {writeText: async text => { window.copied = text; }}
            });
        "#,
        );
        page.media(false, reduced);
        page.open();
        page.pause_after_dictionary();
        page.type_letters("alle");
        page.key("Enter");
        page.wait("JSON.parse(localStorage['sutom-state']).gameStatus === 'won'");
        if !reduced {
            page.click("header [data-action=stats]");
            page.key("Escape");
        }
        page.click(".share-link");
        assert_eq!(
            page.eval("window.copied"),
            "SUTOM - 1 janvier 2024\n1/6\n\n🟦🟦🟦🟦🟦"
        );
        page.advance(900);
        assert_eq!(
            page.eval("document.querySelector('#toast').innerText"),
            "Copié dans le presse-papier",
            "reduced motion = {reduced}"
        );
    }
}

#[test]
fn sharing_respects_cancellation_and_falls_back_to_copy_or_prompt() {
    let mut page = Page::scenario();
    page.init(r#"
        Object.defineProperty(navigator,'clipboard',{value:{writeText: async text => window.copied=text}});
        window.prompt = (...args) => window.prompted=args;
        navigator.share = async () => { window.invoked=true; throw new DOMException('Cancelled','AbortError'); };
        navigator.vibrate = () => { throw new Error('Vibration disabled'); };
    "#);
    page.media(false, true);
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alle");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
    page.advance(100);
    assert_eq!(
        page.eval("document.querySelector('#toast').innerText"),
        "Génial !"
    );
    page.click(".share-link");
    assert_eq!(
        page.eval("[window.invoked,window.copied,window.prompted]"),
        json!([true, null, null])
    );
    page.eval("navigator.share = async () => { throw Error('unavailable'); }");
    let share = "SUTOM - 1 janvier 2024\n1/6\n\n🟦🟦🟦🟦🟦";
    page.click(".share-link");
    page.wait("document.querySelector('#toast').innerText === 'Copié dans le presse-papier'");
    assert_eq!(page.eval("window.copied"), share);
    page.eval(
        "navigator.share=undefined; navigator.clipboard.writeText=() => { throw Error('denied') }",
    );
    page.click(".share-link");
    assert_eq!(
        page.eval("window.prompted"),
        json!(["Copiez ce texte :", share])
    );
}
