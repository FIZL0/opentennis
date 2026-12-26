//! B290: the Settings screen's pages (Display, Graphics, Sound, Controls, Online & Mods); every page but Controls is a
//! column of options, each a row with its value (or volume slider) between ◀ ▶ arrows.
//! B294 (user's mockup, 2026-10-14): the pages are tabs across the title band (L1 / R1), the rows compact in a list
//! panel, a side panel with the chosen option's name, description and choices; no description bar (the legend
//! strip's keys only); laid out on the whole view at any aspect (the select's [`Grid`] says how far it reaches).

use super::super::widescreen::{ASPECTS, aspect_choices};
use super::roster::{self, PX, PY, rounded};
use super::{legend, look, Draw, Effect, Grid, INK, MENU_SIZES, Menu, Press, RENDERERS, SAFE_AREAS, Screen, Settings, Tex, WHITE, controls, pointer, safe_area_name};
use crate::mods_online::Ask;
use crate::graphics::{FPS, Graphics, MESHES, MSAA, SCALES, SHADOWS};
use bevy::prelude::{KeyCode, default};

/// One option row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Opt {
    Display,
    Aspect,
    /// The menus' size (`widescreen::MENU_SCALE`).
    MenuSize,
    /// B608: how far in from the screen's edges the HUD and menus keep (`widescreen::MARGIN`).
    SafeArea,
    ShowFps,
    /// B301: the match's keyboard hints.
    KeyHints,
    /// B362: the pads' button icons (`legend::LAYOUTS`).
    ButtonIcons,
    /// Split screen's halves side by side (Vertical) or stacked (Horizontal).
    SplitScreen,
    Preset,
    Scale,
    Shadows,
    Msaa,
    Fps,
    Vsync,
    Original,
    Upscaled,
    /// B345: leave off-screen characters and effects undrawn (`cull.rs`).
    Cull,
    /// `Volumes`' slider `i`, 0..=10.
    Volume(usize),
    MenuMusic,
    MatchMusic,
    /// B474: the emotes' voice lines.
    EmoteVoices,
    /// added3: whose voices: the disc's or another release's (`voices`).
    VoiceLanguage,
    /// M165: ✕ picks a European or Japanese disc image and reads its voices in (`voices::add_disc`).
    AddVoices,
    /// T35: ✕ writes a bug report (the last sessions' recordings, settings, mods, build) and shows where it went.
    SaveBugReport,
    /// F146: ✕ hands the game's log over as plain text: the share sheet on a phone, its folder on a computer.
    ShareLog,
    Downloads,
    /// B339: how many store downloads run at once.
    AtOnce,
    /// B289: what to do with an online lobby's mods.
    OnlineMods,
    KeepDownloads,
    /// B737: this machine's own online input delay (`netplay::choose_delay`): Auto or 1–4 ticks.
    NetDelay,
    /// B273: the browser build's renderer.
    Renderer,
    /// B707: Hardware or Software drawing (`render_mode`), every build.
    Rendering,
    /// B118: the on-screen pad buzzes on each press.
    Vibration,
    /// B1004: the on-screen stick keeps its circle in a match too.
    TouchFixedStick,
    /// B1004: drag and size the on-screen pad, over the court from the pause or over the menu's backdrop (F110); locked
    /// only while the pad isn't on show (a controller took its place).
    TouchEdit,
    /// M172: controllers rumble in a match (`play::rumble`).
    MatchRumble,
    /// M175: which release's game a match plays (`rules_choice`).
    Rules,
    /// M176: a match's ticks a second, 60 or the European original's 50 (`match_speed`).
    MatchSpeed,
    /// F107: the game's own instant replays and □'s (`replay_choice::Replays`).
    InstantReplays,
    /// F107: how many times □ may replay one point (`replay_choice::PER_POINT`).
    ReplaysPerPoint,
    /// M180: which release's disc the game runs from (`disc::switch_base`); ✕ asks, then the game restarts on it.
    BaseDisc,
    /// B343: the speed-up switch (`Graphics::fewer_shadows`).
    FewerShadows,
    /// B364: the characters' share of triangles (`Graphics::mesh`, `lod.rs`).
    Mesh,
    /// Soft contact shade on the characters (`Graphics::shading`, `occlusion.rs`).
    Shading,
    /// M157: the crowd, small props and costume sway drawn (`Graphics::scenery`).
    CourtLife,
    /// B374: look for a newer release at start (`crate::update`), desktop only.
    UpdateCheck,
    /// B411: Graphics' last row, ✕ opens the Advanced sub-page (`Screen::Advanced`).
    Advanced,
    /// F55: this player's online name, `online.txt`'s, not `Settings`' (`online::settings`); ✕ types it.
    Name,
    /// F55: the relay online play falls back on (`online.txt`'s): n0's, none, or the player's own (✕ lists them).
    Relay,
    /// F123: ✕ opens the Hint Viewer, the disc's loading hints one at a time (`hints_page`).
    LoadingHints,
}
use Opt::*;

/// The Settings tabs, in order, and the pages they open; Gameplay (M167) only while it has a row, Touch Controls
/// (F109) only on a touch screen (`tabs_shown`).
pub(super) const TABS: [(&str, Screen); 7] = [
    ("Display", Screen::Display),
    ("Graphics", Screen::Graphics),
    ("Sound", Screen::Sound),
    ("Controls", Screen::Controls),
    ("Online & Mods", Screen::ModSettings),
    ("Gameplay", Screen::Gameplay),
    ("Touch Controls", Screen::TouchControls),
];
/// The tabs on show, a front part of `TABS` (a tab's tap finds its page by place): Touch Controls (F109) only on a
/// touch screen, Gameplay only where it has a row to show (it always has Rules, so never with Touch Controls hidden
/// behind it). B1144: not over a match either: the pause's Settings leave the touch rows to the main menu's.
pub(super) fn tabs_shown() -> &'static [(&'static str, Screen)] {
    tabs_on(touch_tab(super::touch_page(), super::super::touch_pad::in_match()))
}
/// B1144: whether Settings has its Touch Controls tab: on a screen played by touch (`touch`), and only from the main
/// menu, not the pause's Settings over a match (`in_match`).
fn touch_tab(touch: bool, in_match: bool) -> bool {
    touch && !in_match
}
/// [`tabs_shown`] on a screen played by touch (`touch`) or not.
fn tabs_on(touch: bool) -> &'static [(&'static str, Screen)] {
    &TABS[..if touch { 7 } else if gameplay().is_empty() { 5 } else { 6 }]
}
/// `page`'s tab (B411: Advanced's is Graphics).
pub(super) fn tab(page: Screen) -> usize {
    let page = if page == Screen::Advanced { Screen::Graphics } else { page };
    TABS.iter().position(|(_, s)| *s == page).unwrap_or(0)
}

/// The browser build stays in its page (`graphics::KEEP_WINDOWED`), so it has no Display mode row; it has a
/// Renderer instead (B273); phones are always fullscreen, so they have neither.
const DISPLAY: &[Opt] = if cfg!(any(target_os = "ios", target_os = "android")) { &[Aspect, MenuSize, SafeArea, ShowFps, KeyHints, ButtonIcons, SplitScreen] } else if cfg!(target_arch = "wasm32") { &[Renderer, Aspect, MenuSize, SafeArea, ShowFps, KeyHints, ButtonIcons, SplitScreen] } else { &[Display, Aspect, MenuSize, SafeArea, ShowFps, KeyHints, ButtonIcons, SplitScreen] };
/// B1084: the Display page's rows on this device: played by touch, no Key Hints (the keyboard's bar never shows there)
/// and, until a controller is pressed, no Button Icons (no button art shows while the touch screen plays).
fn display() -> &'static [Opt] {
    display_rows(super::touch_page(), super::legend::touch_now())
}
/// [`display`] on a screen played by touch (`touch`) or not, the touch screen the device last used (`by_touch`) or not.
fn display_rows(touch: bool, by_touch: bool) -> &'static [Opt] {
    static ROWS: std::sync::LazyLock<[Vec<Opt>; 2]> = std::sync::LazyLock::new(|| {
        let without = |gone: &[Opt]| DISPLAY.iter().copied().filter(|o| !gone.contains(o)).collect();
        [without(&[KeyHints]), without(&[KeyHints, ButtonIcons])]
    });
    match (touch, by_touch) {
        (false, _) => DISPLAY,
        (true, false) => &ROWS[0],
        (true, true) => &ROWS[1],
    }
}
/// B707: the Rendering row's place on the Graphics page (every build).
pub(super) fn rendering_row() -> usize {
    GRAPHICS.iter().position(|&o| o == Rendering).unwrap_or(0)
}
/// B707: a `Menu::switch` for the Rendering row rather than the Renderer: this bit, with 1 for Software.
pub(super) const MODE_SWITCH: u8 = 0x80;
/// What a preset sets, then the textures, Hardware/Software rendering (B707), then the way into Advanced.
const GRAPHICS: &[Opt] = &[Preset, Scale, Shadows, Msaa, Fps, Vsync, Original, Shading, Upscaled, Rendering, Advanced];
/// B411: Graphics → Advanced, the speed-up switches for a slow device.
const ADVANCED: &[Opt] = &[Mesh, FewerShadows, Cull, CourtLife];
const SOUND: &[Opt] = &[Volume(0), Volume(1), Volume(2), Volume(3), Volume(4), MenuMusic, MatchMusic, EmoteVoices, VoiceLanguage];
/// F55: Name and Relay first (concept K10: they left the old Online menu for here).
const MODS: &[Opt] = if cfg!(target_arch = "wasm32") { &[Name, Relay, Downloads, AtOnce, OnlineMods, KeepDownloads, NetDelay] } else { &[Name, Relay, Downloads, AtOnce, OnlineMods, KeepDownloads, NetDelay, UpdateCheck] };
/// M167: Gameplay's rows: how a match plays (offline Rules, match rumble go before Vibration), then the on-screen
/// pad's Vibration (B118, was the Mobile tab's), last since only a touch screen shows it (`gameplay`).
/// M176: Match Speed after Rules, shown only where a match can run at 50 Hz (`gameplay`).
/// M165: Add Disc (the AddVoices row) first, but in the browser (it can't keep another disc).
/// T35: Save Bug Report before Vibration, but in the browser (it records nothing); F146: Share Log after it.
const GAMEPLAY: &[Opt] = if cfg!(target_arch = "wasm32") { &[Rules, MatchSpeed, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints] } else { &[AddVoices, Rules, MatchSpeed, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints, SaveBugReport, ShareLog] };
/// M176: Gameplay's rows where 60 Hz is the only speed.
const GAMEPLAY_60: &[Opt] = if cfg!(target_arch = "wasm32") { &[Rules, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints] } else { &[AddVoices, Rules, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints, SaveBugReport, ShareLog] };
/// M180: [`GAMEPLAY`] and [`GAMEPLAY_60`] with Base Disc first, where 2+ releases' discs are here (`disc::bases`:
/// never in the browser).
const GAMEPLAY_BASE: &[Opt] = &[BaseDisc, AddVoices, Rules, MatchSpeed, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints, SaveBugReport, ShareLog];
const GAMEPLAY_60_BASE: &[Opt] = &[BaseDisc, AddVoices, Rules, MatchRumble, InstantReplays, ReplaysPerPoint, LoadingHints, SaveBugReport, ShareLog];
/// Gameplay's rows on this device: Base Disc only with another release's disc here (M180), Match Speed only with a
/// choice to make (F109: the touch rows have a page of their own, `TOUCH`).
fn gameplay() -> &'static [Opt] {
    match (!base_disc::bases().is_empty(), crate::match_speed::available().len() > 1) {
        (false, true) => GAMEPLAY,
        (false, false) => GAMEPLAY_60,
        (true, true) => GAMEPLAY_BASE,
        (true, false) => GAMEPLAY_60_BASE,
    }
}
/// F109: the Touch Controls page, shown only on a touch screen (`tabs_shown`): the on-screen pad's layout, its stick,
/// the way into editing it, then Vibration (B118); in the browser only Vibration (`web/touch.js` draws its own pad).
const TOUCH: &[Opt] = if cfg!(target_arch = "wasm32") { &[Vibration] } else { &[TouchFixedStick, TouchEdit, Vibration] };
/// The Touch Controls page's rows on this device: none where the pad isn't on.
fn touch() -> &'static [Opt] {
    touch_rows(touch_tab(super::touch_page(), super::super::touch_pad::in_match()))
}
/// [`touch`] on a screen played by touch (`touch`) or not.
fn touch_rows(touch: bool) -> &'static [Opt] {
    if touch { TOUCH } else { &[] }
}
/// B289: Online Mod Downloads' values.
const ASK_VALUES: [(Ask, &str); 3] = [(Ask::Each, "Ask"), (Ask::Always, "Always"), (Ask::Never, "Never")];

/// Page `s`'s options (none on a screen that isn't an options page).
pub(super) fn page(s: Screen) -> &'static [Opt] {
    match s {
        Screen::Display => display(),
        Screen::Graphics => GRAPHICS,
        Screen::Advanced => ADVANCED,
        Screen::Sound => SOUND,
        Screen::ModSettings => MODS,
        Screen::Gameplay => gameplay(),
        Screen::TouchControls => touch(),
        _ => &[],
    }
}

/// The options the browser build keeps off and locked (B227: Upscaled Downloads, `modstore::install`; P54:
/// Anti-aliasing on WebGL2, `graphics::webgl2`; M5a: Texture Replacements is open there, for the texture packs).
pub(super) fn locked(o: Opt) -> bool {
    locked_with(o, super::super::touch_pad::shown())
}

/// [`locked`] with the on-screen pad on show or not (`shown`). F110: Edit Touch Layout opens wherever the pad is on
/// show, in a match or not: locked only without it, as a controller took its place and there'd be nothing to move.
fn locked_with(o: Opt, shown: bool) -> bool {
    cfg!(target_arch = "wasm32") && matches!(o, Downloads) || o == Msaa && crate::graphics::webgl2() || o == TouchEdit && !shown
}

fn label(o: Opt) -> &'static str {
    match o {
        Display => "Display",
        Aspect => "Aspect Ratio",
        MenuSize => "Menu Size",
        SafeArea => "Safe Area",
        ShowFps => "Show FPS",
        KeyHints => "Key Hints",
        ButtonIcons => "Button Icons",
        SplitScreen => "Split Screen",
        Preset => "Preset",
        Scale => "Render Scale",
        Shadows => "Shadows",
        Msaa => "Anti-aliasing",
        Fps => "Frame Limit",
        Vsync => "VSync",
        Original => "Original Mode",
        Upscaled => "Texture Replacements",
        Cull => "Off-Screen Things",
        Volume(i) => ["Master", "Music", "Sound Effects", "Voices", "Ambience"][i],
        MenuMusic => "Menu Music",
        MatchMusic => "Match Music",
        EmoteVoices => "Emote Voices",
        VoiceLanguage => "Voice Language",
        AddVoices => "Add Disc",
        SaveBugReport => "Save Bug Report",
        ShareLog => "Share Log",
        Downloads => "Upscaled Downloads",
        AtOnce => "Downloads at Once",
        OnlineMods => "Online Mod Downloads",
        KeepDownloads => "Keep Online Downloads",
        NetDelay => "Netplay Delay",
        Name => "Name",
        Relay => "Relay",
        Renderer => "Renderer",
        Rendering => "Rendering",
        Vibration => "Vibration",
        TouchFixedStick => "Fixed Stick",
        TouchEdit => "Edit Touch Layout",
        LoadingHints => "Loading Hints",
        MatchRumble => "Match Rumble",
        Rules => "Rules",
        MatchSpeed => "Match Speed",
        InstantReplays => "Instant Replays",
        ReplaysPerPoint => "Replays per Point",
        BaseDisc => "Base Disc",
        UpdateCheck => "Updates",
        FewerShadows => "Low Shadows From",
        Mesh => "Mesh",
        Shading => "Character Shading",
        CourtLife => "Court Life",
        Advanced => "Advanced",
    }
}

fn about(o: Opt) -> &'static str {
    match o {
        Display => "Borderless fullscreen on the current monitor, or a window.",
        Aspect => aspect_about(),
        MenuSize => "Makes every menu smaller or bigger. The whole layout scales together, never stretched; the extra room goes around it.",
        SafeArea => "Keeps the menus and the match's score clear of the screen's edges; the picture always fills the screen. Auto keeps them off a phone's notch, camera cutout, rounded corners and home bar; a margin keeps them that far in from every edge as well (for a TV that crops its edges); None lets them reach the edges.",
        ShowFps => "Show the frame rate in the bottom-left corner, in the menus and in a match. Detailed: where each frame's time goes (game, simulation, rendering, waiting on the GPU/browser), meshes drawn and the renderer.",
        KeyHints => "Show the keyboard's keys at the bottom during a match while you play on the keyboard.",
        SplitScreen => "How split screen divides the window when players on both teams share this device: Vertical puts the halves side by side, Horizontal stacks them. A tall window always stacks them.",
        ButtonIcons => "The controller buttons the hints show. Auto: each controller's own (PlayStation, Switch, Steam Deck, else Xbox); or the same set for every controller.",
        Preset => "High: full quality, every speed-up off. Medium: looks the same as High, with Low Shadows From on Players & Court and Off-Screen Things on Skip. Low and Phone trade detail for frame rate. Lowest: the cheapest that keeps everything (half resolution, no shadows, simpler characters), for the weakest devices. Potato: Lowest with Court Life on Hide (no crowd, small props or costume sway), for handhelds. Auto picks one for this device, then times the first seconds of each match and lowers the resolution and shadows until it holds 60 fps.",
        Scale => "Draw the 3D scene (court, players, ball) at this share of the window's resolution, scaled up to fill it; menus and the HUD stay sharp. Lower runs faster. Above 100 % draws it larger and scales it down: smoother edges, more work for the graphics card.",
        Shadows => "Off, or the shadow map's detail (Low: one cascade; Advanced's Low Shadows From picks what casts one). Original: the trees' and buildings' shadows soft as on the PS2 (Original Mode always draws them so).",
        Msaa if locked(o) => "Off on WebGL2: anti-aliasing makes the browser build every drawing setup a second time, which stalls the first match for seconds. WebGPU (Display → Renderer) or the desktop app has it.",
        Msaa => "Smooth the court's jagged edges (MSAA): off, 2x or 4x samples per pixel.",
        Fps => "The most frames drawn a second (the game itself always runs at 60 Hz).",
        Vsync => "Wait for the display between frames: no tearing, at most its refresh rate.",
        Mesh => "How detailed the players, their rackets and the court's figures (umpire, ball kids, crowd) are: the highest share draws every triangle, a lower one only that share of them and runs faster on a weak GPU, most of all with detailed mod characters. Faces and the edges between parts keep their shape. Applies from the next match.",
        Shading => "On: soft shade in the players' and figures' creases (under the chin, skirt and arms). Off: no shade there. Worked out as each character loads, so a change shows from the next match. Always off in Original Mode.",
        Original => "Draw at the PS2's 640x448, 4:3, with the disc's textures, scaled up unfiltered.",
        Downloads if locked(o) => "Upscaled textures aren't available in the browser.",
        Upscaled if cfg!(target_arch = "wasm32") => "Draw the installed texture packs' textures in place of the disc's.",
        Upscaled => "Draw the installed texture packs' textures and the ones in mods/texture-replacements in place of the disc's, and mods' upscaled textures (those from the next match).",
        CourtLife => "Show: the crowd, the other figures around the court, the small props and the costumes' sway are drawn. Hide: they're left out, which runs faster on a weak device. The match plays the same either way.",
        Cull => "The picture looks the same either way. Skip: players, figures and effects out of view aren't drawn (nor shadows from outside the light's view), which is usually faster. Draw: everything is drawn each frame; pick it if Skip makes this device slower.",
        Volume(0) => "The volume of everything.",
        Volume(1) => "The menu and match music and the jingles.",
        Volume(2) => "The ball, the crowd, the weather and the menu sounds.",
        Volume(3) => "The players' and the umpire's voices.",
        Volume(_) => "The court's surroundings: birds, surf, chimes and court mods' ambience.",
        MenuMusic => "Play music in the menus.",
        MatchMusic => "Play each court's music during a match.",
        EmoteVoices => "Hear the players' voice lines when they emote. Off mutes them on this device only; the emote itself still plays.",
        VoiceLanguage if cfg!(target_arch = "wasm32") => "The players', the umpire's and the crowd's voices in another release's language: the desktop and phone apps can take them from the European or Japanese disc.",
        VoiceLanguage => "The players', the umpire's and the crowd's voices in another release's language, heard at once. Gameplay → Add Disc brings the languages in. Only you hear it: the match plays exactly the same, online too.",
        AddVoices if cfg!(target_os = "ios") => "Copies another release's voices into the game, then they're on Voice Language. In the Files app, put the European (Everybody's Tennis: English, French, Italian, German, Spanish, Japanese) or Japanese (Minna no Tennis) disc image in Hot Shots Tennis → voices, then choose Add Voices here. It takes a few seconds; afterwards the image can go.",
        SaveBugReport => "Saves one file to send in with a bug report: the last few sessions' button presses (the game records them as you play, nothing else), your settings, your mods and their versions, and the game's version. With it the bug can be played back exactly as it happened.",
        ShareLog if cfg!(any(target_os = "ios", target_os = "android")) => "Sends the game's log as plain text files through the share sheet (mail, a messenger, a drive): this launch's and the one before's, so a crash's log is in it too. It may name your device's folders.",
        ShareLog => "Opens the folder holding the game's log, hst-log.txt (this launch's) and hst-log-previous.txt (the one before's), to attach to a message or a bug report. A launch from a terminal logs there instead. It may name your folders.",
        AddVoices => "Choose the European (Everybody's Tennis: English, French, Italian, German, Spanish, Japanese) or Japanese (Minna no Tennis) disc image: the game copies its voices (about 25 MB a language) and they're on Voice Language. It takes a few seconds; afterwards the image can go.",
        Downloads => "Download mods' upscaled textures from the mod store (most of a mod's size).",
        AtOnce => "How many mods the mod store downloads side by side (Download all, or several installs). Auto: 3 on a computer, 2 in a browser, 1 on a phone; a browser keeps each one in memory until it's saved, so it allows fewer.",
        OnlineMods => "When another player online picks a mod you don't have: ask each time, always download it, or never (you'll see the character it's based on instead).",
        KeepDownloads => "After an online match, the mods you downloaded for it: ask whether to add them to your mods, always add them, or never.",
        NetDelay => "How long your own presses wait before they count in an online match, so they reach the other players in time. Higher: the other players warp (jump when your game corrects a guess) less often, but your controls feel later. Lower: quicker controls, more warping on a slow connection. A tick is 1/60 s. Auto is 2 ticks. Each player sets their own.",
        Renderer => "Auto: WebGPU when the browser has it, else WebGL2; the one in use shows in brackets, with Hardware (drawn by the graphics card) or Software (drawn by the CPU, much slower: turn on the browser's hardware acceleration). A change asks first: the page reloads into it.",
        Rendering => rendering_about(),
        Vibration => vibration_about(),
        TouchFixedStick => "On: the stick stays in its circle at the bottom left during a match too. Off: it comes to wherever your left thumb lands.",
        TouchEdit => "Drag the stick and the buttons where your thumbs want them, and size them. Tap one, then - or + to size it; Reset puts them back; Done saves, Back leaves them as they were.",
        LoadingHints => "Look through all of the loading screen's hints, one at a time, whether you've seen them before a match or not. Left and right turn the page (or swipe, or tap the arrows); Back returns here.",
        MatchRumble => "Controllers rumble in a match: hard on a mistimed or framed hit, a short crisp tick on a sweet-spot hit, a thump when a hard serve lands (the receiver's, and softer the server's) and when the ball hits you. Your own controller only; never in replays.",
        MatchSpeed => "How many times a second the match moves on. 60 Hz is the US and Japanese game. 50 Hz is the European original (Everybody's Tennis), retimed by its makers for 50 Hz television: the same game at its own timing, from the European disc's data, so it shows once that disc is here (the game's own, or beside it). Online, the lobby always plays its host's speed.",
        InstantReplays => "On: the game shows its own instant replays of great points, and you can ask for the last point's replay after it ends. Asked Only: only the replays you ask for. Off: no replays at all. Online, the lobby plays its host's choice.",
        ReplaysPerPoint => "How many times you can ask to replay the same point; once they're used up the replay hint goes away. Online, a point replays at most once.",
        BaseDisc => "Which release's disc the game runs from: its menus and their text, its pictures, and the game Rules plays by default. The other releases' discs stay beside it, so Rules and Voice Language still offer them. A change asks first, then the game restarts on that disc (a disc image is copied in first, which takes a few seconds).",
        Rules => "Which release's game a match plays: the US one (Hot Shots Tennis) or the Japanese one (Minna no Tennis), an earlier build with a few rules of its own (no counters or special serves, a mistimed hard toss never strays, a different aim on lobs and smashes). A release shows once its disc is here: the game's own, or another release's disc in the same folder. Online, the lobby always plays its host's rules.",
        UpdateCheck => "Look for a newer version while the game runs. Ask: the main menu asks Update? the first time it finds one. Always: it installs by itself where it can (a phone's installer still asks you to confirm). Never: no looking.",
        FewerShadows => "Which things cast a shadow at Low shadows. Players & Court: only the players, the umpire and what shades the court, which is faster. Everything: every figure and prop too, as at High. Works only when Shadows is Low; at any other setting it changes nothing.",
        Advanced => "Switches that trade a little detail for speed on a slow device: how detailed the characters are, what casts Low shadows, whether off-screen things are drawn, and the life around the court.",
        Name => "Your name on your seats in an online lobby; a lobby you host is listed under it.",
        Relay => if cfg!(target_arch = "wasm32") {
            "The relay carries an online match when players can't connect directly: n0's public relays or your own for the internet; Off for this network only (no internet needed): codes go by copied link both ways. Every player in a lobby needs the same one."
        } else {
            "The relay carries an online match when players can't connect directly: n0's public relays, none (this network only), or your own iroh-relay (type its URL, kept in online.txt). Every player in a lobby needs the same one."
        },
    }
}

/// B608: Auto fills the screen everywhere (the Safe Area setting keeps the menus off the notch); B624: Stretch is back.
fn aspect_about() -> &'static str {
    "Auto fills the screen; a fixed ratio shows the whole picture at that shape, black bars around it; Stretch fills the whole screen with the menus and score too, past the notch and the Safe Area margin."
}

/// B707: the mode drawing now, where it isn't the setting's (not restarted yet, or no software renderer here).
fn rendering_running(m: &Menu) -> Option<&'static str> {
    let soft = *crate::graphics::SOFTWARE.get()?;
    (soft != m.settings.software).then_some(crate::render_mode::MODES[soft as usize].1)
}

/// B707: the Rendering row's text, and a line when Software was asked for but this device has none.
fn rendering_about() -> &'static str {
    const ABOUT: &str = "Hardware draws with your graphics chip and is fastest. If players, courts or effects look wrong or go missing, try Software: it draws on the CPU, so it's slower but works the same on every device. A change asks first, then restarts the game.";
    if let Some(why) = crate::render_mode::NO_SOFTWARE.filter(|_| crate::render_mode::MISSING.load(std::sync::atomic::Ordering::Relaxed)) {
        why
    } else if crate::render_mode::MISSING.load(std::sync::atomic::Ordering::Relaxed) && crate::render_mode::bundled_missing() {
        // B710: an install updated from the bare game, before updates brought the software renderer along
        "Hardware draws with your graphics chip and is fastest. Software draws on the CPU, but the software renderer that comes with the Linux download isn't in this game's folder (an older update brought only the game), so the game is drawing with Hardware (shown in brackets). The game fetches it by itself while it checks for updates, ready the next time you open it; or download the game again and unpack it over this one."
    } else if crate::render_mode::MISSING.load(std::sync::atomic::Ordering::Relaxed) {
        "Hardware draws with your graphics chip and is fastest. Software draws on the CPU, slower but the same on every device; it couldn't start on this device, so the game is drawing with Hardware (shown in brackets). Picking Software again tries once more."
    } else if !crate::render_mode::can_restart() {
        "Hardware draws with your graphics chip and is fastest. If players, courts or effects look wrong or go missing, try Software: it draws on the CPU, so it's slower but works the same on every device. A change applies the next time you open the game."
    } else {
        ABOUT
    }
}

/// B329: the Vibration row's text, by what this browser can do (`web/touch.js`).
fn vibration_about() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    let can = crate::web::vibration();
    #[cfg(target_arch = "wasm32")]
    let can = can.as_str();
    #[cfg(not(target_arch = "wasm32"))]
    let can = if cfg!(any(target_os = "ios", target_os = "android")) { "haptic" } else { "vibrate" };
    match can {
        "haptic" => "A light haptic tick on each press of the on-screen controls.",
        "vibrate" => "Buzz briefly on each press of the on-screen controls. Android: not while the phone's ringer is on Silent.",
        "firefox" => "Firefox for Android doesn't let web pages vibrate, so this does nothing here. Chrome on Android buzzes.",
        _ => "This browser can't vibrate, so this does nothing here.",
    }
}

/// M180: Base Disc's side of `disc` (a desktop's; the browser build has no `disc` and never shows the row).
#[cfg(not(target_arch = "wasm32"))]
use crate::disc as base_disc;
#[cfg(target_arch = "wasm32")]
mod base_disc {
    use hst_data::discs::Edition;
    #[derive(Clone, Debug, PartialEq)]
    #[allow(dead_code)]
    pub enum Switch {
        Idle,
        Busy,
        Failed(String),
    }
    pub fn bases() -> Vec<Edition> {
        Vec::new()
    }
    pub fn base() -> Option<Edition> {
        None
    }
    pub fn switching() -> Switch {
        Switch::Idle
    }
    pub fn switch_base(_: Edition) {}
}

/// M180: a release's name on the Base Disc row.
fn base_name(e: hst_data::discs::Edition) -> &'static str {
    use hst_data::discs::Edition;
    match e {
        Edition::Us => "US (Hot Shots Tennis)",
        Edition::Japan => "Japanese (Minna no Tennis)",
        Edition::Europe => "European (Everybody's Tennis)",
    }
}

/// M180: the Base Disc row's value: the disc the game runs from, or how a switch is going.
fn base_value() -> String {
    match base_disc::switching() {
        base_disc::Switch::Busy => "Switching…".into(),
        base_disc::Switch::Failed(_) => "Couldn't switch".into(),
        base_disc::Switch::Idle => base_disc::base().map_or("", base_name).into(),
    }
}

/// M180: a `Menu::switch` for the Base Disc row: this bit, with the release's index in `Edition::ALL`.
pub(super) const BASE_SWITCH: u8 = 0x40;

/// M165: the Add Voices row's value: what ✕ does, or how far a disc is.
fn add_voices_value() -> String {
    use crate::voices::Adding;
    match crate::voices::adding() {
        Adding::Picking => "Choosing…".into(),
        Adding::Reading(f) => format!("Reading {:.0} %", f * 100.0),
        Adding::Added(_) => "Added".into(),
        Adding::Failed(_) => "Not added".into(),
        Adding::Idle if cfg!(target_os = "ios") => "Read folder".into(),
        Adding::Idle => "Choose disc".into(),
    }
}

/// M165: the side panel's line under Add Voices: the picker up, the languages a disc brought, or why it didn't.
fn add_voices_note() -> Option<String> {
    use crate::voices::{Adding, LANGS};
    match crate::voices::adding() {
        Adding::Idle => None,
        Adding::Picking => Some("Choose the disc image in the file picker.".into()),
        Adding::Reading(_) => Some("Copying the disc's voices. You can leave this page; it carries on.".into()),
        Adding::Added(langs) => Some(format!("Added: {}. Choose one under Sound → Voice Language.", langs.iter().map(|&l| LANGS[l as usize].name).collect::<Vec<_>>().join(", "))),
        Adding::Failed(why) => Some(why),
    }
}

/// T35: the last Save Bug Report's outcome: the file, or why there isn't one.
static BUG_REPORT: std::sync::Mutex<Option<Result<std::path::PathBuf, String>>> = std::sync::Mutex::new(None);

/// B962: how many bug reports this launch saved (each press writes a fresh one).
static BUG_REPORTS_SAVED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// B962: the folder this launch already opened for a bug report: not opened again, so the game keeps the focus.
static BUG_REPORT_FOLDER: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// T35: writes the bug report; on a desktop its folder opens for the player to send the file (phones show the path).
fn save_bug_report() {
    #[cfg(test)]
    if let Some(data) = tests::BUG_REPORT_DATA.lock().unwrap().clone() {
        return save_bug_report_with(|| crate::bug_record::report::save(&data, "test"));
    }
    save_bug_report_with(|| crate::bug_record::save_report(crate::handshake::build()));
}

/// T35/B962: a Save Bug Report press: `save` writes the report, then its outcome is shown (and on a desktop its folder
/// opened, the first time only).
fn save_bug_report_with(save: impl FnOnce() -> Result<std::path::PathBuf, String>) {
    let r = save();
    match &r {
        Ok(p) => {
            bevy::log::info!("bug report: {}", p.display());
            BUG_REPORTS_SAVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let first = p.parent().is_some_and(|dir| BUG_REPORT_FOLDER.lock().unwrap().replace(dir.to_path_buf()).as_deref() != Some(dir));
            #[cfg(not(any(test, target_os = "ios", target_os = "android")))]
            if let Some(dir) = p.parent().filter(|_| first) {
                crate::modstore::open(&dir.to_string_lossy());
            }
            #[cfg(any(test, target_os = "ios", target_os = "android"))]
            let _ = first;
            #[cfg(target_os = "android")]
            BUG_REPORT_SHARED.store(crate::android::share(p, "application/zip"), std::sync::atomic::Ordering::Relaxed);
            #[cfg(target_os = "ios")]
            crate::ios::share(p);
        }
        Err(e) => bevy::log::warn!("bug report: {e}"),
    }
    *BUG_REPORT.lock().unwrap() = Some(r);
}

/// B874/B873: whether the last bug report went to the phone's share sheet (mail, a messenger, a drive: the player picks).
static BUG_REPORT_SHARED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// B873: whether iOS showed the share sheet (it opens a moment after the save, on the main thread).
fn ios_shared() -> bool {
    #[cfg(target_os = "ios")]
    return crate::ios::shared();
    #[cfg(not(target_os = "ios"))]
    false
}

/// T35: the Save Bug Report row's value: what ✕ does, or how the last one went; B962: from the second report on, with
/// how many were saved, so each press shows.
fn bug_report_value() -> String {
    match &*BUG_REPORT.lock().unwrap() {
        None => "Save".into(),
        Some(Ok(_)) => match BUG_REPORTS_SAVED.load(std::sync::atomic::Ordering::Relaxed) {
            0 | 1 => "Saved".into(),
            n => format!("Saved ({n})"),
        },
        Some(Err(_)) => "Not saved".into(),
    }
}

/// T35: the side panel's line under Save Bug Report: where the file is, or why it isn't.
fn bug_report_note() -> Option<String> {
    let shown = if !cfg!(any(target_os = "ios", target_os = "android")) {
        // B962: the folder opens with the first report only
        if BUG_REPORTS_SAVED.load(std::sync::atomic::Ordering::Relaxed) > 1 { " (its folder opened with the first one)" } else { " (its folder is open)" }
    } else if BUG_REPORT_SHARED.load(std::sync::atomic::Ordering::Relaxed) || cfg!(target_os = "ios") && ios_shared() {
        " (the share sheet opened with it)"
    } else {
        ""
    };
    match &*BUG_REPORT.lock().unwrap() {
        None => None,
        Some(Ok(p)) => {
            // the name and its folder apart (the side panel breaks lines between words), the home folder as ~
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            let dir = p.parent().map(|d| d.display().to_string()).unwrap_or_default();
            let home = std::env::var("HOME").ok().filter(|h| h.len() > 1 && dir.starts_with(h.as_str()));
            let dir = home.map_or(dir.clone(), |h| format!("~{}", &dir[h.len()..]));
            Some(format!("Saved as {name} in {dir}{shown}. Attach that file to your bug report."))
        }
        Some(Err(e)) => Some(format!("Couldn't save it: {e}")),
    }
}

/// F146: the last Share Log press's outcome: the log's folder and its files, or why there's none.
static SHARE_LOG: std::sync::Mutex<Option<Result<(std::path::PathBuf, Vec<std::path::PathBuf>), String>>> = std::sync::Mutex::new(None);

/// F146: whether the last Share Log press opened Android's share sheet (iOS says so itself: [`ios_shared`]).
static LOG_SHARED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F146: a Share Log press: the log files as they are, to the share sheet on a phone, else their folder opened.
fn share_log() {
    #[cfg(test)]
    if let Some(data) = tests::BUG_REPORT_DATA.lock().unwrap().clone() {
        return share_log_with(Ok(crate::bug_record::report::log_files(&data)));
    }
    share_log_with(crate::bug_record::log_files());
}

/// F146: shares (or on a computer shows) the log files `found` names; none there is a "Not shared" with the reason.
fn share_log_with(found: Result<(std::path::PathBuf, Vec<std::path::PathBuf>), String>) {
    let r = found.and_then(|(dir, files)| if files.is_empty() { Err(format!("there's no log in {} yet", home_tilde(&dir))) } else { Ok((dir, files)) });
    match &r {
        Ok((dir, files)) => {
            bevy::log::info!("share log: {} file(s) in {}", files.len(), dir.display());
            #[cfg(not(any(test, target_os = "ios", target_os = "android")))]
            crate::modstore::open(&dir.to_string_lossy());
            #[cfg(target_os = "android")]
            LOG_SHARED.store(crate::android::share_all(files, "text/plain"), std::sync::atomic::Ordering::Relaxed);
            #[cfg(target_os = "ios")]
            crate::ios::share_all(files);
            let _ = (dir, files);
        }
        Err(e) => bevy::log::warn!("share log: {e}"),
    }
    *SHARE_LOG.lock().unwrap() = Some(r);
}

/// F146: `dir` with the home folder as ~ (as the bug report's note shows it).
fn home_tilde(dir: &std::path::Path) -> String {
    let dir = dir.display().to_string();
    match std::env::var("HOME").ok().filter(|h| h.len() > 1 && dir.starts_with(h.as_str())) {
        Some(h) => format!("~{}", &dir[h.len()..]),
        None => dir,
    }
}

/// F146: the Share Log row's value: what ✕ does, or how the last press went.
fn share_log_value() -> String {
    let phone = cfg!(any(target_os = "ios", target_os = "android"));
    match &*SHARE_LOG.lock().unwrap() {
        None if phone => "Share".into(),
        None => "Open folder".into(),
        // (Android: only once its share sheet took the files; else the note says where they are)
        Some(Ok(_)) if cfg!(target_os = "android") && !LOG_SHARED.load(std::sync::atomic::Ordering::Relaxed) => "Not shared".into(),
        Some(Ok(_)) if phone => "Shared".into(),
        Some(Ok(_)) => "Opened".into(),
        Some(Err(_)) => "No log".into(),
    }
}

/// F146: the side panel's line under Share Log: which files went where, or why none did.
fn share_log_note() -> Option<String> {
    match &*SHARE_LOG.lock().unwrap() {
        None => None,
        Some(Ok((dir, files))) => {
            let names = files.iter().map(|f| f.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect::<Vec<_>>().join(" and ");
            let dir = home_tilde(dir);
            Some(if !cfg!(any(target_os = "ios", target_os = "android")) {
                format!("{names} in {dir} (its folder is open). Attach them to your message.")
            } else if LOG_SHARED.load(std::sync::atomic::Ordering::Relaxed) || cfg!(target_os = "ios") && ios_shared() {
                format!("The share sheet opened with {names}.")
            } else {
                format!("Couldn't open the share sheet: the log is {names} in {dir}.")
            })
        }
        Some(Err(e)) => Some(format!("Couldn't share it: {e}")),
    }
}

/// A Menu Size value's word (`MENU_SIZES`: 0 Auto, else tenths).
fn menu_size_name(t: u8) -> String {
    if t == 0 { "Auto".into() } else { format!("{}%", t as u32 * 10) }
}

fn fps_name(fps: u32) -> String {
    if fps == 0 { "Uncapped".into() } else { format!("{fps} fps") }
}

/// B316: the words of the rows whose values are small indices, shared by [`choices`] and [`Settings::value`].
const SHOW_FPS_NAMES: [&str; 3] = ["Off", "On", "Detailed"];
const SHADOW_NAMES: [&str; 4] = ["Off", "Low", "High", "Original"];
const MSAA_NAMES: [&str; 3] = ["Off", "2x", "4x"];

/// B294: every value `o` can take, in order, as [`Settings::value`] words it (the side panel's choices).
/// added3: a row with only one choice to show (Voice Language with only the disc's voices): ◀ ▶ leave it be.
pub(super) fn fixed(o: Opt) -> bool {
    matches!(o, VoiceLanguage | Rules | MatchSpeed) && choices(o).len() < 2
}

fn choices(o: Opt) -> Vec<String> {
    let words = |v: &[&str]| v.iter().map(|w| w.to_string()).collect();
    match o {
        _ if locked(o) => words(&["Off"]),
        Display => words(&["Fullscreen", "Window"]),
        SplitScreen => words(&["Vertical", "Horizontal"]),
        Aspect => words(&ASPECTS[..aspect_choices()]),
        MenuSize => MENU_SIZES.iter().map(|&t| menu_size_name(t)).collect(),
        SafeArea => SAFE_AREAS.iter().map(|&m| safe_area_name(m)).collect(),
        Preset => Graphics::PRESETS.iter().map(|(n, _)| n.to_string()).chain([AUTO.into(), "Custom".into()]).collect(),
        Scale => SCALES.iter().map(|s| format!("{s} %")).collect(),
        Mesh => MESHES.iter().map(|s| format!("{s} %")).collect(),
        Shadows => words(&SHADOW_NAMES),
        Msaa => words(&MSAA_NAMES),
        ShowFps => words(&SHOW_FPS_NAMES),
        Renderer => RENDERERS.iter().map(|(_, n)| n.to_string()).collect(),
        Rendering => crate::render_mode::MODES.iter().map(|(_, n)| n.to_string()).collect(),
        ButtonIcons => super::legend::LAYOUTS.iter().map(|l| l.0.to_string()).collect(),
        Fps => FPS.map(fps_name).to_vec(),
        Volume(_) => (0..=10).map(|v| v.to_string()).collect(),
        OnlineMods | KeepDownloads | UpdateCheck => ASK_VALUES.iter().map(|(_, n)| n.to_string()).collect(),
        AtOnce => (0..=super::max_downloads()).map(at_once_name).collect(),
        NetDelay => (0..=crate::play::netplay::MOST_DELAY).map(net_delay_name).collect(),
        VoiceLanguage => crate::voices::available().into_iter().map(|l| crate::voices::LANGS[l as usize].name.to_string()).collect(),
        Rules => crate::rules_choice::available().into_iter().map(|r| crate::rules_choice::name(r).to_string()).collect(),
        MatchSpeed => crate::match_speed::available().into_iter().map(|hz| crate::match_speed::name(hz).to_string()).collect(),
        InstantReplays => crate::replay_choice::Replays::ALL.iter().map(|r| r.name().to_string()).collect(),
        ReplaysPerPoint => crate::replay_choice::PER_POINT.into_iter().map(crate::replay_choice::per_point_name).collect(),
        BaseDisc => base_disc::bases().into_iter().map(|e| base_name(e).to_string()).collect(),
        Relay => super::online::RELAY_CHOICES.iter().map(|c| c.to_string()).collect(),
        Advanced | AddVoices | SaveBugReport | ShareLog | Name | TouchEdit | LoadingHints => Vec::new(),
        // B1162: what each value does, not On/Off (off first, as On/Off)
        FewerShadows => words(&["Everything", "Players & Court"]),
        Cull => words(&["Draw", "Skip"]),
        CourtLife => words(&["Hide", "Show"]),
        _ => words(&["Off", "On"]),
    }
}

/// B498: rows with this many choices or more open a dropdown list on ✕ (On/Off keeps the ‹ › toggle; user 2026-10-17:
/// every row with more than two choices is a dropdown).
const LIST: usize = 3;

/// B498: whether `o` opens a dropdown (a slider or a way in never does).
pub(super) fn listed(o: Opt) -> bool {
    !locked(o) && !matches!(o, Volume(_) | Advanced | AddVoices | SaveBugReport | ShareLog | LoadingHints) && choices(o).len() >= LIST
}

/// B498: a dropdown choice's short hint (the presets'), so Low and Phone tell apart without the side panel.
fn hint(o: Opt, c: &str) -> &'static str {
    match (o, c) {
        (Preset, "High") => "full quality, no speed-ups",
        (Preset, "Medium") => "High with speed-ups on",
        (Preset, "Low") => "less detail, more fps",
        (Preset, "Lowest") => "half res, no shadows",
        (Preset, "Potato") => "Lowest, no crowd",
        (Preset, "Phone") => "for phones and tablets",
        (Preset, AUTO) => "picks and tunes itself",
        (Preset, "Custom") => "your own mix",
        (NetDelay, "1 tick") => "quickest controls, most warping",
        (NetDelay, "4 ticks") => "fewest warps, latest controls",
        (Relay, c) => super::online::relay_hint(c),
        // P137: a phone's frame limits above 60
        (Fps, c) if crate::graphics::battery_note(FPS.into_iter().find(|&f| fps_name(f) == c).unwrap_or(60)).is_some() => "smoother, ~2x battery, warmer",
        _ => "",
    }
}

/// B737: a Netplay Delay value's words (0 Auto, else ticks).
pub(super) fn net_delay_name(n: usize) -> String {
    match n {
        0 => format!("Auto ({} ticks)", crate::play::netplay::AUTO_DELAY),
        1 => "1 tick".into(),
        n => format!("{n} ticks"),
    }
}

/// B339: a Downloads at Once value's word (0 Auto).
fn at_once_name(n: usize) -> String {
    if n == 0 { "Auto".into() } else { n.to_string() }
}

/// B1162: whether row `o` changes nothing at graphics `g` (Low Shadows From away from Low shadows): drawn greyed out.
fn no_effect(g: &Graphics, o: Opt) -> bool {
    o == FewerShadows && g.shadows != crate::graphics::Shadows::Low
}

fn on_off(on: bool) -> String {
    if on { "On" } else { "Off" }.into()
}

/// The next (`d` = 1) or previous (−1) of `list` after `cur` (the first if `cur` isn't in it).
fn cycle<T: PartialEq + Copy>(list: &[T], cur: T, d: isize) -> T {
    let i = list.iter().position(|x| *x == cur).map_or(0, |i| (i as isize + d).rem_euclid(list.len() as isize) as usize);
    list[i]
}

/// P53: the Preset row's word for `Graphics::auto`.
const AUTO: &str = "Auto";

impl Settings {
    /// M140: the Updates row's choice: Never is Check for Updates off, else Ask or Always.
    fn updates(&self) -> Ask {
        match (self.update_check, self.updates_always) {
            (false, _) => Ask::Never,
            (true, true) => Ask::Always,
            (true, false) => Ask::Each,
        }
    }

    /// Change `o` one step in direction `d`.
    pub(super) fn step(&mut self, o: Opt, d: isize) {
        let g = &mut self.graphics;
        // P53: setting the graphics by hand ends Auto's timing
        g.auto &= !matches!(o, Scale | Shadows | Msaa | Fps | Vsync | Original | Cull | FewerShadows | Mesh | Shading | CourtLife);
        match o {
            Display => g.windowed = !g.windowed,
            Aspect => self.aspect = (self.aspect as isize + d).rem_euclid(aspect_choices() as isize) as u8,
            MenuSize => self.menu_size = cycle(&MENU_SIZES, self.menu_size, d),
            SafeArea => self.safe_area = cycle(&SAFE_AREAS, self.safe_area, d),
            ShowFps => g.show_fps = (g.show_fps as isize + d).rem_euclid(3) as u8,
            KeyHints => self.key_hints = !self.key_hints,
            SplitScreen => self.split_stacked = !self.split_stacked,
            ButtonIcons => self.button_icons = (self.button_icons as isize + d).rem_euclid(super::legend::LAYOUTS.len() as isize) as u8,
            // P53: Auto after the presets: the device's pick, timed in matches
            Preset => {
                let names: Vec<_> = Graphics::PRESETS.iter().map(|(n, _)| *n).chain([AUTO]).collect();
                let n = cycle(&names, if g.auto { AUTO } else { g.preset() }, d);
                self.preset(n);
            }
            Scale => g.scale = cycle(&SCALES, g.scale, d),
            Shadows => g.shadows = cycle(&SHADOWS, g.shadows, d),
            Msaa => g.msaa = cycle(&MSAA, g.msaa, d),
            Fps => g.fps = cycle(&FPS, g.fps, d),
            Vsync => g.vsync = !g.vsync,
            Original => {
                g.original = !g.original;
                crate::textures::switch(self.upscaled_textures && !g.original);
            }
            Cull => g.cull = !g.cull,
            CourtLife => g.scenery = !g.scenery,
            Shading => g.shading = !g.shading,
            // Upscaled Downloads follows Texture Replacements (B227)
            Upscaled => {
                self.upscaled_textures = !self.upscaled_textures;
                self.upscaled_downloads = self.upscaled_textures;
                // the textures on screen swap at once; Original Mode keeps the disc's (B222)
                crate::textures::switch(self.upscaled_textures && !self.graphics.original);
            }
            Volume(i) => {
                let v = &mut self.volumes.0[i];
                *v = (*v as isize + d).clamp(0, 10) as _;
            }
            MenuMusic => self.menu_music = !self.menu_music,
            MatchMusic => self.music = !self.music,
            EmoteVoices => {
                self.emote_voices = !self.emote_voices;
                crate::audio::EMOTE_VOICES.store(self.emote_voices, std::sync::atomic::Ordering::Relaxed);
            }
            VoiceLanguage => {
                self.voice_language = cycle(&crate::voices::available(), self.voice_language, d);
                crate::voices::choose(self.voice_language);
            }
            Downloads => self.upscaled_downloads = !self.upscaled_downloads,
            AtOnce => self.downloads = (self.downloads as isize + d).rem_euclid(super::max_downloads() as isize + 1) as u8,
            KeepDownloads => self.keep_downloads = cycle(&ASK_VALUES.map(|(a, _)| a), self.keep_downloads, d),
            OnlineMods => self.online_mods = cycle(&ASK_VALUES.map(|(a, _)| a), self.online_mods, d),
            NetDelay => {
                self.net_delay = (self.net_delay as isize + d).rem_euclid(crate::play::netplay::MOST_DELAY as isize + 1) as u8;
                crate::play::netplay::choose_delay(self.net_delay as usize);
            }
            Renderer => self.renderer = (self.renderer as isize + d).rem_euclid(RENDERERS.len() as isize) as u8,
            Rendering => self.software = !self.software,
            Vibration => self.vibration = !self.vibration,
            TouchFixedStick => self.touch_fixed_stick = !self.touch_fixed_stick,
            MatchRumble => {
                self.match_rumble = !self.match_rumble;
                crate::play::rumble::ON.store(self.match_rumble, std::sync::atomic::Ordering::Relaxed);
            }
            Rules => {
                // the main disc's own release saves as the default, so another main disc plays its own
                let r = cycle(&crate::rules_choice::available(), crate::rules_choice::chosen(), d);
                self.rules = if r == crate::rules_choice::own() { 0 } else { r };
                crate::rules_choice::choose_soon(self.rules);
            }
            MatchSpeed => {
                self.match_speed = cycle(&crate::match_speed::available(), crate::match_speed::chosen(), d);
                crate::match_speed::choose(self.match_speed);
            }
            InstantReplays => {
                self.replays.replays = cycle(&crate::replay_choice::Replays::ALL, self.replays.replays, d);
                crate::replay_choice::choose(self.replays);
            }
            ReplaysPerPoint => {
                self.replays.per_point = cycle(&crate::replay_choice::PER_POINT, self.replays.per_point, d);
                crate::replay_choice::choose(self.replays);
            }
            // M140: Ask / Always / Never, Never being the older Check for Updates off
            UpdateCheck => {
                let a = cycle(&ASK_VALUES.map(|(a, _)| a), self.updates(), d);
                self.update_check = a != Ask::Never;
                crate::update::CHECK.store(self.update_check, std::sync::atomic::Ordering::Relaxed);
                self.updates_always = a == Ask::Always;
                crate::update::ALWAYS.store(self.updates_always, std::sync::atomic::Ordering::Relaxed);
            }
            FewerShadows => g.fewer_shadows = !g.fewer_shadows,
            Mesh => g.mesh = cycle(&MESHES, g.mesh, d),
            // M180: changes only through its confirm popup (`Menu::switch_step`): the game restarts on the disc
            // F55: Name and Relay are `online.txt`'s (`Menu::online_row_step`)
            Advanced | AddVoices | SaveBugReport | ShareLog | BaseDisc | Name | Relay | TouchEdit | LoadingHints => {}
        }
    }

    /// Preset `n` (one of `Graphics::PRESETS`' names, or Auto: the device's pick); the window and Show FPS stay.
    fn preset(&mut self, n: &str) {
        let g = &mut self.graphics;
        *g = match Graphics::PRESETS.iter().find(|(m, _)| *m == n) {
            Some((_, p)) => Graphics { auto: false, ..g.keep(*p) },
            None => Graphics { windowed: g.windowed, show_fps: g.show_fps, ..super::auto_graphics() },
        };
    }

    /// B498: set `o` to its `j`th choice ([`choices`]), as stepping to it would (Preset's Custom changes nothing).
    pub(super) fn pick(&mut self, o: Opt, j: usize) {
        let all = choices(o);
        let Some(want) = all.get(j) else { return };
        if self.value(o) == *want || o == Preset && want == "Custom" {
            return;
        }
        if o == Preset {
            self.preset(want);
            return;
        }
        let was = *self;
        for _ in 0..all.len() {
            self.step(o, 1);
            if self.value(o) == *want {
                return;
            }
        }
        *self = was;
    }

    /// The value shown beside `o` (a slider's is its number).
    pub(super) fn value(&self, o: Opt) -> String {
        let g = &self.graphics;
        match o {
            TouchEdit => if locked(o) { "Off" } else { "Edit" }.into(),
            LoadingHints => "View".into(),
            _ if locked(o) => "Off".into(),
            Display => if g.windowed { "Window" } else { "Fullscreen" }.into(),
            Aspect => ASPECTS[self.aspect as usize].into(),
            MenuSize => menu_size_name(self.menu_size),
            SafeArea => safe_area_name(self.safe_area),
            ShowFps => SHOW_FPS_NAMES[g.show_fps.min(2) as usize].into(),
            KeyHints => on_off(self.key_hints),
            SplitScreen => if self.split_stacked { "Horizontal" } else { "Vertical" }.into(),
            ButtonIcons => super::legend::LAYOUTS[self.button_icons as usize].0.into(),
            Preset if g.auto => AUTO.into(),
            Preset => g.preset().into(),
            Scale => format!("{} %", g.scale),
            Shadows => SHADOW_NAMES[g.shadows as usize].into(),
            Msaa => MSAA_NAMES[g.msaa.ilog2().min(2) as usize].into(),
            Fps => fps_name(g.fps),
            Vsync => on_off(g.vsync),
            Original => on_off(g.original),
            Cull => if g.cull { "Skip" } else { "Draw" }.into(),
            CourtLife => if g.scenery { "Show" } else { "Hide" }.into(),
            Mesh => format!("{} %", g.mesh),
            Shading => on_off(g.shading),
            Upscaled => on_off(self.upscaled_textures),
            Volume(i) => self.volumes.0[i].to_string(),
            MenuMusic => on_off(self.menu_music),
            MatchMusic => on_off(self.music),
            EmoteVoices => on_off(self.emote_voices),
            VoiceLanguage => crate::voices::LANGS[self.voice_language as usize].name.into(),
            KeepDownloads => ASK_VALUES.iter().find(|(a, _)| *a == self.keep_downloads).unwrap().1.into(),
            Downloads => on_off(self.upscaled_downloads),
            AtOnce => at_once_name(self.downloads as usize),
            OnlineMods => ASK_VALUES.iter().find(|(a, _)| *a == self.online_mods).unwrap().1.into(),
            NetDelay => net_delay_name(self.net_delay as usize),
            Renderer => RENDERERS[self.renderer as usize].1.into(),
            Rendering => crate::render_mode::MODES[self.software as usize].1.into(),
            Vibration => on_off(self.vibration),
            TouchFixedStick => on_off(self.touch_fixed_stick),
            MatchRumble => on_off(self.match_rumble),
            Rules => crate::rules_choice::name(crate::rules_choice::chosen()).into(),
            MatchSpeed => crate::match_speed::name(crate::match_speed::chosen()).into(),
            InstantReplays => self.replays.replays.name().into(),
            ReplaysPerPoint => crate::replay_choice::per_point_name(self.replays.per_point),
            BaseDisc => base_value(),
            UpdateCheck => ASK_VALUES.iter().find(|(a, _)| *a == self.updates()).unwrap().1.into(),
            FewerShadows => if g.fewer_shadows { "Players & Court" } else { "Everything" }.into(),
            Advanced => ">".into(),
            // F55: `online.txt`'s, shown by `Menu::row_value`
            Name | Relay => String::new(),
            AddVoices => add_voices_value(),
            SaveBugReport => bug_report_value(),
            ShareLog => share_log_value(),
        }
    }
}

impl Menu {
    /// An options page (B326, as the confirm screen's Sets and Games): ✕ on a row picks it, ◀ ▶ then change it (applied
    /// and saved at once), ✕ keeps it, ○ puts back what it was; ◀ ▶ on a row not picked do nothing; L1 / R1 and ○ as
    /// [`Self::step_tabs`].
    /// B498: a row with many choices ([`listed`]) opens a dropdown on ✕ instead ([`Self::step_list`]); B877: its ◀ ▶
    /// do nothing.
    pub(super) fn step_page(&mut self, k: Press, out: &mut Vec<Effect>) {
        let o = page(self.screen).get(self.sel).copied().filter(|&o| !locked(o));
        // B411: Advanced is never picked (it opens its page); M165: nor Add Voices (it opens the file picker)
        if matches!(o, Some(Advanced | AddVoices | SaveBugReport | ShareLog | BaseDisc | TouchEdit | LoadingHints)) {
            self.editing = None;
        }
        // F55: Name and Relay are `online.txt`'s, not `Settings`' (`online::settings`)
        if let Some(o @ (Name | Relay)) = o
            && self.online_row_step(o, k, out)
        {
            return;
        }
        if let Some(j) = self.listing {
            self.step_list(o, j, k, out);
            return;
        }
        if let Some(was) = self.editing {
            let Some(o) = o else {
                self.editing = None;
                return;
            };
            if k.left || k.right {
                let now = self.settings;
                self.settings.step(o, if k.left { -1 } else { 1 });
                if self.settings != now {
                    out.extend([Effect::Sound(0), Effect::SaveSettings]);
                }
            } else if k.ok {
                self.editing = None;
                out.push(Effect::Sound(2));
            } else if k.back {
                self.editing = None;
                if self.settings != was {
                    let shown = self.settings.upscaled_textures && !self.settings.graphics.original;
                    self.settings = was;
                    crate::audio::EMOTE_VOICES.store(was.emote_voices, std::sync::atomic::Ordering::Relaxed);
                    crate::play::rumble::ON.store(was.match_rumble, std::sync::atomic::Ordering::Relaxed);
                    crate::voices::choose(was.voice_language);
                    if shown != (was.upscaled_textures && !was.graphics.original) {
                        crate::textures::switch(was.upscaled_textures && !was.graphics.original);
                    }
                    crate::rules_choice::choose_soon(was.rules);
                    crate::match_speed::choose(was.match_speed);
                    crate::replay_choice::choose(was.replays);
                    out.push(Effect::SaveSettings);
                }
                out.push(Effect::Sound(1));
            }
            return;
        }
        // B411: Advanced opens its page instead of being picked
        if k.ok && o == Some(Advanced) {
            self.go(Screen::Advanced, out);
            return;
        }
        // M165: Add Voices opens the file picker (once: a press while a disc is read does nothing)
        if k.ok && o == Some(AddVoices) {
            if !crate::voices::adding_busy() {
                crate::voices::add_disc();
                out.push(Effect::Sound(2));
            }
            return;
        }
        // T35: Save Bug Report writes the report at once and shows where it went
        if k.ok && o == Some(SaveBugReport) {
            save_bug_report();
            out.push(Effect::Sound(2));
            return;
        }
        // F146: Share Log hands the log over at once
        if k.ok && o == Some(ShareLog) {
            share_log();
            out.push(Effect::Sound(2));
            return;
        }
        if k.ok && o == Some(TouchEdit) {
            super::super::touch_pad::EDITING.store(true, std::sync::atomic::Ordering::Relaxed);
            out.push(Effect::Sound(2));
            return;
        }
        // F123: Loading Hints opens the Hint Viewer over the page, on its first hint
        if k.ok && o == Some(LoadingHints) {
            super::hints_page::open();
            out.push(Effect::Sound(2));
            return;
        }
        // M180: Base Disc asks before it switches (the game restarts on the disc): with two releases ✕ asks for the
        // other one, with three it opens the list; ◀ ▶ do nothing; nothing while a switch is under way
        if o == Some(BaseDisc) && (k.left || k.right || k.ok && (!listed(BaseDisc) || base_disc::switching() == base_disc::Switch::Busy)) {
            if k.ok && base_disc::switching() != base_disc::Switch::Busy {
                let other = base_disc::bases().into_iter().find(|&e| Some(e) != base_disc::base());
                if let Some(i) = other.and_then(|e| hst_data::discs::Edition::ALL.iter().position(|&a| a == e)) {
                    self.switch = Some((BASE_SWITCH | i as u8, 0));
                    out.push(Effect::Sound(2));
                }
            }
            return;
        }
        if let Some(o) = o.filter(|&o| listed(o)) {
            if k.ok {
                self.editing = Some(self.settings);
                self.listing = Some(choices(o).iter().position(|c| *c == self.settings.value(o)).unwrap_or(0));
                out.push(Effect::Sound(2));
                return;
            }
            // B877: a dropdown changes only through its list, never ◀ ▶ (user 2026-12-03)
            if k.left || k.right {
                return;
            }
        }
        // B707: Rendering asks before it switches (the game restarts into it)
        if o == Some(Rendering) && k.ok {
            self.switch = Some((MODE_SWITCH | !self.settings.software as u8, 0));
            out.push(Effect::Sound(2));
            return;
        }
        // a two-way row (On/Off) flips at once on ✕, nothing to confirm (user 2026-10-21)
        if let Some(o) = o.filter(|&o| k.ok && !matches!(o, Volume(_)) && choices(o).len() == 2) {
            let now = self.settings;
            self.settings.step(o, 1);
            if self.settings != now {
                out.extend([Effect::Sound(2), Effect::SaveSettings]);
            }
            return;
        }
        if k.ok && o.is_some() {
            self.editing = Some(self.settings);
            out.push(Effect::Sound(2));
            return;
        }
        self.step_tabs(k, out);
    }

    /// B498: one press while row `o`'s dropdown is open on choice `j`: ↑ ↓ move (wrapping), ✕ picks it (applied and
    /// saved) and closes, ○ closes it unchanged; nothing else.
    fn step_list(&mut self, o: Option<Opt>, j: usize, k: Press, out: &mut Vec<Effect>) {
        let Some(o) = o.filter(|&o| listed(o)) else {
            (self.listing, self.editing) = (None, None);
            return;
        };
        let n = choices(o).len();
        if k.up || k.down {
            self.listing = Some((j + if k.down { 1 } else { n - 1 }) % n);
            out.push(Effect::Sound(0));
        } else if k.ok && o == BaseDisc {
            // M180: another release asks first (the game restarts on it); the one running just closes the list
            (self.listing, self.editing) = (None, None);
            let picked = base_disc::bases().get(j).copied().filter(|&e| Some(e) != base_disc::base());
            if let Some(i) = picked.and_then(|e| hst_data::discs::Edition::ALL.iter().position(|&a| a == e)) {
                self.switch = Some((BASE_SWITCH | i as u8, 0));
            }
            out.push(Effect::Sound(2));
        } else if k.ok && o == Renderer {
            // B327: a different renderer asks first (the page reloads into it); the one in use just closes the list
            (self.listing, self.editing) = (None, None);
            if j as u8 != self.settings.renderer {
                self.switch = Some((j as u8, 0));
            }
            out.push(Effect::Sound(2));
        } else if k.ok {
            (self.listing, self.editing) = (None, None);
            let now = self.settings;
            self.settings.pick(o, j);
            out.push(Effect::Sound(2));
            if self.settings != now {
                out.push(Effect::SaveSettings);
            }
        } else if k.back {
            (self.listing, self.editing) = (None, None);
            out.push(Effect::Sound(1));
        }
    }

    /// B327: one press while the Renderer switch's popup is up (it takes them all; it opens on a renderer picked from
    /// the row's list): ↑ ↓ move between Switch and Cancel, ✕ chooses, ○ is Cancel. Switch saves the setting, which reloads
    /// the page into it (`web::renderer`); Cancel leaves it as it was. Returns whether the popup was up.
    pub(super) fn switch_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some((r, c)) = self.switch else { return false };
        if k.up || k.down {
            self.switch = Some((r, 1 - c));
            out.push(Effect::Sound(0));
        } else if k.ok && c == 0 && r & (MODE_SWITCH | BASE_SWITCH) == BASE_SWITCH {
            // M180: the game copies the disc in if it must, then restarts on it (`disc::switch_base`)
            self.switch = None;
            if let Some(&e) = hst_data::discs::Edition::ALL.get((r & !BASE_SWITCH) as usize) {
                base_disc::switch_base(e);
            }
            out.push(Effect::Sound(2));
        } else if k.ok && c == 0 {
            if r & MODE_SWITCH != 0 {
                self.settings.software = r & 1 != 0;
            } else {
                self.settings.renderer = r;
            }
            self.switch = None;
            out.extend([Effect::Sound(2), Effect::SaveSettings]);
        } else if k.ok || k.back {
            self.switch = None;
            out.push(Effect::Sound(1));
        }
        true
    }

    /// The Controls page's Reset to defaults? popup, as [`Self::switch_step`]'s: Reset puts every binding back, Cancel
    /// leaves them. Returns whether the popup was up.
    pub(super) fn reset_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(c) = self.reset_ask else { return false };
        if k.up || k.down {
            self.reset_ask = Some(1 - c);
            out.push(Effect::Sound(0));
        } else if k.ok && c == 0 {
            self.reset_ask = None;
            out.extend([Effect::Sound(2), Effect::ResetControls]);
        } else if k.ok || k.back {
            self.reset_ask = None;
            out.push(Effect::Sound(1));
        }
        true
    }

    /// Any Settings page: L1 / R1 open the tab before / after it (wrapping), ○ goes back to the main menu's
    /// Settings row (closes the pause overlay); B411: on Advanced, ○ goes back to Graphics' Advanced row.
    pub(super) fn step_tabs(&mut self, k: Press, out: &mut Vec<Effect>) {
        if k.back && self.screen == Screen::Advanced {
            self.screen = Screen::Graphics;
            self.sel = GRAPHICS.len() - 1;
            out.push(Effect::Sound(1));
        } else if k.prev || k.next {
            let tabs = tabs_shown();
            let n = tabs.len();
            self.go_tab(tabs[(tab(self.screen) + if k.next { 1 } else { n - 1 }) % n].1, out);
        } else if k.back && self.settings_back() {
            // B558: back to the select or lobby they were opened from
            out.push(Effect::Sound(1));
        } else if k.back {
            self.sel = self.main_at(super::home::Row::Settings);
            self.screen = Screen::Main;
            out.push(Effect::Sound(1));
        }
    }

    /// B442: open Settings tab `page` (L1 / R1, a tap on its pill) with the soft cursor tick, not the select cue.
    pub(super) fn go_tab(&mut self, page: Screen, out: &mut Vec<Effect>) {
        self.screen = page;
        self.sel = 0;
        self.rows_top = 0;
        // F55: Online & Mods' Name and Relay rows show `online.txt`
        if page == Screen::ModSettings {
            out.push(Effect::Online(super::online::Fx::Cfg));
        }
        // B291: Controls opens on the column of the device last used (a phone has no keyboard)
        self.keys_tab = !super::legend::mobile() && super::legend::last_style() == super::legend::Style::Keys;
        out.push(Effect::Sound(0));
    }
}

/// B294: the Settings pages' list (of `n` rows) and side panel on the view `g` fits (the side panel under the list in a portrait
/// window), from under the top bar down to the legend strip. B448: as the Mods page's panels (`look`), on the view a
/// portrait window draws larger (`zoom`); B471: a portrait view's page tabs in a row of their own over them.
pub(super) fn boxes(g: &Grid, n: usize) -> ([f32; 4], [f32; 4]) {
    let (portrait, zoom) = zoom(g);
    let [l, t, r, b] = zoom.inner(g.view);
    let (x0, x1) = (l + look::MARGIN * PX, r - look::MARGIN * PX);
    let w = x1 - x0;
    let top = t + look::TOP_BAR * PY + if portrait { (look::PILL + look::ROW_GAP) * PY } else { 4.0 * PY };
    let h = b - look::LEGEND - top;
    let gap = look::GAP;
    if portrait {
        // the list as tall as the page's `n` rows want, the panel the rest
        let lh = (2.0 * look::RIM + look::STRIP + 2.5 + FOOT + 2.0 * look::PAD) * PY + PITCH * PY * n as f32;
        let lh = lh.min(h - 160.0 - gap * PY);
        ([x0, top, w, lh], [x0, top + lh + gap * PY, w, h - lh - gap * PY])
    } else {
        let dw = (340.0 * PX).min(w * 0.4);
        ([x0, top, w - dw - gap * PX, h], [x1 - dw, top, dw, h])
    }
}

/// B608: whether page `s`'s list still works on the view `g` at a bigger Menu Size: all its rows at full pitch, or a
/// scrolling list that keeps at least `MIN_SHOWN` of them on view (a long page like Graphics or Controls scrolls
/// rather than never growing past 100%).
pub(super) fn rows_fit(g: &Grid, s: Screen) -> bool {
    let n = if s == Screen::Controls { controls::action_names().count() + 1 } else { page(s).len() };
    let (list, _) = boxes(g, n);
    let more = if pinned(s) { 1.0 } else { 0.0 };
    let (shown, pitch) = rows_shown(list, n, more);
    if shown >= n as f32 + more { pitch >= PITCH * PY - 1e-3 } else { shown >= MIN_SHOWN }
}

/// The fewest rows a scrolling Settings list keeps on view at a bigger Menu Size (`rows_fit`).
const MIN_SHOWN: f32 = 5.0;

/// B448: a list's foot (the footnote) and a row's pitch, mockup px.
const FOOT: f32 = 30.0;
const PITCH: f32 = 46.0;

/// B471: the header strip (mockup px) of a list of `n` rows: the main menu's, slimmer where the rows wouldn't keep
/// their full pitch under it (a very wide window's Controls).
fn strip(list: [f32; 4], n: usize) -> f32 {
    let full = (2.0 * look::RIM + look::STRIP + 2.5 + 2.0 * look::PAD + FOOT + PITCH * n as f32) * PY;
    if list[3] >= full { look::STRIP } else { 30.0 }
}

/// B471: the light green of the side panel's strip.
/// Each Settings page's own header colour, so the tabs tell apart at a glance (user 2026-10-21).
fn band(s: Screen) -> [f32; 3] {
    look::c(match s {
        Screen::Graphics | Screen::Advanced => 0x8a4fd0,
        Screen::Sound => 0xe0404c,
        Screen::Controls => 0xe8862e,
        Screen::ModSettings => 0x3aa45a,
        Screen::Gameplay => 0x1f9fae,
        Screen::TouchControls => 0xc84a9a,
        _ => look::BLUE,
    })
}

/// The side panel's strip: the page's colour, halfway to white.
fn side_band(s: Screen) -> [f32; 3] {
    band(s).map(|v| (v + 128.0) / 2.0)
}

/// Whether `g` is a portrait view, and the zoom its page draws with (`look::Zoom`).
fn zoom(g: &Grid) -> (bool, look::Zoom) {
    let portrait = g.detail[0] <= g.strip[0];
    (portrait, look::Zoom::of(g.view, portrait))
}

/// The rows' room in the list `list` of `n` rows: its top and height (under the strip, over the footnote).
fn room(list: [f32; 4], n: usize) -> (f32, f32) {
    let top = list[1] + (look::RIM + strip(list, n) + 2.5 + look::PAD) * PY;
    (top, list[1] + list[3] - (look::RIM + look::PAD + FOOT) * PY - top)
}

/// How many rows' room (of `n` rows and `more` besides) shows in the list `list`, and the pitch: all of it, squeezed
/// a little where needed; past that, as Controls' table, the rows that fit whole spread over the room and the rest
/// scroll (user 2026-10-21).
fn rows_shown(list: [f32; 4], n: usize, more: f32) -> (f32, f32) {
    let (_, h) = room(list, n);
    let want = n as f32 + more;
    let fits = (h / (PITCH * PY) + 0.15).floor().max(1.0);
    if fits >= want { (want, (h / want).min(PITCH * PY)) } else { (fits, h / fits) }
}

/// Row `at` (a fractional place, from the first on view) of `n` rows and `more` rows' room besides in the list
/// `list`, a scroll bar's lane kept right of it when they don't all show; and the pitch.
fn slot(list: [f32; 4], n: usize, more: f32, at: f32) -> ([f32; 4], f32) {
    let inset = look::RIM + look::PAD;
    let (top, _) = room(list, n);
    let (shown, pitch) = rows_shown(list, n, more);
    let lane = if shown < n as f32 + more { (look::BAR + look::PAD) * PX } else { 0.0 };
    let gap = (pitch * 0.12).min(look::ROW_GAP * PY);
    ([list[0] + inset * PX, top + pitch * at, list[2] - 2.0 * inset * PX - lane, pitch - gap], pitch)
}

/// B498: whether page `s`'s first row (Graphics' Preset) sits alone over the rest: its "Start here" label over it
/// and a divider under it, half a row's room each.
fn pinned(s: Screen) -> bool {
    s == Screen::Graphics
}

/// Row `i`'s place on page `s`, in rows from the list's top (B498: past a pinned first row's label and divider).
fn place(s: Screen, i: usize) -> f32 {
    match (pinned(s), i) {
        (false, _) => i as f32,
        (true, 0) => 0.5,
        (true, _) => i as f32 + 1.0,
    }
}

/// Page `s`'s `n` rows in the list `list` scrolled to row `top` first on view: how far up they've moved, in rows
/// (never past the last row at the foot).
fn scrolled(s: Screen, list: [f32; 4], n: usize, top: usize) -> f32 {
    let more = if pinned(s) { 1.0 } else { 0.0 };
    if top == 0 { 0.0 } else { place(s, top).min(n as f32 + more - rows_shown(list, n, more).0) }
}

/// Row `i` of page `s`'s `n` in the list `list`, the rows scrolled to `top` ([`page_top`]); `None` off view.
/// (B1091: the page draws [`row_at`], scrolled where a finger may have left it.)
#[cfg(test)]
pub(super) fn page_row(s: Screen, list: [f32; 4], n: usize, i: usize, top: usize) -> Option<[f32; 4]> {
    row_at(s, list, n, i, scrolled(s, list, n, top))
}

/// B1091: how far (rows) page `m.screen`'s `n` rows in the list `list` stand scrolled up: where a finger's drag left
/// them (`pointer::pull`), moved only to keep the chosen row in view; else as the cursor puts them ([`page_view`]).
fn rows_up(d: &Draw, m: &Menu, list: [f32; 4], n: usize) -> f32 {
    let s = m.screen;
    let normal = scrolled(s, list, n, page_view(m));
    let more = if pinned(s) { 1.0 } else { 0.0 };
    let (shown, pitch) = rows_shown(list, n, more);
    if n == 0 || shown >= n as f32 + more {
        return normal;
    }
    let (y, h) = room(list, n);
    let sel = m.sel.min(n - 1);
    let l = pointer::pull::List {
        band: [list[0], y, list[2], h],
        anchor: d.anchor,
        per: 1.0 / pitch,
        end: n as f32 + more - shown,
        room: shown,
        sel: (sel, place(s, sel), place(s, sel) + 1.0),
    };
    // (B1113: on a portrait view the page is drawn zoomed)
    let z = zoom(&m.grid).1;
    pointer::pull::zoomed(z.c, z.z, || pointer::pull::shift(Some(s), &l, normal))
}

/// B1091: row `i` of page `s`'s `n` in the list `list`, the rows scrolled up `up` rows; `None` unless all of it shows.
fn row_at(s: Screen, list: [f32; 4], n: usize, i: usize, up: f32) -> Option<[f32; 4]> {
    let more = if pinned(s) { 1.0 } else { 0.0 };
    let at = place(s, i) - up;
    (at >= -1e-3 && at + 1.0 <= rows_shown(list, n, more).0 + 1e-3).then(|| slot(list, n, more, at).0)
}

/// B840: the Settings page's first row on view after the cursor moves: the chosen row centred, held at the first and
/// last rows (no blank past either end).
pub(super) fn page_top(m: &Menu) -> usize {
    let s = m.screen;
    let n = page(s).len();
    if n == 0 {
        return 0;
    }
    let (list, _) = boxes(&m.grid, n);
    let half = rows_shown(list, n, if pinned(s) { 1.0 } else { 0.0 }).0 / 2.0;
    let sel = m.sel.min(n - 1);
    let off = |top: usize| (place(s, sel) - scrolled(s, list, n, top) + 0.5 - half).abs();
    let centred = (0..=sel).min_by(|&a, &b| off(a).total_cmp(&off(b)).then(a.cmp(&b))).unwrap_or(0);
    view_from(m, centred)
}

/// The Settings page's first row on view as drawn: where it was, moved just enough to show the chosen row and no
/// further than the last row needs (as Controls', `controls_top`), so a hovered row never scrolls the list.
pub(super) fn page_view(m: &Menu) -> usize {
    view_from(m, m.rows_top)
}

/// The Settings page's first row on view: `from`, moved just enough to show the chosen row and no further than the
/// last row needs.
fn view_from(m: &Menu, from: usize) -> usize {
    let s = m.screen;
    let n = page(s).len();
    if n == 0 {
        return 0;
    }
    let (list, _) = boxes(&m.grid, n);
    let shown = rows_shown(list, n, if pinned(s) { 1.0 } else { 0.0 }).0 + 1e-3;
    let sel = m.sel.min(n.saturating_sub(1));
    let mut top = from.min(sel);
    while top < sel && place(s, sel) - scrolled(s, list, n, top) + 1.0 > shown {
        top += 1;
    }
    while top > 0 && place(s, n - 1) - scrolled(s, list, n, top - 1) + 1.0 <= shown {
        top -= 1;
    }
    top
}

/// B498: a pinned first row's "START HERE" label over it and the dashed divider under it.
/// (B1091: the rows scrolled up `up` rows, half a row at most.)
fn pin_marks(d: &mut Draw, list: [f32; 4], n: usize, up: f32) {
    let ([x, y, w, h], pitch) = slot(list, n, 1.0, 0.5 - up);
    let soft = look::c(look::MUTED);
    let hs = (11.0 * PY).min(pitch * 0.4);
    d.text("START HERE", x + 16.0 * PX, y - pitch * 0.25 - hs / 2.0 - 1.0 * PY, hs, soft);
    let ry = y + h + (pitch * 0.5 + pitch - h) / 2.0 - 1.0 * PY;
    let (dash, step) = (10.0 * PX, 18.0 * PX);
    let mut dx = x + 8.0 * PX;
    while dx + dash <= x + w - 8.0 * PX {
        d.q(Tex::Solid, [0.0; 4], [dx, ry, dash, 2.0 * PY], soft, 128.0);
        dx += step;
    }
}

/// B471: the page in the main menu's look: the wall, the blue title band with its "Settings" tab, the page tabs
/// between L1 / R1 (a tap opens one) in the top bar, the list panel with the page's name and count on its blue strip
/// over its rows and its footnote under them, and the side panel; the list box and the side box. The caller draws
/// the rows and the side panel's words.
fn chrome(d: &mut Draw, m: &Menu, n: usize, name: &str, foot: &str) -> ([f32; 4], [f32; 4]) {
    let (list, side) = boxes(&m.grid, n);
    settings_bar(d, m, side[0] + side[2], 0.0);
    let [sx, sy, sw, sh] = look::panel(d, list, strip(list, n), band(m.screen));
    // the page's name outlined white and its count of rows on the strip
    let (ix, iw) = (sx + look::PAD * PX, sw - 2.0 * look::PAD * PX);
    let hs = 20.0 * PY;
    // (B291: Controls' tabs take the strip after its name instead of a count)
    let count = if m.screen == Screen::Controls { String::new() } else { format!("{n} {}", if n == 1 { "option" } else { "options" }) };
    let cs = 13.0 * PY;
    let cw = d.width(&count, cs);
    let title = roster::ellipsis(d, name, hs, iw - cw - 12.0 * PX);
    look::bold(d, &title, [ix, sy + (sh - hs) / 2.0], hs, WHITE);
    look::bold(d, &count, [ix + iw - cw, sy + (sh - cs) / 2.0], cs, WHITE);
    footnote(d, m, list, foot);
    look::panel(d, side, strip(list, n), side_band(m.screen));
    (list, side)
}

/// The wall's blue title band with its "Settings" tab and the page tabs between L1 / R1 (a tap opens one) in the top
/// bar (a portrait view: a row of their own under it), ending at `right` less `reserve` mockup px (B609: Controls'
/// Reset button there).
fn settings_bar(d: &mut Draw, m: &Menu, right: f32, reserve: f32) {
    let (portrait, z) = zoom(&m.grid);
    let view = z.inner(m.grid.view);
    let tab_end = look::top(d, m.grid.view, "Settings", look::c(look::BLUE));
    let tabs = tabs_shown();
    let words: Vec<String> = tabs.iter().map(|t| t.0.to_string()).collect();
    let on = tabs.iter().position(|t| t.1 == TABS[tab(m.screen)].1);
    let x = if portrait { view[0] + look::MARGIN * PX } else { tab_end };
    let ty = if portrait { view[1] + look::TOP_BAR * PY } else { look::bar_y(view[1]) };
    look::tabs(d, [x, ty, right - reserve * PX - x], &words, look::Tabs::Bar, on, None, (!super::title_bar::taps_only()).then_some((5, 6)), [false; 2], pointer::Act::Tab);
}

/// A panel `list`'s footnote under its rows, over a light rule (B558: over the select or the lobby, the host's
/// countdown in its place).
fn footnote(d: &mut Draw, m: &Menu, list: [f32; 4], foot: &str) {
    let inset = look::RIM + look::PAD;
    let (ix, iw) = (list[0] + inset * PX, list[2] - 2.0 * inset * PX);
    let fs = 12.5 * PY;
    let fy = list[1] + list[3] - (inset + FOOT) * PY;
    d.q(Tex::Solid, [0.0; 4], [ix, fy + 2.0 * PY, iw, 2.0 * PY], look::c(look::RULE), 128.0);
    let ty = fy + (FOOT * PY - fs) / 2.0 + 3.0 * PY;
    match super::over::countdown(m) {
        Some(words) => d.text(&words, ix, ty, fs, look::c(look::BLUE)),
        None => d.text(&roster::ellipsis(d, foot, fs, iw), ix, ty, fs, look::c(look::MUTED)),
    }
}

/// The side panel (its light green strip, `strip` mockup px high, drawn by `chrome`): the name outlined on the strip, what it does, a rule
/// headed `heading` (CHOICES) over its choices as words (the current one blue; B1182: not pills, which looked tappable) and a
/// footnote.
#[allow(clippy::too_many_arguments)]
fn side_panel(d: &mut Draw, side: [f32; 4], strip: f32, name: &str, about: &str, heading: &str, chips: &[String], now: Option<&str>, note: &str) {
    let [x, y, w, h] = side;
    let bottom = y + h - (look::RIM + look::PAD) * PY;
    let (x, w) = (x + (look::RIM + look::PAD) * PX, w - 2.0 * (look::RIM + look::PAD) * PX);
    let sh = strip * PY;
    let ns = (20.0 * PY * (w / d.width(name, 20.0 * PY).max(1.0)).min(1.0)).max(14.0 * PY);
    let shown = roster::ellipsis(d, name, ns, w);
    look::bold(d, &shown, [x, y + look::RIM * PY + (sh - ns) / 2.0], ns, WHITE);
    let (ink, soft) = (look::c(look::INK), look::c(look::MUTED));
    let mut y = y + (look::RIM + 2.5) * PY + sh + 14.0 * PY;
    y = look::para(d, about, [x, y], w, 14.0 * PY, 19.0 * PY, 8, ink) + 14.0 * PY;
    if !chips.is_empty() {
        // the rule: its heading in small capitals, a light line on to the edge
        let hs = 11.0 * PY;
        let head = heading.to_uppercase();
        d.text(&head, x, y, hs, soft);
        let hx = x + d.width(&head, hs) + 8.0 * PX;
        d.q(Tex::Solid, [0.0; 4], [hx, y + hs / 2.0 - 1.0 * PY, x + w - hx, 2.0 * PY], look::c(look::RULE), 128.0);
        y += hs + 10.0 * PY;
        // B1182: the choices as words, not pills (pills look tappable and these aren't): the current one blue, a
        // soft dot between them, wrapping to the next line where they run past the edge
        let (lh, cs) = (19.0 * PY, 13.0 * PY);
        let gap = d.width(" \u{b7} ", cs);
        let mut cx = x;
        for (i, c) in chips.iter().enumerate() {
            let shown = roster::ellipsis(d, c, cs, w);
            let cw = d.width(&shown, cs);
            if i > 0 {
                if cx + gap + cw > x + w {
                    (cx, y) = (x, y + lh);
                } else {
                    d.text(" \u{b7} ", cx, y, cs, soft);
                    cx += gap;
                }
            }
            let cur = now == Some(c.as_str());
            d.text(&shown, cx, y, cs, if cur { look::c(look::BLUE) } else { ink });
            cx += cw;
        }
        y += lh + 14.0 * PY;
    }
    // (M159: as many lines as the panel has room for, never fewer than 5: iOS's Install info is long)
    look::para(d, note, [x, y], w, 12.5 * PY, 17.0 * PY, (((bottom - y) / (17.0 * PY)) as usize).max(5), soft);
}

/// B471: a list row: the main menu's grey pill (the chosen one yellow), its `label` on the left (white, dark on
/// yellow; `dim` faded).
fn row_pill(d: &mut Draw, r @ [x, y, _, h]: [f32; 4], on: bool, label: &str, room: f32, dim: bool) -> f32 {
    look::button(d, r, on);
    let size = (h * 0.42).min(15.0 * PY);
    let n0 = d.out.len();
    d.text(&roster::ellipsis(d, label, size, room), x + 16.0 * PX, y + (h - size) / 2.0, size, if on { look::c(look::INK) } else { WHITE });
    if dim {
        d.out[n0..].iter_mut().for_each(|q| q.alpha = 70.0);
    }
    size
}

/// F67: a Settings dropdown row on another screen (the Tournament setup's rules): its label pill (yellow on the
/// cursor) and the value's dropdown pill ([`drop_pill`], ▲ blue while `open`), as a Settings dropdown row looks. The
/// pointer: the row picks it and presses ✕ (opening the list). Returns the row, for its list ([`drop_box`]).
pub(super) fn drop_row(d: &mut Draw, r @ [x, y, w, h]: [f32; 4], i: usize, on: bool, label: &str, value: &str, open: bool) -> [f32; 4] {
    let vh = (h - 10.0 * PY).min(26.0 * PY);
    let vw = if value.chars().count() > 12 { 200.0f32 } else { 130.0 }.min(w * 0.4);
    let vb = fit_value(d, r, [x + w - vw - 5.0 * PX, y + (h - vh) / 2.0, vw, vh], label, value, (h * 0.42).min(15.0 * PY));
    let size = row_pill(d, r, on, label, vb[0] - x - 30.0 * PX, false);
    drop_pill(d, vb, value, size, open, false);
    d.hit(r, pointer::Act::Row(i, pointer::OK));
    r
}

/// B1090a: a dropdown row's value pill `vb` widened leftwards to fit `value` whole at `size` ([`drop_pill`]'s words
/// beside its ▼), as far as row `r`'s `label` stays whole beside it ([`row_pill`]'s room); never narrower than it was.
fn fit_value(d: &Draw, [x, _, w, _]: [f32; 4], vb @ [_, y, vw, vh]: [f32; 4], label: &str, value: &str, size: f32) -> [f32; 4] {
    let need = d.width(value, size) + size * 0.7 + 36.0 * PX;
    let most = w - 35.0 * PX - d.width(label, size);
    if need <= vw || most <= vw {
        return vb;
    }
    let vw = need.min(most);
    [x + w - vw - 5.0 * PX, y, vw, vh]
}

/// A page's name as its header says it (B411: Advanced's under Graphics).
fn page_name(s: Screen) -> &'static str {
    if s == Screen::Advanced { "Graphics > Advanced" } else { TABS[tab(s)].0 }
}

/// An options page: the rows in the list as tiles (the chosen one the selected colour, a ring inset), each label on the
/// left and its value in a "< value >" pill on the right (a tap picks the row; picked, the pill filled and its halves
/// step it, B326), a volume as a bar beside it; the chosen one's name, description and choices in the side column.
pub(super) fn page_layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let opts = page(m.screen);
    let z = zoom(&m.grid).1;
    look::backdrop(d);
    // F110: Edit Touch Layout opened from the menus: the backdrop alone under the pad being edited
    if super::super::touch_pad::editing() && !super::super::touch_pad::in_match() {
        return;
    }
    let n0 = d.out.len();
    let (list, side) = chrome(d, m, opts.len(), page_name(m.screen), "Changes apply right away");
    // B1091: the rows where a finger left them (in rows from the top), else as the cursor puts them
    let up = rows_up(d, m, list, opts.len());
    if pinned(m.screen) && up <= 0.5 {
        pin_marks(d, list, opts.len(), up);
    }
    let more = if pinned(m.screen) { 1.0 } else { 0.0 };
    if rows_shown(list, opts.len(), more).0 < opts.len() as f32 + more {
        // the scroll bar beside the rows, as Controls'
        let (y, h) = room(list, opts.len());
        let x = list[0] + list[2] - (look::RIM + look::PAD + look::BAR) * PX;
        let on_view = (0..opts.len()).filter(|&i| row_at(m.screen, list, opts.len(), i, up).is_some()).count();
        let first = (0..opts.len()).find(|&i| row_at(m.screen, list, opts.len(), i, up).is_some()).unwrap_or(0);
        look::scroll_bar(d, [x, y, look::BAR * PX, h], look::c(look::BLUE), on_view, opts.len(), first, opts.len() - on_view);
    }
    let mut edit = None;
    let mut open = None;
    for (i, &o) in opts.iter().enumerate() {
        let Some(r @ [x, y, w, h]) = row_at(m.screen, list, opts.len(), i, up) else { continue };
        let on = i == m.sel;
        let vh = (h - 10.0 * PY).min(26.0 * PY);
        // (the Renderer's value carries the renderer running and Hardware/Software: room for "Auto (WebGPU, Hardware)")
        let vw = if o == Renderer || o == Rendering && rendering_running(m).is_some() { 200.0 } else { 130.0f32 }.min(w * 0.4);
        let vb = [x + w - vw - 5.0 * PX, y + (h - vh) / 2.0, vw, vh];
        let size = row_pill(d, r, on, label(o), vb[0] - x - 30.0 * PX, locked(o) || no_effect(&m.settings.graphics, o));
        if m.editing.is_none() {
            d.hit(r, pointer::Act::Row(i, pointer::OK));
        }
        let mut value = m.row_value(o);
        // M157: Auto beside the preset it's on for this device ("Auto (Phone)"; just Auto once tuned off every preset)
        if o == Preset && value == AUTO && m.settings.graphics.preset() != "Custom" {
            value = format!("{AUTO} ({})", m.settings.graphics.preset());
        }
        // the renderer actually running beside the setting (Auto's pick, or WebGL2 where the browser lacked WebGPU),
        // and whether a graphics card draws it or the CPU (software: much slower)
        if o == Renderer {
            let running = if crate::graphics::webgl2() { "WebGL2" } else { "WebGPU" };
            let kind = crate::graphics::SOFTWARE.get().map(|&s| if s { "Software" } else { "Hardware" });
            value = match (value == running, kind) {
                (true, None) => value,
                (true, Some(k)) => format!("{value} ({k})"),
                (false, None) => format!("{value} ({running})"),
                (false, Some(k)) => format!("{value} ({running}, {k})"),
            };
        }
        // B707: the mode actually drawing, where it isn't the setting's (not restarted yet, or no software renderer here)
        if o == Rendering && let Some(running) = rendering_running(m) {
            value = format!("{value} ({running})");
        }
        let editing = on && m.editing.is_some() && !locked(o);
        if matches!(o, Advanced | Rendering | AddVoices | SaveBugReport | ShareLog | Name | TouchEdit | LoadingHints) || o == BaseDisc && !listed(o) {
            // (a way in, not a value: no arrows; B707: Rendering's ✕ asks, ◀ ▶ do nothing)
            look::steps(d, vb, false, &value, size, locked(o), [false; 2]);
        } else if listed(o) {
            // B498: a dropdown's pill: its value and a ▼ (▲ blue while its list is open); B1090a: as wide as its value
            // needs where the row has room
            let shown = on && m.listing.is_some();
            let vb = fit_value(d, r, vb, label(o), &value, size);
            drop_pill(d, vb, &value, size, shown, false);
            if shown {
                open = Some((o, r));
            }
        } else if !editing {
            look::steps(d, vb, false, &value, size, value == "Off" || locked(o) || no_effect(&m.settings.graphics, o), [true; 2]);
        }
        if let Volume(k) = o {
            // B471: a white track in a dark outline, filled blue
            let sw = 110.0f32.min(w * 0.22);
            let bar = [vb[0] - sw - 12.0 * PX, y + h / 2.0 - 5.0 * PY, sw, 10.0 * PY];
            rounded(d, bar, 5.0, look::c(look::INK), 128.0);
            let t = 2.0;
            let inner = [bar[0] + t * PX, bar[1] + t * PY, sw - 2.0 * t * PX, bar[3] - 2.0 * t * PY];
            rounded(d, inner, 3.0, WHITE, 128.0);
            let fill = (inner[2] * m.settings.volumes.0[k] as f32 / 10.0).max(6.0 * PX);
            rounded(d, [inner[0], inner[1], fill, inner[3]], 3.0, look::c(look::BLUE), 128.0);
        }
        if editing {
            edit = Some((i, o, r, vb, value, size));
        }
    }
    if let Some(&o) = opts.get(m.sel) {
        let preset = matches!(o, Scale | Shadows | Msaa | Fps | Vsync | Original | Mesh | FewerShadows | Cull | Shading | CourtLife);
        let note = if no_effect(&m.settings.graphics, o) {
            "Changes nothing now: Shadows isn't Low. Set by Preset; changing it switches Preset to Custom."
        } else if preset {
            "Set by Preset. Changing it switches Preset to Custom."
        } else if o == MenuSize {
            if super::touch_page() { "Auto picks a size that reads well at this screen's size. The match HUD keeps its size." } else { "Auto is 100%, 80% on screens taller than 1440 px. The match HUD keeps its size." }
        } else {
            ""
        };
        // B324: the WebGL2 build says what it reaches here under the frame rate's and the renderer's rows
        #[cfg(target_arch = "wasm32")]
        let reach = matches!(o, Renderer | ShowFps).then(crate::web::webgl2_reach).flatten().map(|(fps, play, hz)| webgl2_reach(fps, play, hz));
        #[cfg(not(target_arch = "wasm32"))]
        let reach: Option<String> = None;
        let note = reach.as_deref().unwrap_or(note);
        // P137: a phone's frame limit above 60
        let note = if o == Fps { crate::graphics::battery_note(m.settings.graphics.fps).unwrap_or(note) } else { note };
        // M159: iOS shows under Updates what installed the app, for the player to screenshot (`update::install_info`)
        let info = if o == UpdateCheck { crate::update::install_info() } else { None };
        let note = info.as_deref().unwrap_or(note);
        // M165: how adding a disc went, in full (the row has room for a word or two)
        let added = if o == AddVoices { add_voices_note() } else { None };
        let note = added.as_deref().unwrap_or(note);
        // T35: where the bug report went, or why it didn't
        let report = if o == SaveBugReport { bug_report_note() } else { None };
        let note = report.as_deref().unwrap_or(note);
        // F146: where the log went, or why it didn't
        let log = if o == ShareLog { share_log_note() } else { None };
        let note = log.as_deref().unwrap_or(note);
        // the other discs' languages, where they aren't all here yet (not the browser: it can't add one)
        let more = !cfg!(target_arch = "wasm32") && o == VoiceLanguage && crate::voices::available().len() < crate::voices::LANGS.len();
        let note = if more { "More languages: add the European or Japanese disc under Gameplay → Add Disc." } else { note };
        // M180: why a Base Disc switch didn't happen
        let failed = match base_disc::switching() {
            base_disc::Switch::Failed(why) if o == BaseDisc => Some(format!("Couldn't switch: {why}")),
            _ => None,
        };
        let note = failed.as_deref().unwrap_or(note);
        // F55: why Name and Relay won't change here (Settings opened over a lobby or a select)
        let note = m.online_row_note(o).unwrap_or(note);
        let now = m.row_choice(o);
        side_panel(d, side, strip(list, opts.len()), label(o), about(o), "Choices", &choices(o), Some(&now), note);
    }
    // B326: only the picked row takes < >: its value pill filled (an arrow's gone at a slider's end), its value's
    // halves step it, the rest of the row keeps it, a tap off puts it back (as ○)
    if let (Some((o, r)), Some(j)) = (open, m.listing) {
        let bottom = (list[1] + list[3]).max(side[1] + side[3]);
        drop_list(d, o, r, j, &m.row_choice(o), [list[1], bottom]);
    } else if let Some((i, o, r @ [_, y, _, h], vb, value, size)) = edit {
        d.popup(Some(pointer::press(|k| k.back = true)));
        let [vx, vy, vw, vh] = vb;
        // B471: picked, the value pill blue with white words
        look::outlined_pill(d, vb, look::c(look::BLUE), 2.0);
        let ink = WHITE;
        d.label(&value, vx + vw / 2.0, vy + (vh - size) / 2.0, size, vw - 40.0 * PX, ink);
        let ends = match o {
            Volume(k) => (m.settings.volumes.0[k] > 0, m.settings.volumes.0[k] < 10),
            _ => (true, true),
        };
        if ends.0 {
            d.text("<", vx + 9.0 * PX, vy + (vh - size) / 2.0, size, ink);
        }
        if ends.1 {
            d.text(">", vx + vw - 9.0 * PX - d.width(">", size), vy + (vh - size) / 2.0, size, ink);
        }
        d.hit(r, pointer::Act::Row(i, pointer::OK));
        d.hit([vx, y, vw / 2.0, h], pointer::Act::Row(i, Press { left: true, ..default() }));
        d.hit([vx + vw / 2.0, y, vw / 2.0, h], pointer::Act::Row(i, Press { right: true, ..default() }));
    }
    z.apply(d, n0);
    switch_layout(d, m, hand_x);
}

/// B498: a dropdown row's value pill: white (blue with white words while open; `on`, the cursor on a pill of its
/// own: yellow), its value and a ▼ (▲ open).
pub(super) fn drop_pill(d: &mut Draw, b @ [x, y, w, h]: [f32; 4], value: &str, size: f32, open: bool, on: bool) {
    look::outlined_pill(d, b, look::c(if open { look::BLUE } else if on { look::YELLOW } else { look::PAPER }), 2.0);
    let ink = if open { WHITE } else { look::c(look::INK) };
    let (tw, th) = (size * 0.7, size * 0.45);
    super::roster::triangle(d, [x + w - 12.0 * PX - tw, y + (h - th) / 2.0, tw, th], !open, if open { WHITE } else if on { ink } else { look::c(look::MUTED) });
    let room = w - tw - 34.0 * PX;
    let value = roster::ellipsis(d, value, size, room);
    d.centred(&value, x + 10.0 * PX + room / 2.0, y + (h - size) / 2.0, size, ink);
}

/// B498: row `r`'s open dropdown of `o`'s choices (`now` the current one, a dot beside it; `j` highlighted, yellow),
/// right under the row (over it when there's more room there), within `span` (top, bottom); choices closer together
/// where they'd run past it. Each takes the pointer (hover highlights, a tap picks); a tap off it closes it.
fn drop_list(d: &mut Draw, o: Opt, r: [f32; 4], j: usize, now: &str, span: [f32; 2]) {
    let all = choices(o);
    // the Preset's Auto and Custom under a rule (not presets of their own)
    let rule = if o == Preset { Graphics::PRESETS.len() } else { all.len() };
    let bw = if o == Preset { 330.0 } else { 200.0 } * PX;
    let now: Vec<usize> = all.iter().position(|c| c == now).into_iter().collect();
    drop_box(d, &all, r, j, &now, span, bw, &[rule], |c| hint(o, c));
}

/// [`drop_list`]'s list of any choices `all` under (or over) `[x, y, w, h]`, at most `bw` wide, the choices `now` dotted,
/// a rule before each choice in `rules`, each with its `hint` (also Mods → Browse's dropdowns).
#[allow(clippy::too_many_arguments)]
pub(super) fn drop_box(d: &mut Draw, all: &[String], [x, y, w, h]: [f32; 4], j: usize, now: &[usize], [top, bottom]: [f32; 2], bw: f32, rules: &[usize], hint: impl Fn(&str) -> &'static str) {
    d.popup(Some(pointer::press(|k| k.back = true)));
    let n = all.len() as f32;
    let seps = rules.iter().filter(|&&r| r > 0 && r < all.len()).count() as f32;
    let (pad, sep) = (5.0 * PY, 8.0 * PY);
    let sep_all = sep * seps;
    let (below, above) = (bottom - (y + h + 2.0 * PY) - 6.0 * PY, y - 2.0 * PY - top - 6.0 * PY);
    let room = below.max(above);
    let ip = ((room - 2.0 * pad - sep_all) / n).clamp(DROP_MIN * PY, 28.0 * PY);
    // too many to show at `DROP_MIN` apart (a big Menu Size): a page of them at a time, the one holding `j`. Pages
    // rather than a window that follows `j`, so hovering a row (which moves `j`) never scrolls the list under it.
    // ponytail: no wheel; ↑ ↓ (or hovering the last row and ↓) turn the page.
    let shown = (((room - 2.0 * pad - sep_all) / ip).floor() as usize).clamp(1, all.len());
    let first = j / shown * shown;
    let on_view = first..(first + shown).min(all.len());
    let seps = rules.iter().filter(|&&r| r > on_view.start && r < on_view.end).count() as f32;
    let bh = ip * on_view.len() as f32 + 2.0 * pad + sep * seps;
    let by = if below >= bh || below >= above { y + h + 2.0 * PY } else { y - 2.0 * PY - bh };
    let bw = bw.min(w - 8.0 * PX);
    let bx = x + w - bw - 2.0 * PX;
    // a hard dark shadow, the dark outline, the white body
    rounded(d, [bx + 4.0 * PX, by + 5.0 * PY, bw, bh], 14.0, look::c(look::INK), 128.0);
    roster::ringed(d, [bx, by, bw, bh], 14.0, 3.0, look::c(look::INK), WHITE);
    let size = (ip * 0.55).min(15.0 * PY);
    let hs = size * 0.78;
    let lane = if on_view.len() < all.len() {
        // a scroll bar's thumb at the page's place in the list
        let (ty, th) = (by + pad, bh - 2.0 * pad);
        let (t0, t1) = (on_view.start as f32 / n, on_view.end as f32 / n);
        rounded(d, [bx + bw - 12.0 * PX, ty, 5.0 * PX, th], 2.5, look::c(look::RULE), 128.0);
        rounded(d, [bx + bw - 12.0 * PX, ty + th * t0, 5.0 * PX, th * (t1 - t0)], 2.5, look::c(look::BLUE), 128.0);
        10.0 * PX
    } else {
        0.0
    };
    let bw = bw - lane;
    let mut iy = by + pad;
    for (k, c) in all.iter().enumerate().filter(|(k, _)| on_view.contains(k)) {
        if k > on_view.start && rules.contains(&k) {
            d.q(Tex::Solid, [0.0; 4], [bx + 12.0 * PX, iy + sep / 2.0 - 1.0 * PY, bw - 24.0 * PX, 2.0 * PY], look::c(look::RULE), 128.0);
            iy += sep;
        }
        let b = [bx + 6.0 * PX, iy, bw - 12.0 * PX, ip];
        if k == j {
            rounded(d, b, 9.0, look::c(look::YELLOW), 128.0);
        }
        d.hit(b, pointer::Act::Row(k, pointer::OK));
        let ty = iy + (ip - size) / 2.0;
        let tx = b[0] + 10.0 * PX;
        let end = b[0] + b[2] - 22.0 * PX;
        let name = roster::ellipsis(d, c, size, end - tx);
        d.text(&name, tx, ty, size, look::c(look::INK));
        let hint = hint(c);
        let hx = tx + d.width(&name, size) + 8.0 * PX;
        if !hint.is_empty() && hx < end - 20.0 * PX {
            let hint = roster::ellipsis(d, hint, hs, end - hx);
            d.text(&hint, hx, ty + (size - hs) * 0.75, hs, look::c(look::MUTED));
        }
        if now.contains(&k) {
            rounded(d, [end + 6.0 * PX, iy + (ip - 7.0 * PY) / 2.0, 7.0 * PX, 7.0 * PY], 3.5, look::c(look::BLUE), 128.0);
        }
        iy += ip;
    }
}

/// The least pitch (mockup px) a dropdown's choices close up to before it shows them a page at a time (`drop_box`).
const DROP_MIN: f32 = 24.0;

/// The Renderer switch's popup's pills (640×448): their tops, 40 px apart as the mods' Reload / Later popup's.
const SWITCH_TOP: f32 = 226.0;

/// B327: the Renderer switch's confirm popup: the renderer picked, Switch and Cancel.
fn switch_layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let Some((r, c)) = m.switch else { return };
    if r & (MODE_SWITCH | BASE_SWITCH) == BASE_SWITCH {
        // M180: Base Disc's
        let name = hst_data::discs::Edition::ALL.get((r & !BASE_SWITCH) as usize).map_or("", |&e| base_name(e));
        let short = name.split(" (").next().unwrap_or(name);
        confirm(d, &format!("Run from the {short} disc?"), "The game restarts on it.", "Switch", c, hand_x);
        return;
    }
    if r & MODE_SWITCH != 0 {
        // B707: Rendering's
        let line = if cfg!(target_arch = "wasm32") {
            "The page reloads to change it."
        } else if crate::render_mode::can_restart() {
            "The game restarts to change it."
        } else {
            "It changes the next time you open the game."
        };
        confirm(d, &format!("Switch to {}?", crate::render_mode::MODES[r as usize & 1].1), line, "Switch", c, hand_x);
        return;
    }
    confirm(d, &format!("Switch to {}?", RENDERERS[r as usize].1), "The page reloads to change it.", "Switch", c, hand_x);
}

/// A confirm popup over the dimmed page, as the mods' Reload / Later one (`mods_screen::ask_layout`): `title`, `line`
/// under it, then `yes` and Cancel (`c` chosen).
fn confirm(d: &mut Draw, title: &str, line: &str, yes: &str, c: usize, hand_x: f32) {
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    // the page's own hand goes; the popup has its own
    if let Some(i) = d.out.iter().rposition(|q| q.tex == Tex::Cursor) {
        d.out.remove(i);
    }
    // a tap off the popup is Cancel
    d.popup(Some(pointer::Act::Row(1, pointer::OK)));
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 80.0);
    d.anchor = super::Anchor::Centre;
    let top = SWITCH_TOP - 70.0;
    d.box3([160.0, top, 320.0, 70.0 + 72.0 + 16.0], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    d.outlined(|d| d.label(title, 320.0, SWITCH_TOP - 56.0, 22.0, 224.0, WHITE));
    d.outlined(|d| d.label(line, 320.0, SWITCH_TOP - 32.0, 18.0, 288.0, WHITE));
    for (k, word) in [yes, "Cancel"].into_iter().enumerate() {
        let y = SWITCH_TOP + 40.0 * k as f32;
        let on = k == c;
        d.pill_at([176.0, y, 288.0, 32.0], [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        d.hit([176.0, y, 288.0, 32.0], pointer::Act::Row(k, pointer::OK));
        d.label(word, 320.0, y + 6.0, 20.0, 160.0, if on { WHITE } else { UNCHOSEN.map(|c| c * 1.4) });
    }
    // no `said` line: Settings has no description bar, its ticker would run over the list's footnote
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [116.0 + hand_x, SWITCH_TOP + 40.0 * c as f32, 64.0, 32.0], WHITE, 128.0);
}

/// B324: what the WebGL2 build reaches here, in words: `fps`, the best second's frame rate (`play`: in a match,
/// else in the menus), against the display's `refresh` rate (Hz, when the page could measure it). Short of the
/// display's rate by more than 10 % (a second's count wobbles by a frame, and the odd hitch), it's capped: say so and
/// where the full rate is to be had.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn webgl2_reach(fps: f64, play: bool, refresh: Option<f64>) -> String {
    let (fps, place) = (fps.round(), if play { "in a match" } else { "in the menus" });
    match refresh.map(f64::round) {
        Some(hz) if fps < hz * 0.9 => format!(
            "WebGL2 reaches up to {fps} fps {place} on this device, below the display's {hz} Hz. WebGPU (where the browser has it) or the desktop app (download the desktop build) gets the full refresh rate."
        ),
        Some(hz) => format!("WebGL2 reaches the display's full {hz} Hz {place} on this device."),
        None => format!("WebGL2 reaches up to {fps} fps {place} on this device."),
    }
}

/// B291: the Controller column's button pills' dark fill.
const PAD_WELL: u32 = 0x4a4560;

/// B609: the Controls table's column headings.
pub(super) const CONTROLS_HEAD: [&str; 3] = ["Action", "Controller", "Keyboard & mouse"];

/// B609: a Controls row's least pitch (mockup px): roomier than a Settings row's, so the button icons read on a phone.
const TABLE_PITCH: f32 = 52.0;

/// B609: the Controls table on the view `g`: its panel (the list's and side panel's room as one: the page's whole
/// width, a portrait view's whole height), the rows' area under its strip (the scroll bar's lane right of it, kept
/// even when every row fits), the pitch and how many rows show whole.
pub(super) struct Table {
    pub panel: [f32; 4],
    pub rows: [f32; 4],
    pub bar: [f32; 4],
    pub pitch: f32,
    pub shown: usize,
}

pub(super) fn table(g: &Grid) -> Table {
    let (list, side) = boxes(g, 1);
    let panel = [list[0], list[1], side[0] + side[2] - list[0], side[1] + side[3] - list[1]];
    let inset = look::RIM + look::PAD;
    let top = panel[1] + (look::RIM + look::STRIP + 2.5 + HEADS + look::PAD) * PY;
    let h = panel[1] + panel[3] - (inset + FOOT) * PY - top;
    let (x, w) = (panel[0] + inset * PX, panel[2] - 2.0 * inset * PX);
    let lane = (look::BAR + look::PAD) * PX;
    // (the rows that fit whole, spread to fill the room)
    let shown = ((h / (TABLE_PITCH * PY) + 0.15) as usize).max(1);
    let pitch = (h / shown as f32).min(1.25 * TABLE_PITCH * PY);
    Table { panel, rows: [x, top, w - lane, h], bar: [x + w - look::BAR * PX, top, look::BAR * PX, h], pitch, shown }
}

impl Table {
    /// Place `j` on view's row box.
    pub(super) fn row(&self, j: usize) -> [f32; 4] {
        let [x, y, w, _] = self.rows;
        [x, y + self.pitch * j as f32, w, self.pitch - look::ROW_GAP * PY]
    }

    /// Row box `r`'s label room and its Controller and Keyboard & mouse cells.
    pub(super) fn cells(&self, [x, y, w, h]: [f32; 4]) -> (f32, [[f32; 4]; 2]) {
        let label = (w * 0.3).min(240.0 * PX);
        let gap = 8.0 * PX;
        let cw = (w - label - 3.0 * gap) / 2.0;
        let ch = h - 8.0 * PY;
        let cell = |k: f32| [x + label + gap + (cw + gap) * k, y + 4.0 * PY, cw, ch];
        (label, [cell(0.0), cell(1.0)])
    }
}

/// The Controls table's column headings' row, under the strip (view units).
const HEADS: f32 = 22.0;

/// B609: the Reset pill at the right of the Controls panel's strip.
pub(super) fn reset_button(g: &Grid) -> [f32; 4] {
    const W: f32 = 96.0;
    let [x, y, w, _] = table(g).panel;
    let right = x + w - (look::RIM + look::PAD) * PX;
    [right - W * PX, y + (look::RIM + (look::STRIP - look::PILL) / 2.0) * PY, W * PX, look::PILL * PY]
}

/// M164: the Swap pill left of Reset on the Controls panel's strip.
pub(super) fn swap_button(g: &Grid) -> [f32; 4] {
    const W: f32 = 168.0;
    let [x, y, _, h] = reset_button(g);
    [x - (W + 8.0) * PX, y, W * PX, h]
}

/// M164: the Swap pill (chosen at `sel` one past Reset): "Swap", the bottom and right face buttons as they work now
/// (✕ ○, or ○ ✕ once swapped) and On / Off; ✕ or a tap flips it.
fn swap_pill(d: &mut Draw, m: &Menu, bind: &controls::Bindings, size: f32) {
    let n = controls::action_names().count();
    let b @ [x, y, w, h] = swap_button(&m.grid);
    let on = m.sel == n + 1;
    look::button(d, b, on);
    let ink = if on { look::c(look::INK) } else { WHITE };
    let style = legend::pad_style_shown();
    let icons: Vec<u8> = [bevy::prelude::GamepadButton::South, bevy::prelude::GamepadButton::East].into_iter().filter_map(legend::button_glyph).collect();
    let gh = h - 6.0 * PY;
    let gap = 4.0 * PX;
    let (head, tail) = ("Swap", if bind.swapped() { "On" } else { "Off" });
    let gws: Vec<f32> = icons.iter().map(|&i| gh * legend::glyph_aspect(style, i)).collect();
    let total = d.width(head, size) + d.width(tail, size) + gws.iter().map(|g| g + gap).sum::<f32>() + 2.0 * gap;
    let k = ((w - 16.0 * PX) / total).min(1.0);
    let mut cx = x + (w - total * k) / 2.0;
    let ty = y + (h - size * k) / 2.0;
    d.text(head, cx, ty, size * k, ink);
    cx += (d.width(head, size) + 2.0 * gap) * k;
    for (&i, gw) in icons.iter().zip(gws) {
        d.q(Tex::Glyph(style, i), [0.0; 4], [cx, y + (h - gh * k) / 2.0, gw * k, gh * k], WHITE, 128.0);
        cx += (gw + gap) * k;
    }
    d.text(tail, cx + gap * k, ty, size * k, ink);
    d.hit(b, pointer::Act::Row(controls_cell(n + 1, false), pointer::OK));
}

/// B609: the Controls table's first action on view: where it was, moved just enough to show the chosen row.
pub(super) fn controls_top(m: &Menu) -> usize {
    let n = controls::action_names().count();
    let shown = table(&m.grid).shown.min(n);
    let top = m.rows_top.min(n - shown);
    if m.sel < n { top.min(m.sel).max((m.sel + 1).saturating_sub(shown)) } else { top }
}

/// B1113: how far (rows) the Controls table's `n` rows stand scrolled up: where a finger's drag left them
/// (`pointer::pull`), moved only to keep the chosen row in view; else as the cursor puts them ([`controls_top`]).
fn controls_up(d: &Draw, m: &Menu, t: &Table, n: usize) -> f32 {
    let normal = controls_top(m) as f32;
    let shown = t.shown.min(n);
    if shown >= n {
        return normal;
    }
    // (Reset and Swap: no row of the table to show)
    let sel = if m.sel < n { (m.sel, m.sel as f32, m.sel as f32 + 1.0) } else { (m.sel, f32::INFINITY, f32::NEG_INFINITY) };
    let l = pointer::pull::List { band: [t.rows[0], t.rows[1], t.rows[2], t.pitch * shown as f32], anchor: d.anchor, per: 1.0 / t.pitch, end: (n - shown) as f32, room: shown as f32, sel };
    // (on a portrait view the page is drawn zoomed)
    let z = zoom(&m.grid).1;
    pointer::pull::zoomed(z.c, z.z, || pointer::pull::shift(Some(m.screen), &l, normal))
}

/// B1113: the Controls table's row for action `i` of `n`, the rows scrolled up `up` rows; `None` unless all of it shows.
fn controls_row(t: &Table, n: usize, i: usize, up: f32) -> Option<[f32; 4]> {
    let at = i as f32 - up;
    let [x, y, w, _] = t.rows;
    (at >= -1e-3 && at + 1.0 <= t.shown.min(n) as f32 + 1e-3).then_some([x, y + t.pitch * at, w, t.pitch - look::ROW_GAP * PY])
}

/// B609: the pointer's row index of the Controls table's cell: action `a`'s Controller (`keys` false) or Keyboard &
/// mouse cell; past every action, the Reset button.
pub(super) fn controls_cell(a: usize, keys: bool) -> usize {
    let n = controls::action_names().count();
    // M164: the Swap pill one past Reset
    if a < n { 2 * a + usize::from(keys) } else if a == n + 1 { 2 * n + 1 } else { 2 * n }
}

impl Menu {
    /// B609: the pointer on the Controls table's cell `i` ([`controls_cell`]): its row and column chosen; the
    /// cell that was chosen.
    pub(super) fn controls_choose(&mut self, i: usize) -> usize {
        let was = controls_cell(self.sel, self.keys_tab);
        let n = controls::action_names().count();
        self.sel = if i == controls_cell(n + 1, false) { n + 1 } else { i / 2 };
        if i < controls_cell(usize::MAX, false) {
            self.keys_tab = i % 2 == 1;
        }
        self.rows_top = controls_top(self);
        was
    }
}

/// The Controls page (B609: one table): the Settings bar, then a panel
/// with its name and the Reset button on its strip, the column headings under it (Action, Controller, Keyboard & mouse) over a row per action: its name, its
/// pad buttons as the pad's own button icons (the stick that always does it beside them) and its keys as key caps,
/// each cell rebindable (✕ on the chosen one: the next button or key pressed replaces the cell's). The rows scroll
/// with the cursor (pad, wheel, a finger's drag) when they don't all fit, a scroll bar beside them; the footnote
/// says what the chosen cell does.
pub(super) fn controls_layout(d: &mut Draw, m: &Menu, bind: &controls::Bindings, hand_x: f32) {
    // the emotes by what they play (`emote::MOTIONS`), the rest by their controls.txt name
    let names: Vec<String> = controls::action_names()
        .map(|n| match n {
            "emote_up" => "Emote: Game Won".into(),
            "emote_down" => "Emote: Game Lost".into(),
            "emote_left" => "Emote: Point Won".into(),
            "emote_right" => "Emote: Point Lost".into(),
            // B983: □ replays the last point after it (instant replays), and deletes / swaps on the menus
            "replay" => "Replay last point / menu delete".into(),
            _ => n[..1].to_uppercase() + &n[1..],
        })
        .collect();
    let n = names.len();
    let z = zoom(&m.grid).1;
    look::backdrop(d);
    let n0 = d.out.len();
    let t = table(&m.grid);
    settings_bar(d, m, t.panel[0] + t.panel[2], 0.0);
    let [sx, sy, _, sh] = look::panel(d, t.panel, look::STRIP, band(m.screen));
    // the page's name on the strip as the other pages', the Reset button at its right
    let ts = 20.0 * PY;
    look::bold(d, "Controls", [sx + look::PAD * PX, sy + (sh - ts) / 2.0], ts, WHITE);
    let reset = reset_button(&m.grid);
    // the pill with △'s pad / key art (Reset from any row), as the mods page's buttons
    look::button(d, reset, m.sel == n);
    let gw = look::glyph(d, 3, [reset[0] + 7.0 * PX, reset[1] + 5.0 * PY], reset[3] - 10.0 * PY);
    let rs = 16.0 * PY;
    d.label("Reset", reset[0] + (reset[2] + gw) / 2.0 + 3.0 * PX, reset[1] + (reset[3] - rs) / 2.0, rs, reset[2] - gw - 20.0 * PX, if m.sel == n { look::c(look::INK) } else { WHITE });
    d.hit(reset, pointer::Act::Row(controls_cell(n, false), pointer::OK));
    swap_pill(d, m, bind, rs);
    // the column headings under the strip, over the label and each cell
    let (label, cells) = t.cells(t.row(0));
    let hs = 13.0 * PY;
    let hy = sy + sh + (2.5 + 7.0) * PY;
    let muted = look::c(look::MUTED);
    let fit = |d: &Draw, s: &str, room: f32| hs.min(hs * room / d.width(s, hs).max(1.0));
    let s0 = fit(d, CONTROLS_HEAD[0], label - 20.0 * PX);
    d.text(CONTROLS_HEAD[0], t.rows[0] + 16.0 * PX, hy + (hs - s0) / 2.0, s0, muted);
    for (c, head) in cells.iter().zip(&CONTROLS_HEAD[1..]) {
        let s = fit(d, head, c[2] - 8.0 * PX);
        let x = c[0] + (c[2] - d.width(head, s)) / 2.0;
        d.text(head, x, hy + (hs - s) / 2.0, s, muted);
    }
    let waiting = m.rebinding.is_some();
    let style = legend::pad_style_shown();
    let shown = t.shown.min(n);
    // B1113: the rows where a finger's drag left them (pixel for pixel), else as the cursor puts them
    let up = controls_up(d, m, &t, n);
    let top = up.ceil() as usize;
    for (i, name) in names.iter().enumerate() {
        let Some(r @ [x, y, _, h]) = controls_row(&t, n, i, up) else { continue };
        let on = i == m.sel;
        look::button(d, r, on);
        let (label, cells) = t.cells(r);
        let size = (h * 0.4).min(16.0 * PY);
        let ink = if on { look::c(look::INK) } else { WHITE };
        d.text(&roster::ellipsis(d, name, size, label - 20.0 * PX), x + 16.0 * PX, y + (h - size) / 2.0, size, ink);
        for (k, b) in cells.into_iter().enumerate() {
            let keys = k == 1;
            let chosen = on && m.keys_tab == keys;
            let wait = chosen && waiting;
            if chosen {
                look::halo(d, b);
            }
            // B471: a white pill in a dark outline, the one waiting for a key or button blue (B291: the Controller
            // column's dark, so the pad art's white arms and arrows show)
            let fill = if wait { look::c(look::BLUE) } else if keys { WHITE } else { look::c(PAD_WELL) };
            look::outlined_pill(d, b, fill, if chosen { 3.0 } else { 2.0 });
            if wait {
                let say = if keys { "Press a key..." } else { "Press a button..." };
                d.label(say, b[0] + b[2] / 2.0, b[1] + (b[3] - size * 0.9) / 2.0, size * 0.9, b[2] - 16.0 * PX, WHITE);
            } else if keys {
                key_caps(d, b, &bind.keys_of(i).into_iter().map(key_name).collect::<Vec<_>>(), size * 0.9);
            } else {
                let mut icons: Vec<u8> = bind.pads_of(i).into_iter().filter_map(legend::button_glyph).collect();
                icons.extend(controls::fixed_stick(i).map(|(right, dir)| legend::stick_glyph(right, dir)));
                button_icons(d, b, style, &icons, size);
            }
            d.hit(b, pointer::Act::Row(controls_cell(i, keys), pointer::OK));
        }
        // the label: the row in the column already chosen
        d.hit([x, y, label, h], pointer::Act::Row(controls_cell(i, m.keys_tab), pointer::OK));
    }
    if n > shown {
        let on_view = (0..n).filter(|&i| controls_row(&t, n, i, up).is_some()).count();
        look::scroll_bar(d, t.bar, look::c(look::BLUE), on_view, n, top.min(n - on_view), n - on_view);
    }
    let foot = if m.sel == n + 1 {
        "Swaps every controller's Cross and Circle (A and B): OK / Back in the menus, Topspin / Slice in a match. Saved to controls.txt."
    } else if m.sel >= n {
        "Reset: puts every key and button back as it was first."
    } else if waiting && m.keys_tab {
        "Press the new key for it (Escape cancels). It replaces the action's keys; its controller buttons stay."
    } else if waiting {
        "Press the new button on any controller (Escape or a tap cancels). It replaces the action's buttons; its keys stay."
    } else if m.keys_tab {
        "The mouse points, clicks and scrolls in the menus; Enter, Esc, Q / E and Tab always work there."
    } else {
        match controls::fixed_stick(m.sel) {
            Some((false, _)) => "The left stick always moves as well; it can't be rebound.",
            Some((true, _)) => "The right stick, flicked fully that way, always plays it as well; it can't be rebound.",
            None => "Saved to controls.txt, shared by every player.",
        }
    };
    footnote(d, m, t.panel, foot);
    z.apply(d, n0);
    if let Some(c) = m.reset_ask {
        confirm(d, "Reset all controls?", "Every button and key goes back to its default.", "Reset", c, hand_x);
    }
}

/// B291: key caps `names` in a row, centred in the pill `b` (narrower where they'd run past it): each a light cap in a
/// dark outline with its name; a dash for none.
fn key_caps(d: &mut Draw, [x, y, w, h]: [f32; 4], names: &[String], size: f32) {
    if names.is_empty() {
        d.label("-", x + w / 2.0, y + (h - size) / 2.0, size, w, look::c(look::MUTED));
        return;
    }
    let ch = h - 8.0 * PY;
    let gap = 6.0 * PX;
    let ws: Vec<f32> = names.iter().map(|s| (d.width(s, size) + 18.0 * PX).max(34.0 * PX)).collect();
    let total = ws.iter().sum::<f32>() + gap * (ws.len() - 1) as f32;
    let k = ((w - 16.0 * PX) / total).min(1.0);
    let mut cx = x + (w - total * k) / 2.0;
    for (s, cw) in names.iter().zip(ws) {
        let c = [cx, y + (h - ch) / 2.0, cw * k, ch];
        look::outlined_pill(d, c, look::c(look::TILE), 2.0);
        look::pill_words(d, c, s, size * k.max(0.7), look::c(look::INK));
        cx += (cw + gap) * k;
    }
}

/// B291: the button icons `icons` (`Tex::Glyph` indices of `style`'s art) in a row, centred in the pill `b`
/// (smaller where they'd run past it); a dash for none.
fn button_icons(d: &mut Draw, [x, y, w, h]: [f32; 4], style: legend::Style, icons: &[u8], size: f32) {
    if icons.is_empty() {
        d.label("-", x + w / 2.0, y + (h - size) / 2.0, size, w, WHITE);
        return;
    }
    let gh = h - 2.0 * PY;
    let gap = 6.0 * PX;
    let ws: Vec<f32> = icons.iter().map(|&i| gh * legend::glyph_aspect(style, i)).collect();
    let total = ws.iter().sum::<f32>() + gap * (ws.len() - 1) as f32;
    let k = ((w - 16.0 * PX) / total).min(1.0);
    let mut cx = x + (w - total * k) / 2.0;
    for (&i, gw) in icons.iter().zip(ws) {
        d.q(Tex::Glyph(style, i), [0.0; 4], [cx, y + (h - gh * k) / 2.0, gw * k, gh * k], WHITE, 128.0);
        cx += (gw + gap) * k;
    }
}

/// B291: a key's name as its cap shows it: `KeyW` W, `Digit1` 1, `ArrowLeft` Left, `Numpad4` Num 4, `ShiftLeft`
/// L Shift (controls.txt keeps Bevy's names).
fn key_name(k: KeyCode) -> String {
    let n = format!("{k:?}");
    if let Some(r) = n.strip_prefix("Numpad") {
        return format!("Num {r}");
    }
    for (side, short) in [("Left", "L"), ("Right", "R")] {
        for (m, word) in [("Shift", "Shift"), ("Control", "Ctrl"), ("Alt", "Alt")] {
            if n == format!("{m}{side}") {
                return format!("{short} {word}");
            }
        }
    }
    ["Key", "Digit", "Arrow"].iter().find_map(|p| n.strip_prefix(p).filter(|r| !r.is_empty())).unwrap_or(&n).to_string()
}



#[cfg(test)]
mod tests {
    use super::super::{Dev, Graphics, Volumes};
    use super::*;

    #[test]
    fn webgl2_reach_words() {
        let capped = webgl2_reach(59.6, true, Some(120.2));
        assert!(capped.starts_with("WebGL2 reaches up to 60 fps in a match on this device, below the display's 120 Hz.") && capped.contains("desktop build"), "{capped}");
        assert_eq!(webgl2_reach(116.0, false, Some(120.0)), "WebGL2 reaches the display's full 120 Hz in the menus on this device.");
        assert_eq!(webgl2_reach(60.0, true, Some(60.0)), "WebGL2 reaches the display's full 60 Hz in a match on this device.");
        assert_eq!(webgl2_reach(60.0, true, None), "WebGL2 reaches up to 60 fps in a match on this device.");
    }

    fn press(f: impl FnOnce(&mut Press) -> &mut bool) -> Press {
        let mut p = Press::default();
        *f(&mut p) = true;
        p
    }

    /// Every tab: ✕ on the main menu's Settings opens the first, R1 walks them in order and wraps, L1 back; ↓ walks each
    /// page's rows and wraps (changing nothing); ◀ ▶ on a row not picked change nothing (B326); ✕ picks it, then ◀ ▶
    /// change it and save (◀ undoing ▶ on a cycle), ↓ and L1 / R1 stay on it, ✕ keeps it, ○ puts it back; each value it
    /// takes one of its side panel's choices; ○ lands on the main menu's Settings row.
    #[test]
    fn every_page() {
        let mut m = Menu::default();
        m.sel = m.main_at(super::super::home::Row::Settings);
        m.step(Dev::Keys, press(|k| &mut k.ok));
        for &(_, s) in tabs_shown() {
            assert_eq!((m.screen, m.sel), (s, 0));
            let n = if s == Screen::Controls { controls::action_names().count() + 1 } else { page(s).len() };
            for want in (1..n).chain([0]) {
                m.step(Dev::Keys, press(|k| &mut k.down));
                assert_eq!(m.sel, want);
            }
            assert_eq!(m.settings, Settings::default());
            each_row(&mut m, s);
            m.sel = 0;
            m.step(Dev::Keys, press(|k| &mut k.next));
        }
        assert_eq!(m.screen, TABS[0].1);
        m.step(Dev::Keys, press(|k| &mut k.prev));
        assert_eq!(m.screen, tabs_shown().last().unwrap().1);
        m.step(Dev::Keys, press(|k| &mut k.back));
        assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(super::super::home::Row::Settings)));
    }

    /// B609: the Controls table: ←→ choose a row's Controller or Keyboard & mouse cell, ✕ rebinds it; ↑ from the
    /// first row is the banner's Reset; the rows scroll with the cursor where they don't all fit (and stay put while
    /// it moves on view); a tap on a cell chooses that cell.
    #[test]
    fn controls_table() {
        let n = controls::action_names().count();
        let mut m = Menu { screen: Screen::Controls, ..Menu::default() };
        assert!(!m.keys_tab);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.right)), [Effect::Sound(0)]);
        assert!(m.keys_tab);
        assert!(m.step(Dev::Keys, press(|k| &mut k.right)).is_empty(), "already on it");
        m.step(Dev::Keys, press(|k| &mut k.left));
        assert!(!m.keys_tab);
        m.step(Dev::Keys, press(|k| &mut k.right));
        m.sel = 4;
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.rebinding, m.keys_tab, m.screen), (Some(4), true, Screen::Controls));
        m.rebinding = None;
        // Reset over the first row; M164: ← there the Swap pill beside it (✕ flips it), → back, ↓ the first row
        m.sel = 0;
        m.step(Dev::Keys, press(|k| &mut k.up));
        assert_eq!(m.sel, n);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.left)), [Effect::Sound(0)]);
        assert_eq!((m.sel, m.keys_tab), (n + 1, true));
        assert!(m.step(Dev::Keys, press(|k| &mut k.left)).is_empty());
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.ok)), [Effect::SwapCrossCircle, Effect::Sound(2)]);
        assert_eq!(m.rebinding, None);
        m.step(Dev::Keys, press(|k| &mut k.down));
        assert_eq!(m.sel, 0);
        m.step(Dev::Keys, press(|k| &mut k.up));
        m.step(Dev::Keys, press(|k| &mut k.left));
        m.step(Dev::Keys, press(|k| &mut k.right));
        assert_eq!(m.sel, n);
        assert!(m.step(Dev::Keys, press(|k| &mut k.right)).is_empty());
        assert!(m.step(Dev::Keys, press(|k| &mut k.ok)).contains(&Effect::AskResetControls));
        m.step(Dev::Keys, press(|k| &mut k.up));
        assert_eq!(m.sel, n - 1);
        // the last row on view at the foot, back up it stays till the cursor passes the top
        let t = table(&m.grid);
        assert!(t.shown < n, "{} rows on view", t.shown);
        assert_eq!(m.rows_top, n - t.shown);
        m.step(Dev::Keys, press(|k| &mut k.up));
        assert_eq!(m.rows_top, n - t.shown);
        for _ in 0..t.shown {
            m.step(Dev::Keys, press(|k| &mut k.up));
        }
        assert_eq!(m.rows_top, m.sel);
        // the wheel steps the cursor (and so the rows) too
        let top = m.rows_top;
        m.point(Dev::Keys, pointer::Act::Wheel(false), true);
        assert_eq!(m.rows_top, top - 1);
        // a tap on a row's Controller cell: that cell, waiting for a button
        let ([x, y, w, h], i) = cell_rect(&m, 0, false);
        tap_at(&mut m, x + w / 2.0, y + h / 2.0);
        assert_eq!((m.sel, m.keys_tab, m.rebinding), (i, false, Some(i)));
        m.rebinding = None;
        let ([x, y, w, h], i) = cell_rect(&m, 1, true);
        tap_at(&mut m, x + w / 2.0, y + h / 2.0);
        assert_eq!((m.sel, m.keys_tab, m.rebinding), (i, true, Some(i)));
        m.rebinding = None;
        let [x, y, w, h] = reset_button(&m.grid);
        assert!(tap_at(&mut m, x + w / 2.0, y + h / 2.0).contains(&Effect::AskResetControls));
        let [x, y, w, h] = swap_button(&m.grid);
        assert!(tap_at(&mut m, x + w / 2.0, y + h / 2.0).contains(&Effect::SwapCrossCircle));
        assert_eq!(m.sel, n + 1);
        assert_eq!(key_name(KeyCode::ArrowLeft), "Left");
        assert_eq!(key_name(KeyCode::Numpad4), "Num 4");
        assert_eq!(key_name(KeyCode::ShiftLeft), "L Shift");
        assert_eq!(key_name(KeyCode::KeyJ), "J");
    }

    /// A tap at the 640×448 point (x, y) on a 4:3 window.
    fn tap_at(m: &mut Menu, x: f32, y: f32) -> Vec<Effect> {
        let a = super::super::pointer::tests::act_at(m, x, y).unwrap_or_else(|| panic!("nothing at {x},{y}"));
        m.point(Dev::Keys, a, true)
    }

    /// The Controls table's row `j` on view's Controller (`keys` false) or Keyboard & mouse cell, and its action.
    fn cell_rect(m: &Menu, j: usize, keys: bool) -> ([f32; 4], usize) {
        let t = table(&m.grid);
        (t.cells(t.row(j)).1[usize::from(keys)], controls_top(m) + j)
    }

    #[test]
    fn a_tab_change_ticks() {
        let mut m = Menu { screen: TABS[0].1, ..Menu::default() };
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.next)), [Effect::Sound(0)]);
        assert_eq!(m.screen, TABS[1].1);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.prev)), [Effect::Sound(0)]);
        assert_eq!(m.screen, TABS[0].1);
        assert_eq!(m.point(Dev::Keys, pointer::Act::Tab(2), true), [Effect::Sound(0)]);
        assert_eq!((m.screen, m.sel), (TABS[2].1, 0));
    }

    /// [`every_page`]'s checks of each of page `s`'s rows; B411: Graphics' Advanced row opens its page (✕, its rows
    /// checked the same, its tab Graphics', ○ back on the Advanced row).
    fn each_row(m: &mut Menu, s: Screen) {
        for (i, &o) in page(s).iter().enumerate() {
            m.sel = i;
            if o == Advanced {
                assert!(m.settings.value(o) == ">" && choices(o).is_empty());
                m.step(Dev::Keys, press(|k| &mut k.ok));
                assert_eq!((m.screen, m.sel, m.editing, tab(m.screen)), (Screen::Advanced, 0, None, tab(Screen::Graphics)));
                each_row(m, Screen::Advanced);
                m.step(Dev::Keys, press(|k| &mut k.back));
                assert_eq!((m.screen, m.sel), (s, i));
                continue;
            }
            // (B707: Rendering asks first: `rendering_asks_first`; M165: Add Voices opens the picker: `add_voices_row`;
            // F55: Name and Relay are online.txt's: `online::settings`' tests)
            if matches!(o, Rendering | AddVoices | SaveBugReport | ShareLog | Name | Relay | LoadingHints) {
                continue;
            }
            // (added3: Voice Language with only the disc's voices has nothing to change to: `voice_language_row`)
            if fixed(o) {
                continue;
            }
            let was = m.settings;
            if listed(o) {
                list_row(m, o);
                continue;
            }
            for k in [Press { right: true, ..default() }, Press { left: true, ..default() }] {
                assert!(m.step(Dev::Keys, k).is_empty() && m.settings == was, "{o:?}");
            }
            // a two-way row flips on ✕ at once, unpicked
            if !matches!(o, Volume(_)) && choices(o).len() == 2 {
                let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
                assert!(fx.contains(&Effect::SaveSettings) && m.settings != was && m.editing.is_none(), "{o:?}");
                m.step(Dev::Keys, press(|k| &mut k.ok));
                assert_eq!(m.settings, was, "{o:?}");
                continue;
            }
            m.step(Dev::Keys, press(|k| &mut k.ok));
            assert_eq!(m.editing, Some(was), "{o:?}");
            let fx = m.step(Dev::Keys, press(|k| &mut k.right));
            if matches!(o, Volume(_)) {
                m.step(Dev::Keys, press(|k| &mut k.left));
                let fx = m.step(Dev::Keys, press(|k| &mut k.left));
                assert!(fx.contains(&Effect::SaveSettings) && m.settings != was, "{o:?}");
            } else {
                assert!(fx.contains(&Effect::SaveSettings) && m.settings != was, "{o:?}");
                m.step(Dev::Keys, press(|k| &mut k.left));
                assert_eq!(m.settings, was, "{o:?}");
                m.step(Dev::Keys, press(|k| &mut k.right));
            }
            // still on it: ↓ and R1 do nothing while it's picked
            m.step(Dev::Keys, press(|k| &mut k.down));
            m.step(Dev::Keys, press(|k| &mut k.next));
            assert_eq!((m.screen, m.sel), (s, i));
            let changed = m.settings;
            let fx = m.step(Dev::Keys, press(|k| &mut k.back));
            assert!(fx.contains(&Effect::SaveSettings) && m.settings == was && m.editing.is_none(), "{o:?}: ○ puts it back");
            m.step(Dev::Keys, press(|k| &mut k.ok));
            m.settings = changed;
            m.step(Dev::Keys, press(|k| &mut k.ok));
            assert!(m.settings == changed && m.editing.is_none(), "{o:?}: ✕ keeps it");
            for _ in 0..12 {
                assert!(choices(o).contains(&m.settings.value(o)), "{o:?} {}", m.settings.value(o));
                m.settings.step(o, -1);
            }
            m.settings = was;
        }
    }

    /// B498: [`each_row`]'s checks of a dropdown row `o` (row `m.sel`): ◀ ▶ do nothing unopened (B877); ✕ opens its list on the current choice, ↑ ↓ move it (wrapping) and change nothing, L1 / R1 and ◀ ▶ do
    /// nothing, ○ closes it unchanged; ✕ on a choice sets it and saves; every choice is reachable this way.
    fn list_row(m: &mut Menu, o: Opt) {
        let (was, at) = (m.settings, (m.screen, m.sel));
        for k in [press(|k| &mut k.right), press(|k| &mut k.left)] {
            assert!(m.step(Dev::Keys, k).is_empty() && m.settings == was && m.editing.is_none(), "{o:?}");
        }
        let all = choices(o);
        let cur = all.iter().position(|c| *c == m.settings.value(o)).unwrap();
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.listing, m.editing.is_some()), (Some(cur), true), "{o:?}");
        m.step(Dev::Keys, press(|k| &mut k.down));
        for k in [press(|k| &mut k.left), press(|k| &mut k.next), press(|k| &mut k.right)] {
            assert!(m.step(Dev::Keys, k).is_empty(), "{o:?}");
        }
        assert_eq!((m.listing, (m.screen, m.sel), m.settings), (Some((cur + 1) % all.len()), at, was), "{o:?}");
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.back)), [Effect::Sound(1)]);
        assert_eq!((m.listing, m.editing, m.settings), (None, None, was), "{o:?}: ○ closes it unchanged");
        for (j, c) in all.iter().enumerate() {
            // (Preset's Auto is this device's pick; Custom leaves it as it is)
            if o == Preset && (c == AUTO || c == "Custom") {
                continue;
            }
            m.step(Dev::Keys, press(|k| &mut k.ok));
            for _ in 0..(j + all.len() - m.listing.unwrap()) % all.len() {
                m.step(Dev::Keys, press(|k| &mut k.down));
            }
            m.step(Dev::Keys, press(|k| &mut k.ok));
            assert_eq!((m.settings.value(o), m.listing, m.editing), (c.clone(), None, None), "{o:?}");
        }
        m.settings = was;
    }

    /// B498: a dropdown's pick saves only a change; Preset's Custom changes nothing; the list draws inside the view
    /// at any aspect (Preset's under its row, Frame Limit's over it where there's more room there) and a hover or a
    /// tap on a choice highlights / picks it, a tap off it closes it.
    #[test]
    fn dropdowns() {
        // every row with more than two choices (user 2026-10-17); On/Off rows, sliders and Advanced aren't
        assert!(GRAPHICS.iter().chain(DISPLAY).chain(ADVANCED).chain(MODS).all(|&o| listed(o) == (choices(o).len() > 2 && !locked(o) && o != Advanced)));
        assert!(listed(Shadows) && listed(Msaa) && listed(ShowFps) && listed(Renderer) && !listed(Vsync) && !listed(Volume(0)));
        assert!(choices(Preset).iter().all(|c| !hint(Preset, c).is_empty()));
        let mut m = Menu { screen: Screen::Graphics, ..default() };
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.ok)), [Effect::Sound(2)], "the same: no save");
        m.step(Dev::Keys, press(|k| &mut k.ok));
        (0..2).for_each(|_| _ = m.step(Dev::Keys, press(|k| &mut k.up)));
        assert_eq!(m.listing, Some(choices(Preset).len() - 1));
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.ok)), [Effect::Sound(2)], "Custom: no save");
        assert_eq!(m.settings, Settings::default());
        let t = super::super::pointer::tests::text_with_mods(0);
        for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 0.4] {
            for sel in [0, 4] {
                let mut m = Menu { screen: Screen::Graphics, sel, grid: Grid::fit(a), ..default() };
                m.step(Dev::Keys, press(|k| &mut k.ok));
                let d = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0);
                assert_eq!(d.outside, Some(pointer::press(|k| k.back = true)));
                let n = choices(page(m.screen)[sel]).len();
                let hits: Vec<_> = d.hits.iter().filter(|h| matches!(h.act, pointer::Act::Row(..))).collect();
                assert_eq!(hits.len(), n, "{a} {sel}: only the choices take the pointer");
                let (list, side) = boxes(&m.grid, GRAPHICS.len());
                let r = page_row(m.screen, list, GRAPHICS.len(), sel, page_top(&m)).unwrap();
                for h in &hits {
                    let [_, y, _, hh] = h.rect;
                    assert!(y >= list[1] && y + hh <= (list[1] + list[3]).max(side[1] + side[3]) && hh >= 10.0, "{a} {sel}: {:?}", h.rect);
                    assert!(y >= r[1] + r[3] || y + hh <= r[1], "{a} {sel}: off its row");
                }
                if sel == 0 {
                    assert!(hits[0].rect[1] > r[1], "{a}: Preset's list under it");
                }
                // the second choice hovered, then tapped: picked
                let want = choices(page(m.screen)[sel])[1].clone();
                m.point(Dev::Keys, hits[1].act, false);
                assert_eq!(m.listing, Some(1));
                m.point(Dev::Keys, hits[1].act, true);
                assert_eq!((m.listing, m.settings.value(page(m.screen)[sel])), (None, want));
                m.step(Dev::Keys, press(|k| &mut k.ok));
                m.point(Dev::Keys, pointer::press(|k| k.back = true), true);
                assert!(m.listing.is_none() && m.editing.is_none());
            }
        }
        // a big Menu Size on a short view: Menu Size's 12 choices a page at a time, never squeezed; ↑ from the first
        // wraps to the last page
        let sel = page(Screen::Display).iter().position(|&o| o == MenuSize).unwrap();
        let mut m = Menu { screen: Screen::Display, sel, grid: Grid::fit_at(4.0, 1.5), ..default() };
        m.step(Dev::Keys, press(|k| &mut k.ok));
        let rows = |m: &Menu| {
            let d = super::super::drawn(m, &t, &controls::Bindings::default(), &[], 0, 0.0);
            d.hits.iter().filter_map(|h| match h.act { pointer::Act::Row(k, _) => Some((k, h.rect[3])), _ => None }).collect::<Vec<_>>()
        };
        let first = rows(&m);
        assert!(first.len() < choices(MenuSize).len() && first.iter().all(|&(_, h)| h >= DROP_MIN * PY * 0.9), "{first:?}");
        m.step(Dev::Keys, press(|k| &mut k.up));
        assert!(rows(&m).iter().any(|&(k, _)| k == choices(MenuSize).len() - 1));
    }

    /// B411: Display keeps only display rows; the speed-up switches and Mesh are on Advanced, under Graphics, whose
    /// tab stays lit there and whose L1 / R1 go to Graphics' neighbours.
    #[test]
    fn advanced_under_graphics() {
        assert!(!DISPLAY.iter().any(|o| matches!(o, FewerShadows | Cull | Mesh)));
        assert!(ADVANCED.iter().all(|o| !GRAPHICS.contains(o) && !DISPLAY.contains(o)) && GRAPHICS.last() == Some(&Advanced));
        for (k, want) in [(press(|k| &mut k.next), Screen::Sound), (press(|k| &mut k.prev), Screen::Display)] {
            let mut m = Menu { screen: Screen::Graphics, sel: GRAPHICS.len() - 1, ..default() };
            m.step(Dev::Keys, press(|k| &mut k.ok));
            assert_eq!(m.screen, Screen::Advanced);
            m.step(Dev::Keys, k);
            assert_eq!(m.screen, want);
        }
    }

    /// A page whose rows don't all fit at their pitch scrolls with the cursor: ↓ to the last row moves the rows up,
    /// ↑ brings them back (B840: the chosen row kept centred).
    #[test]
    fn short_pages_scroll() {
        let mut scrolled = false;
        for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 9.0 / 16.0, 0.4] {
            for s in tabs_shown().iter().map(|t| t.1).chain([Screen::Advanced]).filter(|&s| s != Screen::Controls) {
                let n = page(s).len();
                let mut m = Menu { screen: s, grid: Grid::fit(a), ..default() };
                for _ in 1..n {
                    m.step(Dev::Keys, press(|k| &mut k.down));
                }
                let top = m.rows_top;
                let list = boxes(&m.grid, n).0;
                assert!(page_row(s, list, n, n - 1, top).is_some(), "{a} {s:?}");
                if top > 0 {
                    scrolled = true;
                    assert!(page_row(s, list, n, top - 1, top).is_none());
                    m.step(Dev::Keys, press(|k| &mut k.up));
                    assert!(m.rows_top <= top && page_row(s, list, n, m.sel, m.rows_top).is_some(), "{a} {s:?}: ↑ moves back up");
                }
            }
        }
        assert!(scrolled, "some page scrolls somewhere");
    }

    /// B840: down a page that scrolls, the chosen row stays in the middle of the rows on view (as many above it as
    /// below, give or take one), held at the first and last rows; a hovered row doesn't move the list.
    #[test]
    fn scrolled_pages_keep_the_cursor_centred() {
        let mut centred = false;
        // (a big Menu Size: the pages scroll)
        for (a, k) in [4.0, 21.0 / 9.0, 16.0 / 9.0, 9.0 / 16.0, 0.4].into_iter().flat_map(|a| [(a, 1.0), (a, 1.5), (a, 2.0)]) {
            for s in tabs_shown().iter().map(|t| t.1).chain([Screen::Advanced]).filter(|&s| s != Screen::Controls) {
                let n = page(s).len();
                let mut m = Menu { screen: s, grid: Grid::fit_at(a, k), ..default() };
                let list = boxes(&m.grid, n).0;
                for _ in 1..n {
                    m.step(Dev::Keys, press(|k| &mut k.down));
                    let top = m.rows_top;

                    let on = |i: usize| page_row(s, list, n, i, top).is_some();
                    // the chosen row's middle against the rows' room's, in rows (a pinned row's divider is half a row)
                    let half = rows_shown(list, n, if pinned(s) { 1.0 } else { 0.0 }).0 / 2.0;
                    let off = place(s, m.sel) - scrolled(s, list, n, top) + 0.5 - half;
                    // (rows scroll one at a time, a pinned first row two: its label and divider go with it)
                    let tol = if pinned(s) { 1.0 } else { 0.5 } + 1e-3;
                    assert!(on(m.sel), "{a} {s:?} {}", m.sel);
                    if top > 0 && !on(n - 1) {
                        centred = true;
                        assert!(off.abs() <= tol, "{a} {k} {s:?} row {}: {off} rows off the middle", m.sel);
                        assert!(on(m.sel - 1) && on(m.sel + 1), "{a} {k} {s:?} row {}: rows above and below", m.sel);
                    }
                    if top == 0 && !on(n - 1) {
                        assert!(off <= tol, "{a} {k} {s:?}: held at the top only while the row's in the top half");
                    }
                    if top > 0 && on(n - 1) {
                        assert!(off >= -tol, "{a} {k} {s:?}: held at the foot only while the row's in the bottom half");
                    }
                }
                assert!(on_last(s, list, n, m.rows_top), "{a} {s:?}: the last row at the foot");
                // a hovered row (the cursor moved, no key) leaves the list where it is
                let top = m.rows_top;
                let up = (0..n).find(|&i| page_row(s, list, n, i, top).is_some()).unwrap();
                m.sel = up;
                assert_eq!(page_view(&m), top, "{a} {s:?}");
            }
        }
        assert!(centred, "some page centres somewhere");
    }

    fn on_last(s: Screen, list: [f32; 4], n: usize, top: usize) -> bool {
        page_row(s, list, n, n - 1, top).is_some()
    }

    /// B294: at any aspect every page's rows sit in its list over the footnote, the side panel has room, and the
    /// busiest page draws within the pause overlay's quad pool.
    #[test]
    fn pages_fit() {
        let t = super::super::pointer::tests::text_with_mods(0);
        for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 5.0 / 4.0, 9.0 / 16.0, 0.4] {
            let grid = Grid::fit(a);
            // B609: the Controls table's rows on view, under its strip and over its footnote, a phone's icons readable
            let tb = table(&grid);
            let last = tb.row(tb.shown - 1);
            assert!(tb.shown >= 3 && last[1] + last[3] <= tb.panel[1] + tb.panel[3] - 24.0 * PY && last[3] >= 40.0 * PY, "{a} {last:?} {:?}", tb.panel);
            assert!(tb.cells(last).1[1][0] + tb.cells(last).1[1][2] <= last[0] + last[2], "{a}");
            for s in tabs_shown().iter().map(|t| t.1).chain([Screen::Advanced]) {
                let n = if s == Screen::Controls { controls::action_names().count() + 1 } else { page(s).len() };
                let (list, side) = boxes(&grid, n);
                assert!(side[2] >= 150.0 && side[3] >= 150.0 && list[0] + list[2] <= side[0] + side[2], "{a}: {list:?} {side:?}");
                // the last row on view once the cursor's there (the rows scroll where they don't all fit)
                if s != Screen::Controls {
                    let top = page_top(&Menu { screen: s, sel: n - 1, grid, ..default() });
                    let r = page_row(s, list, n, n - 1, top).unwrap();
                    assert!(r[1] + r[3] <= list[1] + list[3] - 24.0 && r[3] >= 0.85 * PITCH * PY, "{a} {s:?} {r:?} {list:?}");
                }
                for sel in 0..n {
                    // B498: a dropdown row's list open too
                    let open = page(s).get(sel).is_some_and(|&o| listed(o));
                    for listing in [None, Some(0)].into_iter().take(1 + open as usize) {
                        let m = Menu { screen: s, sel, grid, listing, editing: listing.map(|_| Settings::default()), ..default() };
                        let q = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0).out.len();
                        assert!(q < super::super::pause::POOL_HERE, "{a} {s:?} {sel} {listing:?}: {q} quads");
                    }
                }
            }
        }
    }

    /// Menu Size: at 60% on a 16:9 view the 640×448 screen is 60% of its 100% size, centred, its own shape; a tap
    /// lands on the scaled rect, not where it was at 100%; Auto is 80% past a 1440-logical-px screen; it round-trips settings.txt.
    #[test]
    fn menu_size_scales_centred() {
        use super::super::super::widescreen::{menu_shares, place, vplace_in};
        let (s, v) = menu_shares(16.0 / 9.0, 0.6);
        let (left, width) = place(0.0, 640.0, s, super::super::Anchor::Centre);
        let (top, height) = vplace_in(0.0, 448.0, v, super::super::Anchor::Centre);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(close(width, 45.0) && close(left, 27.5) && close(height, 60.0) && close(top, 20.0), "{left} {width} {top} {height}");
        // same shape: 45% of 16 wide by 60% of 9 high is 4:3
        assert!(close(width * 16.0 / (height * 9.0), 4.0 / 3.0));
        let hits = [pointer::Hit { rect: [0.0, 0.0, 64.0, 44.8], anchor: default(), act: pointer::Act::Tab(0) }];
        let at = |x, y, k| pointer::hit_at(&hits, bevy::math::Vec2::new(x, y), 16.0 / 9.0, k, 0.0);
        assert_eq!(at(0.3, 0.22, 0.6), Some(pointer::Act::Tab(0)));
        assert_eq!(at(0.14, 0.02, 0.6), None);
        assert_eq!(at(0.14, 0.02, 1.0), Some(pointer::Act::Tab(0)));
        let mut set = Settings::default();
        assert_eq!((set.menu_scale(1080.0), set.menu_scale(2160.0), set.value(MenuSize).as_str()), (1.0, 0.8, "Auto"));
        set.step(MenuSize, 1);
        assert_eq!((set.menu_scale(2160.0), set.value(MenuSize).as_str()), (0.5, "50%"));
        set.step(MenuSize, -1);
        set.step(MenuSize, -1);
        assert_eq!(set.value(MenuSize), "150%");
        assert!(set.text().contains("menu_size = 150\n") && Settings::parse(&set.text()) == set);
    }

    /// B316: every row's choices are its own values — stepping one round through any row (the web build's Renderer
    /// too, which no native page shows) lands on each of its choices once and on nothing else. F55: Name and Relay are
    /// online.txt's, not settings (`online::settings`).
    #[test]
    fn choices_are_each_rows_own_values() {
        let all = [DISPLAY, &[Display, Renderer], GRAPHICS, ADVANCED, SOUND, MODS, GAMEPLAY].concat();
        for o in all.into_iter().filter(|o| !matches!(o, Volume(_) | Preset | Advanced | AddVoices | SaveBugReport | ShareLog | Name | Relay | TouchEdit | LoadingHints)) {
            let mut s = Settings::default();
            let want = choices(o);
            let seen: Vec<_> = (0..want.len()).map(|_| (s.value(o), s.step(o, 1)).0).collect();
            assert_eq!((s.value(o), seen.len()), (seen[0].clone(), want.len()), "{o:?}");
            assert!(want.iter().all(|c| seen.contains(c)), "{o:?}: {seen:?} vs {want:?}");
        }
        assert_eq!(choices(Renderer), ["Auto", "WebGPU", "WebGL2"]);
        let mut s = Settings::default();
        s.step(Renderer, -1);
        assert_eq!(s.value(Renderer), "WebGL2");
    }

    /// B235: the sliders clamp to 0..=10 and the volumes round-trip settings.txt.
    #[test]
    fn sound_sliders() {
        let mut m = Menu { screen: Screen::Sound, sel: 1, ..default() };
        assert_eq!(m.settings.volumes, Volumes([10, 5, 10, 10, 5]), "music and ambience default to half");
        m.settings.volumes = Volumes([10; 5]);
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(m.step(Dev::Keys, press(|k| &mut k.right)).is_empty(), "at its end: no sound, no save");
        assert_eq!(m.settings.volumes, Volumes([10, 10, 10, 10, 10]));
        (0..12).for_each(|_| _ = m.step(Dev::Keys, press(|k| &mut k.left)));
        assert_eq!(m.settings.volumes, Volumes([10, 0, 10, 10, 10]));
        m.step(Dev::Keys, press(|k| &mut k.ok));
        // M111: the ambience slider, under the voices'
        (0..3).for_each(|_| _ = m.step(Dev::Keys, press(|k| &mut k.down)));
        assert_eq!(page(m.screen)[m.sel], Volume(4));
        m.step(Dev::Keys, press(|k| &mut k.ok));
        (0..3).for_each(|_| _ = m.step(Dev::Keys, press(|k| &mut k.left)));
        assert_eq!(m.settings.volumes, Volumes([10, 0, 10, 10, 7]));
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!(Settings::parse(&m.settings.text()), m.settings);
    }

    /// B327: Renderer asks before it switches (the browser build's Display page; forced here, the desktop has no such
    /// row): its list picks a renderer, and only a different one opens the popup; ◀ ▶ on the row change nothing,
    /// Cancel / ○ / a tap off it change nothing, Switch saves; while it's up it takes the presses, the legend says so,
    /// and it draws within the pause overlay's pool at any aspect.
    #[test]
    fn controls_reset_asks_first() {
        let mut m = Menu { screen: Screen::Controls, sel: 2, ..default() };
        // △ from any row asks (the effect handler opens the popup unless the bindings are already the defaults)
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.card)), vec![Effect::AskResetControls, Effect::Sound(2)]);
        m.reset_ask = Some(0);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.down)), vec![Effect::Sound(0)]);
        assert_eq!((m.reset_ask, m.sel), (Some(1), 2));
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.ok)), vec![Effect::Sound(1)]);
        m.reset_ask = Some(1);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.back)), vec![Effect::Sound(1)]);
        assert_eq!((m.reset_ask, m.screen), (None, Screen::Controls));
        m.reset_ask = Some(0);
        assert_eq!(m.step(Dev::Keys, press(|k| &mut k.ok)), vec![Effect::Sound(2), Effect::ResetControls]);
        assert_eq!(m.reset_ask, None);
    }

    /// B737: Online & Mods' Netplay Delay: Auto (2 ticks) by default, steps through 1–4 and back, picks from its
    /// dropdown, saves and loads, and sets this machine's rollback input delay.
    #[test]
    fn net_delay_row() {
        use crate::play::netplay::{chosen_delay, MOST_DELAY};
        assert!(MODS.contains(&NetDelay) && listed(NetDelay));
        let mut s = Settings::default();
        assert_eq!((s.net_delay, s.value(NetDelay).as_str()), (0, "Auto (2 ticks)"));
        assert_eq!(choices(NetDelay), ["Auto (2 ticks)", "1 tick", "2 ticks", "3 ticks", "4 ticks"]);
        s.step(NetDelay, 1);
        assert_eq!((s.value(NetDelay).as_str(), chosen_delay()), ("1 tick", 1));
        s.pick(NetDelay, MOST_DELAY);
        assert_eq!((s.net_delay, chosen_delay()), (4, 4));
        assert_eq!(Settings::parse(&s.text()).net_delay, 4);
        s.step(NetDelay, 1);
        assert_eq!((s.net_delay, chosen_delay()), (0, 0));
        assert_eq!((Settings::parse("netplay_delay = 9\n").net_delay, Settings::parse("netplay_delay = 3\n").net_delay), (0, 3));
        crate::play::netplay::choose_delay(0);
    }

    /// An open dropdown on a row that's never picked (Base Disc: no `editing`) keeps ↓ ↓ in the list, off the rows.
    #[test]
    fn open_list_holds_rows() {
        let i = MODS.iter().position(|&o| o == AtOnce).unwrap();
        let mut m = Menu { screen: Screen::ModSettings, sel: i, listing: Some(0), ..default() };
        for _ in 0..2 {
            m.step(Dev::Keys, press(|k| &mut k.down));
        }
        assert_eq!((m.sel, m.listing), (i, Some(2)));
    }

    /// B707: Rendering is on every build's Graphics page; ✕ on it asks first (◀ ▶ do nothing, as on Renderer), Cancel leaves it, Switch saves it
    /// M165: Gameplay's Add Disc row, after Base Disc where it's shown (not in the browser): a way in, never picked or
    /// changed with ◀ ▶; ✕ starts the picker (none in tests: nothing picked, back to Choose disc) with a click.
    #[test]
    fn add_voices_row() {
        let i = page(Screen::Gameplay).iter().position(|&o| o == AddVoices).unwrap();
        assert!(i == 0 || page(Screen::Gameplay)[i - 1] == BaseDisc);
        assert!(choices(AddVoices).is_empty() && !listed(AddVoices) && !fixed(AddVoices));
        // (an empty folder: no packs, as without one)
        crate::voices::set_dir(std::env::temp_dir().join(format!("hst-no-voices-{}", std::process::id())));
        let mut m = Menu { screen: Screen::Gameplay, sel: i, ..default() };
        let was = m.settings;
        for k in [Press { right: true, ..default() }, Press { left: true, ..default() }] {
            assert!(m.step(Dev::Keys, k).is_empty() && m.settings == was);
        }
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(m.editing.is_none() && m.settings == was && fx.contains(&Effect::Sound(2)), "{fx:?}");
        let t = std::time::Instant::now();
        while crate::voices::adding_busy() && t.elapsed().as_secs() < 5 {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(crate::voices::adding(), crate::voices::Adding::Idle, "nothing picked");
        assert_eq!(m.settings.value(AddVoices), "Choose disc");
    }

    /// B962: the bug report statics are shared: their tests take turns.
    static BUG_REPORT_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
    /// B962: the data folder a test's Save Bug Report press writes to (the game's own isn't set in tests).
    pub(super) static BUG_REPORT_DATA: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

    /// T35: Gameplay's Save Bug Report row (not in the browser): a button, never picked or changed with ◀ ▶, just before
    /// Vibration; ✕ writes the report at once (none in tests: no data folder, so "Not saved" with the reason under it).
    #[test]
    fn save_bug_report_row() {
        let _turn = BUG_REPORT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        *BUG_REPORT.lock().unwrap() = None;
        let rows = [GAMEPLAY, GAMEPLAY_60, GAMEPLAY_BASE, GAMEPLAY_60_BASE];
        assert!(rows.iter().all(|r| r[r.len() - 2..] == [SaveBugReport, ShareLog]), "F146: Share Log right after it");
        assert!(choices(SaveBugReport).is_empty() && !listed(SaveBugReport) && !fixed(SaveBugReport));
        let i = page(Screen::Gameplay).iter().position(|&o| o == SaveBugReport).unwrap();
        let mut m = Menu { screen: Screen::Gameplay, sel: i, ..default() };
        let was = m.settings;
        assert_eq!(m.settings.value(SaveBugReport), "Save");
        for k in [Press { right: true, ..default() }, Press { left: true, ..default() }] {
            assert!(m.step(Dev::Keys, k).is_empty() && m.settings == was);
        }
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(m.editing.is_none() && m.settings == was && fx.contains(&Effect::Sound(2)), "{fx:?}");
        assert_eq!(m.settings.value(SaveBugReport), "Not saved");
        assert!(bug_report_note().is_some_and(|n| n.contains("no data folder")));
    }

    /// F146: Gameplay's Share Log row, right after Save Bug Report (neither in the browser): a button like it, never picked
    /// or changed with ◀ ▶; ✕ hands over the log files that are there, this launch's first, or says there's none.
    #[test]
    fn share_log_row() {
        let _turn = BUG_REPORT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        *SHARE_LOG.lock().unwrap() = None;
        assert!(choices(ShareLog).is_empty() && !listed(ShareLog) && !fixed(ShareLog));
        let data = std::env::temp_dir().join(format!("hst-f146-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        *BUG_REPORT_DATA.lock().unwrap() = Some(data.clone());
        let i = page(Screen::Gameplay).iter().position(|&o| o == ShareLog).unwrap();
        let mut m = Menu { screen: Screen::Gameplay, sel: i, ..default() };
        let was = m.settings;
        let phone = cfg!(any(target_os = "ios", target_os = "android"));
        assert_eq!(m.settings.value(ShareLog), if phone { "Share" } else { "Open folder" });
        assert!(share_log_note().is_none());
        for k in [Press { right: true, ..default() }, Press { left: true, ..default() }] {
            assert!(m.step(Dev::Keys, k).is_empty() && m.settings == was);
        }
        // no log yet: nothing to share, and the note says so
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(m.editing.is_none() && m.settings == was && fx.contains(&Effect::Sound(2)), "{fx:?}");
        assert_eq!(m.settings.value(ShareLog), "No log");
        assert!(share_log_note().is_some_and(|n| n.contains("no log")), "{:?}", share_log_note());
        // both logs: both go, as plain .txt files
        std::fs::write(data.join("hst-log.txt"), "now\n").unwrap();
        std::fs::write(data.join("hst-log-previous.txt"), "before\n").unwrap();
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!(m.settings.value(ShareLog), if phone { "Shared" } else { "Opened" });
        let note = share_log_note().unwrap();
        assert!(note.contains("hst-log.txt and hst-log-previous.txt"), "{note}");
        assert!(matches!(&*SHARE_LOG.lock().unwrap(), Some(Ok((d, f))) if *d == data && *f == [data.join("hst-log.txt"), data.join("hst-log-previous.txt")]));
        *BUG_REPORT_DATA.lock().unwrap() = None;
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// B962: two Save Bug Report presses in a row each write a report of their own, and the row shows the second.
    #[test]
    fn bug_reports_in_a_row() {
        let _turn = BUG_REPORT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let data = std::env::temp_dir().join(format!("hst-b962-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        std::fs::create_dir_all(&data).unwrap();
        let saved = || std::fs::read_dir(data.join(crate::bug_record::report::DIR)).map_or(0, |d| d.count());
        let before = BUG_REPORTS_SAVED.load(std::sync::atomic::Ordering::Relaxed);
        *BUG_REPORT_DATA.lock().unwrap() = Some(data.clone());
        let i = page(Screen::Gameplay).iter().position(|&o| o == SaveBugReport).unwrap();
        let mut m = Menu { screen: Screen::Gameplay, sel: i, ..default() };
        let mut notes = Vec::new();
        for n in 1..=2 {
            let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
            assert!(fx.contains(&Effect::Sound(2)), "press {n}: {fx:?}");
            assert_eq!(saved(), n, "press {n} wrote no report of its own");
            notes.push(bug_report_note().unwrap());
        }
        assert_ne!(notes[0], notes[1], "the second press showed nothing new");
        assert_eq!(BUG_REPORTS_SAVED.load(std::sync::atomic::Ordering::Relaxed), before + 2);
        assert!(bug_report_value().starts_with("Saved ("), "{}", bug_report_value());
        assert!(notes[1].contains("its folder opened with the first one") || cfg!(any(target_os = "ios", target_os = "android")), "{}", notes[1]);
        assert_eq!(BUG_REPORT_FOLDER.lock().unwrap().as_deref(), Some(std::fs::canonicalize(data.join(crate::bug_record::report::DIR)).unwrap().as_path()));
        *BUG_REPORT_DATA.lock().unwrap() = None;
        std::fs::remove_dir_all(&data).unwrap();
    }

    /// added3: the Sound page's Voice Language row: the disc's voices (English) until another release's are added, so ◀ ▶
    /// with nothing else there leave it be; its word is the language's name.
    #[test]
    fn voice_language_row() {
        assert!(SOUND.contains(&VoiceLanguage));
        let mut s = Settings::default();
        assert_eq!(s.value(VoiceLanguage), "English");
        if crate::voices::available() == [0] {
            assert_eq!(choices(VoiceLanguage), ["English"]);
            s.step(VoiceLanguage, 1);
            assert_eq!(s.voice_language, 0);
        }
        s.voice_language = 6;
        assert_eq!(s.value(VoiceLanguage), "Japanese");
    }

    /// M175: Gameplay → Rules shows every device (so the Gameplay tab does), first; with only the main disc's
    /// release here it is that one alone and ◀ ▶ leave it be (saved as the default).
    #[test]
    fn rules_row() {
        // (M180: after Base Disc, where another release's disc is here, and Add Disc)
        assert_eq!(page(Screen::Gameplay).iter().find(|&&o| !matches!(o, BaseDisc | AddVoices)), Some(&Rules));
        assert!(tabs_shown().iter().any(|t| t.1 == Screen::Gameplay));
        let own = crate::rules_choice::own();
        let mut s = Settings::default();
        assert_eq!(s.value(Rules), crate::rules_choice::name(own));
        if crate::rules_choice::available() == [own] {
            assert!(fixed(Rules) && !listed(Rules));
            assert_eq!(choices(Rules), [crate::rules_choice::name(own)]);
            s.step(Rules, 1);
            assert_eq!(s.rules, 0);
        }
    }

    /// M176: Gameplay → Match Speed shows only with a choice to make (50 Hz needs the European data and the sim's
    /// 50 Hz timing), after Rules; with 60 Hz alone it is hidden and a match starts with no `--match-hz`.
    #[test]
    fn match_speed_row() {
        let at = GAMEPLAY.iter().position(|&o| o == Rules).unwrap();
        assert_eq!(GAMEPLAY[at + 1], MatchSpeed);
        let mut s = Settings::default();
        assert_eq!(s.match_speed, 60);
        if crate::match_speed::available() == [60] {
            assert!(!page(Screen::Gameplay).contains(&MatchSpeed));
            assert!(fixed(MatchSpeed));
            s.step(MatchSpeed, 1);
            assert_eq!(s.match_speed, 60);
            assert_eq!(crate::match_speed::flags(crate::match_speed::chosen()), Vec::<String>::new());
        } else {
            let rows = page(Screen::Gameplay);
            assert_eq!(rows[rows.iter().position(|&o| o == Rules).unwrap() + 1], MatchSpeed);
            s.step(MatchSpeed, 1);
            assert_eq!((s.match_speed, s.value(MatchSpeed).as_str()), (50, "50 Hz (European original)"));
            s.step(MatchSpeed, 1);
            assert_eq!(s.match_speed, 60);
        }
    }

    /// M180: Base Disc's popup (the Japanese disc picked): drawn at any aspect ratio, ○ cancels, Switch closes it and
    /// hands the release to `disc::switch_base` (no settings change: the disc is the pack, not a setting; with no main
    /// disc registered here it does nothing). The row hides without two releases' discs.
    #[test]
    fn base_disc_asks_first() {
        if base_disc::bases().is_empty() {
            assert!(!page(Screen::Gameplay).contains(&BaseDisc));
        }
        assert_eq!(base_name(hst_data::discs::Edition::Japan), "Japanese (Minna no Tennis)");
        let jp = BASE_SWITCH | hst_data::discs::Edition::ALL.iter().position(|&e| e == hst_data::discs::Edition::Japan).unwrap() as u8;
        let mut m = Menu { screen: Screen::Gameplay, sel: 0, switch: Some((jp, 0)), ..default() };
        let fx = m.step(Dev::Keys, press(|k| &mut k.back));
        assert_eq!((m.switch, m.settings, fx), (None, Settings::default(), vec![Effect::Sound(1)]));
        m.switch = Some((jp, 0));
        let t = super::super::pointer::tests::text_with_mods(0);
        for a in [16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 21.0 / 9.0] {
            m.grid = Grid::fit(a);
            let out = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0).out;
            assert!(out.iter().any(|q| q.tex == Tex::Cursor));
        }
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.switch, m.settings, fx), (None, Settings::default(), vec![Effect::Sound(2)]));
    }

    /// (settings.txt's `rendering`, which a fresh parse reads back) for the next start.
    #[test]
    fn rendering_asks_first() {
        let row = rendering_row();
        assert_eq!(page(Screen::Graphics)[row], Rendering);
        let mut m = Menu { screen: Screen::Graphics, sel: row, ..default() };
        assert_eq!((m.settings.value(Rendering).as_str(), choices(Rendering).len()), ("Hardware", 2));
        assert!(!rendering_about().is_empty());
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.switch, fx), (Some((MODE_SWITCH | 1, 0)), vec![Effect::Sound(2)]));
        let fx = m.step(Dev::Keys, press(|k| &mut k.back));
        assert_eq!((m.switch, m.settings, fx), (None, Settings::default(), vec![Effect::Sound(1)]));
        for k in [press(|k| &mut k.right), press(|k| &mut k.left)] {
            assert!(m.step(Dev::Keys, k).is_empty() && m.switch.is_none() && m.settings == Settings::default());
        }
        m.step(Dev::Keys, press(|k| &mut k.ok));
        m.step(Dev::Keys, press(|k| &mut k.down));
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.switch, m.settings, fx), (None, Settings::default(), vec![Effect::Sound(1)]));
        m.step(Dev::Keys, press(|k| &mut k.ok));
        let t = super::super::pointer::tests::text_with_mods(0);
        for a in [16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0] {
            m.grid = Grid::fit(a);
            assert!(!super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0).out.is_empty());
        }
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(m.switch.is_none() && m.settings.software && fx.contains(&Effect::SaveSettings));
        assert_eq!(m.settings.value(Rendering), "Software");
        assert!(m.settings.text().contains("rendering = software\n"));
        assert!(Settings::parse(&m.settings.text()).software && !Settings::parse("rendering = hardware\n").software);
        // and back, asking again
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!(m.switch, Some((MODE_SWITCH, 0)));
        m.step(Dev::Keys, press(|k| &mut k.ok));
        assert!(!m.settings.software && m.settings.text().contains("rendering = hardware\n"));
    }

    #[test]
    fn renderer_asks_first() {
        let mut m = Menu { screen: Screen::Display, sel: 1, ..default() };
        // the row's list on choice `j`, picked
        let pick = |m: &mut Menu, j: usize| {
            (m.listing, m.editing) = (Some(j), Some(m.settings));
            let mut out = Vec::new();
            m.step_list(Some(Renderer), j, Press { ok: true, ..default() }, &mut out);
            out
        };
        assert!(listed(Renderer));
        // the one in use: no popup
        pick(&mut m, 0);
        assert_eq!((m.switch, m.listing), (None, None));
        pick(&mut m, 1);
        assert_eq!(m.switch, Some((1, 0)));
        assert_eq!(m.settings, Settings::default());
        let fx = m.step(Dev::Keys, press(|k| &mut k.down));
        assert_eq!((m.switch, m.sel, fx), (Some((1, 1)), 1, vec![Effect::Sound(0)]));
        let fx = m.step(Dev::Keys, press(|k| &mut k.ok));
        assert_eq!((m.switch, m.settings, fx), (None, Settings::default(), vec![Effect::Sound(1)]));
        pick(&mut m, 2);
        assert_eq!(m.switch, Some((2, 0)));
        let fx = m.step(Dev::Keys, press(|k| &mut k.back));
        assert_eq!((m.switch, m.screen, m.settings, fx), (None, Screen::Display, Settings::default(), vec![Effect::Sound(1)]));
        // a tap off the popup is Cancel; a tap on Switch switches
        pick(&mut m, 2);
        let t = super::super::pointer::tests::text_with_mods(0);
        let d = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0);
        assert_eq!(d.outside, Some(pointer::Act::Row(1, pointer::OK)));
        assert!(super::super::legend::acts(&m, Dev::Keys).iter().any(|(_, w)| w == "Cancel"));
        m.point(Dev::Keys, pointer::Act::Row(1, pointer::OK), true);
        assert_eq!((m.switch, m.settings.renderer), (None, 0));
        pick(&mut m, 2);
        let fx = m.point(Dev::Keys, pointer::Act::Row(0, pointer::OK), true);
        assert!(m.switch.is_none() && m.settings.renderer == 2 && fx.contains(&Effect::SaveSettings));
        assert!(m.settings.text().contains("renderer = webgl2") || !cfg!(target_arch = "wasm32"));
        assert_eq!(m.settings.value(Renderer), "WebGL2");
        // ◀ ▶ on the row neither change it nor ask (the browser's Renderer row; the desktop's Display mode)
        m.sel = 0;
        m.step(Dev::Keys, press(|k| &mut k.right));
        assert_eq!((m.switch, m.settings.renderer), (None, 2));
        // the popup again, on every aspect
        pick(&mut m, 0);
        assert_eq!(m.switch, Some((0, 0)));
        for a in [4.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 0.4] {
            m.grid = Grid::fit(a);
            let q = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0).out.len();
            assert!(q < super::super::pause::POOL_HERE, "{a}: {q} quads");
        }
    }

    /// The preset steps through the presets (from Custom to the first, High); changing what it sets makes it Custom;
    /// Display and Show FPS survive a preset change; Upscaled Textures takes Upscaled Downloads with it.
    #[test]
    fn presets_and_switches() {
        let d = Graphics::default();
        let mut s = Settings::default();
        s.step(Preset, 1);
        assert_eq!(s.graphics, Graphics { vsync: d.vsync, ..Graphics::LOW });
        s.step(Preset, -1);
        assert_eq!(s.graphics, d);
        // B412: High before Default, and the speed-up switches are part of a preset
        s.step(Preset, -1);
        assert_eq!((s.graphics, s.value(Preset).as_str()), (Graphics::HIGH, "High"));
        s.step(FewerShadows, 1);
        assert_eq!((s.graphics.fewer_shadows, s.value(Preset).as_str()), (true, "Custom"));
        s.step(Cull, 1);
        assert_eq!(s.value(Preset), "Medium");
        s.step(Mesh, -1);
        assert_eq!((s.graphics.mesh, s.value(Preset).as_str()), (75, "Custom"));
        s.step(Mesh, 1);
        assert_eq!(s.graphics, d);
        s.step(Scale, -1);
        assert_eq!((s.graphics.scale, s.value(Preset).as_str()), (85, "Custom"));
        s.step(Display, 1);
        s.step(ShowFps, 1);
        s.step(Preset, 1);
        assert_eq!((s.graphics.windowed, s.graphics.show_fps, s.value(Preset).as_str(), s.value(Display).as_str()), (true, 1, "High", "Window"));
        assert!(Settings::parse(&s.text()).graphics.show_fps == 1 && s.flags().contains(&"--show-fps".into()));
        // B414: Lowest sits between Low and Phone
        let mut l = Settings { graphics: Graphics::LOW, ..Settings::default() };
        l.step(Preset, 1);
        assert_eq!((l.graphics, l.value(Preset).as_str()), (Graphics::LOWEST, "Lowest"));
        // M157: Potato below it
        l.step(Preset, 1);
        assert_eq!((l.graphics, l.value(Preset).as_str()), (Graphics::POTATO, "Potato"));
        l.step(Preset, 1);
        assert_eq!(l.graphics, Graphics::PHONE);
        // P53: Auto after Phone (this device's pick, saved), then round to High; a graphics row by hand ends it
        l.step(Preset, 1);
        assert!(l.graphics.auto && l.value(Preset) == AUTO && Settings::parse(&l.text()) == l && choices(Preset).contains(&l.value(Preset)));
        l.step(Scale, -1);
        assert!(!l.graphics.auto && l.value(Preset) != AUTO);
        l.step(Preset, 1);
        assert_eq!((l.graphics.auto, l.value(Preset).as_str()), (false, "High"));
        l.step(Preset, -1);
        l.step(ShowFps, 1);
        assert!(l.graphics.auto && l.value(Preset) == AUTO);
        s.step(Original, 1);
        assert!(s.graphics.original && Settings::parse(&s.text()) == s && s.flags().contains(&"--original".into()));
        // B301: Key Hints, on by default, saved
        assert_eq!(s.value(KeyHints), "On");
        s.step(KeyHints, 1);
        assert!(!s.key_hints && s.text().contains("key_hints = off") && Settings::parse(&s.text()) == s);
        // B362: Button Icons, Auto by default, saved
        assert_eq!(s.value(ButtonIcons), "Auto");
        s.step(ButtonIcons, -1);
        assert!(s.value(ButtonIcons) == "Generic" && s.text().contains("button_icons = generic") && Settings::parse(&s.text()) == s);
        assert_eq!(choices(ButtonIcons), ["Auto", "PlayStation", "Xbox", "Switch", "Generic"]);
        s.step(Upscaled, 1);
        assert!(!s.upscaled_textures && !s.upscaled_downloads);
        s.step(Downloads, 1);
        assert!(!s.upscaled_textures && s.upscaled_downloads);
        s.step(Aspect, -1);
        assert_eq!(s.value(Aspect), ASPECTS[aspect_choices() - 1]);
        // B624: Stretch is offered on every platform (the last choice) and a settings.txt's Stretch reads back
        assert_eq!(choices(Aspect).len(), ASPECTS.len());
        assert_eq!(s.value(Aspect), "Stretch");
        let mut t = s;
        t.aspect = crate::play::widescreen::STRETCH;
        assert!(t.text().contains("aspect = Stretch") && Settings::parse(&t.text()) == t);
        // B339: Downloads at Once steps Auto, 1..=8 and wraps; its side panel lists the same
        assert_eq!((s.value(AtOnce), choices(AtOnce).len()), ("Auto".into(), 9));
        s.step(AtOnce, -1);
        assert_eq!((s.value(AtOnce).as_str(), s.downloads_at_once()), ("8", 8));
        s.step(AtOnce, 1);
        s.step(AtOnce, 1);
        assert_eq!((s.value(AtOnce).as_str(), s.downloads_at_once(), Settings::parse(&s.text()) == s), ("1", 1, true));
        // B411: Sway LOD is gone; an old settings.txt's key is ignored
        assert_eq!(Settings::parse(&format!("{}sway_lod = on\n", s.text())), s);
    }

    /// F107: Gameplay's Instant Replays and Replays per Point: on the page, saved, their dropdowns inside the view at
    /// any aspect (wide, 4:3, a phone either way up), on the list under or over their row, and a tapped choice picked.
    #[test]
    fn replay_rows() {
        let mut s = Settings::default();
        assert_eq!((s.value(InstantReplays).as_str(), s.value(ReplaysPerPoint).as_str()), ("On", "1"));
        assert_eq!(choices(InstantReplays), ["On", "Asked Only", "Off"]);
        assert_eq!(choices(ReplaysPerPoint), ["1", "2", "3", "Unlimited"]);
        s.step(InstantReplays, -1);
        s.step(ReplaysPerPoint, -1);
        assert_eq!((s.value(InstantReplays).as_str(), s.value(ReplaysPerPoint).as_str()), ("Off", "Unlimited"));
        assert!(Settings::parse(&s.text()) == s && s.text().contains("instant_replays = off\nreplays_per_point = unlimited"));
        crate::replay_choice::choose(Default::default());
        let t = super::super::pointer::tests::text_with_mods(0);
        let rows = page(Screen::Gameplay);
        for o in [InstantReplays, ReplaysPerPoint] {
            let sel = rows.iter().position(|&r| r == o).expect("on the Gameplay page");
            for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 0.4] {
                let mut m = Menu { screen: Screen::Gameplay, sel, grid: Grid::fit(a), ..default() };
                m.step(Dev::Keys, press(|k| &mut k.ok));
                let d = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0);
                let hits: Vec<_> = d.hits.iter().filter(|h| matches!(h.act, pointer::Act::Row(..))).collect();
                assert_eq!(hits.len(), choices(o).len(), "{o:?} {a}");
                let [l, top, r, b] = m.grid.view;
                let row = page_row(m.screen, boxes(&m.grid, rows.len()).0, rows.len(), sel, page_top(&m)).unwrap();
                for h in &hits {
                    let [x, y, w, hh] = h.rect;
                    assert!(x >= l && x + w <= r && y >= top && y + hh <= b && hh >= 10.0, "{o:?} {a}: {:?} out of {:?}", h.rect, m.grid.view);
                    assert!(y >= row[1] + row[3] || y + hh <= row[1], "{o:?} {a}: over its row");
                }
                let want = choices(o)[1].clone();
                m.point(Dev::Keys, hits[1].act, true);
                assert_eq!(m.settings.value(o), want, "{o:?} {a}");
            }
        }
        crate::replay_choice::choose(Default::default());
    }

    /// B1090a: a dropdown's value pill grows leftwards to fit its value whole, as far as the row's label stays whole
    /// beside it, and never shrinks below the width it was given.
    #[test]
    fn a_dropdown_pill_fits_its_value_where_the_row_has_room() {
        let text = pointer::tests::text_with_mods(0);
        let d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Default::default(), hits: Vec::new(), outside: None, clock: 0.0 };
        let size = 12.0;
        let room = |vb: [f32; 4]| vb[2] - size * 0.7 - 34.0 * PX;
        let given = |w: f32| [w - 130.0 - 5.0 * PX, 2.0, 130.0, 20.0];
        for (w, value) in [(400.0, "Random each round"), (400.0, "a court with a very long name"), (300.0, "a court with a very long name"), (200.0, "Short")] {
            let vb = fit_value(&d, [0.0, 0.0, w, 30.0], given(w), "Courts", value, size);
            assert!(vb[2] >= 130.0, "{w} {value}");
            assert!((vb[0] + vb[2] - (w - 5.0 * PX)).abs() < 1e-3, "right edge kept: {w} {value}");
            // the label whole in row_pill's room
            assert!(d.width("Courts", size) <= vb[0] - 30.0 * PX + 1e-3, "{w} {value}");
            let fits = d.width(value, size) <= room(vb);
            let wanted = d.width(value, size) + size * 0.7 + 36.0 * PX;
            assert!(fits || wanted > w - 35.0 * PX - d.width("Courts", size), "{w} {value}: cut with room to spare");
        }
        assert_eq!(fit_value(&d, [0.0, 0.0, 400.0, 30.0], given(400.0), "Courts", "Short", size), given(400.0));
    }

    /// F137: the Classic touch layout is gone: an old `touch_layout = classic` line loads as the default pad and is
    /// never written back.
    #[test]
    fn touch_layout_classic_line_is_ignored() {
        let old = Settings::parse("touch_layout = classic\n");
        assert_eq!(old, Settings::parse(""));
        assert!(!old.text().contains("touch_layout"));
    }

    /// F109: on a touch screen Settings ends with a Touch Controls tab holding the pad's rows (Vibration last; only
    /// Vibration in the browser), and Gameplay keeps none of them; without touch there's no such tab or page.
    #[test]
    fn touch_controls_page() {
        let want: &[Opt] = if cfg!(target_arch = "wasm32") { &[Vibration] } else { &[TouchFixedStick, TouchEdit, Vibration] };
        assert_eq!(touch_rows(true), want);
        assert!(touch_rows(false).is_empty());
        let on = tabs_on(true);
        assert_eq!(on.last(), Some(&("Touch Controls", Screen::TouchControls)));
        assert_eq!(&on[..on.len() - 1], tabs_on(false));
        assert!(tabs_on(false).iter().all(|t| t.1 != Screen::TouchControls));
        for rows in [GAMEPLAY, GAMEPLAY_60, GAMEPLAY_BASE, GAMEPLAY_60_BASE] {
            assert!(rows.iter().all(|o| !want.contains(o)), "{rows:?}");
        }
        assert_eq!(page(Screen::TouchControls), touch_rows(super::super::touch_page()));
        // B1084: played by touch, no Key Hints; no Button Icons either until a controller is pressed
        assert_eq!(display_rows(false, false), DISPLAY);
        assert_eq!(display_rows(false, true), DISPLAY);
        let rows = |o| [display_rows(true, false).contains(&o), display_rows(true, true).contains(&o)];
        assert_eq!(rows(KeyHints), [false, false]);
        assert_eq!(rows(ButtonIcons), [true, false]);
        assert_eq!(display_rows(true, true).len() + 2, DISPLAY.len());
        assert_eq!(page_name(Screen::TouchControls), "Touch Controls");
    }

    /// B1144: the pause's Settings (a match on) have no Touch Controls tab or rows, even on a touch screen; the main
    /// menu's Settings keep them there.
    #[test]
    fn no_touch_controls_over_a_match() {
        assert!(touch_tab(true, false));
        assert!(!touch_tab(true, true));
        assert!(!touch_tab(false, false));
        let paused = tabs_on(touch_tab(true, true));
        assert!(paused.iter().all(|t| t.1 != Screen::TouchControls));
        assert!(paused.iter().any(|t| t.1 == Screen::Gameplay));
        assert!(touch_rows(touch_tab(true, true)).is_empty());
        assert!(tabs_on(touch_tab(true, false)).iter().any(|t| t.1 == Screen::TouchControls));
    }

    /// F110: Edit Touch Layout isn't locked on a touch screen (the pad on show) with no match on (none runs in a
    /// test), only while the pad's hidden; its help says nothing of the pause menu.
    #[test]
    fn touch_edit_opens_outside_a_match() {
        assert!(!super::super::super::touch_pad::in_match());
        assert!(!locked_with(TouchEdit, true));
        assert!(locked_with(TouchEdit, false));
        assert_eq!(locked(TouchEdit), !super::super::super::touch_pad::shown());
        assert!(!about(TouchEdit).contains("pause"));
    }
}

/// B1162: the Advanced switches read as what they do, not On/Off; Fewer Shadows only matters at Low shadows.
#[cfg(test)]
mod advanced_words_tests {
    use super::super::Graphics;
    use super::*;
    use crate::graphics::Shadows;

    #[test]
    fn advanced_switches_say_what_they_do() {
        assert_eq!(label(FewerShadows), "Low Shadows From");
        assert_eq!(label(Cull), "Off-Screen Things");
        for o in [FewerShadows, Cull, CourtLife] {
            let c = choices(o);
            assert!(!c.iter().any(|c| c == "On" || c == "Off"), "{o:?}: {c:?}");
        }
        assert_eq!(choices(FewerShadows), ["Everything", "Players & Court"]);
        assert_eq!(choices(Cull), ["Draw", "Skip"]);
        assert_eq!(choices(CourtLife), ["Hide", "Show"]);
        let mut s = Settings { graphics: Graphics::HIGH, ..Default::default() };
        assert_eq!((s.value(FewerShadows).as_str(), s.value(Cull).as_str()), ("Everything", "Draw"));
        s.graphics = Graphics::DEFAULT;
        assert_eq!((s.value(FewerShadows).as_str(), s.value(Cull).as_str()), ("Players & Court", "Skip"));
        // every About names the setting's values and says what each gives
        for o in [FewerShadows, Cull, CourtLife] {
            assert!(choices(o).iter().all(|c| about(o).contains(c)), "{o:?}: {}", about(o));
        }
        // the Preset's text names the presets and the rows as the page shows them
        for n in Graphics::PRESETS.iter().map(|p| p.0).chain([label(FewerShadows), label(Cull), label(CourtLife)]) {
            assert!(about(Preset).contains(n), "{n}: {}", about(Preset));
        }
    }

    #[test]
    fn fewer_shadows_greys_out_off_low() {
        let mut g = Graphics::HIGH;
        for (sh, dim) in [(Shadows::Off, true), (Shadows::Low, false), (Shadows::High, true), (Shadows::Original, true)] {
            g.shadows = sh;
            assert_eq!(no_effect(&g, FewerShadows), dim, "{sh:?}");
            assert!(!no_effect(&g, Cull));
        }
        assert!(about(FewerShadows).contains("only when Shadows is Low"), "{}", about(FewerShadows));
    }

    /// B1182: the side panel's choices are words, not pills: nothing in it looks like a button the pointer can't press
    /// (every small rounded box in it lies under a hit), on every Settings page's rows, at any aspect.
    #[test]
    fn side_panel_choices_not_buttons() {
        let t = super::super::pointer::tests::text_with_mods(0);
        for a in [16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0] {
            for s in [Screen::Graphics, Screen::Display, Screen::Advanced, Screen::ModSettings] {
                for sel in 0..page(s).len() {
                    let m = Menu { screen: s, sel, grid: Grid::fit(a), ..default() };
                    let d = super::super::drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0);
                    let (_, [sx, sy, sw, sh]) = boxes(&m.grid, page(s).len());
                    let inside = |[x, y, w, h]: [f32; 4]| x >= sx && y >= sy && x + w <= sx + sw && y + h <= sy + sh;
                    let under_hit = |[x, y, w, h]: [f32; 4]| {
                        d.hits.iter().any(|hit| {
                            let [hx, hy, hw, hh] = hit.rect;
                            hx <= x && hy <= y && x + w <= hx + hw && y + h <= hy + hh
                        })
                    };
                    for q in &d.out {
                        let small = q.dst[3] <= 30.0 * PY && q.dst[2] < sw * 0.9;
                        if q.round != [0.0; 4] && small && inside(q.dst) {
                            assert!(under_hit(q.dst), "{a} {s:?} {:?}: a pill at {:?} takes no tap", page(s)[sel], q.dst);
                        }
                    }
                }
            }
        }
    }
}
