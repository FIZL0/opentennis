# B936a Online lobby: one Mode menu, not two

## Bug (as reported)

- On the host's online lobby, Mode (triangle) opened the Team up menu. Picking Tournament opened a second popup
  (Singles / Doubles / Back). Two menus for one choice.
- User report 2026-12-05, screenshots IMG_2762 and IMG_2763 (not kept in the repo).

Reproduced: yes. The new test `mode_menu_picks_the_cup_format_in_one_popup`
(`crates/hst/src/play/main_menu/online/popup_focus.rs`) failed on main with "the Team up menu has a Tournament: Doubles
row". Log: `context/b936a/before.log`.

## Fix

- Team up rows (`team.rs` LOBBY_ROWS) are now: Gauntlet, Challenge, Daily challenge, Tournament: Singles,
  Tournament: Doubles, Match, Cancel.
- Picking a Tournament row sets the cup's format directly through `Menu::cup_format_choose` (`cup_format.rs`, split
  out of `cup_format_step`). No second popup.
- The menu opens on the current mode. In a Tournament lobby it opens on the cup's format row (`mode_row` adds
  cup_doubles).
- Inside a Tournament lobby, the other format changes only the cup's format; no mode change is sent. A cup under way
  keeps its format, as before.
- `cup_format_open` lost its `from_menu` parameter. The Singles/Doubles popup now opens only from the plain doubles
  lobby's mode pill, which has no Team up menu. `Team::format` stays `Option<bool>` but is always `Some(false)`.

## Proof

- Tests updated for the extra row: `team.rs` (mode_pill_opens_the_team_menu, tournament_asks_singles_or_doubles
  rewritten, team_menu_from_chars_goes_back), `popup_focus.rs` (clubhouse_tournament_puts_up_one_popup),
  `online/tests.rs` (online_flow_host_and_code, shared_select_and_host_bots: one more ↓ to reach Match).
- `tools/check.sh -p hst online`: 173 passed.
- Shot: a temporary hook in online.rs's `sample` (removed again after review as not asked for) opened the host's
  Mode menu over a Tournament lobby for one `--shot`. `context/b936a/after.png` shows all seven rows fitting, cursor on Tournament: Singles.

## Not verified / not 1:1

- The front-end menu is ours to design; there is nothing to match against the original.
- Not tried on a phone or with touch.
- The popup height for seven rows was checked only at 1280x720. Other aspect ratios are not yet shot.
