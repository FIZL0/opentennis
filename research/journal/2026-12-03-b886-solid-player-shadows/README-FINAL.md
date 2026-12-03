# B886 — Solid player shadows: the shadow fill had holes where the shirt and hair were lighter

On Shadows High and Shadows Original (B871), the players' shadows showed the shirt folds, hair and body detail as
lighter patches instead of one solid dark shape. B886 finds the cause and fixes it in the GS material shader (what the players draw into their shadow pictures).

## What was checked
- The user's report is `context/notes/uploads/20261203-155023-image.png`.
- A/B on court 3, all-CPU doubles, Shadows High, `HST_WEATHER=0`, fixed camera `HST_EYE` near the near server at
  3.5 s, with `--shot`. `context/b886/before-after.png`: left before, right after. Before, the hair and body
  shadow has light patches. After, the shadow is solid. The racket strings still show as a mesh of holes.
- `context/b886/c6.png` is a wide view with the solid shadows.
- `tools/check.sh -p hst-base shadow` passes (10 tests).

## What was found
- The player's shadow picture counts a texel as shadow only where the drawn alpha is over 1/16 (`covered()` in
  `players.wesl`).
- Player materials write their GS alpha there, not coverage. HIGHLIGHT2 writes the texture alpha. MODULATE writes
  texture times vertex alpha. The vertex alpha holds the highlight, so it varies with the lighting.
- Opaque draws have no blend, so that alpha landed in the picture unchanged. Lit parts came out lighter than the
  shadow threshold.

## Change
- `crates/hst-base/src/gs.rs`: `specialize` pushes a `GS_OPAQUE` fragment shader def for unblended draws.
- `crates/hst-base/src/gs.wesl`: for those draws, the fragment writes alpha 1 after the alpha test.
- Alpha-tested cut-outs (racket strings) still discard, so they still let light through.
- No blend reads the scene's destination alpha, and the inspect previews only need alpha >= 0, so nothing else
  changes.
- `players.rs` and `players.wesl` are unchanged.

## Not verified / not 1:1
- No PCSX2 side-by-side of the same serve. Rendering only has to look right. The shadow shape is B871's and is
  unchanged here; only its fill is.
- Blended player parts (e.g. swing trails, blended cloth) still put their partial alpha in the picture as before.
  This task does not change them.
