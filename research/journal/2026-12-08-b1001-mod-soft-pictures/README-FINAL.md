# B1001 Main menu on Mali-G57 after soft pictures; court mods' photos into soft pictures

Problem: B999 made the main menu's backdrop cheaper (disc court photos as one soft picture instead of five offset copies over the sky). B1001 had two parts: measure the menu on the XT2575-1 (Mali-G57) at the Phone preset with HST_PASSES=1 / HST_FPS=1, and bring court mods' photos into the same soft-picture path, since they still drew the five copies.

Measurement: not done. The phone isn't attached (`adb devices` is empty) and it isn't reachable over Tailscale, so there is no Phone-preset frame time before or after. The conditional second step, idling the menu process's empty scene Camera3d while the menu is calm, was not done either: its condition ("graph+submit still well over 16 ms") can't be checked without the phone log. B999 measured that camera at ~0.05 ms on desktop, and idling it touches mode.rs warm/unwarm. Left for when a phone log shows the menu still slow.

Reproduced: no (for the phone slowness).

Court mods part (done):

- soft_backdrop.rs now keys soft pictures by source: a disc court (Src::Disc) or a court mod's own picture (Src::Mod, by the Menu::court_mods index).
- court_mods::load hands the decoded previews/court.png pixels to soft_backdrop::keep_mod_photos before upload. Only RGBA8 sRGB is accepted.
- A new mod list resets the mods' soft pictures. A mix made from the previous list's photo is not marked held (list counter).
- Mod pictures mix in their own pixels: the recipe's offsets and rows are in the picture's pixels. Disc photos stay in 568x256 disc units.
- Pictures are created as first mixed. Photos are shared (Arc), so mixing runs outside the lock.
- The Clubhouse backdrop (soft_photo accepts Tex::CourtMod) and the press-start splash (splash.rs court()) both use them: one opaque layer instead of sky bands plus five copies.

Before/after: a test run on main's code (temporarily restored, same scenario: a court mod with its own 64x36 picture, soft_photo asked, mix_asked run for 64 frames) failed. soft_photo stayed None ("court mod: still the five copies over the sky bands"). On the branch, court_mod_photo_mixes_into_a_soft_picture passes (one Tex::Soft picture at the mod's 64x36 pixels), and so does a_mix_of_the_last_mod_list_is_not_held_for_the_next. hst main_menu tests: 771 pass.

## Not verified / not 1:1

- Phone frame time before/after not measured: no XT2575-1 reachable (no adb device, not on Tailscale).
- Camera3d idling not done: its condition is unmeasured (see above).
- No on-screen check of a mod court's soft picture (desktop screenshot). Covered by unit tests only; the mixing math is B999's, unchanged.
- A court mod picture that isn't 8-bit RGBA sRGB after decoding (e.g. a 16-bit PNG) keeps the five copies.
- Menu is ours to design; no comparison to the original needed.
- Each court mod's picture is kept on the CPU for mixing (~0.9 MB for a 640x360 one, as much as its GPU copy); not measured on a phone with many mods.
