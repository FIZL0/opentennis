# T172: B1093 Android stutter check, run on the emulator and host

Not done. The Android check of B1093 ("On a real Android phone, play a match through: no stutter in play") was
skipped in T171. This run used every reachable device. Loads pass. Smoothness has no verdict, because the emulator
runs on a loaded desktop and a real phone is needed. The check is left for a person.

## Devices tried
- No Android device on USB, over wireless adb (mDNS), or on the other Linux machine (no adb there).
- A personal Android phone on the private network is offline. It was last seen 24 days before 2026-12-26 and did
  not answer on 2026-12-27. T171 also found no Android phone listed.
- A laptop and a handheld on the network did not answer. Neither is Android.
- The iPhone passed in T171 and was not repeated.
- Android emulator hst34 (x86_64, Android 14, 1080x2400, 60 Hz), in its own read-only instance. This time it ran
  with `-gpu host` (RX 9070 XT through Vulkan) instead of T171's software renderer. The menu held a steady 60 fps,
  and matches ran at 36-60 fps, against 9-14 fps in T171. It was started with `systemd-run --user` and was not killed. The APK was built from
  main at fc3aee6e (`HST_ABIS=x86_64 tools/apk.sh`). Graphics settings were auto-picked: Low, 67% scale, 60 fps cap.

## Runs
Doubles, one set of 4 games: 1P on touch, 3 COM at level 5. Input was sent with `adb shell input` (topspin, lob,
slice, both emote buttons). Each run went to the result screen. Screenshots show lobs, the yellow smash marker,
shot effects, change-sides and cut-aways. The log shows instant replays.

"Play" below means the time from the end of the loading screen to the winners' ceremony.

| Run | Match | Play (s) | Slow frames (>33 ms) | Over 50 ms | Other |
|---|---|---|---|---|---|
| run1 | 1 | 114-729 | 340 | 154 | host load not recorded |
| run1 | 2 (rematch) | 743-1110 | 123 | 80 | most in first 70 s, about 13 after 840 s; host load not recorded |
| run2 | 1 | 88-423 | 2523 | 328 | mean 35.7 fps; host load average 35-49 on 16 threads (other runner slots building) |
| run3 | 1 | 77-508 | 1148 | 87 | worst 215 ms; mean 42.9 fps; host load average 8-34; emulator given CPU priority (own cgroup slice, CPUWeight 10000) |

## Results
- Loads: pass. There were no "mid-match load" lines in any of the four matches. The image count stayed flat during
  play. It dropped by 4 just after the loading screen and then did not change until the ceremony. No render stall
  during play came with a new image, mesh or pipeline. So the cause B1093 fixed (things loading on first use) does
  not happen on the Android build.
- Smoothness: no verdict. Every run had slow frames. In 20 s windows, fps falls as host CPU pressure
  (`/proc/pressure/cpu` avg10) rises: correlation -0.90 in run2 and -0.70 in run3, and all frame phases grow
  together. That fits contention on the desktop, but it is only a correlation. Run3 still ran at 42-53 fps in its
  quieter part at low pressure, so emulator overhead or the game itself is not ruled out. The emulator also uses
  a desktop CPU and GPU, so it cannot stand in for a phone.
- "First smash" was not singled out. The log does not name shot types, so no smash is tied to a frame.

## Left for a person
Play one match on a real Android phone with release 2.5.2 or newer, and say whether it hitches. B1093 and B1093a1
are in 2.5.2. B1183 (the controller hint chip fix) is only on main. Why a person: the check needs a real phone in
hand, and none answers from here.

## Captures
`context/t172/run1` to `run3` (git-ignored): logs, host load and screenshots. Not in this journal.

## Not verified / not 1:1
- Real Android phone: not run. No phone was reachable.
- Run1 has no host-load record, so its slow frames are not explained.
- Smashes were not logged by shot type.
- The emulator ran main as x86_64, not the arm64 release.
- Touches were synthetic (`adb shell input`), not a finger.
- Nothing was compared with the original game. This is a performance check, and performance does not need to match
  the original.
