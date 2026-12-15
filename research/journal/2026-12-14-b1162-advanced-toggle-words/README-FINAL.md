# B1162 Advanced toggle words

User report 2026-12-14: the Settings → Graphics → Advanced on/off toggles are confusing. "Fewer Shadows: On" reads two ways, and its text "Off: Low casts as many as High" is cryptic.

## Reproduced (on main, before the fix)

- Before shot `context/b1162/before.png` (`HST_MENU=advanced tools/shot.sh`, 1280×720): rows read "Fewer Shadows: On", "Skip Off-Screen: On", "Court Life: On". This is the ambiguity the user reported.
- New tests in `crates/hst/src/play/main_menu/options.rs`, module `advanced_words_tests`, FAILED on main's code:
  - `advanced_switches_say_what_they_do`: the label was "Fewer Shadows", not "Low Shadows From".
  - `fewer_shadows_greys_out_off_low`: the about text did not say it works only at Low shadows. The grey-out check was not compilable on main, so it was left out of that before-run.

## Fix

- Fewer Shadows → label "Low Shadows From", values "Players & Court" (the cut on) / "Everything" (off).
- Skip Off-Screen → "Off-Screen Things", values "Skip" / "Draw".
- Court Life keeps its name, values "Show" / "Hide".
- Character Shading keeps On/Off: "Character Shading: On" only reads one way (shading is drawn). Its text now starts "On: soft shade in the creases… Off: no shade there."
- Every Advanced row's About text (and Mesh, Character Shading, Shadows, Advanced, Preset) rewritten: the first sentence is the effect on the picture, then what each value gives. Preset text now uses the real preset names (it said "Default", the list says "Medium") and the new row names and values.
- Low Shadows From greys out (label and value dimmed) whenever Shadows isn't Low, and its side note says "Changes nothing now: Shadows isn't Low." It can still be changed, since it is part of the preset.
- Settings file and command-line flags are unchanged. Only the on-screen words changed.

## After

- After shot `context/b1162/after.png`: "Low Shadows From: Players & Court" (greyed, Shadows = High), "Off-Screen Things: Skip", "Court Life: Show". All options tests pass (34).

## Retry (2026-12-14)

- The first attempt (parked as `wip/B1162`) failed the merge gate on `cargo clippy --all-targets -D warnings`: the test `advanced_switches_say_what_they_do` built a `Settings::default()` and then reassigned `graphics` (clippy::field_reassign_with_default).
- This retry carries the same change over and builds the value as `Settings { graphics: Graphics::HIGH, ..Default::default() }`.
- `cargo clippy -p hst --all-targets -- -D warnings` is now clean, and the 34 options tests pass.

## Not verified / not 1:1

- The side panel of the greyed Low Shadows From row was not shot. A `--shot` run takes the first frame, and `HST_KEYS` presses never ran before it. The note's wording is covered only by reading the code.
- The front-end is ours to design (PLAN.md), so there is no comparison with the original.
- Unrelated: `daily_doubles_tier_two_plays_both_picks` fails on main too. Filed as B1163.
