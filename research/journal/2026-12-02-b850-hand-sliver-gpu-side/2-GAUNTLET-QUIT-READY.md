# B850 (2) Gauntlet pause-quit repro attempts: not reproduced

The user sent a capture (4K 60 fps video, 2026-12-03) that shows the sliver on a different path than README-READY.md
tried: a Gauntlet match quit early, then the Gauntlet "Run over" page. Four offline runs on this machine did not
show it. Nothing changed in code.

Status: blocked until the sliver can be reproduced. Needs the user's answers below.

## The user's capture (2026-12-03, 4K 60 fps video)

- Gauntlet (Just me), P1 Sonia (a mod character from a sister game, left-handed) vs Alex, on the mod court Wonderland
  C.C. Sp. Court, with the mod umpire Xavier. About 2 min in, 0-1 games, P1 had won 2 points and had sweet-spot hits.
- Pause > Quit > Quit without Saving > the Gauntlet "Run over" page.
- In the match's pause menu the hand is normal (white glove).
- On the "Run over" page, from its first frame, the hand beside "Try again" is not a sliver. The whole hand is
  magenta/pink, lit and shaded like the glove (grey highlights show through), and its parts are displaced: palm, wrist
  and thumb blocks sit apart and the fingers look broken, while the fingertip still points at the button. It stays
  like that for all ~1.5 s visible. The clip's first second has no wag yet.
- Reading: this looks like the hand's own meshes drawn with another object's per-draw data (another material and
  other joint matrices). It does not look like a broken mesh or a missing material. Bevy's default mesh fragment
  shader outputs flat unlit magenta, and the user's hand is lit, so that is not it.

## Runs (all offline under `unshare --net`, scripted keys, per-frame screenshots in `context/b850/run2..run4/`; renderer on, Vulkan desktop)

1. run2, fresh data, no mods: Gauntlet singles Lv 5, Ashley vs Jun, pause-quit-without-saving about 40 s in with no
   points played. The result page hand is normal from its first frame (frame 124 after the confirm) through 300 frames.
2. run2 again via Try again: Ashley vs Cody, rallies played (CPU 21 % sweet-spot hits, impact effects on screen), quit
   at 4 min, 0-2 games. Hand normal.
3. run3 with the user's own mods folder, picks and saves: first a doubles match with mod characters, quit, then the
   Gauntlet page: hand normal. Then Gauntlet with Sonia vs Jun (stock court), about 80 s with rallies, quit without
   saving: hand normal on the Run over page.
4. run4: `--play --singles --pads -,-,-,-` with Sonia in slot 0, the Wonderland court mod and the Xavier umpire mod
   (the user's court and umpire, but not the user's path), 90 s of CPU rallies, quit without saving, then the Gauntlet
   page frame by frame: hand normal. A `--play` quit returns to the title, so this never reached the Gauntlet "Run
   over" page straight from the quit. The full combination (Gauntlet, Sonia vs Alex, Wonderland, quit into Run over)
   was not run: the Gauntlet picks each rung's opponent and court itself.

## Code read this session (no change)

- The menu is a mode of its own. A quit tears the match down, and the menu builds a new hand, camera and image at its
  start, so nothing of the match's main world reaches the hand.
- Our Bevy patch P36 (retained bins upload their instance buffers only when marked dirty): every write to those
  buffers goes through insert, remove, new-bin or drop-bin paths that set dirty. No missed path found.

## Not verified / not 1:1

- Not reproduced on this machine in four runs, including the user's court, umpire and P1 character.
- Untested: opponent Alex at the Hero rung, the user's 4K fullscreen window, a longer session with several matches
  before it, and whatever else the user's session had played before.
- The renderer's per-draw data (mesh input slots, bindless material slots, skin offsets) was not dumped. There is no
  frame showing the fault to compare against.
- No 1:1 question: the menu is ours to design.

## What unblocks

- Still worth a try here: the Gauntlet path until a rung lands on Wonderland or Alex, then quit into Run over.
- The user: does it happen every time on that path, or only sometimes? What was played earlier in that session?
- Right after it shows, save the game log (`hst-log.txt`) before restarting the game.
- With a reliable repro: capture per frame from the quit and dump the hand's render data.
