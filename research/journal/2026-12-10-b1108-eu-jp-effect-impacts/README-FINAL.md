# B1108: European and Japanese effect impact recordings

**Task**: B1108: record the European (SCES-54535) and Japanese (SCPS-15113) games so `impacts_s05` in crates/hst-sim/tests/effect.rs checks the impacts on both other releases. Follow-up from T159 (research/journal/2026-12-10-t159-other-release-disc-tests).

## Done

- Before: `impacts_s05` checked the European disc against the US recording only, and skipped the Japanese disc ("the recording is the US program's"). Log: context/b1108/before.log.
- `tools/record_effects.py` takes the release's addresses from `tools/rec.py` DISCS (frame clock, globals). The effect manager pointer is globals + 0x1000 on every release (US and JP checked against fixtures/ram/jp-match.bin: the same six impact models at +0x84, the impact object at +0xa0; EU worked live). The structures have the same layout on all three.
- Recordings: 6000 frames each, `tools/record_effects.py 8 6000 …` on PCSX2 copy 1 with `HST_PCSX2_BIN=/usr/bin/pcsx2-qt` (v2.9.179; the v2.9.52 copies refuse these states) and `HST_ISO` set to the disc.
  - European: from fixtures/m169/eu-bot-late.p2s, saved as fixtures/b1108/effects_eu.bin. 56 frames dropped (torn reads).
  - Japanese: from fixtures/m163a1a/jp-bot-match.p2s, saved as fixtures/b1108/effects_jp.bin.
  - Both are git-ignored.
- Bug found by the European recording: on frame 182 (vsync 71325, a slice impact) the morph weight differed while the clocks matched. The European program plays an effect's morph and alpha keys at 60/50 as many ticks a frame (80 to 96), the same rule as player motions (`Build::motion_rate`), while its clocks still count whole frames. The US plays the slice impact's morph 0.9 to 0 over 12 frames, the European over 10.
- Fix:
  - `Effect::for_build(build)` in crates/hst-sim/src/effect.rs retimes the morph and alpha channels and the clip. Lengths come from `Build::clip_length`.
  - `Impacts::for_build` in crates/hst-base/src/effects.rs.
  - play.rs `load_effects` applies it with the disc's build, so a European match's hit effects play at 50 Hz speed in the game too.
- Test changes in effect.rs:
  - A per-release recording table: US effects_s05.bin, Europe b1108/effects_eu.bin, Japan b1108/effects_jp.bin.
  - Effects are built with `.for_build(build)`.
  - A dropped frame is ticked through (one tick per vsync of the gap).
  - An impact is waited out, not checked, when its start sample was dropped, or was read so late that the next frame was dropped. European vsync 76745: the ball read one step past the impact's spot (ball pos = matrix translation + velocity) with 76746 missing.
  - Filters: 1 European and 1 Japanese start, plus 1 European with a dropped start frame.
- Japan needed no code change. Its slice impact has 7 morph entries (US: 1), and the test binds from the disc's own files.
- After (context/b1108/after.log): `impacts_s05` passes on all three. Impacts per kind (indexes 0 to 5, the test's order): US [8,3,6,3,0,2], Europe [17,5,11,7,0,2], Japan [35,4,1,3,0,2].
- `tools/check.sh -p hst-sim --test effect`: 5 passed. hst-base effects, hst-play build_rules and hst-sim lib effect also pass.
- Reproduced before the fix: yes (the failing European weight check on frame 182).

## Not verified / not 1:1

1. No impact of the drop kind (index 4) appears in any of the three recordings, so its timing is unchecked on every release.
2. Only the racket impacts are proven at 50 Hz. The other effects (sparks, trails, flight ribbon, landing and smash markers, bounce rings, pop-ups) are not retimed and not checked against a European recording: B1117.
3. `Build::clip_length`'s ×1.000001 nudge for a non-whole length is untested for effects. Every impact length was a whole number of frames at 96 ticks.
4. Torn start samples are skipped by the late-read rule, not cross-checked with a second recording (as B1103 did).
5. The in-game European match was not watched by eye. The hit effects are wired through the same `Effect` that the test proves.
