# F85 — Daily challenge name

## Task

While the name is still the default "Player", ask for a name before a finished Daily run goes on the leaderboard.
Let the name be changed any time from the Daily page. The new name is saved and used for later posts. A re-post
replaces the entry (same board id).

## What changed

- The name is the online name in `online.txt`, the same one Settings › Online & Mods' Name row edits. Both now open
  one keyboard popup through a shared opener, `name_keys_open` (`crates/hst/src/play/main_menu/online/settings.rs`).
- `Names::edit_from` takes `NameFrom::Daily(old name)` and remembers who opened the keys, so Save/Back return to the
  Daily page instead of Settings. `names.rs` also gained `default_name()` ("Player" or blank, any case).
- New `crates/hst/src/play/main_menu/daily_challenge/name.rs`:
  - While the name is the default, a finished run is held back: `daily_post` posts nothing, and `daily_refresh`
    reads the board without posting and marks the run held.
  - Each frame with the page up (`daily_name_frame`, called from `daily_frame`) reads `online.txt` if not loaded,
    posts a held run once there is a name, and otherwise opens the name keys once per visit (○ leaves; asks again
    next visit).
- Start (keyboard N, legend "Change name") opens the same keys from the Daily page any time. Not on a Team up
  lobby's page. A changed name re-posts the page's finished Singles and Doubles runs under the new name with the same
  board id. If the board is still reading, the re-post waits for the next read (a `renamed` list per kind).
- The Doubles team name ("NAME & Computer" / "NAME & Player 2") is rebuilt from the current name at post time.
- The status line under the Daily page says "Run over: … Set your name (Change name) to put it on the leaderboard."
  while a run waits.

## Tests

- New `crates/hst/src/play/main_menu/daily_challenge/tests_name.rs`, 3 tests:
  - default name prompts, and the typed name is the one posted, with the same id;
  - asks once per visit;
  - Change name from the page re-posts once under the new name, and the Doubles team name follows.
- `tests_run.rs` launch test now sets a name so it doesn't get the prompt.
- `tools/check.sh -p hst`: passed (865 tests). Clippy clean.

## Not verified / not 1:1

- Menus are ours to design (PLAN.md), so nothing is compared to the original.
- No screenshot of the keys over the Daily page. There is no HST_MENU shortcut to the Daily page; the popup is the
  existing Settings name keyboard drawn over it.
- Posting to the live online leaderboard was not tried; the tests never reach the network.
- An earlier day's unfinished or unposted run found when the page opens still goes up under whatever name is set,
  the default included. Otherwise it would be lost when the day rolls over.
