# F80: Safe Area steps past 10% (12.5%, 15%, 20%)

## What changed
- `SAFE_AREAS` in `crates/hst/src/play/main_menu.rs` is now
  `[AUTO, NONE, 2, 4, 6, 8, 10, 14, 20, 25, 30, 40]`, in halves of a per cent. `safe_area_name` already
  writes 25 as "12.5%", so the dropdown row and `settings.txt` (`safe_area = 12.5%`) round-trip with no parser change.
- `MARGIN` doc range in `crates/hst-base/src/widescreen.rs` is 1..=40 (was 1..=20).
- Test `safe_area_saved` (`crates/hst/src/play/main_menu/tests/look_settings.rs`) asserts the three new names
  and that "12.5%" parses to 25 and "20%" to 40. It already round-trips every `SAFE_AREAS` value.
- `tools/check.sh -p hst safe_area` passes.

## Shots
`context/f80/run1` and `run2`: release build, `HST_SAFE` unset, `settings.txt` with `safe_area = 20%`, 1280×720
window, at 16:9 and 4:3.
- Main menu: inset 20% on every side, nothing clipped at either aspect.
- Singles match started from the menu (`HST_KEYS`: Enter, then Space ×6): score panels and key hints sit 20%
  in, the picture fills the window, nothing clipped at either aspect.
- Display settings: the Safe Area dropdown lists all 12 entries and fits.

## How to check it
- `--play` skips the main menu, so it never applies the Safe Area or Aspect settings (the HUD stays at Auto).
  Start the match from the menu to check them.
- `HST_MENU=confirm` ignores `HST_KEYS` presses.
- In unattended shells `hyprctl` needs a live `HYPRLAND_INSTANCE_SIGNATURE`.

## Observed, not changed
Same at 10%, more visible at 20% (pre-existing):
- The main menu backdrop is drawn inside the inset view, with the window colour around it.
- The key-hint strip is darkened down to the window's bottom edge, so at 20% that dark strip is large.

## Not verified / not 1:1
- Original game: none. Safe Area is our own addition; the original has no such setting.
- Not checked on a real TV that crops, or on phones (Auto is unchanged there).
