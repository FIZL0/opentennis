# F91: Gauntlet climb past King

Once a Gauntlet run beats the top rung (King on the disc), the next matches' computer players get a CPU override
(stats and AI rank). It is the same mechanism the Daily challenge tiers use.

## What it does

The new module is `crates/hst/src/play/main_menu/gauntlet/climb.rs`. It has three steps:

1. King at rank 15, each grade A or B.
2. Rank 15, each grade S or A. The "one below" for each grade is drawn once per run from its seed, so grades only rise.
3. Superstar at rank 16, all grades S.

Every match after step 3 stays at Superstar. The run stays endless, and a loss still ends it.

## Where it shows up

- Launch: `gauntlet_flags` adds `--cpu-overrides` with the override on match slot 1 (and slot 3 in doubles).
- Ladder page: the foe card(s) say "COM - <level> - <letters>" and show the grades the raised row plays at
  (`played_grades::daily_foe`). A line says what beating King brings, which step the run is on, or that it stays
  at Superstar. "Last: beat" names the climb level.
- Test: `tests_rung_play.rs` `rungs_after_king_carry_rising_overrides` passes, along with every gauntlet test.

## Not verified / not 1:1

1. This is a remaster addition, not in the original game, so there is nothing to match against PCSX2.
2. Online Team up Gauntlet runs get no overrides: the lobby does not carry them.
3. The Run over page and the best run still count climb matches at the top rung's rank (King), and "ranks up"
   does not count climb steps.
4. The character select opened from the Ladder (Select) shows the computer player's stock grades, not the raised
   ones. That is `played_grades.rs`, which is not one of this task's files.
5. A drop-in human who takes a computer seat mid-match would get the override on that slot. Not tested.
6. Not looked at in a live window: there is no screenshot of the Ladder card.

## Review

- Skill level goes up only once (King 15 → Superstar 16): there's no AI rank between King and Superstar, so the first two steps raise the grades only.
- Doubles flag check added to the test. Team-up runs filed as F94.
