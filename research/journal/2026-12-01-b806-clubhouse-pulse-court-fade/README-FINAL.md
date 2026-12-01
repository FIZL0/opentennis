# B806 Clubhouse menu: the hovered tile pulses, and the backdrop cross-fades between courts

**Result: done.** The Clubhouse's chosen tile now breathes like the list menu's chosen row. The backdrop cycles through
the courts with a cross-fade and no hard cut.

## Background found
- The list menu's chosen row "breathes": its scale goes 1 + 0.025·sin(3t) about its centre (`Draw::scale_since`). Its
  quads are marked Ambient through `home::breathing`, so the idle frame-rate logic does not count the motion as activity
  (commit 8312dd94).
- The Clubhouse tile (F22/F25) had only a fixed 8-unit grow, and a gold rim whose alpha pulses between 70 and 100. That
  reads as no pulse.

## History
- The Clubhouse tile never had a scale pulse. F22 (45639c88) put a hopping/rocking ball icon over the chosen tile. F25
  (3f34547e) removed it on purpose ("calmer tiles"). The gold rim's glow (alpha 70–100) stayed, but it reads as no pulse.
- So the scale breath here is the list menu's (8312dd94) brought to the tile. The F22 ball is not coming back; F25 stands.

## Tile pulse (`crates/hst/src/play/main_menu/clubhouse.rs`)
- The chosen tile and its gold rim breathe by the same 2.5 % about the tile's centre (`fn breath`).
- The words stay put on the resting box, as F25 decided.
- The tile is marked Ambient like the list's row. `home::breathing` is now `pub(super)` for this.

## Backdrop cross-fade (`clubhouse.rs`)
- `fn backdrop_courts` lists the stock courts in the court strip's order, starting from court 3 (the photo the menu
  always showed). Then it adds the loaded court mods (`court_mods::values`). In a vanilla online room, mods are hidden.
- `fn backdrop_mix(t, n)`: each court holds for 30 s (`BACKDROP_HOLD`). During the last 8 s (`BACKDROP_FADE` = 8.0),
  the next court fades in over the current one (opacity 0 to 1 in 4 s). Then the old court fades out underneath (1 to 0
  in 4 s). The 8 s is deliberate: the spec review called a 2+2 s fade too quick for "a slow fade". The fade ends at the
  30 s mark either way. So there is never a hard cut, and the picture never dips through the sky. The cycle wraps round.
- The clock is the menu's own clock (seconds since the menu started).
- `HST_CLUB_RAW` debug path: it multiplies the picture's own alpha by the fade. With one court up, nothing changes.

## Tests
- `clubhouse` `backdrop_cross_fades`: the court changes every half minute; opacities are continuous when sampled at
  120 Hz; some court is always fully up. The list starts at court 3 and has 11 stock courts.
- Mod courts: a unit test loads two court mods and checks they join the walk after the eleven stock courts.
- `clubhouse` `chosen_tile_breathes`.

## Screenshots
Run with `HST_CLUB_HOUR=12 HST_MENU=main`. `HST_KEYS` held only `shot=` commands at 3 s, 3.4 s and 34 s, with no key
presses. The images are in `context/b806/` (`a.png`, `b.png`, `c.png`; not copied here).
- 3 s and 34 s show different courts (a city court, then a tree-lined court).
- 3.0 s and 3.4 s differ in about 9k pixels, from the tile breath and the pan.
- Oddity, not looked into (outside this task): in the 34 s shot the highlight sat on Online rather than Continue, though
  no key presses were sent. Most likely the desktop mouse pointer was hovering over the floating shot window: shot runs
  ignore keys and pads, but pointer hover still picks a tile. Not confirmed.

## Not verified / not 1:1
- The 8 s fade length (4 s in, 4 s out) and the 2.5 % breath are our choice. The front-end is ours to design, and there is
  no original to match.
- The shots were taken with the earlier 4 s fade. The court change at 34 s still holds, since the fade ends at 30 s either
  way. The 8 s fade has not been shot.
- The mod-court part of the cycle was not shot: this worktree's data has no court mods loaded. A unit test covers the
  code path only.
- The tile scale change was checked by pixel diff and by the unit test. The tile itself was not measured in the shots.
