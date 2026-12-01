# B812: character select shows a mod COM's rank from its AI row

Character select: a mod computer player's rank line (COM - Lv …) was looked up by the mod's body donor, but the
match plays it on its own AI row (`ai_row`), so the card could show the wrong rank.

## What changed

- `crates/hst/src/play/main_menu/roster/card.rs`: `com_line` now passes the mod's `ai_row` instead of `donor` to
  `com_rank`, the same way the Gauntlet ladder (`ladder_with` in `gauntlet.rs`) ranks mod costumes.
- `crates/hst/src/play/main_menu/roster/tests.rs`: new test `a_mod_com_card_ranks_by_its_ai_row`. A mod with
  donor 3 and ai_row 7, with different ranks on the two rows; the card shows the AI row's rank.

## Checks

- `tools/check.sh -p hst com_card`: passed (3 tests).

## Not verified / not 1:1

None. The character select is front-end (ours to design per PLAN.md). The rank comes from the disc's AI table by
the same row the match uses, so no PCSX2 check was needed.
