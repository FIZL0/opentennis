//! B816b: the hover's look on home: the chosen tile wears one clean border (filled shapes, no thin outlines to shimmer
//! as it breathes), and the hovered switch puts nothing behind the strip, its chosen part lifted instead.

use super::*;

fn text() -> Text {
    Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() }
}

fn draw(text: &Text) -> Draw<'_> {
    Draw { out: Vec::new(), text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 }
}

fn home() -> Menu {
    Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], p1: Some(Dev::Keys), ..Default::default() }
}

/// The chosen tile, at rest and mid-breath: no outline quad round it, its white edge and gold band whole shapes.
#[test]
fn the_chosen_tile_has_one_clean_border() {
    let text = text();
    let m = home();
    let rows = m.main_rows();
    let lay = lay(m.grid.view, &rows);
    let [x, y, w, h] = lay.tiles[0];
    for t in [0.0, 0.3, 0.52, 1.1] {
        let mut d = draw(&text);
        tiles(&mut d, &m, &text, &rows, 0, &lay, t);
        // what's drawn round the first tile (wider than it on every side)
        let round: Vec<_> = d.out.iter().filter(|q| q.tex == Tex::Solid && q.dst[0] < x - 1.0 && q.dst[1] < y - 1.0 && q.dst[0] + q.dst[2] > x + w + 1.0 && q.dst[1] + q.dst[3] > y + h + 1.0).collect();
        assert_eq!(round.len(), 2, "t {t}: the white edge and the gold band");
        assert!(round.iter().all(|q| q.rim == 0.0), "t {t}: no outlines");
        assert_eq!((round[0].rgb, round[1].rgb), (WHITE, GOLD), "t {t}");
        // inside the gap to the next tile on every side, mid-breath too: no overlap
        let [ox, oy, ow, oh] = round[0].dst;
        let reach = (x - ox).max(y - oy).max(ox + ow - x - w).max(oy + oh - y - h);
        assert!(reach < GAP / 2.0 + 2.0 && reach < GAP - 2.0, "t {t}: reaches {reach}");
    }
}

/// Hovered, the switch draws nothing under the whole strip; its chosen part sits higher and wider than at rest.
#[test]
fn the_hovered_switch_lifts_its_part_not_a_band() {
    let text = text();
    let mut m = home();
    let rows = m.main_rows();
    m.sel = m.main_at(Row::Switch);
    let lay = lay(m.grid.view, &rows);
    let [sx, _, sw, _] = lay.switch_box();
    let chosen = |focused: bool| {
        let mut d = draw(&text);
        switch::draw(&mut d, &m, &lay, focused, 0.0);
        assert!(!d.out.iter().any(|q| q.tex == Tex::Solid && q.dst[0] < sx + 1.0 && q.dst[0] + q.dst[2] > sx + sw - 1.0), "no band behind the strip");
        d.out.iter().filter(|q| q.tex == Tex::Solid).map(|q| q.dst).next().unwrap()
    };
    let (rest, hover) = (chosen(false), chosen(true));
    assert!(hover[1] < rest[1] && hover[2] > rest[2], "{rest:?} {hover:?}");
    // the ring stays clear of the next part
    let next = lay.switch[1];
    assert!(hover[0] + hover[2] < next[0] - 1.0, "{hover:?} {next:?}");
}
