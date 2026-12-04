# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **M211** Match Rumble on by default: new settings start with controllers rumbling in a match; a saved Off stays Off. Check: fresh settings show Match Rumble On. | files: crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/rumble.rs
- [ ] **F79** Modded daily is its own daily, not the stock one with mods mixed in: its computer players are all mod store characters (none from the disc; stock fallback only when the catalog is empty or a mod can't be fetched), and its tiers (courts, conditions, order) come from a draw of their own seeded apart from the stock daily's, so Stock and Modded differ the same day. Leaderboards stay separate. Check: tests that the Modded lineup has only Char::Mod foes given a catalog, and that the Stock and Modded tiers for one date differ. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/store_foes.rs, crates/hst/src/play/main_menu/daily_challenge/pick.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge/tests_store.rs, crates/hst/src/play/main_menu/daily_challenge/tests_pick.rs — User 2026-12-04: the Modded daily's pool takes unverified store characters too (open upload PRs, not only main); still skip joke mods (source JOKE). Drop the verified filter in store_foes::catalog and fix tests_store's catalog test to match.
- [ ] **F78** Daily challenge page: show the day as a date with slashes in the player's local date order (e.g. 12/04/2026), not 2026-12-04, and add when it resets in the player's local time (the day rolls over at 00:00 UTC, so e.g. 'Resets 7:00 PM'). Check: --shot of the Daily page shows both, at a wide and a tall aspect. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst-base/src/net/daily.rs
- [ ] **B921** (follow-up, high) Button prompt icons always match the device in use. Online Mode/Swap team button (top bar of the online lobby and select) shows the wrong glyph, and shows keyboard keys while playing on a controller. Fix: the glyph style comes from the device that last pressed (pad -> pad glyphs, keyboard -> keys), the same rule everywhere a prompt is drawn; check the lobby's Mode/Swap team pill picks the right glyph number (lobby △ vs select □) and style. Sweep every frame::page_glyph / legend::Style caller for the same mismatch. Check: shots of the online lobby and select with a pad seated show pad glyphs, with keyboard show keys; a test in online/tests.rs for the glyph style per seated device. | files: crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst-play/src/play/legend.rs, crates/hst/src/play/main_menu/online/tests.rs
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
- [ ] **B919** (follow-up, normal) Online: a host who keeps its own lobby open (Keep open) and plays a local match: guests all readying still auto-start the countdown and the match without the host. Mark the host stepped away too (B916's stepped_away) so the auto start waits. | files: crates/hst/src/play/main_menu/online/kept.rs, crates/hst-base/src/net/thread.rs | after: B916
- [ ] **B920** (follow-up, normal) Online mod packs (after B912's direct-path rule): ask again when a relayed link turns direct after the 10 s wait (the waiter keeps the stand-in for the whole lobby now); stop a stream whose path falls back to the relay mid-send and send NoPack; when two seats share a mod, ask the other owner before refusing; status text: don't blame the waiter's own link when the relayed leg is owner-to-host, and don't say 'not on the mod store' for a store network error. Check: pack_path tests with iroh's local test relay. | files: crates/hst-base/src/net/thread/pack_path.rs, crates/hst-base/src/net/thread.rs, crates/hst/src/play/main_menu/online/mod_fetch.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
