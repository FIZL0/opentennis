# F89: cleaner trophy icon

## Task

Redo the trophy icon. The old drawn trophy looked poor. Draw a cleaner cup (bowl, two handles, stem, base) that reads at small sizes. Check every screen that draws it with `--shot`, before and after.

## What changed

- `trophy()` in `crates/hst/src/play/main_menu/arena.rs` is rewritten. A small helper `corners()` draws a box with each corner rounded on its own.
- The old trophy was a round gold blob with a detached stem block. Its handles were faked with an ink ring and a "transparent" hole.
- The new cup is built from shapes in units of a tenth of its height:
  - a flat lip, wider than the bowl, with a lit top edge;
  - a bowl with square top corners and large rounded bottom corners, so it tapers;
  - a crescent of deeper gold down the bowl's right side (the deep bowl is drawn first, the gold bowl is nudged left over it), and a white shine down the left;
  - two ring handles drawn as real outlines (the quad's rim mode), half behind the bowl;
  - a knot, a thin deep-gold stem, a collar, a gold step, and a deep-gold base with a gold plaque line.
- Every part is first drawn grown by an outline width (0.45 of a unit, at least 1 menu unit) in ink. The whole trophy therefore has one dark outline and reads on any backdrop and at small sizes.

## Where it is drawn

Found from the call sites:

- the Challenge screen's medal column (top right, 40 units tall);
- the Gauntlet ladder's medal column (same size);
- the tournament bracket's cup over the final (large).

The tournament Champion screen does not draw it.

## Before and after

Shots taken with `tools/shot.sh` and `HST_MENU=challenge-list`, `gauntlet-ladder` and `tour-standings`, before and after the change.

- Side-by-sides: `context/f89/ba-challenge-list.png`, `context/f89/ba-gauntlet-ladder.png`, `context/f89/ba-tour-standings.png`.
- Raw shots: `context/f89/before` and `context/f89/after`.
- Close-ups: `context/f89/after/both.png`.

By eye, the new cup reads clearly at the roughly 40-unit medal-column size and at the bracket size. The first try had a hard-cornered shade block on the bowl; the crescent replaced it.

## Tests

- `tools/check.sh -p hst main_menu` passed (699 tests).
- No new test. This is a drawing-only change.

## Not verified / not 1:1

- Menus and the front-end are ours to design (PLAN.md). The original has no such icon to match, so there is no comparison to the original.
- Shots were taken at 16:9 only. The trophy scales uniformly with the medal column and the bracket, which already lay out at any aspect ratio.
