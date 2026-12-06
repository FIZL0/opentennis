# B950 — Find a lobby with your own lobby kept open shows the lobby list

## Report

iPhone, build 2.0.1. With Online on, host a lobby (code S4AK, "Online, joinable"), then back home. Find a lobby
showed that hosted lobby's roster under a "Find a lobby" title instead of the list of lobbies to join.

## Cause

B908/B929 keep a lobby open when you back out of it. Every online Clubhouse tile reopened the kept lobby first
(`Menu::club_online` → `reopen_kept`), Find a lobby included. The title follows the tile that opened the page, hence
"Find a lobby" over the roster.

## Fix

Find a lobby never reopens a kept lobby.

- The network's hosting loop answers no search while a lobby is open, so the kept lobby is left first
  (`Cmd::Leave`, `kept_drop`). Then the search goes out and the list (`Screen::Lobbies`) opens.
- With someone else in the kept lobby, the same Leave / Cancel popup as switching Online off asks first.
  Help line: "Find a lobby: your lobby closes for everyone in it." for a host, "Find a lobby: your seats open for
  others." for a guest. Cancel keeps the lobby and stays home. Online stays on either way.
- Two older tests (`online/kept/always_tests.rs`, `online/kept/cup_team_tests.rs`) asserted that Find a lobby
  reopened the kept lobby. They now use another tile (Match).

## Reproduced and verified

- Reproduced: yes. New test `crates/hst/src/play/main_menu/clubhouse/tests_find_kept.rs` (host from Match with
  Online on, Back home so the lobby is kept, ✕ on Find a lobby). On main's code it failed: the screen was Chars (the
  lobby's select), and the only network command was `SteppedAway(false)`, with no search.
- After the fix both tests pass. All 706 main_menu tests pass.

## Captures

Kept in `context/b950/run1/` (not in git):

- `before.txt`: failing test output.
- `after-lobbies.png`: `HST_MENU=lobbies tools/shot.sh`, the Find a lobby list page with sample lobbies.

## Decision

Leave the kept lobby rather than keep it hosted while searching. Searching while hosting would need the network
thread (`hst-base` `net/thread.rs`) to run a lobby search inside its hosting loop. Joining a found lobby would have
to leave the hosted one anyway.

## Not verified / not 1:1

- Not tried on a phone or with real networking. The tests drive the menu with simulated network events.
- The `--shot` is the preset list state (`HST_MENU=lobbies`). It is not reached through hosting and backing out,
  since a shot run can't host a real lobby.
- Not 1:1 with the original game: the online lobby is our own feature, so there is no original to compare.
