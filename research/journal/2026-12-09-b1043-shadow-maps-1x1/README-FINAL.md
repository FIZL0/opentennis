# B1043 — 1x1 shadow maps while nothing casts

PortMaster patch 12 (R23 journal `research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md` §12).

## What changed

- Applied MonkeyX's PortMaster `shadow-maps.patch` (github.com/monkeyx-net/PortMaster-Build-Templates,
  recipes/ports/opentennis) unchanged in logic to `third_party/bevy_pbr/src/render/light.rs` (`prepare_lights`).
- Point-light cube depth texture is 1x1 while no point light casts shadows (the game has none).
- Directional/spot depth array is 1x1 while no sun cascade or spot light casts (Shadows Off).
- Only the comments were reworded to our `HST (B1043, …)` style.
- Layer counts unchanged: the aarch64 GL ES 2-layer minimum (M155b) is kept.

## Measurement (desktop, Vulkan)

- Source of numbers: `HST_FPS=1` "gpu at … s" line (wgpu `generate_allocator_report`), read at 20 s.
- Runs: `tools/shot.sh` with `hst --play --stage 3 --court 3 --chars 1,2 --outfits 0,0 --pads -,- --shadows <high|off> --shot-at 22`,
  `HST_WEATHER=0`, two runs each.
- Unpinned `--play` matches varied ±17 MB between runs, so the match was pinned; pinned runs repeat within ~0.3 MB.
- Scripts and logs: `context/b1043/` (git-ignored).

| Setting | Before (kB allocated) | After (kB allocated) | Delta |
|---|---|---|---|
| High | 580539, 580632 | 556245, 556000 | −24 460 kB ≈ 24 MiB (the 1024²×6 Depth32F cube, 24 576 kB) |
| Off | 551304, 551112 | 509811, 510152 | −41 230 kB ≈ 24 MiB cube + 16 MiB sun map |

- Finding: at Shadows Off the desktop saves 16 MiB for the sun map, not 32. The array has one layer
  (2048²×4 B) on desktop. The 32 MiB in R23 is the aarch64 handheld figure, where the M155b minimum keeps two layers.
- Reserved stayed 786432 kB. One after-High run showed 1048576 reserved: the allocator's block growth, not allocated bytes.

## Visual

- Before/after screenshots at the same point differ no more than two before-runs differ from each other
  (the shot frame lands at slightly different moments).
- High after still draws sun shadows. Off renders clean.

## Reproduced

Yes. Before readings show the 24 MiB / 16 MiB present on main's code; after readings show them gone.

## Not verified / not 1:1

- Switching Shadows Off → on mid-session: the texture reallocates at full size on the next frame via Bevy's
  texture cache (keyed by descriptor). Not driven, only reasoned. Expected: a one-frame hitch at a settings change.
- Not measured on Android/iOS/handhelds. Metal and GL ES have no allocator report; `generate_allocator_report`
  returns None there. Savings there are arithmetic.
- Gameplay untouched (render-only), so no replay or oracle check needed.
