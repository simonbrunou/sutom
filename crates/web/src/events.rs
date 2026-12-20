use crate::dom::window;
use crate::{App, Panel, update};
use gloo_events::{EventListener, EventListenerOptions};
use gloo_timers::callback::Interval;
use sutom_game::Key;
use wasm_bindgen::{JsCast, UnwrapThrowExt};
use web_sys::{Element, HtmlButtonElement, KeyboardEvent, MouseEvent};

// This page has one lifetime. Install a fixed set of listeners, including for
// elements that are recreated when the next puzzle has a different length.
pub fn install() {
    let window = window();
    EventListener::new_with_options(
        &window,
        "keydown",
        EventListenerOptions::enable_prevent_default(),
        |event| keydown(event.unchecked_ref()),
    )
    .forget();
    EventListener::new(&window, "click", |event| click(event.unchecked_ref())).forget();
    watch("(prefers-color-scheme: dark)", crate::theme::system_changed);
    watch("(prefers-reduced-motion: reduce)", |reduced| {
        update(|app| app.motion(reduced))
    });
    Interval::new(1_000, || update(App::tick)).forget();
}

fn watch(query: &str, apply: fn(bool)) {
    if let Ok(Some(media)) = window().match_media(query) {
        apply(media.matches());
        EventListener::new(&media, "change", move |event| {
            let media = event
                .target()
                .unwrap_throw()
                .unchecked_into::<web_sys::MediaQueryList>();
            apply(media.matches());
        })
        .forget();
    }
}

fn keydown(event: &KeyboardEvent) {
    if update(|app| app.dialog.is_open()) {
        update(|app| app.dialog.keydown(event));
        return;
    }
    if event.default_prevented()
        || event.is_composing()
        || event.ctrl_key()
        || event.alt_key()
        || event.meta_key()
    {
        return;
    }
    let Some(key) = parse_key(&event.key()) else {
        return;
    };
    if key == Key::Enter
        && event
            .target()
            .and_then(|el| el.dyn_into::<Element>().ok())
            .is_some_and(|el| el.id() == "skip")
    {
        return;
    }
    if let Some(button) = event
        .target()
        .and_then(|el| el.dyn_into::<HtmlButtonElement>().ok())
    {
        if key == Key::Enter {
            return;
        }
        let _ = button.blur();
    }
    event.prevent_default();
    update(|app| app.press(key));
}

fn parse_key(value: &str) -> Option<Key> {
    match value.to_uppercase().as_str() {
        "ENTER" => Some(Key::Enter),
        "BACKSPACE" | "BACK" => Some(Key::Erase),
        "." => Some(Key::Letter('.')),
        s if s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase() => {
            Some(Key::Letter(s.as_bytes()[0] as char))
        }
        _ => None,
    }
}

fn click(event: &MouseEvent) {
    let Some(target) = event.target().and_then(|el| el.dyn_into::<Element>().ok()) else {
        return;
    };
    if target.id() == "modal" {
        update(|app| app.dialog.close());
        return;
    }
    let Some(button) = target.closest("button").unwrap_throw() else {
        return;
    };
    match button.get_attribute("data-action").as_deref() {
        Some("theme") => crate::theme::toggle(),
        Some("rules") => update(|app| app.dialog.open(Panel::Rules)),
        Some("stats") => update(|app| {
            app.sync_game();
            app.open_stats();
        }),
        Some("share") => {
            let date = crate::Clock::now().share_date;
            if let Some(text) = update(|app| app.session.game().share_text(&date)) {
                crate::platform::share(text);
            }
        }
        Some("close") => update(|app| app.dialog.close()),
        _ => {}
    }
    if let Some(key) = button
        .get_attribute("data-key")
        .as_deref()
        .and_then(parse_key)
    {
        if event.detail() > 0 {
            let _ = button.unchecked_ref::<HtmlButtonElement>().blur();
        }
        update(|app| app.press(key));
    }
}
