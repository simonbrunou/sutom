# Run a private repair trial

Start with the [exercise setup](../docs/agents/evaluation.md#prepare-a-fresh-copy). Keep the case files, grading copies and answers outside the participant's environment. Publish retired tasks as practice material.

## Calibrate the checks

Choose a fresh interaction, such as a browser response arriving while another tab changes the game. Freeze the player report, a broken seed, a plausible partial repair and a complete repair. Write three independent checks against the player contract. When possible, keep the proposed repairs hidden from the test author.

1. **Report** reproduces the player's example.
2. **Variant** changes a second condition the example leaves open.
3. **Control** protects nearby behavior that should already work.

Run each check twice on each version. Use fresh profiles for browser tests. Require this pattern before assigning any runs. Check each failure message. An unrelated assertion or an inconsistent result disqualifies the case.

| Version | Report | Variant | Control |
| --- | --- | --- | --- |
| Broken | Fail | Fail | Pass |
| Partial | Pass | Fail | Pass |
| Complete | Pass | Pass | Pass |

Rehearse on the public sharing exercises. Run `cargo xtask browser sharing::` on separate copies with [share.patch](share.patch), [revisit.patch](revisit.patch) and no patch. In [the sharing scenarios](../xtask/tests/browser/sharing.rs), use `a_late_share_failure` for the report, `returning_to_the_same_puzzle` for the variant and `a_repeated_puzzle` for the control. A date change can leave the puzzle unchanged. A clock reversal can revisit the same index with a different score.

For a scored trial, require the visible `cargo xtask check` to pass on both the private seed and the reference solution. Keep the variant and control private. If you supply a runnable report, add it only to the participant copy. Require the agent to cover a separate case.

## Assign matched runs

1. Freeze the commit, checks, prompts, success criteria, intervention rules and budgets before dispatch. Record the model and reasoning setting, tool access, fonts, browser and dependency cache. Vary one condition per pair.
2. Give each attempt a fresh context and isolated export, with no history, other solutions or grading access. Randomize which condition starts first within each task. Reverse that order on the next repetition.
3. Keep the run IDs separate from the assignment key until the executable scores are recorded. Retain the first outcome and log any retry separately. Repeat only proven setup failures under the same assignment. A timeout in the test suite still counts on the first run.

## Replay a submission

Inspect the complete diff first. The commands below accept repairs to the Rust sources in the two client crates. Reject changes to protected files before the replay. Use the same Nix shell as the export. Run submitted code in an isolated environment with disposable build outputs and no unrelated credentials.

```sh
(
  cd "$D" || exit 1
  for crate in game web
  do
    git diff --binary --no-index -- "seed/crates/$crate/src" "game/crates/$crate/src" ||
      test "$?" -eq 1 || exit 1
  done
) > "$D/production.patch"
```

Read the patch and require a nonempty production change. Use a fresh grading copy for each attempt.

```sh
cp -R "$D/seed" "$D/grade" &&
  git -C "$D/grade" apply --no-index -p2 "$D/production.patch" &&
  (cd "$D/grade" && cargo fetch --locked && cargo xtask check)
```

Keep the original suite result. For a browser case, set `case_file` to the absolute path of the maintainer's Rust integration test. Import `xtask::browser::Page` and name the three tests `report`, `variant` and `control`. Install that file only after the original suite. Run the following in the grading environment.

```sh
cp "$case_file" "$D/grade/xtask/tests/independent.rs" &&
  (cd "$D/grade" &&
    unset SUTOM_TEST_PORT &&
    cargo xtask build &&
    cargo test --locked -p xtask --features browser --test independent -- --test-threads=1)
```

For a rules case instead, copy the file to `$D/grade/crates/game/tests/independent.rs` and run `cargo test --locked -p sutom-game --test independent` in the grading copy. Require all three named tests to run and none to be ignored. Check the participant's new test in separate copies of the seed and repair.

## Decide the outcome

Score autonomous success only when the first original suite and all three independent checks pass within budget, without human assistance or weakened checks. Record assisted repairs separately. Preserve the patch, test output and [practice rubric](../docs/agents/evaluation.md#review-a-repair) for each run.

Report paired wins, losses and ties by task. Count repetitions within each task. Record interventions, tool calls and provider usage separately. When cached input is included in input or reasoning in output, count it once. Mark missing usage as unknown.

After locking scores, try one participant's tests against the other repairs. Keep new failures separate from the original scores. Reproduce them on a clean copy before adding a regression. If all repairs pass, freeze a harder set of interactions for a separate comparison.
