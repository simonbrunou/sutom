use crate::dom::window;
use sutom_game::{Game, Stats};
use wasm_bindgen::JsValue;

pub const STATE: &str = "sutom-state";
pub const STATS: &str = "sutom-stats";
pub const THEME: &str = "sutom-theme";

pub fn game(day: i32) -> Result<Option<Game>, JsValue> {
    Ok(read(STATE)?.and_then(|raw| Game::restore(day, &raw)))
}

pub fn load_or_start(day: i32) -> Game {
    let Ok(raw) = read(STATE) else {
        return Game::new(day);
    };
    let game = raw
        .as_deref()
        .and_then(|value| Game::restore(day, value))
        .unwrap_or_else(|| Game::new(day));
    let normalized = game.save();
    if raw.as_deref() != Some(&normalized) {
        write(STATE, &normalized);
    }
    game
}

pub fn stats() -> Result<Option<Stats>, JsValue> {
    Ok(read(STATS)?.and_then(|raw| Stats::restore(&raw)))
}

fn read(key: &str) -> Result<Option<String>, JsValue> {
    window()
        .local_storage()?
        .ok_or(JsValue::NULL)?
        .get_item(key)
}

pub fn write(key: &str, value: &str) -> bool {
    // A denied storage permission or a full quota should not interrupt play.
    window()
        .local_storage()
        .ok()
        .flatten()
        .is_some_and(|storage| storage.set_item(key, value).is_ok())
}
