use crate::dom::{attr, by_id, child, document, show, text};
use sutom_game::{ATTEMPTS, Game, Mark, REVEAL_DURATION_MS, REVEAL_STAGGER_MS, Session, Status};
use web_sys::Element;

struct Row {
    element: Element,
    progress: Element,
    cells: Vec<Element>,
}

pub struct Board {
    rows: Vec<Row>,
    keys: Vec<(char, Element)>,
}

impl Board {
    pub fn new(width: usize) -> Self {
        attr(
            &by_id("app"),
            "style",
            &format!(
                "--letters:{width};--reveal-stagger:{REVEAL_STAGGER_MS}ms;--reveal-duration:{REVEAL_DURATION_MS}ms"
            ),
        );
        let board = by_id("game");
        let progress = by_id("progress");
        board.set_text_content(None);
        progress.set_text_content(None);
        let mut rows = Vec::new();
        for index in 0..ATTEMPTS {
            let element = child(&board, "div", "row");
            attr(&element, "role", "row");
            attr(&element, "aria-label", &format!("Essai {}", index + 1));
            let cells = (0..width)
                .map(|i| {
                    let cell = child(&element, "div", "tile");
                    attr(&cell, "role", "gridcell");
                    attr(&cell, "aria-roledescription", "lettre");
                    attr(&cell, "style", &format!("--index:{i}"));
                    cell
                })
                .collect();
            rows.push(Row {
                element,
                progress: child(&progress, "i", ""),
                cells,
            });
        }
        Self {
            rows,
            keys: keyboard(),
        }
    }

    pub fn paint(&self, session: &Session) {
        let game = session.game();
        let displayed = session.displayed();
        let count = displayed.guesses().len();
        let playing = displayed.status() == Status::Playing;
        let revealing = game.guesses().len() > count;
        let scored = game.feedback();
        let previous = revealing.then(|| displayed.feedback());
        let feedback = previous.as_ref().unwrap_or(&scored);
        for (i, row) in self.rows.iter().enumerate() {
            let current = playing && i == count;
            attr(
                &row.progress,
                "class",
                if i < count {
                    "done"
                } else if current {
                    "next"
                } else {
                    ""
                },
            );
            for (j, cell) in row.cells.iter().enumerate() {
                if let Some(tiles) = scored.rows.get(i) {
                    let tile = &tiles[j];
                    let (state, label) = mark_text(tile.mark);
                    let class = if current && revealing {
                        "tile animate"
                    } else {
                        "tile"
                    };
                    paint_cell(cell, class, Some(tile.letter), state, label);
                } else if current {
                    paint_draft(cell, game.draft(), j, feedback.hints[j]);
                } else {
                    paint_cell(cell, "tile", None, "empty", "");
                }
            }
        }
        for (key, button) in &self.keys {
            let mut class = "key".to_owned();
            let mut label = key.to_string();
            if let Some(&mark) = feedback.keys.get(key) {
                let (state, description) = mark_text(mark);
                class.push_str(&format!(" key-{state}"));
                label.push_str(&format!(", {description}"));
            }
            if session.key_changed(*key) {
                class.push_str(" key-changed");
            }
            attr(button, "class", &class);
            attr(button, "aria-label", &label);
        }
        paint_result(displayed);
    }

    pub fn shake(&self, index: Option<usize>) {
        for (i, row) in self.rows.iter().enumerate() {
            attr(
                &row.element,
                "class",
                if index == Some(i) { "row shake" } else { "row" },
            );
        }
    }
}

fn paint_draft(cell: &Element, draft: &str, index: usize, hint: Option<char>) {
    let class = if index == draft.len() {
        "tile active cursor"
    } else {
        "tile active"
    };
    let letter = draft.as_bytes().get(index).copied().map(char::from);
    let (state, label) = if index == 0 {
        ("initial", "lettre donnée")
    } else if letter.is_some() {
        ("tbd", "en attente")
    } else if hint.is_some() {
        ("placeholder", "indice")
    } else {
        ("empty", "")
    };
    paint_cell(cell, class, letter.or(hint), state, label);
}

fn paint_cell(cell: &Element, class: &str, letter: Option<char>, state: &str, description: &str) {
    attr(cell, "class", class);
    attr(cell, "data-state", state);
    if let Some(c) = letter {
        text(cell, &c.to_string());
        attr(cell, "aria-label", &format!("{c}, {description}"));
    } else {
        text(cell, "");
        attr(cell, "aria-label", "Vide");
    }
}

fn mark_text(mark: Mark) -> (&'static str, &'static str) {
    match mark {
        Mark::Correct => ("correct", "bien placée"),
        Mark::Misplaced => ("misplaced", "mal placée"),
        Mark::Absent => ("absent", "absente"),
    }
}

fn keyboard() -> Vec<(char, Element)> {
    let keyboard = by_id("keyboard");
    keyboard.set_text_content(None);
    let mut keys = Vec::new();
    for letters in ["AZERTYUIOP", "QSDFGHJKLM", ".WXCVBN"] {
        let row = child(&keyboard, "div", "keyboard-row");
        for key in letters.chars() {
            let button = child(&row, "button", "key");
            attr(&button, "data-key", &key.to_string());
            text(&button, &key.to_string());
            if key == '.' {
                attr(&button, "aria-label", "Point");
            } else {
                keys.push((key, button));
            }
        }
        if letters.starts_with('.') {
            for (key, symbol, label, class) in [
                ("BACK", "⌫", "Effacer", "key key-wide"),
                ("ENTER", "✓", "Valider", "key key-wide key-enter"),
            ] {
                let button = child(&row, "button", class);
                attr(&button, "data-key", key);
                attr(&button, "aria-label", label);
                text(&button, symbol);
            }
        }
    }
    keys
}

pub fn attempts(game: &Game) -> String {
    let n = game.guesses().len();
    format!("{n} essai{}", if n == 1 { "" } else { "s" })
}

fn paint_result(game: &Game) {
    let status = game.status();
    let title = match status {
        Status::Playing => format!("Essai {} / {ATTEMPTS}", game.guesses().len() + 1),
        Status::Won => "Gagné !".to_owned(),
        Status::Lost => "Perdu".to_owned(),
    };
    text(&by_id("attempt"), &title);
    document().set_title(&format!("{title} - SUTOM"));
    show("keyboard", status == Status::Playing);
    show("end", status != Status::Playing);
    let word = game.solution();
    let result = match status {
        Status::Won => format!("{word} en {}", attempts(game)),
        Status::Lost => format!("Le mot du jour était {word}"),
        Status::Playing => String::new(),
    };
    text(&by_id("result"), &result);
}
