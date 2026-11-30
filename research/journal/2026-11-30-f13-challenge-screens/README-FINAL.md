# F13: Challenge screens

Challenge mode's front-end: a main menu row, the match list, the conditions panel, the pick page and the result page.
The code is in `crates/hst/src/play/main_menu/challenge_screen.rs`, with small hooks in `main_menu.rs`
(`Screen::Challenge`, `Effect::ChallengeSave`, the table read in `read_text` via `hst_data::challenge::read`, and the
`HST_MENU` shots `challenge-list`, `challenge-pick`, `challenge-win`, `challenge-loss`), `home.rs` (`Row::Challenge`
between Local and Gauntlet, with the card facts Class / Cleared / Tier and a picture), `legend.rs` and `previews.rs`
(faces).

## What it does

- **List**: class tabs 1-6 and SP for the classes reached, switched with left/right. Rows read "No. n vs <opponents>"
  and are tagged NEW / CLEARED / LOCKED; locked opponents show as ???. The page has the title "Select a match", our own
  welcome line, the class progress line ("x of y wins to class up") and the Current class and Current tier lines.
- **Conditions panel** (wide views): format, length ("1 set, 4 games"), court (or Random Court), umpire (the unowned
  umpire reward, else Random), rules (or None; lifted after a loss), the computer players' faces, the reward, a note
  when the match is eased, and the help line from the disc's menu message 198 plus the match number. Narrow views show
  the list alone with a one-line gist; the pick page carries the gist instead.
- **Pick page**: Character, Costume, (doubles: Partner, Partner costume), Start. Only owned characters inside the grade
  limit are offered (the limit drops once a match is lost), and only owned costumes. A pick that wears a computer
  player's own character and costume moves to another owned costume.
- **Start** builds `Progress::setup` (the court and umpire bag draws) and calls `challenge_launch`. `challenge_flags`
  applies `challenge_rules` and clears any old result.
- **Result page**: "You won" / "You lost" with the set scores; on a win, "Class up! You reached Class n" or
  "n more wins to class up" or "Already cleared: nothing new", then the list of unlocked items. On a loss it shows the
  loss count and what eases next time (rules lifted, weaker opponent, or "Don't give up"). Choices: Play again or Match
  list. A match left unfinished counts nothing and returns to the list.
- **Loading hints**: `crates/hst/src/loading.rs` gained `loading::choose(iso, mode)`, which picks the next hint ahead
  of the load (the cover uses it). The menu calls it at launch with `HintMode::Challenge { doubles, third_loss, rank }`
  before the menu state is kept, and lowers the progress's third-loss flag (and saves) when the hint is DONT_GIVE_UP.
  It is done this way because the cover is built by `match_mode` in `main.rs` from flags, not by the menu.
- The main menu gained a row, so the pointer test (Settings now row 5) and the online test (Online now row 3) were
  updated.

## Tests

`tools/check.sh -p hst challenge_screen`: 5 tests. List to launch; results (left unfinished, loss, win with one more,
class up opening the next class, replay pays nothing); class tabs; doubles partner and costume clash; help lines
checked against the disc (message 198 + id says "Meet" for the 14 character-introducing matches). Whole hst crate:
413 tests pass.

## Not verified / not 1:1

1. HUD screenshots at several aspect ratios were not taken this session (ran out of room). Filed as a follow-up.
   Layout follows Gauntlet's wide/narrow pattern.
2. Menu wording is our own (menus are ours per PLAN.md); only the per-match help line comes from the disc.
3. The fixed camera rule is shown on the panel, but no match flag exists yet (F19). Weak rows and formation are not
   yet passed to the match (F18).
4. Class names "Class 1".."Class 6" and "Special Class" are ours.
5. No touch scroll for long lists beyond the "more above/below" taps.
6. The third-loss flag is lowered when the hint is picked at launch, so closing the game mid-load still counts it as shown.

## Spec review

- Narrow windows show only a one-line summary instead of the conditions panel; filed as F21, together with the
  aspect-ratio shots.
- The loading hint is picked ahead with `loading::choose` (in `loading.rs`, outside the task's files), because the
  cover is built by the match start in main.rs, not by the menu. The cover is built right after that pick, in the same
  launch, so the hint picked is the hint shown.
- Kept on top of what was asked: Play again, the main menu card and picture, and the reason a match is locked.
