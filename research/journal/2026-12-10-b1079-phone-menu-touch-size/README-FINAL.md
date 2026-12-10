# B1079: phone menus too small to touch

## Reproduced: yes

- Before shots in `context/b1079/before/`, taken with `HST_TOUCH=1 HST_SIZE='874 402' tools/shot.sh` on `HST_MENU=chars` and `lobby`. 874x402 is an iPhone 16 Pro's logical view (2622x1206 is its physical size).
- The Settings, Copy link, Public, code and Doubles pills were about 19-22 pt tall. The select strip's < > arrows were smaller still.
- Main's Auto Menu Size on a 402 pt tall phone was 440/402 = 109%.
- Tests written first, both failing on main:
  - `a_phone_defaults_to_a_bigger_menu_size` in `crates/hst/src/play/main_menu/tap_area_tests.rs` ("a phone 360 px tall gets 1.2222222").
  - `the_selects_pills_take_44_px_taps` (a tap 21 pt below the Settings pill landed on the column under it).

## What changed

- Auto Menu Size on a touch screen gives the 448-unit screen at least 560 logical px (was 440), capped at 140% (was 130%).
  - A phone on its side (about 390-410 px tall) gets about 137-140%, a small phone 140%, a tablet stays 100%.
  - A Menu Size the player set still wins.
  - Code: `PHONE_SCREEN`, `PHONE_MOST` in `crates/hst/src/play/main_menu.rs`.
- New module `crates/hst/src/play/main_menu/tap_area.rs`. On a touch screen every button takes a tap within 44 logical px round its middle each way, however small it is drawn.
  - A press right on a small button keeps that button, even where a neighbour's ring reaches.
  - A ring beats a big hit the finger is on only when the button is drawn on it (a card, a row) or it is just a
    column's background; a finger right on a big button beside a small one stays on the big one (spec review).
  - Between rings the nearer one wins. Past the rings the pointer's old slop still applies.
  - The mouse keeps the drawn rects.
  - Finger presses and taps in `pointer/system.rs` use it. A drag's column pick does not.
- The local character select's Settings and Singles/Doubles pills are drawn as tall as the Back pill (40 mockup px, was 30).
  - Only on a touch view wider than 16:10, and centred on the same middle line, so the cards don't move.
  - Off touch, and on 4:3 tablets, nothing changes. A tablet's top bar has no room, and the Settings pill would cross the middle.
- Screens that follow Menu Size (home, Settings pages, lobby list, Gauntlet/Challenge/Tournament bands) draw bigger on phones from the new default.
  - Home's top pills went from about 38 px to about 50 px in a 643 px tall shot.
  - Before: Menu Size 110% (main's Auto). After: Auto.
- Glossary: "Tap area" (already in `GLOSSARY.md`).

## After shots

- `context/b1079/after/chars-874b.png`, `main.png`, `display.png`, `lobby-874.png`.
- Before for comparison: `context/b1079/before/main-110.png`.

## Not verified / not 1:1

- The online lobby's top bar (Settings, Copy link, Public, code, Singles/Doubles) and the select strip's small < > arrows are not drawn bigger.
  - The select and lobby are laid out from a fixed 720-line mockup that fills the view. It does not grow with Menu Size; even 150% leaves the lobby unchanged.
  - The lobby bar's geometry is shared by several online drawing files outside this task.
  - Their taps do take 44 pt.
  - Follow-up filed: B1098.
- Not tried on a real phone. Checked with `HST_TOUCH=1` shots at the phone's logical size, and with tests.
- The shot with `HST_WINDOW='2622 1206 3'` on this desktop came out 1398x643 with a 3x override (about 214 logical px tall). The 874x402 logical shots are the faithful ones.
- Menus only. No gameplay, sim or match timing touched.
