# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B865** Challenge: Next Match (after a win, from the result page or the end-of-match menu) should open the character pick (the roster the match list's Choose opens, contest_challenge) for the next match, not launch it straight away with the same picks. Try Again keeps launching at once; online team-ups unchanged. Check: update next.rs tests (challenge_end_menu_next_try_again_home, challenge_result_page_next_match_and_try_again) so Next Match lands on the roster with challenge.at = the next match. | files: crates/hst/src/play/main_menu/challenge_screen/next.rs, crates/hst/src/play/main_menu/contest.rs, crates/hst/src/play/main_menu/challenge_screen.rs
- [ ] **B864** Result screen: while the camera circles the winner after the match, meshes in the background pop in and out (user video context/notes/uploads/20261202-231530-Video_2026-12-02_23-14-56.mkv). Turn culling off while the result page's orbit runs: hold hst_base::cull::Off (it unculls every Cullable mesh and the match's hide-by-the-eye passes) for the ceremony/result page, drop it when the page closes; if anything still pops (crowd, court props), give those NoFrustumCulling too. Check: --shot frames along the orbit with cull on show no missing meshes; the remove-on-close leaves in-match culling as before | files: crates/hst-play/src/play/match_stats/ceremony.rs, crates/hst-play/src/play/match_stats.rs, crates/hst-base/src/cull.rs
- [ ] **B863** Ceremony row DOMINATION: its fill should read as rich gold, but it looks a dull yellow-green (user: 'looks like piss'). Its stops in banner_art.rs ROWS[0] run greenish (220,196,19 / 155,138,21 / 148,132,49). Rework to a warm metallic gold (bright highlight, amber mid, deep bronze low band, warmer outline), compare against the result_gameset05 picture and the Game, Set, Match! gold. Check: --shot of the ceremony row side by side with the old one. | files: crates/hst-play/src/play/match_stats/banner_art.rs
- [ ] **B862** Match end: a white flash shows for a moment when the match ends (user video 2026-12-02), on the way into the Game, Set, Match board / ceremony. Find what draws it (a fade, a cleared frame, a texture shown before it loads, a camera cut) and remove it so the cut is clean. Check: --shot frames across the match-end moment show no all-white or bright frame. | files: crates/hst-play/src/play/match_stats/**, crates/hst-play/src/play.rs
- [ ] **B861** Doubles: on a lob or death lob both teammates run for the ball instead of one (user 2026-12-02). The partner spec (j: 2026-10-19-p11n2-partner/SPEC.md) and its match_s05 check never looked at lobs or death lobs, so this is unverified. Record the original over PINE: lobs and death lobs hit at a doubles team, both four-CPU and human+CPU-partner, log both teammates' positions, movement state and contact countdown each frame. Compare with the app on the same setups; if the original has one teammate give way and ours doesn't, find why (give-way, no-find tail, the death lob's own path/surprise code bypassing the partner records) and port the fix spec-first. If the original also sends both, say so in the journal and change nothing. Check: a hst-play test that on a lob at a doubles team only the player the original picks goes for it. | files: crates/hst-play/src/play/doubles_ai.rs, crates/hst-play/src/play/surprise.rs, crates/hst-play/src/play.rs, crates/hst-play/tests/** | test: doubles_lob_one_chaser
- [ ] **B860** Alt camera: when the human fades out, their whole body must vanish; today the eyes stay visible from inside their head. Cause to find: the fade in hst-play alt_camera.rs only sets alpha on materials it collected under the figure when the fade began, so eye/face materials swapped later (blink, face changes) or drawn outside the figure keep full alpha. Fix: fade every material the human draws (re-check each tick, or by entity), so at full fade nothing of them shows. Check: a test in alt_camera.rs that fades the human, changes the face/eye material mid-fade, and asserts all of the human's materials carry the faded alpha; plus a --shot from behind the human at full fade showing no eyes. | files: crates/hst-play/src/play/alt_camera.rs | test: alt_camera
- [ ] **B859** Tournament draw is random (user 2026-12-02): the setup takes a LIST OF PEOPLE (one name per person, in singles and doubles alike), not team names. On start the game shuffles them: in doubles it pairs the people into random teams of two (an odd one out partners a computer player), then places every entrant (people's teams/players and computer fill-ins) into random bracket slots, so who plays whom is random. The teams then stay together for the whole cup (B855 keeps the partners seated together). Use the game's menu RNG, never the match sim RNG. Replaces typing 'ass & Maui' as one team line. Check: test that a 6-person doubles cup makes 3 teams of 2 from those 6 names, every name used once, and two seeds give different pairings/brackets. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs — User 2026-12-02 confirmed: in doubles, an odd person left over gets a computer partner.
- [ ] **B859a** Rework the tournament 'Who's playing?' screen to be much better (user 2026-12-02; screenshot context/notes/uploads/20261202-230610-image.png). Today it is a long grey list of numbered lines, mostly 'Computer Team'. New: a people list you add to and remove from (add a name with the on-screen keyboard, pick from recent names, remove with one button), a clear count ('6 players · 16-player cup · 10 computer'), cup size and singles/doubles beside it, and a Draw button that runs B859's random draw and shows the resulting teams and bracket with a re-draw option before starting. Front-end is ours to design; any aspect ratio, uniform scaling. Check: --shot of the empty list, a 6-name doubles list and the drawn result at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/osk.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs — User 2026-12-02: move the tournament's game options (singles/doubles, cup size, sets, games, court, umpire, markers, offbeat rules etc.) into a bottom bar like the normal roster select's (crates/hst/src/play/main_menu/roster/** bottom bar), reusing that bar, not a copy. Bug to fix with it: changing a setting moves the cursor to a different element. Changing a value must keep the cursor on that same setting, even when the change reshapes the screen (e.g. doubles adds/removes lines, cup size changes the count). Test: change each option and assert the selection stays on it.
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a BLOCKED: not reproduced: a per-frame capture after a quit about 3 s into a daily and a page walk show a normal hand; quitting mid-flyover not reached (intro ends under the loading cover); a standalone Bevy probe rules out a stale vertex slab. Unblocks with a user capture/screenshot of the sliver plus platform, renderer, settings and the steps (mode, when quit, which page) (asked 2026-12-02 11:29)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
