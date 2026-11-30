# F9 Online tournament

## What

- The online lobby's mode switch (□ / Mode item) now cycles Singles → Doubles → Tournament. Tournament is host only.
- On Start in Tournament mode, the host gets the offline Tournament setup page. Everyone in the lobby is already entered: the host first, then each guest under their lobby name, tied to their machine.
- The host can type more names. Those play on the host's machine. Computers fill the rest of the draw.
- The host draws with the cup's seed. The cup's text goes to every machine (`Cmd::Cup`, `Room.cup`). From then on, joins are refused ("the tournament has started").
- Each guest follows the host's cup on its own Standings and Champion pages.

## Match flow

- The host waits until every guest is back on the Standings. Guests say so with `Prepared(true)`. The relay clears that at each cup match's start, so a guest still on the results screen can't miss the next start. Meanwhile the host's Standings show "Waiting for X to leave the results".
- The host sends the line-up (`Cmd::Lineup`). The relay marks each machine holding exactly one player in the match as picking (`Room.picking`). Those machines open their own character select. Everyone else shows "Ann and Bo are picking a character".
- Once both picks are in, the host sends Start.
- Machines with no seat watch the match. Rollback can't feed seatless peers, so a cup match with watchers runs in lockstep. Netplay's start then waits for the watchers' Loaded too.
- On the way back, every machine records the result into its own copy of the cup. The host's text then overrides it.
- The host's Back on the Standings (or the Champion page) ends the cup. Every machine goes back to the lobby with its old line-up.

## Code

- `crates/hst/src/play/main_menu/online/cup.rs`: new, the menu side.
- `crates/hst-base/src/net.rs`: `Room.tour` / `cup`, `Cmd::Tour` / `Cup` / `Lineup`, `Room::watchers`, the join refusal, the lockstep with watchers.
- `crates/hst-play/src/play/netplay.rs`: watchers' Loaded.
- `crates/hst/src/play/tournament.rs`: `Entrant.peer`, `Entry::online`.
- `crates/hst/src/play/main_menu/tour.rs`: hooks into the offline flow.

## Tests

- hst-base: `tournament_lobby_and_lineup`; `tournament_cup_lineup_and_watcher`, a relay test (host plus two guests, a third refused, lockstep start with one watcher).
- hst-play: `a_watcher_plays_the_same_match`, which runs 3 apps under lockstep with HST_NETPLAY=1 and checks the logs are equal over more than 1000 ticks; and `a_cup_match_waits_for_its_watcher`.
- hst `online::cup`: 7 tests, among them `players_pick_on_their_own_machine` and `match_lineup`.

## Not verified / not 1:1

- Not done by hand: the brief's check of two local instances over the relay playing a 4-entrant cup to a champion. It is covered by the relay test, the 3-app lockstep test and the menu tests, but not by a live GUI run.
- The online tournament is our own front-end. The original has none, so there is nothing to match.
- Watchers force lockstep instead of rollback for cup matches that have watchers.
- One entrant per guest machine: a guest's extra local players aren't entrants.
- Two names typed on the host's machine meet with drawn characters. Nobody picks, because one select can't seat both at once.
- The computer-match pop-up and Skip run on the host only.
- Guests see no countdown.
- The Champion page's Back returns to the lobby.
- A guest who leaves mid-cup: their entrant's seat goes to the computer (`cup_peer`). Not tested live.
- The mockup (v5) linked by the run's owner couldn't be opened from an unattended run. The layout follows the offline Tournament pages.
