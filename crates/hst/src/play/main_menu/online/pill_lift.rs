//! F135a: this machine's own card in the lobby keeps its Costume (◀ ▶) and Hand pills tappable: `lobby::over` hits the
//! whole card after the select's columns drew them, so without this a tap on a pill only focused the card. Each pill's
//! tap focuses its card and presses its button there, as L1 / R1 / Select do on the focused own card. The band's Leave
//! pill keeps its tap too (○, leaving the lobby, as its Leave button).

use super::super::super::pointer::{Act, Hit};
use super::{Draw, Item, Menu, Press, Screen};

/// The pills' taps moved on top of the seats' cards, each as a press on its own card's item.
pub(super) fn lift(d: &mut Draw, m: &Menu) {
    if m.screen != Screen::Lobby {
        return;
    }
    let g = m.lobby_geo();
    let items = m.items();
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] && r[1] >= c[1] && r[0] + r[2] <= c[0] + c[2] && r[1] + r[3] <= c[1] + c[3];
    let mut lifted = vec![];
    for h in &d.hits {
        let Act::Press(k) = h.act else { continue };
        // the band's Leave (this machine's keyboard seat): ○ as it is, over the card
        if k == (Press { back: true, ..Default::default() }) {
            if g.plates.iter().enumerate().any(|(i, c)| m.mine(i) && inside(h.rect, *c)) {
                lifted.push(*h);
            }
            continue;
        }
        // the card's own pills only: the header's name tap is Start on the lobby, the tile's star its handicap
        if !(k.prev || k.next || k.hand) || k.ok || k.name || k.card {
            continue;
        }
        let seat = g.plates.iter().enumerate().find(|(i, c)| m.mine(*i) && inside(h.rect, **c)).map(|(i, _)| i);
        let Some(item) = seat.and_then(|s| items.iter().position(|it| *it == Item::Seat(s))) else { continue };
        lifted.push(Hit { act: Act::Row(item, k), ..*h });
    }
    d.hits.extend(lifted);
}
