# B981 Profile pop-up's Name row: could not reproduce

State: READY. The person has to try it on the device where it failed.

## Report

Home's name chip opens a Profile pop-up. Choosing its Name row (it shows
"Set your name") does nothing. It should open the name keys by tap, click
and ✕ on desktop, phone and Steam Deck/controller.

## Result

reproduced: no

Reproduced: no. Nothing in the desktop build or in the tests failed to open the keys.

Tried on main's code (commit d820f0d, v2.3.0 and later):

1. Real game, desktop, release build, driven by HST_KEYS (keyboard Enter = ✕)
   with HST_TRACE: splash, Up, Right to the chip, Enter opens the Profile
   pop-up, Enter on Name opens the name keys over home ("Your name (the other
   players see it)", PLAYER_). The pop-up is gone and home is dimmed underneath.
   Same result with Online switched on (Q) first. Screenshots are in
   context/b981/run2 and context/b981/run3 (git-ignored).
2. Unit test: ✕ then ✕, and a tap on the chip then a tap on Name (through
   Menu::point and the drawn hits; the hit on top really is the Name row), with
   the keyboard or a controller as the lead device, seated or not. The keys open
   every time and stay open after the per-frame calls (profile_due, club_return).
   After a tap too, the keys stay open a frame on, and they are drawn over home
   with the pop-up down under them.
3. Test running the real pointer system (Bevy App, touch down/up events) frame
   by frame, with the live Clubhouse per-frame work (squash firing via
   club_due, club_return). A tap on the chip opens the pop-up, a tap on Name
   opens the keys, and they are still open 30 frames later. Taps are sent as
   the menu's real pointer device.
4. The same frame loop with a real left mouse click (MouseButtonInput events,
   cursor set on the row) through the real pointer system. A click on the chip
   opens the pop-up, a click on Name opens the keys, still open 30 frames later.
5. With an online page's go set, ✕ on Name only plays the "no" sound and the
   pop-up stays up. This pins the by-design lobby lock (see Code read).

## Code read

- pointer/point.rs: a press on a tapped row does ✕ (choose(i), then
  step(dev, OK)). So the brief's guess that a tap only moves the selection is wrong.
- profile_step on Name calls name_keys_from_home unless online_rows_locked()
  is true. That is the case in a lobby, in Settings over a lobby, or on an
  online page's go set. In that case it only plays the "no" sound, and the
  pop-up's help line says "Change these outside a lobby or a match's setup."
  This is by design and is the likeliest way a person sees "nothing happens".
- Daily challenge's "Set your name for the leaderboard" line: its tap sends the
  same press as Start (N / pad Start), which the existing daily test covers.
  Not driven live.

## Landed

Tests only, in crates/hst/src/play/main_menu/clubhouse/tests_profile.rs:
- profile_name_row_opens_the_keys_by_tap_and_ok
- profile_name_row_live_taps
- profile_name_row_live_clicks
- profile_name_row_locked_in_a_lobby

Plus pointer/tests.rs: MOUSE_TESTS is now visible to main_menu, so the click
test shares its lock.

No game code changed. Not committed.

## Not verified / not 1:1

- A click from a real OS mouse in the running game. The click path is tested
  through the pointer system (profile_name_row_live_clicks), but injecting a
  real click into a lowered window would hit the user's desktop.
- iPhone/Android native and the web build (system keyboard / IME behaviour).
- A real Steam Deck.
- The Daily line, live.
- The front-end does not have to match the original (PLAN.md), so there is
  nothing to match 1:1 here.

## Next (for the person)

Try choosing Name on the Profile pop-up on the device where it failed. If
nothing opens, reply with:
- whether the pop-up's bottom line read "Change these outside a lobby or a
  match's setup.", and
- whether a lobby was open.
