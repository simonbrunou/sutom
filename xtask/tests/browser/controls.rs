use serde_json::{Value, json};
use xtask::browser::Page;

#[test]
fn first_paint_has_a_french_grid_keyboard_and_date() {
    let mut page = Page::scenario();
    page.open();
    assert_eq!(page.eval("document.title"), "Essai 1 / 6 - SUTOM");
    assert_eq!(
        page.eval("document.querySelector('time').textContent"),
        "lundi 1 janvier"
    );
    assert_eq!(
        page.eval("document.querySelectorAll('[role=row]').length"),
        6
    );
    assert_eq!(
        page.eval("document.querySelectorAll('[role=gridcell]').length"),
        30
    );
    assert_eq!(
        page.eval("document.querySelector('[role=gridcell]').ariaLabel"),
        "S, lettre donnée"
    );
    assert_eq!(
        page.eval("Array.from(document.querySelectorAll('[data-key]'), b=>b.dataset.key).join('')"),
        "AZERTYUIOPQSDFGHJKLM.WXCVBNBACKENTER"
    );
    assert_eq!(
        page.eval("JSON.parse(localStorage['sutom-state'])"),
        json!({"solution":"SALLE","guesses":[],"currentGuess":"S","gameStatus":"playing","maxAttempts":6})
    );
    page.screenshot("first-paint");
}

#[test]
fn keyboard_clicks_shortcuts_and_scored_hints() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.key("Backspace");
    page.modified_key("b", 2);
    page.click("[data-key='.']");
    page.key("Enter");
    assert_eq!(page.state()["currentGuess"], "S.");
    assert_eq!(
        page.eval("document.querySelector('#toast').textContent"),
        "Pas assez de lettres"
    );
    page.click("[data-key=BACK]");
    page.click("[data-key=A]");
    page.type_letters("lex");
    page.key("Enter");
    page.wait("document.querySelector('#toast').textContent==='Mot non reconnu'");
    assert_eq!(page.state()["guesses"], json!([]));
    page.key("Backspace");
    page.type_letters("p");
    page.click("[data-key=ENTER]");
    page.wait("document.title.startsWith('Essai 2')");
    assert_eq!(page.state()["guesses"], json!(["SALEP"]));
    assert_eq!(page.eval("Array.from(document.querySelectorAll('[data-state=placeholder]'), tile=>tile.ariaLabel)"),json!(["A, indice","L, indice"]));
    assert_eq!(
        page.eval("document.querySelector('[data-key=E]').ariaLabel"),
        "E, mal placée"
    );
    assert_eq!(
        page.eval("document.querySelector('[data-key=P]').ariaLabel"),
        "P, absente"
    );
    assert_eq!(
        page.eval("document.querySelector('.key-changed')"),
        Value::Null
    );
}

#[test]
fn theme_tracks_the_system_until_the_player_chooses_and_survives_reload() {
    let mut page = Page::scenario();
    page.media(true, false);
    page.open();
    assert_eq!(
        page.eval("document.querySelector('#theme').ariaLabel"),
        "Passer au thème clair"
    );
    page.media(false, false);
    page.wait("document.querySelector('#theme').ariaLabel === 'Passer au thème sombre'");
    assert_eq!(
        page.eval("localStorage.getItem('sutom-theme')"),
        Value::Null
    );
    page.type_letters("alle");
    page.eval("document.querySelector('#theme').focus()");
    page.key("Enter");
    assert_eq!(page.eval("localStorage.getItem('sutom-theme')"), "dark");
    assert_eq!(page.state()["currentGuess"], "SALLE");
    assert_eq!(page.state()["guesses"], json!([]));
    page.reload();
    assert_eq!(
        page.eval("getComputedStyle(document.documentElement).backgroundColor"),
        "rgb(14, 19, 33)"
    );
    assert_eq!(
        page.eval("document.querySelector('meta[name=theme-color]').content"),
        "#0e1321"
    );
    assert_eq!(page.state()["currentGuess"], "SALLE");
    page.media(true, false);
    page.click("#theme");
    page.reload();
    assert_eq!(
        page.eval("document.querySelector('meta[name=theme-color]').content"),
        "#f6f8ff"
    );
    assert_eq!(
        page.eval("getComputedStyle(document.documentElement).backgroundColor"),
        "rgb(246, 248, 255)"
    );
}

#[test]
fn rules_keep_focus_and_block_game_input_until_dismissed() {
    let mut page = Page::scenario();
    page.media(false, true);
    page.open();
    page.click("[data-action=rules]");
    assert_eq!(page.eval("document.activeElement.ariaLabel"), "Fermer");
    assert_eq!(
        page.eval("document.querySelector('[role=dialog]').innerText.includes('Le point sert')"),
        true
    );
    for key in ["s", "Tab", "Enter"] {
        page.key(key);
    }
    assert_eq!(page.state()["currentGuess"], "S");
    assert_eq!(
        page.eval("document.activeElement.ariaLabel"),
        "Règles du jeu"
    );
    page.key("Enter");
    page.key("Escape");
    assert_eq!(
        page.eval("document.activeElement.ariaLabel"),
        "Règles du jeu"
    );
    page.click("[data-action=rules]");
    page.eval("document.querySelector('[role=dialog]').click()");
    assert_eq!(
        page.eval("document.querySelector('[role=dialog]').hidden"),
        true
    );
}

#[test]
fn typing_interrupts_the_reveal_and_reloading_does_not_repeat_the_animation() {
    let mut page = Page::scenario();
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alep");
    page.key("Enter");
    page.wait("JSON.parse(localStorage['sutom-state']).guesses.length===1");
    assert_eq!(
        page.eval("document.querySelector('[data-key=A]').ariaLabel"),
        "A"
    );
    assert_eq!(
        page.eval("document.querySelectorAll('[data-state=placeholder]').length"),
        0
    );
    page.key("a");
    assert_eq!(
        page.eval("document.querySelector('[data-key=A]').ariaLabel"),
        "A, bien placée"
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.key-changed').length"),
        5
    );
    page.advance(900);
    assert_eq!(page.state()["currentGuess"], "SA");
    page.call(
        "Emulation.setVirtualTimePolicy",
        json!({"policy":"advance"}),
    );
    page.reload();
    assert_eq!(page.state()["currentGuess"], "SA");
    assert_eq!(
        page.eval("document.querySelectorAll('.key-changed,.animate').length"),
        0
    );
    assert_eq!(
        page.eval("document.querySelector('[data-key=E]').ariaLabel"),
        "E, mal placée"
    );
}

#[test]
fn changing_the_motion_preference_ends_an_active_reveal_and_clears_key_animation() {
    let mut page = Page::scenario();
    page.open();
    page.pause_after_dictionary();
    page.type_letters("alep");
    page.key("Enter");
    page.wait("JSON.parse(localStorage['sutom-state']).guesses.length===1");
    assert_eq!(page.eval("document.title"), "Essai 1 / 6 - SUTOM");
    page.media(false, true);
    page.advance(100);
    page.wait("document.title.startsWith('Essai 2')");
    assert_eq!(page.eval("document.title"), "Essai 2 / 6 - SUTOM");
    assert_eq!(
        page.eval("document.querySelectorAll('.key-changed,.animate').length"),
        0
    );
    page.type_letters("alep");
    page.key("Enter");
    assert_eq!(page.eval("document.title"), "Essai 3 / 6 - SUTOM");
    page.eval("matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change',()=>window.motionChanged=true,{once:true})");
    page.media(false, false);
    page.advance(100);
    page.wait("window.motionChanged===true");
    page.type_letters("alep");
    page.key("Enter");
    assert_eq!(page.eval("document.title"), "Essai 3 / 6 - SUTOM");
    page.advance(800);
    assert_eq!(page.eval("document.title"), "Essai 4 / 6 - SUTOM");
    assert_eq!(
        page.eval("document.querySelectorAll('.key-changed').length"),
        0
    );
}

#[test]
fn the_skip_link_moves_focus_to_the_board_and_shortcuts_and_composition_are_ignored() {
    let mut page = Page::scenario();
    page.open();
    page.key("Tab");
    assert_eq!(
        page.eval("document.activeElement.innerText"),
        "Aller au jeu"
    );
    page.key("Enter");
    page.wait("document.activeElement.id === 'game'");
    for modifier in [1, 2, 4] {
        page.modified_key("z", modifier);
    }
    page.eval(
        r#"window.dispatchEvent(new KeyboardEvent('keydown',{key:'t',isComposing:true}));
        const ignored = new KeyboardEvent('keydown',{key:'b',cancelable:true});
        ignored.preventDefault();
        window.dispatchEvent(ignored)"#,
    );
    assert_eq!(page.state()["currentGuess"], "S");
    page.key("z");
    assert_eq!(page.state()["currentGuess"], "SZ");
}

#[test]
fn physical_keys_are_uppercased_before_checking_for_one_ascii_letter() {
    let mut page = Page::scenario();
    page.init("window.now = Date.parse('2024-01-02T11:00:00Z')");
    page.media(false, true);
    page.open();
    page.type_letters("éßſ");
    assert_eq!(page.state()["currentGuess"], "VS");
    page.key("Backspace");
    page.type_letters("ıctıme");
    assert_eq!(page.state()["currentGuess"], "VICTIME");
    page.key("Enter");
    page.wait("document.title.startsWith('Gagné')");
}

#[test]
fn the_touch_keyboard_works_on_a_phone_and_releases_focus_after_a_tap() {
    let mut page = Page::scenario();
    page.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":390,"height":844,"deviceScaleFactor":2,"mobile":true}),
    );
    page.call(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true}),
    );
    page.media(true, true);
    page.open();
    page.tap("[data-key=A]");
    page.wait("JSON.parse(localStorage['sutom-state']).currentGuess==='SA'");
    assert_eq!(page.eval("document.activeElement.tagName"), "BODY");
    for key in [".", "BACK", "L", "L", "E", "ENTER"] {
        page.tap(&format!("[data-key='{key}']"));
    }
    page.wait("document.title.startsWith('Gagné')");
    assert_eq!(page.state()["guesses"], json!(["SALLE"]));
    assert_eq!(page.eval("document.activeElement.tagName"), "BODY");
}
