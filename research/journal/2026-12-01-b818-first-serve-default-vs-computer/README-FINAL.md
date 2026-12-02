# B818 — First serve: the default against the computer

## Bug

With a side that is all computer players, the confirm screen's Offbeat Rules cell said "1P serves" although nobody
changed a rule. Offbeat Rules' First serve showed "Random" while 1P actually served.

## Now

Code: `crates/hst/src/play/main_menu/first_serve.rs`, `Menu::first_serve`, and the confirm strip in `confirm.rs`.

- `Menu::first_serve` stores 0 = the default, 1–4 = a player, 5 = Random picked by the player.
- The default shows as "Random" when both sides have a person (it draws from the menu dice), otherwise as "1P".
- The pill steps through what it shows: Random → 1P → … → last player on court → Random. Landing on the default
  stores the default again, so only a choice that differs from the default counts as "Rules (n on)" and gets the gold chip.
- Random picked against the computer draws among every player on court, computer players included
  (singles: both; doubles: all four).
- Confirm strip: with no rules on and 1P serving by default, the value says "None on" and there is no server chip.
  A Random draw (the default with people on both sides, or picked) still names the server, as F32b had it.
- Help line in the box: "Who serves first. Random draws any player on court, computer players too."

## Tests

- `hst` main_menu `first_serve_default_against_the_computer_is_1p_and_random_draws` (new, in `first_serve.rs`).
- `first_server_random_and_the_rule_reach_the_match` (updated, `tests/setup_pickers.rs`).

## Shots

`context/b818/`:
- `confirm-handicap-169.png`, `confirm-handicap-43.png`: strip reads "None on".
- `confirm-offbeat-169.png`, `confirm-offbeat-43.png`: box shows "First serve: 1P".

## Not verified / not 1:1

- The Gauntlet's own First serve (`gauntlet/run_rules.rs`, not in this task's files) still shows "Random" for its
  default, although 1P serves against the computer there too. Filed as B826 (Gauntlet First serve default).
- With a person on each side, the strip still names the Random draw's server (the F32b behaviour). Reading: "only a
  choice that differs from the default shows" applies to the rule; the draw result is information, not a choice.
- Menu only; there is no original to compare against (the original always has 1P serve).

## Review

Spec review found that a pick the seats later turned into the default (1P picked, then 2P went to the computer) still
counted as a rule; `first_serve_set` now compares with the current default, and the test covers it.
