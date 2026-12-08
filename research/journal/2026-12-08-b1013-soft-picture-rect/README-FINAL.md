# B1013 — soft picture rect scale (iPhone start screen)

Build f764a23, iPhone 15 Pro. The start screen's soft court photo covered only the left half of the screen, and its
lower half was smeared into vertical streaks. User screenshot: context/notes/uploads/20261208-144351-IMG_2864.PNG.

## Cause

Not Metal and not row pitch. The soft pictures (B999, `crates/hst/src/play/main_menu/soft_backdrop.rs`) are built at
the court photo's own pixel size. With a texture pack, that photo is the pack's PNG. On phones every pack texture is
halved until it fits 512 px (`hst_base::textures::max_side`, B538), so a 2272×1024 photo became 284×128.

The quad that draws the soft picture asks for its source rect in the disc photo's units (568×256). The raw photo
gets that rect scaled to the replacement's size by `textures::ui_rects`, but the soft picture was never registered
for that scaling. The rect therefore asked for twice the picture: UVs ran past 1, the picture covered the left half,
and clamped edge rows smeared the bottom. On desktop with the full-size pack the mismatch ran the other way (rect
covered 1/4 of the picture, so it looked zoomed in).

## Fix

When `mix_asked` stores a soft picture, it registers the picture's scale (picture size / recipe units) with
`hst_base::textures::ours`. `ui_rects` then scales the rect the same way it scales the photo's. Court mod pictures
(rect already in their own pixels) get scale 1. The Clubhouse main-menu backdrop uses the same soft pictures, so it
is fixed too.

## Check

- Test `a_soft_pictures_rect_scales_to_its_size`: scale 0.5 for a halved pack photo, 4 for the full HD one, 1 for the
  disc photo and for a court mod's picture. `tools/check.sh -p hst soft_backdrop`: 6 passed.
- Desktop proxy for the phone: `HST_TEXTURE_MAX=512` with the hst_hd pack, `tools/shot.sh` start screen at 2622×1206.
  Before: context/b1013/before-phone.png (shows the reported picture). After: context/b1013/after-phone.png fills the
  screen. Full-size pack (`HST_TEXTURE_MAX=0`): context/b1013/after-desktop-hd.png fills the screen.

## Not verified / not 1:1

- Not run on a real iPhone. The desktop run with the phone's 512 px cap and the same pack stands in; the person
  should check the real device.
- No before-shot on desktop with the full-size pack, so the "zoomed in on desktop" side is reasoned from the code,
  not seen.
- Front-end: no bit-exact proof needed.

## Side note

This slot's `target/release/build` had 61 empty build-script `out` dirs (release build failed with a missing
private.rs). I moved that build dir aside to force the build scripts to re-run.
