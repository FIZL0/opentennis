# B833 — a computer teammate on Random at a chosen difficulty

Report (user, 2026-12-02): a computer teammate in doubles set to Random at a difficulty (e.g. King) went into the match as Kaito in costume 1, not a random character at that difficulty.

## What I checked

- Local doubles select, every way a computer gets its pick: computers added from the select's "Add CPU" cards, computers added before the select, the card itself on Random, the COM cursor moved onto the Random card (mouse hover) then R1 to King then ✕, and Start's fill of computers not ready. Every path readies on a pick at King, and the match flags carry it. With the disc's ranks, King in doubles is only Will in costume 5 or 10 (singles is the same).
- Launched the match with exactly those flags (`tools/shot.sh`, screenshots in `context/b833/`): Will in costume 5 or 10 on court, HUD says COM King. The match side is fine.
- The user's installed custom characters (many with Will's AI row, so drawn at King in costume 5) have no Kaito donor, so they don't explain it either.
- Found the loss in the Gauntlet's doubles run. The partner's ✕ on Random at King drew a King pick, but when the run started (`gauntlet_partner_picked`) the card still said Random, so the pick was thrown away and the run drew any disc character other than yours, in its first costume ("costume 1"). Kaito was that draw in the report. A Challenge partner can't pick a difficulty (L1/R1 on its Random card does nothing), so Challenge isn't affected. Tournament doubles and the Daily keep the drawn pick.

## Fix

- `gauntlet/partner.rs`: a computer partner on Random with a difficulty picked keeps the character and costume its ✕ drew at that difficulty for the run. Random with no difficulty still draws at the run's start, as before.
- `menu_impl.rs`: the Random card's draw and its list of difficulties now share one pool (`random_pool`). It leaves out characters the current mode bars (Challenge, Gauntlet, Daily rules). In a Gauntlet run (as in a mods-off lobby) it offers a disc character's own 10 costumes only, no costume-pack costumes, since the Gauntlet plays disc characters in their own costumes. So a Gauntlet partner's draw is always one the run can keep.
- Test: `com_picks::a_com_teammate_on_random_at_king_plays_at_king`. Local doubles: three computers, each moved onto Random by the COM cursor, R1 to the top difficulty, ✕: each readies at that rank and the match flags carry it. Gauntlet doubles: the partner on Random at the top difficulty; the run's partner plays at that rank and is kept. It fails without the fix.

## Not verified / not 1:1

- The test uses the shared test rank table, where the top doubles difficulty is not King (the table is global across parallel tests, so it can't be swapped for the disc's). The disc's King-in-doubles pairs (Will 5/10) were checked separately with a throwaway probe test and a match screenshot.
- Couldn't reproduce the report itself: no path on the local select ends on Kaito costume 1. The Gauntlet is the only path found that drops the difficulty. That it was the user's case is inferred from "costume 1" plus a random character.
- On the next rung's select, the Gauntlet partner's card shows the drawn character (e.g. Will, costume 5), not the Random card at King. That fits "the partner on its last pick" but differs from how it was picked.
- No comparison with the original game: the select and Random difficulty are our own front-end (PLAN.md: menus are ours to design).
