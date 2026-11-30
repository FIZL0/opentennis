# F7 Gauntlet mode (concept K1, option A: rank ladder)

## What was built

- **Main menu:** a new Gauntlet row between Local and Online. Its panel shows a description, Best run, Run saved facts, and a staircase picture of the ranks.
- **Setup page (start-rank pick):** Start rank (←→ over the ladder's ranks), Character (Random or one of the 14 disc characters, kept for the whole run), Games (2 / 4 / 6, one set), and Start. The ladder is shown beside it with the start rung glowing, and the best run line is at the foot.
- **The ladder:** one rung per computer rank found in the disc's AI table for singles. A character in a costume plays at one rank. On the US disc that is 16 rungs, from Lv 5 up to Tennis King. No costume plays at Superstar.
- **Opponents:** each rung's computer player is drawn from that rank's characters and costumes, preferring a different character than yours. If a same-character, same-costume clash occurs, your costume is moved.
- **Ladder page (between matches):** the climb (won rungs marked WON, next rung glowing), the next match card (you vs COM with its rank), wins so far, last win, and best run. Buttons: Play and Give up. Back saves and quits.
- **Each win** moves you up one rung. At the top, further wins keep you at the top rank against another top-rank opponent.
- **A loss ends the run** and opens the Run over page: who beat you and the score, wins, ranks climbed, and either "New best!" or the best run. Buttons: Try again (same start rank, character and games as the ended run), New start rank, and Main menu.
- **A match left before its end** (no result) ends the run as given up. Inside a run, the result screen's Rematch and New Match are ignored.
- **Best run** means most wins, then the highest rank played.
- **Saving:** a run under way and the best run are saved in `saves/gauntlet.json` (in the browser, page storage) through `save_game::gauntlet` in hst-play. A saved run is resumed from the Gauntlet row.
- **Matches:** you play on 1P's controller against the computer, on a random court, with the menu's umpire, one set.

## Code

- `crates/hst/src/play/main_menu/gauntlet.rs`: logic, flow, layout and tests.
- Hooks in `crates/hst/src/play/main_menu.rs` (Screen::Gauntlet, Effect::GauntletSave, ranks handed over in read_text), `home.rs` (row, panel, after_result hook), `legend.rs`, and `previews.rs` (faces).
- `crates/hst-play/src/play/save_game.rs`: gauntlet save file.
- Two existing tests (`online.rs`, `pointer.rs`) were updated for the extra main-menu row.
- Shots: `HST_MENU=gauntlet-setup`, `gauntlet-ladder`, `gauntlet-over`.

## Checked

- `tools/check.sh -p hst` passes. The gauntlet tests cover: the ladder per rank, one rank up per win with the top staying at the top, the costume clash, best-run ordering, a save round trip, main menu → run → win → loss → Try again → resume, give up, and a resumed run's Try again and a left match.
- Clippy is clean.
- Screenshots: `HST_MENU=gauntlet-setup / -ladder / -over` shot at 16:9 plus the ladder at 600×900 portrait (in `context/f7/`, not committed): the layout fits and scales without stretching at both.

## Not verified / not 1:1

- Gauntlet is our own mode (the original has none), so there is nothing to match. The menus are ours to design.
- No full run was played in the running game. Launch → result → Ladder was tested in unit tests only.
- The ladder's order is the AI table's rank label. Whether each higher rank actually plays harder is the disc's own labelling and was not measured.
- Past the top rank the run keeps going at the top rank rather than getting harder.
- Disc characters only: mod characters are never drawn or pickable. Singles only, offline only.
- Quitting the game during a match leaves the run saved at that match, which is replayed next time. Leaving through the pause menu ends the run.
- The concept page (claude.ai artifact) could not be opened from this session. The design was built from the task line's description of option A.
- The task line names `over.rs` and `crates/hst/src/play/save_game.rs`. The run-over page actually lives in `gauntlet.rs`, and the save code is in the existing `crates/hst-play/src/play/save_game.rs`.
