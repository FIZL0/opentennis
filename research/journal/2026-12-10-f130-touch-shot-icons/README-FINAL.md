# F130 Touchscreen shot button icons and match top-row icons

## What changed

- **Native pad** (`crates/hst-play/src/play/touch_pad.rs`, new submodule `crates/hst-play/src/play/touch_icons.rs`):
  - In a match, a face button whose bound action word is Topspin, Slice, Lob or Replay shows its shot art. The art is 192x192 RGBA PNGs embedded from `crates/hst/assets/touch/` (native only, `cfg(not(target_arch = "wasm32"))`).
  - The art is drawn at 115.6% of the button, offset -7.8%, so its neon rim (radius 83/96) lands on the button circle.
  - The plain border and wash go, the ✕○□△ symbol hides, and the word sits on a shelf 9% of the button width up from the bottom, at 0.2u.
  - Colours are the hit-FX colours baked into the PNGs: Topspin #7070FD, Slice #FE600F, Lob #13FD12, Replay #FF78E6.
- **Edit Touch Layout** previews all four shot arts (face buttons show their match words, with □ as Replay, kept by relabel while editing), whatever screen it opened over.
- **Top row in a match** (L1, R1, Select, Start) is icon-only frosted pills:
  - Start: "Pause", two rounded bars.
  - Select: "Camera", a camcorder.
  - L1 (Emote Cheer): golden smiling face with sparkles.
  - R1 (Emote Taunt): coral grumpy face with a sweat drop.
  - Drawn with tiny_skia from SVG path strings (a small absolute-path parser: M L H V Q C Z). The browser draws the same paths as inline SVG.
- **Menus and pause** keep the classic ✕ ○ □ △ symbols and text words. The top row keeps text there.
- **draw** takes one new SystemParam (`touch_icons::Icons`) for the new nodes, staying under Bevy's 16-param limit.
- **Browser** (`web/touch.js`): same rules in `hstTouchLabels`. `.art` class puts the PNG in a `::before` at inset -7.8%, and the word is absolutely placed 9% from the bottom. `.icon` class uses inline SVG in a backdrop-filter blur frosted pill. PNGs are in `web/touch/`, added to `SHELL` in `web/sw.js`, and preloaded.
- **Bug found on the way:** Bevy (taffy) resolves percentage padding against the parent's width (the window), not the button. The label shelf therefore uses px computed from the button width.

## Verified

- `tools/check.sh -p hst-play touch_` passes (25 tests). New tests in `touch_icons.rs` cover:
  - shot art only in a match;
  - symbols on menus, including pause;
  - the edit preview showing all four arts;
  - the art PNG rim at 83/96 with a clear corner, and the 115.6 / -7.8 geometry;
  - row icons drawing with ink and clear corners.
- `tools/webcheck.sh` passes.
- Native shots with `HST_TOUCH=1 HST_SIZE='852 393' HST_SAFE=59,0,59,21`, in `context/f130/` (git-ignored):
  - `context/f130/match2.png`: match with Topspin/Slice/Lob art and the Pause/Camera and Cheer/Taunt pills.
  - `context/f130/edit.png`: Edit Touch Layout with all four arts.
  - `context/f130/edit-end.png`: Settings menu with classic symbols.
- Browser: a headless chromium harness of `touch.js` at 844x390 showed the match look and the menu look.

## Not verified / not 1:1

- **Not 1:1 by design:** the original game has no touch controls. The art and icons are our own (PLAN: front-end and presentation are ours).
- Native pills are a light see-through fill, not a real frosted blur, because Bevy UI has no backdrop blur. The browser uses `backdrop-filter`.
- Not tried on a real phone or tablet (none in an unattended run). Checked only with desktop `HST_TOUCH=1` shots and a headless browser.
- L1 = Cheer and R1 = Taunt follow the task's naming. Which emote each shoulder plays is unchanged (left / right flick).
- The court in the native match shot renders as flat grey in the shot environment. Unrelated to this task.
