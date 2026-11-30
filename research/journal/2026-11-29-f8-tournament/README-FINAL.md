# F8 Tournament mode (concept K2, option A: knockout cup), offline

## What was built

### The person's flow (mockup v3, v4)

- Main menu → Local opens the mode list Singles / Doubles / Tournament. Before this, Local went straight to the character select; now it takes one extra press. 14 existing menu tests were updated for that extra press.
- The Local panel shows a third card, "TOURNAMENT 2-16 names" ("Cup saved" while a cup is under way). Its description now mentions tournaments.

### Who's playing?

- Names only: type, Enter, then the next name. On a pad or touch, names go in through the on-screen keys; on a phone, the system keyboard is raised.
- The lines past the last name, up to the draw size, read Computer. △ or Delete removes a line.
- Draw size is 4/8/16 (□/Tab). Rows: Courts (Random each round, or a court), Final on, Sets 1/3/5, Games 2/4/6, Computer matches Ask/Watch/Skip, Draw.
- The draw uses its own seed (SplitMix64 from a menu dice roll), never the match RNG. Every entrant gets a random character and costume at the draw and keeps it all cup. A costume clash in a match bumps one side's costume.

### Standings, between every match

- The bracket: scores, losers faded, the next match glowing, "Winner of match N", the Final's court and a trophy. A reveal animation plays on the draw; Tab replays it.
- A W/L/games table and the last result.
- The next match with faces, court, rules, how many are still in, and "saved".
- The next match starts after a 10 s count, or on Enter. △ opens the "isn't here?" pop-up: X plays / Watch it / Skip to result. Esc saves and quits.
- Matches play with no character select. A person's side gets 1P's controller, the second person the next free device (keyboard, then pads). A side with no device left plays as the computer.
- After the result screen, whatever was chosen there (Rematch, New Match), the game comes back to the Standings.

### Computer matches

- Ask: the pop-up. Watch: shown with both sides computer.
- Skip: played out in full, unseen, by the real match code in a headless app (hst-play play::play_out), a slice per frame so the menu keeps drawing.

### Saving and the end

- The cup is saved between matches to tournament.cup in the save folder. It is resumed from the mode list's Tournament row and cleared once won.
- The Champion page shows the road there, with "Same names, new draw" and "Main menu".

## Code

- crates/hst/src/play/tournament.rs: the cup logic and its tests.
- crates/hst/src/play/main_menu/tour.rs: the menu flow and tests.
- crates/hst/src/play/main_menu/tour_screen.rs: the layout only.
- crates/hst-play/src/play/play_out.rs: the headless play-out.
- crates/hst-play/src/play/save_game.rs: the match result hand-back, and the cup file.
- Shots: HST_MENU=tour-setup | tour-type | tour-keys | tour-standings | tour-ask | tour-champion.

## Checked

- Tests: tools/check.sh -p hst main_menu (317 pass) and tournament/tour tests. The play_out test plays a bot match to a winner.
- Screenshots of every page at 16:9 and portrait were looked at by eye. They are in context/f8/, not committed.

## Not verified / not 1:1

- A skipped (played-out) match is the real sim, but nobody watched one against a shown match of the same seed. Its court and umpire are drawn from a menu dice roll.
- No full cup was played end to end in the running game: launch → result screen → Standings was tested only in unit tests.
- Two people in one match need two devices. If one is missing, that side quietly plays as the computer.
- The result screen's Rematch / New Match are ignored inside a cup.
- The phone system keyboard and the browser's on-screen keyboard are untried for names. The web build has no tournament-specific keyboard hook yet.
- Mod characters are never drawn; disc characters only.
- Singles only. Online Tournament is follow-up F9.
- If a played-out match never ends (never seen), a coin toss decides it.
- A cup needs at least one named player to be drawn (one person against computer players is allowed).
- The final's result shows on the Standings first; the champion's page follows on the count or Enter.
- Back while a computer match is being played out unseen drops that play-out; it's played again when the cup goes on.
- Kept from the earlier mockup though v3 says "names only": the rules rows (draw size, courts, final court, sets, games, computer matches), the "isn't here?" pop-up, Replay draw, byes. The count before the next match is 10 s.
