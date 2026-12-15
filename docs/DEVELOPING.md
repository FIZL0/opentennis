# Developing and modding

Building from source, manual texture replacements, mod authoring, online settings by hand and the test setup.
Players don't need any of this: see the [README](../README.md).

## Build from source

Requires a recent stable [Rust](https://rustup.rs) toolchain (edition 2024). Developed and tested on Linux. Bevy
also supports Windows and macOS, but they are untested here.

```
cargo run --release -p hst -- "Hot Shots Tennis (USA).iso" --stage 1 --play
```

- `--stage 01..11`: which court to load (with its props) from the disc.
- `--singles`: 1 vs 1 instead of doubles.
- `--chars 6,1,2,3`: characters on court, in player order (the default is Carol for player 1).
- `HST_AUTOPLAY=1`: every player is a CPU.
- `HST_TEXTURE_RELOAD=1`: re-read changed `mods/texture-replacements/` files while running (texture authoring).

The released builds (built with `--features ship`) ignore the `HST_*` variables except `HST_TEXTURE_RELOAD`,
`HST_FPS` (frame log) and `HST_TRACE` (menu input trace); `cargo run` builds honour them all.

Controls: see the [README](../README.md#controls).

### In the browser

`tools/web.sh` builds the browser version into `web/` (a WebGPU build, and a WebGL2 one for browsers without WebGPU;
the page picks). It needs the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` at `Cargo.lock`'s wasm-bindgen
version and `wasm-opt` (binaryen). Serve `web/` over HTTPS, or `python3 -m http.server -d web` on localhost. The page
asks for your ISO once and keeps the imported disc in the browser's private storage (OPFS); `?forget` drops it. Sound
starts on the first click or key. The repo's GitHub Pages workflow (`.github/workflows/pages.yml`) publishes the same
page; no game data is hosted.

## Texture replacements

Upscaled or edited textures are read at runtime from texture packs and from `mods/texture-replacements/` beside the
ISO, neither of which is part of the repository. Each texture is taken from the first match:

0. **Texture packs** (M5a): mod folders or zips in `mods/` whose `mod.json` says `"kind": "textures"`, holding the same
   key-named files under `textures/` (layout: opentennis-mods `standard/HST-TEXTURE-PACK-STANDARD.md`). They install
   like character mods (desktop `mods/`, the browser's Add mod) and stack: by default a pack nobody has ordered is on
   top, and settings.txt's `texture_packs = a, b` (top first) and `texture_packs_off = c` (folder names under
   `mods/`) set the order and turn packs off. The browser reads packs only, never `texture-replacements/`.
1. **Key-named files** (`<name>-<key>.png`, in any subfolder or flat): your own textures, edited or upscaled, at
   any size and with straight (0–255) alpha. A file is matched by the part of its name after the last `-`.
   With `HST_TEXTURE_RELOAD=1` changed files reload while the game runs (off by default: the folder is read once).
2. **A PCSX2 texture pack**: the hash-named PNGs PCSX2 dumps or loads, at the folder's top level. The port computes
   PCSX2's hash for each disc texture, so a pack made for the original game works as is.
3. The disc.

```
Hot Shots Tennis (USA).iso
mods/textures-src/...             (written by --dump-textures)
mods/texture-replacements/...     (yours: upscaled/edited key-named files, and/or a PCSX2 pack)
mods/<pack>/mod.json + textures/  (a texture pack: the same key-named files, shareable)
```

**Making your own:** `hst <iso> --dump-textures` writes every disc texture, at its native size, to
`mods/textures-src/` in readable folders (`COURT/05/...-<key>.png`). Edit or upscale those and put the results in
`mods/texture-replacements/` (or a pack's `textures/`) under the same file names. A flat folder is fine, because only the
key matters. The *Texture Replacements* setting is the master switch for all of them (the Original look turns it off too).

To upscale them all at once, use the chaiNNer chain in `tools/chainner/upscale.chn`. It reads every PNG under
`mods/textures-src/`, runs a 4× model and writes the results to `mods/texture-replacements/`. The file has no folders or model
set, so after opening it in chaiNNer:

- Set *Load Images* to your `mods/textures-src` and *Save Image* to your `mods/texture-replacements`.
- Set *Load Model* to your own upscaling model. The chain was made for 4xHDcube4 (a paid model, not included),
  but any 4× ESRGAN-style model works.

**Character, court and umpire mods** keep their textures inside their `.glb` files. `python3 tools/upscale_mods.py MODEL.pth`
upscales every mod under `mods/` at once with the same chain, run headless (no GUI, no paths to set), into each
mod's `textures/upscaled/`; the "upscaled textures" setting then draws them. It skips textures already done, so
rerun it after adding or rebuilding mods.

The startup log line `textures: N PCSX2-named, M key-named in mods/texture-replacements` shows what was found. Bundling upscaled
textures of our own into the remaster is planned (`PLAN.md` M5). Like everything else from the disc, they would be
made on your machine, not shipped.

## Character mods

Custom characters go in `mods/<id>/` beside the ISO (`mod.json` and one `.glb` per costume) and show up in the
character select. The mod standard, a tutorial for making your own, and the tools that extract the other Hot Shots
games' characters and package them as mods are in the mods repo:
<https://github.com/FIZL0/opentennis-mods> (`standard/`, `tools/`). The game checks models against its copy
of the skeleton, `crates/hst/hst_skeleton.json`; keep it equal to the mods repo's `standard/hst_skeleton.json`.

## Online settings by hand

Players connect peer to peer with [iroh](https://iroh.computer); lobbies are found over the public BitTorrent DHT,
and a relay steps in when a direct path can't be made. In the browser everything goes through the relay.

Settings live in `online.txt` beside the ISO. The Online screen writes this file, or you can edit it yourself:

```
name = Player            # your name (on your lobby seats; a host's lobby is listed under it)
relay = n0               # n0 (iroh's public relays), own (relay_url), off (direct only)
relay_url = https://relay.example.org
code_server = https://codes.example.org   # optional: your own pkarr relay for short codes (tools/pkarr-relay/)
```

Settings › Online & Mods has two rows, Name and Relay. Relay is a dropdown: n0 (public), Off (LAN), and Own relay...
◀ ▶ step through n0, Off and your own relay once a URL is set. Own relay... opens a text field for your own
`iroh-relay`'s URL (type or paste it, `https://…` or `http://…`). Save checks that it parses, switches to it and keeps
it in `online.txt`; Back leaves the relay as it was. Both rows refuse changes while a lobby is up or on its way, so
change them from the main menu's Settings. Every player in a lobby needs the same relay. This works in the browser too.

To run your own relay, install it with `cargo install iroh-relay --features server`. On a machine with a public IP and
a domain, run it with a TLS config (`iroh-relay --config-path relay.toml`, see iroh-relay's docs). Then type
`https://your.domain` under Settings › Online & Mods › Relay › Own relay... (or set `relay = own` and `relay_url = https://your.domain` in
`online.txt`) on every player. `iroh-relay --dev` serves plain HTTP on
`:3340` for local tests.

The same flow runs in a terminal without the window. Each command prints the events:
`hst net host|find|quick [doubles] [players]`, `hst net join <code> [players]`, each with an optional
`--relay n0|off|<url>`. A guest is ready once it joins. The host starts when every seat is taken, or with `--bots` as
soon as one guest is in and ready, and the computer plays the open seats.

## Development


- `crates/hst-data`: readers for the disc and its formats (ISO, XB archives, TIM2 textures, models, motions,
  layouts).
- `crates/hst-sim`: the game logic (ball physics, collision, rules, serve, contact search, computer players,
  umpire, weather, camera), engine-free.
- `crates/hst-oracle`: test-only; runs the original game's own functions on an emulated PS2 CPU so tests can compare
  the ports against them.
- `crates/hst-base`: the Bevy app's lower layer: characters, rendering, sound, settings, mods, netplay transport.
- `crates/hst-play`: the match on top of it (setup, input, the simulation each tick, drawing, HUD, netplay).
- `crates/hst`: the app itself: menus, game modes, start-up, self-updater.
- `crates/hst-gltf`: exports the game's characters to `.glb` as reference rigs for modders.
- `tools/`: scripts to drive and record the original game in PCSX2 over PINE, for verification.
- `research/`: our reverse-engineering scripts and research journal. `research/README.md` explains how to rebuild
  the private analysis folder (decompilation, save states, recordings) from your own disc.

`cargo test` runs everywhere. Tests that need the disc or recordings of the original game look in the repository
folder and in `fixtures` (or `HST_FIXTURES`), and **skip themselves when those are missing** (with
`HST_REQUIRE_DISC=1`, as `tools/check.sh` sets, they fail instead). The recordings
are made from the original game and are not distributed.

`fuzz/` throws random bytes at everything a stranger can hand the game (mod zips, mod files, a peer's mod pack
in an online lobby) and at the disc readers: `cargo install cargo-fuzz`, then from `fuzz/`
`cargo +nightly fuzz run <mod_zip|mod_files|online_pack|disc> -- -max_total_time=300 -rss_limit_mb=4096`. Run it
after changing one of those readers; anything it finds becomes a regular test next to the code.

To verify against the original, you also need PCSX2 and your own PS2 BIOS, since the tools drive the real game.
Reverse-engineering notes and dumps live in `context/`, which is git-ignored and never published. Shipped code
describes behaviour only. The single exception is `hst-data::exe`, which reads tuning values from your disc's
program file at documented offsets.

Claude Code sessions in this repo auto-compact at 200k tokens of context (`autoCompactWindow` in
`.claude/settings.json`): past that, every turn re-reads the whole conversation and most usage goes there. For a big
change that needs more in view at once, raise it for that session only: `CLAUDE_CODE_AUTO_COMPACT_WINDOW=500000 claude`
(the variable overrides the setting), or edit the setting and put it back afterwards.

## Desktop setup for unattended runs

Test runs open game windows: `tools/shot.sh`, `tools/bench.sh`, `tools/pcsx2-hst.sh`, and the task runners' unattended
runs (`HST_BG=1`). On Hyprland, a few window rules keep those windows on a hidden workspace and off your focus. Without
them everything still runs the same, but the windows show up on your screen and a PCSX2 copy may take focus.

**Which window is which:**

- `--shot` runs and unattended runs (`HST_BG=1`) are titled `Hot Shots Tennis (shot)`. A normal launch is titled
  `OpenTennis` (app id and class `opentennis`) and opens normally.
- PCSX2 copies started by `tools/pcsx2-hst.sh` with `HST_PCSX2=N` have class `pcsx2-qt`, the same as your own PCSX2,
  so class and title can't tell them apart. Under Hyprland the script starts a copy through Hyprland's own exec,
  `hyprctl dispatch "hl.dsp.exec_cmd([[…]], { tag = '+hsttest', size = '1280 1024' })"`. That tags the window
  `hsttest` and gives it a fixed 1280×1024 floating size, so PCSX2's window-sized screenshots stay one size. Your own
  PCSX2 (no `HST_PCSX2`) is started directly and gets no tag.
- `tools/shot.sh` and `tools/bench.sh` launch the game the same way, with `{ float = true, size = 'W H', no_initial_focus = true }`
  exec rules: `shot.sh` uses 1280 720 unless `HST_SIZE` is set, `bench.sh` uses 1280 800 unless `HST_WINDOW` is set.
  Every shot has the same size.

**The rules.** Add these to `~/.config/hypr/hyprland.lua` (Hyprland's Lua config). `o.window` is Omarchy's helper
around `hl.window_rule`; on plain Hyprland, write `hl.window_rule({ match = { … }, … })` the same way, or the
equivalent `windowrule` lines in `~/.config/hypr/hyprland.conf`:

```lua
o.window({ tag = "hsttest" }, { workspace = "special:hsttest silent", float = true, no_initial_focus = true,
	focus_on_activate = false, suppress_event = "activate activatefocus fullscreen maximize" })
o.window({ title = "^Hot Shots Tennis \\(shot\\)$" }, { workspace = "special:hsttest silent", float = true, no_initial_focus = true,
	focus_on_activate = false, suppress_event = "activate activatefocus fullscreen maximize" })
```

- `workspace = "special:hsttest silent"` puts the window on a hidden special workspace without switching to it, so
  test windows never appear over your work.
- `float` keeps them at the exec rule's size instead of a tile.
- `no_initial_focus` stops a starting test from taking your keyboard (a key you type would go to it: Space pauses PCSX2).
- `focus_on_activate = false` and `suppress_event` refuse the activation request games send when their window shows,
  and their fullscreen and maximize requests, which would otherwise pull the hidden workspace up or take focus.

To look at a test window, toggle the special workspace with `hyprctl dispatch 'hl.dsp.workspace.toggle_special("hsttest")'` (hyprlang configs: `togglespecialworkspace hsttest`), or bind
a key to that command.

**Replaces an older setup.** Some desktops still have a rule sending the shot title to `<workspace> silent`
with `no_initial_focus`, plus a `window.open` hook that lowered the window under other windows with
`alter_zorder bottom`. That kept test windows on a visible workspace, under yours. Remove the hook and the old rule,
and add the two rules above.

**Checked.** A hidden window keeps drawing at full speed: the game held the monitor's refresh rate (about 240 fps on a
240 Hz screen, normal vsync present mode), and a PCSX2 copy kept 59.94 vsyncs a second. `--shot`, `HST_KEYS shot=`
PNGs and PCSX2's F8 screenshots (`tools/screenshot.sh`) come out as before. Test runs need no special present mode.

**Other desktops:** match the title `Hot Shots Tennis (shot)` and keep the window off your workspace and out of focus
the same way. PCSX2 copies can't be told apart there. Without Hyprland (no `hyprctl`), `tools/pcsx2-hst.sh` starts the
copy directly.
