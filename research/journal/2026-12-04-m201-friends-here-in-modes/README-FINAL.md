# M201: Friends here without the switch

Date: 2026-12-04. State: FINAL.

## Why

F77 dropped the Just me / Friends here / Online switch. Local co-op (two people on one side against the computer) then
had no way in. M201 gives Match, Challenge and Daily a "Friends here" choice inside their own setup instead.

## What changed

Code is in `crates/hst/src/play/main_menu/clubhouse/contest.rs` (new), with tests in `tests_contest.rs`.

- Friends here is the existing F54 co-op state (the Clubhouse's `Party::Friends`). It is now set from inside the modes.
- Challenge's match list: □ (Tab on keyboard) turns Friends here on or off. The legend shows "Friends here" while it is
  off (press to turn it on) and "Just me" while it is on. When on, every match plays as doubles and player 2 joins with
  ✕ on the character select (F54's behaviour, unchanged). When off, player 2's seat is let go. The choice is not offered
  in a team-up lobby or while Online is on.
- Daily page: the Doubles daily (□) with player 2 seated by their ✕ counts as Friends here. Switching back to the Singles
  daily is Just me. A computer partner alone does not turn it on.
- The choice carries across modes until it is turned off or Online is turned on. Gauntlet opens on its doubles run (its
  own doubles choice already exists, F37). Daily opens on its Doubles daily. The pages' who's-playing chip (F56) names
  Just me or Friends here.
- Match (the Local tile) needed nothing. Its seat assignment already lets a second pad join with computer players (△),
  and F54's co-op never touched it. Two humans on one side against two computer players is already covered by
  `tests/com_picks.rs` `bots_pick_while_another_human_chooses`.
- Player 2's ○ on the Doubles daily leaves the seat to a computer partner and keeps Friends here on, as their ○ on
  Challenge's select does. Back on the Doubles daily with player 2 still seated there turns it on again and seats them
  for Challenge too.
- Decision: the carry-over between modes is F54's existing behaviour of the co-op state, kept rather than giving each
  mode its own flag, so one choice covers a couch session.
- Glossary: added "Friends here" to `GLOSSARY.md`.

## Tests

- `tools/check.sh -p hst clubhouse`: 37 passed.
- `tools/check.sh -p hst challenge`: 80 passed.
- `tools/check.sh -p hst daily`: 28 passed.
- New tests: `challenge_list_chooses_friends_here`, `friends_here_not_online`, `daily_partner_is_friends_here`.

A `--shot` of `HST_MENU=challenge-list` at 16:9 was checked by eye. The legend reads "Move · Choose · Open to online ·
Tab Friends here · Back" and fits.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is no comparison with the original.
- Not checked on a narrow or 4:3 view, nor on touch. On touch there is no tap target for the choice on the Challenge
  list, so Friends here can be turned on in Challenge only through the Daily's partner join.
- No live two-pad run. The tests drive the menu with two devices.
