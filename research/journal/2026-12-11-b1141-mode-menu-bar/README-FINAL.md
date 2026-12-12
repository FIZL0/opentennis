# B1141 — the Mode menu switch keeps the top bar

Follow-up of B1116/B1127 (user 2026-12-11: on Match, the top bar still changes size when switching Singles/Doubles).

## Bug (reproduced)
B1116's check didn't catch it. Its tests only cover the slide from Match's Singles/Doubles page to the select (and the contest pages). They never open the select's own Mode menu (M key, L3, or a tap on the Singles or Doubles button), which is where Singles/Doubles switches on the select itself.

Two things changed while that menu was up:
1. The title tab's "<" Back arrow vanished. It is drawn last over every pop-up, so it was switched off whenever a pop-up (the Mode menu, the name picker) was up. The tab's look changed on desktop windows. Phones worked by taps have no arrow, so they were not affected.
2. On a touch phone, the Settings button right of the tab vanished (it hides when it can't be used), so "Choose your player" jumped left.

Desktop shots of the slide from Match's page to the select (context/b1141/before2, phone context/b1141/before3) were steady, so the slide itself was fine.

New test `slide::tests_submenu::select_mode_switch_keeps_the_bar` on main's code fails at frame 0 of the Mode menu opening (context/b1141/test-on-main.txt). Before shots: context/b1141/before-desk/strip.png and context/b1141/before-phone/strip.png (pair: context/b1141/before-pair.png).

## Fix
- The local select draws the tab's "<" with its band (roster/local_top.rs `band`). It stays under any pop-up, dimmed with the rest of the bar. main_menu.rs no longer draws it last for the select (Match page and Assign unchanged).
- `local_top::arrow` no longer turns the "<" off while the Mode menu is up.
- The Settings button on the select's row stays drawn while the Mode menu is up (dimmed, with no tap area) (`local_top::settings`).
- HST_KEYS learned KeyM (the select's Mode menu) for the shots.

## Check
- `select_mode_switch_keeps_the_bar`: on a desktop window, on a phone with the pad, and on a phone by taps, every frame of the Mode menu opening, Doubles picked, opening again and Singles picked shows the identical top bar (band, tab, arrow, touch Back button). The test's bar filter now leaves out a pop-up's whole-window dim.
- `tools/check.sh -p hst main_menu`: 916 tests pass (the B1116/B1127 submenu tests for Gauntlet, Challenge, Daily, Tournament, the online Mode menu and the Settings tabs included).
- After shots, 1280x720 and 874x402 with HST_TOUCH=1, home → Match → Singles → M → Right → Enter: context/b1141/after-desk/strip.png and context/b1141/after-phone2/strip.png. The tab, arrow, Back button, Settings button and words stay fixed on every frame.

## Screens rechecked
- Gauntlet, Challenge, Daily and Tournament → select: their tests still pass. Those selects have no Mode menu.
- Online lobby Mode menu and Settings tabs: their tests still pass.

## Not verified / not 1:1
- The test samples the band and the tab, not the pill row under it. The Settings button staying is checked by the phone shots only.
- Shots are desktop windows with HST_TOUCH=1, not a real phone. A switch by a tap on the Singles button was not shot (keys only, same Mode menu).
- The front-end is ours to design (PLAN.md), so nothing is compared with the original.
