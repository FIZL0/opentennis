use super::*;

fn main_menu() -> Menu {
    let mut m = Menu {
        screen: Screen::Main,
        ..Default::default()
    };
    m.sel = m.main_at(Row::Local);
    m
}

fn press(k: Press) -> Press {
    k
}

/// F53: ←→ along a row of tiles (laid row by row), ↑ from the top tiles to the Online toggle, ↓ from it back to them;
/// F77: ✕ on the toggle, L1 / R1 (Q / E on the keyboard) flip it from any tile.
#[test]
fn arrows_walk_the_tiles_and_reach_the_switch() {
    let mut m = main_menu();
    let mut out = Vec::new();
    let rows = m.main_rows();
    assert_eq!(&rows[..5], &[Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily]);
    assert!(m.club_step(Dev::Keys, press(Press { right: true, ..Default::default() }), &mut out));
    assert_eq!(rows[m.sel], Row::Tournament);
    assert!(m.club_step(Dev::Keys, press(Press { up: true, ..Default::default() }), &mut out));
    assert_eq!(rows[m.sel], Row::Switch);
    assert!(m.club_step(Dev::Keys, press(Press { ok: true, ..Default::default() }), &mut out));
    assert_eq!((m.party(), m.main_rows()[m.sel]), (Party::Online, Row::Switch), "✕ on the toggle flips it");
    assert!(m.club_step(Dev::Keys, press(Press { prev: true, ..Default::default() }), &mut out));
    assert_eq!(m.party(), Party::Solo, "Q (L1) flips it back");
    m.sel = m.main_at(Row::Switch);
    assert!(m.club_step(Dev::Keys, press(Press { down: true, ..Default::default() }), &mut out));
    assert!(matches!(m.main_rows()[m.sel], Row::Local | Row::Tournament));
    m.sel = m.main_at(Row::Gauntlet);
    assert!(m.club_step(Dev::Keys, press(Press { next: true, ..Default::default() }), &mut out));
    assert_eq!((m.party(), m.main_rows()[m.sel]), (Party::Online, Row::Gauntlet));
}

/// F53: with Online on the switch a mode tile's lobby (F87: Challenge's, teaming up in Challenge, from its page's
/// way on to the character select), and leaving that lobby's select comes back to the page; Match a quick match.
#[test]
fn online_tiles_open_lobbies_and_come_home() {
    use super::super::online::Fx;
    let mut m = main_menu();
    m.club.party = Party::Online;
    m.sel = m.main_at(Row::Challenge);
    let mut out = Vec::new();
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert_eq!(m.screen, Screen::Challenge, "{out:?}");
    let mut out = Vec::new();
    m.contest_challenge(&mut out);
    assert!(out.contains(&Effect::Online(Fx::Open(crate::net::TEAM_CHALLENGE))), "{out:?}");
    // Match: a quick singles match
    let mut m = main_menu();
    m.club.party = Party::Online;
    m.sel = m.main_at(Row::Local);
    let mut out = Vec::new();
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert_eq!((m.club.came, m.doubles), (Some(Row::Local), false), "{out:?}");
    assert_eq!(m.screen, Screen::Mode, "its Singles / Doubles pick");
    // Back there comes home on the tile, the network let go
    let mut out = Vec::new();
    m.quick_pick_step(Press { back: true, ..Default::default() }, &mut out);
    assert_eq!((m.screen, m.main_rows()[m.sel], m.club.came), (Screen::Main, Row::Local, None), "{out:?}");
    assert!(out.contains(&Effect::Online(Fx::Off)), "{out:?}");
}

/// F53: Just me, Tournament opens its cup and Daily the day's page; ○ there comes home on the tile.
#[test]
fn solo_tournament_and_daily() {
    let mut m = main_menu();
    m.sel = m.main_at(Row::Daily);
    let mut out = Vec::new();
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert!(m.net.daily.open && m.screen == Screen::Online, "{out:?}");
    m.step(Dev::Keys, Press { back: true, ..Default::default() });
    assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Daily));
    m.sel = m.main_at(Row::Tournament);
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert_ne!(m.screen, Screen::Main);
}

#[test]
fn a_live_press_waits_for_its_squash() {
    let mut m = main_menu();
    m.club_due(0.0);
    let mut out = Vec::new();
    assert!(m.club_step(
        Dev::Keys,
        Press {
            ok: true,
            ..Default::default()
        },
        &mut out
    ));
    assert_eq!(m.screen, Screen::Main);
    assert_eq!(m.club_due(PRESS / 2.0), None);
    // the hover moving meanwhile doesn't change what opens
    let row = m.sel;
    m.sel = 0;
    let (dev, k) = m.club_due(PRESS).expect("due");
    assert_eq!(m.sel, row);
    let fx = m.step(dev, k);
    assert_eq!(m.screen, Screen::Mode, "{fx:?}");
}

/// On every view (wide, 4:3, a phone held up, Menu Size up to 1.5), with or without Continue, the update tiles and online's
/// pills, the tab, the pills, the switch and the tiles stay in it and clear of each other, the tiles under the switch.
#[test]
fn the_layout_fits_every_view() {
    let meets = |[ax, ay, aw, ah]: [f32; 4], [bx, by, bw, bh]: [f32; 4]| {
        ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
    };
    let five = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily];
    let tail = [Row::Switch, Row::Settings, Row::Extras, Row::Quit];
    let online = [Row::FindLobby, Row::Mods];
    let sets: Vec<Vec<Row>> = vec![
        [&five[..], &online[..], &tail[..]].concat(),
        [&five[..], &[Row::ModUpdates, Row::Update, Row::Continue][..], &online[..], &tail[..]].concat(),
        [&[Row::Continue][..], &five[..], &online[..], &tail[..]].concat(),
    ];
    for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 19.5 / 9.0, 9.0 / 19.5] {
        for k in [1.0, 1.25, 1.5] {
            let view = super::super::Grid::fit_at(aspect, k).view;
            for rows in &sets {
                let lay = lay(view, rows);
                let [l, t, r, b] = lay.view;
                let inside = |[x, y, w, h]: [f32; 4]| x >= l - 0.01 && y >= t && x + w <= r + 0.01 && y + h <= b;
                let mut parts: Vec<[f32; 4]> = lay.pills.iter().map(|p| p.1).collect();
                parts.push(lay.toggle);
                parts.extend(lay.tiles.iter().copied());
                let n = rows.len();
                assert_eq!(lay.tiles.len() + lay.pills.len() + 1, n, "{aspect} {k}: every row placed");
                for (i, &a) in parts.iter().enumerate() {
                    assert!(inside(a), "{aspect} {k} {n}: {a:?} out of {:?}", lay.view);
                    for &b in &parts[i + 1..] {
                        assert!(!meets(a, b), "{aspect} {k} {n}: {a:?} hits {b:?}");
                    }
                }
                let below = lay.toggle[1] + SWITCH_H;
                assert!(lay.tiles.iter().all(|t| t[1] >= below), "{aspect} {k} {n}");
                // F77: Find a lobby and Join by code the last line, side by side where two go across
                let [.., find, join] = lay.tiles[..] else { unreachable!() };
                assert!(lay.tiles.iter().all(|t| t[1] <= find[1]) && (join[1] == find[1] || join[1] > find[1] + find[3]), "{aspect} {k} {n}");
            }
        }
    }
    // 4:3 at Menu Size 1: two columns, Daily spanning both, Find a lobby and Join by code halves under it
    let lay = lay(super::super::Grid::fit_at(4.0 / 3.0, 1.0).view, &sets[0]);
    assert!(lay.tiles[4][2] == 2.0 * TILE_W + GAP && lay.tiles[5][2] == TILE_W && lay.tiles[5][1] == lay.tiles[6][1]);
    assert_eq!(lay.tiles[1][1], lay.tiles[0][1], "row by row");
}

/// B806: the backdrop holds a court, then fades to the next without a cut or a dip through the sky, and walks on
/// to a different court each half minute (wrapping round, mods after the stock courts).
#[test]
fn backdrop_cross_fades() {
    assert_eq!(backdrop_mix(1.0, 11), vec![(0, 1.0)]);
    assert_eq!(backdrop_mix(31.0, 11), vec![(1, 1.0)]);
    assert_eq!(backdrop_mix(11.0 * 30.0 + 1.0, 11), vec![(0, 1.0)]);
    assert_eq!(backdrop_mix(26.0, 11), vec![(0, 1.0), (1, 1.0)]);
    assert_eq!(backdrop_mix(500.0, 1), vec![(0, 1.0)]);
    // across the fade: the opacities move a little a frame, and some court is always fully up
    let mut was = backdrop_mix(21.0, 11);
    for f in 1..=1200 {
        let now = backdrop_mix(21.0 + f as f32 / 120.0, 11);
        assert!(now.iter().any(|&(_, a)| a == 1.0), "{now:?}");
        for &(k, a) in &now {
            let before = was.iter().find(|p| p.0 == k).map_or(0.0, |p| p.1);
            assert!((a - before).abs() < 0.01, "{was:?} -> {now:?}");
        }
        was = now;
    }
    let mut m = main_menu();
    let courts = backdrop_courts(&m);
    assert_eq!((courts[0], courts.len()), (3, super::super::COURTS));
    // court mods loaded join the walk after the stock courts
    let court = |n: u8| crate::mods_court::Court {
        dir: format!("mods/c{n:02}").into(),
        id: format!("c{n:02}"),
        name: format!("Court {n:02}"),
        source: String::new(),
        layout: 0,
        light: None,
        sky: false,
        gimmick: false,
        bgm: None,
        ambience: Vec::new(),
        lens_flare: None,
        people: None,
        flyover: None,
        scroll: Vec::new(),
    };
    m.court_mods = vec![court(1), court(2)];
    let courts = backdrop_courts(&m);
    assert_eq!(
        courts[super::super::COURTS..],
        [super::super::COURTS + 1, super::super::COURTS + 2]
    );
}

/// B806: the chosen tile breathes: its scale changes over time, by a few percent.
#[test]
fn chosen_tile_breathes() {
    let s: Vec<f32> = (0..20).map(|k| breath(k as f32 * 0.1)).collect();
    assert!(
        s.iter().any(|&v| v > 1.02)
            && s.iter().any(|&v| v < 0.98)
            && s.iter().all(|&v| (0.97..=1.03).contains(&v))
    );
}

/// F131: every tile's tagline fits the room beside its icon in full, never cut short with "...", wherever a tile of
/// that size goes: desktop windows and phones, on their side and held up, at each Menu Size, with and without the
/// touch pad, Local, with friends and online.
#[test]
fn taglines_fit_beside_their_icons() {
    use super::super::Text;
    use crate::play::glyph_sheet;
    let text = Text { msg: Vec::new(), glyphs: glyph_sheet::glyphs().map.clone(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    // (window, safe area)
    let screens: [([f32; 2], [f32; 4]); 7] = [
        ([1920.0, 1080.0], [0.0; 4]),
        ([1280.0, 720.0], [0.0; 4]),
        ([2560.0, 1080.0], [0.0; 4]),
        ([1024.0, 768.0], [0.0; 4]),
        ([844.0, 390.0], [47.0, 0.0, 47.0, 21.0]),
        ([800.0, 360.0], [0.0; 4]),
        ([390.0, 844.0], [0.0, 47.0, 0.0, 34.0]),
    ];
    let rows = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily, Row::Continue, Row::FindLobby, Row::JoinCode, Row::Online, Row::Mods, Row::Settings, Row::Extras, Row::Update, Row::ModUpdates];
    let fits = |s: &str, w: f32, lines: usize| {
        let mut out: Vec<String> = Vec::new();
        for word in s.split_whitespace() {
            assert!(d.width(word, TAG_SIZE) <= w, "{word:?} wider than {w}");
            match out.last_mut() {
                Some(l) if d.width(&format!("{l} {word}"), TAG_SIZE) <= w => *l = format!("{l} {word}"),
                _ => out.push(word.into()),
            }
        }
        out.len() <= lines
    };
    let (mut checked, mut clipped) = (0, std::collections::BTreeSet::new());
    for ([w, h], safe) in screens {
        for k in [1.0, 1.13, 1.3] {
            let mut m = main_menu();
            m.grid = super::super::safe_reach::touch_grid(bevy::math::Vec2::new(w, h), safe, k);
            for touch in [false, true] {
                let home_rows = m.main_rows();
                let lay = lay(room(&m, touch), &home_rows);
                for &rect in &lay.tiles {
                    for party in [Party::Solo, Party::Friends, Party::Online] {
                        m.club.party = party;
                        for row in rows {
                            let p = parts(&d, row, rect);
                            if p.lines == 0 {
                                continue;
                            }
                            let mut lines = vec![tagline(&m, row)];
                            if row == Row::Continue {
                                m.saved.list = super::super::continue_screen::tests::with_saves(12).saved.list;
                                lines.push(tagline(&m, row));
                                m.saved.list.clear();
                            }
                            for s in lines {
                                if !fits(&s, p.tag_w, p.lines) {
                                    clipped.insert(format!("{s:?} in {:.0} x {}", p.tag_w, p.lines));
                                }
                                checked += 1;
                            }
                            // the icon clear of the name and inside the tile
                            if let Some((_, [ix, iy, is])) = p.icon {
                                let [x0, y0, w0, h0] = rect;
                                let clear = x0 + 12.0 + d.width(name(row), p.size) <= ix || iy >= y0 + 6.0 + p.size;
                                assert!(clear && ix + is <= x0 + w0 && iy >= y0 && iy + is <= y0 + h0, "{row:?} {rect:?}");
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 100, "{checked}");
    assert!(clipped.is_empty(), "cut short: {clipped:#?}");
}
