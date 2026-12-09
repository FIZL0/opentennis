# F101: name ribbon on the score board and stats board

Task F101 (user 2026-12-07, build option B "Name ribbon", concept K22). Player card names and stats are legible:
names share one size and wrap before they shrink, the digits are tight and aligned, and the pause scoreboard, stats
panel and point pop-up use one lettering style. The HUD and front-end layout here is ours (option B), not the
original's.

## What changed

- `crates/hst-play/src/play/name_tags/fit.rs` (new): how a name is set in its box. It squeezes to 85% at most (was
  70%), then wraps at the split that balances the two lines, then shrinks. Names that share a board come out one size
  (`fit_all`). Every line uses the plate tag's lettering: white with a dark outline.
- Score board, both the in-match game/set pop-up and the pause/end board (`popups.rs`, `card()`):
  - Singles: the face sits up in the middle of the stripes, with a 40 px darker ribbon along the card's foot carrying
    the name.
  - Doubles on long matches (80 px per player): same layout, 28 px ribbon.
  - Doubles on short matches (48 px per player, no room under the face): the ring shrinks to 36 px at the outer end,
    and a 48 px ribbon fills the stripes beside it.
  - The ribbon shows the player's own name if a human set one, else the character's (a mod character by its own name).
- `crates/hst-play/src/play/name_tags.rs`:
  - A ribbon-shaped slot quad becomes a Ribbon.
  - On a point pill, a named player keeps a smaller 1P..4P tag on top, with the name below it in the rank row's room,
    wrapping. This now happens on both screen halves; before, the right half had only the label's width.
  - Bug fixed on the way: CPUs share the COM slot, so every CPU's ribbon named the first CPU. CPUs are now counted in
    order.
- Stats board (`crates/hst-play/src/play/match_stats.rs`, `match_stats/plate.rs`, new `match_stats/values.rs`):
  - The header is 44 px taller. Each column has the face in the ring, the seat tag (COM and rank, or 1P..4P) beside it,
    and a name ribbon under them.
  - "Stats" is redrawn in the outlined lettering. The last row reads "Match Rating" (the "/100 pts" is dropped; pts sits
    in the value column).
  - Values are tight (digits 14 px apart, the point 7 px) and right-aligned down each column. mph, % and pts are small
    (0.6 scale) in a narrow unit column on the digits' baseline.
  - The Longest Rally and Match Time digits are tight too.
  - The pause scoreboard shows the player's name, not always the character's.
- `crates/hst-base/src/inspect.rs`: the panel face crop is widened so the whole head sits inside the rings.
- `GLOSSARY.md`: "Name ribbon" entry added.

## Checks

- Tests: `tools/check.sh -p hst-play` for name_tags, match_stats, popups and panel passed. `tools/check.sh -p hst-base
  inspect` passed. Clippy is clean.
- New tests cover: squeeze, wrap and shrink order; one size for a shared board; tight, aligned values; ribbon placement
  clear of the rings; the CPUs' ribbon player mapping.
- Screenshots of our build, all at 16:9, in `/home/ryha/repos/opentennis/context/f101/` (git-ignored, not in the
  journal):
  - singles pause board and point pop-ups: `run3`, `run4`
  - doubles pause board: `run6`
  - doubles in-match game board: `run7`
  - Names were legible on all of them, including the two-line "Anastasia Romanova".

## Not verified / not 1:1

- (a) Not compared against PCSX2. The HUD and front-end layout is ours (option B) and need not match the original.
- (b) The ribbon colour is the stripes' own texel tinted darker. It was chosen by eye.
- (c) The short-match doubles layout (36 px ring, ribbon beside it) is a judgement call. The concept page only mocks up
  singles.
- (d) The pre-serve panel pill uses the same named-pill mode but was not screenshotted.
- (e) The 4-player stats header with very long names was not screenshotted.
- (f) The wider face crop changes the pre-serve panel faces too: whole heads now, not the disc's tighter crop.
