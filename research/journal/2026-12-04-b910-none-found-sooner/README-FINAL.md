# B910: Find says none found after ~3 s (2026-12-04)

Follow-up to R22 (`../2026-12-04-r22-mod-wire-and-none-found/`). Same release `hst` (13:15 main), real n0 relay and
mainline DHT, one machine on a home LAN.

## Problem
Online Find said "No open lobbies found" only after its slowest lookup, the DHT board (8-17 s; R21/R22 measured, median
11-13 s). It should decide once the quick lookups answer: board slots 2-4 s, LAN wait 3 s. B913 asked for the same
thing and is a duplicate of this task.

## Reproduced
A new test, `none_found_once_the_quick_lookups_answer` (`crates/hst/src/play/main_menu/online/find_page.rs`), failed on
main: after the LAN's and the slots' answers the page still said "None found yet: still looking..." (finding 1, not 0).
The before log is in `context/b910/before.log` (git-ignored).

## Fix
- `net.rs` Find now sends `FINDS = 2` counted lists natively: the LAN wait and the slots. The browser's list stays 1.
- The board's list is merged into the quick lookups' answers when it comes first. When it comes after them, it is sent
  as one extra `Found`, and only if it lists a lobby.
- The "couldn't read the lobby list" failure is decided at the same point.
- Quickplay is unchanged: it still takes the first fitting lobby from whichever list answers.

Late board list consumers:
- The Find page shows its lobbies and clears a stale failure.
- The Clubhouse Find-a-lobby tile's count takes the late list too (`lobby_count.rs`, `late` flag).
- `hst net find` waits up to 20 s after the answer for the board's list.

## Checks
- The page test `none_found_once_the_quick_lookups_answer` passes.
- Net test `find_decides_without_the_board` (`hst-base` `net.rs`) checks the order: board last and empty gives 2
  answers; board last with a lobby gives 3; board first is held and merged.
- Live `hst net find`, twice on this network: both answers at 3.05 s. In R22 the deciding answer came at 8-14 s.
- Spec review found two gaps: the tile count and the CLI dropped the late board list, and a stale failure stayed set.
  Both are fixed.

## Not verified / not 1:1
- Not checked in the app's window; only the tests and the CLI were run.
- A lobby found only on the board, after a failed slots read, is not added to the Clubhouse tile until the next search
  (30 s).
- The Online menus are ours to design (PLAN.md), so no 1:1 against the original applies.
