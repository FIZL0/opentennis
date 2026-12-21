# B1153: x86sim's fix works on the lab build (2026-12-21)

Follows 3-UPSTREAM-FIX-RETEST-PART.md.

## Result

- x86sim answered on x86sim/x86sim#765. Darling's workqueue handed a mach event to a thread while the message was
  still in a shared receive buffer. The next message could replace it, so its voucher was released twice.
- The fix is x86sim/darling-xnu#22, x86sim/darling#29 and x86sim#806. x86sim#806 was merged 2026-12-21 as 3a5caf90.
- On main's CI build 0.18.0-123-g3a5caf90 (Darling 21ef62b5975d19f3), the game starts and reaches the main menu on
  cold caches. 0 of 10 cold launches trapped.
- The retest result is posted on the issue as FIZL0 (issuecomment-7913881010). The issue is closed.
- No game code changed: the bug was in x86sim.

## Setup

- Lab: `~/.cache/b1153`, with x86sim build 0.18.0-123-g3a5caf90 in place of the old AppImage.
- Host: RX 9070 XT.
- Device: iPhone 18 Pro, iOS 27.2. Two phones, `b1153n` and `b1153m`, ran in parallel.
- Disc image in place.
- Before each launch, the app's `com.apple.metal*` caches were moved aside (a cold run).

## Before and after

| Build | Cold launches | Result |
| --- | --- | --- |
| 0.18.0-94-gcdabccc0 (control, same script, same day) | 2 of 2 | Failed: trap at pc 0x1e6745e94 and app abort within 11 s, black screenshot |
| 0.18.0-123-g3a5caf90 (fix) | 0 of 10 trapped | Each launch watched 15 to 20 s. Title screen seen in the 20 s shots; tapped through to the main menu on the last launch only |

The control is the check failing before the fix. The same script and the same day gave the crash on the old build.

- After the fix, the main menu is in `context/b1153/menu806-b1153n.png` and `context/b1153/menu806-b1153m.png`.
  Only the `b1153n` shot was looked at.

## `tools/ios-sim.sh all` against the lab

Run with:

```
SIMBOX_HOME=~/.cache/b1153/simbox-home X86SIM_DATA=~/.cache/b1153/data X86SIM_CACHE=~/.cache/b1153/cache \
  HST_SIM_DEVICE=b1153n tools/ios-sim.sh all
```

- Exit 0, 161 s, no trap.
- Title screen at 60 fps: `context/b1153/all806.png`, log `context/b1153/all806.log`.

## Pitfall: a black shot is not a crash

On a cold cache under load, the game needs about 12 to 17 s to its first picture. Four of the six 15 s shots were fully
black (one brightness of 0), though the game was fine. The two runs still open showed the title screen seconds later.
Wait 20 s or more before judging a shot.

## Not verified / not 1:1

- The shared simulator install still has the bug. simbox pins 0.12.9, and the shared x86sim data folder points at
  0.13.3. So plain `tools/ios-sim.sh all` still fails there. It was not updated, because other projects (iFizBox) use
  it and that is the person's decision.
- No release has the fix yet. The newest is 0.18.0.
- No match was played on the simulator.
- iFizBox's tools were not tried on the new build.
- Not compared with Apple's simulator.

## Next

1. The person chooses: update the shared simulator, or give opentennis its own copy. The lab is a working copy, about
   43 GB, and it stays until then.
2. Run `tools/ios-sim.sh all` there with a cold cache. Tap through to the main menu.
3. Tick B1153. Drop the "Known problem" bullet in `plan/GUIDE.md`'s iOS Simulator section.
4. T167 waits on this.
