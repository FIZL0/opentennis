# B1138 Silent runner windows

The user heard runner slots' `hst --play` runs (s4, HST_BG=1). `GlobalVolume::SILENT` from main.rs did not silence
our custom `Stream` source under Bevy 0.20: pactl showed the `PipeWire ALSA [hst]` stream at full level.

Fix: `audio::start` spawns no `AudioPlayer` with `--shot` or `HST_BG`; the GlobalVolume line is gone. Bevy still opens
the device, so an idle stream shows in pactl, but it carries nothing.

Check: `HST_BG=1 timeout 14 target/release/hst <iso> --play --pads -,-,-,-`, `parec --monitor-stream=<id>` for 4 s:
196608 samples, peak 0.

## Not verified / not 1:1

A plain run's sound was not re-measured (that path is unchanged; it would have played through the user's speakers).
