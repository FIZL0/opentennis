//! F131: the menu's UI icons: simple single-colour white shapes (a tennis match's crossed rackets, a trophy, a gear …)
//! in one white-on-clear atlas (`Tex::UiIcons`, F138: `assets/ui_icons.png`, one 128 px cell each in `UiIcon::ALL`
//! order, six across), tinted and faded where they're drawn: translucent white on the Clubhouse tiles, white or ink
//! beside the top bar's pill labels.

use super::*;

/// F138: the atlas, white icons on clear.
const ATLAS_PNG: &[u8] = include_bytes!("../../../assets/ui_icons.png");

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
    Lock,
    Globe,
}

impl UiIcon {
    #[cfg(test)]
    pub(super) const ALL: [UiIcon; 19] = [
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

/// Startup: decodes the atlas and keeps it.
pub(super) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let (w, h, data) = atlas();
    let img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    // each cell shrinks on its own: an icon drawn small (a pill's) stays crisp and never takes in its neighbour
    let img = hst_base::mips::with_glyph_mips(img, hst_base::mips::levels_to_1x(CELL as f32 / 12.0), CELL, 1.0);
    commands.insert_resource(UiIconArt(images.add(img)));
}

/// The atlas's size and straight-alpha RGBA pixels.
pub(super) fn atlas() -> (u32, u32, Vec<u8>) {
    let img = image::load_from_memory_with_format(ATLAS_PNG, image::ImageFormat::Png).expect("ui icon atlas").to_rgba8();
    (img.width(), img.height(), img.into_raw())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon is drawn in its own cell: white wherever it shows, a fair share of its cell covered, nothing on the
    /// cell's edge (so no level of the atlas bleeds one into the next).
    #[test]
    fn every_icon_draws_white_inside_its_cell() {
        let (w, h, data) = atlas();
        assert_eq!((w, h), (COLS * CELL, (UiIcon::ALL.len() as u32).div_ceil(COLS) * CELL), "one cell per icon");
        let w = w as usize;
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
