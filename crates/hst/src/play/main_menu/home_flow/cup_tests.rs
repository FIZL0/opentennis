//! B946: a cup's match ends on Next Match (on to the cup's Standings), never Rematch; any other match keeps its own
//! result screen.

use super::super::{Menu, Screen, tour::Page};
use crate::play::match_stats::next::{self, Next};

/// A Tournament's match under way: the result screen's choices are the cup's (Next Match only, no Rematch); back from
/// it the Standings are up and the cup's choices are off again; a match that isn't a cup's never gets them.
#[test]
fn cup_match_result_screen_offers_next_match_not_rematch() {
    let mut m = Menu { screen: Screen::Playing, ..Menu::default() };
    assert!(!m.cup_end_menu(), "a match that isn't a cup's");
    m.tour.playing = Some((0, 0));
    assert!(m.cup_end_menu(), "a cup's match");
    assert_eq!(next::cup_pills(), [Next::NextMatch]);
    assert!(!next::cup_pills().contains(&Next::Rematch));
    // back from it: the cup's Standings (whatever was picked), its choices off
    m.screen = Screen::Main;
    m.after_result(&mut Vec::new());
    assert_eq!((m.screen, m.tour.page, m.tour.playing), (Screen::Tournament, Page::Standings, None));
    assert!(!m.cup_end_menu());
    // the flag `after_result` set while the cup's match was still marked, off for the other tests
    next::set_cup(false);
}
