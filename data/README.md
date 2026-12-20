# Words and artwork

## Word lists

Keep both files in alphabetical order with one uppercase ASCII word per line. `dictionary.txt` supplies the answers. Its historical four-letter entries stay in the file but do not enter the game. `valid-guesses.txt` supplies the accepted guesses. It ships as a separate file.

The [schedule](../crates/game/src/puzzle.rs) uses Fisher-Yates with Mulberry32 and seed `0x05070705`. A change to the pool size can move every answer. A change to the guess list alone leaves the schedule intact.

The puzzle number is the floor of elapsed milliseconds between local midnight on 1 January 2024 and today's local midnight, divided by 86,400,000. In Paris, 29 and 30 March 2026 both use index 818. The index jumps from 1027 to 1029 on 26 October. Changing to calendar-day subtraction would change players' words.

## Check a proposed change

1. Run `cargo test --locked -p sutom-game --test schedule`. The [reference fixture](../crates/game/tests/fixtures/66113bd.txt) records the shuffled answer, an accepted guess and its marks for each day, starting at zero. At `66113bd` we picked the first valid word of the same length and initial other than the answer and ran `evaluateGuess`. The marks are `c` for correct, `m` for misplaced and `a` for absent.
2. Investigate the first differing day with `cargo xtask replay DAY WORD`. Preserve the reference fixture during routine edits. A deliberate migration should record the reason, first affected day and impact on in-progress games.
3. For an intentional guess-list edit, inspect the diff before updating the expected count and SHA-256 in [the schedule test](../crates/game/tests/schedule.rs). Run `cargo xtask browser dictionary::`. It checks the startup responses for `ABACULE`, a word unique to the guess list. If the word moves or disappears, pick another guess-only word and update both tests.

## Artwork

Edit [the favicon](../static/favicon.svg) or [the social card](../site/social.html). Run `cargo xtask artwork`. Inspect the three PNGs in `target/artwork/` against their counterparts in `static/` and replace only intended changes. The DM Sans files and license in `site/fonts/` came from `@fontsource-variable/dm-sans` 5.3.1.
