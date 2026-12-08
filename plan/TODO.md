# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1013** (follow-up, high) iPhone start screen: the splash background photo covers only the left half and its lower part is smeared into vertical streaks (screenshot context/notes/uploads/20261208-144351-IMG_2864.PNG, iPhone 15 Pro, build f764a23). Likely B999's soft backdrop (lighter pictures) on iOS/Metal: wrong texture size, row pitch or UV. Should fill the screen like on desktop. Check: reproduce in a test or --shot at 2622x1206, then fix; journal the cause. | files: crates/hst/src/play/main_menu/splash.rs, crates/hst/src/play/main_menu/soft_backdrop.rs, crates/hst/src/play/main_menu/render.rs
- [ ] **B1014** (follow-up, high) Instant replay cameras still look wrong after B996 (user on iPhone, build f764a23, 2026-12-08), the static camera shot specifically. Record the original's replays in PCSX2 over many points (different courts, both ends, serve and rally winners, net and baseline finishes) so every replay camera angle it uses shows up several times; screenshot each original angle beside ours at the same moment into context/. Fix the static shot first, then every other shot (serve, tracking, stroke close-up, bounce/closing, post-point cut-away) whose eye, aim or framing differs by eye. Journal the pairs list per angle. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_pace.rs
- [ ] **F109** On a touch device (touch_pad::on), Settings gets its own Touch Controls page as a top tab, holding Touch Layout, Fixed Stick, Edit Touch Layout and Vibration (moved out of Gameplay); hidden where the pad isn't on. User 2026-12-08. Check: options tests list the page's rows on touch and no page without; agent-runner shot of Settings at phone width. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu.rs | ui: yes
- [ ] **B1012** Edit Touch Layout (pause > Settings) won't let the stick or button cluster go past the safe area; it should: let them move up to the screen's edge (keep them fully on screen), safe area only sets the default spot. User on iPhone 15 Pro 2026-12-08. Check: touch_pad clamp test lets a cluster sit inside the inset at phone aspect with insets, never off screen. | files: crates/hst-play/src/play/touch_pad.rs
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
