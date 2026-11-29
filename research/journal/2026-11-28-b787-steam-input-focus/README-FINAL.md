# B787 Steam Controller (2026, puck 28de:1304) does nothing when launched from Steam.

## Problem

Launched from Steam as a non-Steam shortcut, OpenTennis got no presses from the Steam Controller. The puck streamed
HID reports (about 265 per second) and the virtual pad 28de:11ff was open, but no key or axis event reached any evdev
node over 60 s of presses.

## Cause (from Steam's own logs, `~/.local/share/Steam/logs`)

- `controller.txt`: at every launch from the shortcut (AppId 2948256430; launches 18:55:58, 18:57:48, 18:58:12 and
  19:00:14 on 2026-11-28), Steam logs `OnFocusWindowChanged to window type: k_nGameIDControllerConfigs_Desktop, AppID 413080`,
  then `Queueing activation for controller: 0 app: 413080` (Desktop layout) or 769 (Steam UI).
- The game's own config is only warmed (`Controller 0 uses xinput : true (warmed config for app 2948256430)`,
  `Add to Config Cache Request 0 2948256430`). It is never activated: there is no `Queueing activation ... app: 2948256430`
  in `controller.txt` or `controller.previous.txt`, and no focus change names any non-Steam shortcut.
- The layout chosen for "opentennis" was `controller_neptune_gamepad_fps.vdf` (SetSelectedConfigForApp at 17:26:17 and
  18:57:45), so the Gamepad layout was set. It never became the active one.
- Why: Steam picks the active Steam Input layout from the focused window, and it learns focus through X11. Steam runs on
  XWayland (hyprctl shows `xwayland=true`). OpenTennis opened a native Wayland window (Hyprland, `WAYLAND_DISPLAY=wayland-1`),
  which Steam cannot see. Focus therefore counts as the desktop, the puck stays on the Desktop layout (mouse and keys), and
  Steam's virtual pad gets no events.
- Earlier launches of a shortcut on 2026-10-09 had `WAYLAND_DISPLAY=` in their launch options, which forces X11. That was
  the same workaround by hand.
- Steam's `SDL_GAMECONTROLLER_IGNORE_DEVICES` for the launch (logged by B786's startup line) names Valve ids 0x28de/0x1002
  to 0x1206 and more, but not 11ff. It is not the cause.

## Fix

- `seats::x11_for_steam_input()` in `crates/hst-base/src/seats/steam_pads.rs`, called first thing in `main`
  (`crates/hst/src/main.rs`, Linux only, before `dev_env` so `HST_WAYLAND` survives ship builds). When started by Steam
  (`SteamGameId` or `SteamAppId` set) on Linux with both `DISPLAY` and `WAYLAND_DISPLAY`/`WAYLAND_SOCKET` set, it drops the
  Wayland variables so winit opens the window on XWayland. `HST_WAYLAND=1` keeps Wayland.
- A log line `pads: started by Steam on Wayland: window on X11 …` records when it happens.
- Decided in the game, not in the launch options of `tools/steam/add-to-steam.sh`, so shortcuts added by hand get it too.
- Test: `steam_pads::tests::x11_only_for_steam_on_wayland_with_xwayland`.

## evdev / hidraw counts

- Before (user's live report 2026-11-28, B786 build): puck hidraw about 265 reports/s; 0 key or abs events on any evdev
  node over 60 s of presses; virtual pad event31 open.
- After: not measured.

## Not verified / not 1:1

- Not checked live: launched from Steam, with Steam Controller presses moving the menus, and the after counts. The run was
  unattended. The Steam Controller was turned off (`controller.txt` 19:00:28, "Turn off Steam Controller"). Launching the
  user's Steam shortcut, or replacing their installed build in `~/Documents/games`, was not done in a runner task.
- Next launch from Steam with the new build: `controller.txt` should show `OnFocusWindowChanged` naming app 2948256430 and
  `Queueing activation for controller: 0 app: 2948256430`. The game log should show the new `pads:` line.
- The debug build that would show the window opening on XWayland was stopped by the user. X11 itself is known to work
  (earlier launches with `WAYLAND_DISPLAY=` ran).
- On XWayland with a scaled monitor, Hyprland may scale the window (possible blur). Not looked at.
- Not 1:1: not gameplay; no original-game behaviour is involved.
