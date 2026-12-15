# F111 — Gauntlet: Singles / Doubles tabs, one layout (concept option A from context/concepts/gauntlet-flow)

## What changed

- A local run's Setup and Ladder pages now share one layout: Singles and Doubles tabs at the top, the ladder on the left, one card on the right (the new-run setup or the next match's VS card). Switching tabs swaps the card's contents; nothing else moves. Wide windows centre the ladder+card pair instead of leaving a gap between them.
- Each tab says what waits on it: "Singles - Match 4" (with a dot) for a run in progress, "Doubles - New" otherwise. Tap the other tab, or □/Tab to flip. L1 = Singles, R1 = Doubles.
- The Format row is gone from Setup. Rows are Start rank, Sets, Games, Offbeat Rules, (Mod opponents), then a "Start run" button under the card. ↑↓ walk the rows round, ←→ change values.
- The Characters pill and its Select hint are gone. The Setup card shows your face(s), names and "tap to change"; tapping it opens the character select.
- On the Ladder, your card says "You - tap to change". ↑ from the buttons focuses it, ✕ opens the select. Doubles also has a "You: A & B - tap to change" pill. Select still works silently.
- The Ladder card's wins line reads "3 wins from Lv 3" (was "3 wins so far, started at Lv 3"), matching the concept mockup. The best run stays on its own line, so long text never scrolls on narrow cards.
- Buttons read "Play match N" / "Give up run".
- Online team-up runs keep their old layout, no tabs.
- Code: new module `crates/hst/src/play/main_menu/gauntlet/page.rs` (layout + local Setup card). Tests in `gauntlet/tests_tabs.rs`, and a rewritten `gauntlet/tests_focus.rs`.

## Checks

- `tools/check.sh -p hst gauntlet`: 60 pass.
- `pad_pills`: 7 pass.
- Clippy clean.
- Screenshots at 4:3, 21:9 and a phone shape with a notch (in `context/f111/shots/`, not committed) looked right.

## Decisions

- The game font has no "·", so separators use " - " (matches the existing "COM - Hopeful").
- "tap to change" sits on its own line on the Setup card, so long doubles names never scroll.

## Second session (2026-12-09)

The first session was cut off while waiting for its spec reviewer. The code had merged (with a merge repair: main's Gauntlet COM-partner test now uses the Doubles tab), but this journal and the review were lost. This session restored the journal, ran the review, and changed the wins line.

Review points, kept as they are:

- On a doubles Ladder, your team is a "You: A & B - tap to change" pill rather than faces, since both big cards show the computer pair.
- "Play match N" plays straight away on the run's characters (as before, B832c). Changing character is the tap on your card.
- The Select "Rules" pill went with the old pill band, because Offbeat Rules is now a row on the card, and that row is tappable.
- L1/R1 had no other use on these pages.
- The legend shows □ for Singles / Doubles; L1/R1 work too.

## Not verified / not 1:1

- The front end is ours to design (PLAN.md). There is no original to match, so no 1:1 check.
- Not tried on a real phone or with touch. Tap targets are checked only by tests.
- Portraits sometimes show blank in `--shot` captures (textures not loaded in the first frames). Same as before this change.
- The mockup's "·" separators are " - " here too (the font has no "·").
- One pre-existing "·" in the online team-up run's rules line was left alone (team pages untouched).
