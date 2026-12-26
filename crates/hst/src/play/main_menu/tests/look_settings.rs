//! Menu tests: look settings.
use super::*;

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

/// B608: the Safe Area setting reads back from settings.txt; Auto unless set.
#[test]
fn safe_area_saved() {
    assert_eq!(Settings::default().safe_area, super::super::super::super::widescreen::AUTO_MARGIN);
    for &m in &SAFE_AREAS {
        let s = Settings { graphics: Graphics::LOW, aspect: 0, safe_area: m, ..Settings::default() };
        assert_eq!(Settings::parse(&s.text()).safe_area, m, "{}", safe_area_name(m));
    }
    assert_eq!(SAFE_AREAS.map(safe_area_name)[..4], ["Auto", "None", "1%", "2%"]);
    assert_eq!(Settings::parse("safe_area = 5%\n").safe_area, 10);
    // F80: the steps past 10%, as the row and settings.txt say them.
    assert_eq!(SAFE_AREAS.map(safe_area_name)[9..], ["12.5%", "15%", "20%"]);
    assert_eq!(Settings::parse("safe_area = 12.5%\n").safe_area, 25);
    assert_eq!(Settings::parse("safe_area = 20%\n").safe_area, 40);
    assert_eq!(Settings::parse("safe_area = 13%\n").safe_area, super::super::super::super::widescreen::AUTO_MARGIN);
}

/// B608: at any Menu Size, the screens drawn on the 640×448 screen grow only until it fills the view; the
/// re-laid-out ones take the size asked for; a phone's Auto is bigger than 100%, a tablet's 100%.
#[test]
fn menu_size_fits_the_view() {
    let wide = 16.0 / 9.0;
    let (s, v) = super::super::super::super::widescreen::menu_shares(wide, 1.0);
    let whole = 1.0 / s.max(v);
    for screen in [Screen::Press, Screen::Main, Screen::Lobbies, Screen::Code, Screen::Extras] {
        assert_eq!(fit_scale(screen, wide, 1.5), 1.5);
        assert_eq!(fit_scale(screen, wide, 0.8), 0.8);
    }
    // B616: the select and confirm screens until their cards keep a whole tile row over the strip (B1148: the
    // Online screen, the Daily challenge's page, at the select's size)
    assert_eq!(fit_scale(Screen::Online, wide, 1.5), fit_scale(Screen::Chars, wide, 1.5));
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
    assert!((auto.menu_scale_on(402.0, true) - 560.0 / 402.0).abs() < 1e-6 && auto.menu_scale_on(320.0, true) == 1.4);
    assert_eq!((auto.menu_scale_on(1024.0, true), auto.menu_scale_on(393.0, false)), (1.0, 1.0));
}

/// B695: the screens drawn on the fixed 640×448 screen re-lay out on the view: at 16:9, 21:9, 4:3 and a phone
/// (either way up) each step of Menu Size from 100% to 150% draws their words bigger on the window, and nothing
/// pinned to the screen's middle leaves the view (the corners' small print, pinned to the window, may shrink to
/// stay clear of the title tab).
#[test]
fn every_menu_grows_with_menu_size() {
    let t = pointer::tests::text_with_mods(3);
    // F55: no Online screen of its own (only a frame while it goes home)
    let screens = [Screen::Press, Screen::Main, Screen::Lobbies, Screen::Code, Screen::Extras];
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
                // M209: Join by code's keys over the home screen: their own words, not the home's under them
                let under = (screen == Screen::Code && !url).then(|| drawn(&m.under_code(), &t, &controls::Bindings::default(), &[], 0, 0.0).out);
                let home = |q: &&Quad| under.as_ref().is_some_and(|u| u.iter().any(|h| h.tex == Tex::Font && h.dst == q.dst));
                let font = || d.out.iter().filter(|q| q.tex == Tex::Font && q.anchor == Anchor::Centre && !home(q));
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
    // an old file's `chat` line still loads, and changes nothing
    assert!(Settings::parse("chat = on\n") == Settings::parse("") && Settings::parse("chat = off\n") == Settings::parse(""));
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

/// B1148: on an iPhone on its side (Auto Menu Size) the Daily challenge's page (the Online screen) is drawn at the
/// character select's size, as B1147's Match page is, so the top bar keeps its size when Play opens the select; the
/// online lobby keeps its own size.
#[test]
fn online_page_takes_the_selects_size_on_iphones() {
    use super::super::super::widescreen::menu_shares;
    let mut shrunk = 0;
    // iPhone 15 Pro, 15 Pro Max, 13 mini on their side: the view inside the safe area, in points
    for view in [Vec2::new(734.0, 372.0), Vec2::new(814.0, 409.0), Vec2::new(712.0, 354.0), Vec2::new(667.0, 375.0)] {
        let a = view.x / view.y;
        let auto = Settings::default().menu_scale_on(auto_size::measured_h(view.y * menu_shares(a, 1.0).1, 3.0, true), true);
        // F154b: the compact cards fit at Auto's own size; a player's bigger choice still comes down
        for k in [auto, 2.0] {
            assert!(fit_scale(Screen::Chars, a, k) <= k, "{view} {k}: the select is never over the size chosen");
            shrunk += usize::from(fit_scale(Screen::Chars, a, k) < k);
            assert_eq!(fit_scale(Screen::Online, a, k), fit_scale(Screen::Chars, a, k), "{view} {k}: Online at the select's size");
            assert_eq!(fit_scale(Screen::Lobby, a, k), k, "{view} {k}: the lobby's size is its own (`lobby_scale`)");
        }
    }
    assert!(shrunk > 0, "a phone where the select fits a size under the chosen one, or this compares nothing");
}
