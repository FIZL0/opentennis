# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F79** Modded daily is its own daily, not the stock one with mods mixed in: its computer players are all mod store characters (none from the disc; stock fallback only when the catalog is empty or a mod can't be fetched), and its tiers (courts, conditions, order) come from a draw of their own seeded apart from the stock daily's, so Stock and Modded differ the same day. Leaderboards stay separate. Check: tests that the Modded lineup has only Char::Mod foes given a catalog, and that the Stock and Modded tiers for one date differ. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/store_foes.rs, crates/hst/src/play/main_menu/daily_challenge/pick.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge/tests_store.rs, crates/hst/src/play/main_menu/daily_challenge/tests_pick.rs — User 2026-12-04: the Modded daily's pool takes unverified store characters too (open upload PRs, not only main); still skip joke mods (source JOKE). Drop the verified filter in store_foes::catalog and fix tests_store's catalog test to match. BLOCKED: DECIDE: F79 landed only part of its work "Modded daily is its own daily, not the stock one with mods mixed in…" (what landed: Modded daily is its own daily: all mod store opponents and i; Modded daily page text: its opponents are all mod store play; Modded daily: a store character on m), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-04 18:48)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
- [ ] **B922** (follow-up, normal) Online lobby: guests get a status line when the host steps away from its own lobby it kept open (and when it's back), so a Ready that starts nothing is explained (B919 marks the host away; only the host's menu shows stepped-away notes) | files: crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/events.rs, crates/hst/src/play/main_menu/online/kept_tests.rs | after: B919
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
