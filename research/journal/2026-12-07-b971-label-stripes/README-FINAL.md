# B971 — grey stripes in remastered menu labels' white fill

## Bug

Remastered labels (pause "Resume the Match", "mph", etc.) showed faint grey
horizontal stripes in their white fill.

## Cause

`Style::sample` (`crates/hst-play/src/play/menu_art.rs`) averaged every "bright"
pixel per row into a gradient stop. Anti-aliased edge pixels of horizontal
strokes (letter tops, the t crossbar, the middles of a and e) pass the bright
threshold and darkened those rows.

## Fix

Each row's colour now comes only from interior fill pixels (all four
neighbours bright). Rows without any interior pixel are left out and the
gradient blends past them. A glyph too thin to have any interior pixel keeps
the old every-bright-pixel sampling. Outline colour and width sampling are
unchanged.

## Verification

- Reproduced: yes. New unit test
  `play::menu_art::tests::white_label_samples_solid_white` (a white "T" on a
  black ring, with grey 0.75/0.7 half-covered rows above and below its
  crossbar) failed on main's code (`row at 0.225: [0.75, 0.75, 0.75]`) and
  passes after.
- `tools/check.sh -p hst-play menu_art`: 9 tests pass.
- A/B shot: `HST_WEATHER=0 HST_PAUSE=6 tools/shot.sh … --play --shot-at 8`,
  before (main) and after binaries. Files in `context/b971/run1/`:
  `pause_before.png`, `pause_after.png`, and crops `resume_before.png` /
  `resume_after.png`.
- Median fill per row inside "Resume the Match": before 203–245 (striped),
  after 250–255 on every interior row. Only the anti-aliased top and bottom
  edge rows are lower, in both.

## Not verified

- Not 1:1. Compared against our own renderer before and after only, not
  against a PCSX2 capture of the original. Rendering only has to look right;
  the disc glyphs are plain white over a dark outline, which the after shot
  matches.
- Only the pause menu was shot. Other sheets (stats, pop-ups) go through the
  same sampling but were not individually shot.
