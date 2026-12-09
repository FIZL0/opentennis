# F103: the HD pack covers every texture the game draws

Task F103 (user 2026-12-07). The person wants no in-game picture left at the disc's soft resolution when the hst_hd
texture pack is on. Every texture the game draws should have a picture in the pack.

## Tool

- `research/assets_used.py --pack` now also prints "drawn with no pack file": every texture key drawn in the logs
  (`tex-draw`) with no `-KEY.png` in the pack, listed by its dump names.
- Skipped on purpose: the sheets our own lettering stamps over (STAMPED: `i_gameinfo_00`, `inpane_team`,
  `inpane_p`, `inpane_dani`, `inpane_pause02`; none of them lacked a pack file anyway) and the two invisible
  textures (INVISIBLE, below).
- It warns when the logs have no `tex-pack` lines, which means no pack was on.

## Trap found

Runner slots set `HST_BG=1`, which turns texture replacements off in every run (`crates/hst/src/main.rs`). The first
two sweeps (`context/f103/run1`, `run2`) therefore ran with no pack at all. The drawn set is keyed by the disc, so
their gap list still held. But menus draw different sheets with a pack on, so the sweep was redone with
`env -u HST_BG`.

## Sweep

- `env -u HST_BG HST_DATA=~/.local/share/hst HST_SWEEP=<part> HST_SWEEP_SECS=200 tools/asset_sweep.sh context/f103/run3 3`
  for paths, menus and matches: 84 logs.
- They cover every `HST_MENU` screen (with and without `--original`), the in-match pause into Settings, best-of-3
  singles (court 1) and doubles (court 7) through to the result screens, and every court 1 to 11 in singles and
  doubles, with characters, costumes, umpires and weathers rotating.
- F102's pop-up run log (`context/f102/run2/on/assets.log`) was folded in too.
- Fold: `context/f103/run3/fold.txt`. TEXKEYS: `context/f103/run1/texkeys.tsv`.
- Result before the fix: 13 drawn textures had no pack file. After: 0.

## The 13 (and 7 more), and what was done

Drawn with no pack file:

- Run dust spray (AZUMA C_EFF `chara_eff/run` `spray.0` and `spray.1`, with the alternate palette keys
  `fc668ff461f2e854` and `79c0e502ed04d7c9`): real pictures. Restored the pack's own 1.0 upscales.
- Result-screen confetti (`prize/eff/confetti.0`): flat white.
- Court 4 `house.5` (16x8, nearly flat dark), and one dark flat 16x16 key shared by court 2 `dummyshadow1`, court 4
  `parkbench` and `kadan`, and the court 5 and 6 sky background `p10`.
- Court 7 cloud `extra_clo_s1111_p11.0` (flat white): never in any pack version. Made new with
  `tools/chainner/upscale.chn` and 4xHDcube4 via `upscale_mods.upscale()`, exactly 4x (64x64), as F102 and B872 did.
- Court 8 `jungle_h01_s1111.0` (flat), the PC05 costumes' `.3` and `.10`, and the PC12 costumes 5 to 9 `.7` (flat
  colours).
- Court 9 `teppan.2` and `tombo.1`: alpha 0 in every texel.

Restored from `context/archive/hst_hd-1.0-store/textures`, same paths (31 files), for all but the cloud and the court 9
pair. Most had been pruned in the 1.1 rework as "redundant", since flat colours look the same at any size. The person
asked that none be left without a pack picture.

Also made but not drawn in any run with no pack file: 7 flat-colour keys (`i_pause_result_15`, court 1 `netvolley.4`,
court 3 `boxes.1`, a court-set trigger model texture, and three character keys shared by many costumes). Their pack
copies were restored from `context/archive/hst-hd-1.1-redundant` (8 files), so a run that does draw them is covered.

Court 9 `teppan.2` and `tombo.1` were restored from `hst-hd-1.0-unused` at first. The store upload refused them ("the
disc's textures unchanged"): they are fully transparent, so the upscale equals the disc. They were removed again (kept
in `context/f103/removed/`) and are listed as INVISIBLE in the fold.

Pack: 4408 files became 4448. `mod.json` version 1.7 became 1.8.

## Upload

- One store upload with the store_upload ignored test: "Hot Shots Tennis HD updated (1565 MB)" on store PR #151, commit
  at 2026-12-07 15:53 UTC. Its `meta.json` says version 1.8, 2207 textures, 1 640 227 128 bytes.
- The first try was SIGKILLed mid-upload while the machine was low on memory, and nothing reached the store. The second
  was run from the built test binary directly and passed.

## Check

- Fold over run3's 84 logs plus F102's log, with the pack: "drawn with no pack file: 0 textures".
- Pack: 4450 files at that point (before the court 9 pair was removed). 439 never looked up, 37 looked up but never
  drawn.

## Not verified / not 1:1

- "Drawn" is only as good as the runs. Hot Shot mode, tournaments and trophies don't exist in the remaster. Rare
  pop-ups (Match Point, Set Point, Tie break, Counter and others) were not seen on screen in these runs. Their sheets
  are made at match start, and every made sheet has a pack file (checked via the `tex-key` lines).
- Not driven: installed character, court and umpire mods. Their textures are the mods', not the disc's. The costume
  sweep is only partly done: every costume of every character was not run. Costumes were covered only as far as the
  match runs rotate them.
- The confetti `tex-draw` came only from F102's run log. No run3 run caught it drawn. It is in the pack now.
- No side-by-side screenshots. The new files are flat colours or the pack's own earlier upscales. The cloud is a fresh
  upscale (flat white).
