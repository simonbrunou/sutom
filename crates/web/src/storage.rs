use crate::dom::window;
use sutom_game::{Game, Stats, StatsHistory};
use wasm_bindgen::JsValue;

pub const STATE: &str = "sutom-state";
pub const STATS: &str = "sutom-stats";
pub const THEME: &str = "sutom-theme";

#[derive(Default)]
pub struct BoardStore {
    legacy: Option<DatedBoard>,
}

struct DatedBoard {
    original: String,
    dated: String,
}

impl BoardStore {
    pub fn read(&mut self, day: i32, stats: &mut StatsHistory) -> Result<Option<String>, JsValue> {
        let Some(raw) = read(STATE)? else {
            self.legacy = None;
            return Ok(None);
        };
        if let Some(legacy) = &self.legacy
            && raw == legacy.original
        {
            stats.recover_game(&legacy.dated, day);
            return Ok(Some(legacy.dated.clone()));
        }
        self.legacy = stats.recover_game(&raw, day).map(|dated| DatedBoard {
            original: raw.clone(),
            dated,
        });
        Ok(Some(raw))
    }
}

pub fn load_or_start(
    day: i32,
    state: Result<Option<String>, JsValue>,
    stats: &StatsHistory,
) -> Game {
    let game = stats
        .restore_game(day, state.as_ref().ok().and_then(|raw| raw.as_deref()))
        .unwrap_or_else(|| Game::new(day));
    if let Ok(raw) = state {
        let normalized = stats.save_game(&game);
        if raw.as_deref() != Some(&normalized) {
            write(STATE, &normalized);
        }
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
