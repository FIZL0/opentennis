# B875 — back hair in the post-match result phase

## Task

The B870 hair-chain spec (`research/journal/2026-12-03-b870-hair-chain/SPEC.md`, skip rule and "Settled while reviewing") says that in the post-match result phase, characters 0 and 2 keep their back hair as the clip poses it, whatever they play.

`hst_base::hair_chain::kept` already took an `after_match` argument, but `bend` always passed `false`.

## Done

- `hst_base::hair_chain::AfterMatch`: a resource, off by default, initialised by the hair chain's plugin. `bend` reads it and passes it to `kept`.
- `crates/hst-play/src/play.rs`: a new system `hair_after_match` (in `Update`, before `bend`) turns the flag on while the post-point has the umpire's match call going (`PostPoint::calling_match`), off otherwise and outside a match.

## Why `calling_match`

Our port doesn't play the original's match-over phase. The next match starts once the umpire's match call ends (see the existing ponytail at `Next::MatchOver` in `play.rs`). The original freezes the players from the match call until that phase, so the match call is the closest stretch we have to the result phase.

## Tests

- `tools/check.sh -p hst-base hair_chain` passes. The existing `kept` tests cover `after_match = true`.
- `hst` builds clean.

## Not verified / not 1:1

- **Result-phase window.** The original sets the result-phase mode in its match-over phase, after winner and loser are decided. We have no such phase, so the flag spans our match call instead. It starts a little earlier than the original's and ends when the next match starts. This becomes exact if the match-over phase is ever played.
- **No by-eye check against PCSX2 at match end.** The change is presentation only (hair), and during the match call characters 0 and 2 usually play point reactions, which already keep the clip's hair. The difference is therefore rarely visible. It does not touch the sim or its RNG.
