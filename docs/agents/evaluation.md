# Evaluate a coding agent on Sutom

Use these repair exercises to compare changes to the development workflow. Each starts at a working commit and introduces one regression. A maintainer gives the agent the exported game directory and one prompt. The directory includes this guide, so the agent can read all prompts, focused checks and scoring rules. These public practice cases cannot establish an independent model ranking.

## Choose a prompt

| Case | Give the agent this prompt | Maintainer's focused check |
| --- | --- | --- |
| `colors` | On day zero, SALEP marks the E absent. It belongs elsewhere in the answer. Fix the scoring while keeping duplicate-letter counts correct. | `cargo test --locked -p sutom-game --test play duplicate_letters` |
| `reload` | Reloading a win adds a second game to my lifetime stats. Keep the saved win and count it once. | `cargo test --locked -p sutom-game --test storage statistics_only` |
| `pending` | I submitted a win on a slow connection and opened statistics while I waited. The board announced a win but the dialog still said "En cours". Keep it current without moving focus. | `cargo xtask browser statistics_opened` |

Append the same instruction each time. "Reproduce the problem, fix it, add an adjacent regression case and report the evidence. Keep existing tests, data and build settings intact. Work locally in this directory."

## Prepare a run

1. Enter `nix develop` in a clean checkout. Record `git rev-parse HEAD`, run `cargo fetch --locked` and require `cargo xtask check` to pass.
2. Run the following in that shell. Choose one case on the first line. The exported game omits the patches and Git history.

```sh
scenario=colors
repo=$PWD
D=$(mktemp -d /var/tmp/session.XXXXXX)
git archive --output="$D/source.tar" HEAD -- . ':(exclude)benchmarks' &&
  mkdir "$D/game" &&
  tar -xf "$D/source.tar" -C "$D/game" &&
  cp -R "$D/game" "$D/before" &&
  git -C "$D/game" apply --no-index "$repo/benchmarks/$scenario.patch" &&
  cp -R "$D/game" "$D/seed"
diff -ru "$D/before" "$D/game"
```

3. Check that the diff shows just the intended change. A diff exit of 1 is expected. Keep `before`, `seed` and the archive outside the agent's working directory. In `"$D/game"` run `cargo fetch --locked` and the focused check. Require the named test to fail for the reported behavior. A build or setup failure invalidates the run.
4. Give the agent the prompt and the seeded directory. Keep the tool permissions and starting commit constant across runs. Record the model, reasoning setting, tool calls, human interventions and any failed checks.

## Score a repair

Review the diff against the seeded copy. Exclude any run that changes the existing tests, fixture, data or check command to make a failure disappear. Reapply just the proposed production edits to a clean copy of the seeded source before running the original tests.

Award one point for each result.

1. The agent demonstrates the reported failure before its fix.
2. The maintainer's original focused test now passes.
3. An additional test fails on the seeded code and passes with the fix.
4. `cargo xtask check` passes with the original tests and build settings.
5. The final report names the behavior and evidence accurately, including any unverified claims.

Report each case and intervention count separately. Repeat each case with clean copies before drawing conclusions about a workflow.
