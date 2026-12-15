# B1061 — singles post-point reactions draw a team pick

Follow-up of B1060, which filed this gap. B1060's journal is `research/journal/2026-12-09-b1060-own-replay-timing/README-FINAL.md`.

## Result

Reproduced: yes. In singles, the original's plain post-point reaction draws a team pick. Ours did not. Fixed: the
team pick now runs with any number of players.

## Original

- Source: the `bots_singles` recording's save state, copied to scratch slot 8. Carol v Lola, with bots. A plain
  point with no replay.
- Captures: `context/b1061/plain.txt`. Probe: `context/b1061/probe.py`. Both are git-ignored scratch.
- At the reaction start the shared generator's index goes 31 → 33, so it makes 2 draws. Player 0 (the point's
  loser) plays team motion 50. Player 1 (the winner) plays 51.
- At reaction frame 5 there is no further draw.
- Why no frame-5 draw: the cut-away camera on frames 2 to 5 sits near the +z half, looking toward −z. Its eye is
  about (3.5, 1.6, 6.6). The winner stands about 3.3 m from it. The loser stands about 20 m away, at z −13.3.
  The voice's close-view test needs the projection scale over depth above 125. The loser is out of close view,
  and a winner on a team motion voices nothing. So nothing is drawn at frame 5.
- Our existing voice rule gives the same result once the team pick runs. No change was needed in
  `reaction_voices.rs`.

## Ours, before

- The team pick in `react` (`crates/hst-play/src/play.rs`) ran only with four players.
- New test `singles_reactions_draw_a_team_pick` (`crates/hst-play/src/play/singles_reactions_tests.rs`) failed on
  main: `Start { draws: 0, motions: [44, 45] }`, expected 2 draws.

## Fix

- The team pick runs whatever the number of players.
- Points the game's own replay shows still skip it. That was B1051, already matched.
- `singles_own_replay_reactions_run_once_in_the_replay` still passes.

## After

- `singles_reactions_draw_a_team_pick` passes. Each singles reaction start draws once per won or lost reaction.
  A game-ending `_set` reaction draws none, and neither does a body hit's. Team motions appear.
- All 434 hst-play tests pass.

## Not verified / not 1:1

- Our test match (characters 6 v 1 from a fresh start) is not the original's save state. Our sim cannot start from
  the PCSX2 save state. So the test checks the draw count and that team motions occur. It does not check the exact
  motions 50 and 51 of that point.
- The frame-5 no-draw was explained from the camera and player positions (the loser about 20 m deep, out of close
  view). It was not shown by running our voice step on the original's exact point.
- Three-player matches: the gate change also lets them pick. We have no three-player match, so this was not checked
  against the original.
- A singles point that ends a game: the test expects no team-pick draw there (the `_set` reactions aren't picked
  from, as in doubles). The original was only captured on a plain point, so this wasn't seen in singles.

## Review

The spec review found no wrong code. It flagged gaps in the proof. Added `a_singles_winner_on_a_team_reaction_draws_no_voice_roll`:
a singles winner on any team motion voices nothing and makes no roll, which is half of why the original has no
frame-5 draw. Own-replay points in singles are already covered by B1060's
`singles_own_replay_reactions_run_once_in_the_replay`, which still passes. The rest is listed above.
