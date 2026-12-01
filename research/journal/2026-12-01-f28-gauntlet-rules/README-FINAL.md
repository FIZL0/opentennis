# F28 — Gauntlet: run rules (Sets, Handicap, Offbeat Rules)

## What changed

Task F28, asked for by the user on 2026-12-01: Gauntlet's pre-match screen gets Play's confirm-screen bottom strip, minus Court and Umpire.

- **Gauntlet Setup page (local runs):** a bottom strip laid out like Play's confirm strip, with five cells: Sets (1/3/5), Games, Your handicap, COM handicap, and Offbeat Rules. ←→ moves between cells. ✕ steps a value. ✕ on Offbeat Rules (or Select) opens Play's same Offbeat Rules box, including First serve. Under about 124 px per cell (narrow or portrait windows) the strip wraps onto two lines.
- **Run rules:** the code is `gauntlet/run_rules.rs` (`RunRules`). They are copied into the run when it starts and saved with it. The field is a serde default, so runs saved before F28 load with no rules. They apply at every rung's launch: sets, each side's handicap, Offbeat Rules, and First serve. Play's own First serve is put back after the match. Play's Offbeat Rules already reset after any match. Try again keeps the rules.
- **Character select:** the strip shows Format, Start rank, Sets, Games, Handicap, and Offbeat Rules, read-only. Its old OPPONENTS cell ("N rungs to …") made way for them; the Setup page's ladder still shows the climb.
- **Ladder page:** the card shows a rules line when any rule is set.
- **Unchanged:** court and umpire stay random on each rung. Opponents stay the disc's rank ladder. Mod characters picked by the player came in with F30.
- **Shot names for `tools/shot.sh`:** `HST_MENU=gauntlet-setup-rules`, `gauntlet-setup-rules-box`, `gauntlet-ladder-rules`, and `gauntlet-roster-rules` (also with `-doubles`).

Files touched: `crates/hst/src/play/main_menu/gauntlet.rs`, `gauntlet/draw.rs`, `gauntlet/step.rs`, `gauntlet/tests.rs`, `gauntlet/tests_doubles.rs`, `gauntlet/tests_mods.rs`, `offbeat.rs`, `pointer/point.rs`, `setup.rs`, plus the new `gauntlet/run_rules.rs` and `gauntlet/tests_rules.rs`.

## How it's checked

- `crates/hst/src/play/main_menu/gauntlet/tests_rules.rs`:
  - `a_runs_rules_reach_every_rung_and_a_resumed_run` drives the strip and the box, picks a mod character, and checks the launch flags (`--sets`, `--offbeat`, `--handicap`, `--slot-mod`), the handicaps, and the first server. It then plays a rung win, does a save/load round trip, and checks that Try again keeps the rules.
  - `a_run_saved_before_rules_reads_as_none` checks that an older save loads with no rules.
- `tools/check.sh -p hst main_menu`: 437 pass.
- Screenshots at 16:9, 4:3 and 9:16 were checked by eye. They are in `context/f28/` and are not committed.

## Not verified / not 1:1

- The strip is editable only on the Setup page. The character select shows it read-only, because the rules are fixed for the whole run.
- Handicaps are per side (you and your team against COM), not per card as on Play's confirm screen.
- First serve labels 1P–4P follow the match's seating order (you, partner, then the computer players).
- With more than one set, the "beat … 5-3" lines show games summed over the sets.
- Team-up (online) runs carry no run rules. The lobby does not transmit them, so those runs keep the old Start and Games rows.
- This is menu work. Per the PLAN.md front-end rule, no original-game proof is needed.
