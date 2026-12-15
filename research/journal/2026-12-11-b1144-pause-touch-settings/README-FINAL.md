# B1144: pause menu Settings showed Touch Controls

On iOS 2.5.0 the pause menu's Settings showed the Touch Controls tab (Fixed Stick, Edit Touch Layout, Vibration). Those
belong only in the main menu's Settings. Source: bug report `context/notes/uploads/20261211-172832-bug-report-20261211-222819.zip`.

## Reproduced

Yes, on main's code. Release build:

`HST_TOUCH=1 HST_PAUSE=4 HST_PAUSE_SETTINGS=display HST_WEATHER=0 tools/shot.sh context/b1144/run1/before.png --play --shot-at 7`

The tab bar shows "Touch Controls" after Gameplay.

## Fix

`crates/hst/src/play/main_menu/options.rs`: new `touch_tab(touch, in_match)`. `tabs_shown()` and the Touch Controls
page's rows (`touch()`) use it with `touch_pad::in_match()`. With a match on (the pause's Settings) the tab and its
rows are gone. Outside a match (main menu) nothing changes.

Test `no_touch_controls_over_a_match`. `tools/check.sh -p hst touch` passed (35 tests).

## After

Same command gives `context/b1144/run1/after.png`: the tabs end at Gameplay.
`HST_TOUCH=1 HST_MENU=display tools/shot.sh context/b1144/run1/menu-after.png`: the main menu's Settings still end with
Touch Controls.

## Decisions

- The whole tab is hidden in the pause, Vibration included, since Vibration lives on that tab.
- B1004's Edit Touch Layout is therefore no longer reachable from the pause. The user asked for these options only in
  the main menu.

## Left alone

`pause.rs`'s `HST_PAUSE_SETTINGS=touch` shot hook is outside this task's files. It now opens an empty page with no tab lit.

## Not verified / not 1:1

- Not tried on a real iPhone or Android device. Checked on desktop with `HST_TOUCH=1`, which turns the same touch mode on.
- Menus are ours to design, so there is no 1:1 requirement.
