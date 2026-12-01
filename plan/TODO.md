# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **D2** Concept pages from our own renderer: in plan/GUIDE.md (Concept branches section, plus a short note on concept pages) say that every concept (kind K, or shown inline) builds each option as a rough version on concept/<slug> and takes real screenshots with hst --shot and HST_MENU=<screen>: before and after per option, at 4:3 and a wide window size, dark-mode page, no hand-drawn HTML mock-ups of game screens. Check: agent-runner plan "Concept branches" shows the rule. | files: plan/GUIDE.md
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **F20** (follow-up, normal) Control session 2 asked the person: "In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there]" Carry on from their answer (the session, closed while it waited: resume it with `claude --resume 7fc612fc-4136-4099-b8e4-d661ac189be0`). When the answer is to queue work in another project the question names, run `plan add` in that project's own checkout: the answer allows that one command there BLOCKED: DECIDE: In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there] (asked 2026-11-30 00:47)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
