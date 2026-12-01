# B794 — Challenge/Gauntlet picks on the roster (F22 follow-up)

## What changed

- **Gauntlet costume**: a Gauntlet run keeps the costume picked with L1/R1. It is stored on the Gauntlet setup and in
  the saved run. A run started on Random starts on costume 0. Try again and New start keep the costume.
- **Hand swap carried into the match**:
  - Challenge: the Select swap applies to you and, in doubles, to the partner.
  - Gauntlet: the swap is kept in the saved run. Old saves read as no swap.
- **Costume hint in a Challenge legend**: the hint shows only when the character under the cursor has more than one
  costume owned. A greyed, not-owned tile shows none. A character with only costume 9 owned gets none.
- **Doubles Challenge partner**: a partner never picked before starts on the Random card, like any seat entering the
  select. ✕ there draws a character the match allows (another than yours where there is one) on a costume the save
  owns. Once a partner is picked, the next pick starts on it.
- **Two fixes found by the legend test**:
  - "Ready" was shown on a greyed tile where ✕ is refused. It is now hidden there.
  - The partner's ↓ was blocked on the grid once 1P was ready, so it could not reach the strip. Now ↓ is blocked only
    for a seat that is itself ready.

## Tests

- `contest.rs`: `contest_picks_keep_costume_and_hand`, `challenge_partner_starts_fresh`, `challenge_costume_hint_follows_owned`.
- `legend_lists_what_each_screen_handles`: gained a "Challenge starts" case (singles with a one-costume character, and
  a doubles partner on Random).

## Not verified / not 1:1

- The partner starting on Random is our reading of "a fresh pick". The original's Challenge partner pick was not
  checked against PCSX2. The front end is ours to design (PLAN.md), so this is not a spec.
- Hand swap and partner state for a Challenge are kept in memory only, like the character picks. A restart forgets them.
- A character with exactly one owned costume cannot arise from real progress, because owning a character gives
  costumes 0–3. The one-costume case is therefore tested on a tile you cannot pick.
- Not run in the live game. Unit tests only.
