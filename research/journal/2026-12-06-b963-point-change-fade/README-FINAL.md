# B963: between points, nothing of the next point shows before the court fades in

What was reported:
- Between points, the dissolve back from the player close-up to the court started too late. The player saw the next point's icons and the players starting their set-up before the camera changed.

Reproduced: yes. Before-capture from main's code:
- Command: `HST_CLIP=1760 HST_WEATHER_SEED=1234 HST_SIZE='320 180' tools/shot.sh … --play --singles --court 1 --pads -,-,-,- --shot-at 0.5`. Point change at frames ~1725–1733.
- On the serve's first tick (frame 1728), the score panel's "COM" slot labels pop up at full strength, sliding in over the still fully opaque close-up. The rest of the panel is faded to nearly nothing.
- The court starts to fade in on that same tick, so the next point's set-up is seen from its first tick.
- Contact sheet: `context/b963/before_sheet.png` (frames 1725–1732). Zoom on the label: `context/b963/before_com_label_zoom.png`.

Cause 1: labels drawn whole while the panel fades.
- The panel hands every slot label ("1P".."4P" or "COM", named or not) to name_tags as a plate.
- The plate's alpha did not include the court's share of the dissolve, so the labels stayed at full strength while the panel faded.
- Fix: `crates/hst-play/src/play/panel.rs` passes the label alpha times the court share (one line).

Cause 2: the dissolve back started on the serve's very first tick.
- The original's captured frames (`context/k-blurfade/orig/point_in`) show its close-up standing perfectly still for frames 5–9 (pixel-identical).
- Its first dissolve frame (10) already shows the score panel 2 of its 5 slide-in steps in, and 4 steps at frame 12 (one step per frame). Crop: `context/b963/orig_panel_slide.png`.
- So the original's court starts to fade in on the serve's third tick. The first two serve ticks happen under the frozen close-up.
- Fix: `crates/hst-play/src/play/cutaway_dissolve.rs` gets `HOLD = 2`. Back to the court, the held last frame of the close-up stays whole for 2 ticks, then fades over the same 14 ticks as before. Into the close-up nothing changed (hold 0).

On "start the fade earlier":
- The brief's wording was read as the symptom (the next point showing too soon), not as a literal earlier dissolve start.
- Starting the court fade before the serve tick would show the post-point court, with the players still in their reactions at the old spots, and then teleport. The original does not do that: its court fades in already set up.
- So the fix covers the next point's first ticks, timed to the original.

After-capture, same command: `context/b963/after_sheet.png`.
- Frames 1725–1728: frozen close-up, nothing over it.
- From frame 1729 the court fades in, with the panel and its labels faded with it and still sliding, as in the original's frames 10–12.

Tests:
- New: `cutaway_dissolve::tests::back_to_court_holds_then_fades`.
- `tools/check.sh -p hst-play cutaway_dissolve` passes.
- Presentation only: no sim, RNG or timing code is touched. The replay tests are untouched by the diff.

Local build note:
- This machine's GCC 16 / glibc 2.44 fails building sdl3-sys from scratch (`posix_spawn_file_actions_addchdir` undeclared/undefined).
- The tests were run with `CFLAGS="-Dposix_spawn_file_actions_addchdir=posix_spawn_file_actions_addchdir_np"`. This is an environment workaround only, nothing committed.

## Not verified / not 1:1
- The hold length (2 ticks) comes from the original's panel slide position in one captured point change (`point_in`), read by eye from pixel offsets. It was not measured frame by frame with PINE, and no new PCSX2 capture was taken this session.
- The original freezes about 5 frames in all. Ours shows 4 identical frames: the post-point phase's last frame, the 2 held serve ticks, and the existing one-tick-late camera switch. The tick or so of freeze before the serve depends on the close-up already being still, which it is for the stock reactions seen.
- Only one point change was stepped through (singles, court 1, CPU vs CPU). Doubles, change of ends, game/set ends and the instant-replay path were not captured.
- Change of ends and the game/set end still hard-cut as before F63.
- A close-up shorter than the dissolve still cuts back plainly with no hold (unchanged from F63).
