use crate::dom::window;
use sutom_game::{Game, Stats};

pub const STATE: &str = "sutom-state";
pub const STATS: &str = "sutom-stats";
pub const THEME: &str = "sutom-theme";

pub fn game(day: i32) -> Option<Game> {
    read(STATE).and_then(|raw| Game::restore(day, &raw))
}

pub fn stats() -> Option<Stats> {
    read(STATS).and_then(|raw| Stats::restore(&raw))
}

pub fn read(key: &str) -> Option<String> {
    window().local_storage().ok()??.get_item(key).ok()?
}

pub fn write(key: &str, value: &str) {
    // A denied storage permission or a full quota should not interrupt play.
    if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.set_item(key, value);
    }
}
