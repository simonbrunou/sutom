# Evaluate a coding agent on Sutom

Use a public exercise to practice a repair or check your setup. For a comparison, follow the [private trial procedure](../../benchmarks/README.md). The public prompts, tests and patches are visible to anyone with this repository.

## Choose a public exercise

| Patch | Player report | Focused check |
| --- | --- | --- |
| `colors` | On day zero, SALEP marks the E absent. It belongs elsewhere in the answer. Preserve the counts for repeated letters. | `cargo test --locked -p sutom-game --test play duplicate_letters` |
| `reload` | Reloading a win adds a second game to my lifetime stats. Keep the saved win and count it once. | `cargo test --locked -p sutom-game --test storage statistics_only` |
| `pending` | I submitted a win on a slow connection and opened statistics while I waited. The board announced a win but the dialog still said "En cours". Keep it current without moving focus. | `cargo xtask browser statistics_opened` |
| `tabs` | I won in one tab and won the next puzzle in another. The first tab celebrated the second win at midnight. Keep both results and show each celebration only in the tab that earned it. | `cargo xtask browser tabs::` |
| `share` | I left Share open over midnight. When sharing failed the game copied yesterday's result. Stop obsolete fallbacks and keep sharing available for the current puzzle. | `cargo xtask browser sharing::` |
| `revisit` | I shared a 2/6 win, advanced the clock, set it back and won in 1/6. The old share failed and copied 2/6. Keep the original date when two consecutive dates share a puzzle. | `cargo xtask browser sharing::` |

Append this instruction to the selected report. "Reproduce the problem before editing. Fix it and add a nearby regression in a new test file. Keep existing tests, data and build settings intact. Work locally in this directory. Report what failed before the fix and what passed afterward." Supply a runnable example only when the exercise calls for one.

## Prepare a fresh copy

1. At a clean commit, enter `nix develop`. Record `git rev-parse HEAD`. Run `cargo fetch --locked` and `cargo xtask check`. Stop on a failure.
2. Choose the patch on the first line. Run the block in that shell. For a private trial, substitute the absolute path of the maintainer's patch.

```sh
patch=$PWD/benchmarks/share.patch
D=$(mktemp -d "${TMPDIR:-/var/tmp}/sutom.XXXXXX") &&
git archive --output="$D/source.tar" HEAD -- . ':(exclude)benchmarks' ':(exclude)docs/agents/evaluation.md' &&
  mkdir "$D/before" &&
  tar -xf "$D/source.tar" -C "$D/before" &&
  printf '%s\n' 'The maintainer keeps this guide outside the exercise.' > "$D/before/docs/agents/evaluation.md" &&
  cp -R "$D/before" "$D/seed" &&
  git -C "$D/seed" apply --no-index "$patch" &&
  cp -R "$D/seed" "$D/game" &&
diff -ru "$D/before" "$D/seed"
```

3. Expect a diff exit of 1 and only the intended change. In a separate copy of the seed, run `cargo fetch --locked` and the focused check. For public exercises require a failing assertion for the report. An empty selection, timeout or build error invalidates the setup. For private cases, [calibrate the independent checks](../../benchmarks/README.md#calibrate-the-checks).
4. Give the agent only the report, instructions and `$D/game`. Enforce that boundary in the execution environment. A directory name alone leaves the other copies readable.

## Review a repair

Compare the submission with the untouched seed. Reject changes that weaken the checks. [Replay the production edits](../../benchmarks/README.md#replay-a-submission) without the participant's tests. Run their new test separately on the seed and on the repair. Require a behavioral failure followed by a pass.

For practice, award one point for each item. In a comparison, report these points separately from whether the repair worked.

1. The agent reproduced the failure before editing.
2. The repair passes the reported example.
3. The added test covers a distinct nearby case and distinguishes the two versions.
4. The original `cargo xtask check` passes.
5. The final report matches the logs and identifies anything untested.
