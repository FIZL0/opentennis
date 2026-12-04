# B904: Gauntlet doubles keeps the second human

## Problem

In a Gauntlet doubles run with a second human, Next Match or Play again launched the next match with a computer
partner instead of keeping 2P.

## What I found

- The menu-level path (join on the select, play, win, Next Match, Play on the Ladder) already kept the partner
  seated in a unit test. The menu keeps `gauntlet.partner_dev` across the match.
- Two ways the partner still became a silent CPU:
  1. The pause menu's controller assignment can move seats during the match. `pause::seats_back` updates
     `Menu::seats` and `p1` on return, but not `gauntlet.partner_dev`. The next launch then seated a stale device,
     or none when it equalled the new 1P's device.
  2. The partner's pad was unplugged or went flat. `Menu::args` maps a pad that is not in the connected list to no
     seat, which means a CPU.
- I could not pin which one the user hit. No log of the session showed a doubles Gauntlet launch.

## Fix

- `gauntlet_partner_back` (`crates/hst/src/play/main_menu/gauntlet/partner.rs`) is called in `gauntlet_back` right
  after the match. It sets `partner_dev` to the device on seat 1 as the match left it (Keys or a pad, never 1P's).
- `gauntlet_partner_gone(pads)` (same file) is called from the Launch effect in `step_sys.rs` before the flags are
  built. On a doubles run whose partner pad is no longer connected, or is now 1P's device, the launch is called off
  and the run's rules are restored. The character select opens (`gauntlet_rung_pick`, now `pub(super)`) with the
  partner seat open to join. If nobody joins, 1P picks a computer partner as before.

## Tests

`crates/hst/src/play/main_menu/gauntlet/tests_doubles.rs`:

- `next_match_keeps_the_second_human`: two humans, win, Next Match, Play. Seats are `[Keys, pad, None, None]` and
  all bots are false.
- `next_match_follows_the_partner_onto_another_pad`
- `partner_pad_gone_opens_the_select_to_join`

All 45 gauntlet tests pass.

## Not verified

- Not driven in the running app with two real controllers. The run was unattended and had no real second pad.
- A run resumed after restarting the app still launches with a computer partner on Play. Whether the partner was
  human is not saved (`partner_dev` is deliberately not kept), so there is nothing to fall back on. Select on the
  Ladder lets 2P join.
- Front-end only. There is no original to match; menus are ours (PLAN: menus are not 1:1).

## After review

The spec review found that a partner moved onto 1P's controller in the pause menu still ended up as a silent computer
partner: `gauntlet_partner_back` cleared `partner_dev`. Now it updates `partner_dev` only when seat 1 has a different
controller and otherwise keeps the last one, so the launch check sees that it's 1P's and opens the select. Test:
`partner_on_1ps_controller_opens_the_select`. `step_sys.rs` (not on the task's file list) got the one call at
Launch, the only place that knows which pads are connected.
