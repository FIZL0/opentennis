//! The menu's own tests.
use super::*;
use Effect::*;

/// B553: back from an online match (`online.rs` `launch`'s way back keeps the menu on its lobby): the menu starts
/// on that lobby with its seats, picks and connection state, not on the home screen or the sample lobby.
/// B795: online, a controller's presses reach only the focused window (two windows on one machine shared one
/// pad, so a guest's □ also switched the host's Singles lobby to doubles); the keyboard, and offline menus, as before.
#[test]
fn online_singles_pad_only_drives_the_focused_window() {
    assert!(!pad_heard(true, true, false), "a pad drove an online window behind another");
    assert!(pad_heard(true, true, true));
    assert!(pad_heard(false, true, false), "the keyboard only reaches the focused window anyway");
    assert!(pad_heard(true, false, false), "offline menus keep taking a pad in the background");
}

#[test]
fn an_online_match_comes_back_to_its_lobby() {
    use crate::net::{Pick, Room, Seat};
    let seats = vec![Some(Seat { peer: "host".into(), pick: Pick::disc(3, 0) }), Some(Seat { peer: "g".into(), pick: Pick::disc(8, 1) })];
    let room = Room { name: "ROOM".into(), seats, names: [("host".into(), "H".into()), ("g".into(), "G".into())].into(), ..Default::default() };
    let mut kept = Menu { screen: Screen::Lobby, sel: 0, ..default() };
    (kept.net.room, kept.net.me, kept.net.status) = (Some(room.clone()), "g".into(), "Back in the lobby.".into());
    let run = |kept: Option<Menu>| {
        let mut app = App::new();
        app.insert_resource(crate::parse(std::iter::once("no-disc.iso".to_string())).args).insert_resource(Roster(Vec::new(), "no-mods".into()));
        if let Some(m) = kept {
            app.insert_resource(Kept(m));
        }
        app.add_systems(Startup, setup);
        app.update();
        app.world_mut().remove_resource::<Menu>().unwrap()
    };
    let m = run(Some(kept.clone()));
    assert_eq!(m.screen, Screen::Lobby);
    assert_eq!((m.net.room.as_ref(), m.net.me.as_str(), m.net.status.as_str()), (Some(&room), "g", "Back in the lobby."));
    assert_eq!((m.seats, m.doubles, m.bots), (kept.seats, kept.doubles, kept.bots), "no sample seats");
    // a local match's way back still lands on the home screen
    kept.screen = Screen::Confirm;
    assert_eq!(run(Some(kept)).screen, Screen::Main);
}

/// B405: the browser's and the iPhone's on-screen pads aren't counted as controllers on the home screen.
#[test]
fn touch_pad_is_no_controller() {
    let names = [Some("Touch controls (STANDARD GAMEPAD)"), Some("Touch controls (iPhone)"), Some("Xbox Controller"), None];
    assert_eq!(controllers(names.into_iter()), 2);
    assert_eq!(controllers(names[..2].iter().copied()), 0);
}

/// Writes into the store the play style and grades of characters uploaded before Browse's card went up with
/// them, as the select works them out (`read_text`), and with `HST_BAKED=<cache/previews/…-rN>` (an
/// `HST_MENU=chars HST_BAKE=all` run over the same mod folders) their costume 0's bake as the listing's picture.
/// Network, writes to the store: `HST_CARDS="<mod dir>@<PR> …"` `HST_TOKEN=<hf-token.txt>` `HST_ISO=<iso>`
/// `tools/check.sh -p hst store_cards -- --ignored`.
#[test]
#[ignore]
fn store_cards() {
    let (Ok(list), Ok(t), Ok(iso)) = (std::env::var("HST_CARDS"), std::env::var("HST_TOKEN"), std::env::var("HST_ISO")) else { return };
    let t = std::fs::read_to_string(t).unwrap();
    let token = t.trim().split_once('\n').unwrap().1.trim();
    let mut iso = Iso::open(&iso).unwrap();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/MENU.BIN").unwrap());
    let grades = hst_data::exe::Menu::new(&cnf, &bin).unwrap().grades();
    let pc = iso.read("PCDATA/PCDATA.XB").unwrap();
    let pc = Archive::parse(&pc).unwrap();
    let csv = pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv")).and_then(|e| pc.read(e).ok()).unwrap();
    let style = styles(&csv);
    let rt = crate::runtime();
    // one commit per pull request, not per mod: the Hub caps commits per repo
    let mut by_pr: std::collections::BTreeMap<u32, Vec<_>> = Default::default();
    for item in list.split_whitespace() {
        let (dir, pr) = item.rsplit_once('@').unwrap();
        let m = crate::mods::read_any(std::path::Path::new(dir)).unwrap();
        let row = crate::mods::tparam(&mut iso, &m).unwrap();
        let (st, g) = (mod_style(&m, &style), mod_grades(&m, &row, &csv, crate::grades::power_gain(&mut iso, &m), &grades));
        let baked = std::env::var("HST_BAKED").ok().map(|b| {
            let name = super::previews::dir_stamp(&m.dir);
            std::fs::read(std::path::Path::new(&b).join(format!("m-{name}-0.png"))).unwrap_or_else(|e| panic!("{}: no bake: {e}", m.id))
        });
        eprintln!("{} style {st} grades {g:?}", m.id);
        by_pr.entry(pr.parse().unwrap()).or_default().push((m.id.clone(), st as u8, g, baked));
    }
    let mut failed = 0;
    for (pr, cards) in by_pr {
        let got = rt.block_on(crate::modstore::put_cards(token, pr, cards));
        failed += got.is_err() as usize;
        eprintln!("PR #{pr}: {got:?}");
    }
    assert_eq!(failed, 0);
}

/// Upload all for mod folders, without the menus (a court or umpire mod; a character's card needs the select's
/// drawing, so upload those in the game). Network, writes to the store: `HST_UPLOAD="<mod dir> …"`
/// `HST_TOKEN=<hf-token.txt>` `HST_ISO=<iso>` `tools/check.sh -p hst store_upload -- --ignored`.
#[test]
#[ignore]
fn store_upload() {
    let (Ok(list), Ok(t), Ok(iso)) = (std::env::var("HST_UPLOAD"), std::env::var("HST_TOKEN"), std::env::var("HST_ISO")) else { return };
    let t = std::fs::read_to_string(t).unwrap();
    let (name, token) = t.trim().split_once('\n').unwrap();
    let ups: Vec<_> = list.split_whitespace().map(|d| (crate::mods::read_any(std::path::Path::new(d)).unwrap(), None, None)).collect();
    let mut left = ups.len();
    crate::modstore::publish(ups, name.trim().into(), token.trim().into(), iso);
    let mut failed = 0;
    while left > 0 {
        std::thread::sleep(std::time::Duration::from_millis(200));
        for e in crate::modstore::take() {
            if let crate::modstore::Event::Upload(dir, up) = e {
                if matches!(up, crate::modstore::Up::Queued | crate::modstore::Up::Uploading) {
                    continue;
                }
                failed += matches!(up, crate::modstore::Up::Failed(_)) as usize;
                eprintln!("{}: {up:?}", dir.display());
                left -= 1;
            }
        }
    }
    assert_eq!(failed, 0);
}

/// B243: a locked row under the hand stays a dim grey pill, never the chosen row's gold; it can still be tapped.
#[test]
fn locked_rows_greyed() {
    let t = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let gold = |sel| {
        let mut d = Draw { out: Vec::new(), text: &t, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
        d.rows_locked(&["a".into(), "b".into()], sel, 0.0, 0.0, 100.0, 0.0, 40.0, |i| i == 1);
        assert_eq!(d.hits.len(), 2);
        d.out.iter().any(|q| q.rgb == [128.0, 110.0, 40.0])
    };
    assert!(gold(0) && !gold(1));
}

/// A 2160-pixel-high view: a box's middle and bottom slices on the 3P row meet on a half pixel (238 units); snapped,
/// the middle slice ends on the pixel the bottom one starts on, so no seam shows the team box through the row.
#[test]
fn abutting_quads_share_a_pixel() {
    let pct = |y: f32| y / 4.48;
    let (p, y) = (2160.0, 216.0);
    let (mid, bottom) = (snap(pct(y + 12.0), pct(10.0), p), snap(pct(y + 22.0), pct(12.0), p));
    let px = |e: f32| e / 100.0 * p;
    assert_eq!(px(mid.0 + mid.1).round(), px(bottom.0).round());
    assert!((px(mid.0 + mid.1) - px(mid.0 + mid.1).round()).abs() < 1e-3, "on a whole pixel");
}

#[test]
fn description_wraps_and_fits() {
    assert_eq!(wrap("a bb ccc dddd", 6), ["a bb", "ccc", "dddd"]);
    assert_eq!(wrap("toolongword x", 4), ["toolongword", "x"]);
    // a short line keeps the cap; a long one wraps to fit the bar, never wider than it
    let (p, l) = fit_lines("Play music in the menus.", 600.0, 30.0, 10.0);
    assert_eq!((p, l.len()), (10.0, 1));
    let long = "Only upload what you have the right to share: you're responsible for it. It goes live for everyone at once. Press again to upload Anya.";
    let (p, l) = fit_lines(long, 600.0, 30.0, 10.0);
    assert!(l.len() >= 2 && l.len() as f32 * 2.0 * p <= 30.0 && l.iter().all(|l| l.chars().count() as f32 * p <= 600.0));
    assert_eq!(l.join(" "), long);
    // flies in from the right edge at 32 a frame, then holds at 16
    assert_eq!([ticker_x_in(0.0, 656.0), ticker_x_in(1.0, 656.0), ticker_x_in(20.0, 656.0), ticker_x_in(1000.0, 656.0)], [656.0, 624.0, 16.0, 16.0]);
}

/// B521: a platform whose glyphs lay out wider than Fira Mono's 0.6 em: the next fit takes them as that wide, so
/// the line wraps or shrinks inside the bar instead of running off its right edge.
#[test]
fn description_grows_to_the_laid_out_size() {
    let long = "Open a lobby for players over the internet or on this network; start when you like: open seats are played by the computer.";
    let mut g = Grow { sent: ("a".into(), Vec2::new(100.0, 20.0)), ..Grow::default() };
    g.measure("b", Vec2::new(300.0, 60.0));
    g.measure("a", Vec2::new(100.0, 20.0));
    assert_eq!((g.w, g.h), (1.0, 1.0), "another text, or as expected: no change");
    g.measure("a", Vec2::new(115.0, 20.0));
    assert!(g.w > 1.15 && g.h == 1.0);
    let (w, h) = (600.0, 30.0);
    let (p, l) = fit_lines(long, w / g.w, h / g.h, 10.0 / g.w);
    let longest = l.iter().map(|l| l.chars().count()).max().unwrap() as f32;
    assert!(longest * p * 1.15 <= w, "at the platform's width it still fits");
    g.measure("a", Vec2::new(105.0, 20.0));
    assert!(g.w > 1.15, "never shrinks back");
}

#[test]
fn bgm_per_screen() {
    let t = [Screen::Press, Screen::Main, Screen::Display, Screen::Controls, Screen::Mode, Screen::Assign, Screen::Chars, Screen::Confirm, Screen::Playing].map(Screen::bgm);
    assert_eq!(t, [Some(0), Some(1), Some(1), Some(1), Some(2), Some(2), Some(2), Some(3), None]);
}

fn press(f: impl FnOnce(&mut Press) -> &mut bool) -> Press {
    let mut p = Press::default();
    *f(&mut p) = true;
    p
}

/// B608: the Safe Area setting reads back from settings.txt; Auto unless set.
#[test]
fn safe_area_saved() {
    assert_eq!(Settings::default().safe_area, super::super::super::widescreen::AUTO_MARGIN);
    for &m in &SAFE_AREAS {
        let s = Settings { graphics: Graphics::LOW, aspect: 0, safe_area: m, ..Settings::default() };
        assert_eq!(Settings::parse(&s.text()).safe_area, m, "{}", safe_area_name(m));
    }
    assert_eq!(SAFE_AREAS.map(safe_area_name)[..4], ["Auto", "None", "1%", "2%"]);
    assert_eq!(Settings::parse("safe_area = 5%\n").safe_area, 10);
    assert_eq!(Settings::parse("safe_area = 13%\n").safe_area, super::super::super::widescreen::AUTO_MARGIN);
}

/// B608: at any Menu Size, the screens drawn on the 640×448 screen grow only until it fills the view; the
/// re-laid-out ones take the size asked for; a phone's Auto is bigger than 100%, a tablet's 100%.
#[test]
fn menu_size_fits_the_view() {
    let wide = 16.0 / 9.0;
    let (s, v) = super::super::super::widescreen::menu_shares(wide, 1.0);
    let whole = 1.0 / s.max(v);
    for screen in [Screen::Press, Screen::Main, Screen::Online, Screen::Lobbies, Screen::Code, Screen::Extras] {
        assert_eq!(fit_scale(screen, wide, 1.5), 1.5);
        assert_eq!(fit_scale(screen, wide, 0.8), 0.8);
    }
    // B616: the select and confirm screens until their cards keep a whole tile row over the strip
    for screen in [Screen::Chars, Screen::Confirm] {
        let k = fit_scale(screen, wide, 1.5);
        assert!(k >= whole && k < 1.5 && confirm::cards_fit(wide, k, screen == Screen::Confirm), "{k}");
        assert_eq!(fit_scale(screen, wide, 1.0), 1.0);
    }
    assert_eq!(fit_scale(Screen::Assign, wide, 1.5), 1.5);
    // a long Settings page scrolls rather than staying at 100%
    for screen in [Screen::Display, Screen::Graphics, Screen::Controls] {
        assert_eq!(fit_scale(screen, wide, 1.5), 1.5, "{screen:?}");
    }
    let auto = Settings::default();
    assert!((auto.menu_scale_on(393.0, true) - 440.0 / 393.0).abs() < 1e-6 && auto.menu_scale_on(320.0, true) == 1.3);
    assert_eq!((auto.menu_scale_on(1024.0, true), auto.menu_scale_on(393.0, false)), (1.0, 1.0));
}

/// B695: the screens drawn on the fixed 640×448 screen re-lay out on the view: at 16:9, 21:9, 4:3 and a phone
/// (either way up) each step of Menu Size from 100% to 150% draws their words bigger on the window, and nothing
/// pinned to the screen's middle leaves the view (the corners' small print, pinned to the window, may shrink to
/// stay clear of the title tab).
#[test]
fn every_menu_grows_with_menu_size() {
    let t = pointer::tests::text_with_mods(3);
    let screens = [Screen::Press, Screen::Main, Screen::Online, Screen::Lobbies, Screen::Code, Screen::Extras];
    // the relay URL's keyboard (a row more) too
    for (screen, url) in screens.into_iter().map(|s| (s, false)).chain([(Screen::Code, true)]) {
        for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 19.5 / 9.0, 9.0 / 19.5] {
            let mut last = 0.0;
            for k in [1.0, 1.1, 1.2, 1.3, 1.4, 1.5] {
                let grid = Grid::fit_at(aspect, k);
                let mut m = Menu { screen, grid, ..Default::default() };
                m.net.url = url;
                let d = drawn(&m, &t, &controls::Bindings::default(), &[], 0, 0.0);
                let [l, top, r, b] = grid.view;
                let slack = 4.0;
                for q in d.out.iter().filter(|q| q.anchor == Anchor::Centre && q.alpha > 0.0) {
                    let [x, y, w, h] = q.dst;
                    assert!(x >= l - slack && x + w <= r + slack && y >= top - slack && y + h <= b + 16.0 + slack, "{screen:?} {aspect} {k}: {:?} {:?} out of {:?}", q.tex, q.dst, grid.view);
                }
                // the words on the buttons, their middle size on the window (the title, which has none: its biggest)
                let on = |q: &&Quad| {
                    let (cx, cy) = (q.dst[0] + q.dst[2] / 2.0, q.dst[1] + q.dst[3] / 2.0);
                    d.hits.iter().any(|h| h.anchor == Anchor::Centre && (h.rect[0]..h.rect[0] + h.rect[2]).contains(&cx) && (h.rect[1]..h.rect[1] + h.rect[3]).contains(&cy))
                };
                let font = || d.out.iter().filter(|q| q.tex == Tex::Font && q.anchor == Anchor::Centre);
                let mut hs: Vec<f32> = font().filter(on).map(|q| q.dst[3]).collect();
                if hs.is_empty() {
                    hs = font().map(|q| q.dst[3]).collect();
                    hs.sort_by(|a, b| b.total_cmp(a));
                    hs.truncate(1);
                }
                hs.sort_by(f32::total_cmp);
                let size = k * hs[hs.len() / 2];
                assert!(size > last * 1.02, "{screen:?} {aspect} {k}: words {size} after {last}");
                last = size;
            }
        }
    }
}

#[test]
fn settings_round_trip() {
    let s = Settings { menu_music: false, graphics: Graphics::LOW, aspect: 3, downloads: 4, updates_always: true, ..Settings::default() };
    assert_eq!(Settings::parse(&s.text()), s);
    // B339: Downloads at Once: Auto (3 on desktop) unless set, at most 8
    assert_eq!((s.downloads_at_once(), Settings::default().downloads_at_once()), (4, 3));
    assert_eq!((Settings::parse("downloads_at_once = 8\n").downloads, Settings::parse("downloads_at_once = 9\n").downloads), (8, 0));
    let d = Graphics::default();
    let base = Settings { aspect: 0, ..Settings::default() };
    assert_eq!(Settings::parse("music = off\nbogus = off\n"), base);
    // a fresh file: menu music on, court music off; an old file's `music` is the match's
    assert_eq!(Settings::parse(""), base);
    assert_eq!(Settings::parse("music = on\n"), Settings { music: true, ..base });
    // B117: an old file's widescreen on is Auto, off 4:3; `aspect` wins
    assert_eq!(Settings::parse("widescreen = on\n").aspect, 0);
    assert_eq!(Settings::parse("widescreen = off\n").aspect, 1);
    assert_eq!(Settings::parse("widescreen = off\naspect = 21:9\n").aspect, 4);
    // Upscaled Downloads follows Upscaled Textures unless it's set itself
    assert!(!Settings::parse("upscaled_textures = off\n").upscaled_downloads);
    assert!(Settings::parse("upscaled_textures = off\nupscaled_downloads = on\n").upscaled_downloads);
    assert_eq!(Settings::parse("menu_music = off\n"), Settings { menu_music: false, ..base });
    assert!(!Settings::default().flags().contains(&"--music".to_string()));
    assert!(!base.flags().contains(&"--music".to_string()));
    assert!(Settings { menu_music: false, music: true, ..base }.flags().contains(&"--music".to_string()));
    // B289: the online mod answer round-trips; an unknown word keeps Ask
    let a = Settings { online_mods: Ask::Never, ..Settings::default() };
    assert_eq!(Settings::parse(&a.text()), a);
    assert_eq!(Settings::parse("online_mods = maybe\n").online_mods, Ask::Each);
    // M20: chat shown unless turned off
    assert!(!Settings::parse("chat = off\n").chat && Settings::parse("").chat);
    // B474: emote voices default on, round-trip off
    let e = Settings::parse("emote_voices = off\n");
    assert!(!e.emote_voices && Settings::parse("").emote_voices && !Settings::parse(&e.text()).emote_voices);
    // added3: the voice language defaults to the disc's, round-trips, and an unknown word is the disc's
    let j = Settings::parse("voice_language = ja\n");
    assert!(j.voice_language == 6 && Settings::parse(&j.text()).voice_language == 6 && Settings::parse("").voice_language == 0);
    assert_eq!(Settings::parse("voice_language = xx\n").voice_language, 0);
    // M175: Rules (the main disc's own by default)
    let r = Settings::parse("rules = jp\n");
    assert!(r.rules == 2 && Settings::parse(&r.text()).rules == 2 && Settings::parse("").rules == 0);
    crate::rules_choice::choose(0);
    // M176: Match Speed (60 Hz by default)
    let m = Settings::parse("match_speed = 50\n");
    assert!(m.match_speed == 50 && Settings::parse(&m.text()).match_speed == 50 && Settings::parse("").match_speed == 60);
    crate::match_speed::choose(60);
    crate::voices::choose(0);
    assert_eq!(Settings::parse("uncapped_fps = off\n").graphics, Graphics { vsync: true, ..d });
    // B754: Uncapped on the Default picture survives the save the pause menu's Settings make (a phone read it back as 60)
    let open = Settings { graphics: Graphics { fps: 0, ..Graphics::DEFAULT }, ..base };
    assert_eq!(Settings::parse(&open.text()).graphics.fps, 0);
    // and every save marks the file as the player's own (a phone reads its Uncapped back only then)
    assert!(crate::graphics::saved_since_phone_60(&open.text()) && crate::graphics::saved_since_phone_60(&Settings::default().text()));
    assert_eq!(s.flags()[..1], ["--fps"]);
    assert_eq!(Settings { upscaled_textures: false, menu_music: false, music: true, upscaled_downloads: false, aspect: 1, ..base }.flags()[..2], ["--no-upscale", "--music"]);
}

#[test]
fn repeat_after_hold() {
    let mut r = Repeat::default();
    let fired: Vec<bool> = (0..60).map(|_| r.step(true, 1.0 / 60.0)).collect();
    // the press, then at 0.4 s and every 0.1 s after
    assert_eq!(fired.iter().filter(|&&f| f).count(), 1 + 6);
    assert!(fired[0] && !fired[1]);
}

fn fake_mod(donor: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: "mods/x".into(),
        id: "x".into(),
        name: "x".into(),
        source: String::new(),
        costumes: vec![],
        donor,
        hand: 1.0,
        base: donor,
        overrides: vec![],
        ai_row: donor,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    }
}

/// B216: 2P a computer player 1P picks for (as an online lobby's), not an open seat's automatic pick.
fn add_com(m: &mut Menu) {
    if m.screen == Screen::Mode {
        m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    }
    assert_eq!(m.screen, Screen::Chars);
    m.bots[1] = true;
}

/// B216 / B258 / B346: a singles match with nobody on 2P: once 1P is ready, 2P's COM card starts on 1P's
/// character (its next free costume); ✕ keeps it, or 1P picks another; ○ (B355) undoes 1P's pick instead of
/// picking for the computer.
#[test]
fn an_open_seat_is_a_com_card() {
    let (ok, back) = (press(|p| &mut p.ok), press(|p| &mut p.back));
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!(m.driven(Dev::Keys), Some(0));
    m.step(Dev::Keys, press(|p| &mut p.right)); // from Random onto Ashley
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(1)));
    assert!(!m.players[1].ready);
    assert_eq!((m.players[1].char(), m.players[1].costume), (0, 1));
    // 1P moves the COM's cursor, then backs out: 1P's own pick is undone, the COM's stays open (B355)
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_ne!(m.players[1].char(), 0);
    m.step(Dev::Keys, back);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    assert!(!m.players[0].ready && !m.players[1].ready && m.open(1));
    // 1P readies again; this time 1P picks the COM's character
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.right));
    let c = m.players[1].char();
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    assert_eq!(m.players[1].char(), c);
    // doubles, two humans: either one can pick each COM card
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.step(Dev::Keys, ok);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(1)), "B572: 1P on 3P's computer while 2P picks");
    m.step(pad, ok);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(2)));
    m.step(pad, ok);
    assert_eq!(m.driven(Dev::Keys), Some(3));
    // ○ on 4P's card: back to 3P's, not a pick for the computer (B355)
    m.step(Dev::Keys, back);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(2)));
    assert!(!m.players[2].ready && !m.players[3].ready);
}

/// B355: on a phone (touch only, the keyboard's device) the title tab's Back after 1P's pick undoes it, never
/// readies the computer's card; a second one leaves the select.
#[test]
fn touch_back_after_1p_picks_undoes_it() {
    let mut m = Menu::default();
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[0].ready && m.driven(Dev::Keys) == Some(1));
    let tab = pointer::press(|k| k.back = true);
    assert!(pointer::tests::hits(&m).0.iter().any(|h| h.act == tab), "the title tab is drawn");
    m.point(Dev::Keys, tab, true);
    assert_eq!(m.screen, Screen::Chars);
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.point(Dev::Keys, tab, true); // concept: off 1P's seat, then out
    m.point(Dev::Keys, tab, true);
    assert_eq!(m.screen, Screen::Main);
}

/// B385: the same with a pad (○) that chose Local: its pick undone, still on the roster with 1P picking; a
/// second ○ leaves for the main menu.
#[test]
fn pad_back_after_1p_picks_undoes_it() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu::default();
    m.step(pad, press(|p| &mut p.ok));
    m.step(pad, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(pad), None, None, None]));
    m.step(pad, press(|p| &mut p.right));
    m.step(pad, press(|p| &mut p.ok));
    assert!(m.players[0].ready && m.driven(pad) == Some(1));
    m.step(pad, press(|p| &mut p.back));
    assert_eq!((m.screen, m.driven(pad)), (Screen::Chars, Some(0)));
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.step(pad, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(pad, press(|p| &mut p.back));
    assert_eq!(m.screen, Screen::Main);
}

/// B388: 1P's pad unplugged on the select: the keyboard takes 1P over (from its 2P seat, which the pad gets back)
/// and backs out; with 1P's pad still in, the keyboard keeps its own seat.
#[test]
fn keyboard_takes_over_a_lost_1p() {
    let [a, b] = [9, 10].map(|n| Entity::from_raw_u32(n).unwrap());
    let pad = Dev::Pad(a);
    let mut m = Menu::default();
    m.step(pad, press(|p| &mut p.ok));
    m.step(pad, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!(m.seats[0], Some(pad));
    m.takes_lost_1p(Dev::Keys, &[a]);
    assert_eq!(m.seats[0], Some(pad), "1P's pad is in");
    m.takes_lost_1p(Dev::Keys, &[]);
    assert_eq!(m.seats, [Some(Dev::Keys), None, None, None]);
    m.step(Dev::Keys, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!(m.screen, Screen::Main);
    // the keyboard seated as 2P trades seats; a seated pad never takes 1P, a spare one does
    m.seats = [Some(pad), Some(Dev::Keys), Some(Dev::Pad(b)), None];
    m.takes_lost_1p(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[0], Some(pad));
    m.takes_lost_1p(Dev::Keys, &[b]);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pad), Some(Dev::Pad(b)), None]);
    m.seats = [Some(pad), None, None, None];
    m.takes_lost_1p(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[0], Some(Dev::Pad(b)));
}

#[test]
fn locked_costumes_and_match_order() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu::default();
    let ok = press(|p| &mut p.ok);
    m.step(Dev::Keys, ok); // Local: straight to the roster (B331)
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    m.step(pad, ok); // the pad joins as 2P
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(pad), None, None]));
    // B361: a third device makes it doubles (the pad 1P's partner, the new one across the net); leaving keeps it
    // doubles
    let pad2 = Dev::Pad(Entity::from_raw_u32(11).unwrap());
    m.step(pad2, ok);
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pad), Some(pad2), None]));
    m.step(pad2, press(|p| &mut p.back));
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pad), None, None]));
    // doubles with the pad as 1P's partner (a paused match's seats); B216: a computer player 1P picks for on 3P;
    // 4P stays open (its automatic pick)
    m.doubles = true;
    m.bots[2] = true;
    // B346: both from Random onto Ashley
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(pad, press(|p| &mut p.right));
    // B66: both on Ashley costume 1: 1P locks it in, 2P moves on to costume 2; leaving Ashley and coming back
    // lands on costume 2 again, and L1 / R1 pass costume 1
    m.step(Dev::Keys, ok);
    assert!(m.players[0].ready && !m.blocked(1));
    assert_eq!(m.players[1].costume, 1);
    m.step(pad, press(|p| &mut p.down));
    assert_eq!((m.players[1].char(), m.players[1].costume), (4, 0));
    m.step(pad, press(|p| &mut p.up));
    assert_eq!((m.players[1].char(), m.players[1].costume), (0, 1));
    m.step(pad, press(|p| &mut p.prev));
    assert_eq!(m.players[1].costume, COSTUMES - 1);
    m.step(pad, press(|p| &mut p.next));
    assert_eq!(m.players[1].costume, 1, "10 → 2, past 1");
    m.step(pad, ok);
    assert!(m.players[1].ready);
    // 1P now picks the computer's 3P: Cody; the open 4P starts on Cody too (B346), his next free costume
    assert_eq!(m.driven(Dev::Keys), Some(2));
    // (from Jun, ← onto Cody)
    m.players[2].cursor = GRID.iter().position(|g| g.0 == 2).unwrap();
    m.step(Dev::Keys, press(|p| &mut p.left));
    m.step(Dev::Keys, ok);
    // B258: then the open 4P's COM card
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[Entity::from_raw_u32(3).unwrap(), Entity::from_raw_u32(9).unwrap()]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    // match order: 1P, 3P, 2P, 4P
    assert_eq!(flag("--chars"), "0,1,0,1");
    assert_eq!(flag("--outfits"), "0,0,1,1");
    assert_eq!(flag("--pads"), "k,1,-,-");
    assert_eq!((flag("--sets"), flag("--games")), ("1".into(), "4".into()));
    assert!(flag("--umpire").parse::<usize>().unwrap() < UMPIRES, "B191: Random by default, thrown at Start");
    assert!(!a.contains(&"--singles".to_string()));
    // B66: a character with no free costume is passed over by left/right/up/down (one-costume mods, 4 a row:
    // 1 and 4 taken), never stopped on
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..9).map(one).collect(), seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players = [Player { modded: true, ..default() }; 4];
    for (q, i) in [(1, 1), (2, 4)] {
        (m.players[q].pick, m.players[q].ready) = (i, true);
    }
    let go = |m: &mut Menu, f: fn(&mut Press) -> &mut bool| {
        m.step(Dev::Keys, press(f));
        m.cell(0)
    };
    // B382: the one grid (8 a row here): the mods' section under Hot Shots Tennis' two rows
    m.grid = Grid::fit(4.0 / 3.0);
    while m.columns().cols < 8 {
        m.grid.view[2] += 1.0;
    }
    assert_eq!(m.columns().cols, 8);
    assert_eq!(go(&mut m, |p| &mut p.right), Some(Who::Mod(2)));
    assert_eq!(go(&mut m, |p| &mut p.left), Some(Who::Mod(0)));
    assert_eq!(go(&mut m, |p| &mut p.left), Some(Who::Mod(0)), "the row's start");
    assert_eq!(go(&mut m, |p| &mut p.down), Some(Who::Mod(8)));
    assert_eq!(go(&mut m, |p| &mut p.down), Some(Who::Mod(8)), "the grid's end");
    assert_eq!(go(&mut m, |p| &mut p.up), Some(Who::Mod(0)));
    assert_eq!(go(&mut m, |p| &mut p.up), Some(Who::Disc(GRID[7].0)), "↑ over the heading");
    assert_eq!(go(&mut m, |p| &mut p.up), None, "the Random card");
}

/// F6: a computer player on Random: L1 / R1 pick a costume (Costume ? first, then 1 …); readied, only the character
/// is drawn and the costume kept (a one-costume mod its one); with none picked the costume is drawn too.
#[test]
fn a_com_on_random_keeps_its_picked_costume() {
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ..fake_mod(i) };
    let fresh = || {
        let mut m = Menu { screen: Screen::Chars, mods: (0..3).map(one).collect(), seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
        m.players[0].cursor = 3;
        m.step(Dev::Keys, press(|p| &mut p.ok));
        assert_eq!(m.driven(Dev::Keys), Some(1));
        m.players[1].random = true;
        m
    };
    let mut m = fresh();
    assert_eq!(m.costume_shown(1), None, "Costume ?");
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.costume_shown(1), Some(1), "Costume 2");
    m.step(Dev::Keys, press(|p| &mut p.prev));
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.costume_shown(1), None, "back to Costume ?");
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.costume_shown(1), Some(COSTUMES - 1), "round the other way");
    m.players[1].random_costume = Some(1);
    let mut chars = std::collections::HashSet::new();
    for seed in 0..400u64 {
        let (w, c) = m.draw(1, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)).unwrap();
        assert_eq!(c, if matches!(w, Who::Mod(_)) { 0 } else { 1 }, "{w:?}");
        chars.insert(w);
    }
    assert!(chars.len() > 10, "the character is still drawn: {chars:?}");
    assert!(m.roll_random(1));
    assert!(m.players[1].costume <= 1 && m.players[1].random);
    // none picked: the costumes are drawn as before
    let m = fresh();
    let drawn: std::collections::HashSet<usize> = (0..400u64).filter_map(|s| m.draw(1, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).map(|d| d.1).collect();
    assert!(drawn.len() > 3, "{drawn:?}");
    // a human on Random: L1 / R1 don't pick a costume for the draw
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].random = true;
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!((m.players[0].random_costume, m.random_costume(0)), (None, None));
}

/// B269: with 3 computer players added in doubles, 1P picking Random leaves each next COM's cursor on Random, so
/// ✕ ✕ ✕ gives them all Random; a character carries over too (on its next free costume).
#[test]
fn the_next_com_starts_on_the_last_pick() {
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert!(m.players[0].random);
    for q in 1..4 {
        m.step(Dev::Keys, ok);
        assert_eq!(m.driven(Dev::Keys), Some(q));
        assert!(m.players[q].random && !m.players[q].ready, "COM {q} on Random");
    }
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    assert!(m.players.iter().all(|p| p.random && p.ready));
    // a character: the next COM lands on it, on the costume after the taken one
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.players[0].cursor = 3;
    m.step(Dev::Keys, ok);
    assert_eq!((m.players[1].cursor, m.players[1].random, m.players[1].costume), (3, false, 1));
    m.step(Dev::Keys, ok);
    assert_eq!((m.players[2].cursor, m.players[2].costume), (3, 2));
    // a one-costume mod: the next COM can't have it, so its cursor moves on to the next character
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..3).map(one).collect(), seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.players[0] = Player { modded: true, pick: 1, random: false, ..default() };
    m.step(Dev::Keys, ok);
    assert_eq!(m.cell(1), Some(Who::Mod(2)));
}

/// Singles ↔ Doubles while a ready 1P picks for a computer player: the card it drives after the swap carries that
/// pick (doubles' partner → singles' opponent, and back).
#[test]
fn swap_keeps_the_computer_pick_being_made() {
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].ready = true;
    m.players[1] = Player { cursor: 4, costume: 1, ..Player::fresh() };
    m.players[1].random = false;
    assert_eq!(m.driven(Dev::Keys), Some(1));
    let pick = m.cell(1);
    m.swap_mode(true);
    assert!(!m.doubles);
    assert_eq!((m.driven(Dev::Keys), m.cell(1)), (Some(1), pick), "singles' opponent");
    m.swap_mode(true);
    assert_eq!((m.driven(Dev::Keys), m.cell(1)), (Some(1), pick), "doubles' partner");
}

/// B572: a ready human picks for the computer players while another human is still choosing: 1P readies, then
/// readies 3P's computer while 2P is on the grid; 2P's pick doesn't reset it, and 2P then picks for 4P. ○ while
/// picking for a computer undoes a computer's pick or the driver's own, never the other human's.
#[test]
fn bots_pick_while_another_human_chooses() {
    let ok = press(|p| &mut p.ok);
    let back = press(|p| &mut p.back);
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], bots: [false, false, true, true], ..default() };
    m.players[0].cursor = 3;
    m.step(Dev::Keys, ok);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(1)), "1P on 3P's computer, 2P still on its own");
    assert_eq!((m.players[2].cursor, m.players[2].costume), (3, 1), "3P carried 1P's pick");
    // ○ on 3P's card with no computer ready: 1P's own pick, not 2P's
    m.step(Dev::Keys, back);
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.right));
    let cursor = m.players[2].cursor;
    m.step(Dev::Keys, ok);
    assert!(m.players[2].ready, "3P's computer ready before 2P picked");
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, press(|p| &mut p.right));
    let four = m.players[3];
    // 2P readies: 4P's card (1P's, mid-pick) stays as it is, 2P picks for it too
    m.step(pad, ok);
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!((m.players[3].cursor, m.players[3].random, m.players[3].costume), (four.cursor, four.random, four.costume));
    assert_eq!(m.driven(pad), Some(3));
    // ○ from 2P: the computer's pick (3P), not 1P's or 2P's
    m.step(pad, back);
    assert!(m.players[0].ready && m.players[1].ready && !m.players[2].ready);
    assert_eq!(m.players[2].cursor, cursor);
    m.step(pad, ok);
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
}

/// B346: a local select opens with 1P on the Random card (not Ashley); in doubles the open seats' COM cards then
/// take the character 1P readied on, each on its next free costume, not the next character.
#[test]
fn select_opens_on_random_and_coms_keep_the_character() {
    let ok = press(|p| &mut p.ok);
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.local_start(Dev::Keys, &mut out);
    assert_eq!((m.screen, m.doubles), (Screen::Chars, false));
    // three COM cards (B361: a local roster is doubles only from a third device; the COM cards work alike)
    m.doubles = true;
    assert!(m.players.iter().all(|p| p.random && !p.ready), "every cursor on Random");
    assert_eq!(m.cell(0), None);
    m.step(Dev::Keys, press(|p| &mut p.right));
    let ch = m.players[0].char();
    m.step(Dev::Keys, ok);
    for q in 1..4 {
        assert!(m.open(q) && m.driven(Dev::Keys) == Some(q));
        assert_eq!((m.players[q].char(), m.players[q].random, m.players[q].costume), (ch, false, q), "COM {q}");
        m.step(Dev::Keys, ok);
    }
    assert_eq!(m.screen, Screen::Confirm);
}

/// B217: Random locked in many times lands on disc characters (a costume pack's costumes too), custom ones and
/// their costumes beyond the first, never on a costume someone's ready on; picking again goes back to the ? card; a computer's
/// Random draws the same way.
#[test]
fn random_card_draws_disc_and_mods() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let three = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["a".into(), "b".into(), "c".into()], ..fake_mod(i) };
    let pack = crate::mods::Mod { id: "pack".into(), costumes: vec!["a".into(), "b".into()], costume_of: Some(0), ..fake_mod(0) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: vec![three(1), three(2), pack], seats: [Some(Dev::Keys), Some(pad), None, None], bots: [false, false, true, true], ..default() };
    // B216: 3P and 4P are added computer players (a seat with nobody would be filled at Start)
    // taken: 2P ready on Jun's costume 4, the computer's 3P on the first mod's costume 2
    m.players[1] = Player { cursor: GRID.iter().position(|g| g.0 == 2).unwrap(), costume: 3, ready: true, ..default() };
    m.players[2] = Player { modded: true, pick: 0, costume: 1, ready: true, ..default() };
    let taken = [(Who::Disc(2), 3), (Who::Mod(0), 1)];
    // B296: ← from the first character reaches the Random card, the roster's first cell
    m.players[0].cursor = 0;
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert!(m.players[0].random);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..3000 {
        m.step(Dev::Keys, press(|p| &mut p.ok));
        assert!(m.players[0].ready);
        let pick = m.pick(0);
        assert!(!taken.contains(&pick), "{pick:?} is taken");
        seen.insert(pick);
        // ○'s picking again (here 1P's ○ would go to the computers', the humans all ready)
        m.unready(0);
        assert!(m.players[0].random);
    }
    assert!(seen.iter().any(|&(w, c)| matches!(w, Who::Disc(_)) && c > 0), "disc costumes beyond the first");
    assert!(seen.contains(&(Who::Mod(2), 1)), "the costume pack's");
    assert!(seen.contains(&(Who::Mod(1), 2)) && seen.contains(&(Who::Mod(0), 2)), "custom characters' costumes");
    assert_eq!(seen.len(), 14 * 10 + 2 + 3 + 3 - taken.len(), "every open pick comes up");
    // the computer's 4P on Random, driven by 1P once the humans are ready
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.players[3].random = true;
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[3].ready && m.screen == Screen::Confirm);
    let picks: Vec<_> = (0..4).map(|p| m.pick(p)).collect();
    assert!((0..4).all(|p| (0..4).all(|q| p == q || picks[p] != picks[q])), "{picks:?}");
}

/// Concept: the local select is one screen: 1P, ready, goes down to the strip while the other still picks; Start
/// waits for every card; N / Start names (ready too), never starts; a tap on the strip takes it for that device.
#[test]
fn local_strip_while_others_pick() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    let (ok, down) = (press(|p| &mut p.ok), press(|p| &mut p.down));
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, down);
    assert_eq!((m.screen, m.sel), (Screen::Confirm, 1));
    m.step(Dev::Keys, ok);
    assert_eq!(m.picking, Some(m.court));
    m.step(Dev::Keys, ok);
    m.sel = 0;
    assert_eq!(m.step(Dev::Keys, ok), [Sound(1)], "2P still picking");
    assert!(!m.step(Dev::Keys, press(|p| &mut p.name)).contains(&Launch));
    assert!(m.naming(0), "1P names, ready");
    m.names.open = default();
    m.step(pad, ok);
    assert!(m.players[1].ready && m.screen == Screen::Confirm);
    assert_eq!(m.step(Dev::Keys, ok), [Sound(2), Launch]);
    // the pad's tap on the strip on the cards: it drives the picker
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.point(pad, pointer::Act::Row(4, pointer::OK), true);
    assert_eq!((m.screen, m.sel, m.picking.is_some(), m.foot), (Screen::Confirm, 4, true, Some(pad)));
}

/// A pad taking the computer player 1P was picking for (after 1P readied on Random): 1P moves on to the next
/// computer player on Random too, not its automatic pick.
#[test]
fn a_join_carries_the_pick_to_the_next_computer() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].random = true;
    let ok = press(|p| &mut p.ok);
    m.step(Dev::Keys, ok);
    assert!(m.driven(Dev::Keys) == Some(1) && m.players[1].random);
    m.step(pad, ok);
    assert_eq!(m.seats[1], Some(pad));
    assert!(m.players[1].random, "the pad keeps the computer's Random");
    assert_eq!(m.driven(Dev::Keys), Some(2));
    assert!(m.players[2].random, "1P's next computer is on Random");
}

/// 1P and a pad that joined both ready, then 1P readies the first computer player on Random: the next one starts
/// on Random too, though the pad moved on to it at the same press (it was not picking for it before).
#[test]
fn both_ready_the_next_computer_keeps_the_last_pick() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    let ok = press(|p| &mut p.ok);
    m.step(pad, ok);
    m.players[0].random = true;
    m.step(Dev::Keys, ok);
    m.step(pad, ok);
    let q = m.driven(Dev::Keys).unwrap();
    assert!(m.seats[q].is_none() && m.players[q].random, "1P's computer starts on its Random");
    m.step(Dev::Keys, ok);
    let r = m.driven(Dev::Keys).unwrap();
    assert!(r != q && m.seats[r].is_none());
    assert!(m.players[r].random, "the next computer is on Random, not its automatic pick");
}

/// Concept: a pad joins while 1P has the strip; 1P's ○ then empties its seat (the pad stays 2P), and the next ✕
/// takes 1P; alone with nobody seated, ○ leaves the screen.
#[test]
fn local_join_on_the_strip_and_1p_leaves() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..default() };
    let (ok, back) = (press(|p| &mut p.ok), press(|p| &mut p.back));
    m.step(Dev::Keys, ok);
    (m.screen, m.sel) = (Screen::Confirm, 1); // 1P on the strip
    m.step(pad, ok);
    assert_eq!(m.seats[1], Some(pad), "joined on the strip");
    m.step(Dev::Keys, back); // off the strip
    m.step(Dev::Keys, back); // unready
    m.step(Dev::Keys, back);
    assert_eq!((&m.seats[..2], m.screen), (&[Some(Dev::Open), Some(pad)][..], Screen::Chars));
    m.step(pad, back);
    m.step(Dev::Keys, ok);
    assert_eq!((&m.seats[..2], m.p1), (&[Some(Dev::Keys), None][..], Some(Dev::Keys)), "the next ✕ is 1P");
    m.step(Dev::Keys, back);
    assert_eq!(m.screen, Screen::Chars, "seat emptied");
    m.step(Dev::Keys, back);
    assert_eq!(m.screen, Screen::Main);
}

/// Back while a launch waits on the picks' faces calls it off: back on the confirm screen, nothing launched.
#[test]
fn back_calls_off_a_waiting_launch() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    assert!(m.step(Dev::Keys, press(|p| &mut p.ok)).contains(&Effect::Launch));
    assert_eq!(m.screen, Screen::Playing);
    assert!(!m.step(Dev::Keys, press(|p| &mut p.back)).contains(&Effect::Launch));
    assert_eq!(m.screen, Screen::Confirm);
}

/// B297: Start puts a Rematch card at the top of the main menu; it launches the same match flags, Local takes it
/// off again, and Back from Local lands on the Local row.
#[test]
fn rematch_replays_the_setup() {
    // a fixed umpire: Random (B191's default) draws again for the rematch
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 3, umpire: 2, ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    assert!(!m.main_rows().contains(&home::Row::Rematch));
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2), Effect::Launch]);
    let first = m.args(&[]);
    (m.screen, m.sel) = (Screen::Main, 0);
    assert_eq!(m.main_rows()[0], home::Row::Rematch);
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2), Effect::Launch]);
    assert_eq!((m.screen, m.args(&[])), (Screen::Playing, first));
    (m.screen, m.sel) = (Screen::Main, m.main_at(home::Row::Local));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    m.step(Dev::Keys, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.sel, m.rematch), (Screen::Main, 0, false));
    assert_eq!(m.main_rows()[0], home::Row::Local);
}

#[test]
fn random_court_and_umpire() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 0, ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    let (right, ok) = (press(|p| &mut p.right), press(|p| &mut p.ok));
    m.sel = 1;
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.left)); // court 0, the strip's first after Random
    m.step(Dev::Keys, ok);
    assert_eq!(m.court, COURTS);
    m.sel = 4;
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, right); // B191: Random by default (the strip's first) → umpire 0
    assert_eq!(m.step(Dev::Keys, ok), [Sound(2), SaveSettings]);
    assert_eq!((m.umpire, Settings::parse(&m.settings.text()).umpire), (0, 0), "the pick is saved");
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.left)); // umpire 0 → Random
    m.step(Dev::Keys, ok);
    assert_eq!(m.umpire as usize, UMPIRES);
    assert_eq!(Settings::parse(&m.settings.text()).umpire as usize, UMPIRES);
    // an older settings.txt (no umpire line) or an unknown value: Random
    for t in ["", "umpire = 9\n", "umpire = lily\n"] {
        assert_eq!(Settings::parse(t).umpire as usize, UMPIRES, "{t:?}");
    }
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        (m.screen, m.sel) = (Screen::Confirm, 0);
        m.step(Dev::Keys, press(|p| &mut p.ok));
        let a = m.args(&[]);
        let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].parse::<usize>().unwrap();
        assert!((1..=COURTS).contains(&flag("--court")) && flag("--umpire") < UMPIRES);
        seen.insert((flag("--court"), flag("--umpire")));
    }
    assert!(seen.len() > 20, "the dice should vary: {seen:?}");
    // the pick stays Random for the next match
    assert_eq!((m.court, m.umpire as usize), (COURTS, UMPIRES));
}

/// B371 / B375: Start (keyboard N) on the select opens the device's own seat's name picker; a pad's Start is ✕ too,
/// but there it doesn't ready the pick.
#[test]
fn start_opens_the_name_picker_on_the_select() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players[0].cursor = 6;
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert!(m.naming(0) && !m.naming(1), "Start names the device's own player");
    m.step(pad, Press { ok: true, name: true, ..default() });
    assert!(m.naming(1) && !m.players[1].ready);
}

/// B64: ✕ on Select Court / Select Umpire opens its picker; B257: ←→↑↓ walk the court grid (three to a row, no wrap),
/// ←→ the umpire cards; ○ puts the value back.
#[test]
fn court_and_umpire_pickers() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 0, umpire: 0, ..default() };
    let [down, left, right, ok, back] = [press(|p| &mut p.down), press(|p| &mut p.left), press(|p| &mut p.right), press(|p| &mut p.ok), press(|p| &mut p.back)];
    m.sel = 1;
    assert_eq!(m.court, 0);
    m.step(Dev::Keys, ok);
    let walk: Vec<usize> = [right, right, down, left, left, left, right].iter().map(|&k| (m.step(Dev::Keys, k), m.court).1).collect();
    // the strip: Random, then the original's 0 3 5 1 7 8 10 9 2 6 4; ↑↓ do nothing, the ends stop
    assert_eq!(walk, [3, 5, 5, 3, 0, COURTS, 0]);
    for _ in 0..12 {
        m.step(Dev::Keys, right);
    }
    assert_eq!(m.court, 4);
    m.step(Dev::Keys, back);
    assert_eq!((m.court, m.picking, m.screen), (0, None, Screen::Confirm));
    // B449: → from the court's cell is the umpire's
    m.step(Dev::Keys, right);
    assert_eq!(m.sel, 4);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, left);
    assert_eq!(m.step(Dev::Keys, left), []); // the umpire cards don't wrap: Random first
    assert_eq!(m.umpire as usize, UMPIRES);
    // Preview Voice: not for Random; one of the picked umpire's lines in turn
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), []);
    for _ in 0..9 {
        m.step(Dev::Keys, right);
    }
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), [Hear(4, CALLS[0].0, CALLS[0].1)]);
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), [Hear(4, CALLS[1].0, CALLS[1].1)]);
    m.step(Dev::Keys, ok);
    assert_eq!((m.umpire, m.picking), (4, None));
}

/// B212: Sets and Games are picked like the court and umpire: ←→ on the unpicked row do nothing, ✕ picks the pill,
/// ←→ step it and stop at the ends (the original's 1/3/5 and 2/4/6), ✕ keeps, ○ puts back; a tap picks it too,
/// its thirds step it and keep it, a tap off puts it back.
#[test]
fn markers_toggle_reaches_the_match() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], sel: MARKS_ROW, ..default() };
    let off = |m: &Menu| m.args(&[]).contains(&"--no-shot-markers".to_string());
    assert!(!off(&m));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(off(&m) && m.picking.is_none());
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(!off(&m));
}

#[test]
fn sets_and_games_pickers() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], sel: 2, sets: 0, games: 4, ..default() };
    let [left, right, ok, back] = [press(|p| &mut p.left), press(|p| &mut p.right), press(|p| &mut p.ok), press(|p| &mut p.back)];
    assert_eq!((m.sets, m.picking), (0, None));
    m.step(Dev::Keys, ok);
    assert_eq!(m.picking, Some(0));
    assert_eq!(m.step(Dev::Keys, left), [], "1 set is the end");
    let walk: Vec<usize> = (0..3).map(|_| (m.step(Dev::Keys, right), m.sets).1).collect();
    assert_eq!(walk, [1, 2, 2]);
    m.step(Dev::Keys, ok);
    assert_eq!((m.sets, m.picking, m.screen), (2, None, Screen::Confirm));
    // B449: → from Sets is Games (the strip's next cell)
    m.step(Dev::Keys, right);
    assert_eq!(m.sel, 3);
    m.step(Dev::Keys, ok);
    let walk: Vec<i32> = (0..3).map(|_| (m.step(Dev::Keys, right), m.games).1).collect();
    assert_eq!(walk, [6, 6, 6]);
    let walk: Vec<i32> = (0..3).map(|_| (m.step(Dev::Keys, left), m.games).1).collect();
    assert_eq!(walk, [4, 2, 2]);
    m.step(Dev::Keys, back);
    assert_eq!((m.games, m.picking, m.screen), (4, None, Screen::Confirm));
    // pointer: a tap on Sets picks it, its left third steps down, a tap off puts it back; the middle keeps
    let act = |m: &Menu, x: f32| {
        let [rx, ry, rw, rh] = confirm::rects(m)[2];
        pointer::tests::act_at(m, rx + rw * x, ry + rh / 2.0)
    };
    let tap = |m: &mut Menu, x: f32| {
        let a = act(m, x).unwrap_or(pointer::press(|k| k.back = true));
        m.point(Dev::Keys, a, true)
    };
    tap(&mut m, 0.1);
    assert_eq!((m.sel, m.picking, m.sets), (2, Some(2), 2), "the first tap only picks it");
    tap(&mut m, 0.1);
    assert_eq!(m.sets, 1);
    tap(&mut m, 2.0); // off the pill
    assert_eq!((m.sets, m.picking), (2, None));
    tap(&mut m, 0.5);
    tap(&mut m, 0.1);
    tap(&mut m, 0.5);
    assert_eq!((m.sets, m.picking), (1, None));
}

#[test]
fn a_dropped_device_frees_its_seat() {
    let [pa, pb] = [5, 6].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.step(pa, ok);
    m.step(pb, ok);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pa), Some(pb), None]);
    // B238: the ✕ on 2P (tapped, played as 1P's device): its seat is free, another device joins it
    m.point(Dev::Keys, pointer::Act::Drop(1), true);
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(pb), None]);
    m.step(pa, ok);
    assert_eq!(m.seats[1], Some(pa));
    // on the local roster (B331): back to the computer, the next device's ✕ takes it
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert_eq!(m.screen, Screen::Chars);
    m.step(pb, ok);
    assert!(m.players[2].ready);
    m.step(pb, press(|p| &mut p.back)); // ready → picking again
    m.step(pb, press(|p| &mut p.back)); // ○ off its seat
    // down to two devices the roster stays doubles: pb's seat goes back to the computer
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pa), None, None]));
    assert!(!m.players[2].ready);
    assert_eq!(m.driven(pb), None);
    m.step(pb, ok); // back into the free seat
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pa), Some(pb), None]));
    m.point(Dev::Keys, pointer::Act::Drop(1), true);
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), None, Some(pb), None]));
    m.step(pb, ok); // seated already: readies its own, doesn't take a seat
    assert!(m.players[2].ready);
    // concept: 1P's ○ empties its seat, the others keep theirs
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(Dev::Open), None, Some(pb), None]));
}

/// The keyboard (and the mouse, its pointer) takes 1P over from a pad, and the free seat 1P's focus or the mouse
/// is on, not only the first free one; a driver that gave up its seat takes a free one back.
#[test]
fn the_keyboard_takes_1p_or_the_focused_free_seat() {
    let [pa, pb] = [5, 6].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(pa), Some(pb), None, None], ..default() };
    m.step(Dev::Keys, ok); // focus on 1P: the keyboard takes it, the pad goes to the first free seat
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pb), Some(pa), None]);
    assert_eq!(m.lead(), Some(Dev::Keys));
    // pb taken off 2P
    m.sel = 1;
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(pa), None]);
    // a pad drives again: the mouse hovers 4P and clicks, the keyboard sits there (not on the first free, 2P)
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(pa), None, Some(pb), None], ..default() };
    m.point(pa, pointer::Act::Row(3, Press::default()), true);
    assert_eq!(m.seats, [Some(pa), None, Some(pb), Some(Dev::Keys)]);
    // 1P's focus on 2P, the keyboard's Enter moves it there
    m.sel = 1;
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(pa), Some(Dev::Keys), Some(pb), None]);
    // the driver moved itself off and was taken off: its ✕ on a free seat sits it back down
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(Dev::Keys), Some(pa), None, None], ..default() };
    m.step(Dev::Keys, ok); // pick up
    m.step(Dev::Keys, press(|p| &mut p.right)); // carry to 2P (pa up to 1P), the keyboard still drives
    m.step(Dev::Keys, ok); // put down
    m.step(Dev::Keys, press(|p| &mut p.page)); // take itself off 2P
    assert_eq!((m.seats, m.lead()), ([Some(pa), None, None, None], Some(Dev::Keys)));
    m.sel = 2;
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(pa), None, Some(Dev::Keys), None]);
}

#[test]
fn dropping_1p_moves_the_next_device_up() {
    let pa = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    let mut m = Menu { screen: Screen::Assign, seats: [Some(Dev::Keys), None, None, None], ..default() };
    // alone too: 1P's seat waits for another controller, the keyboard still driving; the pad's ✕ takes it over
    assert!(m.point(Dev::Keys, pointer::Act::Drop(0), true).contains(&Effect::Sound(1)));
    assert_eq!((m.seats[0], m.lead()), (None, Some(Dev::Keys)));
    m.step(pa, press(|p| &mut p.ok));
    assert_eq!((m.seats, m.lead(), m.p1), ([Some(pa), None, None, None], Some(pa), Some(pa)));
    m.sel = 1;
    m.step(Dev::Keys, press(|p| &mut p.ok)); // the keyboard rejoins as 2P (1P's focus on it)
    m.sel = 0;
    assert_eq!(m.seats[..2], [Some(pa), Some(Dev::Keys)]);
    // 1P (now the pad) focuses 2P and swaps it back up; B437: the pad drives on, its move pending
    m.step(pa, press(|p| &mut p.right));
    m.step(pa, press(|p| &mut p.ok));
    m.step(pa, press(|p| &mut p.left));
    assert_eq!((&m.seats[..2], m.sel, m.lead(), m.lead_pending()), (&[Some(Dev::Keys), Some(pa)][..], 0, Some(pa), Some(Some(1))));
    // user 2026-10-21: the keyboard, moved onto 1P, takes the screen at its first press; its Start leaves
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!((m.lead(), m.lead_pending()), (Some(Dev::Keys), None));
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert_eq!((m.screen, m.lead()), (Screen::Chars, Some(Dev::Keys)));
    assert!(m.droppable(0)); // concept: the select's 1P may leave its seat
}

#[test]
fn an_unseated_keyboard_backs_out_of_the_local_roster() {
    // the pads seated may be unplugged: the keyboard's Esc still leaves
    let pa = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(pa), None, None, None], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.seats), (Screen::Main, [None; 4]));
}

#[test]
fn keyboard_p1_ignores_other_pads_in_the_menus() {
    let pad = Dev::Pad(Entity::from_raw_u32(3).unwrap());
    let mut m = Menu { screen: Screen::Press, ..default() };
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.screen = Screen::Main;
    // the pad neither moves the main menu nor picks its row
    m.step(pad, press(|p| &mut p.down));
    assert_eq!(m.sel, 0);
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!(m.screen, Screen::Main);
    // the keyboard starts Local as 1P; on the select the pad still joins as 2P
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!((m.screen, m.seats[0]), (Screen::Chars, Some(Dev::Keys)));
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(pad)]);
}

#[test]
fn four_humans_any_device_any_seat() {
    let [p0, p1, p2] = [3, 9, 11].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu::default();
    m.step(p1, ok); // a pad chose Local: it is 1P, on the roster (B331)
    m.step(p1, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    // each device's ✕ joins the next free seat; B361: the third makes it doubles, 2P staying 1P's partner
    m.step(p2, ok);
    assert_eq!((m.doubles, m.seats), (false, [Some(p1), Some(p2), None, None]));
    m.step(p0, ok);
    assert_eq!((m.doubles, m.seats), (true, [Some(p1), Some(p2), Some(p0), None]));
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(p1), Some(p2), Some(p0), Some(Dev::Keys)]);
    // every seat is a human: each readies its own player, 1P never drives another
    for (i, d) in [p1, p2, p0, Dev::Keys].into_iter().enumerate() {
        assert_eq!(m.driven(d), Some(i));
        m.step(d, press(|p| &mut p.next));
        for _ in 0..i {
            m.step(d, press(|p| &mut p.right));
        }
        m.step(d, ok);
    }
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[3, 9, 11].map(|n| Entity::from_raw_u32(n).unwrap()));
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!(flag("--pads"), "1,2,0,k");
    // the match reads them back
    let seats: Vec<_> = flag("--pads").split(',').map(Seat::parse).collect();
    assert_eq!(seats, [Some(Seat::Pad(1)), Some(Seat::Pad(2)), Some(Seat::Pad(0)), Some(Seat::Keys)]);
    // singles: the keyboard can be 2P
    let mut m = Menu::default();
    m.step(p0, ok);
    m.step(p0, ok); // F8: Singles on Local's mode list
    m.step(Dev::Keys, ok);
    assert_eq!((m.doubles, m.seats), (false, [Some(p0), Some(Dev::Keys), None, None]));
    assert_eq!(m.args(&[]).iter().skip_while(|x| *x != "--pads").nth(1).unwrap(), "-,k");
}

/// B368: the select's player columns at any aspect, 1 to 4 of them: side by side in the view, apart, over the
/// legend strip; each part of a column inside its card, in order down it; tiles square on screen, filling the grid's
/// width, at least a row on view; at 16:9 18 / 8 / 5 / 5 a row (M128: at least 5).
#[test]
fn select_fits_the_window() {
    use super::super::super::widescreen::{share, vplace, vshare};
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    for a in [0.4, 9.0 / 16.0, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let (ex, ey) = ((640.0 / share(a) - 640.0) / 2.0, (448.0 / vshare(a) - 448.0) / 2.0);
        let legend = vplace(436.0, 12.0, a, Anchor::Span).0;
        let g = Grid::fit(a);
        for n in 1..=4 {
            let c = roster::columns(g.view, n);
            assert!(c.rows >= 1 && c.cols >= 1, "{a} {n} {c:?}");
            assert!(((c.tile[0] / roster::PX) - (c.tile[1] / roster::PY)).abs() < 1e-3, "{a} {n}: square tiles");
            for p in 0..n {
                let at = c.parts(p);
                let card = at.card;
                assert!(card[0] >= -ex && card[0] + card[2] <= 640.0 + ex + 1e-3 && card[1] >= -ey, "{a} {n} {card:?}");
                let (t, h) = vplace(card[1], card[3], a, Anchor::Centre);
                assert!(t + h <= legend + 1e-3, "{a} {n} {card:?}");
                let rows = [at.head, at.top, at.grid, at.foot];
                // M128: the thumbnail, then the words, pills, style and grades beside it, in the top
                for r in [at.preview, at.info, at.pills] {
                    assert!(inside(r, at.top) && r[2] > 0.0, "{a} {n} {p}: {r:?} in {:?}", at.top);
                }
                assert!(at.preview[0] + at.preview[2] < at.info[0] && inside(at.pills, at.info), "{a} {n} {p}");
                for (i, r) in rows.iter().enumerate() {
                    assert!(inside(*r, card) && r[3] > 0.0, "{a} {n} {p} part {i} {r:?} in {card:?}");
                    if i > 0 {
                        assert!(rows[i - 1][1] + rows[i - 1][3] <= r[1] + 1e-3, "{a} {n} {p} part {i} overlaps");
                    }
                }
                assert!(inside(at.bar, card) && at.grid[0] + at.grid[2] < at.bar[0], "{a} {n} {p}");
                // B382: every heading and tile on view inside the grid, a full row across its width
                let secs = vec![tabs::Section { id: 2, name: "A".into(), cells: vec![None; 3] }, tabs::Section { id: 3, name: "B".into(), cells: vec![None; 60] }];
                let lines = tabs::lines(&secs, c.cols);
                let v = roster::View { end: c.fit(&lines, 0), secs, lines, top: 0 };
                let (heads, tiles) = c.laid(p, &v);
                assert!(!tiles.is_empty() && !heads.is_empty(), "{a} {n} {p}");
                for r in heads.iter().map(|h| h.1).chain(tiles.iter().map(|t| t.2)) {
                    assert!(inside(r, at.grid), "{a} {n} {p}: {r:?} in {:?}", at.grid);
                }
                let right = tiles.iter().filter(|t| t.0 >= 3).nth(c.cols - 1).map(|t| t.2);
                if let Some(right) = right {
                    assert!((right[0] + right[2] - (at.grid[0] + at.grid[2])).abs() < 1e-2, "{a} {n}: the tiles fill the width");
                }
                if p > 0 {
                    let prev = c.parts(p - 1).card;
                    // side by side, or (two to a row, roster::STACK) the next row down
                    assert!(prev[0] + prev[2] < card[0] || prev[1] + prev[3] < card[1], "{a} {n} {p}: apart");
                }
            }
        }
        if (a - 16.0 / 9.0).abs() < 1e-3 {
            assert_eq!((1..=4).map(|n| roster::columns(g.view, n).cols).collect::<Vec<_>>(), [18, 8, 5, 5]);
        }
    }
}

/// B306: the roster scrolls only as far as keeps the shown player's tile in view; B368: each column on its own, the
/// wheel / a drag moving one column's view and no cursor.
#[test]
fn roster_scrolls_to_the_cursor() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, mods: (0..100).map(fake_mod).map(|m| crate::mods::Mod { costumes: vec!["a".into()], ..m }).collect(), seats: [Some(Dev::Keys), Some(pad), None, None], grid: Grid::fit(4.0 / 3.0), ..default() };
    // B382: both on the first mod, its section's heading the top line on view
    for p in 0..2 {
        m.put(p, Some(Who::Mod(0)));
        m.follow(p);
    }
    let c = m.columns();
    let v = m.view(0);
    let r = v.lines.iter().position(|&l| l == tabs::Line::Head(1)).unwrap();
    let t = v.top;
    assert!(t <= r && r + 1 < v.end && m.scroll[1] == t, "{v:?}");
    assert!(v.end < v.lines.len());
    let down = |m: &mut Menu| {
        m.step(Dev::Keys, press(|p| &mut p.down));
    };
    for _ in r + 2..v.end {
        down(&mut m);
    }
    assert_eq!(m.scroll, [t, t, 0, 0], "still on the first view");
    down(&mut m);
    assert_eq!(m.scroll, [t + 1, t, 0, 0], "1P's column only");
    let start = c.laid(0, &m.view(0)).1[0].0;
    let acts = hits_chars(&m);
    assert!(acts.contains(&pointer::Act::Cell(0, start)) && !acts.contains(&pointer::Act::Cell(0, start - 1)));
    assert!(acts.contains(&pointer::Act::Section(1, 1)), "2P's heading still on view");
    m.step(Dev::Keys, press(|p| &mut p.up));
    assert_eq!(m.scroll[0], t + 1, "moving back up inside the view doesn't scroll");
    // 2P's column scrolled by the wheel: its own view moves, its pick and 1P's don't
    let (was, mine) = (m.cell(1), m.scroll[0]);
    assert_eq!(m.point(pad, pointer::Act::Scroll(1, 3), false), [Sound(0)]);
    assert_eq!((m.scroll[1], m.cell(1), m.scroll[0]), (t + 3, was, mine));
    assert_eq!(m.point(Dev::Keys, pointer::Act::Scroll(1, 1), false), [], "1P's device doesn't scroll 2P's column");
    assert!(m.scroll_by(1, -100) && m.scroll[1] == 0 && !m.scroll_by(1, -1), "not past the top");
    let last = c.last_top(&v.lines);
    m.scroll_by(1, 1000);
    assert_eq!(m.scroll[1], last, "not past the bottom");
    assert_eq!(m.view(1).end, v.lines.len());
    // a tap on a tile there picks it
    let (k, cell, _) = c.laid(1, &m.view(1)).1[1];
    m.point(pad, pointer::Act::Cell(1, k), false);
    assert_eq!(m.cell(1), cell);
}

fn hits_chars(m: &Menu) -> Vec<pointer::Act> {
    pointer::tests::hits(m).0.into_iter().map(|h| h.act).collect()
}

/// The local select's columns end above its strip at any aspect, the same while the match starts (`Playing`, the
/// confirm screen under the zoom-out) as on the select and confirm screens: no roster rows run under the strip.
#[test]
fn local_rosters_stop_above_the_strip() {
    for a in [0.4, 9.0 / 16.0, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], grid: Grid::fit(a), ..default() };
        let strip = m.lobby_foot().strip[1];
        let confirm: Vec<_> = (0..m.players()).map(|p| m.columns().parts(p).card).collect();
        for screen in [Screen::Chars, Screen::Playing] {
            m.screen = screen;
            let c = m.columns();
            for (p, card) in confirm.iter().enumerate() {
                let at = c.parts(p);
                assert_eq!(at.card, *card, "{a} {screen:?} {p}");
                assert!(at.card[1] + at.card[3] <= strip + 1e-3 && at.grid[1] + at.grid[3] <= strip + 1e-3, "{a} {screen:?} {p}");
            }
        }
    }
}

/// B295: the lobby and confirm screens at any aspect: the seats column and side card in the view, apart, over the
/// legend strip; every button on the side card, none overlapping (B370: the lobby's items in the view, apart).
#[test]
fn lobby_and_confirm_fit_the_window() {
    use super::super::super::widescreen::{share, vplace, vshare};
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    let overlap = |a: [f32; 4], b: [f32; 4]| a[0] < b[0] + b[2] - 1e-3 && b[0] < a[0] + a[2] - 1e-3 && a[1] < b[1] + b[3] - 1e-3 && b[1] < a[1] + a[3] - 1e-3;
    for a in [0.4, 9.0 / 16.0, 0.99, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let g = Grid::fit(a);
        let (ex, ey) = ((640.0 / share(a) - 640.0) / 2.0, (448.0 / vshare(a) - 448.0) / 2.0);
        let legend = vplace(436.0, 12.0, a, Anchor::Span).0;
        let mut m = Menu { screen: Screen::Confirm, grid: g, ..default() };
        // B397: the confirm screen's rows in the view, over the legend strip, apart
        let rows = confirm::rects(&m);
        for &r in &rows {
            assert!(r[0] >= -ex && r[0] + r[2] <= 640.0 + ex + 1e-3 && r[1] >= -ey && r[2] > 0.0, "{a} {r:?}");
            let (t, h) = vplace(r[1], r[3], a, Anchor::Centre);
            assert!(t + h <= legend + 1e-3, "{a} {r:?}");
        }
        assert!((0..5).all(|i| (0..i).all(|j| !overlap(rows[i], rows[j]))), "{a} {rows:?}");
        // the lobby, hosting with a computer player on 4P, and as a guest
        m.screen = Screen::Lobby;
        online::sample(&mut m);
        m.net.room.as_mut().unwrap().seats[3] = Some(crate::net::Seat { peer: crate::net::CPU.into(), pick: crate::net::Pick::disc(9, 4) });
        for hosting in [true, false] {
            m.net.hosting = hosting;
            let rects = m.lobby_rects();
            // M121: the lobby spans the view like the select it holds
            let [l, t, r, b] = g.view;
            assert!(rects.iter().all(|&x| inside(x, [l, t, r - l, b - t])), "{a} {hosting} {rects:?}");
            for i in 0..rects.len() {
                for j in 0..i {
                    // B396: a seat's ✕ sits on its own card
                    // B449: a seat's X sits on its own plate
                    assert!(!overlap(rects[i], rects[j]) || inside(rects[i], rects[j]) || inside(rects[j], rects[i]), "{a} {hosting} {i} {j} {rects:?}");
                }
            }
        }
    }
}

/// B296: the busiest select (four humans, a hundred mods, every aspect) draws within the menu's quad pool.
#[test]
fn select_fits_the_pool() {
    let t = pointer::tests::text_with_mods(100);
    for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 0.4] {
        let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..100).map(|i| crate::mods::Mod { name: "Longer Name".into(), source: format!("Game {}", i % 7), ..fake_mod(i % 14) }).collect(), seats: [Some(Dev::Keys); 4], grid: Grid::fit(a), ..default() };
        m.players[3].ready = true;
        let n = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out.len();
        assert!(n < POOL * 9 / 10, "{a}: {n} quads");
        // B577: and with every seat's name picker open on its letter grid
        m.names.open = std::array::from_fn(|_| Some(names::Picker::Typing("ABCDEF".into(), 0)));
        let n = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out.len();
        assert!(n < POOL * 9 / 10, "{a} naming: {n} quads");
    }
}

/// B306: one roster, no filters: Random, the disc's 14, every mod. B375: 1P's □ / Tab swaps Singles ↔ Doubles,
/// 2P becoming 1P's partner and back; nobody else's does (B361: they change it by joining and leaving).
#[test]
fn one_roster() {
    let from = |i: usize, s: &str| crate::mods::Mod { id: format!("m{i}"), source: s.into(), costumes: vec!["a".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, mods: vec![from(0, "Golf"), from(1, ""), from(2, "Get a Grip"), from(3, "Golf")], seats: [Some(Dev::Keys), Some(Dev::Keys), None, None], ..default() };
    let r = m.roster();
    assert_eq!(r.len(), 1 + CHARS + 4);
    assert_eq!((r[0], r[1], r[CHARS + 1]), (None, Some(Who::Disc(GRID[0].0)), Some(Who::Mod(0))));
    let was = m.players;
    // F25: nobody's □ swaps Singles / Doubles (Play's mode list picked it), 1P's included
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(Dev::Keys), None, None]));
    assert_eq!(m.players[..2], was[..2]);
    let pad = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    m.seats[1] = Some(pad);
    m.step(pad, press(|p| &mut p.page));
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(pad), None, None]));
    // the shown player: the one who pressed last while picking
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_eq!(m.shown(), 0);
}

/// The custom page: Tab switches it, a mod's costumes wrap at its own count, a readied mod costume is closed to
/// the others, and the match gets the donor in `--chars` and the mod's folder per slot.
#[test]
fn custom_page_picks_a_mod() {
    let fake = |id: &str, donor: usize, costumes: usize| crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: id.into(),
        source: String::new(),
        costumes: (0..costumes).map(|c| format!("model/c{c:02}.glb")).collect(),
        donor,
        hand: 1.0,
        base: donor,
        overrides: vec![],
        ai_row: donor,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    };
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { mods: vec![fake("a", 5, 2), fake("b", 9, 1)], ..default() };
    m.step(Dev::Keys, ok); // Local, singles
    add_com(&mut m);
    // B306: the mods follow the disc roster on the one grid; everyone onto the first mod
    m.put(0, Some(Who::Mod(0)));
    m.put(1, Some(Who::Mod(0)));
    assert!(m.players[0].modded && m.players[1].modded);
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 0, "mod a has 2 costumes");
    m.step(Dev::Keys, ok); // 1P: a, costume 1
    // the computer's 2P on a costume 1 too: moved on to costume 2; down to b, then back up: costume 2 again
    assert!(!m.blocked(1));
    assert_eq!(m.players[1].costume, 1);
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!(m.who(1), Who::Mod(1));
    m.step(Dev::Keys, press(|p| &mut p.down)); // the list ends
    assert_eq!(m.who(1), Who::Mod(1));
    m.step(Dev::Keys, press(|p| &mut p.left));
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.players[1].costume, 1, "L1 passes the taken costume 1");
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--outfits")), ("5,5".into(), "0,1".into()));
    let mods: Vec<_> = a.windows(3).filter(|w| w[0] == "--slot-mod").map(|w| (w[1].clone(), w[2].clone())).collect();
    assert_eq!(mods, [("0".into(), "mods/a".into()), ("1".into(), "mods/a".into())]);
    // back off the strip: the last computer player picks again where it was
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert!(m.players[1].modded && !m.players[1].ready && m.players[0].ready);
    // M1n: a costume whose model failed to load is passed by L1 / R1 and can't be readied on
    let mut m = Menu { mods: vec![fake("c", 3, 3)], ..default() };
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    m.put(0, Some(Who::Mod(0)));
    m.broken.insert((0, 1));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 2);
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 2, "0 → 2 → 0 → 2");
    m.players[0].costume = 1;
    assert!(m.blocked(0));
    // every costume broken: the cursor steps off its tile, and ←→ passes it
    m.broken.extend([(0, 0), (0, 2)]);
    m.step_off(0);
    assert_ne!(m.cell(0), Some(Who::Mod(0)));
    assert!(m.full(0, Some(Who::Mod(0))));
}

/// M1: a costume pack (`costume_of`) adds its costumes after the disc character's own on L1 / R1; picked, the match
/// plays that disc character in the pack's model (`--slot-mod`, the pack's costume number).
#[test]
fn costume_pack_extends_a_disc_character() {
    let pack = |id: &str, of: usize, n: usize| crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: id.into(),
        source: String::new(),
        costumes: (0..n).map(|c| format!("model/c{c:02}.glb")).collect(),
        donor: of,
        hand: 1.0,
        base: of,
        overrides: vec![],
        ai_row: of,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: Some(of),
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    };
    // Ashley (grid 0, character 0) gets 2 + 1 more; Cody none
    let m = Menu { mods: vec![pack("x", 0, 2), pack("y", 1, 3), pack("z", 0, 1)], ..default() };
    assert_eq!((m.costumes(Who::Disc(0)), m.costumes(Who::Disc(1)), m.costumes(Who::Disc(2))), (13, 13, 10));
    assert_eq!(m.resolve(Who::Disc(0), 9), (Who::Disc(0), 9));
    assert_eq!(m.resolve(Who::Disc(0), 11), (Who::Mod(0), 1));
    assert_eq!(m.resolve(Who::Disc(0), 12), (Who::Mod(2), 0));
    let ok = press(|p| &mut p.ok);
    let mut m = m;
    m.step(Dev::Keys, ok);
    add_com(&mut m);
    m.step(Dev::Keys, press(|p| &mut p.right)); // B346: from Random onto Ashley
    m.step(Dev::Keys, press(|p| &mut p.prev)); // 0 → 12: pack z's only costume
    assert_eq!(m.pick(0), (Who::Mod(2), 0));
    m.step(Dev::Keys, ok);
    // the computer's 2P on the same pack costume: closed
    m.players[1].costume = 12;
    assert!(m.blocked(1));
    m.players[1].costume = 10;
    m.step(Dev::Keys, ok);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--outfits")), ("0,0".into(), "0,0".into()));
    let mods: Vec<_> = a.windows(3).filter(|w| w[0] == "--slot-mod").map(|w| (w[1].clone(), w[2].clone())).collect();
    assert_eq!(mods, [("0".into(), "mods/z".into()), ("1".into(), "mods/x".into())]);
}

/// A third device makes the local roster doubles, across the net from 1P and 2P; □ moves a non-1P human to the other
/// team (onto a computer's seat, picks following), 1P's □ stays Singles / Doubles.
#[test]
fn doubles_team_switch() {
    let (ok, page) = (press(|p| &mut p.ok), press(|p| &mut p.page));
    let (a, b) = (Dev::Pad(Entity::from_raw_u32(1).unwrap()), Dev::Pad(Entity::from_raw_u32(2).unwrap()));
    let mut m = Menu::default();
    m.local_start(Dev::Keys, &mut Vec::new());
    m.step(a, ok);
    m.step(b, ok);
    assert!(m.doubles);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(a), Some(b), None]);
    m.players[2].cursor = 5;
    m.step(b, page);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(a), Some(b), None], "no computer seat on 1P's team: stays");
    m.step(a, page);
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(b), Some(a)], "a to the other team");
    m.step(b, page);
    assert_eq!((m.seats, m.players[1].cursor), ([Some(Dev::Keys), Some(b), None, Some(a)], 5), "b joins 1P, pick with it");
    m.step(Dev::Keys, page);
    assert!(m.doubles, "F25: 1P's □ doesn't swap the mode");
}

/// B79: Select flips the hand. Ashley (right) + Select and Will (left) + Select go to the match as
/// `--swap-hands 1,1`, and the match starts with her left-handed and him right-handed (the AI's strong side stays
/// TParam's). The match half needs the ISO at the repository root (skipped without it).
#[test]
fn select_swaps_the_hand() {
    let ok = press(|p| &mut p.ok);
    let hand = press(|p| &mut p.hand);
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    add_com(&mut m);
    m.step(Dev::Keys, press(|p| &mut p.right)); // B346: from Random onto Ashley
    assert_eq!(m.who(0), Who::Disc(0), "Ashley");
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, hand);
    assert!(!m.players[0].swap, "a second press flips it back");
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, ok);
    assert!(m.players[0].swap && m.players[0].ready);
    // 1P drives the computer's 2P now: Will
    m.players[1].cursor = 13;
    assert_eq!(m.who(1), Who::Disc(11));
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--swap-hands")), ("0,11".into(), "1,1".into()));
    assert!(!Menu::default().args(&[]).contains(&"--swap-hands".to_string()));

    const ISO: &str = hst_data::fixture::ISO_PATH;
    if !hst_data::fixture::has_iso() {
        return;
    }
    let cli = crate::parse(std::iter::once(ISO.to_string()).chain(a));
    // every player a bot
    crate::play::AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(cli.args).insert_resource(cli.swap_hands);
    app.init_resource::<super::super::Pads>().init_resource::<super::super::tick_input::TickPads>();
    app.world_mut().spawn((crate::GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, super::super::setup);
    app.update();
    let g = app.world().resource::<super::super::Game>();
    assert_eq!(g.chars[..2], [0, 11]);
    assert_eq!([g.players[0].hand, g.players[1].hand], [-1.0, 1.0], "Ashley left-handed, Will right-handed");
    assert_eq!([g.reaches[0].hand, g.reaches[1].hand], [-1.0, 1.0], "the contact search's forehand side follows");
    assert_eq!(g.strong_hand[..2], [1.0, -1.0], "the AI's strong side is TParam's");
}

#[test]
fn real_pad_replaces_a_lone_touch_pad() {
    let [t, a] = [4, 5].map(|n| Entity::from_raw_u32(n).unwrap());
    let mut m = Menu { seats: [Some(Dev::Pad(t)), None, None, None], ..default() };
    assert!(m.pad_replaces_touch());
    // beside another human it stays
    m.seats[1] = Some(Dev::Pad(a));
    assert!(!m.pad_replaces_touch());
    // the controller screen with a seat open: the pad joins it instead
    (m.seats[1], m.screen) = (None, Screen::Assign);
    assert!(!m.pad_replaces_touch());
    m.bots[1] = true;
    assert!(m.pad_replaces_touch());
}

#[test]
fn real_pad_takes_touch_seat() {
    let [t, a, b] = [4, 5, 6].map(|n| Entity::from_raw_u32(n).unwrap());
    let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.pad_takes_touch_seat(Dev::Pad(a), &[a]);
    assert_eq!(m.seats[..2], [Some(Dev::Pad(a)), None]);
    // a second real pad doesn't take it from the first
    m.pad_takes_touch_seat(Dev::Pad(b), &[a, b]);
    assert_eq!(m.seats[..2], [Some(Dev::Pad(a)), None]);
    // 1P on the on-screen pad, hidden once a real one is in
    m.seats = [Some(Dev::Pad(t)), None, None, None];
    m.pad_takes_touch_seat(Dev::Pad(a), &[a]);
    assert_eq!(m.seats[0], Some(Dev::Pad(a)));
    // a pad already on 2P stays there
    m.seats = [Some(Dev::Keys), Some(Dev::Pad(b)), None, None];
    m.pad_takes_touch_seat(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(Dev::Pad(b))]);
}

#[test]
fn messages_parse() {
    let mut d = vec![2, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0];
    d.extend(b"\x07\x7fA\0\x07\x7f\xe9\0");
    assert_eq!(messages(&d), ["A", "é"]);
}

/// The COM cards' rank pill and the hand tag, against the original's doubles select in PCSX2 (2026-10-12, slot
/// 2): JJ in costume 1 and 2 "Tennis Lv 4", Cody in costume 1 "Tennis Lv 5"; Carol and Will left-handed.
#[test]
fn com_ranks_and_hands() {
    let Ok(mut iso) = hst_data::fixture::iso() else { return };
    let pc = iso.read("PCDATA/PCDATA.XB").unwrap();
    let pc = Archive::parse(&pc).unwrap();
    let csv = |name: &str| pc.read(pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(name)).unwrap()).unwrap();
    let ranks: Vec<u8> = hst_sim::ai::AiParams::table(&csv("aiparam.csv")).iter().map(|r| r.rank).collect();
    assert_eq!([(5, 1), (5, 0), (1, 0)].map(|(c, k)| com_rank(&ranks, c, k, true)), [1, 1, 0]);
    let hands = hands(&csv("tparam.csv"));
    assert_eq!((0..14).filter(|&c| hands[c] < 0.0).collect::<Vec<_>>(), [6, 11]);
}

/// B798: the menus' pills, boxes and face discs are whole rounded quads, one per layer (nothing to split into a
/// seam), at the shared shapes' boxes (`pill::pill_layers`, `pill::box_layers`), rounded at least half their height.
#[test]
fn menu_pills_are_whole_quads() {
    let t = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let mut d = Draw { out: Vec::new(), text: &t, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let rect = [101.3, 77.7, 183.9, 31.4];
    d.pill_at(rect, [[30.0; 3], WHITE, [10.0; 3]], 90.0);
    assert_eq!(d.out.len(), 3);
    for (q, r) in d.out.iter().zip(super::super::pill::pill_layers(rect)) {
        assert_eq!((q.tex, q.dst, q.alpha, q.rim), (Tex::Solid, r, 90.0, 0.0));
        assert!(q.round.iter().all(|&c| c >= r[3] / 2.0));
    }
    d.out.clear();
    d.box3(rect, 12.0, [Some([30.0; 3]), None, Some([10.0; 3])], 128.0);
    let bands = super::super::pill::box_layers(rect, 12.0);
    assert_eq!(d.out.iter().map(|q| (q.tex, q.dst, q.round[0], q.rim)).collect::<Vec<_>>(), [(Tex::Solid, bands[0].rect, bands[0].radius, bands[0].width.unwrap()), (Tex::Solid, bands[2].rect, bands[2].radius, 0.0)]);
    d.out.clear();
    d.disc([10.0, 10.0, 20.0, 20.0], WHITE);
    assert!(d.out.len() == 1 && d.out[0].tex == Tex::Solid && d.out[0].round[0] >= 10.0);
}
