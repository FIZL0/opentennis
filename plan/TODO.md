# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B973** (follow-up, high) Android crash on Mali-G57 (Dimensity 6300, driver r38p1, Android 16): game dies right as the main menu appears, every launch. Log: wgpu-hal vulkan/descriptor.rs:208 unreachable!() on vk ERROR_FRAGMENTED_POOL from allocate_descriptor_sets (the driver breaks the spec promise). Fix in the vendored wgpu-hal: on ERROR_FRAGMENTED_POOL or ERROR_OUT_OF_POOL_MEMORY mark that pool full (available = 0, bucket.available_sets adjusted) and retry from another/new pool instead of panicking; keep the patch noted in the vendored-patches list. Check: unit or code-reading review that the retry loop can't spin forever (fresh pool failing too -> return OOM error), Android build still compiles. User report log: context/notes/uploads/20261207-093338-hst-log.txt | files: third_party/wgpu-hal/src/vulkan/descriptor.rs
- [ ] **F104** Mod test mode for modders: one launch flag (e.g. --mod-test, used with --mod DIR --play --court N) that adds, in a match: (1) a free camera bound to a key (fly with WASD/mouse or the right stick, toggle back to the match camera; say in the key bar whether play pauses), and (2) an in-match menu (one key) listing every face animation (the 9 morph channels / face.json faces, each held or played once) and every emote and reaction motion of the 1P character, played on demand, so a mod maker checks their faces and moves without playing points. Show both binds in the bottom key bar. Presentation only, like alt_cam: nothing in play reads it. Context: opentennis-mods' MAKE-A-MOD.md will give modders this command (hst ISO --mod DIR --play --court 4 --mod-test). Check: a test for the flag and binds; journal screenshots of a mod (opentennis-mods examples/starter) from the free camera and with the menu open playing a face and an emote. | files: crates/hst/src/main.rs, crates/hst-play/src/play/
- [ ] **B972** (follow-up, high) Ball outline vanishes in front of water (and maybe other see-through scenery): the outline disc is blended and writes no Z, and a court mod's water is sorted WATER_LAST (5 m nearer), so the water draws after it and covers it. Make the ball's outline (and shadow if hit too) draw after all blended court scenery: water, fences, nets, glass, on disc and mod courts. Check: --shot of a court with water behind the ball (user screenshot context/notes/uploads/20261207-092000-image.png), outline ring visible like over grass; sweep the mod courts for other blended pieces that cover it | files: crates/hst-base/src/court_mod.rs, crates/hst-play/src/play/ball_shadow.rs
- [ ] **B971** Remastered menu labels (pause 'Resume the Match', mph, etc.) show faint grey horizontal stripes in their white fill. Cause: menu_art Style::sample averages every 'bright' pixel per row into a gradient stop, and anti-aliased edge pixels of horizontal strokes (tops of letters, t crossbar, a/e middles) pass the bright threshold, darkening those rows. The disc glyphs are plain white over a dark outline. Fix: sample only interior fill pixels (all 4 neighbours bright) per row, skip rows with none so the gradient interpolates; a flat white label then comes out solid white. Check: a unit test that a white-on-dark-outline label's sampled rows are all ~white; A/B --shot of the pause menu vs before. | files: crates/hst-play/src/play/menu_art.rs | test: menu_art
- [ ] **B970** Stats screen header row (portraits, 1P/COM tag, names, big 'Stats' title) is too tall: shrink it so the stat rows get the space. The two portrait circles must sit at the same height and size on both sides (now Ashley's and Felipe's don't line up), and the striped background behind each player's tag must run all the way under the portrait circle instead of stopping short of it. Check: --shot of the stats screen at 16:9 and 4:3, side by side with the user's screenshot context/notes/uploads/20261207-091532-image.png | files: crates/hst-play/src/play/menu_art.rs
- [ ] **B969** Menu size Auto follows the window live: when the window is resized, the menus re-fit right away, smoothly, with no jump (user 2026-12-07). Today Auto on desktop is a step (main_menu.rs menu_scale_on: 1.0, or 0.8 above 1440 px tall), and the user reports it does not resize with the window. Make Auto a smooth function of window size (keep fit_scale's cap, and phones' touch rule as is), and make sure apply_menu_scale_on runs again on every window resize, not only at start or on a settings change. Check: a test that Auto's scale changes continuously across window heights (no step at 1440), and one that a resize event re-applies MENU_SCALE | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/**, crates/hst/src/play/widescreen.rs | test: menu_size
- [ ] **F103** HD pack covers every texture the game draws: the person wants no in-game picture left at the disc's soft resolution when hst_hd is on. Log what a full playthrough draws (HST_ASSET_LOG over menus, every court, singles/doubles, all pop-ups incl. F102's restored ones, result/pause screens), then research/assets_used.py TEXKEYS LOG --pack <hst_hd> to list textures drawn but missing from hst_hd. Make each missing HD picture the same way the pack's others were made (4x, same look), add them in ONE store upload, bump hst_hd's version. Textures our own M PLUS stamps replace (menus, names, Sets:/Games:, A/B Team) need no HD picture. Check: the asset log with hst_hd on shows no drawn texture without a pack file; journal the list. | files: research/assets_used.py | after: F102 — Person: our M PLUS 'Score to win…' hint text (i_gameinfo_00) stays ours, so it needs no HD picture. — Correction: the in-play 'Games:'/'Sets:' tags (inpane_mini0/1) now switch to the original pictures in F102, so they DO need HD pictures in the pack.
- [ ] **B967** (follow-up, high) Back from the post-point celebration shot to the court, one stale frame from an earlier dissolve flashes before the fade (seen by the user in a debug build): the cut back must dissolve straight from the celebration's last frame to the next point's set-up, never showing an older held picture. Likely the held image (Rig) still holds a previous point's frame when the cut back starts, or the composite quad shows before the copy pass has written this shot's frame. Check: a test or --shot sequence over two points in a row showing the frame shown at the cut back is the current shot's last frame, not the previous point's. | files: crates/hst-play/src/play/cutaway_dissolve.rs, crates/hst-base/src/dissolve.rs — User wants to approve before it lands: once the fix works, publish an Artifact page (labels above each picture) with BEFORE (main) and AFTER (fix) frame strips over the cut back from the celebration shot, same point, same frames, cropped to the screen; then end with tools/done.sh B967 '<msg>' --blocked 'CONFIRM: approve the before/after page <URL> to land the fix' so the fix waits on wip/B967 for the OK, not merged.
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
