use super::*;

fn main_menu() -> Menu {
    let mut m = Menu {
        screen: Screen::Main,
        ..Default::default()
    };
    m.sel = m.main_at(Row::Local);
    m
}

#[test]
fn left_right_cross_the_columns() {
    let mut m = main_menu();
    let rows = m.main_rows();
    let n = shown(&rows).len();
    let lines = n.div_ceil(2);
    let mut out = Vec::new();
    let start = m.sel;
    assert!(m.club_step(
        Dev::Keys,
        Press {
            right: true,
            ..Default::default()
        },
        &mut out
    ));
    let t = shown(&rows).iter().position(|&(i, _)| i == start).unwrap();
    assert_eq!(m.sel, shown(&rows)[t % lines + lines].0);
    assert!(m.club_step(
        Dev::Keys,
        Press {
            left: true,
            ..Default::default()
        },
        &mut out
    ));
    assert_eq!(m.sel, start);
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

/// On every view (wide, 4:3, a phone held up, Menu Size up to 1.5) the tiles, the card and Quit stay
/// in it and clear of each other.
#[test]
fn the_layout_fits_every_view() {
    let meets = |[ax, ay, aw, ah]: [f32; 4], [bx, by, bw, bh]: [f32; 4]| {
        ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
    };
    for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 19.5 / 9.0, 9.0 / 19.5] {
        for k in [1.0, 1.25, 1.5] {
            let view = super::super::Grid::fit_at(aspect, k).view;
            for n in 1..=9 {
                let lay = lay(view, n);
                let [l, t, r, b] = lay.view;
                let inside = |[x, y, w, h]: [f32; 4]| x >= l && y >= t && x + w <= r && y + h <= b;
                let quit = [lay.quit[0], lay.quit[1], 120.0, 30.0];
                let mut parts = vec![quit];
                parts.extend(lay.card.map(|c| c.0));
                assert!(
                    parts.iter().all(|&p| inside(p)) && inside(lay.tab),
                    "{aspect} {k} {n}"
                );
                for &tile in &lay.tiles {
                    assert!(
                        inside(tile) && tile[1] >= t + 58.0,
                        "{aspect} {k} {n}: {tile:?} in {:?}",
                        lay.view
                    );
                    assert!(
                        parts.iter().all(|&p| !meets(tile, p)),
                        "{aspect} {k} {n}: {tile:?} hits {parts:?}"
                    );
                }
            }
        }
    }
    // 4:3 at Menu Size 1: the full card beside two columns, the tiles at their full height
    let lay = lay(super::super::Grid::fit_at(4.0 / 3.0, 1.0).view, 7);
    assert!(lay.card.is_some_and(|c| c.1) && lay.tiles[0][3] == 60.0);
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
