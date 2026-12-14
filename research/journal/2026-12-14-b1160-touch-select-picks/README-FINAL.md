# B1160: touch character select doesn't pick; touch seat shown as Keyboard

The report (player, 2026-12-14): on a touch screen the touch player is shown as the Keyboard seat. Taps on character
cards play the tap sound but nothing gets picked. The CPU player 2's character can't be chosen by touch.

## Why V13 missed it

V13 was the 2.5.1 release task. Its check was that the release workflow passed and the new tag exists on GitHub. It
never ran the character select on a phone, so it could not see any of this.

## Reproduction (before the fix)

Target: Android, the one named in the report. I used my own read-only emulator instance of the hst34 AVD (port 5632,
swiftshader), with an x86_64 APK built by `HST_ABIS=x86_64 tools/apk.sh` from this branch before any fix. No code under
`crates/hst/src/play/main_menu` changed between v2.5.1 and this branch's start, so the select is 2.5.1's (the title
shows v2.5.1 - f54b8c0+).

- Title → Match → Singles: 1P's card header says "Keyboard" under "1P" (and "1P Keyboard / This machine" once ready).
  This is the label part of the report. It FAILS on main as reported.
- Picking by taps worked on this build. A tap on a face showed it with a Confirm button (not picked, by design since
  F147). Confirm picked it. A tap on the open 2P card ("Tap to add CPU") added a computer player. A tap on a face in
  its grid showed it on the CPU's card with Confirm. Confirm picked it and the screen went to "Ready to play?".
- So the "nothing gets picked" part did NOT reproduce on Android with 2.5.1's code. The likely cause: the player expected
  the first tap to pick (since F147 a tap only shows the face, and Confirm picks), or had an older build.
- The iOS Simulator can't show the game here (black screen, B1153), so iOS was not tried.
- Test before the fix: `the_touch_seat_is_named_touch` (`roster/touch_tap_tests.rs`) failed on main: left "Keyboard",
  right "Touch".

Captures (git-ignored): `context/b1160/run1/` (s4: the Keyboard label, s5: 1P face shown with Confirm, s8: CPU face
shown with Confirm, s9: both picked).

## Fix

The touch screen's seat (the keyboard's seat on a phone worked by taps) is named "Touch" wherever the select names a
device (`dev_name` in `main_menu.rs`, when `title_bar::taps_only()`): the roster card's header, the ready card, the
"Ready to play?" plate, the controllers screen, and the title's "Player 1:" line. Off touch it stays "Keyboard".

## Tests

- `the_touch_seat_is_named_touch`: fails on main, passes with the fix.
- `touch_tap_picks_for_the_computer_on_a_phone` (`roster/lab_tests.rs`): runs the whole tap path a phone takes, with the
  game's own finger hit test for each tap. 1P taps a face, Confirm, a tap on the open card adds the CPU, a tap on a face
  in its grid shows it on the CPU's card, and Confirm picks it for the CPU. It passes on main too. It is a guard, and
  it matches what the emulator showed. Landscape phone only: upright, a native test can't tell that the select is
  being played by touch.
- All `touch_tap` tests pass. `daily_doubles_tier_two_plays_both_picks` fails on main without this change too (filed
  as B1164).

## Not verified / not 1:1

- The "taps don't pick" part could not be reproduced (Android emulator, 2.5.1's code). It needs the person to try on
  their phone with this build: tap a face, then Confirm, for you and for the CPU.
- Not run on iOS: the iOS Simulator shows a black screen here (B1153).
- Front-end only, ours to design: nothing to match against the original.
