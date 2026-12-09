# F115: pause and end screen score and stats boards tidied

Concept K26 option A. The pause screen's score and stats boards get tidied. The end screen uses the same boards, so it changes with them.

## What changed

- **One width.** The score board, the stats board and the Longest Rally bar now share the frame 32..608 (640-px units) in singles and doubles. Singles stats used to sit at 128..512 and the score board at 88..552. In singles, each player's stats column now spans their team's two doubles columns. The new `match_stats/cells.rs` holds `head`, `cell` and `team`. Only the final board (pause and end screens) changes in `popups.rs`. The mid-match game and set pop-ups are unchanged.
- **Nothing into the frame.** The stats frame's header piece was stretched as a whole, so its 8-px top edge grew to about 12 px, and the dividers, faces and COM tags overlapped it. Now the top 16 rows (corners and edge) are drawn at their own size, and only the part below is stretched. The face ring is 38 px at y 83, 3 px in from the column end.
- **Straight partner line.** In doubles, the final board drops the diagonal sprites and draws a straight white line (the ribbon-rule texel) across each team's card at the partner split. The cards are 144 wide (40..184 and 456..600), and the name rooms are refitted to that.
- **Values.** Every value is right-aligned to its cell's end. The unit sits in a fixed 26-px slot (was 30; mph is the widest at 23.4 px). The old column helper trimmed 8 px off the inner columns, which is why Cody's 100.0% spilled into the label column. Cells now run from the frame's inner edge (40) to the header column end, 2 px clear of the partner line. Match Rating (number and "pts") is centred on the team's cell, and its highlight spans the team inside the frame.
- **Rank size.** The rank sheet letters the named ranks (e.g. Hopeful) smaller than the "Lv n" labels. A table of each label's measured ink width, cap top and baseline lets every rank draw at Lv's capital height on Lv's baseline, starting from the tag's left edge. It shrinks only when it must to fit the room.
- **Thin strips gone.** Bilinear filtering picked up the sheet row just past each frame piece: the stats frame's rows piece ends on the pill row, and the popups frame foot ends on the stripes row. Those pieces now stop half a texel short.
- **Pause header.** "1 set" and "1 game" are used when the count is singular. They are made by cropping the sheet's plural word before its "s" (30 and 49 sheet px, checked in shots).
- **Pointer hand.** Moved 12 units left in the pause dialog (`menu.rs`) and in the end-screen menu (`next.rs`). The room kept for it rose from 44 to 56.

## Checked

- `tools/check.sh`: hst-play `match_stats` (38 tests), `popups` (17 tests, plus the new `final_board_wide`), and `hst` menu (810 tests) all pass.
- New tests: `cells_inside_the_frame`, `ranks_one_size`, `longest_fits`, `final_board_wide`.
- Shots are in `context/f115/`: run1 is before, run2 is after. They cover the pause screen (`HST_PAUSE=5`) in doubles and singles at 16:9, doubles at 4:3 (960×720), the end screen (`HST_STATS=4`) in doubles and singles, and a 1-game match for "1 game".

## Not verified / not 1:1

- The front-end and pause screens are ours to design (PLAN.md), so there was no comparison with the original.
- The rank ink table was measured from the US disc's sheet. Another release's sheet could size the labels slightly differently.
- The "set" and "game" crop widths were checked by eye in shots only.
- The 4-player end screen with five sets (the tallest board) is covered only by the `doubles_fits` test. It was not checked in a shot.
- Ultrawide (21:9) and portrait or phone sizes were not shot. Layout scales uniformly through the existing Place code.
