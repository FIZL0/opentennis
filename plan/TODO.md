# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1013** (follow-up, high) iPhone start screen: the splash background photo covers only the left half and its lower part is smeared into vertical streaks (screenshot context/notes/uploads/20261208-144351-IMG_2864.PNG, iPhone 15 Pro, build f764a23). Likely B999's soft backdrop (lighter pictures) on iOS/Metal: wrong texture size, row pitch or UV. Should fill the screen like on desktop. Check: reproduce in a test or --shot at 2622x1206, then fix; journal the cause. | files: crates/hst/src/play/main_menu/splash.rs, crates/hst/src/play/main_menu/soft_backdrop.rs, crates/hst/src/play/main_menu/render.rs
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

- [ ] **B1015** (follow-up, normal) Instant replay close-ups 0x37, 0x3d, 0x41 (and 0x3e/0x43/0x45/0x47/0x4d less) sit 0.3-1.3 m off the original's eye on its own recorded frames (median, every_replay_shot_on_the_games_frames); find which channel or frame differs and match by eye. | files: crates/hst-sim/src/cutaway.rs, crates/hst-sim/tests/replay_camera.rs | after: B1014
- [ ] **B1016** (follow-up, normal) Instant replay still shot (0x52): draw the original's radial speed lines over the picture while it holds (B1014 saw them on every still shot; ours has none). Presentation: match by eye beside a PCSX2 screenshot. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-base/** | after: B1014
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
