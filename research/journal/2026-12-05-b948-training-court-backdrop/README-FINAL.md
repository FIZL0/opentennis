# B948 — Love Tennis Training Court: backdrop and light-blue bars

On the Get a Grip court mod "Love Tennis Training Crt" (gag_c17_shadows), tall light-blue bars stood over the court
and hid the view of play, and the space backdrop behind the globe could not be seen from the match camera. B948
finds what the bars are and fixes the backdrop so it wraps the view as on the PSP.

## What was checked
- Reproduced in HST with `--shot`: the match camera, the close (alternate) camera, the touch default, and the far-end
  view via HST_EYE. The bars showed beside the far window and at the near corners, and only a strip of stars showed
  above the globe. Shots are in `context/b948/run1/`.
- PSP reference: Get a Grip US in PPSSPP 1.20.4 under headless gamescope, set up as in B827 (scratch in
  `context/b948/ppsspp/`). The court load was patched to court 17 and Exhibition singles was played. Shots are in
  `context/b948/ppsspp/shots/`.
- On the PSP there is no light blue anywhere. The far window reads as dark teal between dark pillars, and everything
  beyond the room is dark.

## What the bars are
- They are not geometry. Variant shots with the glass walls, pillars, frames, windows and pipes hidden one at a time
  (`context/b948/run2/grid.png`) left the bars in place.
- They are the layout court's sky-blue clear colour, showing wherever the mod draws nothing. The additive glass walls
  brighten it where they lie over it.
- The space backdrop is a band in the sky model: a 12-sided ring 4.5 to 23 m up and 55 m out, with the texture fading
  to black at its top and bottom rows. HST keeps the sky centred on the eye, so the band hangs above the eye. It never
  fills the downward view through the far window or the gaps around the room.

## Change
- opentennis-mods commit 3578176 (pushed), `tools/psp2gltf/export_getagrip_courts.py`:
  - New `enclose_band` function, with `ENCLOSE` and `ENCLOSE_FAR` constants.
  - The court 17 band in sky.glb gets a mirrored copy under itself, plus black cones that close the top and bottom.
    The eye is then fully wrapped: space through the window, black everywhere else, as on the PSP.
  - The first try used the band's own size. It drew the nebula in front of the far wall, because HST draws the sky
    with the depth test and the band (about 52 m) sat nearer than the wall (about 59 m). See `context/b948/run3/pair.png`.
    The whole band is now scaled 5 times about the eye. From the eye it looks the same.
- Re-exported court 17 only. Only sky.glb changed; court.glb and gimmick.glb are byte-identical.
- mod.json `version` 3 → 4, by hand (published-mod rule).
- No change to the opentennis code. `crates/hst-base/src/court_mod.rs` needed none.

## After
- `context/b948/run4/pair.png` (before left, after right) covers the match, close and far-end views. The bars are gone
  in all three. The room is drawn in front of the backdrop. `context/b948/run4/crops.png` compares the far end of HST's
  close view, HST's match view and the PSP match view. HST's match camera far end now looks like the PSP's: a dark
  teal window between dark pillars. The close camera sees the nebula and the globe through the glass.

## Not verified / not 1:1
- The PSP never shows the globe from its match camera (it is higher and closer than HST's). So "space behind the
  globe" was matched by eye to what the PSP's backdrop is (a dark nebula band, black beyond), not to a PSP view of the
  globe. The band's mirrored copy below itself is ours, added so HST's lower camera sees space through the window too.
- In HST's match camera, the top corners of the room show a little whitish nebula through the additive side glass,
  where the PSP shows dark. It is a render-only difference, left as is.
- "Poles" was read as the light-blue bars, the only things over the court in any view. The dark structural pillars
  (the court's own walls, also on the PSP) were kept. If the person meant those, it is a follow-up.
- Installed copies from the mod store refresh only when the pack is re-uploaded. That was not done here, as in B827.
  Local installs that link the mods repo's `out/` folder already have it.
