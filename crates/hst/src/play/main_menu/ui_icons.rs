//! F131: the menu's UI icons: simple single-colour white shapes (a tennis match's crossed rackets, a trophy, a gear …)
//! drawn once with tiny_skia into one atlas (`Tex::UiIcons`), tinted and faded where they're drawn: translucent white
//! on the Clubhouse tiles, white or ink beside the top bar's pill labels.

use super::*;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// One icon's square cell in the atlas (px), and the cells across a row.
const CELL: u32 = 128;
const COLS: u32 = 6;

/// The icons, in atlas order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum UiIcon {
    Match,
    Tournament,
    Challenge,
    Gauntlet,
    Daily,
    Continue,
    FindLobby,
    Mods,
    Update,
    Settings,
    Profile,
    Online,
    Donate,
    Quit,
    CopyLink,
    Favorite,
    Voice,
    Costume,
    Lock,
    Globe,
}

impl UiIcon {
    pub(super) const ALL: [UiIcon; 20] = [
        UiIcon::Match,
        UiIcon::Tournament,
        UiIcon::Challenge,
        UiIcon::Gauntlet,
        UiIcon::Daily,
        UiIcon::Continue,
        UiIcon::FindLobby,
        UiIcon::Mods,
        UiIcon::Update,
        UiIcon::Settings,
        UiIcon::Profile,
        UiIcon::Online,
        UiIcon::Donate,
        UiIcon::Quit,
        UiIcon::CopyLink,
        UiIcon::Favorite,
        UiIcon::Voice,
        UiIcon::Costume,
        UiIcon::Lock,
        UiIcon::Globe,
    ];

    /// Its cell in the atlas (px): `[x, y, w, h]`.
    pub(super) fn src(self) -> [f32; 4] {
        let k = self as u32;
        [((k % COLS) * CELL) as f32, ((k / COLS) * CELL) as f32, CELL as f32, CELL as f32]
    }

    /// The icon a home row wears.
    pub(super) fn of(r: home::Row) -> UiIcon {
        use home::Row;
        match r {
            Row::Local => UiIcon::Match,
            Row::Tournament => UiIcon::Tournament,
            Row::Challenge => UiIcon::Challenge,
            Row::Gauntlet => UiIcon::Gauntlet,
            Row::Daily => UiIcon::Daily,
            Row::Continue => UiIcon::Continue,
            Row::FindLobby => UiIcon::FindLobby,
            Row::Mods | Row::ModUpdates => UiIcon::Mods,
            Row::Update => UiIcon::Update,
            Row::Settings => UiIcon::Settings,
            Row::Profile => UiIcon::Profile,
            Row::Online | Row::Switch => UiIcon::Online,
            Row::Extras => UiIcon::Donate,
            Row::Quit => UiIcon::Quit,
            Row::JoinCode => UiIcon::CopyLink,
        }
    }
}

/// The atlas's image (`Tex::UiIcons`).
#[derive(Resource)]
pub(super) struct UiIconArt(pub Handle<Image>);

/// Startup: draws the atlas and keeps it.
pub(super) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let p = atlas();
    let (w, h) = (p.width(), p.height());
    let img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, straight(p), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    // each cell shrinks on its own: an icon drawn small (a pill's) stays crisp and never takes in its neighbour
    let img = hst_base::mips::with_glyph_mips(img, hst_base::mips::levels_to_1x(CELL as f32 / 12.0), CELL, 1.0);
    commands.insert_resource(UiIconArt(images.add(img)));
}

impl Draw<'_> {
    /// `icon` filling the square `[x, y, s, s]` in `rgb` at `alpha` (128 opaque).
    pub(super) fn ui_icon(&mut self, icon: UiIcon, [x, y, s]: [f32; 3], rgb: [f32; 3], alpha: f32) {
        self.q(Tex::UiIcons, icon.src(), [x, y, s, s], rgb, alpha);
    }

    /// F132: `icon` and `words` (`size` high) side by side, centred as one on the pill `[x, y, w, h]` with `pad` clear
    /// at each end, both in `rgb`; the words squeeze across when it's short of room, the icon keeps its size.
    pub(super) fn icon_label(&mut self, icon: UiIcon, words: &str, [x, y, w, h]: [f32; 4], size: f32, pad: f32, rgb: [f32; 3]) {
        let side = icon_side(size, h);
        let gap = side * 0.35;
        let ww = self.width(words, size).min((w - 2.0 * pad - side - gap).max(1.0));
        let x0 = x + (w - side - gap - ww) / 2.0;
        self.ui_icon(icon, [x0, y + (h - side) / 2.0, side], rgb, 128.0);
        super::left(self, words, x0 + side + gap, y + (h - size) / 2.0, size, ww, rgb);
    }
}

/// F132: the side of a pill's icon beside words `size` high on a pill `h` tall, and the room it and its gap take.
pub(super) fn icon_side(size: f32, h: f32) -> f32 {
    (size * 1.2).min(h - 6.0).max(1.0)
}

/// F132: how wide `icon_label`'s icon and gap are beside words `size` high on a pill `h` tall.
pub(super) fn icon_room(size: f32, h: f32) -> f32 {
    icon_side(size, h) * 1.35
}

/// Pixmap's premultiplied pixels as straight alpha.
fn straight(p: Pixmap) -> Vec<u8> {
    let mut data = p.take();
    for px in data.as_chunks_mut::<4>().0 {
        if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(px[0], px[1], px[2], px[3]) {
            let c = c.demultiply();
            *px = [c.red(), c.green(), c.blue(), c.alpha()];
        }
    }
    data
}

/// Every icon, white, each in its cell.
pub(super) fn atlas() -> Pixmap {
    let n = UiIcon::ALL.len() as u32;
    let mut p = Pixmap::new(COLS * CELL, n.div_ceil(COLS) * CELL).expect("ui icon atlas");
    for icon in UiIcon::ALL {
        let [x, y, ..] = icon.src();
        // each icon is drawn on a 100-unit square
        let mut pen = Pen { p: &mut p, t: Transform::from_scale(CELL as f32 / 100.0, CELL as f32 / 100.0).post_translate(x, y) };
        paint(&mut pen, icon);
    }
    p
}

/// Draws into one cell: white fills and strokes, and cuts (clears) through what's there.
struct Pen<'a> {
    p: &'a mut Pixmap,
    t: Transform,
}

impl Pen<'_> {
    fn ink(clear: bool) -> Paint<'static> {
        let mut paint = Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        paint.anti_alias = true;
        if clear {
            paint.blend_mode = tiny_skia::BlendMode::Clear;
        }
        paint
    }

    fn fill_in(&mut self, pb: PathBuilder, t: Transform, clear: bool) {
        if let Some(path) = pb.finish() {
            self.p.fill_path(&path, &Self::ink(clear), FillRule::EvenOdd, self.t.pre_concat(t), None);
        }
    }

    fn fill(&mut self, pb: PathBuilder) {
        self.fill_in(pb, Transform::identity(), false);
    }

    fn cut(&mut self, pb: PathBuilder) {
        self.fill_in(pb, Transform::identity(), true);
    }

    fn stroke_in(&mut self, pb: PathBuilder, width: f32, t: Transform, clear: bool) {
        if let Some(path) = pb.finish() {
            let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
            self.p.stroke_path(&path, &Self::ink(clear), &stroke, self.t.pre_concat(t), None);
        }
    }

    fn stroke(&mut self, pb: PathBuilder, width: f32) {
        self.stroke_in(pb, width, Transform::identity(), false);
    }
}

/// A path through `pts`, closed if `close`.
fn poly(pts: &[(f32, f32)], close: bool) -> PathBuilder {
    let mut pb = PathBuilder::new();
    for (i, &(x, y)) in pts.iter().enumerate() {
        if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) }
    }
    if close {
        pb.close();
    }
    pb
}

fn circle(cx: f32, cy: f32, r: f32) -> PathBuilder {
    let mut pb = PathBuilder::new();
    pb.push_circle(cx, cy, r);
    pb
}

fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> PathBuilder {
    let mut pb = PathBuilder::new();
    if let Some(r) = tiny_skia::Rect::from_xywh(cx - rx, cy - ry, 2.0 * rx, 2.0 * ry) {
        pb.push_oval(r);
    }
    pb
}

/// An arc round (`cx`, `cy`) from angle `a0` to `a1` (degrees, clockwise from +x on a y-down square).
fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> PathBuilder {
    const STEPS: usize = 32;
    let pts: Vec<(f32, f32)> = (0..=STEPS)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / STEPS as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    poly(&pts, false)
}

/// A rounded rectangle.
fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> PathBuilder {
    const K: f32 = 0.5523;
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + r * K, y, x + w, y + r - r * K, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + r * K, x + w - r + r * K, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - r * K, y + h, x, y + h - r + r * K, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - r * K, x + r - r * K, y, x + r, y);
    pb.close();
    pb
}

/// A `points`-pointed star round (`cx`, `cy`), a point straight up.
fn star(cx: f32, cy: f32, outer: f32, inner: f32, points: usize) -> PathBuilder {
    let pts: Vec<(f32, f32)> = (0..2 * points)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            let a = (-90.0 + 180.0 * i as f32 / points as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    poly(&pts, true)
}

fn paint(pen: &mut Pen, icon: UiIcon) {
    match icon {
        // two rackets crossed at the handles, a ball over them
        UiIcon::Match => {
            for turn in [-36.0f32, 36.0] {
                let t = Transform::from_translate(50.0, 64.0).pre_rotate(turn);
                pen.stroke_in(oval(0.0, -34.0, 14.0, 18.0), 6.0, t, false);
                // strings
                pen.stroke_in(poly(&[(0.0, -50.0), (0.0, -18.0)], false), 2.5, t, false);
                pen.stroke_in(poly(&[(-12.0, -34.0), (12.0, -34.0)], false), 2.5, t, false);
                pen.stroke_in(poly(&[(0.0, -16.0), (0.0, 30.0)], false), 7.0, t, false);
            }
            pen.fill(circle(50.0, 13.0, 8.0));
        }
        // a cup on a stem and base, a handle each side
        UiIcon::Tournament => {
            let mut cup = PathBuilder::new();
            cup.move_to(26.0, 10.0);
            cup.line_to(74.0, 10.0);
            cup.line_to(74.0, 30.0);
            cup.cubic_to(74.0, 46.0, 63.0, 58.0, 50.0, 58.0);
            cup.cubic_to(37.0, 58.0, 26.0, 46.0, 26.0, 30.0);
            cup.close();
            pen.fill(cup);
            let mut handles = PathBuilder::new();
            handles.move_to(27.0, 18.0);
            handles.cubic_to(10.0, 18.0, 10.0, 42.0, 31.0, 44.0);
            handles.move_to(73.0, 18.0);
            handles.cubic_to(90.0, 18.0, 90.0, 42.0, 69.0, 44.0);
            pen.stroke(handles, 6.0);
            pen.fill(rrect(44.0, 56.0, 12.0, 18.0, 2.0));
            pen.fill(rrect(32.0, 72.0, 36.0, 8.0, 2.0));
            pen.fill(rrect(26.0, 82.0, 48.0, 10.0, 3.0));
        }
        // a ribbon over a medal with a star in it
        UiIcon::Challenge => {
            pen.fill(poly(&[(24.0, 4.0), (40.0, 4.0), (58.0, 40.0), (46.0, 44.0)], true));
            pen.fill(poly(&[(76.0, 4.0), (60.0, 4.0), (42.0, 40.0), (54.0, 44.0)], true));
            pen.cut(circle(50.0, 66.0, 31.0));
            pen.stroke(circle(50.0, 66.0, 25.0), 6.0);
            pen.fill(circle(50.0, 66.0, 17.0));
            pen.cut(star(50.0, 67.0, 11.0, 4.6, 5));
        }
        // a flame, a smaller one cut out of its foot
        UiIcon::Gauntlet => {
            let mut f = PathBuilder::new();
            f.move_to(52.0, 4.0);
            f.cubic_to(60.0, 22.0, 80.0, 34.0, 80.0, 60.0);
            f.cubic_to(80.0, 80.0, 66.0, 95.0, 50.0, 95.0);
            f.cubic_to(34.0, 95.0, 20.0, 80.0, 20.0, 60.0);
            f.cubic_to(20.0, 46.0, 28.0, 36.0, 35.0, 28.0);
            f.cubic_to(35.0, 40.0, 39.0, 47.0, 45.0, 50.0);
            f.cubic_to(42.0, 34.0, 46.0, 18.0, 52.0, 4.0);
            f.close();
            pen.fill(f);
            let mut c = PathBuilder::new();
            c.move_to(50.0, 52.0);
            c.cubic_to(57.0, 61.0, 64.0, 68.0, 64.0, 76.0);
            c.cubic_to(64.0, 84.0, 58.0, 88.0, 50.0, 88.0);
            c.cubic_to(42.0, 88.0, 36.0, 84.0, 36.0, 76.0);
            c.cubic_to(36.0, 68.0, 43.0, 61.0, 50.0, 52.0);
            c.close();
            pen.cut(c);
        }
        // a calendar page: rings over the top, one day marked
        UiIcon::Daily => {
            pen.stroke(rrect(14.0, 18.0, 72.0, 70.0, 10.0), 7.0);
            pen.stroke(poly(&[(14.0, 36.0), (86.0, 36.0)], false), 6.0);
            pen.stroke(poly(&[(32.0, 8.0), (32.0, 24.0)], false), 7.0);
            pen.stroke(poly(&[(68.0, 8.0), (68.0, 24.0)], false), 7.0);
            pen.fill(circle(66.0, 64.0, 7.0));
        }
        // a play triangle over a bookmark
        UiIcon::Continue => {
            pen.fill(poly(&[(42.0, 10.0), (88.0, 10.0), (88.0, 92.0), (65.0, 74.0), (42.0, 92.0)], true));
            let tri = [(12.0, 20.0), (58.0, 51.0), (12.0, 82.0)];
            pen.stroke_in(poly(&tri, true), 12.0, Transform::identity(), true);
            let mut t = poly(&tri, true);
            t.close();
            pen.fill(t);
        }
        // a globe sending out signal waves
        UiIcon::FindLobby => {
            let (cx, cy, r) = (48.0, 52.0, 23.0);
            pen.stroke(circle(cx, cy, r), 5.0);
            pen.stroke(oval(cx, cy, 10.0, r), 4.0);
            pen.stroke(poly(&[(cx - r, cy), (cx + r, cy)], false), 4.0);
            pen.stroke(poly(&[(cx, cy - r), (cx, cy + r)], false), 4.0);
            pen.stroke(poly(&[(cx - 19.0, cy - 12.0), (cx + 19.0, cy - 12.0)], false), 4.0);
            pen.stroke(poly(&[(cx - 19.0, cy + 12.0), (cx + 19.0, cy + 12.0)], false), 4.0);
            for rr in [32.0, 41.0] {
                pen.stroke(arc(cx, cy, rr, -80.0, -10.0), 5.0);
                pen.stroke(arc(cx, cy, rr, 100.0, 170.0), 5.0);
            }
        }
        // a wrench, a sparkle by it
        UiIcon::Mods => {
            pen.stroke(poly(&[(24.0, 76.0), (60.0, 40.0)], false), 14.0);
            pen.fill(circle(66.0, 34.0, 19.0));
            // the jaw: open toward the top right
            let h = std::f32::consts::FRAC_1_SQRT_2;
            let (d, n) = ((h, -h), (h, h));
            let (cx, cy, half) = (66.0, 34.0, 6.5);
            pen.cut(poly(
                &[
                    (cx + n.0 * half, cy + n.1 * half),
                    (cx + n.0 * half + d.0 * 30.0, cy + n.1 * half + d.1 * 30.0),
                    (cx - n.0 * half + d.0 * 30.0, cy - n.1 * half + d.1 * 30.0),
                    (cx - n.0 * half, cy - n.1 * half),
                ],
                true,
            ));
            pen.cut(circle(cx, cy, half));
            pen.cut(circle(25.0, 75.0, 3.5));
            let mut s = PathBuilder::new();
            s.move_to(80.0, 60.0);
            s.quad_to(82.0, 74.0, 96.0, 76.0);
            s.quad_to(82.0, 78.0, 80.0, 92.0);
            s.quad_to(78.0, 78.0, 64.0, 76.0);
            s.quad_to(78.0, 74.0, 80.0, 60.0);
            s.close();
            pen.fill(s);
        }
        // an arrow down into a tray
        UiIcon::Update => {
            pen.stroke(poly(&[(50.0, 10.0), (50.0, 54.0)], false), 10.0);
            pen.fill(poly(&[(28.0, 44.0), (72.0, 44.0), (50.0, 70.0)], true));
            pen.stroke(poly(&[(16.0, 62.0), (16.0, 86.0), (84.0, 86.0), (84.0, 62.0)], false), 8.0);
        }
        // a gear: eight teeth round a ring
        UiIcon::Settings => {
            pen.fill(circle(50.0, 50.0, 31.0));
            for k in 0..8 {
                let t = Transform::from_translate(50.0, 50.0).pre_rotate(45.0 * k as f32);
                pen.fill_in(rrect(-9.0, -44.0, 18.0, 20.0, 3.0), t, false);
            }
            pen.cut(circle(50.0, 50.0, 13.0));
        }
        // a person's head and shoulders in a ring
        UiIcon::Profile => {
            pen.stroke(circle(50.0, 50.0, 41.0), 6.0);
            pen.fill(circle(50.0, 39.0, 15.0));
            let mut s = PathBuilder::new();
            s.move_to(23.0, 79.0);
            s.cubic_to(28.0, 65.0, 38.0, 60.0, 50.0, 60.0);
            s.cubic_to(62.0, 60.0, 72.0, 65.0, 77.0, 79.0);
            s.cubic_to(70.0, 86.0, 61.0, 90.0, 50.0, 90.0);
            s.cubic_to(39.0, 90.0, 30.0, 86.0, 23.0, 79.0);
            s.close();
            pen.fill(s);
        }
        // a wifi fan: a dot under three arcs
        UiIcon::Online => {
            pen.fill(circle(50.0, 82.0, 7.5));
            for r in [22.0, 38.0, 54.0] {
                pen.stroke(arc(50.0, 84.0, r, -135.0, -45.0), 8.0);
            }
        }
        UiIcon::Donate => {
            let mut h = PathBuilder::new();
            h.move_to(50.0, 90.0);
            h.cubic_to(20.0, 68.0, 6.0, 52.0, 6.0, 34.0);
            h.cubic_to(6.0, 20.0, 17.0, 10.0, 30.0, 10.0);
            h.cubic_to(39.0, 10.0, 46.0, 15.0, 50.0, 22.0);
            h.cubic_to(54.0, 15.0, 61.0, 10.0, 70.0, 10.0);
            h.cubic_to(83.0, 10.0, 94.0, 20.0, 94.0, 34.0);
            h.cubic_to(94.0, 52.0, 80.0, 68.0, 50.0, 90.0);
            h.close();
            pen.fill(h);
        }
        // an open door, an arrow out of it
        UiIcon::Quit => {
            pen.stroke(poly(&[(54.0, 30.0), (54.0, 10.0), (16.0, 10.0), (16.0, 90.0), (54.0, 90.0), (54.0, 70.0)], false), 6.0);
            pen.fill(poly(&[(16.0, 10.0), (42.0, 18.0), (42.0, 96.0), (16.0, 90.0)], true));
            pen.cut(circle(35.0, 56.0, 3.5));
            pen.stroke(poly(&[(56.0, 50.0), (90.0, 50.0)], false), 7.0);
            pen.stroke(poly(&[(76.0, 36.0), (90.0, 50.0), (76.0, 64.0)], false), 7.0);
        }
        // two chain links
        UiIcon::CopyLink => {
            let t = Transform::from_translate(50.0, 50.0).pre_rotate(45.0);
            pen.stroke_in(rrect(-13.0, -45.0, 26.0, 50.0, 13.0), 8.0, t, false);
            pen.stroke_in(rrect(-13.0, -5.0, 26.0, 50.0, 13.0), 8.0, t, false);
        }
        UiIcon::Favorite => {
            let s = star(50.0, 54.0, 46.0, 19.0, 5);
            pen.fill(s);
            // round the points a touch
            pen.stroke(star(50.0, 54.0, 44.0, 18.0, 5), 4.0);
        }
        // a speaker, two sound waves
        UiIcon::Voice => {
            pen.fill(poly(&[(10.0, 36.0), (28.0, 36.0), (52.0, 14.0), (52.0, 86.0), (28.0, 64.0), (10.0, 64.0)], true));
            pen.stroke(arc(52.0, 50.0, 18.0, -50.0, 50.0), 7.0);
            pen.stroke(arc(52.0, 50.0, 34.0, -55.0, 55.0), 7.0);
        }
        // a t-shirt outline
        UiIcon::Costume => {
            let mut s = PathBuilder::new();
            s.move_to(36.0, 14.0);
            s.cubic_to(40.0, 23.0, 60.0, 23.0, 64.0, 14.0);
            s.line_to(90.0, 27.0);
            s.line_to(81.0, 45.0);
            s.line_to(71.0, 40.0);
            s.line_to(71.0, 88.0);
            s.line_to(29.0, 88.0);
            s.line_to(29.0, 40.0);
            s.line_to(19.0, 45.0);
            s.line_to(10.0, 27.0);
            s.close();
            pen.stroke(s, 6.0);
            pen.stroke(poly(&[(29.0, 76.0), (71.0, 76.0)], false), 4.0);
        }
        // F132: a padlock: the shackle over a solid body with a keyhole
        UiIcon::Lock => {
            let mut sh = PathBuilder::new();
            sh.move_to(33.0, 46.0);
            sh.line_to(33.0, 32.0);
            sh.cubic_to(33.0, 8.0, 67.0, 8.0, 67.0, 32.0);
            sh.line_to(67.0, 46.0);
            pen.stroke(sh, 9.0);
            pen.fill(rrect(20.0, 44.0, 60.0, 44.0, 8.0));
            pen.cut(circle(50.0, 62.0, 6.0));
            pen.cut(rrect(47.0, 62.0, 6.0, 14.0, 2.0));
        }
        // F132: a globe: its rim, a meridian and two parallels
        UiIcon::Globe => {
            let (cx, cy, r) = (50.0, 50.0, 36.0);
            pen.stroke(circle(cx, cy, r), 6.0);
            pen.stroke(oval(cx, cy, 15.0, r), 5.0);
            pen.stroke(poly(&[(cx - r, cy), (cx + r, cy)], false), 5.0);
            pen.stroke(poly(&[(cx - 30.0, cy - 19.0), (cx + 30.0, cy - 19.0)], false), 4.5);
            pen.stroke(poly(&[(cx - 30.0, cy + 19.0), (cx + 30.0, cy + 19.0)], false), 4.5);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon is drawn in its own cell: white wherever it shows, a fair share of its cell covered, nothing on the
    /// cell's edge (so no level of the atlas bleeds one into the next).
    #[test]
    fn every_icon_draws_white_inside_its_cell() {
        let p = atlas();
        let w = p.width() as usize;
        let data = straight(p);
        for icon in UiIcon::ALL {
            let [x0, y0, cw, ch] = icon.src().map(|v| v as usize);
            let mut covered = 0usize;
            for y in y0..y0 + ch {
                for x in x0..x0 + cw {
                    let px = &data[4 * (y * w + x)..4 * (y * w + x) + 4];
                    if px[3] == 0 {
                        continue;
                    }
                    assert_eq!(&px[..3], &[255, 255, 255], "{icon:?} white at {x},{y}");
                    let edge = x < x0 + 2 || y < y0 + 2 || x >= x0 + cw - 2 || y >= y0 + ch - 2;
                    assert!(!edge || px[3] < 8, "{icon:?} reaches its cell's edge at {x},{y}");
                    covered += usize::from(px[3] > 128);
                }
            }
            let share = covered as f32 / (cw * ch) as f32;
            assert!((0.08..0.7).contains(&share), "{icon:?} covers {share}");
        }
    }

    /// F132: a pill's icon sits inside it, square, centred top to bottom, with the pad clear at its left, on wide and
    /// narrow pills alike.
    #[test]
    fn a_pills_icon_stays_inside_it() {
        let text = Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        for (icon, pill) in [(UiIcon::Settings, [10.0, 20.0, 100.0, 28.0]), (UiIcon::Lock, [0.0, 0.0, 40.0, 14.0]), (UiIcon::CopyLink, [5.0, 5.0, 104.0, 30.0])] {
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            d.icon_label(icon, "Copy link", pill, 14.0, 6.0, WHITE);
            let q = d.out.iter().find(|q| q.tex == Tex::UiIcons).expect("the icon");
            let [x, y, w, h] = q.dst;
            assert_eq!((q.src, w), (icon.src(), h), "{icon:?}: its own square cell");
            assert!(x >= pill[0] + 6.0 - 0.01 && x + w <= pill[0] + pill[2] + 0.01, "{icon:?} {:?} across {pill:?}", q.dst);
            assert!((y + h / 2.0 - (pill[1] + pill[3] / 2.0)).abs() < 0.01 && h <= pill[3] - 6.0 + 0.01, "{icon:?} {:?} in {pill:?}", q.dst);
        }
    }

    /// Every tile and pill the Clubhouse shows wears an icon of its own.
    #[test]
    fn home_rows_wear_their_own_icons() {
        use home::Row;
        let rows = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily, Row::Continue, Row::FindLobby, Row::Mods, Row::Update, Row::Settings, Row::Profile, Row::Switch, Row::Extras, Row::Quit, Row::JoinCode];
        let icons: Vec<_> = rows.iter().map(|&r| UiIcon::of(r)).collect();
        for (i, a) in icons.iter().enumerate() {
            assert!(!icons[i + 1..].contains(a), "{a:?} twice");
        }
    }
}
