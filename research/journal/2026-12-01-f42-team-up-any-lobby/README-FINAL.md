# F42: online Team up from any lobby

## What landed

- **Lobby mode pill** (host's □, Tab, tap, or Tab on the online character select): Singles → Doubles → Tournament as
  before. From Tournament it now opens the Team up menu (Gauntlet, Challenge, Singles, Cancel) with the cursor on
  Singles, so ✕ goes on to Singles as the cycle always did (sends `Tour(false)`). Gauntlet or Challenge switch the lobby
  into team-up for everyone without re-hosting (the room turns Tournament off and doubles on). Tournament itself
  (`cup.rs`, `mode_cmd`) is unchanged.
- **Where Team up returns to**: the menu remembers the screen and row it was opened from (`Team::from`). Opened from the
  online character select (it is drawn over the lobby), its Cancel, ○, or a mode pick returns to the character select.
  Opened from the lobby, it stays in the lobby.
- **Line-up**: each machine's first player joins (the host's machine first, then guests by first seat), then a
  machine's second local player fills a team slot still free (e.g. the host alone with two controllers plays both). The receiving side already mapped local
  devices by seat count (`cup_devices`).

## Tests

- `online::team::tests`: `mode_pill_opens_the_team_menu` (updated), `ordinary_lobby_into_team_up`,
  `team_menu_from_chars_goes_back`, `second_local_player_joins`.
- `online::tests`: `online_flow_host_and_code` and `shared_select_and_host_bots` updated for the extra menu step after
  Tournament.

## Not verified / not 1:1

- Not played over a real network or on screen: unit tests only, and no `--shot` of the menu opened from Tournament.
- Going Tournament → Singles now takes two presses (menu, then ✕) instead of one.
- A second local player plays only when no other machine's first player needs the slot: with a host and a guest
  in, any second players watch (spec review: kept the F34 host-and-guest team rather than push a guest out).
- Team up is our own front-end design: nothing here is from the original game.
