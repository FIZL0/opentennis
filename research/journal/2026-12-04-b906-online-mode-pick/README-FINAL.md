# B906 — Online Match asks Singles or Doubles; the mode pill switches while finding

## What changed
- Online's Match (Clubhouse Match tile with Online on; list menu's Online > Quick play) now opens the same Singles/Doubles page offline Match shows. ✕ looks for (or opens) a lobby in that mode; ○ goes back where Online was opened. The lobby opens already set to the picked mode (Doubles = 4-seat layout).
- While "Finding a lobby... / Joining..." shows, the select's mode pill (□ / Tab, or a tap) stays live for 1P: switching it leaves the search and starts a new quick search in the other mode. It also works in the short "Creating lobby..." window, where the search gave up and is opening its own lobby; that lobby is dropped.
- A lobby that a dropped search found or opened can still come in after the switch. The menu counts the searches it asked for that haven't started yet. Each search start is announced by the net layer's "Looking for a lobby..." status, now a shared constant `net::QUICK_LOOKING`. Any lobby arriving while a search is still waiting is ignored. This works even when the mode matches (Singles→Doubles→Singles).
- The net layer's quick-match lookup now listens for commands while it searches. A Leave or a new Host/Join/Quick/Find/Peek cuts the lookup short, so it doesn't go on to host a lobby nobody wants. Name, courts and seat changes are kept.
- Code: crates/hst/src/play/main_menu/online/quick_mode.rs (new), quick_tests.rs (new), hooks in online.rs, online/lobby.rs (pill glyph while finding), menu_impl.rs (the pick's key handling), hosts.rs (Quick play help text), crates/hst-base/src/net.rs (cancellable lookup and the constant). net.rs and menu_impl.rs aren't on the task's files list, but the change needs them.

## Reproduction
- Before the fix, 3 of the 4 new quick_tests failed on the old code: no pick, pill dead while finding, and a dropped search's lobby accepted. Logs: context/b906/before.log and after.log (scratch, not in git).
- After: `tools/check.sh -p hst online` passes 132 tests and `-p hst-base net` passes 71. The quick_tests now include pill_switches_while_creating and a Singles→Doubles→Singles stale-lobby case.
- --shot captures in context/b906/run5/: 1-pick, 2-pick-doubles, 3-finding-doubles (4 seats, Tab Doubles pill), 4-switched-singles (2 seats after Tab).

## Decisions
- Joining by code or from Find a lobby keeps that lobby's own mode. The pick applies only to the quick match. Find a lobby is unchanged.
- Switching to Doubles while finding adds no extra local seats, the same as picking Doubles up front. Switching to Singles clears seats 2–4 on this machine.
- The spec review asked for two fixes, both made: the pill was dead while the lobby was being opened, and a dropped search's lobby in the same mode was accepted.

## Not verified / not 1:1
- Front-end only: no PINE or oracle proof needed (PLAN: menus are ours to design).
- The stale-lobby filter relies on the net layer emitting "Looking for a lobby..." once per quick search, in order, before that search's lobby. Unit tests cover this; a real relay race wasn't exercised.
- No live two-machine test of a switch while another player is joining. The shot run did contact the relay, but no second player was present.
