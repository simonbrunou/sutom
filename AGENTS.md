# Working on Sutom

Start in the repository root. In a fresh checkout run `nix develop . -c cargo fetch --locked`. The commands below assume `nix develop` or direnv. For a single command outside the shell, prefix it with `nix develop . -c`.

## Choose a starting point

| Change | Read first | Focused check |
| --- | --- | --- |
| Rules, scoring or saves | `crates/game/src/` and [player contracts](docs/agents/domain.md) | `cargo test --locked -p sutom-game` |
| Word lists or puzzle dates | [Word data](data/README.md) | `cargo test --locked -p sutom-game --test schedule` |
| Input, dialogs, accessibility or timing | `crates/web/src/` and `xtask/tests/browser/` | `cargo xtask browser --list` |
| Conflicting tabs, midnight or delayed sharing | [Player contracts](docs/agents/domain.md#storage) and the affected browser scenario | `cargo xtask browser tabs::` or `cargo xtask browser sharing::` |
| Results saved out of order | [Storage](docs/agents/domain.md#storage) and [rollback](docs/adr/0001-rust-client.md#compatibility) | `cargo xtask browser recovery::` |
| Layout, fonts or artwork | `site/` and [word data and artwork](data/README.md) | `cargo xtask browser layout::` |
| Build, dependencies or deployment | `xtask/src/build.rs` and [release guide](docs/agents/release.md) | `cargo xtask check` and [the local image test](docs/agents/release.md#test-a-local-image) |

Use the [glossary](GLOSSARY.md) for product terms. Revisit [the Rust client decision](docs/adr/0001-rust-client.md) before changing a crate boundary. For Forgejo tasks, read [issue tracking](docs/agents/issue-tracker.md) and [triage labels](docs/agents/triage-labels.md).

## Change one behavior at a time

1. Name the expected player action and result. Reproduce a bug before editing. For a rules change, `cargo xtask replay 0 SALEP SALLE` prints a fixed game as JSON.
2. Add a regression test at the narrowest public interface. Cover a nearby case beyond any supplied example. Keep browser APIs out of `sutom-game`. For timing bugs, control the order of the events and check both orders. See [browser tests](docs/agents/domain.md#browser-behavior).
3. Make the change and rerun that case. Preserve the recorded word order, save keys and French feedback unless the request changes them. Treat fixture changes as product changes.
4. Run `cargo fmt --all` and `cargo xtask check`. For UI work, inspect the affected view with `cargo xtask serve` or the captures under `target/browser/`. Edit source files, never `build/` or `target/`.
5. Report the behavior, the named checks and any untested paths. When several agents work together, give each separate files and one owner for integration and the final check.

When preparing a coding exercise or comparing workflows, use the [evaluation guide](docs/agents/evaluation.md).

## Review

Paste this paragraph into each review brief.

> Keep the author's checkout unchanged. Review the committed diff at the supplied SHA. Make mutation checks only in a separate checkout of that SHA reserved for you. Run `nix develop . -c cargo fetch --locked` there before testing. Use `nix develop . -c cargo test --locked -p sutom-game` for rules or `nix develop . -c cargo xtask browser FILTER` for a browser regression. Keep notes and logs in your own `mktemp -d /var/tmp/review.XXXXXX` directory. Distinguish source inspection from a reproduced failure and name the check that demonstrates it.

## Merge authority

Agents may merge their own PR without asking once all three conditions hold.

1. The `code-review` skill or `pr-review-toolkit:code-reviewer` reviewed the diff. Fix every real finding except cosmetic nits as defined in the global agent rules.
2. CI passed on the pushed SHA.
3. Immediately before merging, run `git fetch origin`. Require `git merge-tree --write-tree origin/main <pushed SHA>` to exit 0.

A conflict-free branch may be behind `main`. On a conflict, merge `origin/main` into the branch, resolve it, fetch locked dependencies, rerun `cargo xtask check`, push and check all three conditions again.

The owner accepts the production deployment triggered by a merge. [Check main CI and the deployment](docs/agents/release.md#after-merge) after every merge.
