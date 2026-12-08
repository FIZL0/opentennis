# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1008** Mouse/tap targets for actions only a pad button reaches (the touch pad's labelled buttons do them on a phone, a desktop mouse can't): Controllers' Start/Done and Add COM, the character tiles' Favorite, Gauntlet's Page/Select/Card, the challenge list's and tournament standings' Card/Page, Continue's Delete, the umpire picker's Hear voice, the replay prompt's chips. A pill or a tap area each, as the other menus' (B221). Check: a pointer test per screen | files: crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/umpire_picker.rs, crates/hst-play/src/play/instant_replay/hints.rs | after: B1004
- [ ] **B1007** Touch: Settings can't be opened from the character select or the online lobby on a phone (only a controller's R3 or the keyboard reach k.settings; the touch pad has no R3): a Settings pill in the select's top bar beside the Mode pill and in the lobby's top bar, a tap opens it as R3 does. Check: a tap on it opens Settings in a menu test; HST_TOUCH=1 852x393 shot shows it clear of the pad's row | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/online/lobby.rs | after: B1004
- [ ] **B1006** Menus' portrait leftovers after B1004 made the touch pad landscape only: safe_reach's Reach::pad_top / upright branch and its test, pad_lane's pad_top check, the clubhouse bar's upright case; remove them (the pad is never upright now). Check: tools/check.sh -p hst safe_reach pad_lane clubhouse | files: crates/hst/src/play/main_menu/safe_reach.rs, crates/hst/src/play/main_menu/pad_lane.rs, crates/hst/src/play/main_menu/clubhouse/bar.rs | after: B1004
- [ ] **B1005** Landscape only on iPhone/iPad: the app still turns to portrait (Info.plist allows Portrait, ios.rs follows the device into it, M144/B694) though the touch pad is laid out landscape only since B1004; drop portrait from the plist and the orientation code; the web build's portrait rules in touch.js go too. Check: the IPA's plist lists only LandscapeLeft/Right, the game stays on its side when the phone turns | files: tools/ios-ipa.sh, crates/hst-base/src/ios.rs, web/touch.js | after: B1004
- [ ] **B996** Instant replays don't feel like the original (user 2026-12-08): play several replays in ours and the original in PCSX2 side by side and list every difference in when they trigger, pacing/slow-motion, cuts, hints/marker, sound and how they end and hand back to play; fix each so it matches by eye (in-match presentation rule), without touching sim RNG or match timing. Journal the comparison with the context/ screenshots named. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/instant_replay/hints.rs, crates/hst-play/src/play/replay_camera.rs — after: B994, B995 (same files; do the feel pass once score and camera are fixed) — user 2026-12-08: no culling and no anti-blocking (hiding or moving things that block the view of the court) during replays; not a difference to fix. — From B995's recording of the original's replays (context/b995/run1/cams.bin, research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py): serve shot ~4 vsyncs, tracking 0x06, stroke close-up ~80-117 vsyncs (ours are much shorter in ticks; check against replay pacing), bounce/closing shot ~100 vsyncs, then the post-point cut-away 0x61-0x68. Per-shot side-by-side screenshots weren't taken in B995.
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
