# B942 — character cards show the grades a pick really plays at

## Bug

On the character select, the card and roster stats came from the disc's stock grades. `grades_of` in
`crates/hst/src/play/main_menu.rs` read `text.grades[c]` directly. That ignores two rules that change a player's
grades before a match:

- A Daily challenge tier's computer player carries its own stat overrides (`Override.stats`), so the match plays
  those grades, not the stock ones.
- The "Everyone's stats" offbeat rule gives every character the same grades, and the match uses them.

So the cards showed grades the match did not play at.

## Reproduced (before)

Test on main's code: `daily_computer_card_shows_its_tier_stats` (first version). The Daily's locked computer seat 1
held character Disc(1). Stock grades were [1,1,0,5,1], the tier's stats were [5,4,5,4,4], and the card showed
[1,1,0,5,1], the stock grades. The assertion failed with "the card shows the stock grades". Capture kept in
`context/b942/before.txt`.

## Fix

New module `crates/hst/src/play/main_menu/played_grades.rs`. Its entry point is `played(m, text, p, who)`, which
returns the grades seat `p` actually plays at:

1. Start from the grades the seat hands in. Everyone's stats wins here, as it does in the match. It applies offline,
   or in a Gauntlet run under its own rules. Otherwise, a Daily tier's computer player uses its stats; those seats
   are locked by `Contest::Daily`.
2. Take the seat's row (the disc row from TParam.csv, or a mod's `tparam_row`) and grade it with
   `hst_base::grades::graded_row`, the same call the match makes.
3. Read the graded row back with `grades_of`. Power comes from the graded row itself, with gain 0.
4. Memoise the result per row and grades.

TParam.csv is kept in a static by a system that runs on `resource_exists_and_changed::<TParam>`.

`played` is used in four places:

- the roster info strip (`roster.rs`);
- the compact card (`roster/card.rs`);
- the pause's assignment cards (`assign.rs`): `style_stats` now takes `m` and `p`;
- the Daily page's Match conditions foe card (`daily_foe` in `daily_challenge/draw.rs`).

The visibility of `daily_next_setup` is widened to the `main_menu` module so the Daily page can reach it.

## After

- `daily_computer_card_shows_its_tier_stats` and `everyones_stats_cards_show_the_rules_grade` pass.
  Capture in `context/b942/after.txt`.
- `tools/check.sh -p hst`: 770 passed. One online network test,
  `a_kept_lobby_keeps_its_network_through_a_local_match`, failed once under parallel load and passed when run alone.
  It is unrelated to this change.

## Finding: read-back can land one grade off

A graded row read back can differ from the nominal letter by one grade in a category. Examples:

- Everyone's stats F reads [F,F,F,E,E] for most characters (Impact and Footwork read E).
- D reads [D,D,C,C,D].

The tests allow ±1 per category for this reason.

## Not verified / not 1:1

- Menu presentation only. The front-end does not have to match the original, and the original has no buffed cards.
  No PCSX2 comparison was made.
- A re-graded row can differ from the tier's or rule's nominal letter by one in a category. This follows from the
  brief's "re-grade the changed row". The Daily page's sub-line under the foe's name still spells the nominal letters
  (`letters(&c.over)`), so it can disagree with the meters by one.
- Mod characters are re-graded without the faster-tables power gain. The graded row's own POW cells are used. A mod
  under Everyone's stats may therefore read slightly differently from what its own card's method would give.
- Clubhouse big cards (Challenge and Gauntlet match cards) are unchanged. Challenge computer players carry no stat
  overrides, and Everyone's stats is not set there.
- Online lobby computer players with overrides (online team matches) are not covered. They are outside this task's
  files.
- No screenshot was taken. The change is checked by unit tests only.
