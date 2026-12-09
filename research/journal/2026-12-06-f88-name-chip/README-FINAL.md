# F88: Name chip on the home top bar

The player name and online settings are back on the new home screen. Approved concept K20, option A, "Name chip in
the top bar" (https://claude.ai/artifact/GDWS4HvbZ1B2dch3YRNHmf).

## What changed

- Home's top bar has a name chip left of Settings (`Row::Profile` in home). It shows a dot, green while Online is on,
  and the online name from `online.txt`. While the name is still the default "Player" or blank, it reads "Set your
  name" in gold.
- Choosing the chip (✕ or a tap) opens a Profile pop-up over a dimmed home. Its rows:
  - Name: opens the same name keys as Settings › Online & Mods' Name row. Save writes `online.txt` and returns to the
    pop-up.
  - More online settings >: opens Settings › Online & Mods.
- ○ or a tap outside closes the pop-up. Start waits while it is up.
- Code: `crates/hst/src/play/main_menu/clubhouse/profile.rs`.
- Calls made during the run (2026-12-06):
  - No Relay row in the pop-up. Relay stays in Settings.
  - No slide when Name opens the keys. The background stays home, and `slide::Page::of` treats home's name keys as
    the home page.
- Names keep one flag, `names.from_home`, that says whether the keys were opened from home. It replaces the older
  shared "where the keys were opened from" field, which F85's Daily-page name keyboard made stale. Both paths write
  the same `online.txt` name.

## History

- The first attempt (branch `wip/F88`) would not merge, because main itself was broken: a clippy error, then an
  unused `touch_act` in the wasm build. Main has been fixed since.

## Tests

- `crates/hst/src/play/main_menu/clubhouse/tests_profile.rs`: chip words, the Name row edits the online name and
  comes back, no slide, More online settings opens Settings, no Relay row.
- `tools/check.sh -p hst profile` and `slide` pass. Clippy is clean.

## Visual check

- Screenshots at 1280x720 and 852x393 (phone on its side) of the chip, the pop-up and the keys over home are in
  `context/f88/run6` (scratch, not in git).

## Not verified / not 1:1

- Menus and front-end are ours to design (PLAN.md), so nothing here is compared with the original.
- The Daily page's own name keyboard (F85) is a second keyboard for the same name. The chip does not open it.
- Not tested on a real phone touch screen, only a phone-sized window.
