# B915b: a host's Start never pulls a guest who kept the lobby open into the match from another menu (2026-12-04)

## Problem
With a lobby kept open (B908 "Keep open"), the host's Start (the countdown, ready or not, B215) ended in `Event::Start`
on the away guest. The menu's poll then restored the lobby's select and launched the match from whatever menu the
guest was on.

## Reproduced
A new test, `kept_tests::a_start_while_away_does_not_pull_the_guest_in`, runs through the menu's real poll system on a
wired test `Net`. It failed before the fix: the countdown stopped from here, once (left `[]`, right `[Cancel]`).
The log is `context/b915b/before.log` (git-ignored). With the other kept tests (9 in all) it passes after the fix:
`context/b915b/after.log`.

## Fix
- `Menu::away_answer` in `crates/hst/src/play/main_menu/online/kept.rs` is called first for each event in `poll`
  (`crates/hst/src/play/main_menu/online.rs`).
  - While the lobby is kept, a Room with a countdown running, or the host's wait before one (held: downloads; wait:
    mod choices), makes this machine send Cancel. That is the guest Cancel from B215, so the start is blocked.
  - This also applies when the host is the one away: a countdown its guests started by all being ready is stopped the
    same way (test `kept_tests::a_host_away_stops_its_guests_countdown`).
- A Start that comes anyway (the Cancel arrived too late) is not launched. The kept lobby is dropped, Leave is sent,
  and the menu stays where it is.
- The old `kept_back` call in `poll`, before a launch, is gone. A Start while kept never reaches it now.
- Test support: `Net::hear` in `crates/hst-base/src/net.rs` (testing feature only) pushes an event into a wired `Net`,
  so tests can drive `poll`. `args()` in `kept/net_tests.rs` is now visible to `kept_tests`.

## Choice
"Block the start" was chosen over "ask the guest". Asking would need a prompt over other menus and a new protocol
message. Blocking uses the Cancel that already exists.

## Not verified / not 1:1
- Not checked in the running app, nor with two real machines over the network. Only unit tests on a wired `Net`.
- The host is not told why its countdown keeps stopping, since there is no protocol field for "away" yet. It can kick
  the guest.
- The guest is not told when a late Start made it leave.
- That the guest's network thread handles Leave cleanly right after a Start was read in the code, not run.
- The lobby menus are our own design (PLAN.md). There is nothing from the original to match.
