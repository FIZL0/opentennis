# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B786** (follow-up, high) Steam Controller (2026 model, puck 28de:1304) never works: outside Steam Input, seats::readable skips every Valve virtual pad 28de:11ff, but that pad is the Steam Controller's only gamepad (no kernel driver; puck exposes only kbd/mouse nodes). Keep skipping virtual pads that mirror a real pad (GuliKit etc.), but accept them when a Valve physical controller (28de:1304/1102/1142…) is connected and unmatched; also confirm the launched-from-Steam (SDL_GAMECONTROLLER_IGNORE_DEVICES) path reads it. Check: unit test on the pick logic; live check with the puck + GuliKits plugged in, one seat per physical pad. | files: crates/hst-base/src/seats.rs — User (2026-11-28): fails when launched FROM Steam as a non-Steam game too, Steam Input on or off. So the SDL_GAMECONTROLLER_IGNORE_DEVICES path is also broken: capture the env Steam passes (log SDL_GAMECONTROLLER_IGNORE_DEVICES / SteamAppId at startup), check whether 28de:11ff or the puck lands in the ignore list, and whether gilrs-core even opens the virtual pad nodes (event274-276 seen live, 'Microsoft X-Box 360 pad N'). Both launch paths must read the Steam Controller.
- [ ] **C38** Release on idle: set [run] auto_release = { idle = true } in this project's runner.toml, so a release is queued when the run idles with work landed (shape per agent-runner docs/REFERENCE.md, F63). Check: its run log at start shows no unknown-key warning | files: runner.toml
- [ ] **T31** Slots test only what they touched; the combined merge runs everything: tests, clippy and the browser check (the person agreed, 2026-11-24) (split into T31a, T31b) | files: tools/done.sh, tools/gate.sh, runner.toml, AGENT.md, PLAN.md, tools/runner-prompt.md

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **T31a** (follow-up, normal) The merge gate runs everything: new tools/gate.sh runs tools/check.sh, then clippy as tools/done.sh does (--workspace --all-targets -D warnings, same messages), then tools/webcheck.sh; done.sh calls gate.sh in place of those three for now, so no check is lost. runner.toml [run] test = tools/gate.sh; retest stays on tools/check.sh; gate.sh, check.sh and webcheck.sh are kept out of [run] untested. Check: a clippy warning or a web-only break fails tools/gate.sh; a failing test still prints the lines [run] failures matches. | files: tools/gate.sh, tools/done.sh, runner.toml
- [ ] **T31b** (follow-up, normal) Slots test only what they touched: in a worktree done.sh keeps audit.sh, patches.py and tests only the crates its diff against main touches (check.sh -p <crate>; none: no tests), in --blocked too; in the main checkout, where no merge gate follows, it still runs tools/gate.sh. AGENT.md, PLAN.md, tools/runner-prompt.md and done.sh's header say so. Check: done.sh on a one-crate change builds no other crate's test binaries; another crate's broken test is caught by the merge gate. | files: tools/done.sh, AGENT.md, PLAN.md, tools/runner-prompt.md | after: T31a

### Stretch

- [~] **P6** Serve details, lets — user 2026-10-16: get a let serve by driving the real game with the virtual pad (tools/vpad.py, as P11k4/k5 do), recording with PINE; vary the server's character, serve power/aim and position until a serve clips the net cord and lands in the box. Then port and verify the let path against that recording. Time limit: stop after 2 hours of trying for a let; if none, write what was tried in the journal and re-block with that — user 2026-10-16: don't play rallies out: save a state just before the serve (scratch slot 8/9) and reload it after each serve that isn't a let, then serve again with a new character/power/aim/position — user 2026-10-16: Carol probably can't hit a let; serve with other characters — user 2026-10-16: try the expert characters for the let | files: crates/hst-sim/src/serve.rs, crates/hst-play/src/play.rs, crates/hst-sim/src/ball.rs | test: serve.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **M133** **Debug clip bind** (user 2026-10-19, dev builds only): while a match plays keep a ring of snapshots (one a second, last 60, `play/snapshot.rs`) plus every tick's pads; a bind (F9) writes the oldest snapshot + the inputs since to `context/clips/<time>.clip`. A test helper loads a clip and replays it headless frame by frame (per-tick `state_hash` checks it replays the same), so a bug report like the CPU partner not hitting an easy ball can be replayed with probes attached. Not in release builds. | files: crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/tick_input.rs, crates/hst-play/src/play.rs BLOCKED: user 2026-11-16: keep blocked until the user unblocks it
- [~] **P126** Practice-mode exceptions (T8; only the one-player ball machine of M2l reaches them): practice's side pick between aim candidates and its red-marker timeout, the shot effects' practice-only exception, the swing's practice exception (solo with player 1 hitting). Port them for the lobby ball machine | files: crates/hst-play/src/play.rs, crates/hst-sim/src/shot.rs, crates/hst-sim/src/swing.rs | journal: 2026-10-21-repo-audit BLOCKED: user 2026-11-16: keep blocked until the user unblocks it

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
