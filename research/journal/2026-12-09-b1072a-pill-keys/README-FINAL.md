# B1072a Menu button pills show the key that presses them (the rest of B1072)

## Problem

B1072 put key glyphs on the pills it covered: Continue's Delete, Join by code, the keyboard pop-up, the relay page and the Names typer's Back. Its tests covered Continue and the online pills only, and it had no shots. A sweep of the rest of its files found one pill a button also presses and that showed no key:

- Names typer's OK: a pad's Start and the keyboard's Enter both finish the name, but the pill showed no key.

Checked and left alone: Caps (no button), Copy link on the online lobby (no button), and Continue's confirm Delete (✕ only, the cursor key).

## Change

- `crates/hst/src/play/main_menu/names.rs`, `typer_key`: OK gets the Start/Enter glyph (`GO_GLYPH` in the legend).
- `crates/hst/src/play/main_menu/look.rs`, `keyed_fit`: a keyed button shrinks its text (down to 60 %) so the key and the word fit side by side. Without it the wide "Options" / "Enter" glyph squeezed "OK" narrow.

## Test

- `names_typer_shows_its_keys` (`crates/hst/src/play/main_menu/pill_keys_tests.rs`): fails on the base with "names ok 0 0.46153846: pill [...] has no key glyph" (Back passed). Passes now, for a keyboard seat and a pad seat, at 3 aspects.
- The tests also assert that pills with no button of their own show no key (Names' Caps; the relay page's Paste and Save, which only ✕ on them presses), so a sweep that keys the wrong pill fails too. A fully generic "every pill" test isn't possible: a cursor row's hit doesn't say which button, if any, also presses it.
- A pad's Start on the Names typer: `names::typing` runs before the menu step, so Start puts the cursor on OK and the same press (Start counts as ✕) takes it; the Start glyph on OK is right.
- `keyboard_popup_shows_its_keys`: Delete shows □ / Tab, Done shows Start / Enter on the keyboard pop-up, at 3 aspects.

## Shots

In `context/b1072a/run2` and `run3` (not committed). `run1` is stale: `shot.sh` runs `target/release/hst`, which had not been rebuilt, so it showed no keys at all. Rebuild before shooting.

- Continue (`HST_MENU=continue-screen`, `HST_LEGEND=ps` and `keys`): Delete shows △ (pad) or L (keyboard).
- Names (`HST_MENU=names-type`, `HST_LEGEND=ps` and `keys`): Back shows ○ (pad) or Esc (keyboard); OK shows Options (pad) or Enter (keyboard).

## Not verified / not 1:1

- The menus are ours by design (PLAN.md): nothing to match against the original, so no proof beyond the shots and the tests above.
- The PlayStation style shows Start as "Options", the pad's own name for that button. That is the legend art's choice, by design.
- Nothing else.
