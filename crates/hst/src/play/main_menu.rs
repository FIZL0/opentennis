//! The main menu (remaster-only flow in the original menus' art): Local, Online, Settings and Quit (not on web or the phone apps). Local goes through
//! singles/doubles, controller assignment, the character select (a cursor per player, at once) and the match
//! confirmation (court, sets, games, umpire), then starts the match as a child process of this executable with the
//! choices as flags (`--chars`, `--outfits`, `--umpire`, `--pads`, …) and comes back here when it ends.
//!
//! Art and text come from the disc: walls, titles and labels from `MENU/MENUxx.XB0`, the font from `word.tm2`, the
//! descriptions and names from `message0.dat`, the grades from the MENU overlay (`exe::Menu`), the play style from
//! TParam.csv. Settings (each enhancement on or off, and the graphics settings, `graphics.rs`) live in `settings.txt`
//! beside the disc image.
//!
//! Who plays: the device that chose Local is player 1; in the assignment the other pads and the keyboard join with ✕
//! (the first free seat, ←/→ to change seat, ○ or its seat's ✕ to leave; on the character select ✕ holds the seat open
//! for the next device's ✕, B238), up to four humans, any device on any seat; 1P's ←→ and △ add a computer player
//! to a free seat (or take it off, B216), and the seats left empty are filled at Start like an online lobby's (the
//! first characters nobody has). Player slots in the match: singles 1P→0, 2P→1;
//! doubles 1P→0, 2P→2 (1P's partner), 3P→1, 4P→3. In the character select a costume someone has locked in (ready)
//! is closed to everyone else on that character (B66: landing on it moves on to the next free costume, L1 / R1 pass
//! it, and a character with none free is drawn dark and passed over by the cursor); the computer players added are
//! picked by player 1 after the humans. B368: the select is one column per player (`roster`), each browsing and
//! scrolling the roster on its own device, its stats card always up (△ opens its name picker, B371).
//! `HST_MENU=<screen>` (main, rematch = main with a Rematch card, settings, graphics, sound, controls, mode, assign, chars, coms = chars with 1P ready (the COM cards), coms-human = coms with 2P's computer on the Human-like CPU's Pro level (F71f), coms-random / confirm-random = 2P's computer readied on Random, chars-random = 1P on the Random card, names / names-type / names-card = chars with 1P named and its name picker open on the list / typing / closed (B371, B541), attrs / mods-attrs = chars / mods (B368: the stats card is always up), roster1–roster4 = 1–4 humans (B368), roster4-names = four humans all typing a name (B577), roster2-favs / roster4-favs = them with four favorites, 1P in Favorites and 2P on the last section (B382), roster2-deep = 2P's column scrolled to a mod far down, lobby-bot = the host's lobby with a computer player, lobby-singles = a singles lobby (B490), lobby-wait = the host's lobby waiting on a player choosing about a mod (B281), lobby-fetching = the host's lobby with a player still downloading a mod (M122), confirm-court = confirm on Nakagawa River Courts (B192), confirm-handicap = confirm with 1P on one weight and 2P on two, 1P's plate chosen (B40g1), umpires-mod / confirm-umpire-mod = the umpire select / confirm on the first umpire mod (M8f3), courts-mod / confirm-court-mod = the court select / confirm on the first court mod (M8f6), chars4 = four humans on one portrait, mods = chars with 1P on the first mod, main-mods = main with the Mods row highlighted, main-update = main with B317's New version card highlighted (with `HST_LATEST`), rematch-update = both cards (M97), main-extras / extras = main on Extras / the Extras screen (M97), confirm, sets / games = confirm with that pill picked, assign-moved = assign with 1P moved to 3P, pending (B437), assign-drag = assign in doubles with 1P's card dragged most of the way onto 2P's pad (B597), name / relay-url = Settings › Online & Mods' name keys / Relay's Own relay... URL keys (F55), renderer = Display with the Renderer switch's confirm popup up (B327), rendering = Graphics with the Rendering switch's (Software) popup up (B707), takeover / takeover-toast = main with the pad takeover prompt up / its Yes's toast (M127), graphics-list / graphics-fps = Graphics with Preset's / Frame Limit's dropdown open (B498)) opens on that screen (for `--shot`).
//!
//! Custom characters (remaster-only): every standard mod under `mods/` beside the disc image (`mods::list`) is on a
//! second page of the select, switched for everyone by Tab / □: B133: a grid like the disc characters', as many
//! columns and rows a page as the window fits (B190, [`Grid`]) in one framed group, each a face icon (`inspect::face_icon`, cut from the mod's baked
//! costume-0 preview, blank until that's baked) with its name under it, the players' hands and tags on it as on the
//! disc grid (←→ one, ↑↓ a row). A card on a mod shows its 3D preview, its name in `word.tm2`, its TParam.csv row's
//! play style and its power and footwork grades; its costumes are `mod.json`'s. Picked, it plays that match slot
//! (`--slot-mod N DIR`, `--chars` the donor), and a costume readied on is closed to the others as on the disc.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use hst_data::{iso::Iso, xb::Archive};
use hst_sim::sound;
use std::sync::Arc;

use super::controls::{self, Action, Bindings, Seat};
use super::widescreen::Anchor;
use crate::Args;
use crate::graphics::Graphics;
use crate::mods_online::Ask;
use crate::audio::{Sound, SoundBank, Volumes};

pub use super::widescreen::ASPECT;
pub(crate) use previews::face;

pub(super) mod cursor;
pub(crate) mod flame;
pub(crate) mod legend;
mod child;
mod safe_reach;
mod pad_lane;
mod auto_size;
mod confirm;
/// F131: the menu's monochrome UI icons.
mod ui_icons;
/// M195: the main menu's Continue card's saves and the Continue screen.
mod continue_cup;
mod continue_rematch;
mod continue_screen;
/// F22: Challenge and Gauntlet pick on the normal character select.
mod contest;
/// F22: the Clubhouse main menu (tiles, mascots, the player card).
mod clubhouse;
mod extras;
mod frame;
mod handicap;
mod hints_page;
// F14: a Challenge match's launch
mod challenge_cards;
mod challenge_match;
/// F13: Challenge mode's screens (`challenge_screen.rs`): the match list by class, the conditions, the pick, the result.
mod challenge_screen;
/// F41: the Daily challenge on the Online menu (`daily_challenge.rs`): the day's tiers, the run, the leaderboard.
mod daily_challenge;
/// B942: the grades a pick really plays at, where a rule or a tier changes them (`played_grades.rs`).
mod played_grades;
mod arena;
mod backdrop;
mod soft_backdrop;
mod match_panel;
mod match_card;
mod home;
mod home_flow;
mod look;
mod last_picks;
mod names;
pub(super) mod offbeat;
mod online;
mod options;
mod osk;
mod over;
mod pill_words;
mod settings_pill;
mod tap_area;
mod pad_pills;
mod mods_kind;
mod mods_screen;
mod pointer;
mod tabs;
mod trace;
mod umpire_mods;
mod umpire_picker;
mod court_mods;
pub(super) mod court_picker;
mod disc_text;
pub(super) mod pause;
mod plate_emote;
mod assign;
mod assign_drag;
mod card_carry;
mod card_remove;
mod assign_shake;
mod previews;
mod roster;
mod rules_note;
mod slide;
mod splash;
mod takeover;
mod touch_seat;
mod update_ask;
mod title_bar;
/// F8: Tournament mode's pages (`tour.rs`) and their layout (`tour_screen.rs`).
mod tour;
mod tour_screen;
/// F90: a cup match's select as the normal roster (card moves, who plays each entrant).
mod tour_roster;
/// F7: Gauntlet mode (`gauntlet.rs`): the rank ladder, its pages and the best run.
mod gauntlet;
mod cloud_save;
mod menu_impl;
mod menu_main_step;
mod start_settings;
mod menu_assign_step;
/// F75: drop-in players over a paused match's controller assignment.
mod drop_in;
mod menu_chars_step;
mod brain;
mod mode_local;
/// B799: the COM cursor of a human picking for a computer player (`com_cursor.rs`).
mod com_cursor;
/// B828a: computer players join the local select on 1P's ✕ on an open card (`com_join.rs`).
mod com_join;
mod menu_confirm_step;
mod menu_match;
mod first_serve;
mod render;
mod setup;
mod step_sys;
mod report_mode;
mod rumble_default;
use render::*;
use setup::*;
use step_sys::*;

/// Characters on the select screen.
const CHARS: usize = 14;
/// Costumes per character (`--outfits` 0..9).
const COSTUMES: usize = 10;
/// The select grid: character and face centre on the 640×448 screen (beginner row, intermediate cluster, expert row).
const GRID: [(usize, f32, f32); CHARS] = [
    (0, 232.0, 128.0),
    (1, 300.0, 128.0),
    (2, 368.0, 128.0),
    (5, 435.0, 128.0),
    (13, 232.0, 242.0),
    (4, 300.0, 209.0),
    (3, 368.0, 209.0),
    (6, 435.0, 242.0),
    (7, 300.0, 278.0),
    (12, 368.0, 278.0),
    (8, 232.0, 360.0),
    (9, 300.0, 360.0),
    (10, 368.0, 360.0),
    (11, 435.0, 360.0),
];

/// B217: the dice for a Random pick (never the match's RNG); T35: the bug recording's, on the session's seed.
fn dice() -> u64 {
    crate::bug_record::dice()
}

/// B296 / B368: the menus' layout on the window's view, in the centred 640×448 space reaching past it on the sides
/// (and into a tall window's letterbox): the select's view (its player columns, `roster::columns`); `strip` and
/// `detail` are the lobby's and confirm screens' (`reach`, `split`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Grid {
    /// The select's room: left, top, right, bottom (down to the legend strip).
    view: [f32; 4],
    strip: [f32; 4],
    detail: [f32; 4],
    /// How far the view reaches past each side of the 4:3 screen (640 units; B297's main screen).
    extra: f32,
    /// B924: the window and the touch pad around the view (`safe_reach`).
    reach: safe_reach::Reach,
}

impl Default for Grid {
    fn default() -> Self {
        Grid::fit(4.0 / 3.0)
    }
}

impl Grid {
    /// The layout on a view `aspect` wide.
    fn fit(aspect: f32) -> Self {
        Grid::fit_at(aspect, 1.0)
    }

    /// The layout on a view `aspect` wide at Menu Size `k` (the view `1 / k` as many units across and down).
    fn fit_at(aspect: f32, k: f32) -> Self {
        let (share, vshare) = super::widescreen::menu_shares(aspect, k);
        // how far the view reaches past the 4:3 screen on each side, in its units
        let ex = (640.0 / share - 640.0) / 2.0;
        let ey = (448.0 / vshare - 448.0) / 2.0;
        let (left, right, top, bottom) = (12.0 - ex, 628.0 + ex, -ey, 398.0 + ey);
        let w = right - left;
        // the lobby's and confirm screen's (B296's strip and detail panel)
        let strip = [left, top + 46.0, w, 70.0];
        let y = top + 124.0;
        let detail = if aspect >= 1.0 {
            let dw = 200.0f32.min(w * 0.4);
            [right - dw, y, dw, bottom - y]
        } else {
            [left, y + 8.0, w, bottom - y - 8.0]
        };
        Grid { view: [-ex, -ey, 640.0 + ex, 432.0 + ey], strip, detail, extra: ex, reach: Default::default() }
    }
}

/// B608: logical px a touch screen's Auto Menu Size gives the 448-unit screen at least (`Settings::menu_scale`).
/// B1079: 560 (was 440), so a phone's words and pills read comfortably on a 6 inch screen.
const PHONE_SCREEN: f32 = 560.0;
/// B1079: the largest Auto Menu Size on a touch screen (was 130%).
const PHONE_MOST: f32 = 1.4;

/// B608: the largest Menu Size up to `k` that `screen` lays out whole at on a view `aspect` wide. A Settings page
/// grows until its rows would squeeze (`options::rows_fit`); the rest re-lay out on the view (`Grid`; B695: the title,
/// the main menu, Online, the lobby list, the code keyboard and Extras too) and take any size.
fn fit_scale(screen: Screen, aspect: f32, k: f32) -> f32 {
    let (s, v) = super::widescreen::menu_shares(aspect, 1.0);
    let whole = 1.0 / s.max(v);
    if k <= whole {
        return k;
    }
    match screen {
        s if s == Screen::Controls || !options::page(s).is_empty() => {
            let mut t = k;
            while t > whole && !options::rows_fit(&Grid::fit_at(aspect, t), s) {
                t = (t - 0.05).max(whole);
            }
            t
        }
        // B616: the select and the confirm screen until their cards keep their least height over the strip; B1147:
        // both at one size, and the pages that open the select with it, so the top bar keeps its size
        s if roster::fit::shares_select(s) => roster::fit::select_scale(aspect, k, whole),
        _ => k,
    }
}

/// Keeps `Menu::grid` fitted to the window and the roster, live on resize; applies the Aspect Ratio setting live
/// (B117); B306: keeps the select's scroll on the shown player.
fn fit_grid(window: Query<&Window, With<PrimaryWindow>>, mut menu: ResMut<Menu>) {
    super::widescreen::ASPECT.store(menu.settings.aspect, std::sync::atomic::Ordering::Relaxed);
    super::widescreen::MARGIN.store(menu.settings.safe_area, std::sync::atomic::Ordering::Relaxed);
    super::key_hints::ON.store(menu.settings.key_hints, std::sync::atomic::Ordering::Relaxed);
    super::split_view::STACKED.store(menu.settings.split_stacked, std::sync::atomic::Ordering::Relaxed);
    legend::LAYOUT.store(menu.settings.button_icons, std::sync::atomic::Ordering::Relaxed);
    let Ok(w) = window.single() else { return };
    let k = menu.settings.apply_menu_scale_on(w, menu.screen);
    // B952: the online lobby a size smaller on a phone on its side, so it fits between the touch pad's stick and face buttons
    let aspect = super::widescreen::aspect(w);
    // B975: the online lobby and select at one size from the window alone, whatever the room holds
    let k = online::lobby_scale::scale(&menu, aspect, k);
    let k = pad_lane::scale(menu.bypass_change_detection(), k, |t| Grid { reach: safe_reach::of_window(w, t), ..Grid::fit_at(aspect, t) });
    super::widescreen::MENU_SCALE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed);
    let g = Grid { reach: safe_reach::of_window(w, k), ..Grid::fit_at(super::widescreen::aspect(w), k) };
    let resized = menu.grid != g;
    if resized {
        menu.grid = g;
        assign_drag::demo(&mut menu);
        card_carry::demo(&mut menu);
        card_remove::demo(&mut menu);
        com_join::demo(&mut menu);
    }
    // B368: each column's grid scrolls to its player's tile when it moves (or the window changes), else stays where
    // the wheel or a drag left it
    if menu.screen == Screen::Chars {
        for p in 0..menu.players() {
            if resized || menu.followed[p] != Some(menu.grid_cell(p)) {
                menu.follow_grid(p);
            }
        }
    }
    // B975a: the online lobby's rows area keeps the cursor on view where it scrolls
    if online::lobby_scroll::follow(menu.bypass_change_detection()) {
        menu.set_changed();
    }
    // B297: the main screen's New in the store column, on a window wide enough for it
    // (and for the Mods row's Updates and Store facts while it's highlighted: the listing is cached an hour)
    // (M135: and whenever a store mod is installed, for the Update all card)
    let mods_row = menu.main_rows().get(menu.sel) == Some(&home::Row::Mods) || mods_screen::from_store(&menu);
    if menu.screen == Screen::Main && (mods_row || home::columns(menu.grid.extra).3.is_some()) && mods_screen::store_len(&menu).is_none() {
        menu.want_store();
    }
}
/// The original's courts on the confirm screen (names `message0` 276 + 2k, descriptions 581 + 2k).
const COURTS: usize = 11;
/// Each court's surface on the confirm screen (0 grass, 1 clay, 2 hard; `hst_sim::ball::COURTS` bounces the same).
const SURFACE: [usize; COURTS] = [1, 1, 1, 2, 0, 0, 2, 0, 1, 0, 2];
/// The umpires; the value after the last court or umpire is a random pick (`Menu::venue`).
const UMPIRES: usize = 5;
/// The court picker's strip order (the original's tiles 1–11 as courts k), then our Random.
const STRIP: [usize; COURTS] = [0, 3, 5, 1, 7, 8, 10, 9, 2, 6, 4];
/// Sets on the confirm screen (sets played; to win: (n + 1) / 2).
const SETS: [i32; 3] = [1, 3, 5];
/// Games to win a set on the confirm screen: the original's 2, 4 or 6 (its option steps by 2 and stops at the ends, B212).
const GAMES: [i32; 3] = [2, 4, 6];
/// Player colours: 1P pink, 2P orange, 3P blue, 4P green (`CharacterSelect2_03`'s cards, same order).
pub(super) const COLOURS: [[f32; 3]; 4] = [[128.0, 60.0, 90.0], [128.0, 80.0, 20.0], [40.0, 90.0, 128.0], [70.0, 115.0, 30.0]];
pub(super) use super::word_label::FONT;

/// P53: the Auto preset's pick for this device (`graphics::pick`), logged.
pub(super) fn auto_graphics() -> Graphics {
    let d = crate::graphics::Device::here(touch_page());
    let g = crate::graphics::pick(&d);
    info!("auto graphics: {d:?} → {} ({}% scale, shadows {}, msaa {})", g.preset(), g.scale, g.shadows.name(), crate::graphics::msaa_name(g.msaa));
    g
}

/// P53: the Auto preset's timing (`graphics::auto_tune`) saves what it stepped down to; the rest of settings.txt (the
/// window, Show FPS too) stays as it is.
pub(crate) fn save_graphics(iso: &str, g: Graphics) {
    let path = Settings::path(iso);
    let mut s = crate::store::read_to_string(&path).map_or_else(|_| Settings::default(), |t| Settings::parse(&t));
    s.graphics = Graphics { windowed: s.graphics.windowed, show_fps: s.graphics.show_fps, ..g };
    if let Err(e) = crate::store::write(&path, s.text()) {
        warn!("{}: {e}", path.display());
    }
}

// ---------------------------------------------------------------- settings

/// The enhancements, each on or off (all on by default), the graphics settings, the volumes (B235) and the aspect
/// ratio (B117, a `widescreen::ASPECTS` index) and what to do with an online lobby's mods (B289: the lobby's
/// prompt asks, or its "Always download" / "Never download" answer) and the browser build's renderer (B273, a
/// `RENDERERS` index; web/index.html reads it from settings.txt in localStorage) and the confirm screen's last umpire
/// pick (B191: `UMPIRES` is Random, the first-time and fallback choice) and the Menu Size (`MENU_SIZES`: 0 Auto,
/// else tenths) and how many store downloads run at once (B339: 0 Auto, [`Settings::downloads_at_once`]) and the
/// pads' button icons (B362: a `legend::LAYOUTS` index, 0 Auto) and Updates' Always (M140: a found update installs by
/// itself; Never is `update_check` off), saved in `settings.txt`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Texture Replacements (off: `--no-upscale`).
    upscaled_textures: bool,
    menu_music: bool,
    /// The match's music (`--music`); an older `settings.txt`'s one Music switch keeps meaning this.
    music: bool,
    /// Upscaled Downloads (B227): the mod store downloads mods' `textures/upscaled/` sets (≈ 90% of a mod's size).
    /// It follows Texture Replacements (when settings.txt lacks it, and when that switch is flipped) unless
    /// switched itself.
    upscaled_downloads: bool,
    /// B301: the match's keyboard hints (`play::key_hints`).
    key_hints: bool,
    /// B118: the on-screen pad's buzz on each press (`web/touch.js`).
    vibration: bool,
    /// B1004: Fixed Stick: the on-screen stick keeps its circle in a match too (`touch_pad::FIXED_STICK`).
    touch_fixed_stick: bool,
    /// B1004: where Edit Touch Layout moved the on-screen pad's face buttons and stick, and their sizes.
    touch_custom: super::touch_pad::CustomLayout,
    /// B374: look for a newer release at start (`crate::update`).
    update_check: bool,
    /// B474: the emotes' voice lines heard (`audio::EMOTE_VOICES`).
    emote_voices: bool,
    /// added3: the voices' language (a `voices::LANGS` index; 0 the disc's own).
    voice_language: u8,
    /// M175: Settings → Gameplay → Rules (a `rules_choice::RULES` index; 0 the main disc's own).
    rules: u8,
    /// M176: Settings → Gameplay → Match Speed (60, or 50 for the European original; `match_speed`).
    match_speed: u32,
    /// F107: Settings → Gameplay → Instant Replays and Replays per Point (`replay_choice`).
    replays: crate::replay_choice::Choice,
    /// Split screen's halves stacked (Horizontal) instead of side by side (`split_view::STACKED`).
    split_stacked: bool,
    /// M172: controllers rumble on hits, hard serves' landings and the ball hitting the player (`play::rumble::ON`).
    match_rumble: bool,
    graphics: Graphics,
    volumes: Volumes,
    /// A `widescreen::ASPECTS` index.
    aspect: u8,
    online_mods: Ask,
    /// A `RENDERERS` index.
    renderer: u8,
    umpire: u8,
    /// 0 Auto, else tenths (`MENU_SIZES`).
    menu_size: u8,
    /// Downloads at Once: 0 Auto ([`Settings::downloads_at_once`]).
    downloads: u8,
    /// B737: Settings → Online & Mods → Netplay Delay: 0 Auto, else this machine's input delay in ticks (1..=4).
    net_delay: u8,
    /// A `legend::LAYOUTS` index, 0 Auto.
    button_icons: u8,
    keep_downloads: Ask,
    /// Updates' Always.
    updates_always: bool,
    /// B608: a `SAFE_AREAS` value (`widescreen::MARGIN`).
    safe_area: u8,
    /// B707: Graphics → Rendering's Software (`render_mode`), from the next start.
    software: bool,
}
/// B273: the browser's renderer setting, each as its settings.txt / web/index.html word and its Settings row's word
/// (B316: the row's value and choices both come from here): Auto (WebGPU when the browser has an adapter), WebGPU,
/// WebGL2.
const RENDERERS: [(&str, &str); 3] = [("auto", "Auto"), ("webgpu", "WebGPU"), ("webgl2", "WebGL2")];
/// The Menu Size setting's values: Auto (0), then 50% to 150% in tenths.
const MENU_SIZES: [u8; 12] = [0, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// B608: the Safe Area setting's values (`widescreen::MARGIN`): Auto (the device's), None, then margins of 1% to 20%
/// of the screen (in halves of a per cent; F80: 12.5% to 20% for TVs that crop more).
const SAFE_AREAS: [u8; 12] = [super::widescreen::AUTO_MARGIN, super::widescreen::NO_MARGIN, 2, 4, 6, 8, 10, 14, 20, 25, 30, 40];

/// A `SAFE_AREAS` value as the Safe Area row and settings.txt say it.
fn safe_area_name(m: u8) -> String {
    match m {
        super::widescreen::AUTO_MARGIN => "Auto".into(),
        super::widescreen::NO_MARGIN => "None".into(),
        m => format!("{}%", m as f32 / 2.0),
    }
}

/// B339: the most store downloads the Downloads at Once setting allows: 8 on desktop, 4 in a browser, 2 on a phone.
fn max_downloads() -> usize {
    if touch_page() {
        2
    } else if cfg!(target_arch = "wasm32") {
        4
    } else {
        8
    }
}

/// Auto, but 16:9 on a phone's browser (B117: played by touch). The phone apps fit Auto into the safe area (M106).
fn default_aspect() -> u8 {
    if touch_page() && !cfg!(any(target_os = "ios", target_os = "android")) { 2 } else { 0 }
}

impl Default for Settings {
    /// Texture replacements and menu music on, match music off (user 2026-10-12); key hints on (B301);
    /// vibration on (B118); update check on (B374); emote voices on (B474); the umpire Random (B191).
    fn default() -> Self {
        Settings {
            upscaled_textures: true,
            menu_music: true,
            music: false,
            upscaled_downloads: true,
            key_hints: true,
            vibration: true,
            touch_fixed_stick: false,
            touch_custom: super::touch_pad::CustomLayout::DEFAULT,
            update_check: true,
            emote_voices: true,
            voice_language: 0,
            rules: 0,
            match_speed: 60,
            replays: crate::replay_choice::Choice::default(),
            split_stacked: false,
            match_rumble: true,
            graphics: Graphics::default(),
            volumes: Volumes::default(),
            aspect: default_aspect(),
            online_mods: Ask::Each,
            renderer: 0,
            umpire: UMPIRES as u8,
            menu_size: 0,
            downloads: 0,
            net_delay: 0,
            button_icons: 0,
            keep_downloads: Ask::Each,
            updates_always: false,
            safe_area: super::widescreen::AUTO_MARGIN,
            software: false,
        }
    }
}

impl Settings {
    /// The on/off switches by their settings.txt names, in the file's order. Their rows are on the Settings screen's
    /// pages (`options.rs`).
    fn switches(&mut self) -> [(&'static str, &mut bool); 11] {
        [
            ("upscaled_textures", &mut self.upscaled_textures),
            ("menu_music", &mut self.menu_music),
            ("music", &mut self.music),
            ("upscaled_downloads", &mut self.upscaled_downloads),
            ("key_hints", &mut self.key_hints),
            ("vibration", &mut self.vibration),
            ("touch_fixed_stick", &mut self.touch_fixed_stick),
            ("update_check", &mut self.update_check),
            ("emote_voices", &mut self.emote_voices),
            ("split_stacked", &mut self.split_stacked),
            ("match_rumble", &mut self.match_rumble),
        ]
    }

    fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let (mut downloads, mut aspect, mut wide) = (None, None, None);
        crate::mods_textures::set_order(Default::default());
        let mut never = false;
        for (k, v) in text.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
            if crate::mods_textures::setting(k, v) {
                // M5a: the texture packs' order, kept in `mods_textures`
            } else if k.trim() == "online_mods" {
                s.online_mods = Ask::parse(v).unwrap_or(s.online_mods);
            } else if k.trim() == "keep_downloads" {
                s.keep_downloads = Ask::parse(v).unwrap_or(s.keep_downloads);
            } else if k.trim() == "updates" {
                // M140: Settings → Updates; its Never is Check for Updates off
                never = Ask::parse(v) == Some(Ask::Never);
                s.updates_always = Ask::parse(v) == Some(Ask::Always);
            } else if k.trim() == "umpire" {
                s.umpire = v.trim().parse().ok().filter(|&u| u as usize <= UMPIRES).unwrap_or(UMPIRES as u8);
            } else if k.trim() == "menu_size" {
                s.menu_size = v.trim().trim_end_matches('%').parse::<u8>().ok().map(|p| p / 10).filter(|t| MENU_SIZES.contains(t)).unwrap_or(0);
            } else if k.trim() == "safe_area" {
                s.safe_area = SAFE_AREAS.iter().copied().find(|&m| safe_area_name(m).eq_ignore_ascii_case(v.trim())).unwrap_or(s.safe_area);
            } else if k.trim() == "downloads_at_once" {
                s.downloads = v.trim().parse::<u8>().ok().filter(|&n| n as usize <= max_downloads()).unwrap_or(0);
            } else if k.trim() == "button_icons" {
                s.button_icons = legend::LAYOUTS.iter().position(|l| l.1 == v.trim()).unwrap_or(0) as u8;
            } else if k.trim() == "rendering" {
                s.software = crate::render_mode::MODES.iter().position(|r| r.0 == v.trim()).unwrap_or(0) == 1;
            } else if k.trim() == "renderer" {
                s.renderer = RENDERERS.iter().position(|r| r.0 == v.trim()).unwrap_or(0) as u8;
            } else if k.trim() == "aspect" {
                aspect = super::widescreen::ASPECTS[..super::widescreen::aspect_choices()].iter().position(|a| *a == v.trim()).map(|i| i as u8);
            } else if k.trim() == "widescreen" {
                // before B117's aspect ratio: on was Auto, off the 4:3 picture
                wide = Some(if v.trim() == "off" { 1 } else { 0 });
            } else if let Some((name, on)) = s.switches().into_iter().find(|(n, _)| *n == k.trim()) {
                *on = v.trim() != "off";
                downloads = downloads.or((name == "upscaled_downloads").then_some(*on));
            } else if k.trim() == "touch_layout" {
                // F137: the Classic layout is gone; an old line is read and ignored, never written
            } else if s.touch_custom.parse(k.trim(), v) {
            } else if k.trim() == "uncapped_fps" {
                // before the graphics settings: off waited for the display
                s.graphics.vsync = v.trim() == "off";
            } else {
                s.graphics.set(k, v);
            }
        }
        // P63: an older build's Steam Deck preset (Low shadows) moves up to the current one
        s.graphics = s.graphics.upgrade_saved(text);
        // before Character Shading: settings that are a preset's take the preset's value
        if !text.contains("character_shading")
            && let Some((_, p)) = Graphics::PRESETS.iter().find(|(_, p)| s.graphics.keep(*p) == Graphics { shading: p.shading, ..s.graphics })
        {
            s.graphics.shading = p.shading;
        }
        s.upscaled_downloads = downloads.unwrap_or(s.upscaled_textures);
        s.aspect = aspect.or(wide).unwrap_or(s.aspect);
        s.volumes = Volumes::parse(text);
        s.update_check &= !never;
        crate::update::CHECK.store(s.update_check, std::sync::atomic::Ordering::Relaxed);
        crate::update::ALWAYS.store(s.updates_always, std::sync::atomic::Ordering::Relaxed);
        crate::audio::EMOTE_VOICES.store(s.emote_voices, std::sync::atomic::Ordering::Relaxed);
        s.match_rumble = rumble_default::migrate(text, s.match_rumble);
        crate::play::rumble::ON.store(s.match_rumble, std::sync::atomic::Ordering::Relaxed);
        s.voice_language = crate::voices::parse_setting(text);
        crate::voices::choose(s.voice_language);
        s.rules = crate::rules_choice::parse_setting(text);
        crate::rules_choice::choose(s.rules);
        s.match_speed = crate::match_speed::parse_setting(text);
        crate::match_speed::choose(s.match_speed);
        s.replays = crate::replay_choice::parse_setting(text);
        crate::replay_choice::choose(s.replays);
        s.net_delay = net_delay_setting(text);
        crate::play::netplay::choose_delay(s.net_delay as usize);
        s.touch_live();
        s
    }

    fn text(&self) -> String {
        let mut s = *self;
        let on: String = s.switches().iter().map(|(n, on)| format!("{n} = {}\n", if **on { "on" } else { "off" })).collect();
        let touch = self.touch_custom.text();
        format!("aspect = {}\n", super::widescreen::ASPECTS[self.aspect as usize]) + &on + &touch + &format!("online_mods = {}\n", self.online_mods.word()) + &format!("keep_downloads = {}\n", self.keep_downloads.word()) + &self.graphics.text() + &self.volumes.text() + &self.renderer_line() + &crate::render_mode::line(self.software) + &format!("umpire = {}\n", self.umpire) + &format!("menu_size = {}\n", if self.menu_size == 0 { "auto".into() } else { format!("{}", self.menu_size as u32 * 10) }) + &format!("safe_area = {}\n", safe_area_name(self.safe_area).to_lowercase()) + &format!("downloads_at_once = {}\n", if self.downloads == 0 { "auto".into() } else { self.downloads.to_string() }) + &format!("button_icons = {}\n", legend::LAYOUTS[self.button_icons as usize].1) + &crate::mods_textures::settings_text() + &crate::update::settings_line(self.update_check, self.updates_always) + &crate::voices::setting_line(self.voice_language) + &crate::rules_choice::setting_line(self.rules) + &crate::match_speed::setting_line(self.match_speed) + &crate::replay_choice::setting_lines(self.replays) + &net_delay_line(self.net_delay) + &rumble_default::line()
    }

    /// B1004: the on-screen pad's settings put to it: Fixed Stick and the player's layout.
    pub(super) fn touch_live(&self) {
        use std::sync::atomic::Ordering;
        super::touch_pad::FIXED_STICK.store(self.touch_fixed_stick, Ordering::Relaxed);
        super::touch_pad::set_custom_layout(self.touch_custom);
    }

    /// B339: how many store installs run at once: the setting, or on Auto 3 on desktop, 2 in a browser, 1 on a
    /// phone (each install in a browser holds its mod in memory until the page has saved it).
    pub(super) fn downloads_at_once(&self) -> usize {
        match self.downloads {
            0 if touch_page() => 1,
            0 if cfg!(target_arch = "wasm32") => 2,
            0 => 3,
            n => (n as usize).min(max_downloads()),
        }
    }

    /// The Menu Size factor for a 640×448 screen `screen_h` px tall at 100%: Auto is 100%, easing to 80% on a tall
    /// view (B969: `auto_size::desktop`, continuous, so the menus follow a window being resized with no jump).
    /// B978/B979: on a desktop `screen_h` is the screen's physical px (`auto_size::measured_h`), so a 4K screen gets 80%
    /// at any OS display scaling; on a touch screen it is logical px (B570, the OS's DPI scale taken out).
    /// B608: on a touch screen Auto is the size that gives the 448 units at least `PHONE_SCREEN` logical px (a
    /// phone's logical px are about 1/160 in on Android and 1/163 in on iOS, so ~3.5 in of glass), up to `PHONE_MOST`:
    /// B1079: a phone held sideways (~390-410 px) gets ~137-140%, a small one (360 px) 140%, a tablet 100%.
    fn menu_scale(&self, screen_h: f32) -> f32 {
        self.menu_scale_on(screen_h, touch_page())
    }

    fn menu_scale_on(&self, screen_h: f32, touch: bool) -> f32 {
        match self.menu_size {
            0 if touch => (PHONE_SCREEN / screen_h.max(1.0)).clamp(1.0, PHONE_MOST),
            0 => auto_size::desktop(screen_h),
            t => t as f32 / 10.0,
        }
    }

    /// Puts the Menu Size factor for window `w` on `screen` in force (`widescreen::MENU_SCALE`, which the menus'
    /// drawing and pointer read) and returns it: B608, no bigger than that screen's layout fits (`fit_scale`).
    fn apply_menu_scale_on(&self, w: &Window, screen: Screen) -> f32 {
        let a = super::widescreen::aspect(w);
        let k = fit_scale(screen, a, self.menu_scale(auto_size::measured_h(super::widescreen::view_size(w).y * super::widescreen::vshare(a), w.scale_factor(), touch_page())));
        super::widescreen::MENU_SCALE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed);
        k
    }

    /// B273: the renderer is the browser build's alone.
    fn renderer_line(&self) -> String {
        if cfg!(target_arch = "wasm32") { format!("renderer = {}\n", RENDERERS[self.renderer as usize].0) } else { String::new() }
    }

    pub(crate) fn path(iso: &str) -> std::path::PathBuf {
        crate::store::settings(iso)
    }

    /// The match's flags for these settings.
    fn flags(&self) -> Vec<String> {
        let on = [(!self.upscaled_textures, "--no-upscale"), (self.music, "--music")].into_iter().filter(|(on, _)| *on).map(|(_, f)| f.to_string());
        on.chain(self.graphics.flags()).collect()
    }
}

/// B737: the settings file's Netplay Delay (`netplay_delay = auto | 1..4`; Auto for anything else).
fn net_delay_setting(text: &str) -> u8 {
    let v = text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "netplay_delay").map(|(_, v)| v.trim());
    v.and_then(|v| v.parse::<u8>().ok()).filter(|&n| (1..=crate::play::netplay::MOST_DELAY as u8).contains(&n)).unwrap_or(0)
}

/// B737: Netplay Delay's line in the settings file.
fn net_delay_line(n: u8) -> String {
    format!("netplay_delay = {}\n", if n == 0 { "auto".into() } else { n.to_string() })
}

// ---------------------------------------------------------------- state

/// An input device: the keyboard or a gamepad.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dev {
    Keys,
    Pad(Entity),
    /// B238: a human's seat on the character select whose device was taken off (✕): the next device's ✕ takes it.
    Open,
}

/// One device's presses this frame (directions already repeated).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Press {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    ok: bool,
    back: bool,
    /// △: a computer player on the seat assignment, an umpire's call; on the select the favorite (B375).
    card: bool,
    /// L1 / R1: the costume.
    prev: bool,
    next: bool,
    /// □ / Tab: on the select 1P's Singles / Doubles swap (B375).
    page: bool,
    /// Start (keyboard: N): the select's name picker (B375); a pad's Start is also ✕ off the select.
    name: bool,
    /// Select / − (keyboard: the camera key, C): the hand toggle.
    hand: bool,
    /// B373: L2 / R2 (keyboard: 1 / 3, over Q / E): the Mods pages' kind tab.
    kind_prev: bool,
    kind_next: bool,
    /// B558: O / R3: the Settings pages over the select and the lobby (`over.rs`).
    settings: bool,
    /// F71f: B / L3: on the select a computer player's brain, Stock CPU or a Human-like CPU level.
    brain: bool,
    /// F71f: Shift+B or a tap on the left of the card's level line: the brain one step back.
    brain_back: bool,
    /// F81: L3 (keyboard: M): the Mode menu on the local Match roster and the online lobby (`mode_local.rs`).
    mode: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    /// B516: the press-start splash a fresh start opens on (`splash.rs`): its first press takes 1P.
    Press,
    /// `bgmm_03` plays on `Press` (the original's title screen), `bgmm_04` on the first three, `bgmm_05` on the next three, `bgmm_06` on Confirm (the MENU overlay's track
    /// switch, measured per screen).
    Main,
    /// B290/B294: the Settings tabs (`options.rs`).
    Display,
    Graphics,
    /// B411: Graphics → Advanced, the speed-up switches (under the Graphics tab).
    Advanced,
    /// B235: the volume sliders.
    Sound,
    Controls,
    /// Online & Mods: what the mod store and online lobbies download.
    ModSettings,
    /// F109: the touch pad's own page (Touch Layout, Fixed Stick, Edit Touch Layout, Vibration), only on a touch
    /// screen (`touch_page`). Before Gameplay so `slide::settings`' `Display..=Gameplay` holds it.
    TouchControls,
    /// M167: how matches play (offline Rules, match rumble); F109: the touch pad's rows moved to `TouchControls`.
    Gameplay,
    Mode,
    Assign,
    Chars,
    Confirm,
    /// Online (`online.rs`): its menu, Find's list, the lobby.
    Online,
    Lobbies,
    Lobby,
    /// Join by Code's code entry (B104).
    Code,
    /// M16: add and remove mods (the browser build's; `mods_screen.rs`).
    Mods,
    /// M97: Extras (`extras.rs`): Donate.
    Extras,
    /// F8: Tournament mode (`tour.rs`): Who's playing?, the Standings, the champion.
    Tournament,
    /// F7: Gauntlet mode (`gauntlet.rs`): the start-rank pick, the ladder between matches, the run over.
    Gauntlet,
    /// F13: Challenge mode (`challenge_screen.rs`): the match list, the pick, the result.
    Challenge,
    /// A match is running (the window is hidden).
    Playing,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Player {
    /// Grid index.
    cursor: usize,
    costume: usize,
    ready: bool,
    /// The custom list's entry, and whether the player is on it (else on the grid).
    pick: usize,
    modded: bool,
    /// Select / −: plays the character with the other hand (`hand_swap`), kept across characters.
    swap: bool,
    /// B217: on the Random card (the ? card until ready; readying draws the pick, `Menu::draw`).
    random: bool,
    /// B800: on the Random card, a computer player's picked difficulty, a rank (`None`: Random, any rank);
    /// readying draws a character and costume that play at it ([`Menu::random_rank`]).
    random_rank: Option<u8>,
    /// B40g1 / F105b: the handicap, five grades and the sweet-spot assist (1P's handicap sheet, `handicap.rs`).
    handicap: crate::grades::Handicap,
    /// B369 / B382: the roster section the cursor is in (`tabs.rs`: a favorite is in two).
    tab: u8,
    /// F147: on a touch screen, a face tapped: the card shows the character's band and its Confirm button
    /// (`roster/touch_band.rs`); till then the band stays folded.
    shown: bool,
}

impl Player {
    fn char(&self) -> usize {
        GRID[self.cursor].0
    }

    /// B346: a seat entering the select: its cursor on the Random card.
    fn fresh() -> Self {
        Player { random: true, ..default() }
    }
}

/// Who a player has on the select: a disc character or the custom roster's entry.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Who {
    Disc(usize),
    Mod(usize),
}

#[derive(Resource, Clone, Debug)]
struct Menu {
    screen: Screen,
    sel: usize,
    settings: Settings,
    doubles: bool,
    /// The device driving each player (menu order 1P..4P); `None` is the computer.
    seats: [Option<Dev>; 4],
    /// B216: the seats 1P added a computer player to (picked on the select by 1P); a seat with no device and no bot
    /// is a COM card on its automatic pick ([`Menu::preset_coms`]). Online, the room's computer seats (`align`).
    bots: [bool; 4],
    /// F71f: each computer player's Human-like CPU level (`None`: the stock CPU, the default); `args` passes it as
    /// `--human-cpu`.
    human_cpu: [Option<hst_sim::bot::dials::Level>; 4],
    players: [Player; 4],
    court: usize,
    sets: usize,
    games: i32,
    umpire: u8,
    /// The match settings' Markers Off: no red or yellow landing marks (`--no-shot-markers`); online, the host's.
    no_marks: bool,
    /// The dice for a random court or umpire, thrown at Start (`venue`).
    roll: u64,
    /// The action waiting for a new key or button (controls screen).
    rebinding: Option<usize>,
    /// B291: the Controls page's chosen column (B609: of its one table): Keyboard & mouse (else Controller).
    keys_tab: bool,
    /// B609: the Controls table's first action on view (`options::controls_top`); a Settings page's first row
    /// (`options::page_top`).
    rows_top: usize,
    /// B975a: how far up the online lobby's rows area is scrolled (menu units; `online::lobby_scroll`).
    lobby_top: f32,
    /// The custom roster.
    mods: Vec<crate::mods::Mod>,
    /// M8f3: the installed umpire mods, on the umpire select after the disc five (`umpire_mods`).
    umpire_mods: Vec<crate::mods_umpire::Umpire>,
    /// M8f6: the installed court mods, on the court select after the disc eleven (`court_mods`).
    court_mods: Vec<crate::mods_court::Court>,
    /// M195: the saved matches (the Continue card and screen).
    saved: continue_screen::Saved,
    /// B400: their pictures, by the same index (`umpire_mods::load`; None: it ships none).
    umpire_pics: Vec<Option<umpire_mods::Pic>>,
    /// B451: whether each umpire mod ships its own voice preview (Preview Voice's calls), by the same index.
    umpire_voices: Vec<bool>,
    /// B451: the umpire picker's rows' places.
    umpire_pick: umpire_picker::Picker,
    /// B401: the court mods' `previews/court.png` sizes (`court_mods::Pics`), by `court_mods` index.
    court_pics: Vec<Option<[f32; 2]>>,
    /// B368: each player's column's first row on view ([`Menu::page`]), and the tile it was last scrolled to
    /// (`Menu::follow`).
    scroll: [usize; 4],
    followed: [Option<Option<Who>>; 4],
    /// F144: each player's card's top band unfolded by a tap on a tile while its grid is scrolled (touch), till the
    /// next drag of that grid folds it back into the slim strip.
    band_open: [bool; 4],
    /// The custom roster's indices, newest installed first (each `mod.json`'s time, read once at startup; folder
    /// order where there's no time, as in the browser): the main screen's Mods picture.
    newest: Vec<usize>,
    /// B296: the player whose pick the select's detail panel shows: the last one to press anything there.
    focus: usize,
    /// M1n: (custom roster entry, costume) whose model failed to load in the select: L1 / R1 pass it, it can't be
    /// readied on.
    broken: std::collections::HashSet<(usize, usize)>,
    /// The Online screens' state; `net.go` is set while the local screens pick this machine's players for Online.
    net: online::View,
    /// The confirmation screen's flame, from P1's pick.
    flame: flame::Flame,
    /// B64: the court or umpire picker is open (on row `sel`), with the value it opened on (○ puts it back).
    picking: Option<usize>,
    /// F105b: the handicap sheet, open on a player's card (`handicap.rs`).
    sheet: Option<handicap::Sheet>,
    /// Concept: the device besides 1P's that tapped the local select's court / umpire strip and drives it.
    foot: Option<Dev>,
    /// B190: the custom grid's fit to the window.
    grid: Grid,
    /// M16: the Mods screen's state.
    add: mods_screen::View,
    /// B254: the assignment screen over a paused match (`pause.rs`): `bots` are the match's computer players, fixed
    /// (no △, never swapped); ✕ takes any device off its seat (1P too, without moving the others up).
    paused: bool,
    /// B269: the roster cell the last pick readied on (`None` inside: the Random card); the next computer player's
    /// cursor starts there.
    last: Option<Option<Who>>,
    /// B428: the roster section that pick was readied in (`Player::tab`): the next computer player's cursor opens
    /// there too (Favorites stays Favorites).
    last_tab: u8,
    /// B297: a local match was started from this menu this session; its setup is still here (the Rematch card).
    rematch: bool,
    /// The umpire picker's Preview Voice presses so far (each plays the next of [`CALLS`]).
    calls: usize,
    /// B326: a Settings page's row is being changed (row `sel`), with the settings it opened on (○ puts them back).
    editing: Option<Settings>,
    /// B327: the Renderer switch's confirm popup is up: the renderer it would switch to and the chosen pill (0 Switch).
    switch: Option<(u8, usize)>,
    /// The Controls page's Reset to defaults? popup is up: its chosen pill (0 Reset, 1 Cancel).
    reset_ask: Option<usize>,
    /// Online pressed while a newer version is out: the suggestion popup's chosen pill (0 Update, 1 Play anyway), and
    /// whether it has been shown this run (it asks once; Play anyway always goes on).
    stale: (Option<usize>, bool),
    /// ○ on the splash: the Quit the game? popup's chosen pill (0 Quit, 1 Stay).
    quit: Option<usize>,
    /// M140: the Update? popup is up over the main menu: its chosen pill (`update_ask::CHOICES`).
    update_ask: Option<usize>,
    /// B498: a many-choice Settings row's dropdown is open (row `sel`, `editing` set): the highlighted choice.
    listing: Option<usize>,
    /// B40g2 (concept): the confirm screen's Offbeat Rules box is up: its chosen rule (`offbeat.rs`).
    rules: Option<usize>,
    /// B616: the local foot's merged Match cell's panel is up (Sets, Games, Markers steppers; `match_panel.rs`).
    match_panel: bool,
    /// B40g2 (concept): the local match's Offbeat Rules (`--offbeat`).
    offbeat: crate::play::offbeat::Offbeat,
    /// B369: the select's favorite characters (`favorites.txt`).
    favs: tabs::Favorites,
    /// B371: the players' names (`names.rs`).
    names: names::Names,
    /// B450: the court picker's rows' places.
    court_pick: court_picker::Picker,
    /// B437: the device that drives the controller assignment once it has moved or taken off a seat there: it keeps
    /// driving it (its own seat change pending, shown on the screen) until it leaves, where the new 1P takes over.
    assign_lead: Option<Dev>,
    /// The assignment: 1P has picked up the focused card's controller (✕); ←→ carry it, ✕ puts it down.
    held: bool,
    /// B597: the assignment's card the mouse is dragging (`assign_drag.rs`).
    drag: Option<assign_drag::Drag>,
    /// The assignment's seats and computer players as it opened, and over a match the Keep / Undo popup's pill.
    assign_was: Option<([Option<Dev>; 4], [bool; 4])>,
    keep: Option<usize>,
    /// B516: the device that took 1P on the splash (`splash.rs`), the one that drives 1P's player.
    p1: Option<Dev>,
    splash: splash::Splash,
    /// P21a: each seat's card's sideways offset on the controller assignment while its pad's right stick moves
    /// (`assign_shake.rs`).
    shake: [f32; 4],
    /// Each seat's controller chip's offset (640×448 units) while it slides over from the seat it came from
    /// (`assign_shake.rs`).
    slide: [[f32; 2]; 4],
    /// The select's / lobby's player columns' offsets while a player who changed sides slides over (`assign_shake.rs`).
    cols: [[f32; 2]; 4],
    /// B564: how bright each seat's press-to-find flash is (1 just pressed, fading to 0), `assign_shake.rs`.
    flash: [f32; 4],
    /// M124: the assignment over an online match's pause: the seats another machine plays. Only this machine's own
    /// seats (the rest are `bots`, fixed) take or swap its pads, and no device is taken off.
    net_pause: Option<[bool; 4]>,
    /// B1172b: the assignment over a paused match: the seats a drop-in may change hands on in that match
    /// (`match_stats::next::drop_in_open`); `None`: a plain local match's.
    match_open: Option<[bool; 4]>,
    /// M127: the pad takeover prompt (`takeover.rs`).
    takeover: takeover::Takeover,
    /// B558: the Settings pages opened from the select or the lobby: the screen and row Back returns to (`over.rs`).
    over: Option<(Screen, usize)>,
    /// M149: each input's last pick, for as long as the game stays open.
    last_picks: last_picks::Picks,
    /// F8: Tournament mode's entry, cup and pages.
    tour: tour::Tour,
    /// F7: Gauntlet mode's picks, run and pages.
    gauntlet: gauntlet::Gauntlet,
    /// F13: Challenge mode's progress, list and pages.
    challenge: challenge_screen::Challenge,
    /// F22: the roster open as a Challenge / Gauntlet pick.
    contest: Option<contest::Contest>,
    /// F22: the setup a Challenge / Gauntlet pick replaced, put back when it is left.
    contest_was: Option<contest::Was>,
    /// F22: the Clubhouse main menu's ball hop and pressed tile.
    club: clubhouse::Club,
    /// B799: the cursors of humans picking for computer players, apart from their cards (`com_cursor.rs`).
    com_cursor: com_cursor::ComCursor,
    /// F32b: Offbeat Rules' First serve: 0 Random, else that player (1P..4P, menu order; `first_serve.rs`).
    first_serve: u8,
    /// F32b: the dice for a Random first server, thrown as the setup reaches the confirm screen (not the match's RNG).
    serve_dice: u64,
    /// F31: the local Ready to play? screen's player card 1P has picked up: the slot it came from (`card_carry.rs`).
    carry: Option<usize>,
    /// F31b: the character select's player card 1P's cursor is up on (↑ above its grid), carrying or not.
    card_hover: Option<usize>,
    /// F81: the local Match roster's Mode menu, up with its cursor on this choice (`mode_local.rs`).
    mode_local: Option<usize>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            screen: Screen::Main,
            sel: 0,
            settings: Settings::default(),
            doubles: false,
            seats: [None; 4],
            bots: [false; 4],
            human_cpu: [None; 4],
            players: [Player::default(); 4],
            court: COURTS, // Random
            sets: 0,
            games: 4,
            umpire: UMPIRES as u8, // B191: Random until a pick is saved
            no_marks: false,
            roll: 0,
            rebinding: None,
            keys_tab: false,
            rows_top: 0,
            lobby_top: 0.0,
            mods: Vec::new(),
            umpire_mods: Vec::new(),
            court_mods: Vec::new(),
            saved: default(),
            umpire_pics: Vec::new(),
            umpire_voices: Vec::new(),
            umpire_pick: default(),
            court_pics: Vec::new(),
            scroll: [0; 4],
            followed: [None; 4],
            band_open: [false; 4],
            newest: Vec::new(),
            focus: 0,
            broken: default(),
            net: online::View::default(),
            flame: flame::Flame::default(),
            picking: None,
            sheet: None,
            foot: None,
            grid: Grid::default(),
            add: default(),
            paused: false,
            last: None,
            last_tab: 0,
            rematch: false,
            calls: 0,
            editing: None,
            switch: None,
            reset_ask: None,
            stale: (None, false),
            quit: None,
            update_ask: None,
            listing: None,
            rules: None,
            match_panel: false,
            offbeat: default(),
            favs: default(),
            names: default(),
            court_pick: default(),
            assign_lead: None,
            held: false,
            drag: None,
            assign_was: None,
            keep: None,
            p1: None,
            splash: default(),
            shake: [0.0; 4],
            slide: [[0.0; 2]; 4],
            cols: [[0.0; 2]; 4],
            flash: [0.0; 4],
            net_pause: None,
            match_open: None,
            takeover: default(),
            over: None,
            last_picks: default(),
            tour: default(),
            gauntlet: default(),
            challenge: default(),
            contest: None,
            contest_was: None,
            club: default(),
            com_cursor: default(),
            first_serve: 0,
            serve_dice: 0,
            carry: None,
            card_hover: None,
            mode_local: None,
        }
    }
}

/// Rows per screen (the main screen's: `Menu::main_rows`).
const CONFIRM_ROWS: usize = 6;
/// The confirm screen's Markers row (✕ toggles it, no picker).
const MARKS_ROW: usize = 5;

/// The system bank's cue for a device leaving the roster (joining plays the back cue, key 1).
const LEAVE_SOUND: u8 = 3;

/// What a step asks of the app.
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // `Online`'s network command, as `online::Fx`: a step's effects live for one frame
enum Effect {
    Sound(u8),
    SaveSettings,
    Launch,
    /// The game restarted itself after a self-update (no browser equivalent).
    #[cfg(not(target_arch = "wasm32"))]
    Quit,
    /// Reset (△ anywhere on the Controls page, or ✕ on its pill): the bindings back to defaults, through the confirm
    /// popup when they aren't already.
    AskResetControls,
    ResetControls,
    /// M164: flip the Controls page's ✕ / ○ swap and save it.
    SwapCrossCircle,
    Online(online::Fx),
    /// The umpire picker's Preview Voice: umpire, voice program, key (`hst_sim::umpire`'s banks).
    Hear(u8, u8, u8),
    /// B369: `favorites.txt` written.
    SaveFavorites,
    /// F8: the tournament's cup written (or cleared once won).
    TourSave,
    /// F7: Gauntlet's run and best run written.
    GauntletSave,
    /// F13: Challenge's progress written.
    ChallengeSave,
}

/// ↑↓ about `n` rows, wrapping.
fn step_rows(k: Press, n: usize, sel: &mut usize, out: &mut Vec<Effect>) {
    if k.up || k.down {
        *sel = if k.down { (*sel + 1) % n } else { (*sel + n - 1) % n };
        out.push(Effect::Sound(0));
    }
}


/// Direction repeat: the press, then after 0.4 s held every 0.1 s.
#[derive(Clone, Copy, Default)]
struct Repeat {
    held: f32,
    next: f32,
}

impl Repeat {
    fn step(&mut self, on: bool, dt: f32) -> bool {
        if !on {
            *self = Repeat::default();
            return false;
        }
        let first = self.held == 0.0;
        self.held += dt.max(1e-6);
        if first {
            self.next = 0.4;
            return true;
        }
        if self.held >= self.next {
            self.next += 0.1;
            return true;
        }
        false
    }
}

// ---------------------------------------------------------------- art

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tex {
    Solid,
    Font,
    /// The 3D pointing hand (`cursor.rs`).
    Cursor,
    /// `SHEETS[k]`.
    Sheet(usize),
    /// Player `p`'s 3D preview (`previews.rs`), in place of the portrait.
    Preview(usize),
    /// The hovered store mod's preview (`mods_screen::Shelf`).
    Shelf,
    /// B372: a Browse tile's picture (`mods_screen::Shelf::thumbs[slot]`).
    Thumb(u32),
    /// A character's face icon on the select ([`Icons`]; a disc one not baked yet draws its `FACES` square).
    Icon(Who),
    /// The main screen's face icons: [`Icons`]' only, nothing drawn until it's baked (no sheet square standing in).
    Face(Who),
    /// B1070: a face as [`Face`](Tex::Face) in a costume (a saved match's players' picks): [`Icons`]' worn faces,
    /// costume 0 its plain one; nothing drawn until it's baked.
    Worn(Who, usize),
    /// A plain fill (as `Solid`) drawn only once that face is baked: covers what stands in for it until then (the
    /// main screen's Mods tiles' initials).
    Cover(Who),
    /// B362: a style's ✕ (the keyboard's Enter) in the legend's art (`legend::Buttons`), whole.
    Button(legend::Style),
    /// B383: a style's kind-switch button `i` (0 back, 1 on: L2 / R2, the keyboard's 1 / 3) in the legend's art, whole.
    Glyph(legend::Style, u8),
    /// B400: umpire mod `k`'s picture (`umpire_mods::Pics`), in its pixels.
    Umpire(usize),
    /// B401: court mod `k`'s picture (`court_mods::Pics`), in its pixels.
    CourtMod(usize),
    /// B516: the splash's logo (`splash::Logo`), in its pixels.
    Logo,
    /// B541: seat `p`'s name as a tag (`names::NameArt`), whole.
    Name(usize),
    /// Our own grade letters (`roster::GradeArt`): 64-px cells F E D C B A S, then S's sparkle star.
    Grades,
    /// F50: a menu backdrop photo (`backdrop::Backdrops`), in its pixels.
    Backdrop(backdrop::Backdrop),
    /// B999: disc court `k`'s photo softened over the hour's sky (`soft_backdrop::SoftCourts`), in its pixels.
    Soft(usize),
    /// F131: the monochrome UI icons' atlas (`ui_icons::UiIconArt`), white, tinted per quad.
    UiIcons,
}

/// B133: the select's face icons (B160: the disc grid's too), as `previews.rs` reads them.
#[derive(Resource, Default)]
/// B1070: the second map: faces in a costume other than the first, by character and costume (`previews::worn_keys`).
struct Icons(std::collections::HashMap<Who, Handle<Image>>, std::collections::HashMap<(Who, usize), Handle<Image>>);

/// Z21: only the sheets something draws (our titles, rows and cards replaced the disc's title bars, option and select
/// sheets, the shots pictures, `info`, `Confirmation_01`/`04` and `KeyAssign_CharacterSelect2`; the umpire picker's
/// cards and tiles the umpire screen's wall, `Confirmation_03` and `item_umpireNN` stills).
const SHEETS: [(&str, &str); 3] = [
    ("MENU/MENU05.XB0", "wall_playerselect"),
    ("MENU/MENU12B.XB0", "characterselect2_01"),
    ("MENU/MENU12B.XB0", "characterselect2_04"),
];
/// Every screen's wall (`SHEETS` index).
const WALL: usize = 0;
/// The disc grid's faces sheet (`SHEETS` index): drawn for a face icon not baked yet.
const FACES: usize = 1;
/// After `SHEETS`: `Confirmation_00`/`02`: round umpire faces and balls; court tiles (the "?" one).
const EXTRA: usize = SHEETS.len();
const C00: Tex = Tex::Sheet(EXTRA);
const C02: Tex = Tex::Sheet(EXTRA + 1);
/// B192: court `k`'s picture (`MENU/WALL/COURTnn.XB` → `Confirmation_Courtnn.tm2`, 568×256), the original's confirm
/// screen backdrop.
const fn court_pic(k: usize) -> Tex {
    Tex::Sheet(EXTRA + 2 + k)
}
/// The "?" court tile on `C02` (a random court; B217's Random card).
const RANDOM_TILE: [f32; 4] = [96.0, 360.0, 92.0, 68.0];
/// Its inside, within the 2-px dark rim; the "?" spans rows 11..55 of the tile, its middle at 33.
const RANDOM_INNER: [f32; 4] = [99.0, 363.0, 86.0, 62.0];

/// [`RANDOM_INNER`] cropped (never stretched) to `[w, h]`'s shape, kept on the "?" where it cuts rows.
fn random_cover([w, h]: [f32; 2]) -> [f32; 4] {
    let [u, v, iw, ih] = RANDOM_INNER;
    let [cx, _, cw, ch] = cover([iw, ih], [w, h]);
    let cy = (RANDOM_TILE[1] + 33.0 - ch / 2.0).clamp(v, v + ih - ch);
    [u + cx, cy, cw, ch]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Quad {
    tex: Tex,
    src: [f32; 4],
    dst: [f32; 4],
    rgb: [f32; 3],
    alpha: f32,
    /// Tiled across `dst` at the screen's scale.
    tile: bool,
    /// Where it goes on a wide window.
    anchor: Anchor,
    /// Turned clockwise about its centre (radians).
    angle: f32,
    /// Its corners rounded off (in 640×448 units: top-left, top-right, bottom-right, bottom-left), a picture cut to
    /// the round box it sits in.
    round: [f32; 4],
    /// Drawn as an outline this thick (640×448 units) in its colour round an empty middle, not filled.
    rim: f32,
}

/// The disc's text and tables the screens show.
struct Text {
    msg: Vec<String>,
    /// Each letter's pen origin and line top on the glyph sheet and its advance (`glyph_sheet`).
    glyphs: std::collections::HashMap<char, (f32, f32, f32)>,
    grades: [[u8; 5]; 14],
    /// Play style (0 all-round, 1 baseline, 2 net, 3 big server) by character.
    style: [usize; 14],
    /// Hand by character: +1 right, −1 left (TParam.csv's 利き腕, right only when exactly 右).
    hands: [f32; 14],
    /// AIParam.csv's rank (0 "Tennis Lv 5" … 16 "Tennis Superstar") by row: a computer player's label.
    ranks: Vec<u8>,
    /// The custom roster's play style and △ grades (`mod_grades`).
    mods: Vec<(usize, [u8; 5])>,
}

/// A mod's △ grades: its row's ([`crate::grades::grades_of`]), the shots' power from whoever's serve, strokes and
/// volleys it hits (`donor`, or §6 `shots`) and what its §6 `power` tables fly faster (`gain`,
/// [`crate::grades::power_gain`]); without the disc's rows (a lobby's download), its §6 `stats`, else its base's.
fn mod_grades(m: &crate::mods::Mod, row: &[String], csv: &[u8], gain: [f64; 3], grades: &[[u8; 5]; 14]) -> [u8; 5] {
    let rows: Vec<Vec<String>> = (0..14).filter_map(|c| crate::mods::row_of(csv, c)).collect();
    if rows.len() < 14 || row.is_empty() {
        return m.build.stats.unwrap_or(grades[m.base]);
    }
    let power = [0, 1, 2].map(|k| &rows[m.build.shots[k].map_or(m.donor, usize::from)][..]);
    crate::grades::grades_of(row, power, gain, &rows, grades)
}

/// A mod's play style: its base row's, or its `タイプ` override's.
fn mod_style(m: &crate::mods::Mod, base: &[usize; 14]) -> usize {
    match m.overrides.iter().find(|(k, _)| k == "タイプ") {
        Some((_, v)) => ["オール", "ベース", "ネット", "ビッグ"].iter().position(|p| v.starts_with(p)).unwrap_or(0),
        None => base[m.base],
    }
}

impl Text {
    fn msg(&self, i: usize) -> &str {
        self.msg.get(i).map_or("", String::as_str)
    }
}

#[derive(Resource)]
struct Art(Vec<Handle<Image>>, Option<Arc<SoundBank>>, Text);
#[derive(Component)]
struct Slot(usize);

// four human cards on the select take ~760 (B156); the confirm screen needs more than 700 (B141a)
// B296: a full roster page (64 cells) with four players' cards takes ~2.5k; more when a frame needs them (`grow`)
const POOL: usize = 3200;

/// `message0.dat`'s strings: a count, offsets from the end of the offsets, each string `07 7f` then Latin-1 to a NUL.
fn messages(d: &[u8]) -> Vec<String> {
    let u = |o: usize| d.get(o..o + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let base = 4 + 4 * u(0);
    (0..u(0))
        .map(|i| {
            let s = d.get(base + u(4 + 4 * i)..).unwrap_or(&[]);
            let s = s.strip_prefix(b"\x07\x7f").unwrap_or(s);
            s.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
        })
        .collect()
}

/// TParam.csv's type cell (column 7, Shift-JIS) as the select's label: オール, ベース, ネット, ビッグ (the mods' are
/// `mod_style`'s).
fn hands(csv: &[u8]) -> [f32; 14] {
    let mut out = [-1.0; 14];
    for line in csv.split(|&b| b == b'\n') {
        let cells: Vec<&[u8]> = line.split(|&b| b == b',').collect();
        let Some(c) = std::str::from_utf8(cells[0]).ok().and_then(|s| s.trim().parse::<usize>().ok()).filter(|&c| c < 14) else { continue };
        if cells.get(6).is_some_and(|h| h.trim_ascii() == [0x89, 0x45]) {
            out[c] = 1.0;
        }
    }
    out
}

fn styles(csv: &[u8]) -> [usize; 14] {
    let mut out = [0; 14];
    for line in csv.split(|&b| b == b'\n') {
        let cells: Vec<&[u8]> = line.split(|&b| b == b',').collect();
        let Some(c) = std::str::from_utf8(cells[0]).ok().and_then(|s| s.trim().parse::<usize>().ok()).filter(|&c| c < 14) else { continue };
        let t = cells.get(7).copied().unwrap_or(&[]);
        out[c] = [&b"\x83\x49"[..], b"\x83\x78", b"\x83\x6c", b"\x83\x72"].iter().position(|p| t.starts_with(p)).unwrap_or(0);
    }
    out
}

/// A computer player's rank label: its AIParam.csv row's rank, the row picked as the match picks it
/// (`play.rs ai_params`).
fn com_rank(ranks: &[u8], character: usize, costume: usize, doubles: bool) -> usize {
    let row = hst_sim::ai::Choice::new(hst_sim::ai::menu_row(character as u8, costume as u8) as u32, character as u8, doubles).row;
    ranks.get(row).map_or(0, |&r| r as usize)
}

/// `mods`' indices, newest installed first (its `mod.json`'s time; ties and no time keep folder order).
fn newest(mods: &[crate::mods::Mod]) -> Vec<usize> {
    let time = |m: &crate::mods::Mod| crate::modfs::size(&m.dir.join("mod.json")).and_then(|s| s.1);
    let mut v: Vec<(usize, Option<std::time::SystemTime>)> = mods.iter().map(time).enumerate().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().map(|(i, _)| i).collect()
}

/// P57: the menu's start in three systems, each its own slice of the staged start (`mode.rs`), where one `setup`
/// took 410 ms of one frame in the browser: the sheets ([`read_sheets`]), the text tables, sounds and mod roster
/// ([`read_text`]), then the menu itself ([`setup`]).
#[derive(Resource)]
struct Sheets {
    art: Vec<Handle<Image>>,
}

/// M113: the disc's TParam.csv, so the Mods screen can grade a mod the startup roster doesn't have ([`mod_card`]).
#[derive(Resource)]
struct TParam(Vec<u8>);

/// M113: mod `m`'s play style and △ grades as the select shows them (None: its TParam.csv row can't be read); its
/// faster tables measured on the disc at `iso` (none if it won't open).
fn mod_card(m: &crate::mods::Mod, csv: &[u8], t: &Text, iso: &str) -> Option<(usize, [u8; 5])> {
    let row = crate::mods::tparam_row(csv, Some(&t.grades), m).ok()?;
    let gain = Iso::open(iso).map_or([0.0; 3], |mut iso| crate::grades::power_gain(&mut iso, m));
    Some((mod_style(m, &t.style), mod_grades(m, &row, csv, gain, &t.grades)))
}

/// [`read_text`]'s mod roster and its folder, for [`setup`].
#[derive(Resource)]
struct Roster(Vec<crate::mods::Mod>, std::path::PathBuf);

/// The menu's sheets read from the disc (P57: drawn and decoded on the jobs, `menu_art::image`).
struct Draw<'a> {
    out: Vec<Quad>,
    text: &'a Text,
    /// The description bar's text (`ticker_text` draws it).
    said: String,
    /// Where `q` puts its quads on a wide window.
    anchor: Anchor,
    /// B221: what the pointer can press (`pointer.rs`), and what a press outside them does.
    hits: Vec<pointer::Hit>,
    outside: Option<pointer::Act>,
    /// Seconds the menu has been up: drives text too long for its space sliding along (`home::fit_text`).
    clock: f32,
}

const WHITE: [f32; 3] = [128.0; 3];
/// B141: our colours. Each screen's title and the colour of its bar (the wall's, as the disc's bars had it).
const TITLES: [(&str, [f32; 3]); 14] = [
    ("Main Menu", [102.0, 85.0, 25.0]),
    ("Settings", [110.0, 65.0, 75.0]),
    ("Game Selection", [75.0, 52.0, 85.0]),
    ("Character Selection", [102.0, 70.0, 40.0]),
    ("Confirm Settings", [55.0, 80.0, 42.0]),
    ("Mods", [110.0, 65.0, 75.0]),
    ("Lobby", [55.0, 80.0, 42.0]),
    ("Select Court", [55.0, 80.0, 42.0]),
    ("Online", [32.0, 67.0, 98.0]),
    ("Select Umpire", [55.0, 80.0, 42.0]),
    ("Donate", [102.0, 85.0, 25.0]),
    ("Tournament", [110.0, 80.0, 30.0]),
    ("Gauntlet", [100.0, 40.0, 40.0]),
    ("Challenge", [40.0, 70.0, 105.0]),
];
/// Rims and outlines.
const INK: [f32; 3] = [15.0; 3];
/// Gold words: play styles, names, "Ready to go!".
const GOLD: [f32; 3] = [128.0, 112.0, 30.0];
/// The Singles and Doubles bars' fills (F34: the fifth, Online's Team up).
const MODE_FILL: [[f32; 3]; 5] = [[110.0, 55.0, 80.0], [30.0, 92.0, 110.0], [118.0, 92.0, 30.0], [50.0, 96.0, 52.0], [72.0, 60.0, 118.0]];
/// The player cards' fills (1P pink, 2P orange, 3P blue, 4P green), darker than [`COLOURS`]' words.
const CARD_FILL: [[f32; 3]; 4] = [[104.0, 52.0, 72.0], [104.0, 66.0, 26.0], [22.0, 46.0, 66.0], [38.0, 52.0, 18.0]];
const STYLE_NAMES: [&str; 4] = ["All-round Player", "Baseline Player", "Net Player", "Big Server"];
/// By character, as the disc's name sheet.
pub(in crate::play) const CHAR_NAMES: [&str; CHARS] = ["Ashley", "Cody", "Jun", "Kaito", "Momoko", "JJ", "Carol", "Big Chief", "Miranda", "Kent", "Lola", "Will", "Gloria", "Suzuki"];
/// By rank, as `Confirmation_04`'s titles (nine to a column).
const RANK_NAMES: [&str; 17] = [
    "Tennis Lv 5",
    "Tennis Lv 4",
    "Tennis Lv 3",
    "Tennis Lv 2",
    "Tennis Lv 1",
    "Tennis Hopeful",
    "Tennis Tier II",
    "Tennis Tier III",
    "Tennis Tier IV",
    "Tennis Tier V",
    "Tennis Master",
    "Tennis Elite",
    "Tennis Guru",
    "Tennis Legend",
    "Tennis Hero",
    "Tennis King",
    "Tennis Superstar",
];

impl Draw<'_> {
    fn q(&mut self, tex: Tex, src: [f32; 4], dst: [f32; 4], rgb: [f32; 3], alpha: f32) {
        self.out.push(Quad { tex, src, dst, rgb, alpha, tile: false, anchor: self.anchor, angle: 0.0, round: [0.0; 4], rim: 0.0 });
    }

    /// B221: `rect` (placed as `q` would place it) does `act` under the pointer.
    fn hit(&mut self, rect: [f32; 4], act: pointer::Act) {
        self.hits.push(pointer::Hit { rect, anchor: self.anchor, act });
    }

    /// B221: a popup is up: only what's drawn from here on takes the pointer, and a press outside it does `outside`.
    fn popup(&mut self, outside: Option<pointer::Act>) {
        self.hits.clear();
        self.outside = outside;
    }

    /// The screen's wall, tiled over the whole window.
    fn wall(&mut self, wall: usize) {
        self.out.push(Quad { tex: Tex::Sheet(wall), src: [0.0, 0.0, 32.0, 32.0], dst: [0.0, 0.0, 640.0, 448.0], rgb: WHITE, alpha: 128.0, tile: true, anchor: Anchor::Span, angle: 0.0, round: [0.0; 4], rim: 0.0 });
    }

    /// The screen's wall (tiled) and title bar.
    fn frame(&mut self, title: usize, wall: usize) {
        self.wall(wall);
        // B141, ours; B810 in the original's shape: the screen's colour along the top, a tab hanging from it with the
        // title in our font (`title_bar`)
        let (words, band) = TITLES[title];
        self.title_bar(words, band);
        self.anchor = Anchor::Centre;
    }

    fn width(&self, s: &str, size: f32) -> f32 {
        s.chars().map(|c| self.text.glyphs.get(&c).map_or(10.0, |g| g.2)).sum::<f32>() * size / 32.0
    }

    /// `s` in our font (`glyph_sheet`) at `size` px high from (x, y).
    fn text(&mut self, s: &str, x: f32, y: f32, size: f32, rgb: [f32; 3]) {
        use super::glyph_sheet::PAD;
        let k = size / 32.0;
        let mut x = x;
        for c in s.chars() {
            match self.text.glyphs.get(&c) {
                // the letter's whole cell, its pad round it: room for an accent, a descender, an outline
                Some(&(u, v, w)) => {
                    self.q(Tex::Font, [u - PAD, v - PAD, w + 2.0 * PAD, 32.0 + 2.0 * PAD], [x - PAD * k, y - PAD * k, (w + 2.0 * PAD) * k, (32.0 + 2.0 * PAD) * k], rgb, 128.0);
                    x += w * k;
                }
                None => x += 10.0 * k,
            }
        }
    }

    fn centred(&mut self, s: &str, cx: f32, y: f32, size: f32, rgb: [f32; 3]) {
        let w = self.width(s, size);
        self.text(s, cx - w / 2.0, y, size, rgb);
    }

    /// `s` centred on `cx`, shrunk to fit `max` px wide.
    fn fitted(&mut self, s: &str, cx: f32, y: f32, size: f32, max: f32) {
        let k = (max / self.width(s, size).max(1.0)).min(1.0);
        self.centred(s, cx, y + size * (1.0 - k) / 2.0, size * k, WHITE);
    }

    /// A pill filled `rgb` in the mode pills' style: dark rim, white ring.
    fn pill(&mut self, x: f32, y: f32, w: f32, rgb: [f32; 3]) {
        self.pill3(x, y, w, [[30.0; 3], WHITE, rgb]);
    }

    /// A pill (our own pill's look) with its rim, ring and fill each in its own colour.
    fn pill3(&mut self, x: f32, y: f32, w: f32, cols: [[f32; 3]; 3]) {
        self.pill_at([x, y, w, 38.0], cols, 128.0);
    }

    /// [`Self::pill3`] over any box (B141), at `alpha`. B798: each layer one whole stadium (`pill::pill_layers`), so
    /// no seam can show at any size; every menu pill goes through here.
    fn pill_at(&mut self, dst: [f32; 4], cols: [[f32; 3]; 3], alpha: f32) {
        for (rect, rgb) in super::pill::pill_layers(dst).into_iter().zip(cols) {
            self.q(Tex::Solid, [0.0; 4], rect, rgb, alpha);
            // past half the height: the renderer clamps a corner to half the box's shorter side, a true half circle
            self.out.last_mut().unwrap().round = [rect[3]; 4];
        }
    }

    /// B798: a round disc filling `[x, y, w, h]` (a face's frame), one whole quad.
    fn disc(&mut self, dst: [f32; 4], rgb: [f32; 3]) {
        self.q(Tex::Solid, [0.0; 4], dst, rgb, 128.0);
        self.out.last_mut().unwrap().round = [dst[2].max(dst[3]); 4];
    }

    /// Our rounded box (B141, our pill sheet's boxes' look, `c`-px corners): rim, ring and fill each its own colour,
    /// or left out (`None`: a see-through fill, no ring). B798: each layer one whole rounded quad (`pill::box_layers`),
    /// the rim and ring as outlines, so no seam can show.
    fn box3(&mut self, dst: [f32; 4], c: f32, cols: [Option<[f32; 3]>; 3], alpha: f32) {
        for (band, rgb) in super::pill::box_layers(dst, c).into_iter().zip(cols) {
            let Some(rgb) = rgb else { continue };
            self.q(Tex::Solid, [0.0; 4], band.rect, rgb, alpha);
            let q = self.out.last_mut().unwrap();
            q.round = [band.radius; 4];
            q.rim = band.width.unwrap_or(0.0);
        }
    }

    /// `s` centred on `cx` at `size`, squeezed to fit `max` px, tinted `rgb` (B141's labels in our font).
    fn label(&mut self, s: &str, cx: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
        let k = (max / self.width(s, size).max(1.0)).min(1.0);
        let w = self.width(s, size) * k;
        // squeezed across only: the words keep their height
        let start = self.out.len();
        self.text(s, cx - w / 2.0, y, size, rgb);
        let x0 = cx - w / 2.0;
        for q in &mut self.out[start..] {
            q.dst[0] = x0 + (q.dst[0] - x0) * k;
            q.dst[2] *= k;
        }
    }

    /// B152: the words `f` draws, over a dark ring as the original's titles (confirm screen's court and umpire, a
    /// PCSX2 shot): its letters taken from the glyph sheet's outlined half, the ring baked round each one.
    fn outlined(&mut self, f: impl FnOnce(&mut Self)) {
        let start = self.out.len();
        f(self);
        let down = super::glyph_sheet::glyphs().outlined;
        // the plain letters again over all the rings, so no letter's ring covers its neighbour
        let fill: Vec<Quad> = self.out[start..].iter().filter(|q| q.tex == Tex::Font).copied().collect();
        self.out[start..].iter_mut().filter(|q| q.tex == Tex::Font).for_each(|q| q.src[1] += down);
        self.out.extend(fill);
    }

    /// A column of rows `pitch` px apart, the chosen one bright with the hand beside it, the rows `locked` says greyed out (B243): a faint dark pill and dim words, never the chosen
    /// row's gold even under the hand, so a switch the build keeps off reads as one that can't be pressed.
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    fn rows_locked(&mut self, labels: &[String], sel: usize, x: f32, y: f32, w: f32, hand_x: f32, pitch: f32, locked: impl Fn(usize) -> bool) {
        for (i, l) in labels.iter().enumerate() {
            let yy = y + pitch * i as f32;
            let on = i == sel;
            if locked(i) {
                self.pill_at([x, yy, w, 38.0], [[30.0; 3], [60.0; 3], [40.0, 40.0, 44.0]], 64.0);
                self.centred(l, x + w / 2.0, yy + 7.0, 24.0, [50.0; 3]);
                self.hit([x, yy, w, 38.0], pointer::Act::Row(i, pointer::OK));
                continue;
            }
            self.pill(x, yy, w, if on { [128.0, 110.0, 40.0] } else { [70.0, 70.0, 80.0] });
            self.centred(l, x + w / 2.0, yy + 7.0, 24.0, if on { WHITE } else { [100.0; 3] });
            self.hit([x, yy, w, 38.0], pointer::Act::Row(i, pointer::OK));
        }
        self.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 60.0 + hand_x, y + pitch * sel as f32 + 3.0, 64.0, 32.0], WHITE, 128.0);
    }

    /// The description bar along the bottom.
    fn info(&mut self, s: &str) {
        self.anchor = Anchor::Span;
        self.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 404.0, 640.0, 32.0], [0.0; 3], 90.0);
        self.anchor = Anchor::Centre;
        self.said = s.into();
    }

    /// B695: how much has been drawn so far, for `scale_since`.
    fn mark(&self) -> (usize, usize) {
        (self.out.len(), self.hits.len())
    }

    /// B695: everything drawn since `mark` (quads and hit rects) scaled by `s` about `o`: a block laid out at its own
    /// size made to fit the smaller room a big Menu Size leaves it.
    fn scale_since(&mut self, (quads, hits): (usize, usize), o: [f32; 2], s: f32) {
        let at = |r: &mut [f32; 4]| *r = [o[0] + (r[0] - o[0]) * s, o[1] + (r[1] - o[1]) * s, r[2] * s, r[3] * s];
        for q in &mut self.out[quads..] {
            at(&mut q.dst);
            q.round = q.round.map(|r| r * s);
            q.rim *= s;
        }
        self.hits[hits..].iter_mut().for_each(|h| at(&mut h.rect));
    }
}

/// B405: the controllers among the readable pads' names (gilrs' `Name`): the on-screen pad (web/touch.js,
/// `touch_pad.rs`) isn't one, the home screen shows it as the Touch seat.
fn controllers<'a>(names: impl Iterator<Item = Option<&'a str>>) -> usize {
    names.filter(|n| !n.is_some_and(super::emote::is_touch)).count()
}

/// A device's name on the assignment screen.
fn dev_name(d: Option<Dev>, pads: &[Entity]) -> String {
    match d {
        None => "COM".into(),
        Some(Dev::Keys) => "Keyboard".into(),
        Some(Dev::Pad(e)) => format!("Controller {}", pads.iter().position(|x| *x == e).map_or(0, |i| i + 1)),
        Some(Dev::Open) => "OK or Enter joins".into(),
    }
}

/// B237: `s` broken at spaces into lines of at most `cols` characters (a longer word gets a line to itself).
fn wrap(s: &str, cols: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for w in s.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= cols => {
                l.push(' ');
                l.push_str(w);
            }
            _ => lines.push(w.into()),
        }
    }
    lines
}

/// B237: the description bar's glyph pitch (px) and lines for `s` on a `w` × `h` px bar: up to `cap` px a glyph,
/// shrunk 5% at a time until its word-wrapped lines (1.2 em each, the advance 0.6 em) fit the bar. No marquee.
fn fit_lines(s: &str, w: f32, h: f32, cap: f32) -> (f32, Vec<String>) {
    let mut p = cap;
    loop {
        let lines = wrap(s, (w / p).max(1.0) as usize);
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
        if (lines.len() as f32 * 2.0 * p <= h && longest * p <= w) || p < 1.0 {
            return (p, lines);
        }
        p *= 0.95;
    }
}

/// The description bar's first glyph x (640 units) `f` frames after its page opened: in from the bar's right edge
/// `right` at 32 a frame to x 16, as the MENU overlay brings it in; then it holds.
fn ticker_x_in(f: f32, right: f32) -> f32 {
    (right - 32.0 * f).max(16.0)
}

/// The description bar's clip rect; its child is the text.
#[derive(Component)]
struct TickerClip;

/// The description bar's text, frames (60 Hz, fractional) since its page opened, and that page.
#[derive(Resource, Default)]
struct Ticker(String, f32, Option<(Screen, mods_screen::Page)>);

/// The description bar's text, at the window's resolution in Fira Mono (Bevy's built-in font), in its tint (223), on
/// the bar (y 404..436). Its bar spans the window (`Anchor::Span`). B237: at most 10 units a glyph (the original's
/// was 11, and scrolled when it didn't fit); a longer text word-wraps and shrinks until it fits the bar. B521: the
/// glyphs' width and line height are taken as Fira Mono's (0.6 and 1.2 em) times `grow`, which goes up whenever the
/// text as laid out comes back bigger than that (another platform's font rendering), so it's never cut off.
fn ticker_text(
    ticker: Res<Ticker>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut clip: Query<(&mut Node, &mut Visibility, &Children), With<TickerClip>>,
    mut text: Query<(&mut bevy::ui::widget::Text, &mut TextFont, &mut Node, &ComputedNode), Without<TickerClip>>,
    mut grow: Local<Option<Grow>>,
) {
    let (Ok(win), Ok((mut cnode, mut vis, kids))) = (window.single(), clip.single_mut()) else { return };
    let Some(Ok((mut t, mut font, mut node, laid))) = kids.first().map(|&k| text.get_mut(k)) else { return };
    let g = grow.get_or_insert_with(Grow::default);
    g.measure(&t.0, laid.size() * laid.inverse_scale_factor());
    *vis = if ticker.0.is_empty() { Visibility::Hidden } else { Visibility::Inherited };
    let (share, vshare) = super::widescreen::window_menu_shares(&window);
    let (left, width) = super::widescreen::place(0.0, 640.0, share, Anchor::Span);
    (cnode.left, cnode.width) = (Val::Percent(left), Val::Percent(width));
    let (top, height) = super::widescreen::vplace_in(404.0, 32.0, vshare, Anchor::Span);
    (cnode.top, cnode.height) = (Val::Percent(top), Val::Percent(height));
    // one 640-space unit in logical px
    let vs = super::widescreen::view_size(win);
    let unit = share * vs.x / 640.0;
    let (bar_w, bar_h) = (width / 100.0 * vs.x, height / 100.0 * vs.y);
    // a tall narrow window (a phone held upright) has the height for a bigger glyph than its width's units give
    let cap = (10.0 * unit).max((7.0f32).min(bar_h / 4.0));
    // B325: 3 units clear above and below, so even two lines' descenders stay off the legend strip under the bar
    let (p, lines) = fit_lines(&ticker.0, (bar_w - 32.0 * unit) / g.w, (bar_h - 6.0 * unit) / g.h, cap / g.w.max(g.h));
    let em = p / 0.6;
    font.font_size = bevy::text::FontSize::Px(em);
    node.left = Val::Px(ticker_x_in(ticker.1, bar_w / unit + 16.0) * unit);
    node.top = Val::Px((bar_h - 1.2 * g.h * em * lines.len() as f32) / 2.0);
    let s = lines.join("\n");
    // what the layout should come back as, at Fira Mono's metrics
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    g.sent = (s.clone(), Vec2::new(longest * p, 1.2 * em * lines.len() as f32));
    if t.0 != s {
        t.0 = s;
    }
}

/// B521: how much bigger than Fira Mono's metrics the description bar's text lays out (width, height; never below 1),
/// and the text last set with its size at those metrics (logical px).
struct Grow {
    w: f32,
    h: f32,
    sent: (String, Vec2),
}

impl Default for Grow {
    fn default() -> Self {
        Grow { w: 1.0, h: 1.0, sent: (String::new(), Vec2::ZERO) }
    }
}

impl Grow {
    /// The text node's laid-out `size` (logical px) for `shown`: once it's the text last set, the factors grow to
    /// cover it (a hair over, so rounding can't cut the last glyph).
    fn measure(&mut self, shown: &str, size: Vec2) {
        let (ref s, want) = self.sent;
        if shown != s || s.is_empty() || want.x <= 0.0 || want.y <= 0.0 || size.x <= 0.0 {
            return;
        }
        let (w, h) = (size.x / want.x, size.y / want.y);
        if w > 1.001 {
            self.w = self.w.max(w * 1.01).min(3.0);
        }
        if h > 1.001 {
            self.h = self.h.max(h * 1.01).min(3.0);
        }
    }
}

fn layout(m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity], hand_x: f32) -> (Vec<Quad>, String) {
    let d = drawn(m, text, bind, pads, pads.len(), hand_x);
    (d.out, d.said)
}

/// The screen's quads, words and hit rects. `controllers`: the pads plugged in, the on-screen pad not counted (B405).
fn drawn<'a>(m: &Menu, text: &'a Text, bind: &Bindings, pads: &[Entity], controllers: usize, hand_x: f32) -> Draw<'a> {
    let mut d = Draw { out: Vec::new(), text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: m.add.clock() };
    match m.screen {
        Screen::Press => splash::layout(&mut d, m, pads, controllers),
        Screen::Main => home::layout(&mut d, m, text, controllers, hand_x),
        Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay => options::page_layout(&mut d, m, hand_x),
        Screen::Controls => options::controls_layout(&mut d, m, bind, hand_x),
        // F8: Local's mode list: Singles, Doubles, Tournament (B803: just that; Continue lists a saved cup; F55: no
        // Tournament with the Clubhouse)
        Screen::Mode if !m.online() => {
            // B1116: dropped under the touch pad's shoulder row as the select it leads to is, so the bar keeps its height
            title_bar::dropped(m.pad_drop(), || d.frame(2, WALL));
            // F55: Tournament in the list menu only (the Clubhouse has its tile)
            let n = tour::mode_rows();
            for (i, words) in ["Singles", "Doubles", "Tournament"].into_iter().take(n).enumerate() {
                let rect = [131.0, 127.0 + 64.0 * i as f32, 378.0, 47.0];
                mode_bar(&mut d, i, i == m.sel, rect, words);
                d.hit(rect, pointer::Act::Row(i, pointer::OK));
            }
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [76.0 + hand_x, 136.0 + 64.0 * m.sel.min(n - 1) as f32, 64.0, 32.0], WHITE, 128.0);
            d.info(if m.sel == 2 { "A knockout cup for up to 16: type the players' names, draw, and play it out match by match." } else { text.msg(192) });
        }
        Screen::Mode => {
            // B1116: dropped under the touch pad's shoulder row as the select it leads to is, so the bar keeps its height
            title_bar::dropped(m.pad_drop(), || d.frame(2, WALL));
            // the whole pill, its dark rim included (it runs to the sheet's edges), at the same scale and place as before
            for (i, words) in ["Singles", "Doubles"].into_iter().enumerate() {
                let on = (i == 1) == m.doubles;
                mode_bar(&mut d, i, on, [131.0, 147.0 + 70.0 * i as f32, 378.0, 47.0], words);
                d.hit([131.0, 147.0 + 70.0 * i as f32, 378.0, 47.0], pointer::Act::Row(i, pointer::OK));
            }
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [76.0 + hand_x, 156.0 + 70.0 * m.doubles as u8 as f32, 64.0, 32.0], WHITE, 128.0);
            d.info(text.msg(192));
        }
        // M124: the match roster's cards (`assign.rs`)
        Screen::Assign => assign::layout(&mut d, m, text, bind, pads),
        Screen::Chars => roster::chars(&mut d, m, text, bind, pads),
        // M121: the lobby is the online select's columns with the lobby around them (`lobby::over`), and its prompts
        Screen::Lobby if m.net.room.is_some() => {
            roster::chars(&mut d, m, text, bind, pads);
            online::layout(&mut d, m, hand_x);
        }
        // the match starts from the confirm screen, which stays up under the switch's zoom-out
        // B451: the umpire picker over the players
        Screen::Confirm if m.picking.is_some() && m.sel == 4 => umpire_picker::draw_over(&mut d, m, text, bind, pads),
        Screen::Confirm | Screen::Playing => confirm(&mut d, m, text, bind, pads),
        // F88: the name's keys over home (opened from the name chip's Profile pop-up)
        Screen::Code if m.net.naming && !m.net.url && m.names.from_home => {
            home::layout(&mut d, &m.under_keys(), text, controllers, hand_x);
            online::layout(&mut d, m, hand_x);
        }
        // F55: the name's keys over Settings' Online & Mods, Join by code's over the home screen
        Screen::Code if m.net.naming && !m.net.url => {
            options::page_layout(&mut d, &m.under_keys(), hand_x);
            online::layout(&mut d, m, hand_x);
        }
        // M210: Join by code's opened from Find a lobby over its list
        Screen::Code if !m.net.url && m.net.from_find => {
            online::layout(&mut d, &m.under_find(), hand_x);
            online::layout(&mut d, m, hand_x);
        }
        Screen::Code if !m.net.url => {
            home::layout(&mut d, &m.under_code(), text, controllers, hand_x);
            online::layout(&mut d, m, hand_x);
        }
        Screen::Online | Screen::Lobbies | Screen::Lobby | Screen::Code => online::layout(&mut d, m, hand_x),
        Screen::Mods => mods_screen::layout(&mut d, m, hand_x),
        Screen::Extras => extras::layout(&mut d, m, hand_x),
        Screen::Tournament => tour_screen::layout(&mut d, m, text, hand_x),
        Screen::Gauntlet => gauntlet::layout(&mut d, m, hand_x),
        Screen::Challenge => challenge_screen::layout(&mut d, m, hand_x),
    }
    // F105b: the handicap sheet over its player's card
    handicap::sheet_draw(&mut d, m, text);
    // M136: the mod downloads / uploads under way, and the Reload popup once they've changed the mods (any screen)
    mods_screen::transfers_layout(&mut d, m);
    mods_screen::ask_layout(&mut d, m, hand_x);
    online::draw_ask_over(&mut d, m);
    rules_note::draw_rules_over(&mut d, m);
    takeover::layout(&mut d, m, hand_x);
    // B221: the screens with no Back row show the title tab's Back (B819: the select, Ready to play? and the Online
    // lobby have their back pill, `frame::back_pill`)
    // the main menu's pill draws its own arrow (`clubhouse::layout`)
    // B1116: the local select too (the shared tab took its back pill's place), under the band's drop
    // B1141: the local select's is drawn with its band (`local_top::band`), so a pop-up over it doesn't take it away
    if matches!(m.screen, Screen::Mode | Screen::Assign) && m.picking.is_none() && m.add.ask.is_none() && m.stale.0.is_none() && m.update_ask.is_none() {
        title_bar::dropped(roster::local_top::drop(m), || d.title_arrow());
    }
    d
}

/// A Singles / Doubles bar (B141, ours): pill `i`'s colour, dimmed and see-through when not chosen, its word in our
/// font as tall as the bar allows.
fn mode_bar(d: &mut Draw, i: usize, on: bool, [x, y, w, h]: [f32; 4], words: &str) {
    let fill = if on { MODE_FILL[i] } else { MODE_FILL[i].map(|c| c * 0.7) };
    d.pill_at([x, y, w, h], [INK, if on { WHITE } else { [90.0; 3] }, fill], if on { 128.0 } else { 90.0 });
    // B816a: as tall as fits with the g's tail still inside the pill
    let (size, dy) = pill_words::fit(h, 0.8);
    let start = d.out.len();
    d.label(words, x + w / 2.0, y + dy, size, w - h, if on { WHITE } else { [100.0; 3] });
    if !on {
        d.out[start..].iter_mut().for_each(|q| q.alpha = 90.0);
    }
}

/// B347: a pick's △ grades: the disc character's from the MENU overlay, a mod's from its TParam.csv row (`mod_grades`).
fn grades_of(text: &Text, w: Who) -> [u8; 5] {
    match w {
        Who::Mod(i) => text.mods[i].1,
        Who::Disc(c) => text.grades[c],
    }
}

/// B296: the roster panel's cream (ours, after the redesign's mockup).
const CREAM: [f32; 3] = [126.0, 122.0, 114.0];
/// Words on the cream panels.
const BROWN: [f32; 3] = [22.0, 15.0, 8.0];

/// A roster cell's face: the character's icon, or the Random card's "?" tile.
fn cell_face(c: Option<Who>) -> (Tex, [f32; 4]) {
    match c {
        None => (C02, RANDOM_TILE),
        Some(Who::Disc(c)) => (Tex::Icon(Who::Disc(c)), [(c % 8) as f32 * 64.0, (c / 8) as f32 * 64.0, 64.0, 64.0]),
        Some(w) => (Tex::Icon(w), [0.0, 0.0, 64.0, 64.0]),
    }
}

/// B306: a roster tile's picture cropped to fill a square: a face icon whole (the disc sheet's squares are already
/// close-ups, and a baked icon ignores `src`), the Random tile's middle square.
fn tile_face(c: Option<Who>) -> (Tex, [f32; 4]) {
    match c {
        None => (C02, random_cover([1.0, 1.0])),
        Some(_) => cell_face(c),
    }
}

/// B263: the warm fill behind a face icon.
const FACE_FILL: [f32; 3] = [110.0, 100.0, 90.0];

/// B263: a round face icon `icon` (a `Tex`, its source rect) in a frame `size` across centred on (x, y), in the
/// cards' style: a thin ink rim and white ring (dark with the face where every costume is taken) round a warm fill,
/// stacked discs of our pill's outer stadium.
fn face_frame(d: &mut Draw, (tex, src): (Tex, [f32; 4]), x: f32, y: f32, size: f32, tint: [f32; 3]) {
    let ring = if tint == WHITE { WHITE } else { [60.0; 3] };
    // B296: a small one (the roster's cells) without the ring, to spare quads
    let layers: &[(f32, [f32; 3])] = if size < 40.0 { &[(0.0, INK), (1.5, FACE_FILL)] } else { &[(0.0, INK), (1.5, ring), (3.0, FACE_FILL)] };
    for &(inset, rgb) in layers {
        let r = size / 2.0 - inset;
        d.disc([x - r, y - r, 2.0 * r, 2.0 * r], rgb);
    }
    let f = size / 2.0 - 3.5;
    if src == RANDOM_TILE {
        // the square "?" tile: its middle square, inscribed in the round frame (a face icon is round already)
        let [u, v, w, h] = RANDOM_TILE;
        let f = f * std::f32::consts::FRAC_1_SQRT_2;
        return d.q(tex, [u + (w - h) / 2.0, v, h, h], [x - f, y - f, 2.0 * f, 2.0 * f], tint, 128.0);
    }
    d.q(tex, src, [x - f, y - f, 2.0 * f, 2.0 * f], tint, 128.0);
    // M8f9/B400: an umpire mod's head is a square of its picture: clipped round
    if matches!(tex, Tex::Umpire(_)) {
        d.out.last_mut().unwrap().round = [f; 4];
    }
}

impl Grid {
    /// B295: the view's reach in 640×448 units (left, top, right, bottom), down to the legend strip: the lobby and
    /// confirm screens put their help under the seats, not in the description bar.
    fn reach(&self) -> [f32; 4] {
        [self.strip[0], self.strip[1] - 46.0, self.strip[0] + self.strip[2], self.detail[1] + self.detail[3] + 32.0]
    }
}

/// `s` from `x` at `size`, squeezed to fit `max`.
fn left(d: &mut Draw, s: &str, x: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let w = d.width(s, size).min(max);
    d.label(s, x + w / 2.0, y, size, max, rgb);
}

/// The confirm screen (B397, `confirm.rs`); the court picker over its players (B450; opened from the lobby: over the
/// lobby's), the umpire select as its own screen.
fn confirm(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, pads: &[Entity]) {
    match m.sel {
        1 if m.picking.is_some() => {
            if m.net.venue {
                online::lobby_behind(d, &m.venue_under());
            } else {
                confirm::draw(d, m, text, bind, pads);
            }
            court_picker::draw(d, m, text);
        }
        _ => confirm::draw(d, m, text, bind, pads),
    }
    offbeat::draw(d, m);
    match_panel::draw(d, m);
}

/// B356: the random umpire's icon `size` across centred on `[x, y]`, round like the disc's umpire faces: their dark
/// rim and white ring (stacked discs of our pill's outer stadium), the "?" tile's square `src` clipped to the circle
/// inside them.
fn random_face(d: &mut Draw, src: [f32; 4], [x, y]: [f32; 2], size: f32) {
    for (inset, rgb) in [(0.0, [36.0, 35.0, 34.0]), (0.7, WHITE)] {
        let r = size / 2.0 - inset;
        d.disc([x - r, y - r, 2.0 * r, 2.0 * r], rgb);
    }
    let r = size / 2.0 - 2.2;
    d.q(C02, src, [x - r, y - r, 2.0 * r, 2.0 * r], WHITE, 128.0);
    d.out.last_mut().unwrap().round = [r; 4];
}

/// The part of a `[pw, ph]` picture that covers a `w`×`h` box, cut about its middle (never stretched).
fn cover([pw, ph]: [f32; 2], [w, h]: [f32; 2]) -> [f32; 4] {
    if w / h > pw / ph { let sh = pw * h / w; [0.0, (ph - sh) / 2.0, pw, sh] } else { let sw = ph * w / h; [(pw - sw) / 2.0, 0.0, sw, ph] }
}

/// B192: court value `c`'s picture over `dst`, cropped (never stretched) to its shape: a court mod's own (B401) else
/// its layout court's, Random's "?" tile filling it.
fn court_picture(d: &mut Draw, m: &Menu, c: usize, [x, y, w, h]: [f32; 4]) {
    if let Some((i, size)) = m.court_pic(c) {
        return d.q(Tex::CourtMod(i), cover(size, [w, h]), [x, y, w, h], WHITE, 128.0);
    }
    let k = m.court_layout(c);
    if k >= COURTS {
        return d.q(C02, random_cover([w, h]), [x, y, w, h], WHITE, 128.0);
    }
    d.q(court_pic(k), cover([568.0, 256.0], [w, h]), [x, y, w, h], WHITE, 128.0);
}

/// B295: a side card button: the big one (Start, Ready) yellow with dark words, the rest grey; the chosen one gold.
fn side_button(d: &mut Draw, [x, y, w, h]: [f32; 4], label: &str, on: bool, big: bool) {
    let (fill, words) = match (big, on) {
        (true, true) => ([128.0, 112.0, 40.0], INK),
        (true, false) => ([110.0, 92.0, 30.0], INK),
        (false, true) => ([128.0, 110.0, 40.0], WHITE),
        (false, false) => ([56.0, 56.0, 67.0], WHITE),
    };
    d.pill_at([x, y, w, h], [INK, if on { WHITE } else { [100.0; 3] }, fill], 128.0);
    let size = (h * 0.55).min(24.0);
    d.label(label, x + w / 2.0, y + (h - size) / 2.0, size, w - h * 0.6, words);
}

/// The picker strip's values (court or umpire, by `m.sel`): Random first, then the courts in the original's strip
/// order or the umpires in theirs, then the umpire mods (M8f3).
fn strip_order(m: &Menu) -> Vec<usize> {
    if m.sel == 1 { std::iter::once(COURTS).chain(STRIP).chain(court_mods::values(m)).collect() } else { std::iter::once(UMPIRES).chain(0..UMPIRES).chain(umpire_mods::values(m)).collect() }
}

/// Where the picked value sits on [`strip_order`].
fn strip_at(m: &Menu) -> usize {
    let v = if m.sel == 1 { m.court } else { m.umpire as usize };
    strip_order(m).iter().position(|&k| k == v).unwrap_or(0)
}

/// Preview Voice's lines in turn, (umpire voice program, key): Out, Deuce, Game, Advantage, Game and match.
const CALLS: [(u8, u8); 5] = [(1, 1), (0, 9), (2, 1), (0, 10), (2, 4)];

// ---------------------------------------------------------------- systems

/// The menu as a match left it (picks, seats, settings), back on its main screen.
#[derive(Resource)]
struct Kept(Menu);


/// The menu's BGM tracks, `bgmm_03`..`bgmm_06` (`bgmm_03`: the original's title screen, on our press-start splash).
#[derive(Resource)]
struct MenuBgm(Vec<Option<(Arc<SoundBank>, Vec<u8>)>>);

impl Screen {
    /// Which of `MenuBgm`'s tracks plays on this screen.
    fn bgm(self) -> Option<usize> {
        match self {
            Screen::Press => Some(0),
            Screen::Main | Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::Controls | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay => Some(1),
            Screen::Mode | Screen::Assign | Screen::Chars => Some(2),
            Screen::Confirm => Some(3),
            Screen::Online | Screen::Lobbies | Screen::Lobby | Screen::Code => Some(1),
            Screen::Mods | Screen::Extras | Screen::Tournament | Screen::Gauntlet | Screen::Challenge => Some(1),
            Screen::Playing => None,
        }
    }
}

fn load_bgm(mut commands: Commands, args: Res<Args>) {
    let Ok(mut iso) = Iso::open(&args.iso) else { return };
    let tracks = (3..=6).map(|n| SoundBank::music(&mut iso, "Menu", &format!("bgmm_{n:02}")).map(|(b, m)| (Arc::new(b), m))).collect();
    commands.insert_resource(MenuBgm(tracks));
}

/// The overlay switches track only when the screen's track changes: the new one from its start at volume 55, no fade.
fn bgm(menu: Res<Menu>, tracks: Option<Res<MenuBgm>>, sound: Option<Res<Sound>>, mut on: Local<Option<usize>>) {
    let (Some(tracks), Some(sound)) = (tracks, sound) else { return };
    let want = menu.screen.bgm().filter(|_| menu.settings.menu_music); // Menu Music; Match Music is the match's `--music`
    if want == *on {
        return;
    }
    *on = want;
    match want.and_then(|t| tracks.0[t].as_ref()) {
        Some((bank, mid)) => sound.music(bank, mid, 55),
        // the match is its own process with its own music
        None => sound.music_volume(0),
    }
}

/// B795: whether the primary window has the focus (`track_focus`; none yet counts as focused).
static WINDOW_FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// A browser hands its tab the pads only while the tab shows, and its canvas may lack focus until clicked: native only.
fn track_focus(windows: Query<&Window, With<bevy::window::PrimaryWindow>>) {
    let focused = cfg!(target_arch = "wasm32") || windows.single().map_or(true, |w| w.focused);
    WINDOW_FOCUSED.store(focused, std::sync::atomic::Ordering::Relaxed);
}

/// B795: whether the menus take a press (`pad`: a controller's, not the keyboard's): online, not a controller's while
/// the window is behind another. Controllers are read in the background, so two windows on one machine both took
/// one pad's presses: a guest's □ (Swap team) was the host's mode switch too and made a Singles lobby doubles.
fn pad_heard(pad: bool, online: bool, focused: bool) -> bool {
    !(pad && online && !focused)
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, track_focus.before(step));
    // P137: the menus draw only while something moves
    app.add_systems(Update, (|| hst_base::calm::want(), home::breath_marks.after(draw)));
    // B999: the Clubhouse backdrop's soft photos
    app.add_systems(Update, soft_backdrop::mix_asked);
    app.add_plugins((controls::plugin, super::widescreen::plugin))
        .add_systems(Startup, ((start_listing, read_sheets, await_listing, read_text, setup, prime_mods).chain(), load_bgm, cursor::setup))
        .add_systems(PreUpdate, pointer::mouse_idle.after(bevy::input::InputSystems))
        // `HST_STRESS` (previews.rs) drives the select itself: no real key or pad reaches the menus or settings
        .init_resource::<Ticker>()
        .init_resource::<Icons>()
        .init_resource::<names::NameArt>()
        .init_resource::<slide::Slide>()
        .add_systems(Update, ((fit_grid, step.run_if(|| std::env::var_os("HST_STRESS").is_none()), flame::tick, splash::tick, draw, ticker_text).chain(), bgm, cursor::tick))
        .add_systems(Startup, (splash::load, roster::load_grades, backdrop::load))
        .add_systems(Last, cursor::show);
    // F131: the monochrome UI icons
    app.add_systems(Startup, ui_icons::load);
    // M14: the button legend
    legend::plugin(app);
    app.add_systems(Update, legend::fill.after(step));
    hints_page::plugin(app);
    app.add_systems(Update, takeover::watch.before(step).after(pointer::pointer));
    app.add_systems(Update, touch_seat::hold.after(step));
    app.add_systems(Update, takeover::updated.before(takeover::watch));
    app.add_systems(Update, last_picks::track.before(step));
    app.add_systems(Update, handicap::own_grades.before(step));
    app.add_systems(Update, played_grades::keep_csv.run_if(resource_exists_and_changed::<TParam>));
    app.init_resource::<umpire_mods::Pics>().add_systems(Update, umpire_mods::load.before(draw));
    app.init_resource::<court_mods::Pics>().add_systems(Update, court_mods::load.before(draw));
    app.add_systems(Update, trace::trace.after(online::poll).run_if(trace::on));
    app.init_resource::<pointer::Pending>().init_resource::<pointer::Hits>().add_systems(
        Update,
        (online::poll.after(step).before(draw), online::typing.before(step), names::typing.before(step), names::persist.after(step), names::name_art.after(step).before(draw), pointer::pointer.before(step).run_if(|| std::env::var_os("HST_STRESS").is_none())),
    );
    previews::plugin(app);
    plate_emote::plugin(app);
    assign_shake::plugin(app);
    mods_screen::plugin(app);
    osk::plugin(app);
    tour::plugin(app);
    gauntlet::plugin(app);
    challenge_screen::plugin(app);
    // F122: the Account pop-up's Copy and Import code
    clubhouse::account_plugin(app);
    // B221/B244: the menus take taps, so the on-screen pad's stick keeps to its corner there; the match frees it
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Startup, || crate::web::touch_menu(true));
}


#[cfg(test)]
mod tests;
