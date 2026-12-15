# B1158: title-band chip says Local, not Friends, on mode pages

On the mode pages (Match, Tournament, Gauntlet, Daily, Challenge) the title-band chip said "Friends here" once
Challenge's □ toggle had set the party to Friends. Now it says "Local" there. Friends here stays only as Challenge's
□ toggle on its match list (M201).

- Cause: `Menu::party_chip` in crates/hst/src/play/main_menu/clubhouse/switch.rs returned the party's own words. After
  the □ toggle set the party to Friends, `chip()` and `Menu::page_chip` (clubhouse.rs) read "Friends here" on every
  mode page.
- Reproduced on main's code: changed the expectations in switch.rs `only_mode_pages_wear_the_chip` and tests_settle.rs
  `deeper_mode_pages_wear_the_chip` to Local with party Friends. `tools/check.sh -p hst wear_the_chip` FAILED, both
  panicking with left: Some("Friends here") right: Some("Local").
- Fix: `party_chip` maps Solo and Friends to "Local". The Online arms are unchanged (Joinable: CODE / Online). The
  Challenge □ toggle and the co-op logic still read the party as Friends.
- After: `tools/check.sh -p hst clubhouse` TESTS PASSED, 65 tests.
- Why this check is enough: it reproduces through a unit test of the chip text, which is exactly what the page draws.

## Not verified / not 1:1

Front-end menus are ours to design, with no original to match. Not checked by screenshot; the unit tests cover the
chip text the page draws.
