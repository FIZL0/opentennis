# F131: monochrome UI icons on the Clubhouse, shorter tile taglines

Task: simple single-colour white UI icons on the Clubhouse (home) tiles and top-bar pills, and shorter Clubhouse tile taglines that never clip.

## What landed

- **Icon atlas:** new `crates/hst/src/play/main_menu/ui_icons.rs`. 18 icons are drawn with tiny_skia at startup into one 768x384 atlas of 128-px cells (white on transparent, straight alpha). Each cell gets its own mips via `hst_base::mips::with_glyph_mips`, so small pill icons stay crisp. `Tex::UiIcons` draws a cell, `Draw::ui_icon` tints it, and `UiIcon::of(Row)` maps home rows to icons. `tiny-skia` 0.11 is added to `crates/hst/Cargo.toml` (already in the lock via hst-play).
- **Tiles** (`clubhouse/tiles.rs`, `parts`): the icon sits at the tile's right, white at about 40 % alpha (51/128), as tall as the tile allows (max 44 menu px), clear of the name. For long names (Tournament, Find a lobby) the icon goes under the name's line at the bottom right if that is bigger. The tagline width stops 6 px short of the icon.
- **Top-bar pills** (Settings, Donate, Quit), the Profile chip and the Online toggle: a 16-px white icon left of the label, ink-coloured on the chosen or lit pill. Pills are widened by the icon (`layout.rs` `pill_w`). The Profile chip's and the toggle's small status light is replaced by the icon; the Profile icon turns green while Online is on, which is what the light showed.
- **Taglines** are short now, e.g. Match "Play the computer" / "2 to 4 players" / "Friends join: ABCD"; Tournament "Win a cup"; Challenge "Unlock players"; Gauntlet "One loss ends it"; Daily "A new run each day"; Mods "Players and courts"; Settings "Display, sound, pads"; Donate "Support my work"; Find a lobby "See who's hosting". Continue's tile reads "Resume your match" / "N saved games". `continue_tagline` (the list menu's line) is unchanged.

## Tests

- `ui_icons`: `every_icon_draws_white_inside_its_cell`, `home_rows_wear_their_own_icons`.
- `clubhouse/tests.rs`: `taglines_fit_beside_their_icons`. With the real menu font widths, it checks that every tile tagline (Local, Friends, Online; Continue with 1 and 12 saves) wraps into the lines its tile shows without "...". It runs for every tile box at 1920x1080, 1280x720, 2560x1080, 1024x768 and three phone shapes, at Menu Size 100/113/130 %, with the touch pad on and off. It also checks that the icon stays inside the tile and clear of the name.

## Verified

- By eye, with `HST_MENU=main` shots at 1280x720, 844x390 and 390x844, compared with the concepts in `context/ui-icon-concepts/07` and `08`. The shots are in `context/f131/` and are not committed.

## Not verified / not 1:1

- The original game has no such icons. The front-end is ours (PLAN.md), so this was compared only with our concept images, by eye.
- Icons beside long names (Tournament, Find a lobby) are drawn smaller, about 24 menu px instead of up to 44, so they stay clear of the name. The concept has the trophy overlapping the name; this does not.
- Find a lobby's online-count lines come from `lobby_count.rs`, which is outside this task's files. "No open lobbies right now" and "Looking for open lobbies..." can still wrap past one line on a short tile. Not rewritten here.
- Copy Link is worn by the Join by code tile (if that tile shows). Favorite, Voice and Costume are in the atlas but not drawn anywhere yet. The deeper menus that use them are a separate queued task.
- Phone shots were desktop windows at phone sizes, not a device.
- Tiles too small for a 16-px icon (three across on a short view, where taglines are hidden too) show no icon. The Continue tile's line ("N saved games") is shorter than the list menu's ("N saved games to pick up"); it is kept that way because a test outside this task pins it.
