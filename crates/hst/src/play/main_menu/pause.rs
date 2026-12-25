//! The main menu's Settings screens over a paused match (B126, remaster-only by request): the pause menu's "Settings"
//! opens them as the main menu draws them (same rows, art, input and `settings.txt`), Back on the Settings screen
//! returns to the pause menu. Changes go live where the match can take them: the graphics, widescreen, match music,
//! controls and texture replacements; menu music takes effect in the menu. The match stays paused
//! underneath (its fixed clock held by `menu.rs`), so the sim and its RNG never see any of it.
//!
//! Mouse and touch (here and on the pause dialog): a click or tap on a row chooses it, the right button is Back.
//!
//! B254: the pause menu's "Controllers" (local matches) opens the main menu's controller assignment the same way, with
//! the match's seats: each human seat's device, the computer's seats fixed (`Menu::paused`). 1P's ✕ (the menu's Start)
//! hands the seats to the match's `controls::PadSlots`, Back leaves them as they were. Who is human doesn't change, so
//! the sim only sees which device presses for a seat.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use hst_data::iso::Iso;
use std::sync::Arc;

use super::super::widescreen;
use super::super::word_label::sheet;
pub(in crate::play) use super::super::word_label::label;
use super::super::controls::{PadSlots, Seat};
use super::{Art, Dev, Menu, POOL, Screen, Settings, Slot, Text, TickerClip, Ticker, slide};
use crate::Args;
use crate::audio::{MusicBanks, Sound, SoundBank};

/// The pause menu's Settings screens are up; `fresh` the frame they opened (its press is spent).
#[derive(Resource, Default)]
pub(in crate::play) struct PauseSettings {
    pub open: bool,
    fresh: bool,
    /// B254: the controller assignment is up, with the seats it opened on.
    seats: Option<[Option<Dev>; 4]>,
    /// F75: the computer's seats it opened on.
    bots: [bool; 4],
}

impl PauseSettings {
    pub(in crate::play) fn open(&mut self) {
        *self = PauseSettings { open: true, fresh: true, seats: None, bots: [false; 4] };
    }

    /// B254: the controller assignment.
    pub(in crate::play) fn open_seats(&mut self) {
        *self = PauseSettings { open: true, fresh: true, seats: Some([None; 4]), bots: [false; 4] };
    }
}

/// B254: the match's seats 1P..4P as the assignment holds them: each human seat's device (none while its pad is out),
/// the others the computer's. A seat with both the keyboard and a pad (no `--pads`: 1P) shows its pad.
fn seats_now(humans: [bool; 4], slots: &PadSlots) -> [Option<Dev>; 4] {
    std::array::from_fn(|s| match slots.0[s] {
        _ if !humans[s] => None,
        Some(e) => Some(Dev::Pad(e)),
        None => (slots.keys() == Some(s)).then_some(Dev::Keys),
    })
}

/// B540: the human seats' devices the pause menu's assignment last handed the match, for the front-end it goes back to
/// (`Kept`'s menu, held in the match's way out since it started). Taken by `seats_back`.
static SWAPPED: std::sync::Mutex<Option<[Option<Option<Dev>>; 4]>> = std::sync::Mutex::new(None);

/// B540: back from a match whose seats were reassigned over the pause menu: the menu's seats follow (the computer's
/// stay as they were), and 1P's device, if it has one, drives the menus 1P alone drives (`Menu::p1`), as it would
/// have had it come in on the splash.
pub(super) fn seats_back(menu: &mut Menu) {
    let swapped = SWAPPED.lock().unwrap().take();
    // F75: a drop-in's seats, the people's and the computer's both
    let dropped = crate::play::drop_in::take_next();
    if swapped.is_none() && dropped.is_none() {
        return;
    }
    for (s, d) in swapped.into_iter().flatten().enumerate() {
        if let Some(d) = d {
            menu.seats[s] = d;
        }
    }
    if let Some(s) = dropped {
        super::drop_in::seats_back(menu, s);
    }
    if let Some(d) = menu.seats[0] {
        menu.p1 = Some(d);
    }
}

/// B540: the assignment's seats as the front-end keeps them: each human seat's, none for the computer's.
fn swapped(menu: &Menu) -> [Option<Option<Dev>>; 4] {
    std::array::from_fn(|s| (!menu.bots[s]).then_some(menu.seats[s]))
}

/// B254: the assignment's seats into the match: each pad held by its seat (`pads`, the sorted list, gives `Seat`'s
/// index), the keyboard on its own; a seat left without a device takes none until assigned again.
fn apply(seats: [Option<Dev>; 4], pads: &[Entity], slots: &mut PadSlots) {
    slots.0 = seats.map(|d| match d {
        Some(Dev::Pad(e)) => Some(e),
        _ => None,
    });
    slots.1 = Some(seats.map(|d| match d {
        Some(Dev::Keys) => Some(Seat::Keys),
        Some(Dev::Pad(e)) => pads.iter().position(|x| *x == e).map(Seat::Pad),
        _ => None,
    }));
}

/// M124: the match's characters onto the assignment's seats (seat 1P..4P is match player `[0, 2, 1, 3]`'s in doubles):
/// each one picked and ready, a mod's from the match's own (`mods` by match player, its play style and grades its
/// donor's into `extra`, the text's custom rows), `swaps` the hands played the other way.
fn roster_from_match(menu: &mut Menu, chars: &[i32], outfits: &[usize], mods: Option<&crate::mods::MatchMod>, swaps: [bool; 4], text: Option<&super::Text>, extra: &mut Vec<(usize, [u8; 5])>) {
    let n = chars.len().min(4);
    let order: &[usize] = if n == 4 { &[0, 2, 1, 3] } else { &[0, 1] };
    menu.mods.clear();
    for (s, &i) in order.iter().enumerate().take(n) {
        let c = (chars[i].max(0) as usize).min(super::CHARS - 1);
        let mut pl = super::Player { cursor: super::GRID.iter().position(|g| g.0 == c).unwrap_or(0), costume: outfits.get(i).copied().unwrap_or(0), ready: true, swap: swaps[i], ..default() };
        if let Some(m) = mods.and_then(|mm| mm.0.get(i)).and_then(Option::as_ref) {
            (pl.modded, pl.pick) = (true, menu.mods.len());
            let d = m.base.min(super::CHARS - 1);
            extra.push(text.map_or((0, [0; 5]), |t| (t.style[d], t.grades[d])));
            menu.mods.push(m.clone());
        }
        menu.players[s] = pl;
    }
}

#[derive(Component)]
pub(in crate::play) struct Root;

/// This overlay's systems, after the pause menu's step (`menu.rs`).
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(in crate::play) struct Systems;

/// What the overlay draws on: the Settings screens' quads only need the font, the wall and our pill (9 quads
/// a pill since its rim, ring and fill are layered); B294's tabs and panels take up to ~800 (`options::tests::pages_fit`),
/// M124's four seat cards on Controllers ~2000 (`assign::tests::four_cards_fit_the_pause_pool`).
pub(super) const POOL_HERE: usize = 2600;



/// B293: the pause screen's venue caption, from `message0.dat` as the confirm screen names them: the match's court
/// (`--court`/`--stage` 1–11, none for a viewer court) and its umpire (`--umpire`), e.g. "Umpire Anna".
pub(in crate::play) fn venue(iso: &mut Iso, court: usize, umpire: u8) -> (String, String) {
    let msg = super::disc_text::messages(iso);
    let at = |i: usize| msg.get(i).map_or("", String::as_str).trim();
    let court = if (1..=11).contains(&court) { format!("{} {}", at(276 + 2 * (court - 1)), at(277 + 2 * (court - 1))).trim().to_string() } else { String::new() };
    (court, umpire_caption(at(669 + 2 * umpire as usize)))
}

/// "Umpire <name>" for the venue caption, from a disc name ("Umpire Anna") or a mod's own (B430: "Gloria", or one
/// that already says "Umpire 00"); nothing for no name.
pub(in crate::play) fn umpire_caption(name: &str) -> String {
    let name = name.trim().trim_start_matches("Umpire ").trim();
    if name.is_empty() { String::new() } else { format!("Umpire {name}") }
}


fn setup(mut commands: Commands, args: Res<Args>, mut images: ResMut<Assets<Image>>) {
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let solid = images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        &[255; 4],
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ));
    // B1180: this disc's names first: the letter sheet takes the kana while they're in kana
    hst_data::names::load(&args.iso);
    let mut art = vec![solid, super::super::glyph_sheet::image(&mut images)];
    // `Tex::Sheet(k)` is `art[2 + k]`: the wall the Settings screens draw, M124: the faces and the stats card's letters
    // the controller assignment's cards draw (Z21: and nothing else)
    for (xb, name) in super::SHEETS {
        art.push(super::super::menu_art::image(&mut images, &sheet(&mut iso, xb, &format!("/{name}.tm2")), name));
    }
    // the pill sheet stays last, as in the main menu (B798: pills there are drawn as whole rounded quads)
    art.push(super::super::menu_art::pill_layers(&mut images));
    let msg = super::disc_text::messages(&mut iso);
    // M124: the characters' grades, play styles and hands for the assignment's cards, as the select reads them
    let grades = match (iso.read("SYSTEM.CNF"), iso.read("ZZBIN/MENU.BIN")) {
        (Ok(cnf), Ok(bin)) => hst_data::exe::Menu::new(&cnf, &bin).map_or([[0; 5]; 14], |m| m.grades()),
        _ => [[0; 5]; 14],
    };
    let csv = iso
        .read("PCDATA/PCDATA.XB")
        .ok()
        .and_then(|pc| {
            let pc = hst_data::xb::Archive::parse(&pc).ok()?;
            pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv")).and_then(|e| pc.read(e).ok())
        })
        .unwrap_or_default();
    let text = Text { msg, glyphs: super::super::glyph_sheet::glyphs().map.clone(), grades, style: super::styles(&csv), hands: super::hands(&csv), ranks: Vec::new(), mods: Vec::new() };
    let bank = SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").map(Arc::new);
    commands.insert_resource(Art(art, bank, text));
    commands.insert_resource(Menu { screen: Screen::Display, ..default() });
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    // over the pause screen (`GlobalZIndex(10)`)
    // the quads only while it's up (`pool`)
    commands.spawn((full, GlobalZIndex(11), Visibility::Hidden, Root)).with_children(|p| {
        let clip = Node { position_type: PositionType::Absolute, overflow: Overflow::clip(), ..default() };
        p.spawn((TickerClip, clip, ZIndex(POOL_HERE as i32), Visibility::Hidden)).with_child((
            bevy::ui::widget::Text::new(""),
            TextColor(Color::srgb_u8(223, 223, 223)),
            TextLayout::no_wrap(),
            Node { position_type: PositionType::Absolute, ..default() },
        ));
    });
}

/// Opening: the Settings screen, first row, with what `settings.txt` holds now.
fn opened(
    mut ps: ResMut<PauseSettings>,
    args: Res<Args>,
    mut menu: ResMut<Menu>,
    mut slide: ResMut<slide::Slide>,
    mut root: Query<&mut Visibility, With<Root>>,
    (game, pads, slots, drop): (Option<Res<super::super::Game>>, Option<Res<super::super::Pads>>, Res<PadSlots>, Option<Res<crate::play::drop_in::DropIn>>),
    (net, mods, swaps, mut art): (Option<Res<super::super::netplay::Netplay>>, Option<Res<crate::mods::MatchMod>>, Option<Res<super::super::hand_swap::SwapHands>>, Option<ResMut<Art>>),
) {
    if ps.fresh {
        let settings = crate::store::read_to_string(Settings::path(&args.iso)).map_or(menu.settings, |t| Settings::parse(&t));
        if ps.seats.is_some() {
            let n = game.as_ref().map_or(2, |g| g.players.len());
            let humans: [bool; 4] = std::array::from_fn(|s| s < n && pads.as_ref().is_some_and(|p| !p.autoplay && p.seats.map_or(s == 0 || p.connected > s, |h| h[s])));
            // F75: a drop-in waiting for the next point: its seats, as the match will have them
            let pending = drop.as_ref().and_then(|d| d.pending());
            let humans: [bool; 4] = pending.map_or(humans, |p| std::array::from_fn(|s| s < n && p.humans[s]));
            let waiting = pending.map(|p| super::drop_in::slots_of(&p));
            let slots = waiting.as_ref().unwrap_or(&*slots);
            // M124: online, only this machine's seats are its to assign; the other humans are another machine's
            let mine: Option<[bool; 4]> = net.map(|np| std::array::from_fn(|s| np.lock.mine.contains(&s)));
            let ours = mine.map_or(humans, |m| std::array::from_fn(|s| humans[s] && m[s]));
            let seats = seats_now(ours, slots);
            ps.seats = Some(seats);
            ps.bots = ours.map(|h| !h);
            let net_pause = mine.map(|m| std::array::from_fn(|s| humans[s] && !m[s]));
            *menu = Menu { screen: Screen::Assign, settings, doubles: n == 4, seats, bots: ours.map(|h| !h), paused: true, net_pause, ..default() };
            // B1172b: this menu is a fresh one: which match is paused (a Gauntlet run's, a Challenge's) comes from its launch
            menu.match_open = Some(crate::play::match_stats::next::drop_in_open(n, net_pause.is_some()));
            menu.sel = menu.first_seat();
            // M124: each seat's character card, as the match plays it
            if let Some(g) = &game {
                let swaps = swaps.as_deref().map_or([false; 4], |s| s.0);
                let mut extra = Vec::new();
                roster_from_match(&mut menu, &g.chars, &args.outfits, mods.as_deref(), swaps, art.as_deref().map(|a| &a.2), &mut extra);
                if let Some(art) = art.as_mut() {
                    art.2.mods = extra;
                }
            }
            *slide = slide::Slide::default();
            for mut v in &mut root {
                v.set_if_neq(Visibility::Inherited);
            }
            return;
        }
        let screen = match std::env::var("HST_PAUSE_SETTINGS").as_deref() {
            Ok("display") => Screen::Display,
            Ok("graphics") => Screen::Graphics,
            Ok("sound") => Screen::Sound,
            Ok("controls") => Screen::Controls,
            // F110: the Touch Controls page, for a `--shot` of Edit Touch Layout from the pause
            Ok("touch") => Screen::TouchControls,
            _ => Screen::Display,
        };
        *menu = Menu { screen, settings, ..default() };
        *slide = slide::Slide::default();
    }
    let editing = super::super::touch_pad::editing();
    for mut v in &mut root {
        v.set_if_neq(if ps.open && !editing { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// P39: the overlay's quads while it's up, none while it's hidden (UI layout walks hidden nodes too).
fn pool(mut commands: Commands, root: Query<(Entity, &Visibility), With<Root>>, slots: Query<(Entity, &ChildOf), With<Slot>>) {
    for (r, v) in &root {
        let have = slots.iter().filter(|(_, p)| p.parent() == r).map(|(e, _)| e);
        crate::ui_pool::keep(&mut commands, r, *v != Visibility::Hidden, have, POOL_HERE.min(POOL), slot);
    }
}

/// One of the overlay's quads, with everything `super::draw` queries a `Slot` for (B623's `Bleed`: without it the draw
/// found none and the Settings over the match drew nothing, though they still took input).
fn slot(i: usize) -> impl Bundle {
    (Slot(i), crate::ui_pool::quad(), widescreen::Bleed { order: i as i32, on: false })
}

/// B294: the Settings pages lay out on the whole view, as the main menu's (`fit_grid`, less its live settings), at the
/// Menu Size while they're up; the match's HUD and legend (key hints, the pause dialog's) keep 100% otherwise.
fn fit(window: Query<&Window, With<PrimaryWindow>>, ps: Res<PauseSettings>, mut menu: ResMut<Menu>) {
    let Ok(w) = window.single() else { return };
    let k = if ps.open {
        menu.settings.apply_menu_scale_on(w, menu.screen)
    } else {
        widescreen::MENU_SCALE.store(1.0f32.to_bits(), std::sync::atomic::Ordering::Relaxed);
        1.0
    };
    let g = super::Grid::fit_at(widescreen::aspect(w), k);
    if menu.grid != g {
        menu.grid = g;
    }
}

use crate::widescreen::screen_point;
pub(in crate::play) use crate::widescreen::pointer_press;

/// The 640×448 point under the mouse, if it's over the window and not hidden (`pointer::MOUSE_IDLE`).
pub(in crate::play) fn cursor_point(window: &Query<&Window, With<PrimaryWindow>>) -> Option<Vec2> {
    if super::pointer::MOUSE_IDLE.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let win = window.single().ok()?;
    win.cursor_position().map(|p| screen_point(win, p))
}

/// Back on the Settings screen leaves for the main menu's first screen: here, the pause menu. And the settings the
/// match can take live: widescreen, the button icons and the court's music (the graphics and controls `super::step` sets already).
fn after(
    mut ps: ResMut<PauseSettings>,
    menu: Res<Menu>,
    (mut slots, gamepads, drop): (ResMut<PadSlots>, Query<(Entity, &bevy::input::gamepad::Gamepad)>, Option<ResMut<crate::play::drop_in::DropIn>>),
    (mut args, match_pads): (ResMut<Args>, Option<ResMut<super::super::Pads>>),
    game: Option<Res<super::super::Game>>,
    sound: Option<Res<Sound>>,
    music: Option<ResMut<MusicBanks>>,
) {
    if !ps.open {
        // B1004: the pause shut under Edit Touch Layout (the match went on): it shuts too, unsaved moves undone
        super::super::touch_pad::EDITING.store(false, std::sync::atomic::Ordering::Relaxed);
        return;
    }
    ps.fresh = false;
    // B254: the assignment's Start keeps the seats (if changed), its Back (to the mode screen) leaves them
    if let Some(was) = ps.seats {
        // F75: a seat changing hands (or one waiting to) goes to the match's next point instead
        let dropping = menu.bots != ps.bots || drop.as_ref().is_some_and(|d| d.pending().is_some());
        if menu.screen == Screen::Chars && (menu.seats != was || menu.bots != ps.bots) {
            let mut pads: Vec<_> = gamepads.iter().filter(|(_, g)| super::super::controls::readable(g)).map(|(e, _)| e).collect();
            pads.sort();
            if let Some(d) = drop.filter(|_| dropping) {
                seat_now(super::drop_in::seating(menu.seats, menu.bots, ps.bots, &pads), d, &mut slots, match_pads);
            } else {
                apply(menu.seats, &pads, &mut slots);
                *SWAPPED.lock().unwrap() = Some(swapped(&menu));
            }
        }
        if menu.screen != Screen::Assign {
            ps.open = false;
        }
        return;
    }
    let match_music = menu.settings.music;
    // the original mode's picture is 4:3 whatever the Aspect Ratio (as a match started in it, `main.rs`), switched mid-match too
    let aspect = if menu.settings.graphics.original { 1 } else { menu.settings.aspect };
    widescreen::ASPECT.store(aspect, std::sync::atomic::Ordering::Relaxed);
    widescreen::MARGIN.store(menu.settings.safe_area, std::sync::atomic::Ordering::Relaxed);
    super::super::key_hints::ON.store(menu.settings.key_hints, std::sync::atomic::Ordering::Relaxed);
    super::super::split_view::STACKED.store(menu.settings.split_stacked, std::sync::atomic::Ordering::Relaxed);
    super::legend::LAYOUT.store(menu.settings.button_icons, std::sync::atomic::Ordering::Relaxed);
    if match_music != args.music
        && let (Some(game), Some(sound), Some(mut music)) = (game, sound, music)
    {
        args.music = match_music;
        if match_music {
            // `play.rs setup`'s pick: the court's track, else the default one
            let stage = game.stage as usize;
            let name = if (1..=11).contains(&stage) { format!("bgmg_{stage:02}") } else { "bgmg_14".into() };
            music.bgm = Iso::open(&args.iso).ok().and_then(|mut iso| SoundBank::music(&mut iso, "Court", &name)).map(|(b, m)| (Arc::new(b), m));
            // M8f6: a court mod's own
            crate::court_mod::bgm(&mut music.bgm);
            if let Some((bank, mid)) = &music.bgm {
                sound.music(bank, mid, 55);
            }
        } else {
            music.bgm = None;
            sound.stop_music();
        }
    }
    if menu.screen == Screen::Main {
        ps.open = false;
    }
}

/// B949: a seat changing hands over the pause plays from the moment the match resumes, not its next point: the
/// match's seats and controllers take it now (who is human, so the seat's label and who drives it, follow at once),
/// and the front-end the match goes back to keeps it. A change still waiting from before (`DropIn`) is replaced.
fn seat_now(s: crate::play::drop_in::Seating, mut d: ResMut<crate::play::drop_in::DropIn>, slots: &mut PadSlots, pads: Option<ResMut<super::super::Pads>>) {
    let Some(mut pads) = pads else {
        d.ask(s);
        return;
    };
    *d = crate::play::drop_in::DropIn::default();
    crate::play::drop_in::set_next(s);
    (slots.0, slots.1) = (s.pads, Some(s.seats));
    pads.seats = Some(s.humans);
}

pub(in crate::play) use super::super::netplay::{CHOICES, OnlineNotice};

#[derive(Component)]
struct NoticeSlot(usize);
#[derive(Component)]
struct NoticeRoot;
/// Three outlined lines of ~50 glyphs (9 quads each), the box, pills and hand.
const NOTICE_POOL: usize = 1600;

/// The window's quads and its pills' rects, centred on the 640×448 screen.
fn notice_layout(text: &Text, n: &OnlineNotice) -> (Vec<super::Quad>, Vec<[f32; 4]>) {
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    use super::{INK, Tex, WHITE};
    let mut d = super::Draw { out: Vec::new(), text, said: String::new(), anchor: widescreen::Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    if n.text.is_empty() {
        return (d.out, Vec::new());
    }
    if n.toast {
        // a brief line near the top, the match not dimmed under it
        let w = (d.width(&n.text, 18.0) + 40.0).min(400.0);
        d.box3([320.0 - w / 2.0, 16.0, w, 34.0], 12.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
        d.outlined(|d| d.label(&n.text, 320.0, 24.0, 18.0, w - 24.0, WHITE));
        return (d.out, Vec::new());
    }
    let lines: Vec<&str> = n.text.lines().collect();
    let (x, w, max) = (120.0, 400.0, 368.0);
    let h = 18.0 + 26.0 * lines.len() as f32 + if n.ask { 40.0 * CHOICES.len() as f32 } else { 0.0 } + 14.0;
    let top = (224.0 - h / 2.0).round();
    d.anchor = widescreen::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = widescreen::Anchor::Centre;
    d.box3([x, top, w, h], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    for (i, l) in lines.iter().enumerate() {
        // a long line (the score, a saved file's path) set smaller, down to 15 px, then squeezed across
        let size = (20.0 * max / d.width(l, 20.0).max(1.0)).clamp(15.0, 20.0);
        let y = top + 18.0 + 26.0 * i as f32 + (20.0 - size) / 2.0;
        d.outlined(|d| d.label(l, 320.0, y, size, max, WHITE));
    }
    let mut pills = Vec::new();
    if n.ask {
        let y0 = top + 18.0 + 26.0 * lines.len() as f32 + 8.0;
        for (k, word) in CHOICES.into_iter().enumerate() {
            let r = [176.0, y0 + 40.0 * k as f32, 288.0, 32.0];
            let on = k == n.sel;
            d.pill_at(r, [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
            // outlined, every one in full: a dimmed pill read as one that can't be chosen
            d.outlined(|d| d.label(word, 320.0, r[1] + 6.0, 20.0, 230.0, WHITE));
            pills.push(r);
        }
        // where the pause dialog's hand points (`menu.rs`: pill x − 60; F115: 12 further left, clear of the box)
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [104.0, y0 + 40.0 * n.sel as f32, 64.0, 32.0], WHITE, 128.0);
    }
    (d.out, pills)
}

fn notice_setup(mut commands: Commands) {
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    // over the match's HUD, under the pause screen (which hides this root while it's up, as it did the plain text)
    // the quads only while a notice is up (`notice_pool`)
    commands.spawn((full, GlobalZIndex(9), NoticeRoot));
}

/// B643: how long the notice's quads stay (hidden) after it goes down, so one that comes and goes every few frames
/// (a slow peer's stalls) doesn't spawn and despawn all [`NOTICE_POOL`] of them each time: on the web that churn
/// piled up GPU objects until the browser killed the page.
const NOTICE_LINGER: f32 = 10.0;

/// P39: the notice's quads while one is up (or `HST_NOTICE` asks for one) and [`NOTICE_LINGER`] after, none otherwise.
fn notice_pool(
    mut commands: Commands,
    n: Res<OnlineNotice>,
    time: Res<Time<Real>>,
    root: Query<Entity, With<NoticeRoot>>,
    slots: Query<Entity, With<NoticeSlot>>,
    mut env: Local<Option<bool>>,
    mut shown: Local<Option<f32>>,
) {
    let env = *env.get_or_insert_with(|| std::env::var_os("HST_NOTICE").is_some());
    let now = time.elapsed_secs();
    if env || !n.text.is_empty() {
        *shown = Some(now);
    }
    let on = shown.is_some_and(|t| now - t < NOTICE_LINGER);
    for r in &root {
        crate::ui_pool::keep(&mut commands, r, on, slots, NOTICE_POOL, |i| (NoticeSlot(i), crate::ui_pool::quad()));
    }
}

/// Draws [`OnlineNotice`]; the mouse over a pill chooses it, a click or tap on it answers (sound 0 on a move).
fn notice_draw(
    mut n: ResMut<OnlineNotice>,
    art: Option<Res<Art>>,
    cursor: Option<Res<super::cursor::Cursor>>,
    window: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    sound: Option<Res<Sound>>,
    mut last: Local<(usize, bool)>,
    mut q: Query<(&NoticeSlot, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    use super::Tex;
    let Some(art) = art else { return };
    // `HST_NOTICE=<text, | between lines>` (with `HST_NOTICE_ASK=1` the question's pills, `HST_NOTICE_TOAST=1` as the top line) shows one, for `--shot`
    if n.text.is_empty()
        && let Ok(t) = std::env::var("HST_NOTICE")
    {
        (n.text, n.ask, n.toast) = (t.replace('|', "\n"), std::env::var_os("HST_NOTICE_ASK").is_some(), std::env::var_os("HST_NOTICE_TOAST").is_some());
    }
    let (quads, pills) = notice_layout(&art.2, &n);
    let on = |p: Vec2| pills.iter().position(|r| (r[0]..r[0] + r[2]).contains(&p.x) && (r[1]..r[1] + r[3]).contains(&p.y));
    if let Some(k) = cursor_point(&window).and_then(on) {
        n.sel = k;
    }
    if let Some(k) = pointer_press(&window, &mouse, &touches).0.and_then(on) {
        (n.sel, n.tapped) = (k, true);
    }
    if n.ask && last.1 && n.sel != last.0
        && let (Some(s), Some(b)) = (&sound, &art.1)
    {
        s.play_centre(b, hst_sim::sound::Play { slot: 9, program: 0, key: 0, volume: 0x80, speed: 1.0 });
    }
    *last = (n.sel, n.ask);
    let share = widescreen::window_share(&window);
    let aspect = widescreen::window_aspect(&window);
    for (NoticeSlot(i), mut img, mut node, mut vis) in &mut q {
        let Some(quad) = quads.get(*i) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let three_d = cursor.as_ref().filter(|_| quad.tex == Tex::Cursor);
        let image = match (three_d, quad.tex) {
            (Some(c), _) => c.image.clone(),
            (_, Tex::Solid) => art.0[0].clone(),
            (_, Tex::Font) => art.0[1].clone(),
            _ => {
                vis.set_if_neq(Visibility::Hidden);
                continue;
            }
        };
        let [u, v, w, h] = quad.src;
        let rect = (quad.tex != Tex::Solid && three_d.is_none()).then(|| Rect::new(u, v, u + w, v + h));
        let [r, g, b] = quad.rgb.map(|c| c / 128.0);
        let colour = Color::srgba(r, g, b, quad.alpha / 128.0);
        // B646a: the two-channel letter sheet (`hud_gamma::letters`)
        let colour = if quad.tex == Tex::Font { crate::hud_gamma::letters(colour) } else { colour };
        crate::ui_pool::paint(&mut img, image, rect, colour);
        let [mut x, mut y, mut w, mut h] = quad.dst;
        if three_d.is_some() {
            // the hand's image covers `PAD` times its quad, around the same centre (B146)
            let pad = super::cursor::PAD;
            (x, y, w, h) = (x - w * (pad - 1.0) / 2.0, y - h * (pad - 1.0) / 2.0, w * pad, h * pad);
        }
        let (left, width) = widescreen::place(x, w, share, quad.anchor);
        let (top, height) = widescreen::vplace(y, h, aspect, quad.anchor);
        widescreen::put(&mut node, left, top, width, height);
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// M194: the "Match saved" box over the pause screen after Save and Quit (`menu.rs` fills and clears it): a title,
/// lines and an OK pill in the dialog's style. Empty `lines`: down.
#[derive(Resource, Default)]
pub(in crate::play) struct SavedBox {
    /// The title, then the text's lines.
    pub(in crate::play) lines: Vec<String>,
    /// OK clicked or tapped since `menu.rs` last looked.
    pub(in crate::play) tapped: bool,
}

#[derive(Component)]
struct SavedSlot(usize);
/// Not hidden under the pause screen (`menu.rs` `Hud`): it's over it.
#[derive(Component)]
pub(in crate::play) struct SavedRoot;
/// Four outlined lines of ~40 glyphs (9 quads each), the box, the pill and the hand.
const SAVED_POOL: usize = 1600;

/// The box's quads and its OK pill's rect, centred on the 640×448 screen (the pause screen dims the match under it).
fn saved_layout(text: &Text, b: &SavedBox) -> (Vec<super::Quad>, Option<[f32; 4]>) {
    use super::super::menu::{CHOSEN, PANEL};
    use super::{INK, Tex, WHITE};
    let mut d = super::Draw { out: Vec::new(), text, said: String::new(), anchor: widescreen::Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let Some((title, lines)) = b.lines.split_first() else {
        return (d.out, None);
    };
    let (x, w, max) = (120.0, 400.0, 368.0);
    let h = 18.0 + 30.0 + 24.0 * lines.len() as f32 + 12.0 + 32.0 + 16.0;
    let top = (224.0 - h / 2.0).round();
    d.box3([x, top, w, h], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    // the title as the confirm's question (22 px), the lines under it a little smaller and softer
    d.outlined(|d| d.label(title, 320.0, top + 16.0, 22.0, max, WHITE));
    for (i, l) in lines.iter().enumerate() {
        let size = (18.0 * max / d.width(l, 18.0).max(1.0)).clamp(14.0, 18.0);
        let y = top + 48.0 + 24.0 * i as f32 + (18.0 - size) / 2.0;
        d.outlined(|d| d.label(l, 320.0, y, size, max, [112.0; 3]));
    }
    let r = [176.0, top + 48.0 + 24.0 * lines.len() as f32 + 12.0, 288.0, 32.0];
    d.pill_at(r, [INK, WHITE, CHOSEN], 128.0);
    d.outlined(|d| d.label("OK", 320.0, r[1] + 6.0, 20.0, 230.0, WHITE));
    // where the pause dialog's hand points (pill x − 60; F115: 12 further left, clear of the box)
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [104.0, r[1], 64.0, 32.0], WHITE, 128.0);
    (d.out, Some(r))
}

fn saved_setup(mut commands: Commands) {
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    // over the pause screen (10), under the key legend's strip
    commands.spawn((full, GlobalZIndex(11), SavedRoot));
}

/// P39: the box's quads only while it's up.
fn saved_pool(mut commands: Commands, b: Res<SavedBox>, root: Query<Entity, With<SavedRoot>>, slots: Query<Entity, With<SavedSlot>>) {
    for r in &root {
        crate::ui_pool::keep(&mut commands, r, !b.lines.is_empty(), slots, SAVED_POOL, |i| (SavedSlot(i), crate::ui_pool::quad()));
    }
}

/// Draws [`SavedBox`]; a click or tap on OK answers it.
fn saved_draw(
    mut b: ResMut<SavedBox>,
    art: Option<Res<Art>>,
    cursor: Option<Res<super::cursor::Cursor>>,
    window: Query<&Window, With<PrimaryWindow>>,
    (mouse, touches): (Res<ButtonInput<MouseButton>>, Res<Touches>),
    mut q: Query<(&SavedSlot, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    use super::Tex;
    let Some(art) = art else { return };
    if b.lines.is_empty() && q.is_empty() {
        return;
    }
    let (quads, ok) = saved_layout(&art.2, &b);
    if let Some(r) = ok
        && pointer_press(&window, &mouse, &touches).0.is_some_and(|p| (r[0]..r[0] + r[2]).contains(&p.x) && (r[1]..r[1] + r[3]).contains(&p.y))
    {
        b.tapped = true;
    }
    let share = widescreen::window_share(&window);
    let aspect = widescreen::window_aspect(&window);
    for (SavedSlot(i), mut img, mut node, mut vis) in &mut q {
        let Some(quad) = quads.get(*i) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let three_d = cursor.as_ref().filter(|_| quad.tex == Tex::Cursor);
        let image = match (three_d, quad.tex) {
            (Some(c), _) => c.image.clone(),
            (_, Tex::Solid) => art.0[0].clone(),
            (_, Tex::Font) => art.0[1].clone(),
            _ => {
                vis.set_if_neq(Visibility::Hidden);
                continue;
            }
        };
        let [u, v, w, h] = quad.src;
        let rect = (quad.tex != Tex::Solid && three_d.is_none()).then(|| Rect::new(u, v, u + w, v + h));
        let [r, g, bl] = quad.rgb.map(|c| c / 128.0);
        let colour = Color::srgba(r, g, bl, quad.alpha / 128.0);
        let colour = if quad.tex == Tex::Font { crate::hud_gamma::letters(colour) } else { colour };
        crate::ui_pool::paint(&mut img, image, rect, colour);
        let [mut x, mut y, mut w, mut h] = quad.dst;
        if three_d.is_some() {
            // the hand's image covers `PAD` times its quad, around the same centre (B146)
            let pad = super::cursor::PAD;
            (x, y, w, h) = (x - w * (pad - 1.0) / 2.0, y - h * (pad - 1.0) / 2.0, w * pad, h * pad);
        }
        let (left, width) = widescreen::place(x, w, share, quad.anchor);
        let (top, height) = widescreen::vplace(y, h, aspect, quad.anchor);
        widescreen::put(&mut node, left, top, width, height);
        vis.set_if_neq(Visibility::Inherited);
    }
}

pub(in crate::play) fn plugin(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, touch_menu);
    let live = |ps: Res<PauseSettings>| ps.open && !ps.fresh;
    // B1004: hidden under Edit Touch Layout
    let open = |ps: Res<PauseSettings>| ps.open && !super::super::touch_pad::editing();
    // the Controllers screen's shake, press-to-find flash and slides, as in the front-end
    super::assign_shake::plugin(app);
    app.init_resource::<PauseSettings>()
        .init_resource::<super::pointer::Pending>()
        .init_resource::<super::pointer::Hits>()
        .init_resource::<Ticker>()
        .init_resource::<slide::Slide>()
        // `super::draw` reads the custom page's mod icons (none in a match); without it the draw panicked (B139)
        .init_resource::<super::Icons>()
        .init_resource::<super::mods_screen::Shelf>()
        .init_resource::<OnlineNotice>()
        .init_resource::<SavedBox>()
        .add_systems(PostStartup, saved_setup)
        .add_systems(Update, (saved_pool, saved_draw).chain().after(Systems))
        .add_systems(PostStartup, (setup, notice_setup))
        // the whole match: the mouse pointer shows when the mouse moves (hidden again by a key or pad button), as on the
        // front-end's, so it never sits hidden where it was left (a window's app: tests without one skip it)
        .add_systems(PreUpdate, super::pointer::mouse_idle.after(bevy::input::InputSystems).run_if(resource_exists::<Messages<bevy::window::CursorMoved>>))
        .add_systems(Update, (notice_pool, notice_draw).chain().after(Systems))
        .add_systems(
            Update,
            (opened, pool, fit, super::pointer::pointer.run_if(live), super::step.run_if(live), after, (super::draw, super::ticker_text).run_if(open))
                .chain()
                .in_set(Systems),
        )
        // M14: the Settings screens' legend, as the main menu's
        .add_systems(Update, super::legend::fill.run_if(open.and_then(resource_exists::<super::legend::Legend>)).after(Systems));
}

/// B221/B244: the phone's on-screen stick keeps to its corner while the pause or result screen is up, so taps reach the
/// menu under it. An online match's bot-or-lobby question too: its pills take taps.
#[cfg(target_arch = "wasm32")]
fn touch_menu(w: &World, mut was: Local<Option<bool>>) {
    let on = super::super::menu::paused(w)
        || w.get_resource::<super::super::Game>().is_some_and(|g| g.match_stats.result.is_some())
        || w.get_resource::<OnlineNotice>().is_some_and(|n| n.ask);
    if *was != Some(on) {
        *was = Some(on);
        crate::web::touch_menu(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Press, controls};

    /// The overlay's quads are ones `super::draw` draws (it queries a `Slot` for all of these).
    #[test]
    fn pause_slots_are_drawn() {
        let mut w = World::new();
        w.spawn(slot(0));
        let mut q = w.query::<(&Slot, &ImageNode, &Node, &Visibility, &UiTransform, &BorderColor, &widescreen::Bleed)>();
        assert_eq!(q.iter(&w).count(), 1);
    }

    /// B430: the venue caption names an umpire mod by its own name (with or without "Umpire " in it), like a disc one.
    #[test]
    fn umpire_caption_names_a_mod_by_its_own_name() {
        assert_eq!(umpire_caption("Umpire Anna"), "Umpire Anna");
        assert_eq!(umpire_caption("Gloria"), "Umpire Gloria");
        assert_eq!(umpire_caption("Umpire 00"), "Umpire 00");
        assert_eq!(umpire_caption("  "), "");
    }

    /// B254: doubles, 1P on the keyboard, 3P on pad a, 2P and 4P the computer's. 1P's → passes the computer's seat
    /// (its device to 3P, pad a now 1P), △ opens a computer's seat (F75), the keyboard takes itself off, a new pad b's ✕
    /// takes the free human seat, the keyboard's ✕ hands it to the match's slots, which keep it through `update`.
    /// B437: the keyboard drives the screen until it leaves (its own move pending), so it can keep switching.
    #[test]
    fn reassign_in_a_match() {
        let [a, b] = [5, 7].map(|n| Entity::from_raw_u32(n).unwrap());
        let mut slots = PadSlots([None, None, Some(a), None], Some([Some(Seat::Keys), None, Some(Seat::Pad(0)), None]));
        let humans = [true, false, true, false];
        let seats = seats_now(humans, &slots);
        assert_eq!(seats, [Some(Dev::Keys), None, Some(Dev::Pad(a)), None]);
        let mut m = Menu { screen: Screen::Assign, doubles: true, seats, bots: humans.map(|h| !h), paused: true, ..default() };
        m.step(Dev::Keys, Press { ok: true, ..default() });
        m.step(Dev::Keys, Press { right: true, ..default() });
        assert_eq!((m.seats, m.bots, m.sel), ([Some(Dev::Pad(a)), None, Some(Dev::Keys), None], [false, true, false, true], 2));
        assert_eq!((m.lead(), m.lead_pending()), (Some(Dev::Keys), Some(Some(2))));
        // still the keyboard's: back to 1P and over again
        m.step(Dev::Keys, Press { right: true, ..default() });
        assert_eq!((m.seats, m.lead_pending()), ([Some(Dev::Keys), None, Some(Dev::Pad(a)), None], None));
        m.step(Dev::Keys, Press { left: true, ..default() });
        assert_eq!(m.seats, [Some(Dev::Pad(a)), None, Some(Dev::Keys), None]);
        m.sel = 1;
        // F75: △ opens the computer's 2P for a controller, again gives it back; b's ✕ takes it, its ○ gives it back
        assert_eq!((m.step(Dev::Keys, Press { card: true, ..default() }), m.bots[1]), (vec![super::super::Effect::Sound(2)], false));
        assert_eq!((m.step(Dev::Keys, Press { card: true, ..default() }), m.bots[1]), (vec![super::super::Effect::Sound(1)], true));
        m.step(Dev::Pad(b), Press { ok: true, ..default() });
        assert_eq!((m.seats[1], m.bots[1]), (Some(Dev::Pad(b)), false));
        m.step(Dev::Pad(b), Press { back: true, ..default() });
        assert_eq!((m.seats[1], m.bots[1]), (None, true));
        // the keyboard takes itself off (□), then b takes 3P
        m.sel = 2;
        m.step(Dev::Keys, Press { page: true, ..default() });
        assert_eq!(m.lead_pending(), Some(None));
        m.step(Dev::Pad(b), Press { ok: true, ..default() });
        assert_eq!(m.seats, [Some(Dev::Pad(a)), None, Some(Dev::Pad(b)), None]);
        // 1P alone may take itself off too (no moving up over the computer's seats)
        assert!(m.droppable(0) && m.droppable(2));
        m.step(Dev::Keys, Press { name: true, ..default() });
        assert_eq!(m.screen, Screen::Chars);
        assert_eq!(m.lead(), Some(Dev::Pad(a)), "left: pad a is 1P");
        apply(m.seats, &[a, b], &mut slots);
        slots.update(&[a, b]);
        assert_eq!((slots.0, slots.keys()), ([Some(a), None, Some(b), None], None));
        // user 2026-10-21: pad a, moved onto 1P, takes the screen at its first press and its Start is Done
        let mut m2 = Menu { screen: Screen::Assign, doubles: true, seats: seats_now(humans, &PadSlots([None, None, Some(a), None], Some([Some(Seat::Keys), None, Some(Seat::Pad(0)), None]))), bots: humans.map(|h| !h), paused: true, ..default() };
        m2.step(Dev::Keys, Press { ok: true, ..default() });
        m2.step(Dev::Keys, Press { right: true, ..default() });
        assert_eq!(m2.lead(), Some(Dev::Keys));
        m2.step(Dev::Pad(a), Press { name: true, ..default() });
        assert_eq!((m2.screen, m2.lead()), (Screen::Chars, Some(Dev::Pad(a))));
        // no `--pads`: 1P's pad stands for the keyboard beside it, a missing pad leaves its human seat empty
        assert_eq!(seats_now([true, true, false, false], &PadSlots([Some(b), None, None, None], None)), [Some(Dev::Pad(b)), None, None, None]);
    }

    /// The seats the front-end takes back (`SWAPPED`, `drop_in::take_next`) are global: tests that set or take them
    /// take turns.
    static FRONT: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// B949: the pause menu's Controllers, Done after `menu`'s change from the seats it opened on (`was`, `was_bots`),
    /// over a singles match whose humans are `humans`; pad `a` connected. The match's `Pads` and `PadSlots` after.
    fn done_over_pause(a_humans: [bool; 4], slots: PadSlots, was: [Option<Dev>; 4], was_bots: [bool; 4], menu: Menu) -> (World, Entity) {
        let mut w = World::new();
        let a = w.spawn(bevy::input::gamepad::Gamepad::default()).id();
        w.insert_resource(PauseSettings { open: true, fresh: false, seats: Some(was), bots: was_bots });
        w.insert_resource(menu);
        w.insert_resource(slots);
        w.insert_resource(super::super::super::Pads { seats: Some(a_humans), autoplay: false, ..default() });
        w.init_resource::<crate::play::drop_in::DropIn>();
        w.insert_resource(Args { iso: String::new(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 6, pads: None });
        (w, a)
    }

    /// B949: over a paused singles match, a pad takes the computer's 2P at Done: the match plays it as a person's from
    /// the moment it resumes (no waiting for the next point) and its label reads "2P"; handed back, the computer plays
    /// it from the resume on and the label reads "COM" again. Done with nothing changed leaves the match's seats alone.
    #[test]
    fn a_switch_over_the_pause_plays_from_the_resume() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::play::name_tags::slot_label;
        let _turn = FRONT.lock().unwrap_or_else(|e| e.into_inner());
        let label = |w: &World, p: usize| slot_label(w.resource::<super::super::super::Pads>().slot_of(p, 2).unwrap_or(4));
        let keys = || PadSlots([None; 4], Some([Some(Seat::Keys), None, None, None]));
        // computer to person
        let (mut w, a) = done_over_pause([true, false, false, false], keys(), [Some(Dev::Keys), None, None, None], [false, true, true, true], Menu::default());
        assert_eq!(label(&w, 1), "COM");
        *w.resource_mut::<Menu>() = Menu { screen: Screen::Chars, paused: true, seats: [Some(Dev::Keys), Some(Dev::Pad(a)), None, None], bots: [false, false, true, true], ..default() };
        w.run_system_once(after).unwrap();
        assert_eq!(w.resource::<super::super::super::Pads>().seats, Some([true, true, false, false]));
        assert_eq!((w.resource::<PadSlots>().0, w.resource::<PadSlots>().1), ([None, Some(a), None, None], Some([Some(Seat::Keys), Some(Seat::Pad(0)), None, None])));
        assert_eq!((label(&w, 0), label(&w, 1)), ("1P", "2P"));
        assert!(w.resource::<crate::play::drop_in::DropIn>().pending().is_none(), "nothing waits for the next point");
        assert_eq!(crate::play::drop_in::take_next().map(|s| s.humans), Some([true, true, false, false]), "the front-end follows");
        // person back to computer
        let slots = PadSlots(w.resource::<PadSlots>().0, w.resource::<PadSlots>().1);
        let (mut w, a2) = done_over_pause([true, true, false, false], slots, [Some(Dev::Keys), Some(Dev::Pad(a)), None, None], [false, false, true, true], Menu::default());
        assert_eq!((a2, label(&w, 1)), (a, "2P"));
        *w.resource_mut::<Menu>() = Menu { screen: Screen::Chars, paused: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
        w.run_system_once(after).unwrap();
        assert_eq!(w.resource::<super::super::super::Pads>().seats, Some([true, false, false, false]));
        assert_eq!(w.resource::<PadSlots>().0, [None; 4]);
        assert_eq!((label(&w, 0), label(&w, 1)), ("1P", "COM"));
        assert_eq!(crate::play::drop_in::take_next().map(|s| s.humans), Some([true, false, false, false]));
        // doubles, the report's case: 4P (match player 3) on pad a to the computer, its "4P" reads "COM" at once
        let label4 = |w: &World, p: usize| slot_label(w.resource::<super::super::super::Pads>().slot_of(p, 4).unwrap_or(4));
        let both = PadSlots([None, None, None, Some(a)], Some([Some(Seat::Keys), None, None, Some(Seat::Pad(0))]));
        let (mut w, _) = done_over_pause([true, false, false, true], both, [Some(Dev::Keys), None, None, Some(Dev::Pad(a))], [false, true, true, false], Menu::default());
        assert_eq!((label4(&w, 0), label4(&w, 3)), ("1P", "4P"));
        *w.resource_mut::<Menu>() = Menu { screen: Screen::Chars, doubles: true, paused: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
        w.run_system_once(after).unwrap();
        assert_eq!((label4(&w, 0), label4(&w, 3)), ("1P", "COM"));
        assert_eq!(crate::play::drop_in::take_next().map(|s| s.humans), Some([true, false, false, false]));
        // Done with no change: the match's seats as they were, nothing for the front-end
        let menu = Menu { screen: Screen::Chars, paused: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
        let (mut w, _) = done_over_pause([true, false, false, false], keys(), [Some(Dev::Keys), None, None, None], [false, true, true, true], menu);
        w.run_system_once(after).unwrap();
        assert_eq!(w.resource::<super::super::super::Pads>().seats, Some([true, false, false, false]));
        assert_eq!((w.resource::<PadSlots>().0, w.resource::<PadSlots>().1), (keys().0, keys().1));
        assert!(crate::play::drop_in::take_next().is_none());
        assert!(SWAPPED.lock().unwrap().is_none());
    }

    /// B540: singles, 1P on the keyboard, 2P on pad a. Over the match they trade seats; back on the front-end pad a
    /// is 1P and drives the main screen, the keyboard sits in 2P, and another pad (b, never seated) still can't.
    #[test]
    fn swapped_seats_drive_the_front_end_after_the_match() {
        let _turn = FRONT.lock().unwrap_or_else(|e| e.into_inner());
        let [a, b] = [5, 7].map(|n| Entity::from_raw_u32(n).unwrap());
        let mut front = Menu { seats: [Some(Dev::Keys), Some(Dev::Pad(a)), None, None], p1: Some(Dev::Keys), ..default() };
        let humans = [true, true, false, false];
        let slots = PadSlots([None, Some(a), None, None], Some([Some(Seat::Keys), Some(Seat::Pad(0)), None, None]));
        let mut m = Menu { screen: Screen::Assign, seats: seats_now(humans, &slots), bots: humans.map(|h| !h), paused: true, ..default() };
        m.step(Dev::Keys, Press { ok: true, ..default() });
        m.step(Dev::Keys, Press { right: true, ..default() });
        m.step(Dev::Keys, Press { name: true, ..default() });
        assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(Dev::Pad(a)), Some(Dev::Keys), None, None]));
        *SWAPPED.lock().unwrap() = Some(swapped(&m));
        front.after_match();
        seats_back(&mut front);
        assert_eq!((front.seats, front.p1, front.lead()), ([Some(Dev::Pad(a)), Some(Dev::Keys), None, None], Some(Dev::Pad(a)), Some(Dev::Pad(a))));
        let local = front.main_at(super::super::home::Row::Local);
        // F53: the Clubhouse's tile under Local
        let under = front.main_at(super::super::home::Row::Challenge);
        front.sel = under;
        front.step(Dev::Pad(b), Press { up: true, ..default() });
        assert_eq!(front.sel, under, "pad b isn't 1P");
        front.step(Dev::Pad(a), Press { up: true, ..default() });
        assert_eq!(front.sel, local, "pad a, now 1P, drives the main screen");
        // taken: the next match back with no reassignment leaves the seats alone
        seats_back(&mut front);
        assert!(SWAPPED.lock().unwrap().is_none());
    }

    /// Over a match: ←→ only move the focus until ✕ picks up its controller; ←→ then carry it, ✕ puts it down.
    /// ○ after a change asks Keep / Undo: ○ again stays, Undo leaves the match's seats, Keep applies them.
    #[test]
    fn pick_up_carry_and_keep_or_undo() {
        let a = Entity::from_raw_u32(5).unwrap();
        let seats = [Some(Dev::Keys), Some(Dev::Pad(a)), None, None];
        let fresh = || Menu { screen: Screen::Assign, seats, bots: [false, false, true, true], paused: true, ..default() };
        let key = |m: &mut Menu, k: Press| drop(m.step(Dev::Keys, k));
        let (ok, back, right) = (Press { ok: true, ..default() }, Press { back: true, ..default() }, Press { right: true, ..default() });
        let mut m = fresh();
        key(&mut m, right);
        assert_eq!((m.seats, m.sel, m.held), (seats, 1, false), "the focus moved, nothing swapped");
        key(&mut m, Press { left: true, ..default() });
        key(&mut m, ok);
        key(&mut m, right);
        assert_eq!((&m.seats[..2], m.sel, m.held), (&[Some(Dev::Pad(a)), Some(Dev::Keys)][..], 1, true));
        key(&mut m, ok);
        key(&mut m, back);
        assert_eq!((m.keep, m.screen), (Some(0), Screen::Assign));
        key(&mut m, back);
        assert_eq!((m.keep, m.screen), (None, Screen::Assign));
        key(&mut m, back);
        key(&mut m, Press { down: true, ..default() });
        key(&mut m, ok);
        assert_eq!(m.screen, Screen::Mode, "undone: the match's seats stand");
        let mut m = fresh();
        for k in [ok, right, ok, back, ok] {
            key(&mut m, k);
        }
        assert_eq!((m.screen, &m.seats[..2]), (Screen::Chars, &[Some(Dev::Pad(a)), Some(Dev::Keys)][..]), "kept");
        // no change: ○ just leaves
        let mut m = fresh();
        key(&mut m, back);
        assert_eq!((m.keep, m.screen), (None, Screen::Mode));
    }

    /// M124: online doubles, this machine plays 2P (keyboard) and 4P (pad a), the other machine 1P and 3P. The
    /// keyboard leads (the first local seat), its → swaps the two local players' controllers past the other machine's
    /// seat, nobody takes themselves off or joins another machine's seat, and the cards are the match's characters.
    #[test]
    fn online_swaps_only_its_own_seats() {
        let [a, b] = [5, 7].map(|n| Entity::from_raw_u32(n).unwrap());
        let ours = [false, true, false, true];
        let seats = [None, Some(Dev::Keys), None, Some(Dev::Pad(a))];
        let mut m = Menu { screen: Screen::Assign, doubles: true, seats, bots: ours.map(|h| !h), paused: true, net_pause: Some([true, false, true, false]), ..default() };
        m.sel = m.first_seat();
        assert_eq!((m.sel, m.lead()), (1, Some(Dev::Keys)));
        assert!((0..4).all(|p| !m.droppable(p)));
        m.step(Dev::Keys, Press { ok: true, ..default() });
        m.step(Dev::Keys, Press { right: true, ..default() });
        assert_eq!(m.seats, [None, Some(Dev::Pad(a)), None, Some(Dev::Keys)]);
        m.step(Dev::Pad(b), Press { ok: true, ..default() });
        assert!(!m.seats.contains(&Some(Dev::Pad(b))));
        m.sel = 3;
        m.step(Dev::Keys, Press { page: true, ..default() });
        assert_eq!(m.seats[3], Some(Dev::Keys));
        // match players 0..3 play characters 0, 3, 5, 9; the seats 1P 2P 3P 4P are match players 0 2 1 3
        roster_from_match(&mut m, &[0, 3, 5, 9], &[0, 1, 2, 3], None, [false, false, true, false], None, &mut Vec::new());
        let picks: Vec<_> = m.players.iter().map(|p| (super::super::GRID[p.cursor].0, p.costume, p.swap, p.ready)).collect();
        assert_eq!(picks, [(0, 0, false, true), (5, 2, true, true), (3, 1, false, true), (9, 3, false, true)]);
    }

    /// A row changes and saves; Back on a Settings tab goes to `Screen::Main`, which `after` takes as closing.
    #[test]
    fn back_returns_to_pause() {
        let aspect = super::super::options::page(Screen::Display).iter().position(|o| *o == super::super::options::Opt::Aspect).unwrap();
        let mut m = Menu { screen: Screen::Display, sel: aspect, ..default() };
        // B498: ✕ opens Aspect Ratio's list, ↓ moves to the next, ✕ picks it
        m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
        m.step(super::super::Dev::Keys, Press { down: true, ..default() });
        let fx = m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
        assert!(m.settings.aspect == 1 && fx.contains(&super::super::Effect::SaveSettings));
        m.step(super::super::Dev::Keys, Press { back: true, ..default() });
        assert_eq!(m.screen, Screen::Main);
    }

    /// B139: the overlay's systems run in an app with only what a match has (no main menu): open Settings, toggle
    /// Menu Music (not the Aspect Ratio: `after` stores that in a global) on the Sound tab, Back to the
    /// pause menu, no panic. `settings.txt` goes beside the ISO, so a linked copy in a temp directory keeps the
    /// user's. Needs the ISO at the repository root, skipped without.
    #[test]
    fn open_change_back_in_a_match() {
        let iso = hst_data::fixture::ISO_PATH;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("hst-b139-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("game.iso");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(std::fs::canonicalize(iso).unwrap(), &link).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), bevy::input::InputPlugin));
        app.init_asset::<Image>().init_resource::<bevy::clipboard::Clipboard>().init_resource::<crate::graphics::Graphics>();
        app.insert_resource(Args { iso: link.to_string_lossy().into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.add_plugins(controls::plugin);
        plugin(&mut app);
        app.update();
        app.world_mut().resource_mut::<PauseSettings>().open();
        app.update();
        let was = app.world().resource::<Menu>().settings.menu_music;
        // the Sound tab (2), then its Menu Music row (5)
        app.world_mut().resource_mut::<super::super::pointer::Pending>().0.push((super::super::pointer::Act::Tab(2), true));
        app.update();
        // an On/Off row flips on one tap
        app.world_mut().resource_mut::<super::super::pointer::Pending>().0.push((super::super::pointer::Act::Row(5, super::super::pointer::OK), true));
        app.update();
        assert_eq!(app.world().resource::<Menu>().settings.menu_music, !was, "Menu Music didn't change");
        assert!(std::fs::read_to_string(dir.join("settings.txt")).is_ok(), "settings not saved");
        app.world_mut().resource_mut::<super::super::pointer::Pending>().0.push((super::super::pointer::press(|k| k.back = true), true));
        app.update();
        assert!(!app.world().resource::<PauseSettings>().open, "Back didn't return to the pause menu");
        app.update();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
