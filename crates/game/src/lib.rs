//! Sutom's game rules, saved games and daily puzzle sequence.

mod puzzle;
pub use puzzle::{GuessList, answer, day_index};

mod game;
pub use game::{ATTEMPTS, FinishRecovery, Game, Reject, Status};

mod feedback;
pub use feedback::{Feedback, Mark, Tile};

mod stats;
pub use stats::{Stats, StatsHistory};

mod session;
pub use session::{Change, Key, REVEAL_DURATION_MS, REVEAL_STAGGER_MS, Session};
