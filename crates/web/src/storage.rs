use crate::dom::window;
use sutom_game::{Game, Stats, Status};
use wasm_bindgen::JsValue;

pub const STATE: &str = "sutom-state";
pub const STATS: &str = "sutom-stats";
pub const THEME: &str = "sutom-theme";

#[derive(Default)]
pub struct Boards {
    // If the quota was full during upgrade, the same undated board must
    // keep its assigned date even when the clock changes before retry.
    upgrade: Option<(String, String)>,
}

impl Boards {
    pub fn read(&mut self) -> Result<Option<String>, JsValue> {
        let raw = read(STATE)?;
        if let Some((original, dated)) = self.upgrade.take()
            && raw.as_ref() == Some(&original)
        {
            if !write(STATE, &dated) {
                self.upgrade = Some((original, dated.clone()));
            }
            return Ok(Some(dated));
        }
        Ok(raw)
    }

    pub fn load_or_start(&mut self, day: i32, state: Result<Option<String>, JsValue>) -> Game {
        let Ok(raw) = state else {
            return Game::new(day);
        };
        let game = raw
            .as_deref()
            .and_then(|value| Game::restore(day, value))
            .unwrap_or_else(|| Game::new(day));
        self.normalize(&game, raw.as_deref());
        game
    }

    pub fn normalize(&mut self, game: &Game, raw: Option<&str>) {
        let normalized = game.save();
        if raw != Some(&normalized)
            && !write(STATE, &normalized)
            && game.status() != Status::Playing
            && let Some(original) = raw
        {
            self.upgrade = Some((original.to_owned(), normalized));
        }
    }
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
