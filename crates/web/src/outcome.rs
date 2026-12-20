use crate::dom::{attr, by_id, child, show};
use crate::{App, Toast, platform, update};
use gloo_timers::callback::Timeout;
use js_sys::Math::random;
use sutom_game::{ATTEMPTS, Status};

const PRAISE: [&str; ATTEMPTS] = [
    "Génial !",
    "Magnifique !",
    "Superbe !",
    "Bien joué !",
    "De justesse !",
    "Ouf !",
];

impl App {
    pub fn schedule_outcome(&mut self, reveal_ms: u32) {
        // Clear any draft error. A copy confirmation after submission takes
        // precedence over the delayed result message.
        self.timers.toast = None;
        Self::clear_toast();
        self.timers.outcome = Some(self.puzzle_timer(reveal_ms, App::announce));
        self.timers.auto_stats = Some(self.puzzle_timer(reveal_ms + 2000, |app| {
            if !app.dialog.is_open() {
                app.open_stats();
            }
        }));
    }

    pub fn puzzle_timer(&self, ms: u32, fire: fn(&mut App)) -> Timeout {
        let generation = self.puzzle_generation;
        Timeout::new(ms, move || {
            update(|app| {
                if app.refresh_and_check_puzzle(generation) {
                    fire(app);
                }
            })
        })
    }

    fn announce(&mut self) {
        let show_message = !self.dialog.is_open() && self.timers.toast.is_none();
        let game = self.session.game();
        match game.status() {
            Status::Won => {
                if show_message {
                    self.toast(PRAISE[game.guesses().len() - 1], Toast::Success, 1800);
                }
                confetti();
                self.timers.confetti = Some(Timeout::new(4200, clear_confetti));
                platform::vibrate(&[40, 50, 40, 50, 80]);
            }
            Status::Lost => {
                if show_message {
                    self.toast(
                        &format!("Le mot était : {}", game.solution()),
                        Toast::Error,
                        1800,
                    );
                }
                platform::vibrate(&[100, 50, 100]);
            }
            Status::Playing => {}
        }
    }
}

fn confetti() {
    let container = by_id("confetti");
    for i in 0..60 {
        let color = ["accent", "highlight", "misplaced"][i % 3];
        let size = 6.0 + (random() * 6.0).floor();
        let style = format!(
            "left:{}%;background:var(--{color});width:{size}px;height:{}px;animation-delay:{}s;animation-duration:{}s;transform:rotate({}deg)",
            random() * 100.0,
            size * 1.6,
            random() * 0.6,
            2.2 + random() * 1.6,
            (random() * 360.0).floor()
        );
        attr(
            &child(&container, "span", "confetti-piece"),
            "style",
            &style,
        );
    }
    show("confetti", true);
}

pub fn clear_confetti() {
    show("confetti", false);
    by_id("confetti").set_text_content(None);
}
