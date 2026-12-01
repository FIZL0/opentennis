# C45: clubhouse.rs split

`main_menu/clubhouse.rs` (742 lines) is now the module root (Club state, press/step logic, `layout`) plus children in
`clubhouse/`: `bar.rs` (back tab, header), `tiles.rs` (names, taglines, hues, tile drawing, chosen tile for the zoom),
`layout.rs` (`Lay`, `lay`, `clip`), `backdrop.rs` (sky, court photos), `player_card.rs` (card, big cards), `tests.rs`.
Only change beyond moving: the tab drawing became `bar::tab(d, rect)`. Open tasks' files narrowed: B811, B810 -> `bar.rs`;
K10 -> `tiles.rs`, `layout.rs`, `player_card.rs`; B809 -> `tiles.rs`. `tools/check.sh -p hst clubhouse`: 5 tests pass.

## Not verified / not 1:1
none
