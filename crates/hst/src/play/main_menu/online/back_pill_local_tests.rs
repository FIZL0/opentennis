use super::super::pointer::tests::text_with_mods;
use super::super::{Bindings, Dev, Grid, drawn};
use super::*;

/// B819: on the local Ready to play? the back pill is a press of Back, as ○ is: a tap on it goes back to the select.
#[test]
fn the_back_pill_on_ready_to_play_goes_back() {
    for aspect in [4.0 / 3.0, 16.0 / 9.0] {
        let mut m = Menu { screen: Screen::Confirm, grid: Grid::fit(aspect), seats: [Some(Dev::Keys), None, None, None], ..Default::default() };
        m.players.iter_mut().take(2).for_each(|p| p.ready = true);
        let t = text_with_mods(0);
        let d = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
        let back = super::super::pointer::press(|k| k.back = true);
        let hits: Vec<_> = d.hits.iter().filter(|h| h.act == back && h.rect[1] < m.grid.view[1] + 60.0).collect();
        assert_eq!(hits.len(), 1, "{aspect}: one back target up top, the pill");
        m.point(Dev::Keys, back, true);
        assert_eq!(m.screen, Screen::Chars, "{aspect}");
    }
}
