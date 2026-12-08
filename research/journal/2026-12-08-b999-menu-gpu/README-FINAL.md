# B999 Main menu GPU cost on Mali-G57

Problem: B998 log (context/notes/uploads/20261208-082052-hst-log_1.txt) from an XT2575-1 (Mali-G57, r38p1) showed graph+submit ~60 ms every frame on the main menu (~15 fps) at the Phone preset (67% render scale, MSAA 2x).

Cause found: the menu process never loads a court, so the 3D scene is just a clear. What's expensive is UI overdraw. A quad-area audit of the Clubhouse home frame found 7.07 screens' worth of UI area per frame, 4.98 of them from the backdrop's court photo drawn as five offset see-through copies over a 96-band sky gradient (clubhouse::backdrop) — six full-screen blended layers, ten during a court crossfade. The press-start splash (splash.rs) softens the same way with its own five BLUR taps over a black quad. On a tile-based GPU every full-screen blended layer costs fill and bandwidth.

Fix: new crates/hst/src/play/main_menu/soft_backdrop.rs. At read_sheets it keeps the 11 disc court photos' CPU pixels; each disc court gets a "soft picture" (Tex::Soft) per look (Clubhouse, Splash): the five copies blended over the sky (or black, dimmed for the splash) on the CPU, in linear light as the screen blends, bilinear sampling, opaque output. Built lazily, one per frame (a few ms, under menu cover), re-mixed when its recipe changes (hour's sky, window shape → copy step, sky rows). Until it's ready, the old five-copy draw shows. With soft pictures, the Clubhouse drops its sky bands and the splash its black quad: one opaque full-screen layer, two in a fade. HST_CLUB_RAW still shows the raw photo. Court mod photos keep the five copies.

Reproduction (proxy, desktop, not the phone): HST_PASSES=1 GPU pass timings, 1600x720 window, --scale 67 --msaa 2x, HST_CALM=0:
- Clubhouse home: ui pass 0.34 ms before → 0.10 ms after.
- Splash: ui pass 0.28 ms → 0.06 ms.

Other passes unchanged (upscaling 0.03, tonemapping 0.01). Screenshots before/after (context/b999/home-*.png, splash-*.png): max per-pixel difference 1-2 levels, i.e. the same look.

Tests: soft_backdrop unit tests (one-colour photo over sky matches the five-copy blend; unwashed photo hides the sky and blurs a line both ways; recipe key follows sky and copy step) pass; hst main_menu tests 769 pass.

Not considered further: the empty scene Camera3d in the menu (clear + MSAA resolve + tonemap + upscale at render scale) costs ~0.05 ms on desktop; idling it while the menu is calm interacts with mode.rs warm/unwarm, so it's left to a follow-up if the phone is still slow.

## Not verified / not 1:1

- The Mali-G57 frame rate after the fix is not measured: no such device here; only desktop GPU timings as a proxy. Hence --reproduced no.
- Court mods' photos still draw as five copies (their pixels are read later from their folders), so a court mod on the splash/Clubhouse still costs the old overdraw.
- The soft picture is mixed at the photo's own resolution, then scaled up, whereas the five copies were sampled at screen resolution; screenshots differ by at most 2 levels.
- Menu is ours to design; no comparison to the original needed.
- Clubhouse crossfade: each court's soft picture has its own sky baked in, so two courts now simply crossfade. Before, the see-through upper court let the lower show through until the fade ended, then the lower vanished at once; now there's no jump at the end.
- Until a soft picture is mixed (first show, after a window-shape or hour change) the old five-copy draw shows for a frame or two; on a phone a mix may take ~10 ms, a hitch under menu cover.
- Soft pictures mix the disc photo read at menu load; an HD texture pack's sharper court photo, if swapped in later, isn't used for them.
