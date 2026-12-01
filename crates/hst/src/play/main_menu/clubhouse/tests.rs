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

/// F53: ←→ along a row of tiles (laid row by row), ↑ from the top tiles to the switch, ↓ from it back to them; L1 / R1
/// flip the switch from any tile.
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
    assert!(m.club_step(Dev::Keys, press(Press { right: true, ..Default::default() }), &mut out));
    assert_eq!((m.party(), rows[m.sel]), (Party::Friends, Row::Switch), "←→ on the switch move it");
    m.sel = m.main_at(Row::Switch);
    assert!(m.club_step(Dev::Keys, press(Press { down: true, ..Default::default() }), &mut out));
    assert!(matches!(m.main_rows()[m.sel], Row::Local | Row::Tournament));
    m.sel = m.main_at(Row::Gauntlet);
    assert!(m.club_step(Dev::Keys, press(Press { next: true, ..Default::default() }), &mut out));
    assert_eq!((m.party(), m.main_rows()[m.sel]), (Party::Online, Row::Gauntlet));
}

/// F53: with Online on the switch a mode tile opens its lobby (Challenge: one teaming up in Challenge), and leaving
/// that lobby's select comes home on the tile, not to the old Online menu.
#[test]
fn online_tiles_open_lobbies_and_come_home() {
    use super::super::online::Fx;
    use crate::net::Cmd;
    let mut m = main_menu();
    m.club.party = Party::Online;
    m.sel = m.main_at(Row::Challenge);
    let mut out = Vec::new();
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert!(out.contains(&Effect::Online(Fx::Net(Cmd::TeamUp(crate::net::TEAM_CHALLENGE)))), "{out:?}");
    assert_eq!(m.club.came, Some(Row::Challenge));
    assert_ne!(m.screen, Screen::Main);
    let mut out = Vec::new();
    m.chars_back(&mut out);
    assert_eq!((m.screen, m.main_rows()[m.sel], m.club.came), (Screen::Main, Row::Challenge, None));
    assert!(out.contains(&Effect::Online(Fx::Off)));
    // Match: a quick singles match
    m.sel = m.main_at(Row::Local);
    let mut out = Vec::new();
    m.main_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
    assert_eq!((m.club.came, m.doubles), (Some(Row::Local), false), "{out:?}");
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

/// On every view (wide, 4:3, a phone held up, Menu Size up to 1.5), with or without Continue, Rematch and online's
/// pills, the tab, the pills, the switch and the tiles stay in it and clear of each other, the tiles under the switch.
#[test]
fn the_layout_fits_every_view() {
    let meets = |[ax, ay, aw, ah]: [f32; 4], [bx, by, bw, bh]: [f32; 4]| {
        ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
    };
    let five = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily];
    let tail = [Row::Switch, Row::Mods, Row::Settings, Row::Extras, Row::Quit];
    let online = [Row::FindLobby, Row::JoinCode, Row::Online];
    let sets: Vec<Vec<Row>> = vec![
        [&five[..], &tail[..]].concat(),
        [&[Row::Continue, Row::Rematch][..], &five[..], &[Row::Update][..], &online[..], &tail[..]].concat(),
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
                parts.push(lay.switch_box());
                parts.push(lay.tab);
                parts.extend(lay.keys.into_iter().flatten());
                parts.extend(lay.tiles.iter().copied());
                let n = rows.len();
                assert_eq!(lay.tiles.len() + lay.pills.len() + 1, n, "{aspect} {k}: every row placed");
                for (i, &a) in parts.iter().enumerate() {
                    assert!(inside(a), "{aspect} {k} {n}: {a:?} out of {:?}", lay.view);
                    for &b in &parts[i + 1..] {
                        assert!(!meets(a, b), "{aspect} {k} {n}: {a:?} hits {b:?}");
                    }
                }
                let below = lay.switch_box()[1] + SWITCH_H;
                assert!(lay.tiles.iter().all(|t| t[1] >= below), "{aspect} {k} {n}");
            }
        }
    }
    // 4:3 at Menu Size 1: two columns at full size, the switch keyed, Daily spanning both
    let lay = lay(super::super::Grid::fit_at(4.0 / 3.0, 1.0).view, &sets[0]);
    assert!(lay.keys.is_some() && lay.tiles[0][3] == 60.0 && lay.tiles[4][2] == 2.0 * TILE_W + GAP);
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

/// B811: the Main Menu's back tab reads Title Screen (where Back leads), and its pill grows to fit the words rather
/// than squeeze them, however wide the font's letters are.
#[test]
fn back_tab_reads_title_screen_and_fits() {
    use super::super::{Draw, Tex, Text};
    let mut text = Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    for (i, c) in "<TitleScrn ".chars().enumerate() {
        // wide letters: the words need more than the layout's 150 units
        text.glyphs.insert(c, (i as f32 * 40.0, 0.0, 24.0));
    }
    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let rect = [20.0, 30.0, 150.0, 34.0];
    super::bar::tab(&mut d, rect);
    assert_eq!(super::bar::TAB_WORDS, "Title Screen");
    let pill = d.out.iter().filter(|q| q.tex == Tex::Solid).map(|q| q.dst[0] + q.dst[2]).fold(0.0, f32::max);
    let letters: Vec<_> = d.out.iter().filter(|q| q.tex == Tex::Font).collect();
    // the arrow and the words' twelve cells (the space has one here), at the full size (none squeezed), inside the pill
    assert_eq!(letters.len(), 13);
    let first = letters[1].dst[3];
    assert!(letters[1..].iter().all(|q| (q.dst[3] - first).abs() < 1e-3));
    let right = letters.iter().map(|q| q.dst[0] + q.dst[2]).fold(0.0, f32::max);
    assert!(pill > 150.0 + rect[0] && right < pill, "{pill} {right}");
    assert_eq!(d.hits.len(), 1);
    assert!((d.hits[0].rect[2] - (pill - rect[0])).abs() < 1e-3);
}
