# B893 — Grand Palais (court 7) players cast their own sharp shadows on High/Original

User report (2026-12-03): on court 7 (indoor), with Shadows High or Original, the player shadow is soft and blurry.

## Cause

`crates/hst/src/main.rs` spawned the player-shadow ground (`shadow::players::spawn_ground`, called from `shadow::projected::spawn`) only inside the sun shade-map block. That block needs a shade frame, and court 7 has none. So no players' Ground resource existed, `ground_drawn` stayed false, and the players stayed in the sun's shadow map (the PCF blob).

## Fix

- `main.rs` remembers court 7's hole model stem (`ground_hole`) while walking the layout.
- After the shade-map block: if court 7 has a sun (`shadow::Sun::read` finds one) and the hole's model and materials load, it calls `shadow::players::spawn_ground` on it.
- Court 7 still gets no shade map and no props' projected shadows (unchanged).
- Shadow direction comes from court 7's own sun; darkness from the hole material's shadow strength, as on every other court (B871).

## Test

`shadow::players::tests::every_court_has_a_ground_for_the_player_shadows` (disc fixture, asked for during the run): every disc court (1 to 11, court 7 included) has a sun, and its layout's hole-1 model in both seasons yields a player-shadow ground mesh, so a court whose sun or hole fails to read can't silently fall back to the soft shadow. Confirmed it runs on real data: a forced failure listed courts 1 to 11.

## Check

`tools/shot.sh` with `--play --court 7 --shot-at 12`, `HST_WEATHER=0`, `--shadows high` vs `low` (shots in `context/b893/`, not committed):
- High: the player near the net has a hard-edged shadow, racket strings visible in it.
- Low: the soft blob, as before.

## Against the original

PCSX2 (copy 1, slot 1 → ○×3 → Fun Time Tennis → Singles → Ashley vs COM → Confirm Settings → Select Court → three
right of Miyabi = Grand Palais Indoor Court → Start the match!; shots in context/b893/orig/, not committed): the
original draws a compact, dark per-player shadow on court 7, under the feet and a little to the left, like other
courts' and like ours on High (same side, similar darkness).

## Not verified / not 1:1
- Court 7's shadow compared by eye at the PS2's 448-line output only: the original's shadow is a few pixels across
  there, so its exact length and darkness aren't matched beyond "looks the same" (rendering rule).
- The main.rs fallback now covers any court with a sun but no shade map, not only court 7; on the disc only court 7
  is such a court, so the others take the unchanged shade-map path.
