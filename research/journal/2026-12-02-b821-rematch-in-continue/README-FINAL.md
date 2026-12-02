# B821: Rematch moves into Continue

The main menu no longer has a Rematch tile. The last match played this session shows instead as the first card on the Continue page. Choosing it replays the match with the same setup the tile used.

## Main menu

- The Clubhouse main menu and the list-style menu (`HST_MAIN_STYLE=list`) have no Rematch row. The `Row::Rematch` variant and its drawing and description code are gone.
- Continue shows whenever there is a saved match, a saved tournament, or a local match played this session.

## Continue page

New module `crates/hst/src/play/main_menu/continue_rematch.rs` draws the last match's card. The cards are, in order: the last match, then the saves, then the saved tournament.

- Card: blue band "Rematch" with a Ready chip, Singles or Doubles in big letters, the players in a navy pill ("Carol vs Kent", doubles "A & B vs C & D"), "Last match played", and two fact boxes, COURT and LENGTH ("1 set, 4 games" or "Best of 3, 6 games").
- Foot bar: COURT, UMPIRE (with pictures), LENGTH, PLAYERS, and a yellow "Rematch / the same setup again" button.
- Choosing it does what the tile did: it re-draws the random court and umpire seed and launches the menu's own setup. The save's flags are not used.
- △ on that card does nothing, since it is not a save and there is nothing to delete.
- The legend (`legend.rs`) shows "Rematch" instead of Resume and Delete on that card.
- The page subtitle reads "Last match · 3 saved · newest first · keeps 5".
- `continue_len` counts the last match, so the Continue tile line reads e.g. "3 saved games to pick up" with 2 saves and the last match. With only the last match, Continue starts it at once, as it does for one save.
- Back from that rematch lands on Match, as before.

## Tests

`tools/check.sh -p hst main_menu`: 523 pass. Clippy with `-D warnings` is clean.

New tests in `continue_rematch.rs`:
- `no_rematch_row_on_the_main_menu`
- `continue_lists_the_last_match_first_and_starts_it`
- `the_saves_follow_it`
- `its_card_is_first_on_the_page` (16:9 and 4:3)

Updated tests that used the Rematch row:
- `clubhouse/tests_order.rs`
- `clubhouse/tests.rs`
- `clubhouse/tests_settle.rs`
- `home.rs` tests
- `tests/setup_pickers.rs`: `rematch_replays_the_setup` now goes through Continue.

## Shots

Captured in `context/b821/run1/` (git-ignored) with `HST_CLUB_HOUR=12`, at 1280x720 (16:9) and 960x720 (4:3):
- `HST_MENU=continue`: main menu with 3 saves and a match played. Six tiles, no Rematch, Continue reads "4 saved games to pick up".
- `HST_MENU=continue-screen-rematch`: the Continue page with the last match chosen and three saves.

`run2` rechecked the legend. Checked by eye.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is nothing in the original to match.
- The last match's card shows names, no faces. The saved cards show the pause board with faces.
- The list-style menu's Continue panel words mention the last match (alone: the old Rematch row's words; with saves: "Play the last match again, or pick up a saved one"), but its picture and facts still come from the newest save or the tournament, so with only the last match they are empty.
- With only the last match (no saves, no tournament), Continue starts it at once without showing the page, as it does for one save; the tile's line then reads "Pick up where you left off".
- The Continue tile counts the last match as one of the "saved games" ("3 saved games to pick up" with two saves), as the task asked, though it is no save.
- Not played through in a live window. The Launch effect is covered by the tests only.
