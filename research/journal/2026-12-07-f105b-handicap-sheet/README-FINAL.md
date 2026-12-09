# F105b: Handicap sheet UI (concept K23)

The handicap sheet is a modal over a player's card. A pill on each card says what changed. Front-end only, so
nothing here has to match the original 1:1 (PLAN.md).

## What landed

`crates/hst/src/play/main_menu/handicap.rs` (rewritten):

- **Opening the sheet.** △ (keyboard L) opens it.
  - Local: 1P's press on any ready card on Ready to play?. A tap on the card's handicap pill also opens it.
  - Online: the host's press on the hovered taken lobby seat. This replaces B40g3's L2/R2.
  - Presses from other devices are swallowed while the sheet is open.
- **Rows.** All five, Serve, Stroke, Volley, Impact, Footwork, Sweet-spot assist.
  - Each grade row is a 6-step stepper in the roster meter colours, with the grade letter (grades.png).
  - S is gold on every step, with a glow.
  - A changed row shows the card's own grade as a faded letter beside it. When lowered, pale ghost steps show how far up it goes.
  - All five over even grades steps them all. Over mixed grades, ← goes to the lowest and → to the highest.
- **Keys.**
  - ✕ / △ (Enter / L) save and close.
  - ○ (Esc) closes without saving.
  - □ (Tab) resets the draft to default (own grades, assist off). It stays unsaved until ✕ / △.
  - The player is never removed.
  - The legend reads Move / Change / Save / Save / Reset / Cancel.
- **Touch.** The sheet has Reset, Cancel and Save buttons.
- **Narrow cards** (four-seat lobby, 4:3) use short row names and drop the faded letter.
- **Own grades.** They come from the disc tables each frame (system `own_grades`), because the press handlers have
  no text tables. Until they arrive, ← / → on a grade row is refused.

**Saving.** The grades are kept in a compact form so the pill can word them:

- all equal: "All B"
- all lowered by the same count from the character's own: "N grades down"
- otherwise: per-stat grades

Locally, the result goes on the card and reaches the match as `--handicap` words, by match slot.
Online, the host sends `Cmd::Grades` (from F105a) and `Cmd::Handicap(seat, 0)` to clear old weights.

**Card pills** (`handicap::pill`).

- Local Ready to play? screen: every ready card shows a pill saying what changed, e.g. "No handicap",
  "2 grades down", "Footwork D", "All B · Assist", "Sweet-spot assist".
- Another person's card gets a "Set by 1P" chip.
- Online, the host sees a pill on every taken seat. Guests see the pill when a handicap is set, with a "Set by host"
  chip. On cards too narrow for both, the pill itself reads "Set by host".

**End stats screen** (`hst-play` match_stats, `plate.rs`, `pause_board.rs`). A handicapped player gets an orange
"Handicap" word under their plate tag, where a computer's rank goes. The rank gives way.

**Other code.**

- `roster/stats.rs`: the meter colours are now shared constants `GRADE_COLOURS`, `S_GOLD`, `S_GLOW`.
- Type change: `Player.handicap` went from u8 weights to `grades::Handicap`. `gauntlet/run_rules.rs` and its tests
  were adjusted.
- `online/tests.rs` (F81): the host's △ now opens the sheet. A △ still never swaps teams.
- `HST_MENU` samples: `confirm-sheet`, `confirm-sheet-wide`, `confirm-sheet4`, `confirm-handicapped`,
  `lobby-sheet`, `lobby-sheet-guest`.

## Verified

- `tools/check.sh -p hst`: all pass, including 7 handicap tests:
  - pill wording
  - All five / keeping
  - confirm sheet: open, step, cancel, reset, save, the `--handicap` flag, and ISO setup
  - lobby host sheet sends `Cmd::Grades`
  - lobby pill tap opens the sheet
  - confirm pill tap
  - other pads can't open it
- `tools/check.sh -p hst-play`: all pass, including `a_handicapped_player_is_marked`.
- `HST_MENU` shots at 16:9 and 4:3 (960×720) are in `context/f105b/run1` to `run7`:
  `confirm-sheet`, `confirm-sheet4`, `confirm-handicapped`, `lobby-sheet`, `lobby-sheet-guest`.

## Not verified / not 1:1

- The front-end is ours (PLAN.md). Nothing here is meant to match the original.
- The card's stat meters still show the player's own grades, not the handicapped ones. Only the pill says what changed.
- The online save was not tried between two real machines. Only the message the host sends was tested.
- The stats-screen Handicap mark was checked by a layout test only. It was not seen at the end of a real match.
- The old B616 footer stepper (`handicap::stepper`) is still called from the roster column footer. The Ready to play?
- Review: the pause screen board shows the Handicap mark too (it shares the plates with the end stats screen); a handicapped computer's rank gives way to the mark (one spot under the tag). Kept on purpose.
  screen draws compact cards, so the pill is what shows there.
