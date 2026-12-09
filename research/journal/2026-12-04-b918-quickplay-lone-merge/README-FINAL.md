# B918: two lone Quickplay players merge into one lobby (2026-12-04)

Problem: two players pressing Online Match at about the same time, with no open lobby, each opened their own lobby
(B907 hosts at once). A hosting machine never searched again, so both waited alone for the whole session.

## Change
- A Quickplay host's room is marked `quick`. Its listing carries `lone`: a Quickplay lobby, public, with only the
  host's own players in it.
- While its lobby is lone and nobody has joined, the host keeps looking every 10 s for another lone Quickplay lobby of
  the same mode whose players fit (`Listing::merge_target`). It checks the board slots, the DHT board and the LAN
  listings, as Find does.
- Only one side moves. The lower endpoint ID leaves for the higher one; both hosts compute this the same way. Before
  leaving, the host pings the target, and a target that doesn't answer is skipped.
- The leaving host overwrites its listing as full/private straight away (not after the 10 s listing gap), closes its
  lobby, and joins the other lobby as a guest with its players' picks.
- The menu gets `Event::Merging`: the host is no longer hosting but still finding, the status reads "Found another
  player: joining their lobby...", and no failure screen appears.
- If that join fails, the lobby opens again as it was (with any picks changed during the join), that target is never
  tried again, and the menu's failure is only a status line (the B545 path).
- Code:
  - `crates/hst-base/src/net/thread/merge.rs`, new: the rule and the merge.
  - `hosted` in `crates/hst-base/src/net/thread.rs`: the host loop, which can now return a merge target.
  - `Room::lone`, `Listing::lone` and `merge_target` in `crates/hst-base/src/net.rs`.
  - `quick_mode::merging` and the `events.rs` arm in the menu.

## Tests
- `net::thread::merge::tests::the_rule_picks_one_side`: the rule.
- `two_lone_quickplay_lobbies_merge`: two network threads on a local DHT testnet merge in about 5.3 s, and exactly one
  sends Merging.
- Menu tests `quick_mode::merge_tests::a_merging_host_joins_as_a_guest` and
  `quick_mode::merge_tests::a_failed_merge_opens_the_lobby_again`.

## Measurements
Method: real n0 relay and mainline DHT, one machine, two `hst net quick doubles` processes started together, 45 s each.
The script is in the session scratchpad.

| case | result |
|---|---|
| before (main's binary) | both Hosting at 3.05 s; each lobby stayed at 1 seat taken for all 45 s |
| after | merged at 12.3 s, 6.2 s, 8.2 s and 6.3 s; each run shows Merging, then "Joined" 0.05 s later; both machines see one lobby with 2 seats taken |

One earlier after-run was spoiled by the previous run's dead lobby still being listed. That is a 30 s dial timeout which
predates this task. After the review fix (a merged-away listing is overwritten at once), two back-to-back runs both
merged cleanly.

## Not verified / not 1:1
- Not tried in the real menus by eye: CLI and tests only. One machine, two processes; no two-home internet test.
- A browser (wasm) host doesn't look for a merge (relay rate limits, no pings), and a desktop host can't merge into a
  browser lobby. Two browser players still wait alone.
- If the lower ID can't reach the higher one, that target is skipped for good and both stay alone. They likely couldn't
  have played each other anyway.
- Three lone lobbies at once (A < B < C): A's join of B can fail as B leaves for C, and A then won't join C (it is no
  longer lone). Rare.
- A guest still in its handshake with the leaving host is dropped. Quickplay guests move on to the next lobby or host;
  a code joiner sees a failure.
- The left lobby's short code record lingers on the DHT until it goes stale (150 s). Its listings are overwritten as
  full.
- A merge's failed join shows the failure text on the status line (no failure screen).
- A merge while the lobby is kept on other menus (B908) is not tried.
- Lobby merges are frontend/netcode; there is no original-game behaviour to match.

## Review
A fresh spec review found three problems, all fixed:
- The merged-away lobby stayed listed for up to 150 s, because the listing gap held the overwrite back. It is now forced
  out at once.
- Picks changed during a failed merge join were lost. They are kept now.
- `prepared` was not reset when merging. It is reset now.

Kept as limits (see above): browser hosts, the permanent pass after a failed join, the three-lobby race, a guest
mid-handshake during a merge, and a merge while the lobby is kept on other menus.
