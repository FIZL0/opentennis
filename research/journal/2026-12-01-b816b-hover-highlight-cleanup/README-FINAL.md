# B816b: main menu hover highlight cleanup

Two fixes on the main menu's clubhouse screen.

## Flicker on the chosen tile

The chosen tile's rim was drawn as stacked thin outline shapes: a dark edge, a white ring, the gold, then the tile's own dark edge and gold ring. The tile breathes (a 2.5% scale pulse), and each thin outline snapped to whole pixels on its own, so the slivers between them shimmered.

Now (`crates/hst/src/play/main_menu/clubhouse/tiles.rs`, `rim` and `solid`) the chosen tile is three filled rounded shapes: a white edge (1.5 units), a gold band reaching 4.5 units outside the tile and 2 units over its edge, and the tile's colour inside. There are no outline shapes. The chosen tile no longer grows by 8 units; the zoom-out rect in `chosen_tile` matches.

A first version used an 8-unit pad plus the 8-unit grow and overlapped the neighbouring tiles. The gap between tiles is 10 units, so the reach is now kept inside the gap, breathing included.

## Yellow band on the switch

The pulsing gold band behind the whole Just me / Friends here / Online strip is gone (`clubhouse/switch.rs`, `draw`).

When the pointer is on the switch, the chosen pill lifts 4 units, gets a wider white-edged gold ring (4.5 units, clear of the next pill, which sits 6 units away), and a brighter yellow fill. Without hover it looks as before: a 3-unit gold ring and the usual yellow. The ring does not breathe, because breathing pushed it into the next pill.

## Tests

New `clubhouse/tests_hover.rs`:
- The chosen tile has exactly two shapes round it (white, then gold), no outlines, and reaches less than the gap at several breath phases.
- The hovered switch has no shape spanning the strip. Its chosen pill sits higher and wider than at rest and stays clear of the next pill.

`tools/check.sh -p hst clubhouse` passes.

## Shots

Captured in `context/b816b/run3/` (git-ignored), with `HST_CLUB_HOUR=12 HST_MENU=main` and `HST_KEYS` shots, at 1280x720 (16:9) and 960x720 (4:3):
- The chosen Match tile at two breath phases (3.0 s and 3.5 s).
- Daily chosen at 4:3.
- The switch hovered at both aspects.

Checked by eye: one clean border, no overlap, no band.

## Not verified / not 1:1

- Flicker absence was judged from still shots at two pulse phases and the unit tests, not from video.
- The front-end is ours to design (PLAN.md), so there is nothing in the original to match.
- The gold border beside Tournament's own gold fill shows only a small colour step. The white edge outside marks the tile.
