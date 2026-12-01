# F55 Name and Relay in Settings › Online & Mods

Concept K10 option 1. Name and Relay move into Settings › Online & Mods, and the old screens they replaced go.

## What moved

- Settings › Online & Mods now starts with two rows: **Name** (✕ opens the name keys; Save keeps it in `online.txt` and returns to the Name row) and **Relay** (dropdown: n0 (public), Off (LAN), Own relay...; ◀ ▶ step n0 / Off / your own relay once a URL is set).
- Own relay... opens the URL keys: type or Paste an iroh-relay `https://` or `http://` URL. Save checks it parses, switches to it and keeps it in `online.txt`. Back leaves the relay as it was.
- New module `crates/hst/src/play/main_menu/online/settings.rs`.

## What was removed

- The old Online list screen. The Clubhouse's Online switch tiles open lobbies directly; its online pills are Find a Lobby and Join by Code (the Name & Relay pill is gone).
- The Team up pop-up over the Online list (the lobby's own Team up pop-up stays).
- The Tournament row on the offline Mode list when the Clubhouse is on (the Tournament tile is the way in; Back from its setup returns to that tile).

## Decisions

- Name and Relay read and write `online.txt`, not `settings.txt`.
- The Settings' Online & Mods tab loads `online.txt` only; it does no lobby search.
- Both rows are locked while Settings is open over a lobby or select, or while a lobby is up or on its way. Changing them refuses with a buzz and "Change it from the main menu's Settings, outside a lobby or a match's setup."
- Continue on an online save hosts its lobby at once (there is no Online list to pick Host on).
- Back from online pages returns to the tile that opened them, else Match's tile.
- A late lobby line-up that arrives on the Clubhouse is ignored.

## Tests

- `tools/check.sh -p hst`: 538 passed.

## Shots

- `context/f55/run1`: mod-settings.png (16:9), mod-settings-43.png (4:3), name.png, name-phone.png (portrait phone), relay-url.png.
- `context/f55/run2`: name.png, relay-url.png (name keys at 16:9, relay URL keys).

## Not verified / not 1:1

- Menus are ours to design (PLAN.md), so there is no PCSX2 comparison.
- The relay URL keys still draw alone on the "Online" titled screen, not over Settings.
- No live network test of switching relays; unit tests only.
- The phone name shot (name-phone.png) was taken before the locked-note fix for shots (fixed in the shot sample only).
