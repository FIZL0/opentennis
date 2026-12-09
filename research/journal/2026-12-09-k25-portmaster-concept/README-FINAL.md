# K25 — Concept page: MonkeyX's PortMaster patches (FINAL)

Page: https://claude.ai/artifact/XvdkgjgE7XszjYPKz8Wcez (run page copy: `context/notes/concepts/K25.html`).
Built from R23's review (`research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`): one card per patch
(what it does, gain, risk, what to do, follow-up task), then three options with pick links:

- **A (recommended)**: everything R23 recommends: 7 taken, 6 reworked, the rest skipped. Tasks B1037–B1045 plus the
  take-as-is bundle (audio-frames, loading-screen, mali-wayland).
- **B**: only what helps every platform (shadow-maps, GL program cache, PAL table cache, cloud colours, HUD early-out,
  malloc_trim, memory log); the handheld-only patches stay in MonkeyX's recipe.
- **C**: only the take-as-is patches, no reworks.

Why A: it is the only option with gains on every platform (24 MiB of GPU memory, the ~20 s first-match freeze on GL,
the PAL rebuild), and it turns the recipe's big patches into build flags, so a PortMaster release is our release.

No screenshots: the patches change no screen, so the cards are text only.

## Not verified / not 1:1
- Every figure on the page comes from R23, which measured nothing itself: the fps/ms/MB numbers are MonkeyX's from
  RK3326/RK3566, and the 24/32 MiB figures are arithmetic.
