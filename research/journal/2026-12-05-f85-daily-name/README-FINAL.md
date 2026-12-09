# F85: Daily challenge name

When the player's name is still the default `Player`, the Daily challenge asks for a name before a finished run goes
on the leaderboard. The name can be changed any time from the Daily page, and the new name is used for later posts.

## What landed

- `crates/hst/src/play/main_menu/daily_challenge/name.rs`: the Daily page's name keys, the shared on-screen keyboard
  popup (osk) over the page. It edits the online name (Settings > Online & Mods > Name, saved to `online.txt` through
  the SaveCfg effect), max 16 characters, the board's own cut.
- `daily_refresh`: while the name is default (blank or `Player`, any case), a finished run that is not yet posted is
  held back and the keys come up with the title "Your name for the leaderboard (others see it)". Save posts it under
  the new name. Close (○) keeps it off the board for the visit (`name_later` flag). ✕ Refresh on Leaderboard or the
  finished Play row asks again. Reopening the page resets the flag.
- Start (keyboard N), or a tap on a new name line at the bottom of the Leaderboard panel ("Playing as NAME - change
  name" / "Set your name for the leaderboard"), opens the keys on the current name. The legend shows "Change name".
- Save refuses blank and `Player`. On Save the name is kept, Doubles team names are rewritten ("OLD & Computer" /
  "OLD & Player 2" to the new name), and every finished Singles and Doubles run of today (Stock and Modded) is posted
  again. The board keys entries by id, so a re-post replaces the old entry.
- Typing: physical keyboard goes through `names::typing`, which hands off to `daily_challenge::name_keys` while the
  Daily keys are up. Browser phone keyboard goes through `web::code_entry`/`typed`. Native apps use the system
  keyboard via `osk::up`.
- Team Up lobby team runs still post without asking, since their name is the team's, set in the lobby.
- Sample: `HST_MENU=online-daily-board HST_DAILY_NAME=1` shows the keys over the page. Shots are in `context/f85/`,
  checked by eye at 1280x720.
- Tests: `daily_challenge/tests_name.rs` covers: a default name prompts and posts nothing; the typed name is saved and
  is the posted entry's name under the player's id; ○ waits for Refresh; Start opens on the current name; the default
  name is refused; a doubles team is renamed. `tests_run`, `tests_celebrate` and `tests_cursor` now use a set name,
  since a default one asks first.

## Not verified / not 1:1

- The Daily challenge is our own addition, with no original to compare. It is front-end, so no PINE or oracle proof
  applies.
- The re-post after a rename was not tried against the live leaderboard server, since the tests never reach the
  network. It relies on the board keeping one entry per id. A re-post is skipped if that board is mid-read at the
  moment.
- Touch and phone-keyboard paths (native system keyboard, browser) were not run on a device. Only the desktop build
  was shot.
