//! The costume and hand pills of a column's top.

#[allow(unused_imports)]
use super::*;

/// The costume and hand pills side by side in `[x, y, w, h]`; taps on them when `mine`. M128: beside the thumbnail,
/// their words the long ones ("Costume 2", "Right-handed") where they fit, else the short ones ("2", "Right"), else the
/// whole pair shrunk to fit. F154b: in a box two rows high (a wide card's) the hand's goes under the costume's, both in
/// the short words.
#[allow(clippy::too_many_arguments)]
pub(super) fn pills(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, p: usize, [x, y, w, h]: [f32; 4], mine: bool) {
    let pl = m.players[p];
    // a computer player's keys are those of the human picking for it (else 1P's)
    let driver = m.seats.iter().flatten().copied().find(|&d| m.driven(d) == Some(p));
    let dev = match m.seats[p].or(driver).or_else(|| m.lead()) {
        Some(Dev::Pad(e)) => m.art_pad(e),
        _ => None,
    };
    let keys = !pl.ready && (m.seats[p].is_some() || driver.is_some());
    // a character with one costume (a mod's): the costume pill greyed, no key caps, no taps
    let one = !pl.random && m.costumes(m.who(p)) == 1;
    let left = m.hand(text, p) < 0.0;
    let costume = [
        // B800: a computer player's pill on the Random card picks its difficulty
        if let Some(r) = m.random_rank_name(p) { r.to_string() } else if pl.random { "Costume ?".to_string() } else if m.blocked(p) { "Taken".to_string() } else { format!("Costume {}", pl.costume + 1) },
        if let Some(r) = m.random_rank_name(p) { r.to_string() } else if pl.random { "?".to_string() } else if m.blocked(p) { "Taken".to_string() } else { (pl.costume + 1).to_string() },
    ];
    let hand = [
        if pl.random { "Hand ?" } else if left { "Left-handed" } else { "Right-handed" },
        if pl.random { "?" } else if left { "Left" } else { "Right" },
    ];
    let names = |a: legend::Act| legend::button_names(dev, a, bind);
    let cn = names(legend::Act::Costume);
    let (l1, r1) = (cn.first().cloned().unwrap_or_default(), cn.get(1).cloned().unwrap_or_default());
    let sel = names(legend::Act::Hand).first().cloned().unwrap_or_default();
    use GamepadButton::{LeftTrigger, RightTrigger, Select};
    // the pair's natural widths at scale `k`, with words `i`
    let (ts, gh, icon, pad, gap) = (13.0 * PY, 16.0 * PY, 16.0 * PX, 6.0 * PX, 4.0 * PX);
    let chips = |d: &Draw, b: GamepadButton, a: &str, k: f32| match key_w(d, dev, b, a, gh * k) {
        cw if keys && !(one && b != Select) && cw > 0.0 => cw + gap * k,
        _ => 0.0,
    };
    let widths = |d: &Draw, i: usize, k: f32| {
        let cw = (pad + icon + gap) * k + chips(d, LeftTrigger, &l1, k) + d.width(&costume[i], ts * k) + gap * k + chips(d, RightTrigger, &r1, k) + (pad - gap) * k;
        let hw = pad * k + d.width(hand[i], ts * k) + gap * k + chips(d, Select, &sel, k) + (pad - gap) * k;
        (cw, hw)
    };
    let stacked = h > 1.5 * PILL * PY;
    let between = 8.0 * PX;
    let fits = |(cw, hw): (f32, f32)| cw + hw + between <= w;
    let i = if !stacked && fits(widths(d, 0, 1.0)) { 0 } else { 1 };
    let (cw0, hw0) = widths(d, i, 1.0);
    let k = if stacked { w / cw0.max(hw0) } else { (w - between) / (cw0 + hw0) }.min(1.0);
    let (cw, hw) = widths(d, i, k);
    let (ts, gh, icon, pad, gap) = (ts * k, gh * k, icon * k, pad * k, gap * k);
    let row = if stacked { PILL * PY } else { h };
    let ph = row * k.max(0.75);
    let foot = y + h - (row + ph) / 2.0;
    let y = y + (row - ph) / 2.0;
    // the costume pill; B471: the main menu's grey buttons, white key caps
    let cb = [x, y, cw, ph];
    let grey = hex(look::GREY);
    look::outlined_pill(d, cb, grey, 2.0);
    let mut cx = x + pad;
    // B1077: the costume pill's T-shirt in the seat's colour, as before F132's icon pass
    let shirt_h = icon * 0.9 * PY / PX;
    shirt(d, [cx, y + (ph - shirt_h) / 2.0, icon, shirt_h], seat(p).ring, grey);
    cx += icon + gap;
    if chips(d, LeftTrigger, &l1, k) > 0.0 {
        cx += key(d, dev, LeftTrigger, &l1, [cx, y + (ph - gh) / 2.0], gh) + gap;
    }
    d.text(&costume[i], cx, y + (ph - ts) / 2.0, ts, if (m.blocked(p) && !pl.random) || one { [70.0; 3] } else { WHITE });
    cx += d.width(&costume[i], ts) + gap;
    if chips(d, RightTrigger, &r1, k) > 0.0 {
        key(d, dev, RightTrigger, &r1, [cx, y + (ph - gh) / 2.0], gh);
    }
    // the hand pill, at the right end, or under the costume's
    let (hx, y) = if stacked { (x, foot) } else { (x + w - hw, y) };
    let hb = [hx, y, hw, ph];
    look::outlined_pill(d, hb, grey, 2.0);
    let mut cx = hx + pad;
    d.text(hand[i], cx, y + (ph - ts) / 2.0, ts, WHITE);
    cx += d.width(hand[i], ts) + gap;
    if chips(d, Select, &sel, k) > 0.0 {
        key(d, dev, Select, &sel, [cx, y + (ph - gh) / 2.0], gh);
    }
    // F6 / B800: a computer player's pill on Random takes taps too (its difficulty, Random)
    // F136: on a touch screen the costume's own < and > buttons take these taps (`touch_band`)
    let halves = !m.costume_arrows(p, mine);
    if halves && mine && !pl.ready && pl.random && m.com_on_random(p) {
        d.hit([cb[0], cb[1], cb[2] / 2.0, ph], pointer::press(|k| k.prev = true));
        d.hit([cb[0] + cb[2] / 2.0, cb[1], cb[2] / 2.0, ph], pointer::press(|k| k.next = true));
    }
    if mine && !pl.ready && !pl.random {
        if !one && halves {
            d.hit([cb[0], cb[1], cb[2] / 2.0, ph], pointer::press(|k| k.prev = true));
            d.hit([cb[0] + cb[2] / 2.0, cb[1], cb[2] / 2.0, ph], pointer::press(|k| k.next = true));
        }
        d.hit(hb, pointer::press(|k| k.hand = true));
    }
}

/// B306: a T-shirt drawn from quads in `rgb` with an ink outline, filling `[x, y, w, h]`: the body, two sleeves
/// tilted out, a neck cut out in the pill's colour `bg`.
fn shirt(d: &mut Draw, [x, y, w, h]: [f32; 4], rgb: [f32; 3], bg: [f32; 3]) {
    const INK: [f32; 3] = [15.0; 3];
    let parts = [
        ([x + w * 0.24, y + h * 0.1, w * 0.52, h * 0.9], 0.0),
        ([x + w * 0.02, y + h * 0.14, w * 0.36, h * 0.3], -0.6),
        ([x + w * 0.62, y + h * 0.14, w * 0.36, h * 0.3], 0.6),
    ];
    for (k, rgb) in [(1.5, INK), (0.0, rgb)] {
        for ([px, py, pw, ph], a) in parts {
            d.q(Tex::Solid, [0.0; 4], [px - k, py - k, pw + 2.0 * k, ph + 2.0 * k], rgb, 128.0);
            d.out.last_mut().unwrap().angle = a;
        }
    }
    for (r, rgb) in [(w * 0.14 + 1.5, INK), (w * 0.14, bg)] {
        d.disc([x + w / 2.0 - r, y + h * 0.1 - r, 2.0 * r, 2.0 * r], rgb);
    }
}
