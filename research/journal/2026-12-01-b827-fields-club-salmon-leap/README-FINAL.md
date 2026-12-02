# B827 — Fields Club: how the salmon leaps

B820 put the fish on a 12 s leap timer, a guess. B827 checks the leap in Get a Grip (PPSSPP) on court 06 and sets
the timer and the path from what it shows.

## What was checked
- Get a Grip US ran in PPSSPP 1.20.4 (SDL build). Its config copy lives in `context/b827/` (git-ignored).
- Input came from our uinput vpad (`tools/vpad.py`), with `SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1`. Keyboard
  events sent to an unfocused window arrive as instant taps the game never registers. That looked like a freeze on
  the warning screen at first.
- PPSSPP's websocket debugger accepted the connection and never answered (same as B509). So a small wrapper started
  PPSSPP as its child, which gets past Yama ptrace_scope=1, and served PSP RAM reads and writes over a unix socket.
  The scratch scripts (memwrap, mem, rec, scan, watch) are in `context/b827/` and are not committed.
- The story save is at the very start, with one court unlocked. To reach court 06 ("Tennis Fields Club"), the
  instruction that loads the chosen court was patched to return 6, applied right after a save state loads. Then
  Exhibition singles (Normal, 1 set of 4 games) was played.
- The salmon's live object was found by scanning RAM for a position near route 2's first point. It has a position,
  a facing matrix, a state (1 waiting, 2 leaping, 0 briefly between matches) and a 30/s counter.

## What the salmon does
- It travels along its route. For the 60 frames of a leap (2.00 s at 30 fps, the csv lifetime), the root moves at
  an even speed in a straight line from route 2's first point to its second, about 0.146 m per frame.
- Then it snaps back to the first point and the state returns to waiting.
- During the leap the facing turns so the forward axis points along the route, pitched up slightly, no roll.
  At rest it is the plain standard direction (30).
- The Jump motion adds the arc on top of this movement.

## When and how often
- Nine leaps (six gaps between them) from three recordings: about 2 min, then 5 min of rallying, then 4 min more.
- Gaps between leaps, each inside one unbroken recording (no gap spans a break): 54.2 s (first, 2 leaps);
  59.4, 88.1 and 62.8 s (second, 4 leaps, so 88.1 s is a real gap, not a missed leap); 61.1 and 57.0 s (third,
  3 leaps). Most fall between 57 and 63 s.
- No leap happened in 90 s of idling without serving.
- In the watched run, screenshots at each leap's start showed the point had just ended ("Service Ace!" banner).
  So the leap is set off as a point ends, about once a minute.
- The 30/s counter resets on several play events, not only on leaps. Its value before a leap varied (346, 1669,
  777, 1595 frames), so it is not a fixed threshold. The exact rule (minimum time, chance per point, or other) was
  not worked out.
- The post-point cutaway camera faced the far end, and the fish was not in that screenshot.

## Change
- opentennis-mods commit b721785 (pushed), `tools/psp2gltf/export_getagrip_courts.py`:
  - `LEAP_EVERY` changed from 12 to 60 s.
  - `leap_now` now also keys the node's translation: LINEAR from the route's first point to its last over the
    Jump's 2 s, then held while hidden.
  - It sets the node's rotation to face along the route, built from the route direction with world up. The result
    matches the in-game leap facing to 3 decimals.
  - The comment and the "placed" info line were updated.
- Re-exported court 6 only (`export_getagrip_courts.py 6`). Only `gimmick.glb` and the informational gimmicks line
  in mod.json changed. The glb was checked: scale STEP at 0, 2 and 60 s; translation LINEAR at 0, 2 and 60 s, from
  route point 1 to point 2.
- mod.json `version` 3 → 4, by hand (published-mod rule). As in B820, installed copies only refresh once the pack
  is re-uploaded to the mod store. That was not done here.
- No game code change. HST's court-mod player already plays STEP, LINEAR and scale channels, and it loops each
  gimmick clip on its own length. Gimmick clips run on wall-clock time and never touch the sim RNG or match timing.

## Not verified / not 1:1
- HST has no point-end trigger for court gimmicks. So the leap is a fixed 60 s loop from scene start, not "as a
  point ends, about once a minute". Real leap times vary from about 54 to 88 s, so a fixed loop will drift from
  the game.
- The rule that picks which point end sets the leap off was not found (no code was read). The 60 s interval comes
  from only six gaps.
- The court was reached through a RAM patch on a story-start save, in Exhibition singles only. Doubles and story
  matches were not checked.
- No HST `--shot` of the new leap was taken, and no Get a Grip screenshot of the fish mid-leap was compared side by
  side with ours. The facing matches the game's matrix numerically, but it was not checked by eye.
- The pack was not re-uploaded to the mod store.
