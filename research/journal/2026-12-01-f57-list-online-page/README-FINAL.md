# F57: Online page for the list main menu

The list-style main menu (`HST_MAIN_STYLE=list`) Online row only opened Find a lobby once F55 dropped the Online
list. Its Online row now opens a page with the same entries as the Clubhouse's online tiles.

## What changed

- New module `crates/hst/src/play/main_menu/online/hosts.rs` (tests in `online/hosts_tests.rs`): `Screen::Online` is
  one centred column of coloured rows: Quick play, Host Singles, Host Doubles, Host Tournament, Team up: Challenge,
  Team up: Gauntlet, Team up: Daily, Find a lobby, Join by code. Each opens the lobby the Clubhouse's online tile
  opens; Host Singles and Host Doubles open a hosted lobby of that kind.
- A help line under the rows says what the chosen row does.
- Leaving the lobby, the lobby list or the code keyboard returns to this page, on the row that opened it. ○/Back on
  the page goes home, on the Online row, and lets the network go.
- Rows scroll on a short view (large Menu Size).
- The list menu's Online row, and the newer-version popup's Play anyway, now open this page.
- The Online row's preview panel words and its "Play" fact name these entries.
- `pointer/tests.rs` `stale_popup`: Play anyway now lands on this page, not the lobby list.
- New shot name: `HST_MENU=online-hosts` (with `HST_MAIN_STYLE=list`).
- Screenshots at 16:9 and 4:3 were checked by eye; they are in `context/f57/` (not in git).

## Checks

- `tools/check.sh -p hst list_online`: 3 tests pass.
- `tools/check.sh -p hst main_menu`: all 477 pass.

## Not verified / not 1:1

- Front-end menu: ours to design (PLAN.md), with no original to match.
- The page was not driven live against a real relay or peer. The unit tests check the network commands each row sends.
