# B970: Stats screen header row

Task B970 (user 2026-12-07, from the user's screenshot `context/notes/uploads/20261207-091532-image.png`). The header
row of the stats screen (faces, 1P/COM tag, names, big "Stats") was too tall, the two face rings (Ashley, Felipe) did
not line up, and the striped background behind each tag stopped short of its face ring.

## Where

- `crates/hst-play/src/play/match_stats.rs`: header layout and the pill plates.
- `crates/hst-play/src/play/match_stats/plate.rs`: header ribbon size.

The task line named `menu_art.rs`, but that file only rebuilds the stats sheet's lettering, so it is not where the
layout lives.

## Reproduced first

`tools/shot.sh` with `HST_STATS_PAGE=1 HST_STATS=4 HST_WEATHER=0 --stage 10 --play --singles --chars 0,3 --pads -,-
--shot-at 14`, at 16:9 (1280x720) and 4:3 (`HST_SIZE='960 720'`), plus doubles (`--pads -,-,-,-`). Shots are in
`context/b970/run2` (before), `context/b970/run3` (after), and `context/b970/before-after.png` (side by side).

Causes:

1. The header pill art from the disc sheet has a plain half disc at its outer end, where the original drew the
   portrait, and stripes only on the inner part. The pill was drawn as cap, transition and stripes, so the stripes
   stopped at the ring (left) or partway under it (right).
2. The ring art's circle is 44 px and sits against the left edge of its 48 px box. The right ring was placed by
   mirroring the box, so its circle sat about 4 px further in from the edge than the left one. Measured in the before
   shot: ring centres 135.5 px vs 127.5 px from their dividers. Ring height and size were already equal.

## What changed

- Each pill draws only a 6-texel column of its striped part, stretched across the whole 96 px column, so the stripes
  run under the ring.
- Header extra height (`HEAD`) 44 to 26, so the header is 66 px instead of 84 px on the 640x448 screen.
- Ring box 48 to 40 px (circle about 36.7 px). The right ring is placed so its circle mirrors the left one, 2 px in
  from each column's outer end.
- Tag and rank are centred on the circle.
- Name ribbon 32 to 26 px tall, with its top 40 px below the header (was 52).
- The board scales to fit, so rows come out a little larger (row pitch about 47.8 to 49 px in the 16:9 shot).
- The pause board shares this layout, so it gets the same header.

## Result

- Ring centres are 313.5 and 313 px from the board's middle, so the rings are symmetric.
- Stripes show under both rings, in singles and doubles, at 16:9 and 4:3.

## Tests

- `tools/check.sh -p hst-play match_stats`: 34 passed.
- New assertions in the singles test: rings mirror about x=320 with equal size and height, and each pill is one striped
  quad across its whole column.

## Not verified / not 1:1

- The front end and stats layout are ours (PLAN: menus need not match the original), so there was no PCSX2 comparison.
- Long two-line names (e.g. "Anastasia Romanova") get a 20 px name room instead of 26, so they shrink a little more.
  Not screenshotted.
- The 44 px circle size in the ring art was measured from the shots (circle extent), not read from the sheet itself.
