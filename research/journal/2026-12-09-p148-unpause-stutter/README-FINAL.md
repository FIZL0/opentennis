# P148: In-match stutter after unpausing (iPhone)

A player on iPhone (build 2.3.0, 2026-12-09) saw the match stutter after unpausing. The task was to find what pause and
unpause leave running and fix it, and to show a pause-to-unpause frame log. Bug report:
`context/bug-reports/20261209-042436/hst-log.txt`, lines 1371-1615.

## What the log shows

- The pause is not the cause. `match ticks` and `sim` sit at about 0.01 ms from ~212 s to ~297 s, so the match was
  stopped (paused, or a serve waiting). Frames were clean there: 1% low 56-57 fps from 214 s to 274 s.
- The bad pacing starts at 279 s while the match is still stopped, and continues after play resumes (~297-306 s).
- The same bad signature appears with no pause involved: at match start (45-85 s in this log), and mid-rally at
  113-140 s in `hst-log-previous.txt` (it cleared by itself after ~25 s). After the app was backgrounded and brought
  back (89-134 s), pacing was clean until 279 s.
- Memory +20 MB at 279 s is within the usual swings (1085 MB at 184 s).

## The signature

In clean windows the frame split is acquire ~10.5-10.9 ms, idle ~0.6 ms. In bad windows acquire falls to 5.7-7.8 ms
and idle rises to 1-4 ms; submit goes 2.4 to 3.5 ms, and prep and encode go up.
The prep/encode rise (0.2-0.5 to 0.9-1.8 ms, 0.47 to 0.9-1.2 ms) comes with the bad state wherever it shows (match
start too), not with the pause: the same work, so most likely slower clocks while the render thread sleeps in the
limiter instead of blocking in the acquire (not proven: no per-core data in the log).

The frame limiter's sleep (`limit_present`) is counted as idle. So in the bad stretches the software 60 fps limiter is
sleeping, while in the clean ones vsync alone paces the frames.

## Cause

On iOS the display link already holds the display at the 60 cap (log: `display link: 60–60 Hz`; at match start the
graphics line says `fps cap 60`), and wgpu presents in Fifo (vsync). On top of that, the software limiter kept a fixed
1/60 s beat.

The display's refresh is never exactly 60.000 Hz. When the vsync runs a hair faster than the limiter's beat, the
limiter's sleep slides later every frame, until a present misses its vsync. That costs one dropped frame of 33-41 ms
every few seconds, for as long as the two stay in step. It ends when the phase drifts out, or when the display is reset
(as after backgrounding). That explains why it comes and goes independently of the pause.

## Fix

`crates/hst-base/src/graphics.rs`, `present_at` (the schedule used by `limit_present`):

- Under vsync (Fifo, FifoRelaxed and AutoVsync present modes: iOS, Android, macOS, Windows; not Linux's Mailbox), a
  frame that arrives at most 1/8 of a frame early does not sleep, and the beat restarts from that frame.
- A display faster than the cap by more than that (120 Hz under a 60 cap) still waits the full frame.
- Mailbox and vsync-off keep the old fixed beat.
- `HST_PACE=fixed` restores the old fixed beat under vsync, for comparison.

Unit test `present_at_follows_vsync` (hst-base): with the new schedule, a 60.01 Hz display under a 60 cap never sleeps
in a minute. With the old beat, the sleep grows past 1 ms. A display running at 2x the cap still waits the beat.

Also `crates/hst/src/play/menu.rs`: `HST_PAUSE_FOR=<seconds>` (used with `HST_PAUSE`) presses Start once after that
long, so a pause-to-play frame log can be captured with one launch.

No sim or match-timing change. This is presentation pacing only; the fixed 60 Hz sim does not depend on it.

## Desktop frame logs

Linux, 4-bot match, `HST_FPS=1`, 60 cap, `HST_PRESENT=fifo`, pause from 40 s to 50 s:

| window | fps | sd (ms) | max (ms) | 1% low (fps) |
|---|---|---|---|---|
| play, 40-45 s (before pause) | 60 | 1.9-2.5 | 27-32 | 37-41 |
| paused, 45-50 s | - | 2.5 | - | 39 |
| play, 50-90 s (after unpause) | 59.2-60 | 2.2-3.8 | 29-38 | 29-40 |

After unpause matches before the pause within noise. prep/enc are the same (3.0-3.9 ms and 0.72-0.88 ms). Shorter runs
(pause 15-30 s, Mailbox and Fifo) showed the same. The machine had load average ~28 from other agents, so desktop frame
times are noisy in every window.

A desktop repro of the drift was tried with a 240 cap on this 240.084 Hz monitor under Fifo. The hidden, unfocused
Hyprland window was throttled by the compositor (the old-beat run sat at 60 fps), so it could not show the effect
either way. The unit test covers the schedule instead.

## Side observation (not investigated)

On desktop `--play` (bench-style launch), the match started with `fps cap 0` even with `frame_limit = 60` in
`settings.txt`. The 60 cap only took effect once the pause screen opened. The phone does not do this: its log says
`fps cap 60` at match start.

## Not verified / not 1:1

1. Not run on an iPhone (no device here). The fix's effect on the phone is inferred from the log's frame split. It
   needs a pause/play run on the phone with the HST_FPS log, to confirm acquire stays ~10.5 ms and idle ~0.6 ms
   throughout.
2. The drift was not reproduced on desktop (compositor throttling of the hidden window). It is covered only by the unit
   test.
3. Desktop timings are noisy from machine load.
