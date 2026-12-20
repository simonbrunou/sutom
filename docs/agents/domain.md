# Player contracts

Use [these terms](../../GLOSSARY.md) when describing a change. The reference release for this port is `66113bde2317d014e5937cd9e73ca033b7ed4a86`. The contracts describe what a player can observe.

## Deterministic game

| Behavior | Evidence to rerun |
| --- | --- |
| The initial is locked. Only ASCII letters and dots enter the draft. A submitted word needs the correct length and a dictionary match. A sixth-attempt win counts. | [Play tests](../../crates/game/tests/play.rs) |
| Score exact matches first. Assign yellow tiles left to right while unmatched copies remain in the answer. A key keeps its strongest result. | [Scoring tests](../../crates/game/tests/play.rs) and [recorded rows](../../crates/game/tests/fixtures/66113bd.txt) |
| Use the existing daily order and local clock, including daylight saving transitions. | [Schedule tests](../../crates/game/tests/schedule.rs) and [word data](../../data/README.md) |
| During a reveal, save the new game immediately. The next keystroke finishes the reveal before applying the key. | [Session tests](../../crates/game/tests/session.rs) |
| Round win rates and relative bar widths to the nearest whole percent. Round exact halves up. A player with 29 wins in 200 games sees 15%. | [Storage tests](../../crates/game/tests/storage.rs) and [statistics scenarios](../../xtask/tests/browser/results.rs) |

## Browser behavior

`cargo xtask browser --list` prints the scenario names. Each group below is a filter for `cargo xtask browser`. [Page](../../xtask/src/browser.rs) starts a clean Chromium profile. Use `Page::scenario()` for a fixed Paris clock and `in_another_tab` for a second clock with shared storage.

After `page.open()`, use `page.pause_after_dictionary()` to wait for the full guess list before pausing timers. To test a pending download, start with [`waiting()`](../../xtask/tests/browser/dictionary.rs), call `page.pause()` and release the response with `page.eval("finishDownload()")` when the test needs it.

Set `window.now` to change the date and call `page.advance(ms)` to run timers. Network responses can still arrive while timers are paused. Wait for the observable result of one action before testing the next, unless their order is the behavior under test.

| Group | Contract |
| --- | --- |
| [`controls::`](../../xtask/tests/browser/controls.rs) | AZERTY, touch, physical keys, skip link, focus, theme overrides, reduced motion and active-row hints. The second tile starts the stagger. |
| [`dictionary::`](../../xtask/tests/browser/dictionary.rs) | Mount the board before fetching guesses. Lock the draft on a pending submission. Retry a failed load on the next complete submission. Drop a pending guess at rollover. |
| [`driver::`](../../xtask/tests/browser/driver.rs) | When the first argument to `console.error` is an error or a string, the Chromium driver prints it to standard error. |
| [`continuity::`](../../xtask/tests/browser/continuity.rs) | Read each save before writing its key. Keep play available when storage fails. If Share disappears at midnight while focused, move focus to Close. Return to the header statistics button when the original trigger is hidden. |
| [`tabs::`](../../xtask/tests/browser/tabs.rs) | Keep a saved win or loss when an older tab acts. Refresh open statistics without replaying the result. Preserve the guess list, lifetime totals and a draft already started for the next puzzle. |
| [`recovery::`](../../xtask/tests/browser/recovery.rs) | Count an earlier saved finish before today's result even if the earlier tab closed. Retry an unsaved board independently of its statistics. |
| [`clock::`](../../xtask/tests/browser/clock.rs) | Count an undated result once when an answer repeats. Keep a displaced win or loss across a backward clock change, a reload and play in another tab. |
| [`results::`](../../xtask/tests/browser/results.rs) | Record a result once. Opening statistics cancels an already scheduled visit. A win still waiting for the dictionary schedules its visit when the result arrives. A late win message must leave a copy confirmation visible. |
| [`sharing::`](../../xtask/tests/browser/sharing.rs) | Share the French date at the click, the score and tile colors. Cancellation stops sharing. Other failures try the clipboard, then a prompt. A puzzle change stops further copies, prompts and confirmations, even after a return to the same index. A repeated index at the spring clock change keeps the share valid. |
| [`layout::`](../../xtask/tests/browser/layout.rs) | Expose a labeled grid and controls. A dialog isolates the background. Check four answer lengths at four viewport sizes. |
| [`package::`](../../xtask/tests/browser/package.rs) | Check the status, media type and content of the home page, WebAssembly, dictionary and French 404. See [the image test](release.md#test-a-local-image) to exercise Caddy. |

## Storage

All three keys belong to the origin that serves the game.

- `sutom-state` stores `solution`, `guesses`, `currentGuess`, `gameStatus` and `maxAttempts`. Normalize lowercase rows. A completed game has an empty draft. New wins and losses also store `completedDayIndex`. Validate the answer and rows for that index. Never restore a dated result as today's game on a different index, even if the answer repeats.
- `sutom-stats` stores `played`, `won`, `currentStreak`, `maxStreak`, `lastDayIndex` and six `distribution` counts. The last index starts at `null`. A day at or before that index cannot count again.
- `sutom-theme` holds `light` or `dark`. Without a valid choice the page follows the system setting.

The [storage tests](../../crates/game/tests/storage.rs) round-trip the original field names. Check game and statistics recovery independently.

A playing tab checks for a completed save before it handles a game key, processes a dictionary response or opens statistics. It also checks while a dialog is open. Treat a valid result like a reload. Drop any pending submission and reveal, use the newer totals and record the result only if needed. On a new day index, restore any matching save before starting a fresh game.

If the browser refuses a game or statistics read, skip the corresponding write. Keep playing and show the result in that tab. A local finish stays provisional while the tab cannot check the saved board. Check the saved game before replacing it at rollover.

On recovery, keep a share in progress if the saved result has the same puzzle and guesses. Adopt a different win or loss for this puzzle and cancel obsolete callbacks. A retry can replace a missing or invalid save or a draft for this puzzle.

If a retry finds a valid board for another puzzle, leave that board intact. Keep retrying the local board even if its statistics have reached storage. Saving the totals does not confirm the board.

Before replacing a board at startup or rollover, check for a completed game whose statistics may still be missing. Count it before any later pending result, even if the clock has moved back before both games. A saved result takes priority over a pending result for the same day.

If the clock moves back before a dated finish reaches the totals, keep that finish in the optional `unrecordedResults` array of `sutom-state` when writing a different board. Count the result when its day arrives, when the clock moves past it or before counting a later pending finish.

Restore the saved rows on their day even if another tab has already counted the result. Once the tab sees saved totals that cover that day, omit the entry on the next board write. The array keeps no permanent history.

An [undated save](../adr/0001-rust-client.md#compatibility) that matches today's answer belongs to today, even if the same word appears in the pending results. Keep that date in this tab while the stored board stays unchanged. A different answer can correct a matching pending result but cannot establish a missing date.

Retry pending results and refresh open statistics on clock ticks. When statistics become readable again, count only the unsaved results after the saved `lastDayIndex`. A `null` index can accompany existing totals. The next successful statistics write includes the recovered results.

These checks protect results visible in storage. An earlier result held only in another tab's memory can be lost when a later day reaches the totals first. Two unfinished drafts can still replace each other. Simultaneous reads and writes across tabs are not atomic. A failed write can lose progress on reload. A clipboard request already sent to the browser can still complete.
