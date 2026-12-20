# Forgejo issues

Use [simonbrunou/sutom on Forgejo](https://git.sbrn.eu/simonbrunou/sutom/issues) for issues and specifications. `origin` points to Forgejo in the maintainer's checkout. GitHub is a mirror. Exclude Renovate's Dependency Dashboard from triage.

Use the `forgejo-issues` skill for issue writes on `git.sbrn.eu`. Read its PRs and CI section for PR operations. In a linked worktree, name the repository explicitly. The head can have no upstream.

## Write a reproducible task

1. Describe the starting state, player action, observed result and required result. Use a day index and typed guesses for game bugs. Add the timezone, clock, viewport or saved JSON when relevant. Use synthetic data.
2. Name the applicable [contract](domain.md), the focused test that fails today and the behavior that must stay unchanged. Mark a case [ready for an agent](triage-labels.md) when its inputs and acceptance criteria are clear.
3. Link blockers on Forgejo. After a fix, report what failed before, what passed after and which user-visible paths you exercised.

## Maps

A `wayfinder:map` issue holds notes, decisions, open questions and a checklist of child tickets. Start each child with `Part of #<parent>` and apply `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling` or `wayfinder:task`. Use the skill's Wayfinder procedure for claims, blocking links and the next available ticket.

**PRs as a request surface: no.** Keep feature requests in issues.
