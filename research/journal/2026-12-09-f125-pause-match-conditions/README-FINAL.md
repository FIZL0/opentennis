# F125: Pause screen shows the match conditions

Task F125: build concept K29's approved option 1 ("Banner above the menu, chips below it") plus top bar T2 (person, 2026-12-09).

## What landed

- Pause screen, left column, top to bottom:
  - A court banner over the dialog. The court name is in a gold gradient with a dark outline and drop shadow. A white rule
    fades out at both ends. A dark strip holds the surface in cyan and two meters, Speed and Bounce, 4 balls each.
  - The dialog.
  - A "Match conditions" heading in gold, then chips:
    - "Shot markers off" when markers are off.
    - One chip per handicapped player: "1P: Footwork 3 down" (seat label, then the handicap cards' summary words).
    - "2P serves first" when the first server isn't the default.
    - "Offbeat: <rule>" per Offbeat rule, in orange with a white ring.
    - Other changed rules get cream chips.
    - "Standard rules" alone when nothing changed.
- Top bar: "1 Set 4 Games" replaces the original sheet's red and yellow digits and white words. The sets count and word use the
  banner's gold, the games use its cyan, both with a dark outline. Singular and plural are kept.
- The Offbeat tab's frame (the score board rim) is gone. Chips sit on the dimmed court, as in the mock.

## Where

- `crates/hst-play/src/play/conditions_art.rs` draws the three images (banner, chips, top-bar match length) with tiny-skia in
  the menu font.
- `crates/hst/src/play/menu/rules_tab.rs` builds them when the pause opens. The Venue resource is set at setup with the
  court name and `--court`.
- `crates/hst/src/play/menu.rs` `scene()` puts the banner at the top of the left column, the dialog under it, and the chips
  under that. `Place` fits all of it at one scale for any aspect ratio.
- `crates/hst/src/play/main_menu/court_picker.rs` holds the surface words and meters (grass 4/2, clay 2/3, hard 3/4, the
  values of the original confirm screen that the codebase had before Z21 removed the old confirm meters). It also has a
  wrapper to the handicap cards' summary.
- `crates/hst/src/play/main_menu.rs`: `mod court_picker` became `pub(super)`.

## Checked

- Screenshots at 16:9, 4:3 (Standard rules, grass) and 21:9 (six chips wrapping to two rows) are in `context/f125/run1/`
  (scratch, not in git).
- Tests: `menu::` (`fits_any_screen`, now with banner and length), rules_tab chip order, conditions_art chip flow, words and
  banner width.

## Choices the brief left open

- The banner is centred over the dialog. The mock had it left-aligned toward the hand.
- Banner and chips are no wider than the dialog, so long names are squeezed rather than overflowing.
- The first-serve chip is included, because it is a non-default rule from the same Rules box.
- A mod court shows its own name, with its layout court's surface and meters.

## Reopened after B1069

F125's code was already merged to main, but the merge gate then failed hst-play's `save_and_quit_writes_off_thread` test. That test expected no global task pool, yet menu_art's existing test had already made one earlier in the same run. F125 was blocked waiting on B1069, which changed that test. On 2026-12-09, after B1069 landed, `tools/check.sh -p hst-play` passed (458 tests, both tests in one run), as did `-p hst menu` (836) and `-p hst-play conditions_art` (3). No code changed on reopen.

## Not verified / not 1:1

- Front-end and presentation design is ours (PLAN: menus don't have to match the original), so no comparison to the
  original was needed.
- The meter values per surface come from the earlier confirm screen code (B192). They were not re-checked against the disc
  in this task.
- The top bar's court/umpire caption at the right is unchanged, since the concept didn't say to drop it. So the court name
  shows twice.
