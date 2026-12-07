# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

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

- [ ] **F102** (follow-up, normal) In-match pop-up words still drawn in our M PLUS lettering, not the game's own (found by F100's review): Game and Set, Match Point, Set Point, Tie break, the shot calls (Ace, Service Ace, On the Line, Counter), the serve speed digits and mph, the server tags, the result board's sets (result_gameset03), the mini score tags and the intro's Set digits (menu_art.rs stamped sheets result_game, result_set, result_verblue/verred, result_gameset03, inpane_mini0/1, inpane_tiebreak02, inpane_finish*, inpane_match, inpane_set, inpane_counter, inpane_speed00, inpane_start02). F100 retired only the sheets its line named. If the person wants all in-match lettering original, drop these stamps and restore their HD pictures to hst_hd (most were pruned to context/archive/hst-hd-1.0-unused; same paths in context/archive/hst_hd-1.0-store/textures), one store upload, bump hst_hd's version. Ask the person first: without the HD pack these show the disc's softer pictures. Check: --shot of each pop-up with hst_hd on and off. | files: crates/hst-play/src/play/menu_art.rs | after: F100 — you said, on DECIDE Should Hot Shots Tennis's remaining match pop-ups (Match Point, Ace, serve speed…) use the game's own lettering? [Yes, original (recommended) / No, keep our font]: do this instead: Person: yes, switch the in-match pop-ups to the game's own pictures (Game and Set, Match Point, Set Point, Tie break, Ace, Service Ace, On the Line, Counter, serve speed digits and mph, etc.). BUT keep our M PLUS text for: the pause menu text, the main menu and option text, player names, COM, and the 'Sets:' / 'Games:' labels. If any listed sheet (e.g. inpane_mini0/1, inpane_start02, result_gameset03, server tags) carries player names, COM or Sets:/Games: text, keep those parts stamped in our font and switch only the rest. — Person also: keep our M PLUS text for the 'A Team' and 'B Team' labels (likely result_verblue/verred) — don't switch those to the game's pictures. — Person (2026-12-07): yes, add an HD 'Set' picture to hst_hd. The pack never had result_set (not in context/archive/hst_hd-1.0-store or hst-hd-1.0-unused), so after the switch 'Set' would look softer than 'Game'. Make result_set's HD picture the same way the pack's others were made (4x, matching result_game's HD look), include it in the same store upload and version bump. Comparison page: https://claude.ai/artifact/823Fx5indfMA8RpaZtPEgJ — Person: also keep our M PLUS 'Score to win the match!' hint text (i_gameinfo_00, the GAMEINFO labels: Score to win this game / the set / the match / service break / or you lose the match). Don't switch it to the original. — Person changed their mind (2026-12-07): SWITCH the in-play 'Games:' / 'Sets:' score tags and their digits (inpane_mini0/1) to the original pictures too — drop those stamps and restore their HD pictures. Earlier 'keep Sets:/Games:' no longer holds. Still keep ours: pause menu, main menu/options, player names, COM, A Team/B Team, the 'Score to win…' hints. Note the HD mini pictures' white outline is semi-transparent (grey halo over the court); fix it in the HD picture if it shows in game.
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
