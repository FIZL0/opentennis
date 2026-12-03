# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B864** Result screen: while the camera circles the winner after the match, meshes in the background pop in and out (user video context/notes/uploads/20261202-231530-Video_2026-12-02_23-14-56.mkv). Turn culling off while the result page's orbit runs: hold hst_base::cull::Off (it unculls every Cullable mesh and the match's hide-by-the-eye passes) for the ceremony/result page, drop it when the page closes; if anything still pops (crowd, court props), give those NoFrustumCulling too. Check: --shot frames along the orbit with cull on show no missing meshes; the remove-on-close leaves in-match culling as before | files: crates/hst-play/src/play/match_stats/ceremony.rs, crates/hst-play/src/play/match_stats.rs, crates/hst-base/src/cull.rs
- [ ] **B862** Match end: a white flash shows for a moment when the match ends (user video 2026-12-02), on the way into the Game, Set, Match board / ceremony. Find what draws it (a fade, a cleared frame, a texture shown before it loads, a camera cut) and remove it so the cut is clean. Check: --shot frames across the match-end moment show no all-white or bright frame. | files: crates/hst-play/src/play/match_stats/**, crates/hst-play/src/play.rs
- [ ] **B861a** Doubles lobs: record the original with a human and a CPU partner (slot 3 or 4, a vpad human lobbing) and more death lobs, plus a full tie of the two shot records if one turns up. Scan with research/b861_lob_scan.py. Check: one teammate goes each time, both only on a tie. B861 found this from the existing recordings only (journal 2026-12-02-b861-doubles-lob). | files: research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_rec.py, research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_scan.py — Scripts moved to research/journal/2026-12-02-b861-doubles-lob/scripts/.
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
- [ ] **B866** (follow-up, normal) Online doubles host with the people list (B859a review): Entry::set_people rebuilds every doubles entrant with Entrant::person, so remove/rename/toggle on an online host can drop a friend's peer; and Line::Name(k) is now a person index while cup_guest_line/guest_line take entrant indices (wrong line hides its x in doubles). Keep peers through set_people and map person->entrant for guest checks. Check: a tour_setup test with an online friend on a doubles line surviving a removal above it. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs | after: B859b | test: tour
- [ ] **B867** (follow-up, normal) Online doubles cup: pair people into teams at random on Draw too (B859b pairs offline cups only; set_people drops online peers, so pairing must keep each person's machine) | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tests/tour_teams.rs | after: B859b
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
