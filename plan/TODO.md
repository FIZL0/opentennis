# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F71** Build the option a person approves on concept K15's page: Human-like CPU opponent: options for a new bot that sees and plays like a person and can outplay the stock CPU | files: crates/hst-sim/src/bot/**, crates/hst-sim/src/lib.rs, crates/hst-play/src/play/ai_setup.rs, crates/hst/src/play/main_menu.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/RyUxqM8MRSKBJUeUeWJyfu (asked 2026-12-03 10:51)
- [ ] **B872** Sweat drop, !, ..., swirl and skull pop-ups over players' heads now use the HD texture pack. Why: play/surprise.rs setup() builds them with images.add() instead of textures::add_tim2(), so the texture-replacement lookup never sees them and they stay low-res. Fix: register each through crate::textures::add_tim2(&mut images, img, &pic) (keep asset_use::source). Check: with an HD pack on, --shot a point lost on an error shows the sharp sweat drop; log 'textures:' count goes up. If the pack has no file for these hashes, note it in the journal (pack gap, not ours). | files: crates/hst-play/src/play/surprise.rs
- [ ] **B871** Sharper player shadows on High, like the original's (user 2026-12-03, ours context/notes/uploads/20261203-104206-image.png: soft blurry blob under the player). Today players cast into Bevy's sun shadow map (2048, two cascades out to 120 m: a whole court in one map, so a player gets only a few texels, then PCF blurs them). The PS2 draws each player's shadow as its own texture: the player rendered in light space into a small texture and projected on the ground. Do the same for us: per player (and racket) a light-space projection fitted tightly to its bounds, rendered into its own texture (say 512², hard edge or a 1-texel filter), projected onto the hole's ground with the same strength S and multiply as shadow.rs's sun shadows, reusing shadow::projected's ground projection; take the players out of the sun map on High and Original (Low keeps the map). Check the edge against the original by eye (tools/screenshot.sh vs --shot, same moment, serve and rally) and fps on the phone preset unchanged. Shots in context/. | files: crates/hst-base/src/shadow.rs, crates/hst-base/src/graphics.rs
- [ ] **B870** Stock player's back hair sits wrong (user 2026-12-03, ours context/notes/uploads/20261203-104050-image.png vs PS2 context/notes/uploads/20261203-104105-image-2.png; girl with blue bow headband, white outfit): in ours the back hair stops at the collar and its strands flick up/out, on the PS2 it hangs straight down past the shoulders to a point. Likely the hair's costume noise deformer (.NOI sway: rest offset, axis, sign, amplitude or wrong parent joint) or its skin weights, not the mesh. Find the character/costume, compare --shot vs tools/screenshot.sh at the same moment (idle and serve stance), fix at the cause, check every disc character's hair/ribbons for the same fault. Rendering: matches by eye. Shots in context/. | files: crates/hst-base/src/noise.rs, crates/hst-base/src/character.rs, crates/hst-data/src/noi.rs, crates/hst-sim/src/noise.rs
- [ ] **F70** Daily challenge: two kinds of daily, Stock and Modded, picked on the Daily page like Singles/Doubles. Stock: the day's opponents and the player's pick come from the stock roster only, and the run counts only toward the Stock leaderboard. Modded: what F59 does today (the opponents can include mod store characters, downloaded before their round; any character can be picked), with its own leaderboard. Each kind keeps its own saved lineup and runs per day, and both draw from the UTC date so every player meets the same opponents. Team up stays stock-only. Check: tests that the same date gives the same Stock lineup with or without the store catalog, that Stock refuses a mod pick, and that the two kinds' runs and boards don't mix; --shot of the page with each kind. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/mods_screen/daily_store.rs
- [ ] **F69** Online lobby: in team-up modes against the computer (Daily and the other bot modes), show only the 1P and 2P cards. Today the 3P and 4P cards still show 'Waiting for a player', but those seats are the computer's and nobody can join them. Hide them, let the two cards use the freed space (any aspect ratio, uniform scale), keep 'N of M ready' counting only people, and refuse joins past 2 in the room. Check: a menu test that a Daily room draws 2 cards and says '0 of 2 ready', a versus room still draws 4, plus a --shot of each. | files: crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**
- [ ] **F67** Tournament setup (Who's playing?): the right-hand settings (Matches, Courts, Final On, Sets, Games, Computer Matches) become dropdowns like the Settings screen's (reuse its dropdown from options.rs/setup.rs, not a copy): select opens a list, pick closes it, cursor stays on that row. Cup Size goes (F-task below sizes the cup by itself). Also check on current main that Right on the people list reaches the panel (F64) and keep it working. User 2026-12-03, screenshot context/notes/uploads/20261203-101953-image.png. Check: menu test opens each dropdown, picks a value, asserts it applied and the cursor stayed; --shot with a dropdown open at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs | test: tour_setup
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a — User capture 2026-12-03 (context/notes/uploads/20261203-102615-Replay_2026-12-03_10-25-03_trimmed.mp4, 4K 60fps, 3.6 s): Gauntlet (Just me), Sonia vs Alex at Wonderland C.C., ~2 min into the match, 0-1 games. Pause > Quit > Quit without Saving > the Gauntlet 'Run over' result screen shows the glitched pink hand cursor beside 'Try again' on its very first frame. So it's not a mid-flyover quit: it's a mid-match quit from the pause menu straight into the Gauntlet result page. Repro that path (Gauntlet, play a few points, pause-quit without saving) and capture the result screen's hand.
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
