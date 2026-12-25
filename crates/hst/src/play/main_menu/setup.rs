//! Loading the sheets and text, and spawning the menu.
use super::*;

pub(super) fn read_sheets(mut commands: Commands, args: Res<Args>, mut images: ResMut<Assets<Image>>) {
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let mut archives = std::collections::HashMap::new();
    let mut read = |iso: &mut Iso, xb: &str, name: &str| -> Vec<u8> {
        let arc = archives.entry(xb.to_string()).or_insert_with(|| iso.read(xb).expect("menu archive on disc"));
        let arc = Archive::parse(arc).expect("xb archive");
        let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(name)).unwrap_or_else(|| panic!("{name} in {xb}"));
        arc.read(e).expect("archive bytes")
    };
    let mut art = vec![images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        &[255; 4],
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ))];
    // B1180: this disc's names first: the letter sheet takes the kana while they're in kana
    hst_data::names::load(&args.iso);
    art.push(super::super::glyph_sheet::image(&mut images));
    // Z1: read every sheet first so their replacements decode on all cores at once
    let mut sheets: Vec<(String, Vec<u8>)> = SHEETS
        .iter()
        .map(|(xb, name)| (name.to_string(), read(&mut iso, xb, &format!("/{name}.tm2"))))
        .collect();
    for name in ["confirmation_00", "confirmation_02"] {
        sheets.push((name.into(), read(&mut iso, "MENU/MENU03.XB0", &format!("/{name}.tm2"))));
    }
    // B192: each court's picture behind the confirm screen's players ([`court_pic`])
    for k in 0..COURTS {
        let name = format!("confirmation_court{k:02}");
        sheets.push((name.clone(), read(&mut iso, &format!("MENU/WALL/COURT{k:02}.XB"), &format!("/{name}.tm2"))));
    }
    // B750: the pause screen's score board on the Continue screen's cards (`continue_screen::board_sheet`)
    for name in super::super::menu::saved_board::SHEETS {
        sheets.push((name.into(), read(&mut iso, "AZUMA/INPANE/INPANE.XB0", &format!("/{name}.tm2"))));
    }
    let _pre = crate::textures::prefetch_tim2(sheets.iter().map(|s| s.1.as_slice()));
    art.extend(sheets.iter().map(|(name, d)| super::super::menu_art::image(&mut images, d, name)));
    // B999: the court photos' pixels, for the Clubhouse backdrop's soft pictures
    soft_backdrop::keep_photos(&mut commands, &mut images, &art);
    commands.insert_resource(Sheets { art });
}

/// B1074: the mods folder [`start_listing`] reads on the async pool: its job (till [`await_listing`] hands it to the
/// start) and what it read (till [`prime_mods`]).
#[derive(Resource)]
pub(super) struct ListingAhead(std::sync::Mutex<Option<hst_play::jobs::Job<()>>>, Arc<std::sync::Mutex<Option<mods_screen::Listing>>>);

/// B1074: starts reading the mods folder off the main thread, while [`read_sheets`] runs: the store pages' listing
/// ([`prime_mods`]) and each mod character's power gain ([`crate::grades::power_gain`], tens of ms for each new one),
/// which [`read_text`] then finds remembered. One mod a step (the browser's frame budget). [`await_listing`] has the
/// start wait for it. A menu start with many mods held single frames 0.1 s and more on these. Without an async pool
/// (headless tests) nothing: `read_text` and `prime_mods` do the work themselves.
pub(super) fn start_listing(mut commands: Commands, args: Res<Args>, kept: Option<Res<Kept>>) {
    // (a menu back from a match has its grades remembered and its store pages primed; a start that opens on a
    // screen, or with HST_TRANSFERS, primes in `setup` itself)
    if kept.is_some() || !prime_later() {
        return;
    }
    let (path, dir) = (args.iso.clone(), Settings::path(&args.iso).with_file_name("mods"));
    let out: Arc<std::sync::Mutex<Option<mods_screen::Listing>>> = Arc::default();
    let done = Arc::clone(&out);
    let (mut read, mut next) = (None, 0);
    let job = hst_play::jobs::spawn_steps(move || {
        let Some(l) = &read else {
            read = Some(mods_screen::Listing::read(&dir));
            return None;
        };
        // (the disc is opened in each step: an open disc stays on the thread that opened it)
        if let (Some(m), Ok(mut iso)) = (l.characters().get(next), Iso::open(&path)) {
            crate::grades::power_gain(&mut iso, m);
            next += 1;
            return None;
        }
        *done.lock().unwrap() = read.take();
        Some(())
    });
    if job.is_some() {
        commands.insert_resource(ListingAhead(std::sync::Mutex::new(job), out));
    }
}

/// B1074: the start goes on to [`read_text`] once [`start_listing`]'s job is through; the frames keep drawing
/// meanwhile.
pub(super) fn await_listing(mut commands: Commands, ahead: Option<Res<ListingAhead>>) {
    if let Some(job) = ahead.and_then(|a| a.0.lock().unwrap().take()) {
        hst_play::mode::await_job(&mut commands, job);
    }
}

/// The menu's text tables, its sounds and the custom roster.
pub(super) fn read_text(mut commands: Commands, args: Res<Args>, mut sheets: ResMut<Sheets>, mut images: ResMut<Assets<Image>>) {
    commands.remove_resource::<Sheets>();
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let mut art = std::mem::take(&mut sheets.art);
    let glyphs = super::super::glyph_sheet::glyphs().map.clone();
    let msg = disc_text::messages(&mut iso);
    // B1179: every screen's character names, as this disc's select spells them
    hst_data::names::load(&args.iso);
    let (cnf, bin) = (iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"), iso.read("ZZBIN/MENU.BIN").expect("MENU.BIN"));
    let grades = hst_data::exe::Menu::new(&cnf, &bin).expect("supported disc").grades();
    let pc = iso.read("PCDATA/PCDATA.XB").expect("character archive on disc");
    let pc = Archive::parse(&pc).expect("xb archive");
    let csv = pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv")).and_then(|e| pc.read(e).ok()).unwrap_or_default();
    let bank = SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").map(Arc::new);
    let style = styles(&csv);
    let ai = pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("aiparam.csv")).and_then(|e| pc.read(e).ok()).unwrap_or_default();
    let ranks: Vec<u8> = hst_sim::ai::AiParams::table(&ai).iter().map(|r| r.rank).collect();
    gauntlet::set_ranks(&ranks);
    // F13: Challenge's match table
    challenge_screen::set_table(hst_data::challenge::read(&mut iso).unwrap_or_else(|e| {
        warn!("challenge.csv: {e}");
        Vec::new()
    }));
    // the custom roster: a mod whose row can't be read is left out like a broken one
    let mods_dir = Settings::path(&args.iso).with_file_name("mods");
    mods_screen::set_root(mods_dir.clone());
    let roster: Vec<_> = crate::mods::list(&mods_dir)
        .into_iter()
        .filter_map(|m| match crate::mods::tparam(&mut iso, &m) {
            Ok(row) => Some(((mod_style(&m, &style), mod_grades(&m, &row, &csv, crate::grades::power_gain(&mut iso, &m), &grades)), m)),
            Err(e) => {
                warn!("{}: {e}", m.dir.display());
                None
            }
        })
        .collect();
    info!("{} custom characters in {}", roster.len(), mods_dir.display());
    // F95: the computer teams' play styles (the disc's and the mod characters')
    gauntlet::set_team_styles(&style, roster.iter().map(|((st, _), m)| (m.id.clone(), *st)));
    let (mod_text, mods) = roster.into_iter().unzip();
    art.push(super::super::menu_art::pill_layers(&mut images));
    commands.insert_resource(Art(art, bank, Text { msg, glyphs, grades, style, hands: hands(&csv), ranks, mods: mod_text }));
    commands.insert_resource(Roster(mods, mods_dir));
    commands.insert_resource(TParam(csv));
}

/// The menu: its settings, the screen it opens on, its quads.
pub(super) fn setup(mut commands: Commands, args: Res<Args>, kept: Option<Res<Kept>>, mut roster: ResMut<Roster>) {
    commands.remove_resource::<Roster>();
    let (mods, mods_dir) = (std::mem::take(&mut roster.0), std::mem::take(&mut roster.1));
    let fresh = kept.is_none();
    crate::mods_online::clear(&crate::mods_online::cache(&args.iso));
    // first run (no settings.txt): the Auto preset's pick for this device (P53; B351: a phone's is Phone or below it,
    // the browser on a touch screen too; a Steam Deck's its own)
    let first = || Settings { graphics: auto_graphics(), ..Settings::default() };
    let saved = crate::store::read_to_string(Settings::path(&args.iso)).map(|t| {
        let mut s = Settings::parse(&t);
        // B289: an older build kept the lobby prompt's answer in the online mod cache
        if !t.contains("online_mods") {
            s.online_mods = Ask::load(&crate::mods_online::cache(&args.iso)).unwrap_or(s.online_mods);
        }
        // a browser's settings from before Auto, graphics never changed: Auto's pick (no MSAA); Auto in a browser
        // never keeps MSAA
        if cfg!(target_arch = "wasm32") {
            let g = s.graphics;
            let keep = |n: Graphics| Graphics { windowed: g.windowed, show_fps: g.show_fps, ..n };
            if !t.contains("auto_graphics") && g == keep(Graphics::default()) {
                s.graphics = keep(auto_graphics());
            }
            if s.graphics.auto {
                s.graphics.msaa = 1;
            }
        }
        s
    });
    let mut menu = kept.map(|k| k.0.clone()).unwrap_or_else(|| Menu { settings: saved.as_ref().map_or_else(|_| first(), |s| *s), mods, ..default() });
    // M8f3: an umpire mod pick (not saved in settings.txt) stays for the menu a match comes back to
    let was = menu.umpire;
    menu.umpire = menu.settings.umpire;
    menu.umpire_mods = crate::mods_umpire::list(&mods_dir);
    if !fresh && was as usize > UMPIRES {
        menu.umpire = was;
    }
    menu.umpire_in_range();
    // M8f6: a court mod pick likewise (never saved)
    menu.court_mods = crate::mods_court::list(&mods_dir);
    // B425: `HST_NO_MODS=1` (for `--shot`s): the menu as with no mods installed (1P's Get more chip), whatever
    // `mods/` holds
    if std::env::var_os("HST_NO_MODS").is_some() {
        (menu.mods, menu.court_mods, menu.umpire_mods) = (Vec::new(), Vec::new(), Vec::new());
        menu.umpire_in_range();
    }
    menu.court_in_range();
    if fresh {
        menu.favs = tabs::load(&args.iso);
    }
    // B371: the names saved so far (another run may have added some)
    menu.names.saved = names::load(&args.iso);
    // back from a match: its pause menu may have changed them (B126)
    if let Ok(s) = saved {
        menu.settings = s;
    }
    menu.settings.graphics.cull = crate::cull::forced().unwrap_or(menu.settings.graphics.cull);
    commands.insert_resource(menu.settings.graphics);
    let screen = std::env::var("HST_MENU").unwrap_or_default();
    // B553: back from an online match into its lobby (`online.rs` `launch`'s way back): that lobby, as it was kept
    let lobby = !fresh && menu.screen == Screen::Lobby;
    menu.screen = match screen.as_str() {
        _ if lobby => Screen::Lobby,
        "settings" | "display" | "renderer" => Screen::Display,
        "graphics" | "graphics-list" | "graphics-fps" | "rendering" => Screen::Graphics,
        "advanced" => Screen::Advanced,
        "sound" | "sound-edit" => Screen::Sound,
        "mod-settings" => Screen::ModSettings,
        "gameplay" | "mobile" => Screen::Gameplay,
        "touch" => Screen::TouchControls,
        "controls" | "controls-keys" | "controls-bind" | "controls-last" | "controls-reset" | "controls-ask" => Screen::Controls,
        "mode" => Screen::Mode,
        "assign" | "assign-moved" | "assign-drag" => Screen::Assign,
        "chars" | "chars2" | "chars4" | "chars4-pads" | "roster1" | "roster2" | "roster3" | "roster4" | "roster4-names" | "roster2-favs" | "roster4-favs" | "roster2-deep" | "mods" | "attrs" | "mods-attrs" | "coms" | "coms-human" | "coms-random" | "chars-online" | "chars-hosting" | "chars-joining" | "chars-relay" | "chars-random" | "names" | "names-type" | "names-card" => Screen::Chars,
        "confirm" | "confirm-random" | "confirm-court" | "confirm-handicap" | "confirm-offbeat" | "courts" | "umpires" | "umpires-mod" | "confirm-umpire-mod" | "courts-mod" | "confirm-court-mod" | "sets" | "games" => Screen::Confirm,
        // F105b: the handicap sheet open on a card, a card the sheet changed
        "confirm-sheet" | "confirm-sheet-wide" | "confirm-sheet4" | "confirm-handicapped" => Screen::Confirm,
        "lobby-sheet" | "lobby-sheet-guest" => Screen::Lobby,
        "online-daily" | "online-daily-narrow" | "online-daily-board" | "online-daily-doubles" | "online-daily-doubles-board" | "online-daily-champion" => Screen::Online,
        // F57: the list menu's Online page
        "online-hosts" => Screen::Online,
        "lobbies" | "lobbies-searching" | "lobbies-more" | "lobbies-none" | "lobbies-failed" => Screen::Lobbies,
        "lobby" | "lobby-ios" | "lobby-bot" | "lobby-move" | "lobby-kick" | "lobby-singles" | "lobby-courts" | "lobby-ask" | "lobby-wait" | "lobby-fetching" | "lobby-guest" | "lobby-hosting" | "lobby-joining" | "lobby-failed" | "lobby-relay" | "lobby-gauntlet" | "lobby-mode" => Screen::Lobby,
        // B839: a Challenge match opened to online
        "lobby-challenge" => Screen::Lobby,
        // F69: a Daily challenge team-up lobby
        "lobby-daily" => Screen::Lobby,
        // B1080: a Tournament lobby with nobody on its seats yet
        "lobby-cup-empty" => Screen::Lobby,
        // M197: a lobby resuming an unfinished match (and its New match)
        "lobby-resume" | "lobby-resume-new" => Screen::Lobby,
        "code" | "code-found" | "code-none" | "name" | "relay-url" => Screen::Code,
        "addmods" | "browsemods" | "uploadmods" | "mymods" | "signinmods" | "phonemods" | "phonemods-ask" => Screen::Mods,
        "extras" => Screen::Extras,
        // B825: the online Who's playing? (host, guest)
        "tour-online" | "tour-online-guest" => Screen::Tournament,
        // F8: Tournament mode's pages
        "tour-setup" | "tour-type" | "tour-keys" | "tour-standings" | "tour-ask" | "tour-champion" | "tour-pick" | "tour-table" | "tour-big" | "tour-quit" | "tour-empty" | "tour-six" | "tour-drawn" => Screen::Tournament,
        // F61: a doubles cup's pages (`tour-doubles-setup`, `-standings`, `-pick`, …)
        s if s.starts_with("tour-doubles-") => Screen::Tournament,
        // F65: the drawn page at other cup sizes (`tour-drawn-4`, `tour-drawn-16`)
        s if s.starts_with("tour-drawn-") => Screen::Tournament,
        // F28: Gauntlet's pages with a run's rules set (`gauntlet-…-rules`, `-rules-box`)
        s if s.starts_with("gauntlet-roster") && s.contains("-rules") => Screen::Chars,
        s if s.starts_with("gauntlet-") && s.contains("-rules") => Screen::Gauntlet,
        // F7: Gauntlet mode's pages
        "gauntlet-setup" | "gauntlet-ladder" | "gauntlet-ladder-mods" | "gauntlet-over" | "gauntlet-setup-doubles" | "gauntlet-ladder-doubles" | "gauntlet-over-doubles" => Screen::Gauntlet,
        // F13: Challenge mode's pages
        "challenge-list" | "challenge-pick" | "challenge-win" | "challenge-loss" | "challenge-special" | "challenge-choice" => Screen::Challenge,
        "challenge-roster" | "challenge-roster-doubles" | "gauntlet-roster" | "gauntlet-roster-mods" | "gauntlet-roster-doubles" => Screen::Chars,
        "press" | "press-claimed" | "press-quit" => Screen::Press,
        // B516: a fresh start opens on the splash
        "" if fresh => Screen::Press,
        _ => Screen::Main,
    };
    if screen == "main-stale" {
        menu.stale = (Some(0), true);
    }
    if screen == "main-update" {
        menu.update_ask = Some(1);
    }
    if screen == "press-quit" {
        menu.quit = Some(1);
    }
    if screen == "press-claimed" {
        menu.p1 = Some(Dev::Keys);
        menu.splash.hold();
    }
    // B565: a lobby link's start leaves 1P open for the first device to press anything (`Menu::step`)
    let linked = fresh && matches!(menu.screen, Screen::Press | Screen::Main) && {
        online::linked(&mut menu, &args);
        menu.screen == Screen::Assign
    };
    // B297: the main screen with a Rematch card (a singles match against the computer played)
    if fresh && (screen == "rematch" || screen == "rematch-update") {
        menu.rematch = true;
        menu.seats[0] = Some(Dev::Keys);
        menu.players[1].cursor = 9;
    }
    // B1074: a plain start lists the mods for the store's pages in a slice of its own (`prime_mods`), a sample
    // screen's here, before what it samples
    let prime_later = prime_later();
    if fresh {
        menu.newest = newest(&menu.mods);
        if prime_later {
            commands.insert_resource(PrimeMods);
        } else {
            mods_screen::prime(&mut menu);
        }
    }
    // M195: `continue*`: saved matches (`continue_screen::sample`)
    if fresh && screen.starts_with("continue") {
        continue_screen::sample(&mut menu, &screen);
    }
    if fresh && screen.starts_with("gauntlet-") {
        gauntlet::sample(&mut menu, &screen);
    }
    if fresh && screen.starts_with("challenge-") {
        challenge_screen::sample(&mut menu, &screen);
    }
    if fresh && screen.starts_with("tour-") {
        tour::sample(&mut menu, &screen);
    }
    if fresh && screen == "main-mods" {
        menu.sel = menu.main_at(home::Row::Mods);
    }
    // M97: Extras highlighted
    if fresh && screen == "main-extras" {
        menu.sel = menu.main_at(home::Row::Extras);
    }
    if fresh && (screen == "main-update" || screen == "rematch-update") {
        menu.sel = menu.main_at(home::Row::Update);
    }
    // M135: `main-modupdates`: the store has updates for three installed mods, the Update all card highlighted
    if fresh && screen == "main-modupdates" {
        mods_screen::sample_updates(&mut menu);
        menu.sel = menu.main_at(home::Row::ModUpdates);
    }
    if fresh && screen == "reloadmods" {
        mods_screen::sample(&mut menu, &screen);
    }
    // M136: `HST_TRANSFERS=1`: mod downloads and uploads under way over it
    if fresh {
        mods_screen::transfers_sample(&mut menu);
    }
    // M127: the pad takeover prompt up / its toast
    if fresh && (screen == "takeover" || screen == "takeover-toast") {
        takeover::sample(&mut menu, screen == "takeover-toast");
    }
    // the Controls page's Reset to defaults? popup up
    if fresh && screen == "controls-ask" {
        menu.reset_ask = Some(0);
    }
    // B327: the Renderer switch's popup up, on WebGL2
    if fresh && screen == "renderer" {
        menu.switch = Some((2, 0));
    }
    // B707: the Rendering switch's popup up, on Software
    if fresh && screen == "rendering" {
        menu.sel = options::rendering_row();
        menu.switch = Some((options::MODE_SWITCH | 1, 0));
    }
    // B498: Graphics with Preset's / Frame Limit's dropdown open
    if fresh && (screen == "graphics-list" || screen == "graphics-fps") {
        menu.sel = if screen == "graphics-fps" { 4 } else { 0 };
        menu.step(Dev::Keys, Press { ok: true, ..default() });
        menu.step(Dev::Keys, Press { down: true, ..default() });
    }
    if !fresh && menu.screen != Screen::Lobby {
        menu.after_match();
        pause::seats_back(&mut menu);
    } else if !lobby && !linked && menu.screen != Screen::Main && menu.tour.pick.is_none() && menu.contest.is_none() {
        menu.seats[0] = Some(Dev::Keys);
        menu.doubles = true;
        // B216: 2P and 3P computer players added, 4P left open
        menu.bots = [false, true, true, false];
        menu.players[0].cursor = 6;
        menu.players[0].ready = screen.starts_with("coms");
        menu.players[0].random = screen == "chars-random";
        // B371: 1P named, its name picker open on the list or typing (`names`, `names-type`) or closed (`names-card`)
        if screen.starts_with("names") {
            menu.names.demo(0, Dev::Keys, screen == "names-type");
            // B541: picked, the picker closed: the name's tag on the card (`names-card`)
            if screen == "names-card" {
                menu.names.open[0] = None;
            }
        }
        // B437: doubles, the keyboard (1P) moved itself to 3P (pending until it leaves), a pad on 1P, 2P and 4P open
        if fresh && screen == "assign-moved" {
            menu.bots = [false; 4];
            menu.seats = [Some(Dev::Pad(Entity::from_raw_u32(1).unwrap())), None, Some(Dev::Keys), None];
            (menu.assign_lead, menu.sel) = (Some(Dev::Keys), 2);
        }
        // F71f: 2P's computer on the Human-like CPU's Pro level (`coms-human`)
        if screen == "coms-human" {
            menu.human_cpu[1] = Some(hst_sim::bot::dials::Level::Pro);
        }
        // B264: 2P's computer readied on Random (`coms-random`, `confirm-random`)
        menu.players[1].random = matches!(screen.as_str(), "coms-random" | "confirm-random");
        menu.players[1].ready |= menu.players[1].random;
        // B800: in `coms-random` 2P's computer readied on the second lowest difficulty, and 3P's, still picking, on
        // Random with the third
        if screen == "coms-random" {
            let ranks = menu.com_rank_choices(1);
            menu.players[1].random_rank = ranks.get(1).copied();
            (menu.players[2].random, menu.players[2].random_rank) = (true, ranks.get(2).copied());
        }
        // B64: the court / umpire picker open on Nakagawa River Courts / Lily, as the PCSX2 shots (`context/b64`)
        // B212: the Sets / Games pill picked
        if let Some(sel) = [("sets", 2), ("games", 3)].iter().find(|r| r.0 == screen).map(|r| r.1) {
            menu.sel = sel;
            menu.picking = Some(if sel == 2 { menu.sets } else { menu.games as usize });
        }
        // B291: the Controls page's Keyboard & Mouse tab; its third row waiting for a button
        menu.keys_tab = screen == "controls-keys";
        if screen == "controls-bind" {
            (menu.sel, menu.rebinding) = (2, Some(2));
        }
        // B609: the table scrolled to its last row; the banner's Reset chosen
        if let Some(sel) = [("controls-last", 1), ("controls-reset", 0)].iter().find(|r| r.0 == screen).map(|r| controls::action_names().count() - r.1) {
            menu.sel = sel;
        }
        // B326: a Settings row picked (Effects Volume)
        if screen == "sound-edit" {
            (menu.sel, menu.editing) = (1, Some(menu.settings));
        }
        if let Some(sel) = [("courts", 1), ("umpires", 4)].iter().find(|r| r.0 == screen).map(|r| r.1) {
            (menu.sel, menu.court, menu.umpire) = (sel, 8, 2);
            menu.picking = Some(if sel == 1 { 8 } else { 2 });
        }
        // M8f3: the umpire select / the confirm screen on the first umpire mod installed
        if matches!(screen.as_str(), "umpires-mod" | "confirm-umpire-mod") && !menu.umpire_mods.is_empty() {
            menu.umpire = UMPIRES as u8 + 1;
            if screen == "umpires-mod" {
                (menu.sel, menu.picking) = (4, Some(2));
            }
        }
        // M8f6: the court select / the confirm screen on the first court mod installed
        if matches!(screen.as_str(), "courts-mod" | "confirm-court-mod") && !menu.court_mods.is_empty() {
            menu.court = COURTS + 1;
            if screen == "courts-mod" {
                (menu.sel, menu.picking) = (1, Some(8));
            }
        }
        // B192: the confirm screen on Nakagawa River Courts and Lily, as the PCSX2 shots (`context/b192`)
        if screen == "confirm-court" {
            (menu.court, menu.umpire) = (8, 2);
        }
        // B40g1: singles, 1P and a computer 2P ready, 1P with one weight, 2P with two, on 1P's plate
        if screen == "confirm-handicap" {
            (menu.doubles, menu.bots[1], menu.sel) = (false, true, CONFIRM_ROWS);
            for (p, h) in menu.players.iter_mut().zip([1, 2]) {
                (p.ready, p.handicap) = (true, crate::grades::Handicap::from_weights(h));
            }
        }
        // B40g2 (concept): the Offbeat Rules box up over a ready singles confirm, two rules on, Slow motion chosen
        if screen == "confirm-offbeat" {
            (menu.doubles, menu.bots[1], menu.rules) = (false, true, Some(1));
            menu.players.iter_mut().take(2).for_each(|p| p.ready = true);
            (menu.offbeat.irregular, menu.offbeat.slow) = (true, true);
        }
        if screen == "chars4" {
            // four humans on one portrait: their hands' offsets keep them apart (B156)
            menu.seats = [Some(Dev::Keys); 4];
            menu.players.iter_mut().for_each(|p| p.cursor = 6);
        }
        // B353: humans on the keyboard and pads (`chars2`: 1P keys, 2P a pad, ready; `chars4-pads`: 2P–4P pads), so
        // the shared legend shows both devices' glyphs
        if screen == "chars2" || screen == "chars4-pads" {
            let pad = |i: u32| Some(Dev::Pad(Entity::from_raw_u32(1_000_000 + i).unwrap()));
            let n = if screen == "chars2" { 2 } else { 4 };
            for p in 1..n {
                menu.seats[p] = pad(p as u32);
                menu.bots[p] = false;
                menu.players[p].cursor = 6;
            }
            // 2P readied on another character (Carol) than 1P's, so 1P's ✕ stays "Ready"
            if screen == "chars2" {
                menu.players[1].cursor = 7;
                menu.players[1].ready = true;
            }
        }
        // B368: 1 to 4 humans (`rosterN`: 1P keys, the rest pads; doubles past 2), a computer in the seats left,
        // each on their own character, 2P scrolled down its column
        if let Some(n) = screen.strip_prefix("roster").and_then(|n| n[..1].parse::<usize>().ok()) {
            let pad = |i: u32| Some(Dev::Pad(Entity::from_raw_u32(1_000_000 + i).unwrap()));
            menu.doubles = n > 2;
            menu.bots = [false; 4];
            for p in 0..menu.players() {
                menu.seats[p] = if p == 0 { Some(Dev::Keys) } else if p < n { pad(p as u32) } else { None };
                menu.bots[p] = p >= n;
                menu.players[p].cursor = [6, 9, 3, 12][p];
            }
            menu.players[menu.players() - 1].ready = n < menu.players();
        }
        // B577: `roster4-names`: every seat's name picker open on its letter grid
        if screen == "roster4-names" {
            (0..4).for_each(|p| menu.names.demo(p, Dev::Keys, true));
        }
        // B382: `rosterN-favs`: four disc favorites (Favorites first), 1P on the second, 2P on the last section
        if screen.ends_with("-favs") {
            menu.favs = [0, 3, 5, 9].map(|c| format!("hst {c}")).into();
            let secs = menu.sections();
            menu.put_at(0, &secs, 1);
            menu.jump(1, &secs, secs.len() - 1);
        }
        // B1074: a plain start (no `HST_MENU`) has nothing to sample, and its mods were just listed (`prime`)
        if !screen.is_empty() {
            mods_screen::sample(&mut menu, &screen);
        }
        // B368: `roster2-deep`: 2P on a mod far down, its column scrolled there, 1P's at the top
        if screen == "roster2-deep" && menu.mods.len() > 40 {
            menu.put(1, Some(Who::Mod(40)));
        }
        // B306: the one roster, 1P on the first mod (scrolled to it)
        if screen.starts_with("mods") && menu.screen == Screen::Chars && menu.own_mods() > 0 {
            menu.put(0, Some(Who::Mod(0)));
        }
        if matches!(menu.screen, Screen::Online | Screen::Lobby | Screen::Lobbies | Screen::Code) || matches!(screen.as_str(), "chars-online" | "chars-hosting" | "chars-joining" | "chars-relay") {
            online::sample(&mut menu);
        }
        // F105b: the handicap sheet's shots (`confirm-sheet`, `lobby-sheet`, …)
        handicap::sample(&mut menu, &screen);
    }
    commands.insert_resource(menu);
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    commands.spawn((full, GlobalZIndex(10))).with_children(|p| {
        for i in 0..POOL {
            p.spawn((Slot(i), ImageNode { image_mode: NodeImageMode::Stretch, ..default() }, BorderColor::default(), Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden, super::super::widescreen::Bleed { order: i as i32, on: false }));
        }
        // the description bar's text over its bar (`ticker_text`)
        let clip = Node { position_type: PositionType::Absolute, overflow: Overflow::clip(), ..default() };
        p.spawn((TickerClip, clip, ZIndex(POOL as i32), Visibility::Hidden)).with_child((
            bevy::ui::widget::Text::new(""),
            TextColor(Color::srgb_u8(223, 223, 223)),
            TextLayout::no_wrap(),
            Node { position_type: PositionType::Absolute, ..default() },
        ));
    });
}

// ---------------------------------------------------------------- layout

/// B1074: [`setup`] left the store pages' mod listing to [`prime_mods`].
#[derive(Resource)]
pub(super) struct PrimeMods;

/// B1074: a plain start's mod listing for the store's pages (`mods_screen::prime`): the one [`start_listing`] read,
/// or read here (~50 ms with many mods), in a slice of its own after [`setup`]'s.
pub(super) fn prime_mods(mut commands: Commands, asked: Option<Res<PrimeMods>>, ahead: Option<Res<ListingAhead>>, menu: Option<ResMut<Menu>>) {
    commands.remove_resource::<ListingAhead>();
    let read = ahead.and_then(|a| a.1.lock().unwrap().take());
    if let (Some(_), Some(mut menu)) = (asked, menu) {
        commands.remove_resource::<PrimeMods>();
        match read {
            Some(listing) => mods_screen::prime_with(&mut menu, listing),
            None => mods_screen::prime(&mut menu),
        }
    }
}

/// B1074: whether a fresh menu start primes its store pages after `setup` ([`prime_mods`], from [`start_listing`]'s
/// read-ahead) rather than in it: not when it opens on a screen (`HST_MENU`, which may show those pages at once) or
/// with `HST_TRANSFERS` (test transfers, which the pages show as they prime).
fn prime_later() -> bool {
    std::env::var("HST_MENU").unwrap_or_default().is_empty() && std::env::var_os("HST_TRANSFERS").is_none()
}
