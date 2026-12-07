# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F99** Build the option a person approves on concept K22's page: Player card names and stats: legible names (shared size, wrap before shrink), tight aligned digits, one lettering style on the pause scoreboard, stats panel and point pop-up | files: crates/hst-play/src/play/name_tags.rs, crates/hst-play/src/play/panel.rs, crates/hst-play/src/play/match_stats.rs, crates/hst-play/src/play/popups.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/1d3DAWX3uCJUB5fsBjwJbX (asked 2026-12-06 23:14)
- [ ] **B965** Between points, when the player close-up ends (skipped or played out), the fade back to the court starts on a stale picture: the previous dissolve's frame shows for a moment, then fades to the court. It should hold the close-up's own last frame and fade from that (K14/B963). Likely the dissolve picture still holds the earlier court image from the dissolve into the close-up (source camera), because the keep pass that copies each close-up frame into it did not run or did not land before the cut (check skip: Post→Serve may come before keep's first frame, or kept is set without a copy). Fix so the held picture is always the close-up's last drawn frame; with no copy yet, cut plainly. Check: --shot frames at the cut back to the court, both letting the close-up run out and skipping it, show no frame of the old court view. | files: crates/hst-play/src/play/cutaway_dissolve.rs, crates/hst-base/src/dissolve.rs, crates/hst-play/src/play/cutaway.rs
- [~] **F98** Build the option a person approves on concept K21's page: Menu letters closer to the original: trace the word sheet (HD when installed) into a font instead of M PLUS Rounded | files: crates/hst-play/src/play/glyph_sheet.rs, crates/hst-play/src/play/menu_art.rs, crates/hst-play/src/play/word_label.rs, crates/hst/assets/fonts/letters-k2.bin, crates/hst/assets/fonts/letters-k4.bin BLOCKED: waiting for your OK on https://claude.ai/artifact/GGaCw6Lee7f1QPi29KPc8U (asked 2026-12-06 23:07)
- [ ] **F97** Daily challenges roll over at 12:00 AM US Eastern time (America/New_York, so 12 AM EST in winter and 12 AM EDT in summer) instead of 00:00 UTC. In crates/hst-base/src/net/daily.rs: today() returns the Eastern date (compute the US DST rule in code: 2nd Sunday of March 2 AM to 1st Sunday of November 2 AM; no new tz dependency), keep day_of(secs) as the plain UTC conversion for the bug report and add an Eastern variant; reset_time() shows the local time of Eastern midnight (DST-aware); reset_in() counts down to the next Eastern midnight (23h/25h on DST days). Fix the doc comments that say UTC (daily.rs header, daily_challenge.rs header). Board record names stay keyed by the day string, so the seed and leaderboard follow the new day automatically. Check: unit tests in daily.rs for today/day rollover just before and after 05:00 UTC (winter) and 04:00 UTC (summer), the DST switch days, reset_time for a few zones in both seasons, and reset_in across a DST change. | files: crates/hst-base/src/net/daily.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs | test: daily — User confirmed 2026-12-06: follow daylight saving (America/New_York), not a fixed EST offset.
- [ ] **F96** Offbeat rules: Everyone's stats offers F–A but not S. Add S as the last choice (after A), so every player gets S in Serve, Stroke, Volley, Impact and Footwork. S (grade 6) already exists for the gauntlet's CPU overrides (gauntlet/climb.rs, cpu_override.rs): reuse that grading, don't invent values. Add 'stats-s' to the parse/flag list, the S chip in the pause tab and Confirm strip, and netplay rule strings. Check: extend everyones_stats_are_one_grade (offbeat.rs) with stats-s parse/flag and an S apply where every player's run/aim/serve match one another and are at least A's. | files: crates/hst/src/play/main_menu/offbeat.rs, crates/hst-play/src/play/offbeat.rs, crates/hst-play/src/play/offbeat/stats.rs, crates/hst-play/src/play/cpu_override.rs | test: everyones_stats_are_one_grade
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
