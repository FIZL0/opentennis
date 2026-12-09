# F86: Daily leaderboard is plain and missing info

The daily board in `crates/hst/src/play/main_menu/daily_challenge/draw.rs` (`leaderboard`) now shows more and reads
better.

- Under the title: "N players - Resets in Xh Ym", a countdown to 00:00 UTC. New `hst_base::net::daily::reset_in(secs)`,
  unit test `daily_board_reset_in`.
- Each row: place (gold, silver or bronze disc with the number for 1st to 3rd), the character's round face (both faces,
  overlapped, when the entry has a partner: Doubles and Team runs), the player name with the character name(s) small
  under it, tiers as a 5-segment bar (green cleared, grey not), games won-lost, rating.
- Column heads: TIERS, GAMES, RATING.
- The player's own row is highlighted in a gold pill. When their place is below the rows that fit, the last visible row
  gives way to "..." and their row. A footer always says "Your place: N of M", or "You're not on today's board yet:
  finish a run to join it."
- Faces: disc characters come from the disc's face sheet. A mod character on this machine uses its baked face, added to
  the face baker's Daily list in `previews.rs` via `Menu::daily_board_faces`. A mod character not installed gets a grey
  disc with the first letter of its name.
- No new `Entry` fields: everything comes from what `Entry` already carries, so `daily_board_slot_fits_a_record` is
  untouched.
- Rows grew from 20 to 24 units to fit faces. The 12-row cap is gone: as many rows as fit.
- Test: `tests_board.rs` `daily_board_medals_faces_and_own_place` (3 aspects, with 4 and 40 entries): medals drawn, a
  face on each row, own row drawn once and bottom-most when off the list, faces on view.
- Daily tests: hst-base 11 passed, hst 32 passed.

## Shots

Taken with `HST_MENU=online-daily-board` and `HST_MENU=online-daily-doubles-board`, in `context/f86/` (not in git):

- `before-wide.png`, `after-wide.png` (1280x720)
- `before-tall-doubles.png`, `after-tall-doubles.png` (540x960)
- `after-short.png` (1280x520)

## Not verified / not 1:1

- The original game has no online daily leaderboard, so there is nothing to match. The design is ours (front-end rule).
- The countdown refreshes only when the menu redraws. Not checked on a page left idle for minutes.
- A mod character's baked face on the board was not shot: the sample board uses disc characters only. It goes through
  the same face path the other screens use.
- The off-list own row was checked by the unit test, not by a screenshot: the sample boards are short enough to fit.
