# 1. Run the game in Rust in the browser

Accepted for the rewrite of `66113bd`.

## Decision

Keep one static site. Compile `sutom-web` to `wasm32-unknown-unknown`. Use `wasm-bindgen` and `web-sys` to update a small, fixed DOM. Serve the result with Caddy.

- `sutom-game` owns the rules, day calculation, feedback, session transitions and JSON formats. It takes local midnight timestamps and dictionary results as inputs. Native tests can play a whole game without a browser.
- `sutom-web` owns the clock, DOM, storage, network and timers. It reads a saved game before writing the first state. It keeps existing tile nodes during play so a keystroke does not restart every animation.
- `xtask` builds the static files, serves previews and drives Chromium. It can replay the same rules as the browser. The browser build has no dependency on this crate.

## Why this split

The game has one screen and no shared server state. Server rendering would add a production process. A UI framework would manage a small grid and a fixed keyboard at the cost of another rendering model. Direct browser bindings leave us responsible for focus, timing and cleanup. The browser tests cover those responsibilities.

The initial WebAssembly module includes the answer pool. A separate request loads the larger guess list after the board mounts. This keeps typing available during a slow download. A player can inspect the client to find the answer. Sutom is a casual puzzle with local statistics.

## Compatibility

Use [the player contracts](../agents/domain.md) when changing behavior. A change to the epoch, clock arithmetic, shuffle or answer pool affects existing games. A new storage format needs a migration and a rollback plan.

Completed boards add an optional `completedDayIndex` to `sutom-state`. Answers repeat, so the word alone cannot date a win or loss when two tabs recover out of order. Statistics and storage keys stay unchanged.

When a different board displaces a dated finish that the totals do not yet cover, store that finish in `unrecordedResults` alongside the active draft or result. Keep the dated rows and their outcome together in the same write. Counting a later day immediately would prevent an earlier puzzle from counting. Holding the rows only in memory would lose them on reload.

On upgrade, read a matching undated board as before. When rewriting a completed board for today's puzzle, include today's index. Treat an absent array as empty. Validate each displaced game independently and ignore entries without a valid completion date.

To roll back, serve the previous build. Release `6cb26b7` drops both optional fields on rewrite. The active rows and recorded totals survive. The board loses its date and any displaced results still awaiting their turn. Check both directions with a draft, a win and a loss on the same origin. Include a draft and a win with a displaced result when testing rollback.
