# F74: one online match code per game session

Task: the match code is made the first time any Online option opens and kept until the player quits. Leaving the
lobby, switching mode with Square, or going back to the Online menu never makes a new code, so the code server
isn't sent a new code each time.

## What changed
- `crates/hst-base/src/net.rs`: a process-wide `SESSION_CODE` (with the tickets this session wrote under it).
  `net::session_code()` makes it on first call. `roll_code` shows the session code instead of a fresh `new_short()`.
- `roll`, native only: one lookup. If a fresh record holds a ticket this session didn't write (someone else's live
  lobby took the code after ours closed, about 1 in a million), it rolls a new code as for any taken code;
  otherwise it writes over the record directly. The browser build keeps its old behaviour (B527).
- `crates/hst/src/play/main_menu/online.rs`: `online_open` calls `net::session_code()` when any Online option opens
  a lobby or join, so the code exists from the first Online option. Nothing reaches the code server until a lobby
  is hosted.
- Every lobby-code publish (the roll and the periodic republish) goes through `publish_code`, which records the code
  and its ticket as this session's.
- Square mode changes never re-host (they send TeamUp, Doubles or Tour to the same lobby), so they keep the code.
  Leaving and hosting again was what made new codes.
- Test: `one_short_code_per_session` (hst-base).

## Decision
"The party" is read as the lobby's people. Square mode switches already keep everyone. Leaving a lobby still drops
its guests, and a new lobby still starts with 1P alone (B392). Neither changed.

## Not verified / not 1:1
- Not tried live against the code server or DHT (no second machine in an unattended run). The reuse path is covered
  only by the unit test of the session-code helpers. The DHT put/lookup code itself is unchanged.
- Menus and the online flow are ours. The original game has no online, so there is nothing to match against.
