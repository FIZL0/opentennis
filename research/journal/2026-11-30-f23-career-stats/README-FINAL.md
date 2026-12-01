# F23: career stats on the Clubhouse player card

`crates/hst-play/src/play/player_stats.rs`: `Career` per player name, kept as counts (matches, wins, points won,
missed, double faults, aces, hits/sweet, late/net, strokes/forehands, fastest serve km/h + the character who hit it),
so a rate over many matches is the totals' rate, not an average of percentages. Saved as `saves/career.json`
(browser: page storage) through the new `save_game::career` read/write, the same pattern as gauntlet and challenge.

At match end, `match_stats::match_over` hands the raw per-player counts to `player_stats::ended` before the stats
reset. An Update system `commit` adds every human player's counts once per finished match, when the result appears;
a Local flag guards against counting twice. Players are named from the names resource; a nameless human is counted
under "Player N" (their seat, matching the card's fallback "Player 1"). A player's team is `p & 1`, so the winner's
team gives a win. Netplay matches count the remote human too, under their name. Nothing in the fixed-step sim reads
this, so the replay tests are unaffected.

The character name for "fastest serve, who hit it" comes from the stats plate's character words: `plate::character`
is now `pub(in crate::play)` and re-exported as `match_stats::character_name`.

`crates/hst/src/play/main_menu/clubhouse.rs` (F22 moved the card there from `home.rs`, which the task line named)
shows eight rows in place of "not tracked yet": Matches played "12 (7 won)", Fastest serve "116 mph Kaito", Points
won, Sweet spot hits %, Net play rate %, Forehand shots %, Missed shots, Double faults. The card shows the name it
is currently showing, since saved names rotate every 5 s.

Checks:
- `tools/check.sh -p hst-play player_stats`: 3 tests pass (`two_matches_sum_their_rates`: two matches summed, rates
  50% / 62.5% / 50% from the totals, fastest serve and who; round trip; nameless key).
- `tools/check.sh -p hst clubhouse`: passes.
- `--shot` of the main menu with `HST_DATA` pointing at a scratch folder holding `names.txt` ("Ann") and a
  `saves/career.json`: the card shows 12 (7 won), 116 mph Kaito, 318, 43%, 26%, 53%, 96, 9. Screenshot kept in
  `context/f23/run1/menu1.png` (not in git).

## Not verified / not 1:1
- "Service game wins" from the original's Data > Stats is not counted: the end-of-match stats (`hst_sim::stats`) have
  no service-game count, so the card shows Points won in its place, as the task allowed.
- The row layout and wording are ours (front-end, not 1:1 by rule).
- The end-to-end path (a real match ending and writing `career.json`) was not played through in this run. It is
  unit-tested, and the card was shot from a prepared save only.
- Netplay matches count the remote human too, under their name (as above); not checked on a live netplay match.
- A nameless human's totals go under their seat ("Player 2"…); the card only shows saved names (else "Player 1"), so those
  totals are kept but not shown until that name is saved.
- Fastest serve in mph uses the stats screen's conversion (PS2 float multiply), so it reads the same.
