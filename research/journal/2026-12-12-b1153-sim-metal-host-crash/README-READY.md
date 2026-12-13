# B1153: iOS Simulator Metal host crash

## Result

No pipeline or shader of ours triggers the crash. The trap is inside libdispatch in x86sim's Metal host
(`metalhostd`): "BUG IN CLIENT OF LIBDISPATCH: Voucher port corruption". The host fails to release a Mach voucher
port it got in an XPC message. The bug is in x86sim's Mach port and voucher emulation. It shows up when the app's
Metal shader cache is cold.

No change to the game avoids it, so no code changed. A bug report for x86sim is drafted below. Filing it is public,
so it waits for the person's OK. This task needs the human.

## Reproduce (before)

- Build at main 6d4bd298 with `tools/ios-sim.sh build` (19 min cold). Then install, load the ISO, and launch.
- Setup: x86sim 0.12.9, iOS 27.2 runtime (24B8117), device `hst` (iPhone 18 Pro preset), GPU AMD RX 9070 XT
  through radv.
- The first runs did not crash. They reached the title screen ("Tap to start"). The reason: the app's Metal cache
  from T167's runs (`Library/Caches/io.github.fizl0.hst/com.apple.metal*` in the app's data container) was warm.
- With that cache moved aside, every cold launch crashes about 5 s in. The signs:
  - Game log: "Connection to SimMetalHost … XPC service was lost: XPC_ERROR_CONNECTION_INTERRUPTED".
  - Device log `data/var/log/com.x86sim.metalhostd.log`: "guest exception 8 … insn d4200020" (brk #1).
  - Screenshot: black.
- Tally:
  - Cold or near-cold cache: 19 of 20 launches crashed. The one survivor ran with `HST_SYNC_PIPELINES=1` plus the
    MSL debug log, which slows every compile.
  - Warm T167 cache: 6 of 7 launches reached the title screen.
- The repro used a scratch Python script (not in git). It stops the device, moves the cache aside, launches, waits,
  copies the log, and takes a shot.
- Captures and logs are in `context/b1153/` (git-ignored). The moved-aside caches are kept there too and were never
  deleted.

## Finding the trap

- Every frame of the trapping thread's backtrace is in `/usr/lib/system/libdispatch.dylib`. I found the library with
  the runtime's `dyld_sim_shared_cache_arm64.map`. The trap is at libdispatch + 0x21e94.
- Disassembling the shared cache bytes at that address: the brk follows a load of the message "BUG IN CLIENT OF
  LIBDISPATCH: Voucher port corruption".
- The voucher's port name is in x0: 0x4ac7 in one crash, 0x5847 in another. x1 was 0x4000 every time.
- LLDB through `x86sim debug` did not work. Both LLDBs on this desktop miss libxml2.so.2.

## What was ruled out

Each of these was a cold-cache launch, and each still crashed.

- The last shader before the crash. It varies: once a light-probe `copy` compute shader, other times others. The
  same shaders compile fine in other runs.
- One pipeline at a time: `HST_SYNC_PIPELINES=1`. The game then compiles about one per frame, the P47 budget.
- No prewarm: `HST_PREWARM=0`. The menu alone queues about 30 pipelines.
- Spreading texture uploads. A trial build capped uploads at 256 KB a frame (Bevy's RenderAssetBytesPerFrame).
  Before the cap, the crash seemed tied to a frame that uploads about 240 menu images at once. With the cap it
  crashed just as often, after 12 images. The trial was reverted and not committed.
- The GPU: `x86sim gpu set cpu` (llvmpipe) crashed the same way. Set back to auto.
- Relaunching on the cache the crashed runs left: 5 crashes in a row. The cache does not fill up.
- Seeding T167's warm cache helps (6 of 7), but one seeded run still crashed. A crashed run's cache does not help
  either. So this is not a fix.

## Other finding

On the simulator, Bevy's StandardMaterial bind group layout asks for TEXTURE_BINDING_ARRAY, which the device lacks.
This is a wgpu validation error at about 1 s. `gpu_recover` asks to quit, iOS ignores it, and the title screen still
shows. Filed as follow-up B1154.

## Draft x86sim issue (not filed)

Title: metalhostd traps in libdispatch "Voucher port corruption" under a Metal app's cold-cache startup (iOS 27.2, 0.12.9)

Body:
- x86sim 0.12.9 (AppImage), iOS 27.2 runtime 24B8117, iPhone 18 Pro preset. Host: Arch Linux, radv (RX 9070 XT).
  The same happens with `gpu set cpu` (llvmpipe).
- App: an open-source Bevy 0.20 / wgpu 30 game (Metal backend), unsigned simulator build:
  https://github.com/FIZL0/opentennis (`tools/ios-sim.sh build`). The game needs a disc image to get past the start.
  For a repro, any Bevy 3D example built for aarch64-apple-ios-sim is the next thing to try (not tried yet).
- Steps: delete the app's `Library/Caches/<bundle id>/com.apple.metal*`, then launch. Within about 5 s metalhostd
  hits guest exception 8: brk at libdispatch+0x21e94. That is the "BUG IN CLIENT OF LIBDISPATCH: Voucher port
  corruption" crash (x0 = voucher port name, e.g. 0x4ac7; x1 = 0x4000; the whole stack is in libdispatch). The app
  aborts with "Connection to SimMetalHost (version=L10/R10, profile=10001) XPC service was lost:
  XPC_ERROR_CONNECTION_INTERRUPTED", and the device answers nothing until it is restarted.
- Rate: 19 of 20 cold-cache launches crashed. With a warm Metal cache, 6 of 7 launches are fine. Compiling one
  pipeline at a time, compiling fewer pipelines, or pacing texture uploads does not change it.
- At the time of the crash the app is creating about 30 render and compute pipelines and uploading a few hundred
  small textures.
- Not checked on 0.13.x (its notes do not mention this).

## Not verified / not 1:1

- No fix in the game. `tools/ios-sim.sh all` still shows a black screen on a fresh device, or after the app's caches
  are cleared.
- x86sim 0.13.2 is not tried. Upgrading the simulator engine changes it for every project on this desktop, so the
  person decides that.
- No minimal repro app was built. The draft points at our public repo instead.
- The exact Mach call that hands metalhostd the bad voucher was not found (no working LLDB here).

## Next

If the person OKs it, file the issue above on github.com/x86sim/x86sim (account FIZL0). Then either wait for a fix or
try 0.13.2. After that, rerun `tools/ios-sim.sh all` with the app's Metal cache cleared.
