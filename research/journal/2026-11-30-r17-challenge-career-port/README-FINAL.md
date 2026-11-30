# r17: Challenge tier and career port

`crates/hst-sim/src/challenge_career.rs`: `tier_step`, `grade`, `ScoreSums` (fed once per finished game, tie-break
included), `end_of_match` (tier step, career entry, record flag, tier 16). Unit tests cover the grade table, tier
rule, score sums and fix-up, record and tier 16. The match tier is passed in; reading roster tiers from the disc and
wiring `ScoreSums::game_ended` into the match flow are queued as follow-ups.

## Not verified / not 1:1
- Not checked against a recorded Challenge match (the spec itself was by code reading only).
- Rounding `trunc(x + 0.5)` in the score average and side-0 score assumed from the spec's "round".
- Guards for zero games / zero averages are mine; the spec does not define them.
