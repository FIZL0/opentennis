# T164a1: test runs of hst are silent and small

The rest of T164a (B1138 already stopped test runs from queueing sound).

## What changed
- Test runs (`--shot` or `HST_BG`) open no audio output at all now. B1138 only skipped the sound stream, but
  Bevy's audio plugin still opened the device at start: `pw-dump` showed a "PipeWire ALSA [hst]" stream owned by
  an `HST_BG=1` run's pid. Our vendored bevy_audio got `AudioPlugin::no_output` (an output that is never opened or
  reopened); main.rs sets it for test runs. `hst_base::audio::silent_test_run` decides for both places.
- `HST_AUDIO=1` turns a test run's sound back on (stream and device), as for tools/pcsx2-hst.sh.
- Test windows open at 640x360 (logical) unless `HST_WINDOW` (physical, wins) or `HST_SIZE="W H"` (logical) asks.
  tools/shot.sh exports `HST_SIZE` (default 1280 720) to hst as well as to Hyprland, so shots keep their size.
  tools/bench.sh already passes `HST_WINDOW` (1280 800), so it keeps its size unchanged.

## Checked (release build, this desktop)
- `HST_BG=1 hst --play --pads -,-,-,-`: window 640x360, no PipeWire stream from its pid.
- Same with `HST_AUDIO=1`: stream from its pid present.
- `HST_SIZE="800 450" HST_BG=1`: window 800x450.
- `tools/shot.sh … --play --pads -,-,-,-`: PNG 2048x1152, as before.

## Not verified / not 1:1
- A plain (non-test) run still having sound: not launched, as it opens full screen on the user's desktop; the code
  path is unchanged for it (`silent_test_run` is false without `--shot`/`HST_BG`).
- PNG pixels vs an older build: only the size was compared (the old binary was rebuilt over); the render path is
  untouched.
- tools/bench.sh not run (no change to it).
