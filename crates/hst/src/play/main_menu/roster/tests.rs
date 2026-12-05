//! Tests of the character select.

use super::*;

/// B573: a computer player's full card names its rank for the character and costume it has.
#[test]
fn a_com_card_shows_its_rank() {
    let mut m = Menu::default();
    m.players[1].modded = false;
    m.players[1].pick = 1;
    m.players[1].costume = 0;
    let (ch, k) = match m.pick(1) {
        (Who::Disc(c), k) => (c, k),
        _ => unreachable!(),
    };
    let row = hst_sim::ai::Choice::new(hst_sim::ai::menu_row(ch as u8, k as u8) as u32, ch as u8, m.doubles).row;
    let mut ranks = vec![0u8; row + 1];
    ranks[row] = 2;
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks, mods: Vec::new() };
    assert_eq!(com_line(&m, &text, 1), "COM - Lv 3");
}

/// B812: a mod computer player's rank is its AI row's (the row the match plays it on), not its body donor's.
#[test]
fn a_mod_com_card_ranks_by_its_ai_row() {
    let fake = crate::mods::Mod {
        dir: "mods/x".into(),
        id: "x".into(),
        name: "x".into(),
        source: String::new(),
        costumes: vec!["model/c00.glb".into()],
        donor: 3,
        hand: 1.0,
        base: 3,
        overrides: vec![],
        ai_row: 7,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None,
        voice_takes: None,
        upscale: true,
        build: Default::default(),
    };
    let mut m = Menu { mods: vec![fake], ..default() };
    m.put(1, Some(Who::Mod(0)));
    let (_, k) = m.pick(1);
    let row = |ch: usize| hst_sim::ai::Choice::new(hst_sim::ai::menu_row(ch as u8, k as u8) as u32, ch as u8, m.doubles).row;
    let (ai, donor) = (row(7), row(3));
    assert_ne!(ai, donor);
    let mut ranks = vec![0u8; ai.max(donor) + 1];
    ranks[ai] = 2;
    ranks[donor] = 1;
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks, mods: Vec::new() };
    assert_eq!(com_line(&m, &text, 1), "COM - Lv 3");
}

/// B666: four players on one tile: the tag row shrinks to the tile instead of leaving 4P's off; a row that fits
/// keeps its size.
#[test]
fn every_players_tag_fits_on_a_shared_tile() {
    let text = super::super::pointer::tests::text_with_mods(0);
    let d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: super::super::Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let widths: Vec<f32> = (1..=4).map(|q| d.width(&format!("{q}P"), 16.0 * PY * 0.72) + 6.0 * PX).collect();
    // a tile two full-size tags wide
    let tile = widths[0] + widths[1] + 4.0 * PX;
    let k = tag_scale(&widths, 2.0 * PX, tile - 2.0 * PX);
    assert!(k < 1.0, "four tags overflow a tile at full size");
    let total = widths.iter().sum::<f32>() * k + 3.0 * 2.0 * PX * k;
    assert!(total <= tile - 2.0 * PX + 1e-3, "{total}");
    assert_eq!(tag_scale(&widths[..1], 2.0 * PX, tile - 2.0 * PX), 1.0);
}

/// B425: the Get more chip's words: the longest that fits after the heading's, else one leaving them half the room.
#[test]
fn the_get_more_chip_takes_the_longest_words_that_fit() {
    let l = [150.0, 80.0, 50.0];
    assert_eq!(more_label(200.0, 400.0, 5.0, &l), 0);
    assert_eq!(more_label(200.0, 300.0, 5.0, &l), 1);
    assert_eq!(more_label(200.0, 260.0, 5.0, &l), 2);
    // too long a heading: the chip keeps no more than half the room
    assert_eq!(more_label(400.0, 200.0, 5.0, &l), 1);
    assert_eq!(more_label(400.0, 100.0, 5.0, &l), 2);
    assert_eq!(more_label(400.0, 40.0, 5.0, &l), 2);
}

/// B422: the header band across the card's top, M148: the preview straight over the grid, at every aspect and
/// column count.
#[test]
fn band_and_preview_in_the_card() {
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    for a in [0.4, 9.0 / 16.0, 4.0 / 3.0, 1.6, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let g = super::super::Grid::fit(a);
        for n in 1..=4 {
            let c = columns(g.view, n);
            for p in 0..n {
                let at = c.parts(p);
                assert_eq!((at.head[0], at.head[1], at.head[2]), (at.card[0], at.card[1], at.card[2]), "{a} {n}");
                assert!(at.head[1] + at.head[3] < at.pills[1], "{a} {n}");
                assert!(inside(at.preview, at.card) && at.preview[1] + at.preview[3] <= at.grid[1] + 1e-3, "{a} {n} {p}");
            }
        }
    }
}

/// M120: online, the other machines' compact cards no wider than `COMPACT_W` and never wider than a full column;
/// every column side by side inside the view, at every aspect and mix.
#[test]
fn compact_cards_leave_the_rest_to_the_rosters() {
    for a in [0.4, 9.0 / 16.0, 4.0 / 3.0, 1.6, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let g = super::super::Grid::fit(a);
        let [l, _, r, _] = g.view;
        for n in 2..=4 {
            for mask in 1..(1u8 << n) - 1 {
                let compact = std::array::from_fn(|p| mask >> p & 1 == 1);
                let c = columns_mixed(g.view, n, compact);
                let mut x = l;
                for (p, &small) in compact.iter().enumerate().take(n) {
                    let [cx, _, cw, _] = c.parts(p).card;
                    assert!(cx >= x - 1e-3 && cw > 0.0, "{a} {n} {mask} {p}");
                    if small {
                        assert!(cw <= COMPACT_W * PX + 1e-3 && cw <= c.first[2] + 1e-3, "{a} {n} {mask} {p}");
                    } else {
                        assert!((cw - c.first[2]).abs() < 1e-3, "{a} {n} {mask} {p}");
                    }
                    x = cx + cw;
                }
                assert!(x <= r + 1e-3, "{a} {n} {mask}");
            }
        }
    }
}

/// B934: 1P swaps its hand (Select), readies, adds 2P's computer player and moves the COM cursor onto Random, then
/// onto a character: the computer's card face (the 3D thumbnail, the name, the stats and the hand) follows the
/// hovered pick, not the card's own pick (1P's character, B216) that stays until ✕ (B799).
#[test]
fn a_com_card_face_follows_its_cursor() {
    use super::super::{Press, Screen, Quad};
    let press = |f: fn(&mut Press) -> &mut bool| {
        let mut k = Press::default();
        *f(&mut k) = true;
        k
    };
    let (ok, left, right, hand) = (press(|k| &mut k.ok), press(|k| &mut k.left), press(|k| &mut k.right), press(|k| &mut k.hand));
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    m.step(Dev::Keys, right); // from Random onto the first character
    m.step(Dev::Keys, hand);
    assert!(m.players[0].swap);
    m.step(Dev::Keys, ok);
    let q = (0..m.players()).find(|&q| m.add_com_slot(q)).unwrap();
    m.add_com_at(q, Dev::Keys, &mut Vec::new());
    assert_eq!(m.driven(Dev::Keys), Some(1));
    let card = m.players[1];
    assert!(!card.random);
    let t = super::super::pointer::tests::text_with_mods(0);
    let quads = |m: &Menu| -> Vec<Quad> { super::super::drawn(m, &t, &Bindings::default(), &[], 0, 0.0).out };
    let thumb = |m: &Menu| columns(super::super::Grid::fit(4.0 / 3.0).view, m.players()).parts(1).preview;
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    // the COM cursor onto the Random card ('?'): the card stays, its face is Random's
    m.step(Dev::Keys, left);
    m.step(Dev::Keys, left);
    assert_eq!(m.grid_cell(1), None, "the cursor on Random");
    assert_eq!(m.players[1], card, "B799: the card stays till ✕");
    let at = thumb(&m);
    let drawn = quads(&m);
    assert!(!drawn.iter().any(|q| q.tex == Tex::Preview(1)), "no 3D character on 2P's thumbnail while it hovers Random");
    assert!(drawn.iter().any(|q| q.tex == C02 && q.src == RANDOM_TILE && inside(q.dst, at)), "the '?' card on 2P's thumbnail");
    assert!(card_face(&m, 1).players[1].random, "the face is Random's (its name and hidden stats)");
    // onto a character other than the card's: that character, in the cursor's costume and hand
    m.step(Dev::Keys, right);
    m.step(Dev::Keys, right);
    m.step(Dev::Keys, right);
    let hovered = m.grid_cell(1);
    assert!(hovered.is_some() && hovered != m.cell(1));
    let face = card_face(&m, 1);
    assert_eq!(face.cell(1), hovered);
    assert_eq!(Some(face.who(1)), hovered, "the name, play style and stats are the hovered character's");
    assert!(!face.players[1].random);
    assert_eq!(super::super::previews::card_key(&m, 1), face.preview_pick(1), "the 3D preview draws the hovered character");
    assert!(quads(&m).iter().any(|q| q.tex == Tex::Preview(1)));
    // Select there flips the face's hand, not the card's
    let swap = card_face(&m, 1).players[1].swap;
    m.step(Dev::Keys, hand);
    assert_eq!(m.players[1].swap, card.swap, "the card's hand stays");
    assert_eq!(card_face(&m, 1).players[1].swap, !swap);
    assert_eq!(super::super::previews::card_swap(&m, 1), !swap, "the 3D preview mirrors with the cursor's hand");
}
