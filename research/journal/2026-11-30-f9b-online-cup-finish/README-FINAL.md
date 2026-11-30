# F9b Online cup played to the champion

## How

- Same setup as F9a: three local release builds, each with its own data folder (HST_DATA) and lobby name (HOSTA as host, ANNB, BOC), relay off (LAN).
- Run as quiet `--shot` windows with `HST_AUTOPLAY=1`.
- Driven by `HST_KEYS=@FILE`. A driver script appended keys and `shot=` lines while the app ran.
- Games per set lowered to 2 on Who's playing? to keep matches short.
- Three cups played to the champion (one on the build before the fixes, two after). Two more cups ended early with End cup.
- Getting to Tournament: the host's Tab on its own character select only swaps Singles and Doubles, and with three seated it is refused. Tab reaches Tournament only from the lobby view (Escape → Cancel on the "Leave the lobby?" prompt, then Tab). Filed as B792.

## Seen live

- Every machine recorded every result itself: the same "X beat Y 2-0" last result, bracket and standings on all three. A guest recorded a semifinal before the host had left the results screen.
- Results screen → Standings, tried both ways. Host first: its Standings said "Waiting for BOC, ANNB to leave the results", then "Waiting for BOC" once ANNB left, then went on. Guests first with the host last: same. Nobody got stuck.
- Both players of a semifinal (HOSTA and ANNB; in another cup BOC and HOSTA) were on their selects at the same time. The third machine's Standings said "ANNB and HOSTA are picking a character". The match started by itself once both readied.
- All three matches of each cup had the same score and stats on all three machines. No desync in any log.
- Champion page came up on all three after the final.

## Found and fixed

Files: `crates/hst/src/play/main_menu/online/cup.rs`, `crates/hst/src/play/main_menu/online/tour_screen.rs`.

1. **The host got stuck on an empty Tournament page.** End cup and the champion page's second button left the host on an empty Tournament page while the guests went to the lobby, and it stayed there (Back got out).
   - Cause: the check that puts the host back on the cup's pages when its own character select ends in the lobby ran in the frames before the lobby dropped the ended cup.
   - Fix: it runs only while the host still has a cup.
   - Seen live after: the host stays in the lobby with everyone.
2. **The champion page's second button was wrong online.** It read "Same names, new draw / Main menu", but it goes to the lobby. Guests saw the buttons with a pointer, though their presses did nothing.
   - Fix: the host's second button reads "Lobby". A guest's champion page has no buttons.
3. **"Same names, new draw" left the guests with the wrong line-up.** It sent them to the lobby holding the final's singles line-up (e.g. BOC vs Computer) while the host set up again.
   - Fix: it puts the lobby's line-up from before the cup back first, as End cup does.
   - Seen live after: guests wait in the three-seat doubles lobby. The redraw takes everyone to the new Standings. End cup then brings everyone back to the lobby.

Unit tests: `host_stays_in_the_lobby_after_ending`, `same_names_puts_the_lobby_back`.

## Not verified / not 1:1

- The original has no online tournament, so there is nothing to match.
- Only over LAN on one machine (relay off). Not over the n0 relay or between separate computers.
- Every seat was played by the computer (HST_AUTOPLAY), so there were no human inputs during a match.
- The win banner on the results screen differed between machines in one match: "DOMINATION" on two, "ANNIHILATION" on BOC, same 0-2 score. Presentation only, not in this task's files. Not looked into.
- The host's own lobby card after a cup reads "Keyboard / Online" with a Kick hint on it. It looks like the lobby's usual own-seat display after a match. Not looked into.
- Quickplay joining an open lobby (F9a's note) not retried. Guests used Find.
