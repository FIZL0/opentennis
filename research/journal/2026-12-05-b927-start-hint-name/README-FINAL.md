# B927: character select says "Change name", not a bare Start

## Problem

On the character select (roster), a pad's Start opens the name picker. The hints
showed the Start glyph next to just "Name". On a generic pad that glyph is the
literal word "Start", so it read as "Start = start the match".

## Reproduced

- New test `select_start_says_change_name` in `crates/hst/src/play/main_menu/legend.rs`
  failed on main: the legend label was "Name".
- Before shot: `context/b927/run1/before.png` (`HST_MENU=chars2`) shows
  "N [Menu] Name" in the legend and an "[N] Name" pill on the card.

## Fix

- Legend entry for that press, on the select and on the "Ready to play?" screen,
  now reads "Change name" (`legend.rs`).
- The card's header pill reads "Rename" (`NAME_PILL` in
  `crates/hst/src/play/main_menu/roster/band.rs`). It is a shorter word so the pill
  still fits beside the seat's name on four-card doubles.
- `roster.rs` only passes the glyph through, so it is unchanged.

## Checks

- `select_start_says_change_name` passes.
- Legend, roster and names test filters pass (8 / 16 / 16).
- After shots: `context/b927/run1/after.png` and `after-pads.png`
  (`HST_MENU=chars4-pads`) show "[Menu] Rename" pills and "N [Menu] Change name"
  in the legend. No bare Start glyph hint remains.

## Left alone on purpose

- The online lobby host's "Start" really starts the match.
- The big yellow "Start" button at the bottom right of the select really starts
  the match (cross / tap) and shows no pad glyph.

## Not verified / not 1:1

- Menus are not 1:1 with the original (the front-end is ours), so there was
  nothing to verify against the original.
- "Rename" is wider than "Name". On the four-card layout the seat's own
  name/device line truncates a little sooner (e.g. "Kai..." on 1P with keyboard).
  Judged by eye as acceptable.
