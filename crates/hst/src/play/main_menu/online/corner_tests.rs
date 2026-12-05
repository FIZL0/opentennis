use super::super::super::pointer::tests::text_with_mods;
use super::super::super::{Anchor, Grid};
use super::*;

/// `a` and `b` overlap (more than a hair).
fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    a[2] > 0.0 && b[2] > 0.0 && a[0] < b[0] + b[2] - 0.01 && b[0] < a[0] + a[2] - 0.01 && a[1] < b[1] + b[3] - 0.01 && b[1] < a[1] + a[3] - 0.01
}

/// B937: the lobby's top bar on a small window or a phone: the code pill shows the whole code (never squeezed, the
/// status chip never over it) and doesn't touch Copy link, Public or Singles / Doubles, host or guest, joinable or
/// not; the status still shows (its words, or at least its dot).
#[test]
fn the_lobby_code_shows_whole_beside_its_neighbours() {
    let text = text_with_mods(0);
    // desktop windows at Menu Size 1 (800x600 is 4:3), and a phone on its side or upright at its Auto Menu Size
    let views = [(4.0 / 3.0, 1.0), (5.0 / 4.0, 1.0), (16.0 / 10.0, 1.0), (16.0 / 9.0, 1.0), (19.5 / 9.0, 1.3), (16.0 / 9.0, 1.3), (9.0 / 16.0, 1.3), (4.0 / 3.0, 1.5)];
    for (aspect, k) in views {
        for host in [true, false] {
            for joinable in [true, false] {
                let mut m = Menu { screen: Screen::Lobby, grid: Grid::fit_at(aspect, k), ..Default::default() };
                super::super::sample(&mut m);
                (m.net.hosting, m.net.joinable, m.net.short) = (host, joinable, "K7QX".into());
                let [code, copy, public, mode] = m.lobby_bar();
                let at = format!("{aspect} k {k} host {host} joinable {joinable}");
                let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
                let f = corner_fit(&mut d, &m.net, code[0] + code[2], code[3], code[0]).unwrap_or_else(|| panic!("{at}: no pill"));
                let pill = [f.x, code[1], f.w, code[3]];
                for (name, b) in [("Copy link", copy), ("Public", public), ("Doubles", mode)] {
                    assert!(!meet(pill, b), "{at}: the code pill {pill:?} over {name} {b:?}");
                }
                let (_, value) = corner_words(&m.net);
                let need = d.width(&value, code[3] * 0.6);
                assert!(f.value[1] >= need - 0.01, "{at}: {value} squeezed into {} of {need}", f.value[1]);
                assert!(f.value[0] >= f.x && f.value[0] + f.value[1] <= f.x + f.w, "{at}: {value} {:?} out of the pill {pill:?}", f.value);
                assert_ne!(f.chip, ChipFit::Gone, "{at}: no status");
                let cw = chip(&mut d, &m.net, 0.0, 0.0, code[3] * 0.72, f.chip == ChipFit::Words, true);
                assert!(f.value[0] + f.value[1] <= f.chip_x, "{at}: the status chip at {} over {value} {:?}", f.chip_x, f.value);
                assert!(f.chip_x + cw <= f.x + f.w + 0.01, "{at}: the status chip out of the pill");
            }
        }
    }
}

/// B937: a wide view keeps the whole pill: the caption and the status chip's words.
#[test]
fn a_wide_lobby_keeps_the_caption_and_the_status_words() {
    let text = text_with_mods(0);
    let mut m = Menu { screen: Screen::Lobby, grid: Grid::fit_at(21.0 / 9.0, 1.0), ..Default::default() };
    super::super::sample(&mut m);
    (m.net.hosting, m.net.joinable, m.net.short) = (true, true, "K7QX".into());
    let [code, ..] = m.lobby_bar();
    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let f = corner_fit(&mut d, &m.net, code[0] + code[2], code[3], code[0]).unwrap();
    assert!(f.caption && f.chip == ChipFit::Words, "{f:?}");
}
