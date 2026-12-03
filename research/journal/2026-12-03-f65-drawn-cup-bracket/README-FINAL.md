# F65 — the drawn cup shown as a bracket

## What changed

- The page shown after Draw (before Start) used to list the teams and first-round
  matches as text cards. It now draws the cup's own bracket with the same renderer
  the in-cup bracket page uses (`draw_bracket` in
  `crates/hst/src/play/main_menu/tour_screen.rs`): faces, name plates, link lines,
  rounds closing in on the cup in the middle.
- The first round is filled in. Later rounds are open (dashed) plates reading
  "X or Y" / "Winner of …", as the in-cup bracket shows before any match is played.
- Start / Re-draw / Change players stay below the bracket. The "The draw" title and
  the count line ("6 players · 16-player cup · 10 computer") stay above it.
- The page uses the night-stadium backdrop, like the in-cup bracket page.
- The old text-card helper (`cards`) is removed.
- Doubles plates show two faces per team.

## Shot screens added

- `HST_MENU=tour-drawn-4` and `tour-drawn-16` (and `tour-doubles-drawn-4` /
  `-16`) give the drawn page at 4 and 16 entrants. `tour-drawn` stays the 8-entrant one. Routed in `crates/hst/src/play/main_menu/setup.rs`.

## Check

- `tools/shot.sh` with `HST_SIZE "1280 720"` and `"960 720"` at 4, 8 and 16
  entrants, singles and doubles: all lay out with no overlap, scaled uniformly.
  Shots are in `context/f65/` (not committed).
- `tools/check.sh -p hst tour`: 374 passed.

## Not verified / not 1:1

- Front-end screen, ours to design (PLAN.md): there is no original to match.
- Faces before Start are the "?" tile (two per team in doubles). Nobody has picked
  a character yet; real faces appear as matches are played, like the in-cup bracket.
- "Every later round empty" is read as "no one through yet": later plates keep the
  renderer's open look and the "X or Y" / "Winner of …" words rather than being
  blank, so the page matches what Start then shows.
- The pointing hand beside Start sits partly off the left edge at 4:3. The button
  row is unchanged from before.
