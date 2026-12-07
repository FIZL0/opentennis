# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F101** Build the option a person approves on concept K22's page: Player card names and stats: legible names (shared size, wrap before shrink), tight aligned digits, one lettering style on the pause scoreboard, stats panel and point pop-up | files: crates/hst-play/src/play/name_tags.rs, crates/hst-play/src/play/panel.rs, crates/hst-play/src/play/match_stats.rs, crates/hst-play/src/play/popups.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/1d3DAWX3uCJUB5fsBjwJbX (asked 2026-12-06 23:32)
- [ ] **B965** Between points, when the player close-up ends (skipped or played out), the fade back to the court starts on a stale picture: the previous dissolve's frame shows for a moment, then fades to the court. It should hold the close-up's own last frame and fade from that (K14/B963). Likely the dissolve picture still holds the earlier court image from the dissolve into the close-up (source camera), because the keep pass that copies each close-up frame into it did not run or did not land before the cut (check skip: Post→Serve may come before keep's first frame, or kept is set without a copy). Fix so the held picture is always the close-up's last drawn frame; with no copy yet, cut plainly. Check: --shot frames at the cut back to the court, both letting the close-up run out and skipping it, show no frame of the old court view. | files: crates/hst-play/src/play/cutaway_dissolve.rs, crates/hst-base/src/dissolve.rs, crates/hst-play/src/play/cutaway.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **F102** (follow-up, normal) In-match pop-up words still drawn in our M PLUS lettering, not the game's own (found by F100's review): Game and Set, Match Point, Set Point, Tie break, the shot calls (Ace, Service Ace, On the Line, Counter), the serve speed digits and mph, the server tags, the result board's sets (result_gameset03), the mini score tags and the intro's Set digits (menu_art.rs stamped sheets result_game, result_set, result_verblue/verred, result_gameset03, inpane_mini0/1, inpane_tiebreak02, inpane_finish*, inpane_match, inpane_set, inpane_counter, inpane_speed00, inpane_start02). F100 retired only the sheets its line named. If the person wants all in-match lettering original, drop these stamps and restore their HD pictures to hst_hd (most were pruned to context/archive/hst-hd-1.0-unused; same paths in context/archive/hst_hd-1.0-store/textures), one store upload, bump hst_hd's version. Ask the person first: without the HD pack these show the disc's softer pictures. Check: --shot of each pop-up with hst_hd on and off. | files: crates/hst-play/src/play/menu_art.rs | after: F100 BLOCKED: DECIDE: Should Hot Shots Tennis's remaining match pop-ups (Match Point, Ace, serve speed…) use the game's own lettering? [Yes, original (recommended) / No, keep our font] (asked 2026-12-06 23:54)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
