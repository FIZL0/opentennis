use super::super::pointer::tests::text_with_mods;
use super::super::{Bindings, Grid, drawn};
use super::*;

/// The back pill's hit (B911: the title tab's, window-wide) as drawn, if any.
fn pill(m: &Menu) -> Option<[f32; 4]> {
    let t = text_with_mods(0);
    let d = drawn(m, &t, &Bindings::default(), &[], 0, 0.0);
    let back = super::super::pointer::press(|k| k.back = true);
    d.hits.iter().filter(|h| h.act == back).find(|h| h.anchor == super::super::Anchor::Span).map(|h| h.rect)
}

/// B819: the Online lobby (the lobby and its character select) has a Back to tap at any aspect (B911: its title
/// tab, `title_tab_tests` keeps it clear of the top bar's buttons); tapping it steps back out of the lobby (1P's pick undone, then the
/// leave prompt, as ○ does).
#[test]
fn the_back_pill_backs_out_of_the_online_lobby() {
    for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
        for screen in [Screen::Lobby, Screen::Chars] {
            let mut m = Menu { screen, grid: Grid::fit(aspect), ..Default::default() };
            sample(&mut m);
            m.net.joinable = false;
            m.seats[0] = Some(super::super::Dev::Keys);
            let [l, _, r, _] = m.grid.view;
            let band = band_h(&m, r - l - 2.0 * super::super::roster::MARGIN * super::super::roster::PX);
            assert!(band > 0.0, "the relay's band shows");
            // B911: Back is the shared title tab's tap (it hangs from the window's top, the relay's band under it)
            let p = pill(&m).unwrap_or_else(|| panic!("{aspect} {screen:?}: no back pill"));
            assert!(p[1] < 0.0, "{aspect} {screen:?}: back {p:?} not the title tab's");
            let mut steps = 0;
            while m.net.leave.is_none() && matches!(m.screen, Screen::Lobby | Screen::Chars) {
                let at = pill(&m).expect("the pill stays until the lobby is left");
                m.point(super::super::Dev::Keys, super::super::pointer::Act::Press(Press { back: true, ..Default::default() }), true);
                assert!(at[2] > 0.0);
                steps += 1;
                assert!(steps < 5, "{aspect} {screen:?}: the pill never leaves the lobby");
            }
            // with nobody else here it asks too (B908: Keep open goes round the menus with the lobby); Leave leaves
            let mut m = Menu { screen, grid: Grid::fit(aspect), ..Default::default() };
            sample(&mut m);
            let r = m.net.room.as_mut().unwrap();
            r.seats = vec![r.seats[0].clone(), None, None, None];
            (r.ready, r.picking) = (Default::default(), Default::default());
            r.names.retain(|p, _| p == "host");
            m.seats[0] = Some(super::super::Dev::Keys);
            for _ in 0..4 {
                if m.net.leave.is_some() {
                    assert!(m.leave_rows().contains(&"Keep open"), "{aspect} {screen:?}");
                    m.net.ask_row = 0;
                    m.step(super::super::Dev::Keys, Press { ok: true, ..Default::default() });
                }
                if !matches!(m.screen, Screen::Lobby | Screen::Chars) {
                    break;
                }
                pill(&m).unwrap_or_else(|| panic!("{aspect} {screen:?} no pill: room {} online {} leave {:?}", m.net.room.is_some(), m.online(), m.net.leave));
                m.point(super::super::Dev::Keys, super::super::pointer::Act::Press(Press { back: true, ..Default::default() }), true);
            }
            assert!(!matches!(m.screen, Screen::Lobby | Screen::Chars), "{aspect} {screen:?}: still in the lobby: {:?}", m.screen);
        }
    }
}
