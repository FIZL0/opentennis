# B889: the folder window no longer ties up the terminal

## Problem

After Save Bug Report on desktop, the folder window (`xdg-open`, which opened Dolphin here) stayed attached to the terminal hst was started from. The terminal stayed busy after the game quit and filled with the file manager's log spam.

## Cause

`modstore::open` spawned the opener (`xdg-open` / `open` / `cmd start`) with the game's stdin, stdout and stderr, and in the game's session and process group. The opener's output and job control stayed on the terminal.

## Fix

`crates/hst-base/src/modstore.rs`: new `detach(&mut Command)` helper, used by `open` (so mod store links get it too).

- All desktop platforms: stdin, stdout and stderr go to null.
- Unix (Linux, macOS): a `pre_exec` `setsid()` gives the helper its own session and process group, away from the terminal's job control, Ctrl+C and hang-up.
- Windows: null stdio only; no session change needed.

## Test

`opener_is_detached` (Linux only): runs `sh` through `detach`, then reads `/proc` to check fds 0, 1 and 2 are `/dev/null` and the session id equals the shell's pid. Passes.

## Not verified / not 1:1

- The by-hand check (start hst from a terminal, Save Bug Report, quit, terminal returns to the prompt and stays quiet) was not done. The run is unattended, and opening a file manager would pop a window on the user's desktop.
- macOS and Windows were not run; only built for Linux here.
- No original-game behaviour is involved (front-end only).
