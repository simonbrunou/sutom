use crate::board::attempts;
use crate::dom::{attr, by_id, child, document, show, text};
use sutom_game::{Game, Stats, Status};
use wasm_bindgen::{JsCast, UnwrapThrowExt};
use web_sys::{HtmlElement, KeyboardEvent};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Rules,
    Stats,
}

#[derive(Default)]
pub struct Dialog {
    panel: Option<Panel>,
    trigger: Option<HtmlElement>,
}

impl Dialog {
    pub fn is_open(&self) -> bool {
        self.panel.is_some()
    }

    pub fn refresh(&self, game: &Game, stats: &Stats) {
        if self.panel == Some(Panel::Stats) {
            if game.status() == Status::Playing
                && document().active_element() == Some(by_id("share"))
            {
                focus("close");
            }
            paint_stats(game, stats);
        }
    }

    pub fn open(&mut self, panel: Panel) {
        if self.is_open() {
            return;
        }
        self.trigger = document()
            .active_element()
            .and_then(|el| el.dyn_into().ok());
        self.panel = Some(panel);
        let rules = panel == Panel::Rules;
        text(
            &by_id("modal-title"),
            if rules {
                "Comment jouer"
            } else {
                "Statistiques"
            },
        );
        show("rules", rules);
        show("stats", !rules);
        show("modal", true);
        by_id("panel").set_scroll_top(0);
        focus("close");
        set_background_inert(true);
    }

    pub fn close(&mut self) {
        let panel = self.panel.take();
        set_background_inert(false);
        show("modal", false);
        if let Some(trigger) = self.trigger.take().filter(|el| el.offset_width() > 0) {
            let _ = trigger.focus();
        } else if panel == Some(Panel::Stats) {
            // The previous puzzle's result buttons disappear at rollover.
            focus("open-stats");
        }
    }

    pub fn keydown(&mut self, event: &KeyboardEvent) {
        match event.key().as_str() {
            "Escape" => {
                event.prevent_default();
                self.close();
            }
            "Tab" => {
                let buttons = by_id("panel").query_selector_all("button").unwrap_throw();
                let mut visible = (0..buttons.length())
                    .filter_map(|i| buttons.item(i))
                    .map(|node| node.unchecked_into::<HtmlElement>())
                    .filter(|button| button.offset_width() > 0);
                if let Some(first) = visible.next() {
                    let last = visible.next_back().unwrap_or_else(|| first.clone());
                    let (edge, next) = if event.shift_key() {
                        (first, last)
                    } else {
                        (last, first)
                    };
                    if document().active_element().is_some_and(|el| el == *edge) {
                        event.prevent_default();
                        let _ = next.focus();
                    }
                }
            }
            _ => {}
        }
    }
}

fn focus(id: &str) {
    let _ = by_id(id).unchecked_into::<HtmlElement>().focus();
}

fn set_background_inert(inert: bool) {
    for id in ["app", "skip"] {
        by_id(id).unchecked_into::<HtmlElement>().set_inert(inert);
    }
}

pub fn paint_stats(game: &Game, stats: &Stats) {
    let count = game.guesses().len();
    let status = game.status();
    let won = status == Status::Won;
    let finished = status != Status::Playing;
    show("headline", finished);
    show("share", finished);
    if finished {
        text(
            &by_id("stats-title"),
            if won { "Bravo !" } else { "Le mot était" },
        );
        let summary = by_id("summary");
        summary.set_class_name(if won { "stats-subtitle" } else { "stats-word" });
        let result = if won {
            format!("Trouvé en {}", attempts(game))
        } else {
            game.solution().to_owned()
        };
        text(&summary, &result);
    }
    let (class, label) = match status {
        Status::Playing => ("result-playing", "En cours"),
        Status::Won => ("result-win", "Gagné"),
        Status::Lost => ("result-loss", "Perdu"),
    };
    let pill = by_id("pill");
    pill.set_class_name(&format!("result-pill {class}"));
    text(&pill, label);
    text(&by_id("tries"), &count.to_string());
    text(&by_id("letters"), &game.solution().len().to_string());
    text(&by_id("played"), &stats.played().to_string());
    text(&by_id("rate"), &stats.win_percent().to_string());
    text(&by_id("streak"), &stats.current_streak().to_string());
    text(&by_id("best"), &stats.max_streak().to_string());
    show("emoji", count > 0);
    let emoji = by_id("emoji");
    emoji.set_text_content(None);
    for line in game.feedback().emoji_rows() {
        text(&child(&emoji, "div", "emoji-line"), &line);
    }
    show("distribution", stats.played() > 0);
    let bars = by_id("bars");
    bars.set_text_content(None);
    for (i, (wins, percent)) in stats.distribution_bars().enumerate() {
        let row = child(&bars, "div", "dist-row");
        text(&child(&row, "span", "dist-index"), &(i + 1).to_string());
        let track = child(&row, "div", "dist-bar-track");
        let class = if won && count == i + 1 {
            "dist-bar dist-bar-today"
        } else {
            "dist-bar"
        };
        let bar = child(&track, "div", class);
        attr(&bar, "style", &format!("width:{percent}%"));
        text(&child(&bar, "span", "dist-count"), &wins.to_string());
    }
}
