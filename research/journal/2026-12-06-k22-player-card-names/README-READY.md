# K22: player card names and stats, concept revision 2

Concept page: https://claude.ai/artifact/1d3DAWX3uCJUB5fsBjwJbX (updated in place, now version 3). Run-page copy:
context/notes/concepts/K22.html. The person picks A, B or C; the build task is filed blocked on that choice.

## Why a revision

User feedback on 2026-12-06 on the first concept page:

1. The mock-ups did not use the game's border style or fonts.
2. The stats panel must show every stat category, not a subset.
3. The 1P portrait ring cut off the top of the head.

Pictures are embedded as data URIs in the page, so it opens on its own.

## What was done

- Fresh "before" screenshots from our renderer, via tools/shot.sh:
  - Match: `--play --singles --pads -,k,-,- --chars 4,8 --names ",Anastasia Romanova"`.
  - Pause screen: `HST_KEYS="50:Escape"`.
  - Point pop-ups: one HST_KEYS shot= every second.
  - "Momoko small, Jun big" board: a doubles run with all CPU players.
- Mock-ups were composited with a Python/PIL script kept in session scratch (not committed) on those screenshots:
  - The game's own panel frames and stripes are kept.
  - Names, digits and "Stats" are re-lettered with the game's font crates/hst/assets/fonts/MPLUSRounded1c-ExtraBold.ttf,
    in the look of the stat labels: white-to-grey fill, dark outline, soft drop.
  - Faces are redrawn from the baked head close-ups in the preview cache, with the whole head (hair top to chin) inside
    the ring.
  - The stats panel mock-ups show all nine rows plus the Longest Rally / Match Time bar.

## Findings

- The font's digits are already tabular (all have equal advance). "Tight aligned digits" is therefore a spacing change
  in our code, not a font change.
- The face crop that cuts the hair is the panel crop in crates/hst-base/src/inspect.rs (PANEL_CROP, matched to the disc's
  40-px faces). That file is not on the K22 task line, so the build task must add it.
- The pause scoreboard showed the character's name ("Miranda") for a player named "Anastasia Romanova", while the stats
  panel showed the player's name. Every option fixes this.

## Options on the page

- A, tidy in place: long name 16 px on the board, about 2.4x today in the stats header.
- B, name ribbon (recommended): the name sits in a darker band along the card's foot, with the face up and centred. The
  stats header is 44 px taller. Long name 32 px on the board, about 3x in the header.
- C, name pill above each panel: 26 px, biggest faces. The panels get taller.

## Not verified / not 1:1

- The mock-ups are composites, not renders of built code. Name sizes are measured on 2048x1152 screenshots, and the
  stripes under redrawn areas are regenerated, so exact pixel sizes in the build may differ.
- The point pop-up's "Sets/Games" tally row was left as it is (not redrawn).
- Front-end and HUD layout need not match the original (PLAN.md), so no comparison against PCSX2 was made.
