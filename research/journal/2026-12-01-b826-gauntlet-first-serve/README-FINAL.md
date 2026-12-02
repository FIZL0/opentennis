# B826 — Gauntlet Setup's Offbeat Rules: First serve shows 1P by default, and Random draws the court

## What changed

- Before, the First serve box showed Random by default, though a gauntlet run is always against the computer, so 1P served anyway. Now it shows 1P by default, and Random really draws among the players on court, as Play's First serve does since B818.
- `crates/hst/src/play/main_menu/gauntlet/run_rules.rs`: `RunRules.first_serve` values:
  - 0 = default (shows 1P; a run is always against the computer).
  - 1–4 = a player.
  - 5 = Random. This is the same value Play's own First serve uses, so `gauntlet_rules_apply` hands it straight to Play's `first_serve`.
- The box steps through ✕: 1P → 2P (→ 3P → 4P in doubles) → Random → back to the default.
- Setup's OFFBEAT RULES strip lists "2P serves" or "Random serve". The default lists nothing ("Off").
- With Random picked, each rung's match throws a fresh serve dice when it launches. The draw covers every player on court, computer players included (all four in doubles).
- Runs saved before keep value 0. That used to mean Random but served 1P against the computer anyway, so they play the same as before.

## Checked

- `tests/tests_rules.rs`: new test `first_serve_shows_1p_and_random_draws_the_court`. The existing `a_runs_rules_reach_every_rung_and_a_resumed_run` now needs one ✕ to reach 2P.
- `tools/check.sh -p hst main_menu`: 504 passed.

## Not verified / not 1:1

- The Gauntlet and its Offbeat Rules are our own front-end additions with no counterpart in the original, so there is nothing to verify against it.
- Not checked on screen; the menu logic is covered by unit tests only.
