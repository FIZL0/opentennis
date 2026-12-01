# F32a — First server as a match setting

## What landed

- `Score::first_server(server, players)` in `crates/hst-sim/src/score.rs`: a fresh match where that player (0-3; one not on court, 3P or 4P in singles, gives 1P) serves the first game from the deuce court. The rotation counter starts at that player, so the usual order (server = rotation % players) carries on from them. In doubles the pick sets the serving team. Player 0 equals `Score::new()`, the original's start. The receiver rule for a game's first point moved into a small helper, `receiver_of`, shared by `next_point` and `first_server` (same behaviour).
- `--first-server N` flag (0-3 by match slot, default 0 = 1P): `crates/hst-play/src/play/first_server.rs` (`FirstServer` resource, `from_args`, `flag`, `apply`). `crates/hst/src/main.rs` inserts it on both match launch paths (command line and menu-started matches). `setup` applies it right after the match is built and before the characters load: it replaces the score and re-places the players for the first serve.
- With 1P (`FirstServer(0)`), `apply` returns at once, so the match is built exactly as before: no sim RNG draw, no timing change. Replay tests are untouched.
- The rotation after a tiebreak (the next set opens one rotation after the tiebreak's first server) follows from the chosen start with no extra code.
- `flow.rs` needed no change: serve placement already reads the score's server and receiver.

## Tests

- `crates/hst-sim/tests/first_server.rs`: default equals the original; singles with 2P serving first and rotation alternating; doubles with each of the four players, the rotation order, and the partner receiving on the ad court; 3P standing where 1P would serve from; the next set after a tiebreak; a player not on court (3P/4P in singles) gives 1P.
- hst-play `offbeat_first_server_reaches_the_match`: a 4-CPU doubles match on the disc with 3P first. 3P serves the first game from 1P's spot, then 4P's game. Without the flag, 1P serves.
- hst-play `offbeat_first_server_flag_round_trips`.

## Left for F32b

The menu side: Random as the default, an Offbeat Rules row, the confirm strip, saves and rematches, and the online host pick. All of it passes `--first-server`.

## Not verified / not 1:1

- Not checked against the original game over PINE. The original has no first-server choice (1P always serves first), so there is nothing to record. The non-default starts follow the original's own rotation rule and are proven by the sim tests only.
- The in-app restart after a match ends without a menu (the headless/demo loop, `Score::new()` in `play.rs` on match over) still opens the next match with 1P serving. Menu rematches are F32b's.
