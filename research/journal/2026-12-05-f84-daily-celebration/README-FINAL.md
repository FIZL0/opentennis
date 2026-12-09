# F84 Daily challenge celebration

Winning the day's last tier (Singles or Doubles daily, Stock or Modded) now opens a celebration over the Daily page
instead of going home: a drawn trophy, confetti falling over the whole view (driven by the menu clock), "You won every
tier!" (doubles: "Your team won every tier!"), and three result boxes: tiers (5/5), games won-lost, and today's place
("3 of 9"; "..." while the board is being read, "-" if not on it). Rows: Leaderboard (the page on its Leaderboard row,
board read again) and Return to the Menu (home); ○ goes home too.

- Opens whatever was picked on the last tier's end-of-match menu (its only pill is Return to the Menu).
- `HST_MENU=online-daily-champion` sample for shots.
- Check: `tests_celebrate.rs` (`last_tier_won_opens_the_celebration`, `a_loss_never_celebrates`); `tests_next.rs`
  last-tier step now expects the celebration.
- Shots at 1280x720, 960x960, 1600x600 (in `context/b946/`): the card keeps its shape and centres; scales down on a
  short view (`scale_since`).

## Not verified / not 1:1

- Front-end screen of our own design (PLAN: menus don't have to match the original): nothing to compare against.
- A Team up lobby's team run still goes back to the lobby's page after its last tier (never the main menu), no celebration.
- The place only shows once the board read (with the run posted) comes back; offline it stays "-".
