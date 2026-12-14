# B1160 Touch: character select doesn't pick

Report (player, 2026-12-14): touch player shown as the Keyboard seat; taps on character faces play the tap sound but nothing gets picked; the CPU player 2's character can't be chosen by touch.

## Reproduction (Android emulator, own AVD copy, x86_64 builds via `HST_ABIS=x86_64 tools/apk.sh`, driven with `adb shell input tap`; screenshots in context/b1160/)

- iOS Simulator not used: B1153 (Metal host crash, black screen on the simulator) is still open. Android shares all of this code (the select, the pointer/tap path, the on-screen pad).
- Build of v2.5.0 (the release before V13): singles vs CPU. 1P: a face tap shows the face with Confirm, Confirm picks (works). Then "Tap to add CPU" adds 2P, but taps on 2P's faces only move the grid cursor ("3 of 15", "9 of 15") with the tap sound: the CPU card stays "-", no Confirm button, nothing picked. This is exactly the report. (context/b1160/b5s, b6s, b8s, b9s.png)
- Build of main before the fix (ad6f47d, the same code as v2.5.1: no code commits between v2.5.1 and it): 1P and the CPU both pick by taps (face tap, then Confirm). B1156 fixed the CPU part in 2.5.1. But the seat still says "Keyboard" (header "1P - Keyboard", after ready "Keyboard / This machine"). This is the check failing on main: context/b1160/a4s.png, a6s.png. (a5s, a8s, a9s show the picks working.)
- So the "nothing gets picked" part is the 2.5.0 bug that B1156 fixed. The player most likely still had 2.5.0 (2.5.1 came out 2026-12-13 21:16 UTC; AltStore/sideloaded APKs don't update by themselves). The "Keyboard" label was a real bug on 2.5.1 too.

## Why V13's check missed it

V13's check was "the release workflow passed (gh run list) and gh release view shows the new tag". That proves a release was published, not that the reported flow works in the shipped app on a phone, nor that players have the update. The 2.5.1 build does fix the CPU pick (verified here on Android), but V13 never ran the flow on a device, and the "Keyboard" label, part of what the player saw, was never addressed by B1156/V13. A release check for a bug-fix release should run the reported steps on the built app.

## Fix

- New `roster/seat_name.rs`: on a screen worked by taps alone (`taps_only`), the touch screen's own seat (the keyboard's seat, or the on-screen pad's once it took the seat) is named "Touch" on the roster card (header and ready card), as the home screen's seat list already does. A real controller keeps "Controller N"; off touch, "Keyboard" stays.
- Test `seat_name::tests::the_touch_seat_says_touch`, and touch_tap test `taps_pick_1p_then_the_computer_player`: singles vs CPU on phone and tablet sizes, every tap taken from what the screen draws (face, Confirm, the Add CPU card, the CPU's face, Confirm) sent as the pointer's device; both ready, the CPU on the tapped face, seat named Touch.
- After: rebuilt APK on the same emulator: header "1P - Touch", "Touch / This machine" when ready, 1P and CPU (Cody) picked by taps, "Everyone ready" (context/b1160/c4s.png, c9s.png).

## Not verified / not 1:1

- iOS: not run (the iOS Simulator shows a black screen, B1153). Android stands in, same code path.
- The player's own device and version: unknown. The conclusion that they ran 2.5.0 is inferred from the 2.5.0 build showing exactly their symptoms and 2.5.1 not.
- Menu/front-end is ours to design (no 1:1 needed).
