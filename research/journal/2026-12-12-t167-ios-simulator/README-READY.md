# T167 Agents test iOS work on the iOS Simulator

Goal: agents test iOS work on the iOS Simulator (MacBook Air, `ssh mba`) instead of the user's iPhone 15 Pro. Rule in
AGENT.md *Never*; how-to in `plan/GUIDE.md` *iOS Simulator*. Check: the how-to works end to end with the Mac online.

## Done

- AGENT.md *Never* rule; `plan/GUIDE.md` *iOS Simulator* section.
- `tools/ios-sim.sh` (sdk / build / install / iso / run / shot / log / stop / all).
- `tools/ios-build.sh` and `tools/ios-ipa.sh` take `HST_IOS_SIM=1`: target `aarch64-apple-ios-sim`, SDK
  `iPhoneSimulator.sdk` copied from the Mac's Xcode 26.3 (231 MB, at `~/.local/share/hst-ios`).
- The sim build is made without the `ship` feature: `ship`'s dev_env strips the `HST_*` variables, and the sim run
  needs `HST_BG=1`.
- `HST_BG=1` is the default on the sim: the first launch aborted in CoreAudio (`AURemoteIO::Start`, "RPC timeout.
  Apparently deadlocked") because the Mac's lid was shut and it had no sound device. `HST_BG=1` opens no audio output;
  `HST_AUDIO=1` turns it back on.
- On iOS the game's stderr goes to `Documents/hst-log.txt` (`log_to_documents`), so `log` reads that, not simctl's
  stdout capture.

## Verified on the Mac

- SDK copy; cross-build (16–20 min cold, 43 MB ipa); ad-hoc sign and install on "iPhone 17 Pro" (iOS 26.3 sim).
- ISO: 1.4 GB, rsync'd once, then an APFS clone into the app's Documents.
- Launch: the app reached Bevy's renderer start ("Apple iOS simulator GPU", Metal) before the audio abort.
- `shot` works (a home-screen screenshot, 1206x2622 PNG).

## Not verified

- The game actually running, and a screenshot of its own screen, with the `HST_BG` / non-ship build. Reason: the
  MacBook Air sits lid shut on battery. It only dark-wakes for at most ~180 s on network traffic (pmset: "DarkWake from
  Deep Idle … Using BATT", SleepService cap 180 s) and sleeps again within ~40 s mid-run, even with
  `caffeinate -dimsu` (the script runs it on every call) and with the whole run in one ssh session. It needs the Mac
  awake: lid open, or on power with sleep off.
- The sim doesn't stand in for GPU performance, real signing, or game controllers. The rule says use the phone for those.

## Next

Once the Mac is awake: `tools/ios-sim.sh all context/ios-sim.png`, check the shot shows the game's menu, then tick.
