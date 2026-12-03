# B894 — Daily challenge end-of-match menu

Problem: the Daily challenge's end-of-match menu showed a free match's Rematch / New Match / Return to the Menu. A Daily
run is one tier after another, one run a day, so Rematch makes no sense there.

## What changed

- `crates/hst-play/src/play/match_stats/next.rs`: `set_daily(Option<last>)` marks an offline Daily tier at launch.
  `daily_pills(won, last)` gives the menu:
  - a win with tiers left: Next Match and Return to the Menu;
  - a loss, or the last tier: Return to the Menu only (the run is over).
  Next Match's note on a Daily tier reads "The next tier: pick your player". The won/lost reading also honours
  `HST_RESULT_CHALLENGE=won|lost`, for `--shot` runs.
- `crates/hst/src/play/main_menu/daily_challenge.rs`: `daily_end_menu()` decides the Daily flag in `daily_flags`. A Team
  up run's tier stays `None`: it is online, so the lobby's menu applies. `daily_frame` takes the pick and, after the
  result is recorded, calls `daily_after_menu`:
  - Next Match with the run going on opens `daily_pick`, the same as Play on the Daily page (next tier's roster, its
    computer players locked, last picks kept, store foes downloaded first);
  - Return to the Menu goes home, as ○ on the Daily page does;
  - no pick: the Daily page, as before.
- Test: `crates/hst/src/play/main_menu/daily_challenge/tests_next.rs`, Singles/Doubles × Stock/Modded. It checks every
  tier's pills after a win, that Next Match opens the next tier's pick, that the last tier and a loss give Return to
  the Menu only, and that Team up runs get no daily menu. `daily_pills_after_win_loss_and_last_tier` in `next.rs` covers
  the pill logic.
- `tools/check.sh -p hst daily` and `tools/check.sh -p hst-play next` pass.

## Not verified, not 1:1

- Not compared with the original. The Daily challenge and this end-of-match menu are our own front-end, with no original
  counterpart; PLAN.md says the front-end is ours to design.
- Not looked at on screen. No `--shot` of the result menu with a Daily tier was taken. The pills reuse the existing
  Gauntlet/Challenge box drawing, whose layout test covers one and two pills.
- Return to the Menu goes home (the Clubhouse / main menu, like ○ on the Daily page), not back to the Daily page. A match
  with no pick still lands on the Daily page.
- Not tested end to end: the launch flag and the result screen's own pill reading (`set_daily` → `pills`), or the result
  screen's pick reaching `daily_frame`. Both go through process-wide statics that other tests in the same binary read
  in parallel (the box layout test reads `pills` several times per run), so a test that sets them would be flaky. The
  tests cover the decision (`daily_end_menu`, `daily_pills`) and what each pick does (`daily_after_menu`).
