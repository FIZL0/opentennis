# B1153: issue filed upstream (2026-12-20)

Follows README-READY.md in this folder. That file has the first repro, the ruled-out causes and the draft.
This file covers what happened after the person approved filing.

## Result

- The bug report is filed as FIZL0: https://github.com/x86sim/x86sim/issues/765
- No change to the game. The fix is upstream in x86sim.
- The task stays blocked, with the runner's check `reply:x86sim/x86sim#765`. That check needs no person.
- T167 also waits on this task.

## Before filing

- The draft in README-READY.md was for x86sim 0.12.9. The latest release is now 0.18.0, so the issue was
  updated first to name both versions.
- Searched upstream. No existing issue matched. #375 looked similar: a libdispatch crash in chronod on a
  freed Mach message buffer. Its fix, #575, shipped in 0.15.1. 0.18.0 still crashes, so it is not this bug.

## Reproduced again (before filing)

No game code changed for this. Build: the app build of 2026-12-14. Before the first launch, the app's Metal
cache was moved aside. Later launches ran on the near-cold cache that the crashed run left.

- 0.13.3 (the version installed on this desktop): 4 of 4 launches crashed. A host log was captured for 3.
  The first launch was slow to boot, and its host log lacks the exception. Those 3 logged the same
  "guest exception 8" at the same instruction (brk), in libdispatch. Screenshots black.
- 0.18.0: 3 of 3 crashed, same instruction, black screenshots. A 4th start did not reach the home screen
  within 300 s, so it does not count as a launch.
- Same app build, same ISO and same recorded pipeline list on both versions.

The current build (main at 89c06fd4, 2026-12-20) on 0.13.3: 1 of 1 crashed 4 s after launch, same instruction, near-cold cache.

## What is new

- Two call stacks lead to the trap, and both show up on both versions.
  - One is all libdispatch.
  - The other goes through Apple's simulator Metal code (MetalSerializer, then MTLSimImplementation), then
    libxpc, then libdispatch. Likely, not proven: the bad voucher came with an XPC message to that code.
- The full offsets are in the issue.
- The Mach call that hands over the bad voucher is still not found.

## Testing another x86sim version next to the installed one

The shared install was not changed. The 0.18.0 test used a scratch copy of the AppImage.

- The AppImage reads two variables: X86SIM_DATA (data folder) and X86SIM_CACHE (cache folder).
- Copy (reflink) the iOS runtime, applesim and devicemodels folders into the new data folder.
- Then run `device create`, `aot update`, `start`, `install`, `launch`.
- Pitfalls:
  - Running a newer AppImage without those two variables re-points the shared install to that version.
  - Keep the data and cache folder paths short. With a long path, the socket paths get cut off. The
    `aot update` workers then collide and fail with "Failed to bind socket: Address already in use".
- The scratch 0.18.0 copy is deleted at the end of the session.
- Captures, logs and the issue text are in `context/b1153/` (git-ignored).

## Not verified / not 1:1

- `tools/ios-sim.sh all` still shows a black screen. No fix in the game.
- No minimal repro app was built. No plain Bevy example was tried.
- Not compared with Apple's simulator.
- The game-side levers were only tried on 0.12.9, not repeated on 0.13.3 or 0.18.0: one pipeline at a
  time, fewer pipelines, paced texture uploads, the CPU renderer.

## Next

1. Read the reply on x86sim/x86sim#765.
2. If they ask for logs or a test build, give them. Logs are in `context/b1153/`.
3. If a release has the fix, test it in a separate data folder as above, with a cold Metal cache, over
   several launches.
4. Updating the shared x86sim changes every project on this desktop. That is the person's decision.
5. Then run `tools/ios-sim.sh all` and finish B1153.
