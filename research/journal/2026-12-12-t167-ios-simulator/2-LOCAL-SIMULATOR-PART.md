# T167 iteration 2: the simulator runs on this desktop

## The redirect

The user said (2026-12-12) that the iOS Simulator should run on this desktop (omarchy-desktop, Linux), not on the
MacBook Air over `ssh mba`. README-READY.md describes the Mac version and is left as it was.

## What the box has

- No Xcode and no macOS VM. What is here: simbox (`~/.local/bin/simbox`, a wrapper with
  SIMBOX_HOME=`~/.local/share/simbox/home`, venv in `~/.local/share/simbox`) over x86sim v0.12.9
  (`~/.local/share/x86sim`). x86sim runs Apple's own ARM64 iOS 27.2 simulator runtime (build 24B8117) on x86-64 Linux,
  with graphics on the AMD GPU through Vulkan.
- All of it was set up earlier for iFizBox. Its notes are in `~/repos/iFizBox/docs/simulator.md` (*Setup*).
- `~/.local/share/hst-ios/iPhoneSimulator.sdk` is already there (copied from the Mac's Xcode before), so the build
  needs no Mac.

## The rework

`tools/ios-sim.sh` now drives simbox/x86sim instead of ssh and `xcrun simctl`. Its header comment (lines 1-22) is the
reference for the commands. Changes:

- Device `hst` (iPhone 18 Pro preset, 1206x2622 screenshots), created on first use; `HST_SIM_DEVICE` picks another.
  Boots with `X86SIM_MAX_LOAD=8x`, since x86sim refuses to boot above twice the CPU count otherwise.
- install: `simbox native install` of the unsigned simulator ipa. No signing.
- iso: a reflink copy (btrfs) of the ISO into the app's Documents.
- run: `x86sim launch` with the caller's `HST_*` variables. `HST_BG=1` unless `HST_AUDIO=1`. Unattended runs make no
  sound. The Mac lid (CoreAudio deadlock in README-READY) no longer matters.
- shot: `x86sim screenshot`. log: the tail of the game's `Documents/hst-log.txt`.
- Lock: the same desktop lock iFizBox's `tools/ui-sim.sh` uses (`$XDG_RUNTIME_DIR/ifizbox-sim-ui.lock`), owner
  `opentennis-<task>`. Stale after 30 minutes. Busy means exit 75.
- `stop` shuts the device down and releases the lock.
- The Mac is used only by `sdk`, once per machine.

## What was verified

- `build` (cross-compile for the simulator, warm: 4m52s).
- Device create, boot (cold about 40 s, warm about 16 s, about 4 GB RAM).
- Install of the unsigned ipa.
- ISO reflink into the app's Documents.
- Launch. The game log reaches the main menu setup: Bevy on "AMD Radeon RX 9070 XT (RADV GFX1201) (Vulkan, x86Sim)",
  8+ frames, 11-33 pipelines ready.
- `shot` works through `x86sim screenshot`, but the picture is black (see below).
- `all` ran end to end in 7.5 min and exits 1 when the log shows the Metal host crash. Three runs, the same result
  each time.

## The crash

While render pipelines compile, the simulator's Metal host process (`com.x86sim.metalhostd`) traps: guest exception 8,
a `brk` in Apple's own Metal code inside the runtime. The app aborts with "Connection to SimMetalHost … XPC service was
lost". The screenshot is all black. After the crash the device answers no commands until it restarts. `all`'s `run`
restarts it.

Not known yet: which pipeline or shader triggers it. The prewarm queues about 24 at once. Follow-up task B1153
(`agent-runner plan B1153`) tracks it.

## What was tried

- `HST_SYNC_PIPELINES=1` (one pipeline at a time). No change.
- Device restarts after each crash (the script does this in `run`). They recover the device, not the crash.

## Not verified / not 1:1

- The game's own screen on the simulator. Black, because of the Metal host crash (B1153).
- Audio on the simulator. Every run so far is `HST_BG=1`. `HST_AUDIO=1` has never been tried.
- Whether an unsigned ipa behaves as a signed one. x86sim installs it without signing; the real signing path is
  still only checked on the iPhone 15 Pro.
- GPU performance and frame rate: the sim runs through Vulkan on the desktop GPU, so its numbers mean nothing for the
  phone. Game controllers: not the sim's job. Signing: not the sim's job. Use the iPhone 15 Pro (`tools/ui-15.sh`) for
  those, and say why.

## Next

Once B1153 lands: `tools/ios-sim.sh all context/ios-sim.png`, then check that the shot shows the main menu.
