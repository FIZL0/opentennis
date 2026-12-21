# B1153: retest with x86sim's fix (2026-12-21)

Follows 2-ISSUE-FILED-PART.md.

## Result

- x86sim answered on x86sim/x86sim#765 and closed it with a fix (x86sim#768, darling-libkqueue#6).
- The fix does not cure our crash. The game still aborts and its screen is still black on both main builds tried.
- The trap is the same: brk at libdispatch+0x21e94, x1 = 0x4000.
- The result is posted on the issue as FIZL0. The task waits for the next reply there (`reply:x86sim/x86sim#765`).
- No game code changed.

## Runs

App: the simulator build of 2026-12-20. Both builds are x86sim's own CI builds from main.
Captures: `context/b1153/` (git-ignored).

| x86sim build | Result |
| --- | --- |
| 0.18.0-48-gef901978 (the merge of the fix) | 8 app aborts recorded; the trap is in the 3 host logs kept from crashed runs |
| 0.18.0-94-gcdabccc0 (newest main at the time) | 3 of 3 launches: trap and abort within 10 s |

- On cdabccc0 the device was new and the first launch had no Metal cache. The other two ran on the cache the crash
  left, with a restart before each.
- Both call stacks from the issue still appear: the one through Apple's Metal code (3 of 3 on cdabccc0) and the one
  that is all libdispatch (the 2026-12-21 run on ef901978).
- The fix's commit is the libkqueue pinned by ef901978 (checked through the submodule pins).

## Pitfall: a crash that looks like a hang

On these newer builds the game log and `com.x86sim.metalhostd.log` show nothing of the crash. They just stop. The first
runs were wrongly counted as "survived". Look here instead:

- `<device>/data/var/log/x86sim-exit/opentennis.<pid>.log`: the "Connection to SimMetalHost … was lost" line.
- `<cache>/a64prefix-<device>/private/var/tmp/x86sim-a64/metalhostd.<pid>.log`: the "guest exception 8" line. Only the
  current and the previous boot are kept.

The `all` check in `tools/ios-sim.sh` reads the game log only, so it would miss this crash after an x86sim update.

After a trap the device answers no launch (3 of 3 timed out). Restart it before each run.

## Not verified / not 1:1

- `tools/ios-sim.sh all` was not run again. The installed 0.13.3 has no fix, and the new builds fail.
- Why the voucher port still goes bad is not known.
- No minimal repro app was built.
- Not compared with Apple's simulator.

## Next

1. Read the reply on x86sim/x86sim#765, and test the build it names.
2. The lab for cdabccc0 is `~/.cache/b1153` (its `x18` script sets both folders). Replace the AppImage there. A cold
   run means a new device or the app's `com.apple.metal*` caches moved aside.
3. When a build survives, updating the shared x86sim is the person's decision (every project on this desktop uses it).
   Then run `tools/ios-sim.sh all` and finish B1153.
