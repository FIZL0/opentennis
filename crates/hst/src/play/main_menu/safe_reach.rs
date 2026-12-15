//! B924: what the menus' layout knows of the window around their view, in the centred 640×448 space (`Grid`): the
//! window's edges, past the view by the device's safe area and the Safe Area setting's margin (a backdrop fills it, so
//! only the UI moves in), and on a touch screen where the on-screen pad's shoulder row ends and its face buttons start
//! (the Clubhouse's toggle, pills and header keep clear of them, so nothing shows twice or overlaps).
//! F135: the menus with no match on put the pad away (`touch_pad::tucked`), so there it keeps no room for it.

use bevy::prelude::*;

/// The window and the touch pad around a menu's view, in 640×448 units (`Grid::view`'s space). None of it outside a
/// window (the tests' grids): the view is all there is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Reach {
    /// The window's left, top, right and bottom edges.
    pub(super) window: Option<[f32; 4]>,
    /// The bottom of the touch pad's shoulder row along the top (the pad is landscape only, B1004); None while the row
    /// isn't drawn (B1031: never on the main menus, which take taps), so nothing moves down for it.
    pub(super) row: Option<f32>,
    /// The face buttons' left edge.
    pub(super) face_left: Option<f32>,
    /// B952: the boxes (left, top, right, bottom) round the face buttons and round the menus' fixed stick: the online
    /// lobby's cards, strip and Start keep between them on a screen on its side.
    pub(super) face: Option<[f32; 4]>,
    pub(super) stick: Option<[f32; 4]>,
}

impl Reach {
    /// On a `size` window whose view (logical px) is `view` and whose 640×448 screen covers `share` of its width and
    /// `vshare` of its height (`widescreen::menu_shares`); `row` the box round the pad's shoulder row and `face_left`
    /// its face buttons' left edge, logical px.
    pub(super) fn of(size: Vec2, view: Rect, share: f32, vshare: f32, row: Option<Rect>, face_left: Option<f32>) -> Reach {
        let (vw, vh) = (view.width().max(1e-3), view.height().max(1e-3));
        // as `widescreen::place` / `vplace_in` put a `Centre` quad, backwards
        let x = |px: f32| ((px - view.min.x) / vw * 100.0 - 50.0 * (1.0 - share)) * 6.4 / share;
        let y = |py: f32| ((py - view.min.y) / vh * 100.0 - 50.0 * (1.0 - vshare)) * 4.48 / vshare;
        Reach {
            window: Some([x(0.0), y(0.0), x(size.x), y(size.y)]),
            row: row.map(|r| y(r.max.y)),
            face_left: face_left.map(x),
            ..Default::default()
        }
    }

    /// B952: with the touch pad's face buttons' and stick's boxes (`touch_pad::pad_zones`, logical px) on the same
    /// window and view as `of`.
    pub(super) fn with_pad(self, view: Rect, share: f32, vshare: f32, face: Rect, stick: Rect) -> Reach {
        let (vw, vh) = (view.width().max(1e-3), view.height().max(1e-3));
        let x = |px: f32| ((px - view.min.x) / vw * 100.0 - 50.0 * (1.0 - share)) * 6.4 / share;
        let y = |py: f32| ((py - view.min.y) / vh * 100.0 - 50.0 * (1.0 - vshare)) * 4.48 / vshare;
        let unit = |r: Rect| [x(r.min.x), y(r.min.y), x(r.max.x), y(r.max.y)];
        Reach { face: Some(unit(face)), stick: Some(unit(stick)), ..self }
    }

    /// `rect` (left, top, right, bottom) out to the window's edges where it reaches them.
    pub(super) fn out_to_window(&self, [l, t, r, b]: [f32; 4]) -> [f32; 4] {
        match self.window {
            Some([wl, wt, wr, wb]) => [l.min(wl), t.min(wt), r.max(wr), b.max(wb)],
            None => [l, t, r, b],
        }
    }
}

impl super::Menu {
    /// The Clubhouse's room: the view, below the touch pad's shoulder row where there is one.
    pub(super) fn club_view(&self) -> [f32; 4] {
        let [l, t, r, b] = self.grid.view;
        [l, self.grid.reach.row.map_or(t, |row| t.max(row)), r, b]
    }
}

/// The `Reach` of the primary window at the menus' scale `k` (`Settings::apply_menu_scale_on`).
pub(super) fn of_window(w: &Window, k: f32) -> Reach {
    use super::super::widescreen;
    let size = Vec2::new(w.width(), w.height());
    let (share, vshare) = widescreen::menu_shares(widescreen::aspect(w), k);
    let row = super::super::touch_pad::row_box(size);
    let view = widescreen::view(size);
    let reach = Reach::of(size, view, share, vshare, row, super::super::touch_pad::face_left(size));
    match super::super::touch_pad::zones(size) {
        Some([_, face, stick]) => reach.with_pad(view, share, vshare, face, stick),
        None => reach,
    }
}

/// B936b: the menus' grid on a `size` window (logical px) with the touch pad on at Menu Size `k`, the device's
/// safe-area insets `safe` (left, top, right, bottom) round the view, as `of_window` lays it out on a phone: the tests'
/// phone on its side (the pad is landscape only, B1004).
#[cfg(test)]
pub(super) fn touch_grid(size: Vec2, safe: [f32; 4], k: f32) -> super::Grid {
    let view = Rect::new(safe[0], safe[1], size.x - safe[2], size.y - safe[3]);
    let aspect = view.width() / view.height();
    let (share, vshare) = super::super::widescreen::menu_shares(aspect, k);
    let (row, face) = super::super::touch_pad::pad_edges(size, safe);
    let [_, face_box, stick] = super::super::touch_pad::pad_zones(size, safe);
    let reach = Reach::of(size, view, share, vshare, Some(row), Some(face)).with_pad(view, share, vshare, face_box, stick);
    super::Grid { reach, ..super::Grid::fit_at(aspect, k) }
}

/// Whether a quad at `dst` (left, top, width, height) is drawn out past the view to the window, as the Clubhouse's
/// backdrop (`Reach::out_to_window`): across the whole window one way and past the view. The HUD's camera draws only
/// the view; such a quad is copied onto the whole window under the UI (`widescreen::Bleed`), so the safe area's strips
/// and the margin show it. A panel only part way out (sliding in, half off a side) isn't. `grid_view` is `Grid::view`
/// (its foot 16 units above the view's for the legend strip); no window (the tests' grids), nothing is.
pub(super) fn past_view([x, y, w, h]: [f32; 4], [l, t, r, b]: [f32; 4], window: Option<[f32; 4]>) -> bool {
    const ON: f32 = 0.5;
    let Some([wl, wt, wr, wb]) = window else { return false };
    let b = b + 16.0;
    let across = x <= wl + ON && x + w >= wr - ON;
    let down = y <= wt + ON && y + h >= wb - ON;
    let past = x < l - ON || y < t - ON || x + w > r + ON || y + h > b + ON;
    (across || down) && past
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_and_pad_in_menu_units() {
        // a phone on its side (874×402), its view 62 px in at the sides and 21 up from the bottom, the 4:3 screen as
        // tall as the view: 640 units across it (381 × 4/3 px), 448 down (381 px)
        let (size, view) = (Vec2::new(874.0, 402.0), Rect::new(62.0, 0.0, 812.0, 381.0));
        let a = view.width() / view.height();
        let (share, vshare) = (4.0 / 3.0 / a, 1.0);
        let r = Reach::of(size, view, share, vshare, Some(Rect::new(80.0, 15.0, 790.0, 50.0)), Some(700.0));
        let (ux, uy) = (381.0 / 480.0, 381.0 / 448.0);
        let ex = (640.0 / share - 640.0) / 2.0;
        let [wl, wt, wr, wb] = r.window.unwrap();
        let close = |a: f32, b: f32| (a - b).abs() < 1e-2;
        assert!(close(wl, -ex - 62.0 / ux) && close(wt, 0.0) && close(wr, 640.0 + ex + 62.0 / ux) && close(wb, 448.0 + 21.0 / uy), "{r:?}");
        assert!(close(r.row.unwrap(), 50.0 / uy) && close(r.face_left.unwrap(), -ex + (700.0 - 62.0) / ux), "{r:?}");
        // a rect inside the view runs out to the window's edges; nothing moves without a window
        assert_eq!(r.out_to_window([0.0, 10.0, 640.0, 400.0]), [wl, wt, wr, wb]);
        assert_eq!(Reach::default().out_to_window([0.0, 10.0, 640.0, 400.0]), [0.0, 10.0, 640.0, 400.0]);
    }

    #[test]
    fn upright_window_keeps_the_row_along_the_top() {
        // B1006: the touch pad is landscape only (B1004), its shoulder row along the top on any window, so an upright
        // one's reach has that row too, and nothing of a pad low on the screen
        let g = touch_grid(Vec2::new(402.0, 874.0), [0.0, 62.0, 0.0, 34.0], 1.0);
        let row = g.reach.row.expect("upright: the shoulder row along the top");
        assert!(row < 224.0, "{:?}", g.reach);
    }

    #[test]
    fn past_the_view() {
        let (v, win) = ([-50.0, 0.0, 690.0, 432.0], Some([-90.0, 0.0, 730.0, 470.0]));
        // a sky band across the window, a photo down it: copied out
        assert!(past_view([-90.0, 100.0, 820.0, 4.0], v, win));
        assert!(past_view([-40.0, 0.0, 300.0, 470.0], v, win));
        // a wall just on the view's edges, a card inside it, a card half off one side, a full-height panel sliding in
        // part way: not
        assert!(!past_view([-50.0, 0.0, 740.0, 448.0], v, win));
        assert!(!past_view([100.0, 100.0, 200.0, 50.0], v, win));
        assert!(!past_view([600.0, 100.0, 200.0, 50.0], v, win));
        assert!(!past_view([-70.0, 0.0, 740.0, 448.0], v, win));
        // without a window nothing is
        assert!(!past_view([-90.0, 100.0, 820.0, 4.0], v, None));
    }
}
