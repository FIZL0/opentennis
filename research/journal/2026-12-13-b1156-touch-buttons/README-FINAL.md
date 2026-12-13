# B1156: touch buttons on a computer player's card and on picking again

The user's report: on a phone, a computer player's card at character select never gets the touch controls (the
Confirm button, the costume's < and > buttons), and tapping your own card to choose again doesn't bring them back
either. (The first reading, "a second tap on the face should confirm", was wrong: the user corrected it.)

## Causes

1. A tap on a face for a computer player runs on the computer player's cursor copy (B799's hover cursor). The tap
   marked the face as shown on that copy, and the copy was thrown away when the card was restored, so the card
   never left "Tap a player" and never had Confirm or the costume buttons.
2. Tapping your own card once a computer player is added un-readied you, but the screen kept picking for the computer
   player (it was still the one waiting for your device), so your own card wasn't the one the taps picked for: no
   buttons.

## Fix

1. The card keeps the "face shown" mark the tap made on the cursor copy.
2. Picking your own card again parks any not-yet-ready computer player your device was picking for; once you confirm
   your own pick, the computer player's pick comes back (it is then the one waiting for the lead device again).

## Check

Two tests in `roster/touch_tap_tests.rs`: `a_computer_player_gets_the_touch_buttons` and
`picking_again_gets_the_touch_buttons`. On main's code (the two fixes reverted, tests kept) both failed:

    a_computer_player_gets_the_touch_buttons ... panicked: a tap shows the face with Confirm and the costume buttons
    picking_again_gets_the_touch_buttons ... panicked: 1P picks again

With the fix both pass, and all 935 `main_menu` tests pass. The user tried the desktop build with `HST_TOUCH=1`
and asked for the patch release.

## Not verified / not 1:1

Front-end only (ours to design); nothing to match against the original. Not run on a real phone: the desktop touch
layout and the tests stand in.
