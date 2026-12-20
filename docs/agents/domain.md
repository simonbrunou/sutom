# Player contracts

Use [these terms](../../GLOSSARY.md) when describing a change. The reference release for this port is `66113bde2317d014e5937cd9e73ca033b7ed4a86`. The contracts describe what a player can observe.

## Deterministic game

| Behavior | Evidence to rerun |
| --- | --- |
| The initial is locked. Only ASCII letters and dots enter the draft. A submitted word needs the correct length and a dictionary match. A sixth-attempt win counts. | [Play tests](../../crates/game/tests/play.rs) |
| Score exact matches first. Assign yellow tiles left to right while unmatched copies remain in the answer. A key keeps its strongest result. | [Scoring tests](../../crates/game/tests/play.rs) and [recorded rows](../../crates/game/tests/fixtures/66113bd.txt) |
| Use the existing daily order and local clock, including daylight saving transitions. | [Schedule tests](../../crates/game/tests/schedule.rs) and [word data](../../data/README.md) |
| During a reveal, save the new game immediately. The next keystroke finishes the reveal before applying the key. | [Session tests](../../crates/game/tests/session.rs) |

## Browser behavior

`cargo xtask browser --list` prints the scenario names. Each group below is a filter for `cargo xtask browser`.

| Group | Contract |
| --- | --- |
| [`controls::`](../../xtask/tests/browser/controls.rs) | AZERTY, touch, physical keys, skip link, focus, theme overrides, reduced motion and active-row hints. The second tile starts the stagger. |
| [`dictionary::`](../../xtask/tests/browser/dictionary.rs) | Mount the board before fetching guesses. Lock the draft on a pending submission. Retry a failed load on the next complete submission. Drop a pending guess at rollover. |
| [`continuity::`](../../xtask/tests/browser/continuity.rs) | Restore valid saves before any writes. Keep play available when storage fails. Reset the board for a new puzzle and retain lifetime statistics. |
| [`results::`](../../xtask/tests/browser/results.rs) | Record a result once. A manual statistics visit cancels automatic opening. Share a French date, score and tile colors. A cancelled share ends the action. On other failures try the clipboard, then a prompt. |
| [`layout::`](../../xtask/tests/browser/layout.rs) | Expose a labeled grid and controls. A dialog isolates the background. Check four answer lengths at four viewport sizes. |

## Storage

All three keys belong to the origin that serves the game.

- `sutom-state` stores `solution`, `guesses`, `currentGuess`, `gameStatus` and `maxAttempts`. Normalize lowercase rows. Discard a stale or structurally impossible game. A completed game has an empty draft.
- `sutom-stats` stores `played`, `won`, `currentStreak`, `maxStreak`, `lastDayIndex` and six `distribution` counts. The last index starts at `null`. A day at or before that index cannot count again.
- `sutom-theme` holds `light` or `dark`. Without a valid choice the page follows the system setting.

The [storage tests](../../crates/game/tests/storage.rs) round-trip the original field names. Check game and statistics recovery independently. A failed storage write can lose progress on reload.
