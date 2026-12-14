# B1157 Touch: the on-screen pad hides while a match is paused

## Bug
On touch (phones, or desktop with HST_TOUCH=1), a match's pause screen still drew the on-screen pad: the stick bottom-left, the face buttons (✕ "Choose", ○ "Resume", □, △) over the stats board, and the shoulder row's Start pill "Resume" top-left. The F135 rule that puts the pad away (`touch_pad::tucked`) only held with no match on.

## Reproduced on main (before the fix)
Check: `HST_TOUCH=1 HST_PAUSE=6 HST_WEATHER=0 tools/shot.sh context/b1157/before-pause.png --play --pads -,-,-,- --shot-at 9` with the main branch's build. FAILS on main: the shot shows the stick, the four face buttons over the stats board and the "Resume" pill top-left, over the pause screen. (Screenshot in context/, not in git.)

## Fix
`crates/hst-play/src/play/touch_pad.rs`: `menu_form` now marks the pad put away when no match is on or the match's pause screen is up (new `put_away(game, paused)`, read from `front_end::paused`). Edit Touch Layout still shows the pad (`editing()` overrides, unchanged). The result screen is unchanged (pad kept). Because the pad's shoulder row is no longer drawn, the pause bar's "Paused" label shows again where the pad's Resume pill was (F134a's existing rule, via `row_drawn`). Menus over the pause stop keeping room for the pad (`zones` reads `tucked`).
Test: `put_away_while_paused` in `touch_pad_tucked_tests.rs` (the rule, plus Edit Touch Layout over the pause showing the pad). `tools/check.sh -p hst-play touch_pad`: 28 passed.

## After (same check, fixed build)
- Pause: no stick, no face buttons, no shoulder row; "Paused" top-left. PASSES.
- Every pause option is a tap: the dialog's pills (Resume the Match, Settings, Controllers, Quit) take taps (existing code); Quit's question has a Cancel pill; Settings (`HST_PAUSE_SETTINGS=settings`) and Controllers (`HST_PAUSE_SETTINGS=assign`) over the pause show the touch Back button top-left, as the Clubhouse menus do. Tap way back to the match: "Resume the Match".
- Resumed (`HST_PAUSE=5 HST_PAUSE_FOR=2`, shot at 10 s): the pad is drawn again. Playing (no pause): pad drawn as before.

## Not verified / not 1:1
- iOS Simulator: built, installed and launched a paused match twice (`tools/ios-sim.sh run "Hot Shots Tennis (USA).iso" --play --pads -,-,-,-` with HST_PAUSE=25); both runs hit the known x86sim Metal host crash (B1153: "Connection to SimMetalHost ... XPC service was lost"), black screen. Checked instead on the desktop build in touch mode (HST_TOUCH=1), the same touch pad code.
- An actual finger tap on "Resume the Match" was not driven: `--shot` runs read no real input (P62); the shot used HST_PAUSE_FOR to close the pause. The pill's tap handling is unchanged code, and the existing test `put_away_every_finger_is_the_menus` covers taps reaching the menu while the pad is put away.
- Pause screen and touch UI are ours (front-end/presentation), so nothing to compare with the original.
