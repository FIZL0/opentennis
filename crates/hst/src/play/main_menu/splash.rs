//! B516: the press-start splash before the main menu (ours). Whichever device presses ✕ / Start (a pad) or Enter /
//! Space (the keyboard), or taps the screen (a phone: the keyboard's seat), is 1P ([`Menu::p1`]): the one device that
//! drives 1P's player from then on (a match's seats come from it, `Menu::step`'s Local / Online). The keyboard still
//! pauses and works the menus whoever has 1P (`Menu::hosts`), but only moves a player from a seat it took itself.
//! It fixes an idle connected pad taking a keyboard player's controls over.
//!
//! Behind it the confirm screen's court pictures (`MENU/WALL/COURTnn.XB`, read with the menus: nothing more to load)
//! fill the window, still, crossfading slowly from court to court, dimmed and softened (568×256 is soft blown up
//! to a big window), court mods with their own picture among them; the site's logo (`crates/hst/icon/logo.png`) over them.
//!
//! B581: a newer version out (`crate::update::latest`) puts a card in the top right corner with the main menu's
//! Update row's button in it (Update installs, Download opens the release page, Refresh reloads the page): △ or a
//! tap on it, before 1P is taken; an install's progress shows in the card.
//!
//! ○ / Esc before 1P is taken asks Quit the game? (the browser's: back to the launcher page; the phone apps have none).

use bevy::prelude::*;

use super::{COURTS, Dev, Draw, Effect, INK, Menu, Press, Screen, Tex, WHITE, court_pic, pointer};
use hst_base::widescreen::Anchor;

/// `crates/hst/icon/logo.png` drawn 640 wide (`magick crates/hst/icon/logo.png -resize 640x crates/hst/assets/logo.png`).
const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo.png");
const LOGO: [f32; 2] = [640.0, 464.0];
/// Seconds a court is up, and the crossfade into the next at its end.
/// Still, and slow: a moving or quickly changing backdrop is sickening (user 2026-10-16).
const SHOW: f32 = 20.0;
const FADE: f32 = 3.0;
/// The softening: the picture drawn again this many picture pixels off each way, averaged.
const BLUR: f32 = 1.4;
/// The backdrop's brightness (128 = as is).
const DIM: f32 = 52.0;
/// Seconds the "Player 1" card stays up after the press, before the main menu.
const CLAIMED: f32 = 1.2;
/// Whether the game can be left from the splash (the main menu's Quit row, `home::Menu::main_rows`).
pub(super) const QUITS: bool = cfg!(not(any(target_os = "ios", target_os = "android")));
/// The Quit popup's first pill.
const QUIT_TOP: f32 = 226.0;

/// The splash's clock and the window's shape (`tick`), for `layout`.
#[derive(Clone, Debug)]
pub(super) struct Splash {
    t: f32,
    /// When 1P was taken (`t` then).
    claimed: Option<f32>,
    aspect: f32,
    /// `HST_MENU=press-claimed` (for `--shot`s): the card stays up.
    held: bool,
}

impl Default for Splash {
    fn default() -> Self {
        Splash { t: 0.0, claimed: None, aspect: 4.0 / 3.0, held: false }
    }
}

impl Splash {
    pub(super) fn hold(&mut self) {
        self.held = true;
    }
}

/// The logo's image.
#[derive(Resource)]
pub(super) struct Logo(pub Handle<Image>);

pub(super) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let Ok(i) = Image::from_buffer(LOGO_PNG, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), bevy::asset::RenderAssetUsages::RENDER_WORLD) else { return };
    commands.insert_resource(Logo(images.add(i)));
}

/// The clock; once 1P is taken and its card has been up a moment, on to the main menu.
pub(super) fn tick(mut menu: ResMut<Menu>, time: Res<Time>, window: Query<&Window, With<bevy::window::PrimaryWindow>>, tapped: Option<ResMut<crate::play::touch_pad::Tapped>>) {
    // B748: the on-screen pad comes once the splash is answered (or never was up)
    if let Some(mut tapped) = tapped
        && !tapped.0
        && (menu.screen != Screen::Press || menu.p1.is_some())
    {
        tapped.0 = true;
    }
    if menu.screen != Screen::Press {
        return;
    }
    let m = &mut *menu;
    m.splash.t += time.delta_secs();
    // B623: the window's, as the courts run on past the safe area (B629: and into a fixed Aspect Ratio's bars) to its
    // edges
    m.splash.aspect = window.single().map_or(4.0 / 3.0, super::super::widescreen::bleed_aspect);
    let t = m.splash.t;
    if m.p1.is_some() && m.splash.claimed.is_none() {
        m.splash.claimed = Some(t);
    }
    if m.splash.claimed.is_some_and(|c| t - c >= CLAIMED) && !m.splash.held {
        m.screen = Screen::Main;
        m.sel = 0;
    }
}

impl Menu {
    /// B748: the splash waits for its first press, nothing over it (its tap-anywhere is live).
    pub(super) fn splash_open(&self) -> bool {
        self.screen == Screen::Press && self.p1.is_none() && self.quit.is_none() && self.update_ask.is_none()
    }

    /// The splash's presses: the first ✕ / Start / Enter / Space (or tap) takes 1P.
    pub(super) fn splash_step(&mut self, dev: Dev, ok: bool) -> bool {
        if !ok || self.p1.is_some() || dev == Dev::Open {
            return false;
        }
        self.p1 = Some(dev);
        true
    }

    /// ○ on the splash before 1P is taken: the Quit popup (on Stay). While it's up it takes every press: any arrow
    /// swaps Quit / Stay, ✕ chooses, ○ stays. Whether it took the press.
    pub(super) fn splash_quit(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(a) = self.quit else {
            if !(QUITS && k.back && self.p1.is_none()) {
                return false;
            }
            self.quit = Some(1);
            out.push(Effect::Sound(0));
            return true;
        };
        if k.up || k.down || k.left || k.right {
            self.quit = Some(1 - a);
            out.push(Effect::Sound(0));
        } else if k.ok && a == 0 {
            self.quit = None;
            #[cfg(target_arch = "wasm32")]
            crate::web::launcher();
            #[cfg(not(target_arch = "wasm32"))]
            out.push(Effect::Quit);
        } else if k.ok || k.back {
            self.quit = None;
            out.push(Effect::Sound(1));
        }
        true
    }

    /// B581: △ on the splash while a newer version is out (and 1P isn't taken yet): the update's button.
    pub(super) fn splash_update(&mut self, card: bool) -> bool {
        if !card || self.p1.is_some() || crate::update::latest().is_none() {
            return false;
        }
        crate::update::act();
        true
    }

    /// B533: Back on the main menu: the splash again, 1P free for the next press (its backdrop carries on).
    pub(super) fn splash_back(&mut self) {
        self.p1 = None;
        self.splash.claimed = None;
        self.screen = Screen::Press;
        self.sel = 0;
    }

    /// The courts the splash cycles: the disc's, then the court mods with a picture loaded.
    fn splash_courts(&self) -> Vec<usize> {
        (0..COURTS).chain(super::court_mods::values(self).filter(|&c| self.court_pic(c).is_some())).collect()
    }

    /// The court shown at splash time `t` (`k`th of `splash_courts`) and the one fading in after it.
    fn splash_court_at(&self, k: usize) -> usize {
        let courts = self.splash_courts();
        courts[k % courts.len()]
    }
}

/// The source rect of a `[pw, ph]` picture filling a window of `aspect`, centred.
fn fill([pw, ph]: [f32; 2], aspect: f32) -> [f32; 4] {
    let [_, _, w, h] = super::cover([pw, ph], [aspect, 1.0]);
    [(pw - w) / 2.0, (ph - h) / 2.0, w, h]
}

/// Court value `c`'s picture over the window at weight `w` (1: covers what's under it): [`BLUR`]'s taps,
/// each at the alpha that leaves them all an equal share of `w` when drawn over one another in turn. B999: a disc
/// court's as its soft picture (the taps mixed into one, `soft_backdrop`), one quad at `w`, once it's mixed; whether
/// it was.
fn court(d: &mut Draw, m: &Menu, c: usize, w: f32) -> bool {
    let blurred = [[0.0, 0.0], [BLUR, 0.0], [-BLUR, 0.0], [0.0, BLUR], [0.0, -BLUR]];
    let (tex, size) = match m.court_pic(c) {
        Some((i, size)) => (Tex::CourtMod(i), size),
        None => (court_pic(m.court_layout(c)), [568.0, 256.0]),
    };
    let [x, y, sw, sh] = fill(size, m.splash.aspect);
    // B1001: a court mod's own picture too, in its pixels
    let src = match m.court_pic(c) {
        Some((i, _)) => super::soft_backdrop::Src::Mod(i),
        None => super::soft_backdrop::Src::Disc(m.court_layout(c)),
    };
    {
        use super::soft_backdrop::{Look, Recipe, soft};
        // each tap's source moved as below, held inside the picture
        let offsets = blurred.map(|[dx, dy]| [(x + dx).clamp(0.0, size[0] - sw) - x, (y + dy).clamp(0.0, size[1] - sh) - y]);
        let recipe = Recipe { top: [0.0; 3], low: [0.0; 3], rows: [0.0, size[1]], offsets, strength: 1.0, tint: DIM };
        if let Some(tex) = soft(Look::Splash, src, recipe) {
            d.q(tex, [x, y, sw, sh], [0.0, 0.0, 640.0, 448.0], WHITE, w * 128.0);
            return true;
        }
    }
    let n = blurred.len() as f32;
    for (j, &[dx, dy]) in blurred.iter().enumerate() {
        let a = (w / n) / (1.0 - w + (j + 1) as f32 * w / n);
        let src = [(x + dx).clamp(0.0, size[0] - sw), (y + dy).clamp(0.0, size[1] - sh), sw, sh];
        d.q(tex, src, [0.0, 0.0, 640.0, 448.0], [DIM; 3], a * 128.0);
    }
    false
}

/// The splash: the courts behind, the logo, and what to press (or who has 1P).
pub(super) fn layout(d: &mut Draw, m: &Menu, pads: &[Entity], controllers: usize) {
    let s = &m.splash;
    let k = (s.t / SHOW) as usize;
    let into = s.t - k as f32 * SHOW;
    let at = |i: usize| m.splash_court_at(i);
    d.anchor = Anchor::Span;
    let black = d.out.len();
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 128.0);
    // B999: a soft picture is opaque: nothing under it to clear
    if court(d, m, at(k), 1.0) {
        d.out.remove(black);
    }
    if into > SHOW - FADE {
        let w = (into - (SHOW - FADE)) / FADE;
        court(d, m, at(k + 1), w * w * (3.0 - 2.0 * w));
    }
    d.anchor = Anchor::Centre;
    let (logo, y) = fit(&m.grid);
    d.q(Tex::Logo, [0.0, 0.0, LOGO[0], LOGO[1]], logo, [128.0; 3], 128.0);
    // an empty line: Press (the pad's ✕ / A) or (Enter), in key art (`press`)
    let (line, sub) = match m.p1 {
        Some(Dev::Keys) if super::touch_page() => ("Player 1: Touch screen".to_string(), "Other players join on the character select".to_string()),
        Some(dev) => (format!("Player 1: {}", super::dev_name(Some(dev), pads)), "Other players join on the character select".to_string()),
        None if super::touch_page() => ("Tap to start".to_string(), "or press Start on a controller".to_string()),
        None if controllers > 0 => (String::new(), "Whoever presses it plays as Player 1".to_string()),
        None => (String::new(), "or plug in a controller".to_string()),
    };
    // the prompt breathes until it's answered
    let a = if m.p1.is_some() { 128.0 } else { 128.0 * (0.7 + 0.3 * (s.t * 2.6).cos().abs()) };
    let start = d.out.len();
    if line.is_empty() {
        press(d, controllers > 0, y, 30.0);
    }
    d.outlined(|d| d.centred(&line, 320.0, y, 30.0, if m.p1.is_some() { [128.0, 112.0, 30.0] } else { WHITE }));
    d.out[start..].iter_mut().for_each(|q| q.alpha = q.alpha.min(a));
    d.outlined(|d| d.centred(&sub, 320.0, y + 40.0, 17.0, [100.0; 3]));
    // a click or tap anywhere is the keyboard's press (`pointer::device`: 1P has no device yet)
    d.popup(Some(pointer::press(|k| k.ok = true)));
    build(d);
    if m.p1.is_none() && m.quit.is_none() && m.update_ask.is_none() {
        new_version(d);
    }
    quit_layout(d, m);
    super::update_ask::layout(d, m, 0.0);
}

/// B695/F140: the logo's rect and the prompt's line on the view `g`. While the screen fits, the logo sits centred
/// between the screen's top and the prompt at 334 (its top about 65); a short view (Menu Size past what fills it)
/// lifts the prompt to stay clear of the bottom and keeps the logo's top at least 34 down and 8 under the view's,
/// then shrinks the logo (to 120 high at least) into what's left over the prompt, never closer than 24 above it, so
/// the words keep growing with Menu Size.
fn fit(g: &super::Grid) -> ([f32; 4], f32) {
    let h = 280.0 * LOGO[1] / LOGO[0];
    let ceil = 34.0f32.max(g.view[1] + 8.0);
    let y = 334.0f32.min(g.view[3] + 16.0 - 14.0 - 57.0);
    let h = h.min(y - 24.0 - ceil).max(120.0);
    let w = h * LOGO[0] / LOGO[1];
    let top = ((y - h) / 2.0).max(ceil);
    ([320.0 - w / 2.0, top.min(y - 24.0 - h), w, h], y)
}

/// "Press (✕) or (Enter)" centred on x 320 from `y` (text `size`): the shown pad's ✕ / A art (`pad`: one is plugged
/// in; Start still works), the keyboard's as a key cap.
fn press(d: &mut Draw, pad: bool, y: f32, size: f32) {
    use super::super::legend;
    let h = size * 1.05;
    let gap = size * 0.3;
    let glyph = legend::button_glyph(GamepadButton::South).filter(|_| pad).map(|i| {
        let style = legend::pad_style_shown();
        (style, i, h * legend::glyph_aspect(style, i))
    });
    let enter = super::roster::chip_w(d, "Enter", h);
    let mut w = d.width("Press", size) + gap + enter;
    if let Some((_, _, gw)) = glyph {
        w += gw + gap + d.width("or", size) + gap;
    }
    let mut x = 320.0 - w / 2.0;
    let gy = y + (size - h) / 2.0;
    d.outlined(|d| d.text("Press", x, y, size, WHITE));
    x += d.width("Press", size) + gap;
    if let Some((style, i, gw)) = glyph {
        d.q(Tex::Glyph(style, i), [0.0; 4], [x, gy, gw, h], WHITE, 128.0);
        x += gw + gap;
        d.outlined(|d| d.text("or", x, y, size, WHITE));
        x += d.width("or", size) + gap;
    }
    super::roster::chip(d, "Enter", [x, gy], h, WHITE);
}

/// The Quit the game? popup over the dimmed splash, in the newer-version popup's style (`home::stale_layout`).
fn quit_layout(d: &mut Draw, m: &Menu) {
    let Some(a) = m.quit else { return };
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    let (title, leave) = if cfg!(target_arch = "wasm32") { ("Back to the launcher?", "Launcher") } else { ("Quit the game?", "Quit") };
    // a tap off the popup is ○
    d.popup(Some(pointer::Act::Row(1, Press { ok: false, back: true, ..pointer::OK })));
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 80.0);
    d.anchor = Anchor::Centre;
    d.box3([160.0, QUIT_TOP - 56.0, 320.0, 56.0 + 72.0 + 16.0], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    d.outlined(|d| d.label(title, 320.0, QUIT_TOP - 42.0, 22.0, 288.0, WHITE));
    for (k, word) in [leave, "Stay"].into_iter().enumerate() {
        let y = QUIT_TOP + 40.0 * k as f32;
        let on = k == a;
        d.pill_at([176.0, y, 288.0, 32.0], [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        d.hit([176.0, y, 288.0, 32.0], pointer::Act::Row(k, pointer::OK));
        d.label(word, 320.0, y + 6.0, 20.0, 160.0, if on { WHITE } else { UNCHOSEN.map(|c| c * 1.4) });
    }
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [116.0, QUIT_TOP + 40.0 * a as f32, 64.0, 32.0], WHITE, 128.0);
    d.said = title.into();
}

/// B660: the build's version and commit, small in the window's top left (the main menu has it top right; the
/// New version card takes that corner here).
fn build(d: &mut Draw) {
    d.anchor = Anchor::Sides;
    d.outlined(|d| d.text(&super::home::version(), 16.0, 18.0, 10.0, [100.0; 3]));
    d.anchor = Anchor::Centre;
}

/// B581: the New version card, pinned to the window's top right: the new version, then the update's button (a tap
/// on it is △) or, once an install is under way, its progress and words.
fn new_version(d: &mut Draw) {
    let Some(new) = crate::update::latest() else { return };
    let (x, y, w, h) = (476.0, 16.0, 148.0, 112.0);
    let cx = x + w / 2.0;
    d.anchor = Anchor::Sides;
    d.box3([x, y, w, h], 10.0, [Some([15.0; 3]), Some(WHITE), Some([40.0, 36.0, 44.0])], 118.0);
    d.outlined(|d| d.centred("New version", cx, y + 9.0, 14.0, [128.0, 112.0, 30.0]));
    d.outlined(|d| d.label(&new, cx, y + 28.0, 20.0, w - 16.0, WHITE));
    match crate::update::progress() {
        Some((says, k)) => {
            if let Some(k) = k {
                let r = [x + 12.0, y + 60.0, w - 24.0, 10.0];
                d.box3(r, 5.0, [Some([15.0; 3]), Some(WHITE), Some([60.0; 3])], 128.0);
                d.box3([r[0], r[1], (r[2] * k).max(10.0), 10.0], 5.0, [None, None, Some([128.0, 112.0, 30.0])], 128.0);
            }
            super::home::para(d, &says, x + 10.0, y + 76.0, w - 20.0, 9.0, 3, WHITE);
        }
        None => {
            let b = [x + 18.0, y + 58.0, w - 36.0, 30.0];
            super::look::word_pill(d, b, true, crate::update::button(), 17.0);
            d.hit(b, pointer::press(|k| k.card = true));
            d.centred("Settings and mods stay", cx, y + 94.0, 9.0, [100.0; 3]);
        }
    }
    d.anchor = Anchor::Centre;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_inside_the_picture() {
        for aspect in [0.5, 4.0 / 3.0, 1.6, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
            let [x, y, w, h] = fill([568.0, 256.0], aspect);
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 568.01 && y + h <= 256.01, "{aspect}");
            assert!((w / h - aspect).abs() < 1e-3);
        }
    }

    /// F140: the logo sits centred between the screen's top and the prompt while the screen fits; on any view and
    /// Menu Size it stays inside the view and at least 24 above the prompt.
    #[test]
    fn logo_centred_over_the_prompt() {
        let ([_, top, _, h], y) = fit(&super::super::Grid::fit(4.0 / 3.0));
        assert!((top - (y - h) / 2.0).abs() < 0.01 && (55.0..75.0).contains(&top), "{top}");
        for aspect in [0.5, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
            for k in [0.5, 1.0, 1.5, 2.0, 3.0] {
                let g = super::super::Grid::fit_at(aspect, k);
                let ([_, top, _, h], y) = fit(&g);
                assert!(top + h <= y - 24.0 + 0.01, "{aspect} {k}: {top}+{h} vs {y}");
                assert!(h < 120.01 || top >= g.view[1] + 7.99, "{aspect} {k}: {top} vs {}", g.view[1]);
            }
        }
    }

    /// Every device's first press takes 1P, only the first, and the card then hands over to the main menu.
    #[test]
    fn first_press_takes_1p() {
        let pad = Dev::Pad(Entity::from_raw_u32(3).unwrap());
        let mut m = Menu { screen: Screen::Press, ..default() };
        assert!(!m.splash_step(pad, false));
        assert!(m.splash_step(pad, true));
        assert!(!m.splash_step(Dev::Keys, true));
        assert_eq!(m.p1, Some(pad));
    }

    /// ○ on the splash asks before quitting: Stay (or ○) closes the popup, Quit quits; not once 1P is taken.
    #[test]
    fn back_asks_to_quit() {
        let back = Press { back: true, ..default() };
        let mut m = Menu { screen: Screen::Press, ..default() };
        m.step(Dev::Keys, back);
        assert_eq!(m.quit, Some(1));
        assert!(!m.step(Dev::Keys, Press { ok: true, ..default() }).iter().any(|e| matches!(e, Effect::Quit)));
        assert_eq!((m.quit, m.p1), (None, None));
        m.step(Dev::Keys, back);
        m.step(Dev::Keys, Press { up: true, ..default() });
        assert!(m.step(Dev::Keys, Press { ok: true, ..default() }).iter().any(|e| matches!(e, Effect::Quit)));
        m.splash_step(Dev::Keys, true);
        m.step(Dev::Keys, back);
        assert_eq!(m.quit, None);
    }

    /// B533: Back on the main menu (○ / Esc, the title tab) is the splash again with 1P free; the keyboard can go
    /// back while a pad has 1P, another pad can't.
    #[test]
    fn back_frees_1p() {
        let [a, b] = [3, 9].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
        let back = super::super::Press { back: true, ..default() };
        let mut m = Menu { screen: Screen::Press, ..default() };
        m.step(a, super::super::Press { ok: true, ..default() });
        m.screen = Screen::Main;
        m.step(b, back);
        assert_eq!((m.screen, m.p1), (Screen::Main, Some(a)));
        m.step(Dev::Keys, back);
        assert_eq!((m.screen, m.p1, m.splash.claimed), (Screen::Press, None, None));
        assert!(m.splash_step(b, true));
        assert_eq!(m.p1, Some(b));
        m.screen = Screen::Main;
        let tab = super::super::pointer::press(|k| k.back = true);
        // B815: no title tab on the main menu; the pointer's Back (the right button) still leads to the title
        assert!(!super::super::pointer::tests::hits(&m).0.iter().any(|h| h.act == tab), "no title tab");
        m.point(Dev::Keys, tab, true);
        assert_eq!((m.screen, m.p1), (Screen::Press, None));
    }

    /// The keyboard choosing Local while a pad has 1P: the pad is 1P on the select, the keyboard not seated (it took
    /// over a keyboard player's match from an idle pad the other way round); a 1P pad unplugged hands 1P on.
    #[test]
    fn p1_seats_the_match() {
        let e = Entity::from_raw_u32(3).unwrap();
        let mut m = Menu { screen: Screen::Press, ..default() };
        m.step(Dev::Pad(e), super::super::Press { ok: true, ..default() });
        m.screen = Screen::Main;
        m.sel = m.main_at(super::super::home::Row::Local);
        m.step(Dev::Keys, super::super::Press { ok: true, ..default() });
        m.step(Dev::Keys, super::super::Press { ok: true, ..default() }); // F8: Singles on Local's mode list
        assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(Dev::Pad(e)), None, None, None]));
        m.takes_lost_p1(Dev::Keys, &[e]);
        assert_eq!(m.p1, Some(Dev::Pad(e)));
        m.takes_lost_p1(Dev::Keys, &[]);
        assert_eq!(m.p1, Some(Dev::Keys));
    }
}
