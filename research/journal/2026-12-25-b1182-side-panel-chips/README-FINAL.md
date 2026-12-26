# B1182: Settings side panel choices no longer look like buttons

## Report

T171's by-hand checks (journal 2026-12-25-t171-by-hand-checks) found a problem in Settings.

The side panel explains the highlighted setting. It showed that setting's choices as pill-shaped chips. The current choice was blue. The chips looked like buttons, but tapping them did nothing. This happened on the iPhone and on the Android emulator.

## Choice

The brief allowed either fix. We made the choices plain words instead of making the chips tappable.

Why:

- The setting's own row already picks the value. It is a dropdown, a ◀ ▶ pair, or a flip.
- Several rows ask first or behave specially. Examples are Renderer, Rendering, Base Disc, and the locked and online rows.
- A second way to pick from the side panel would have to repeat all of that.

## What it looks like now

The choices are a wrapped line of words. They are separated by a soft middle dot "·". The current choice is blue. The other choices use the normal dark text. There are no rounded boxes.

## Code

- `side_panel` in `crates/hst/src/play/main_menu/options.rs`.

## Reproduction (a test)

New test: `side_panel_choices_not_buttons` in `options.rs`.

It checks the Graphics, Display, Advanced and Online & Mods pages. For every row, at 16:9, 4:3 and 9:16, every small rounded box drawn inside the side panel must lie under something the pointer can press.

Before the fix, on main's code:

- `tools/check.sh -p hst side_panel_choices_not_buttons` gave TESTS FAILED.
- The failure was: "1.7777778 Graphics Preset: a pill at [513.99994, 194.44444, 32.17778, 16.177778] takes no tap".

After the fix:

- `tools/check.sh -p hst options` gave TESTS PASSED, 35 tests.

## Not verified / not 1:1

- No screenshot of the new look. The release build failed inside sccache on a dependency crate, bevy_ui, exit 254. That failure is unrelated to this change.
- Not looked at on a phone.
- The original game has no such side panel. It is our own menu design, so there is nothing to match 1:1.
