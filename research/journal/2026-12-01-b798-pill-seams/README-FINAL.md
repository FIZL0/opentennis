# B798 Menu pills: no seam, ever

## Cause

Every pill was cut from our pill sheet into three textured pieces (two ends and a middle). Boxes were cut into nine slices. `menu_art::pill_quads` and `box_quads` did the cutting, and five renderers used them.

Each piece's edges were placed and rounded to whole pixels on their own. The middle's right edge (`(x+e)+(w-2e)`) and the right end's left edge (`x+w-e`) come out of different float paths. On the main menu they may also take different pin branches in `widescreen::place`. At some window sizes and Menu Sizes they round apart and leave a 1 px gap that shows what is behind the pill. The user's photo of Gauntlet's "Try again" showed this.

The earlier fixes (whole-pixel snapping in 8f05478f, and B765's `put_snapped`) only made the split rarer.

## Fix

One module, `crates/hst-play/src/play/pill.rs`, now owns every pill and rounded box.

- **Menus** (`main_menu` `Draw::pill_at`, `Draw::box3`, and the new `Draw::disc` for round face frames, plus the umpire mod faces): each layer (rim, ring, fill) is one rounded Solid quad, using the UI's own rounded corners. Geometry comes from `pill::pill_layers` and `pill::box_layers`. Box rim and ring are outlines, and half a sheet px of overlap is kept. There is one piece per layer, so nothing is split. In `render.rs`, a rounded quad is no longer treated as an edge-bleeding wall.
- **Opaque textured boards** (pause dialog in `menu.rs`, end screen in `match_stats/next.rs`, ceremony name plate, in-match team banners in `panel.rs`): these can only draw textured rectangles, and their pills are opaque. They use `pill::pill_pieces` and `pill::box_pieces`. The end pieces overlap the middle by 0.5 units, and their texture carries on into the middle's straight columns at the end's own scale. Whatever each edge rounds to, the middle's pixels cover it. `panel.rs` rounds pieces outwards to whole units (`whole_units`), since its quads are integer.
- The old `pill_quads`, `pill_slices` and `box_quads` are deleted from `menu_art.rs`.

## Guards

Tests in `pill.rs`:

- `pill_seams`, `box_seams` and `whole_seams` render pills and boxes on the CPU at fractional widths, heights and positions. They cover window widths 640 to 3840, including iPhone 2532 and 2556, 1366 and 1179. Each is run at Menu Size 0.75, 1 and 1.25, with three sub-pixel offsets. Every piece is placed the way the boards place it: percent of view, each edge snapped on its own, plus 1e-3 px of adversarial jitter. The tests fail on any pixel column or row that differs from both neighbours.
- `pill_seams` also shows that the old abutting cut does seam under the same check.
- `pills_only_from_here` scans `crates/hst/src/play/**` and `crates/hst-play/src/play/**`. It fails if pill or box pieces are used outside the four allowlisted opaque renderers, if anyone cuts the sheet by hand (`pill_quads`, `box_quads`, `pill_slices`), or if a `main_menu` file draws `Tex::Pill`.
- The hst test `menu_pills_are_whole_quads` checks that `pill_at`, `box3` and `disc` emit single rounded quads.

All of these run in under a second.

## Shots

Files are in `context/b798/run1` and `context/b798/run2`. Contact sheets are `context/b798/sheet*.png`.

Each screen was shot at 1280×720 (16:9), 960×720 (4:3), 1680×720 (21:9) and 844×390 (phone):

- Gauntlet run-over
- Main menu, with its update popup box
- Mode list
- Character select and confirm
- Online lobby
- End screen (stats and Rematch pills)

Result: no seams at any size. Pills keep round ends at all sizes. A phone zoom of the Gauntlet buttons is clean.

## Not verified / not 1:1

- **Menu pills shape**: menu pills now use the UI's rounded-corner shape, not the stretched sheet texture. Ends are true half circles in screen pixels. The old ends were stretched by the 640×448 units' aspect. The soft edge comes from the UI's own antialiasing. It looks the same by eye in the shots. The front end does not have to match the original (PLAN.md).
- **Textured board pills**: where an end overlaps the middle, the 1 px soft top and bottom edge is blended twice over about half a unit. That gives a slightly darker antialiased pixel there. The test allows it (under 0.25). It is invisible in the shots.
- **Minimum width for textured pieces**: a textured pill must be at least h + 1 wide, because a narrower one has no middle to overlap. All board pills are far wider. Discs and narrow pills only exist in the menus, which use whole quads.
- **Pause dialog** (in-match pause `menu.rs` pills and box) was not shot. It uses the same pieces and test as the end screen.
- **Devices**: not checked on a real iPhone or Android device. Phone size was checked as an 844×390 desktop window.

## Spec review
A fresh review raised: two forms (whole quads for menus, overlapping pieces for the textured boards) where the brief asks for "one" draw; the test models placement, not Bevy; the guard matches by name; the render.rs bleed rule and the banner end widths (12 → 13) changed; overlapped pieces would darken if drawn translucent. Kept as is: the boards can only draw textured rectangles, so they can't use rounded quads, and both forms live in the one `pill` module. The bleed rule had to change so rounded quads stop bleeding to the window edge. The 13-wide ends are the overlap. Every board pill and box is drawn at alpha 128 (the fades are black overlays drawn on top), so the overlap never darkens.
