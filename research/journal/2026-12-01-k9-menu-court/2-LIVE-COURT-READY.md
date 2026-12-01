# K9 round 2: live 3D court behind the main menu (concept)

Asked on the round-1 page: redraw around a real random 3D court rendered live behind the Clubhouse tiles (camera
drift, stock and mod characters idling on the floor, a new random court every 30 s loaded in the background first),
with a photo fallback (Low preset, devices that can't hold 60, a new "3D menu background" setting), phone memory and
battery covered, and how the 30 s change works in 3D and photo modes (replacing B806's cross-fade).

Page (same link, version 2): https://claude.ai/artifact/22oNqv3L29Hzw17SzJCRPT

## Options

- **A, swap at a camera cut** (recommended): next random court loads hidden from 25 s, a ~0.3 s dip at 30 s swaps
  court, camera framing and characters; one court drawn at a time, two in memory for ~5 s. Photo mode: same random
  court, same moment, same dip (replaces the 8 s fade).
- **B, cross-fade two live courts**: both courts drawn into two full-screen targets and blended over 3 s; phones get
  A's cut. Photo mode: B806's 8 s fade, random order.
- **C, one court per visit**: random court loaded under the title/result screen, camera shot and characters change
  every 30 s, court only on the next visit. Photo mode: one photo per visit.

Shared: framings from the court lines (fit mods), 2–4 idlers inside the lines, Settings → Display → 3D menu
background, photo on Low and below / setting off / phone web browser / the menu's own frame test failing (same test
as the match auto-tune), court layer counted as ambient for the 30-redraw idle rule, camera and idlers stop after
2 min without input, Phone preset's 67 % scale.

## Facts found

- No menu draws 3D behind its UI; only the inspect previews render to images (`hst-base/src/inspect.rs`).
- The court loads only at match start on the main thread (`hst/src/main.rs` `load_court`, copied in
  `android_so.rs`); about 149 ms on iPhone (P50 journal). Browser court-load peak +23 MB, +14 MB kept (B647).
- Auto preset tuning only times matches (`graphics.rs` `auto_tune`); menus have no frame test yet.
- No idle loop exists for menu characters; previews hold one frame.

## Pictures

`context/k9/`: `club.png` (today's Clubhouse), `eye1/3/7.png` (courts 1, 3, 7 from
`HST_EYE=10,-1.8,8,-0.75,0.12,-0.65,0,1,0,0.6 … --stage N --play --pads -,-,-,- --no-hud`), `court3.png` (match
camera). Mock-ups lay the real tiles (cut out by rounded-rect masks) over those frames.

## Not verified / not 1:1

- The menu front-end is ours to design (PLAN.md), so nothing here has to match the original.
- Session estimates, memory figures for two courts and the battery effect are estimates from the cited journals,
  not measured for a menu court.
- The idlers in the mock-ups are a CPU match's players, not an idle loop.
