# F67 — Tournament rules are dropdowns

## What changed

- Who's playing? (the right-hand rules panel) now uses dropdowns, like the
  Settings screen. The six rules are Matches, Courts, Final On, Sets, Games and
  Computer Matches.
- ✕ (or a tap on the row) opens the rule's list on its current value. ↑ and ↓
  move through the choices and wrap at the ends. ✕ picks the highlighted choice
  (it applies) and closes the list. ○ (or a tap off the list) closes it and
  keeps the old value. The cursor stays on the rule's row afterwards.
- ← and → still step a rule when its list is not open, as Settings' dropdown
  rows do. While a list is open, ← and → do not jump across to the people list.
- Legend shows Move / Select / Close while a list is open.
- Matches → Doubles is refused when the people in the cup don't fit doubles.
  It plays the refuse sound and keeps Singles.
- Courts and Final On show the full court name (e.g. "Temple of Olympia Court")
  in both the pill and the list, not only the first line ("Temple of").
- Cup Size was already removed by F68, which this branch starts on.
- Code reuse: the dropdown pill and list drawing are the Settings screen's own
  (`options.rs` `drop_pill`, `drop_box`). The menu's shared `listing` state is
  used, so pointer hover and taps on choices work as they do in Settings.
  New `options::drop_row` draws a dropdown row for other screens. It replaces
  `stepper_row`, which only Tournament used; `stepper_row` is removed.
- F64 (→ on the people list jumps to the panel, ← on Draw goes back) was
  re-checked on current main. Its test `right_crosses_to_the_panel_and_left_back`
  still passes.

## Check

- `tests/tour_setup.rs` `tour_setup_rules_are_dropdowns`: each of the six
  dropdowns is checked at 16:9 and 4:3. Each opens on its current value, is drawn
  inside the view, ↓ then ✕ picks the next choice and applies it, and the cursor
  stays on the row. ○ closes it unchanged. A tap on a choice picks it.
- `left_right_step_a_rule` was updated: a tap on a rule row opens its list, and
  the old stepper halves are gone.
- The tour, options, legend, pointer and main-menu tests pass.
- Shots: `HST_MENU=tour-doubles-list tools/shot.sh` (new sample: Courts' list
  open) at 1280×720 and at 960×720 (`HST_SIZE='960 720'`). The list sits under
  the Courts row over the panel and stays inside the view at both sizes. The
  images are in `context/f67/`, not in git.

## Not verified / not 1:1

- Not compared against the original game. This is front-end work, and menus are
  ours to design (PLAN.md), so no PCSX2 comparison was made.
