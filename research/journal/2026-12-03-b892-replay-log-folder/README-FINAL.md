# B892: replay logs went into the player's data folder

## What was wrong

A bug-report replay (`HST_REPLAY`) wrote `hst-log.txt` (the unwatched-output log) and the Steam log into the
player's real data folder. It also rotated their own `hst-log.txt` to `hst-log-previous.txt`.

Cause: replay setup calls `disc::data_dir()`, which is a `OnceLock` cache, before it sets `HST_DATA` to the
replay's scratch folder. So `data_dir()` kept returning the real folder, and `main.rs` logged there.

## What changed

- `crates/hst/src/main.rs`: new `fn log_dir(iso)`. During a replay (`bug_record::replaying()`) it returns
  `store::dir(iso)`, the replay's scratch folder (`store::init` takes `HST_DATA`). Otherwise it returns
  `disc::data_dir()` as before. `logfile::unwatched_to` and `steam_log_to` both use it.
- Non-replay launches are unchanged, including `HST_DATA` runs, which still log to `data_dir()`.
- `crates/hst-base/src/bug_record/replay.rs` needed no change.

## Verified

Ran `target/debug/hst` with `HST_REPLAY` set to a real bug-report zip. `XDG_DATA_HOME` pointed at a scratch
folder holding a sentinel `hst-log.txt`, `TMPDIR` was a scratch folder, stdout and stderr went to `/dev/null`
(so the unwatched log engages), and the run had a 25 s timeout. Afterwards the sentinel log was untouched and no
`hst-log-previous.txt` appeared. The game's log was in the replay's scratch folder (`hst-replay-<pid>`).

## Not verified / not 1:1

The Steam-log path (`steam_log_to`, which needs `SteamDeck=1` or stderr as a pipe or socket) was not run live.
It takes the same folder as the unwatched log, which was run. Nothing here touches gameplay, so no comparison
with the original applies.
