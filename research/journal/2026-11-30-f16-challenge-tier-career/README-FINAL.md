# F16: Challenge tier and career stats (port)

Port phase of the spec in `research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md`. Written from the spec only; the decompile was not read.

## What landed

- `crates/hst/src/challenge_career.rs`:
  - `ScoreSums`: fed once per finished game or tie-break with both sides' point counts. Each game gives the game winner's percentage of points, computed in PS2 floats via `hst_sim::ps2`. End scores show the winner at least 51.
  - `grade`: the 0..5 table.
  - `tier_step`: one step up while below the match's tier.
  - `match_tier`: the roster tier of the first opponent's own row. This is AIParam.csv's rank cell (`AiParams::rank`).
  - `update_career`.
  - `reaches_tier_16`.
  - `shown_tier` (spec section 5).
  - `finish`: ties these together in spec order. Tier step on a win, then the rank-6 career update (win or loss), then the tier-16 test.
- The career list is 28 entries (2 × character + hand). `finish` pads an older 14-entry save list.
- Nothing calls `finish` yet. Match setup and the result screen (F13/F14) will.

## Verified

- Unit tests for every rule: game percentages (including a deuce game and a tie-break), match scores, the winner fix, grade bands, tier step, a rank-6 loss being recorded, a new record only on a played entry, and the tier-16 test only for hand 0.
- `roster_tiers_from_disc`: checks that AIParam.csv's rank cell for rows 0..55, read from the disc, equals the 56 roster tiers the spec read from the original's RAM over PINE. Passes.

## Finding

The tier-16 test runs after the same match's tier step. So a tier-14 player whose win steps them to 15 can reach 16 in that same match. This follows from the spec's order and gives one "tier up" message.

## Not verified / not 1:1

- Score sums and end-of-match percentages were not compared to a recorded match of the original. There is no save with a rank-6 Challenge match ready, and the original's sums cannot be located in RAM without the decompile (clean room). The tests use hand-worked values from the spec's formula. Follow-up F17 (Challenge score check) is filed to record one.
- Tier step, career update, tier 16, new-record and tier-up messages come from the spec (code reading in R16). They have not been observed in the original.
- `hand` is kept as the pick screen's opaque 0/1 value (spec: front-end matter).
- `shown_tier`'s input (the computer-controlled marker) is not wired to anything yet.
