# Code map

Where things live, one section per crate: `agent-runner plan <crate>` (e.g. `agent-runner plan hst-base`) prints one,
`agent-runner plan "code map"` the lot. Update the line for a module you add or move.



## hst-data

`crates/hst-data` — disc formats (no game logic)

- `iso.rs` ISO9660 reader · `xb.rs` XB archives · `tim2.rs` textures · `mdl.rs` models (+collision) · `mtl.rs`
  materials · `ani.rs` ANI2 motions · `layout.rs` court layout/plant records · `challenge.rs` Challenge mode's match table from `challenge.csv` and the unlockable items · `exe.rs` GAME.BIN data offsets
  (the only place with retail offsets) · `mor.rs` face morph/UV tracks · `noi.rs` costume noise deformers · `snd.rs`
  sound banks, SPU pitch · `texhash.rs` PCSX2 texture-replacement names · `uselog.rs` `HST_ASSET_LOG` asset-use log ·
  `fixture.rs` test-only access to the disc and `fixtures/` (never `context/`) · `bin/` xbdump, tm2png, mdlstat, bankwav, noidump, texkeys, texnames
- tests: `characters.rs`, `challenge.rs`, `collision.rs`, `effects.rs`, `sound.rs`, `npcs.rs`, `texnames.rs`, … (`tests/`)


## hst-gltf

`crates/hst-gltf` — exports HST's own characters (all motions, faces) to `.glb` as modding reference rigs (`hst-gltf hst fixtures/xb DIR`); other games' extraction and mod packaging live in ../opentennis-mods


## docs

`docs/DEVELOPING.md` *Character mods* — links the mods repo (../opentennis-mods: standard, tutorial, extract/rerig tools); `crates/hst/hst_skeleton.json` is the game's copy of its skeleton


## hst-sim

`crates/hst-sim` — the game, bit-exact, no Bevy

- arithmetic: `ps2.rs` EE FPU · `vu0.rs` VU0 · `libm.rs` game sinf/acosf/atan2f (all three re-export our
  `ps2-float` crate, ../ps2-float) · `quat.rs` matrix↔quat, slerp · `rng.rs` the match's four generators on
  ps2-float's newlib `rand()` + MT19937
- ball: `ball.rs` Flight, bounces, materials, COURTS · `contact.rs` plane sweep · `mesh.rs` triangle sweep, world
  query · `world.rs` prop placement, 20 m grid · `court.rs` court collision world from disc
- shots: `shot.rs` TRAJ tables, launch (`shot/powered.rs`: a mod's `power` tables) · `params.rs` per-character shot records · `swing.rs` contact search,
  timing grades · `serve.rs` walk/toss/serve contact/box aim
- players: `player.rs` locomotion, mover, turn, stamina · `motion.rs` motion state machine · `pose.rs` first-frame
  bone matrices
- match: `score.rs` score/rotation/ends · `judge.rs` line calls, verdicts (Rally) · `flow.rs` post-point timeline,
  serve placement
- camera: `camera.rs` match camera mode 0 · `cutaway.rs` post-point cut-aways, intro, replay picks · `instant.rs`
  instant-replay decision
- AI: `ai.rs` AIParam rows · `aim.rs` CPU shot aim · `rally.rs` doubles AI routines (receive, net, phase) ·
  `position.rs` doubles formation · `path.rs` predicted ball path the CPUs copy
- court life: `npc.rs` background figures · `umpire.rs` chair umpire · `weather.rs` weather/wind schedule ·
  `clouds.rs` · `shade.rs` sun-shade map · `lines.rs` court lines · `court_anim.rs` hole UV/alpha animation
- effects/sound: `effect.rs` effect models · `tornado.rs` wind tornado · `foot.rs` footstep dust · `bodyhit.rs` ball
  hits a player · `surprise.rs` pop-ups · `sound.rs` positional sound, reaction voices · `face.rs` face tracks ·
  `noise.rs` costume sway · `stats.rs` match statistics
- `replay.rs` fixture reader · `bin/replay.rs` replay CLI · `bin/state_hash.rs` per-tick hash, same on x86_64/aarch64/wasm32 (`tests/platforms.rs`); transcendentals only via `libm` (game's) or `musl`, never std
- tests: `ball_path flights live world` (ball) · `shot_tables swing serve` · `player motion` · `score replay` ·
  `camera cutaway` · `line_calls shot_params`


## hst-oracle

`crates/hst-oracle` — test-only function oracle: `hst.rs` (disc check, `HstEe::game`/`from_ram`, `addr`) on our
`ps2-oracle` interpreter (../ps2-oracle); tests compare ports to the game's own functions


## hst-base

`crates/hst-base` — the Bevy app's lower layer (P60: its own crate, so an edit in the match or menus rebuilds
and relinks only `hst`); `hst`'s `main.rs` re-exports it (`pub use hst_base::*`), so `crate::audio` etc. still resolve
there. It never names `hst`: hooks the top fills in go through statics/generics (`graphics::SAVE`, `graphics::plugin::<Game>`)

- `lib.rs` `Args`, `Orbit`, `store` (settings file I/O), `Wire` (snapshot encoding) · `handshake.rs` online match seed
  (`MatchSeed`) and peer handshake check (M2e) · `mods_online.rs` mods in online lobbies: gameplay wire, looks packs,
  stand-ins (M2i) · `mods_umpire.rs` umpire mods: manifest, calls over the donor's bank (M8f3) · `mods_textures.rs` texture packs: manifest,
  order/off (M5a) · `mods.rs`/`mods/` `mods/motion_rest.rs` a mod's own motion tracks keyed from the motions file's rest, played from each costume's own rest (B1087) ·
  `modfs.rs` `modstore.rs` `mods_court.rs` `court_mod.rs` character/court mods, zips, store · `character.rs` disc
  characters, rig, animate · `net.rs`/`net/` iroh transport, lobbies, codes, `net/player.rs` own player id (M197) · `audio.rs` · `graphics.rs` settings,
  auto-tune · `gs.rs` `shade.rs` `shadow.rs` `textures.rs` `lod.rs` `cull.rs` `dissolve.rs` rendering · `widescreen.rs` HUD
  pinning (B17) · `seats.rs` pads → seats · `ui_pool.rs` overlay quad pools only while shown (P39) · `ui_census.rs`
  `HST_UI_CENSUS=1` UI node counts/changes per root · `pipelines.rs` render pipelines recorded to `pipelines.json`,
  pre-warmed from the menu (P55; the dedup is in third_party/bevy_render's `pipeline_cache.rs`) · `web.rs` `ios.rs` `android.rs` platform glue
  (`android_pad.rs` pads) · `disc.rs` ISO import → disc pack · `jobs.rs` work off the frame (B409) · `device.rs` platform + last input · `vertex_patch.rs` per-frame vertex writes without touching the mesh asset
  (B357) · `effects.rs` hit effects · `court_anim.rs` `weather.rs` `noise.rs` sim parts on court · `spring.rs` mod spring
  bones · `hair_chain.rs` disc characters' back hair kept outside the body (B870) · `occlusion.rs` Character Shading (baked vertex AO) · `inspect.rs` 3D character preview · `hud_gamma.rs` GS-style HUD blend · `mips.rs` menu art mips ·
  `asset_use.rs` drawn-texture log (Z2) · `mid_match_load.rs` mid-match load guard (B1093) · `scene_census.rs` `stall.rs` `HST_SCENE_CENSUS`/`HST_FPS` diagnostics
- `kms.rs` — B1040: ARM Linux handhelds with no display server and no `/dev/fb0` (ArkOS, AmberELEC): KMS/DRM probe (connected screen, DRM master), GBM surface and page flips; `fbdev.rs` asks it
- `net/daily.rs` F41 Daily challenge leaderboard on pkarr records: slots per day, post, read, refresh; F58 a Singles and a Doubles board per day (Doubles daily runs on the Doubles one, team runs still on the Singles one), mod names on entries
- `net/account.rs` F113 optional account code: code → ed25519 key (the account ID), signed Daily entries (forged ones dropped on read), the name on the account's own relay record; the Profile pop-up's Account code row is `hst` `main_menu/clubhouse/account.rs`
- `bug_record.rs` `bug_record/` T35 bug recorder: session recordings in `bugrec/` (`HST_REPLAY` playback, Save Bug Report zip); B890 `bug_record/match_start.rs` each match's setup and seed, `HST_REPLAY=FILE --match N` plays one match
- `logfile.rs` hst-log.txt for unwatched launches, each launch's own log in `logs/` (`launch_log`, B850b) · `utc_stamp.rs` UTC time text
- test helpers `hst`'s tests use are `#[cfg(any(test, feature = "testing"))]` (hst's dev-dependency turns `testing` on)


## hst-play

`crates/hst-play` — the match (P61: its own crate under the menus, so a menu edit rebuilds only `hst` and a
match edit is checked with hst-play's own tests); `hst`'s `main.rs` re-exports it (`pub use hst_play::*`) and splices
the front-end into its `play` module (`mod play { pub use hst_play::play::*; pub mod main_menu; pub mod menu; }`), so
`crate::play::…` paths still resolve there. It never names the menus: the pause state and preview faces come through
`play::front_end::FrontEnd`, a resource `play/menu.rs` fills in

- `lib.rs` · `play.rs` the match: setup, input, strike/serve/locomote/advance_stroke, bot, simulate, react/next_point,
  camera, draw, motions, balloons, hud · `play/` match parts, netplay (+ `OnlineNotice`, `CHOICES`)/rollback/snapshot,
  `word_label.rs` word.tm2 labels (`FONT`), `legend.rs` the key legend's types and drawing, `front_end.rs` the hooks
  above · `play/fifty_hz.rs` the European disc at 50 Hz: motions/paths retimed to `Build::motion_rate`, umpire
  voice ticks, the 50 Hz bot-match test (`EU_DISC` lock for European-disc tests) · `play/dive_ik.rs` a contact dive's arm
  solve (`pose::DiveIk`) into `Player::arm`/`racket` · `play/save_game.rs` match saves (M193): setup + point-start
  state (`PointStart`, `capture`/`resume`), `Saves` (data dir `saves/`, one per line-up+mode, newest 5), `Head::check` · `play/player_stats.rs` career stats per player name (F23): match-end counts summed, saves/career.json, read by the Clubhouse card · `mode.rs` mode switches/teardown · `debug_report.rs` the match debug report (B850b): one file per match in the data folder's `match-debug/` (what was played, how it ended, graphics/GPU, mods, the menu hand back at the menu via `menu_hand`) · `preload.rs` · `stage.rs` court models/layout/sky (from main.rs)
- `play/cpu_override.rs` CPU overrides (F40): `--cpu-overrides`, a computer player's own stats (select grades) and skill level (AI rank) on a stock costume, applied at match setup
- `play/drop_in.rs` drop-in seat changes applied at the next point's set-up (F75)
- `play/mod_test.rs` `--mod-test`: F6 free camera and F7 face/emote test menu for the 1P character; freezes the match while up, restores motions on close
- `play/conditions_art.rs` the pause screen's court banner, match-conditions chips and top-bar match length (F125)
- `play/cutaway_dissolve.rs` the post-point cut-away's dissolve (F63, K14): court ↔ close-up alpha blend over 14 ticks, its render rig (court camera, held frame copy, composite via `hst_base::dissolve`), score panel/pop-up fade shares
- `play/npcs/intro_figures.rs` the court figures through the court intro (B853): walkers' cheer, court 5's creature crowd and marks tick once per intro tick on the intro's own generator copy (`intro.rs`)


## hst

`crates/hst` — the game on top: menus, modes, startup

- `main.rs` startup, disc load, auto_shot, wasm entry `run` · `play/main_menu.rs` + `play/main_menu/` the front-end
  (menu rows of the legend in `main_menu/legend.rs`; Mods → Installed → Texture packs' list in `main_menu/mods_screen/packs.rs`) · `play/menu.rs` the in-match pause screen (embeds the options
  pages; `menu/pauser.rs` F108 who paused, tag + half-second guard on the other players' presses) · `menu/rules_tab.rs` builds the pause's court banner and match-conditions chips (F125) · `loading.rs` · `sandbox.rs` · `mash.rs` · `asset_write.rs` B1037 asset fields written only when they change · `update.rs` self-updater
- `play/main_menu/safe_reach.rs` (B924) the window and touch pad around the menus' view in menu units: backdrop out to the window's edges, Clubhouse room under the pad's shoulder row, header clear of the face buttons
- `play/main_menu/online/cup.rs` online tournament (F9): lobby Tournament mode, host's cup sent to every machine, entrants pick on their own select, watchers
- `play/main_menu/online/team.rs` online Team up (F34): lobby players in doubles vs the computer sharing a Gauntlet run or Challenge list; host's line-up per match, guests follow the run (`Room::team`/`run`); F43 Team up Daily challenge mode (TEAM_DAILY): the host's team run page over the lobby, doubles tiers with a second CPU per tier
- `play/main_menu/online/mode_menu.rs` the lobby's Mode menu (B938): the host's mode pill opens every mode at once (Match, Tournament, Team up), the only way to change it; also over the host's Who's playing? from the Clubhouse's Tournament tile
- `play/main_menu/online/open.rs` Open to online (F27): △ on Gauntlet's Setup/Ladder or Challenge's list hosts a team-up lobby whose run is the host's own (`Team::own`/`open`, `Fx::Open`); a singles rung's second CPU (`second_foe`), a singles Challenge match as doubles (`as_doubles`); nobody joined → Play leaves and plays alone; leaving returns to the page
- `play/main_menu/online/settings.rs` Settings › Online & Mods (F55): its Name and Relay rows, read from `online.txt` (not `settings.txt`); Relay's dropdown and the Own relay... URL keys; both rows locked while Settings is open over a lobby or select, or a lobby is up
- `play/main_menu/daily_challenge.rs` F41 Daily challenge page: day's tiers from the date, run, launch, leaderboard view; F43 team variant (host's team run page over the lobby, team tiers as doubles, team board entry); F58 Singles / Doubles dailies, `draw.rs` the page (tier cards, Match conditions panel with the other team's previews and stats, leaderboard), `pick.rs` the roster pick (`Contest::Daily`: any character or own mod, any costume, partner CPU or second human)
- `play/challenge.rs` Challenge mode's progress and ladder rules (F12), saved via `save_game::challenge`
- `play/main_menu/challenge_screen.rs` Challenge mode's screens (F13): main menu row, match list by class, conditions panel, character pick, result page (class up, unlocks); `challenge_match.rs` its launch (F14), with the computer players' CPU overrides (F40)
- `play/main_menu/clubhouse.rs` the Clubhouse home (F22; F53 one play menu): who's-playing switch (`clubhouse/switch.rs`), mode tiles, pills, sky by local hour, layout by view; Friends here co-op (F54: `clubhouse/co_op.rs`): player 2 on the partner seat in Challenge, Gauntlet, Daily · `play/main_menu/contest.rs` Challenge / Gauntlet picks on the roster (F22): locked opponents, greyed disallowed characters, conditions strip · `play/main_menu/arena.rs` the orbit stage behind Challenge and Gauntlet (F25): sky, stars, planet, trophy and the medals column · `play/main_menu/backdrop.rs` the NASA photo backdrops over the Challenge, Gauntlet and tournament bracket skies (F50; baked by `tools/backdrops.py`)
- `play/main_menu/tour_screen.rs` Tournament pages laid out (F8): Who's playing?, the bracket page on a night stadium sky closing in on the cup with faces, gold winner paths and the VS bar with Play, the standings table over it on Tab (F38), the champion page
- `play/main_menu/tour_roster.rs` a cup match's select as the normal roster (F90): whoever is seated drives it, cards move onto their entrant's card, ✕ up on a card switches who plays that entrant this match (computer or person), a device's ✕ takes a computer's seat
- `play/main_menu/roster/lab.rs` T165 Roster lab: the local select run without a disc for the browser (`RosterLab` wasm export: frame/tap/hover/wheel/key/hits), page `web/lab/`, agent-lab adapter `tools/lab/adapter.py`, build `tools/lab/build.sh`
- `play/main_menu/card_remove.rs` F33 local □ Remove / Tab and the card's Remove pill on the select and Ready to play? (online host's remove, shared `hint`)
- `play/main_menu/com_join.rs` B828a: computer players join the local select only on 1P's ✕ on an open "✕ Add CPU" card; open slots fill at Start
- `play/main_menu/drop_in.rs` F75 pause-menu drop-in: a free controller's ✕ takes a computer seat, a person's ○ hands it back, 1P's △ toggles a seat; `Seating` handed to the match
- no `tests/` dir on purpose (in either crate): any file there makes `cargo test -p <crate>` build the whole game a
  second time (as a binary for it); sim-only tests go in hst-sim


## tools

`tools/` — `pcsx2-hst.sh` launch · `pine.py` RAM/states · `vpad.py` virtual pad · `screenshot.sh` ·
`record_p2m2.py` `record_live.py` `record_camera.py` `record_cutaway.py` `trace_live.py` `trace_shots.py`
recorders; unattended runs are `agent-runner run` (`runner.toml`). `research/` — RE scripts (`fn.sh`, ghidra_scripts), journal;
`research/README.md` rebuilds `context/`.
