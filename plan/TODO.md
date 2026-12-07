# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **T130** (follow-up, normal) The SDL3 C build (sdl3-src 3.4.20, via sdl3-sys) fails on this machine since GCC 16.2 / glibc 2.44: SDL_posixprocess.c calls posix_spawn_file_actions_addchdir, which glibc's spawn.h does not declare (only the _np variant), so every check.sh and gate build stops before tests. Workaround that works: CFLAGS="-Dposix_spawn_file_actions_addchdir=posix_spawn_file_actions_addchdir_np". Fix properly: bump sdl3-src/sdl3-sys to a release that handles it, or set that define for the sdl3 build in the repo's build config. | files: Cargo.toml, tools/check.sh
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
