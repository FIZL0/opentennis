# B930 — Online Tournament from the Clubhouse: one popup

## Report

With Online on, Clubhouse Tournament showed the cup's Singles/Doubles/Back popup. Then the lobby's "Team up" mode popup opened on top of it right after.

## Reproduce

Reproduced: no, live.

- Ran the release build of main (382b5249) with scripted keys (`tools/shot.sh` + `HST_KEYS`): Enter past title, E (Online on), → to Tournament, Space; then ↓ Space for Doubles.
- Five runs: slow pick; fast pick before the lobby finished opening; 1280×720 and 900×416 (phone-shaped) windows; plus Tab afterwards.
- Each time: one popup, then the cup's "Who's playing?" with nothing over it.
- Could not get the Team up popup to appear live with the keyboard.
- Not tried: a real gamepad (shot runs read no pads) and touch.

## What showed it

A unit test. While the cup's format popup is up, anything that reaches the host's mode-change path (the lobby's mode pill, △, or Tab handler) opened the Team up menu and switched the screen to the lobby under the format popup. That is the two-popups shape reported.

On main's code the test fails with:

```
left: ((false, true), Lobby) right: ((true, false), Tournament)
```

(message: "△ over the format popup: nothing more").

## Fix

1. The mode menu refuses to open while the cup's format popup is up over "Who's playing?".
2. Opening the format popup closes any Team up / lobby Tournament menu left open.
3. The Team up menu's row that takes the lobby out of Tournament/team-up back to a plain lobby is renamed from "Singles" to "Match" (the Clubhouse's own name for a plain lobby match).

Both popups already use the one shared rows popup look.

## Check

- Test `clubhouse_tournament_puts_up_one_popup` in `crates/hst/src/play/main_menu/online/popup_focus.rs`: Clubhouse Tournament online → one popup → lobby opens on Tournament → △ does nothing more → Doubles → lobby cup, no Team up; △ in the lobby opens Team up with "Match" under Tournament.
- `tools/check.sh -p hst online`: 159 passed.
- Shots in `context/b930/` (not committed) of the format popup, the cup after Doubles, and the Team up popup at 1280×720 (16:9) and 900×416 (phone). All lay out right, one popup at a time.

## Not verified / not 1:1

- Live repro of the reported second popup: not reproduced with the keyboard. Gamepad and touch paths were not driven live (shot runs read no pads; no scripted taps). The fix closes the path the unit test shows; the person should try it on their device.
- Front-end menus don't have to match the original (PLAN.md), so there was no comparison against the PS2 game.
