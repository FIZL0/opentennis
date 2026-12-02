# B824 Online lobby entry is smooth (wire warm-up)

**Result: fixed.** Entering the Online lobby from the main menu no longer hitches. The lobby's slide-in and its 3D preview
stay at 60 fps. Other lobbies were already smooth. Two checks remain open (see "Not verified").

## Symptom
Going from the main menu into the Online lobby stuttered: the slide-in was choppy and the 3D preview lagged. The
other lobbies slid in smoothly. Check: the frame-time log over the entry stays at 60 fps, with no frame over about 20 ms.

## Investigation
- Measured with `HST_FPS=1`, with the slow-frame threshold temporarily lowered to 20 ms (not committed). Window
  2400x1350. Keys `3:Enter 6:KeyE 7:KeyE 8:ArrowRight 10:Enter` (title, then switch who's playing to Online, then
  Tournament, then enter). Runs used `--shot ... --shot-at N` so other slots' virtual pads cannot drive the game.
- Also a chrome trace (trace build, `--target-dir target/trace`) and temporary timing guards.
- Before the fix: intermittent 41–100 ms frames on the entry frame. The guards put 50–76 ms inside opening the lobby,
  where it builds the room to host.
- Not the cause: `Net::start` and the effect apply loop (about 0.1 ms). Per-frame lobby costs (preview bake, icons,
  sync, draw) at 2–6 ms.
- Root cause: the room's online "wire" was built synchronously on the main thread. A custom court picked by the
  random court roll (hence intermittent), and a custom character pick, each read the mod's files and hashed the whole
  pack (tens of MB) on first use per run. The same cost could recur on the character select when readying or
  re-sending picks.

## Fix
- New `crates/hst/src/play/main_menu/online/warm.rs`, with small hooks in `online.rs`. This is the "Wire warm-up"
  term in `GLOSSARY.md`.
- The wire for a custom character (per costume) or court is built once on a background thread. Until it is ready, the
  lobby sends its existing placeholder: the bare donor for a character, or the court with no looks yet. The existing
  re-send paths then send the real data once it is ready: `court_looks_out` for the court, and `mod_picks_out` and
  `rush_picks` for picks, which now also wait for the warm-up.
- Only this machine's own roster mods are gated. In tests and in the browser build (wasm, no spare threads) it builds
  where asked, as before. If a thread cannot be spawned, the caller builds on the frame as before.
- Unit test: `a_wire_is_built_once_and_then_ready`.

## Verification
- Four Online Tournament entries (`context/b824/fix/t1.log` to `t4.log`): no slow frame at entry in three. In t1 one
  23.2 ms frame came 0.21 s after entry. Five-second windows before entry ran at 60.0 fps. Frames over 33 ms in the
  first second are app startup, unrelated to the lobby.
- Two runs that also moved onto a favourite custom character (Alia) and readied it (`t5.log`, `t6.log`): no frame
  over 20 ms from 9 s to the end. The screenshot shows the lobby with the custom character's 3D preview and Ready.
- `tools/check.sh -p hst online`: 1027 tests passed.

## Not verified / not 1:1
- A real two-machine lobby. That a guest receives the real custom court looks or character wire after the placeholder
  relies on the existing re-send paths. Those paths already covered the browser's lazy reads, and existing unit tests
  cover only their synchronous form.
- The Online Quick Match entry was measured only before the fix, at 1280x720 (no slow frames then). It was not
  re-measured at 2400x1350 after the fix.
- The 3D preview's smoothness was judged from frame times and screenshots, not by watching the animation. The user's
  video setup (4K, its mods) was not reproduced exactly.
- One 23 ms frame remained in one of four runs, just after entry. Not traced.
- The browser build is unchanged and still hashes on the frame.
- A pick readied and started within the ~0.1 s the hash takes would go out as the donor: nothing holds the start for
  a pick still on its placeholder. The warm-up starts as the lobby opens, so in practice it finishes long before.
- The court hash holds its cache lock while it runs. A frame asking for another, already-hashed court during that
  time waits on the lock. Narrow; not seen in the runs.
- A mod changed on disk mid-run counts as warm already, so its new hash is worked out on the frame, as before B824.

## Review
The spec review found that computer players drawn onto a custom character went out as the donor, with nothing
sending them again. Fixed: only this machine's people get the placeholder (in `picks()`); computer players' picks
build as before. A failed thread spawn left the mod stuck as "running". Fixed: it now counts as done, so the caller
builds it on the frame.

## Files
- `crates/hst/src/play/main_menu/online/warm.rs` (new)
- `crates/hst/src/play/main_menu/online.rs` (hooks)
- `GLOSSARY.md` (term "Wire warm-up", already present)
- Captures and logs: `context/b824/` (git-ignored; `fix/t1.log` to `t6.log`, screenshots beside them)
