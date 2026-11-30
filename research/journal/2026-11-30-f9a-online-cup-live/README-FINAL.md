# F9a Online tournament played live

## How

- Three local release builds, each with its own data folder and lobby name (HOSTA, ANNB, BOC), relay off (LAN).
- Run as quiet `--shot` windows with `HST_AUTOPLAY=1`.
- Driven step by step through a new `HST_KEYS=@FILE` mode (main.rs). The app re-reads FILE every frame. A step's number there is the gap after the step before it. A driver appends keys and `shot=` lines while the app runs.
- `KeyN` (Start) was added to the scripted keys.
- The host hosted. The guests joined through Find. Host: Tab → Tournament, N → Who's playing?, N → draw.

## Found and fixed

1. **Guests never followed the draw.** An open lobby sits on its character select (`Screen::Chars`). `cup_follow` only switched from `Screen::Lobby`, so ANNB and BOC stayed in the lobby. The host's first match then waited on them forever ("Waiting for … to leave the results").
   - Fix: at the draw, a guest also leaves the select or the confirm, unless it's picking for a cup match.
2. **The host's Standings said "ANNB and BOC are picking a character" before any line-up went out.** That came from the lobby's own picks.
   - Fix: the relay clears `picking` when the cup is first set (`Room::set_cup`).
3. **The host's Standings showed the offline "Starts in 5. BOC: grab a controller"** while BOC picks on its own machine.
   - Fix: online, `cup_hint` gives "Starts in N" / "Play when ready" for a match with a person in it.

## Seen live after the fix

- All three machines showed the same bracket and the same standings after the draw.
- BOC got its own select ("BOC is picking a character" on the other two). The match started once BOC readied.
- The host and ANNB watched semifinal 1 live, frame for frame the same as BOC's. There was no desync.

## Not verified / not 1:1

- Not played live: the rest of the cup, a match result recorded on every machine, the results screen → Standings return, the second semifinal (HOSTA vs ANNB, both picking at once), the final, and the champion page. The session ran out of context during semifinal 1. Filed as F9b (after F9a).
- Fix 3 is covered by a unit test only. The instances were running the build from before it.
- Quickplay didn't join the host's open doubles lobby (it hosted its own; the list still showed "Singles 1/2"). Find worked. Not looked into, not this task's files.
- The original has no online tournament, so there is nothing to match.
