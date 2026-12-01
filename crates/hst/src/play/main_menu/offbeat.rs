//! B40g2 (concept, `concept/offbeat-rules`): the local confirm screen's Offbeat Rules. Select / − (keyboard: C) opens
//! a box over the screen with a pill per rule (`play::offbeat`): ↑↓ choose, ✕ (or a tap) turns it on or off (size, speed and stats: its next choice), ○ or
//! Select again closes it. The match gets them as `--offbeat`. Not online: the room doesn't carry them.

use super::pointer::Act;
use super::{Draw, Effect, Menu, Press, WHITE};

/// Each rule's pill, its choices' words (off first) and help line, in `Offbeat::ROWS`' order.
const RULES: [(&str, &[&str], &str); 8] = [
    ("Irregular bounce", ON_OFF, "Every bounce kicks off at an angle: up to 15° flatter and 15° to either side (20° for a lob)."),
    ("Slow motion", ON_OFF, "The whole point plays at two-thirds speed, from the serve to the last bounce."),
    ("Turbo rally", ON_OFF, "Each shot after the return speeds the rally up a tenth, up to double speed."),
    ("Ghost ball", ON_OFF, "The ball vanishes once it crosses the net; only its bounce gives it away."),
    ("Player size", &["Normal", "Tiny", "Big"], "Players shrink to half their height, or grow into giants. Their reach stays the same."),
    ("Player speed", &["Normal", "Fast", "Slow"], "Everyone runs 60% faster, or a good deal slower. The computer players plan for it too."),
    ("Sweet spot", ON_OFF, "Every hit, serve and dive lands on the sweet spot: no mistimed or mis-hit shots."),
    ("Everyone's stats", &["None", "F", "E", "D", "C", "B", "A"], "Every player gets the same grade in Serve, Stroke, Volley, Impact and Footwork."),
];
const ON_OFF: &[&str] = &["Off", "On"];
/// F32b: the box's last pill, First serve (`first_serve.rs`), after the rules; the box's pill count.
const FIRST_SERVE: usize = RULES.len();
const PILLS: usize = RULES.len() + 1;
const FIRST_SERVE_HELP: &str = "Who serves first. Random draws a player on court when both sides have a person.";
/// B616: each rule's short name on the strip's Rules cell (size and speed say their choice instead).
const CHIPS: [&str; 8] = ["Bounce", "Slow-mo", "Turbo", "Ghost", "", "", "Sweet spot", ""];

/// B616: the rules on, by their short names (Player size, speed and stats by their choice); B671a: the pause
/// panel's rules tab says them the same.
pub(in crate::play) fn chips(o: &crate::play::offbeat::Offbeat) -> Vec<&'static str> {
    (0..RULES.len())
        .filter_map(|i| match (i, o.get(i)) {
            (_, 0) => None,
            (4, c) => Some(["Tiny", "Big"][(c as usize - 1).min(1)]),
            (5, c) => Some(["Fast", "Slow"][(c as usize - 1).min(1)]),
            (7, c) => Some(["All F", "All E", "All D", "All C", "All B", "All A"][(c as usize - 1).min(5)]),
            _ => Some(CHIPS[i]),
        })
        .collect()
}

impl Menu {
    /// The legend's word for Select on the confirm screen: the rules, and how many are on.
    pub(super) fn rules_label(&self) -> Option<&'static str> {
        let on = (0..RULES.len()).filter(|&i| self.offbeat.get(i) > 0).count() + (self.first_serve_choice() > 0) as usize;
        (!self.online()).then(|| ["Rules", "Rules (1 on)", "Rules (2 on)", "Rules (3 on)", "Rules (4 on)", "Rules (5 on)", "Rules (6 on)", "Rules (7 on)", "Rules (8 on)", "Rules (9 on)"][on])
    }

    /// The confirm screen's press with the rules box in mind: Select opens it; while it's up it takes every press.
    /// False: not the box's.
    pub(super) fn rules_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(at) = self.rules else {
            // B616: ✕ on the strip's Rules cell opens it too
            if (k.hand || k.ok && !k.name && self.sel == self.rules_row()) && !self.online() {
                self.rules = Some(0);
                out.push(Effect::Sound(2));
                return true;
            }
            return false;
        };
        if k.back || k.hand {
            self.rules = None;
            out.push(Effect::Sound(1));
        } else if k.ok && at == FIRST_SERVE {
            self.cycle_first_serve();
            out.push(Effect::Sound(0));
        } else if k.ok {
            self.offbeat.cycle(at);
            out.push(Effect::Sound(0));
        } else if k.up || k.down {
            let n = PILLS;
            self.rules = Some(if k.up { (at + n - 1) % n } else { (at + 1) % n });
            out.push(Effect::Sound(0));
        }
        true
    }

    /// B616: the confirm screen's row of the strip's Rules cell: after the plates' (local only).
    pub(super) fn rules_row(&self) -> usize {
        super::CONFIRM_ROWS + self.players()
    }

    /// B616: the rules on, as the Rules cell's chips say them (Player size and speed by their choice).
    pub(super) fn rules_on(&self) -> Vec<&'static str> {
        chips(&self.offbeat)
    }

    /// F28: the Gauntlet Setup page's press while the box is up: as on the confirm screen, but on the run's own rules
    /// (`gauntlet.rules`: Play's stay as they are), First serve over the run's players on court. False: the box is
    /// closed.
    pub(super) fn gauntlet_rules_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(at) = self.rules else { return false };
        let n = self.gauntlet_court_players();
        let r = &mut self.gauntlet.rules;
        if k.back || k.hand {
            self.rules = None;
            out.push(Effect::Sound(1));
        } else if k.ok && at == FIRST_SERVE {
            r.cycle_serve(n);
            out.push(Effect::Sound(0));
        } else if k.ok {
            r.offbeat.cycle(at);
            out.push(Effect::Sound(0));
        } else if k.up || k.down {
            self.rules = Some(if k.up { (at + PILLS - 1) % PILLS } else { (at + 1) % PILLS });
            out.push(Effect::Sound(0));
        }
        true
    }

    /// `--offbeat` for the match, none online or with every rule off.
    pub(super) fn offbeat_flags(&self) -> Vec<String> {
        match self.offbeat.flag() {
            Some(f) if !self.online() => vec!["--offbeat".into(), f],
            _ => vec![],
        }
    }
}

/// The rules box over the confirm screen, while it's up: a centred box (it keeps its shape at any window size), a
/// pill per rule with its On / Off, the chosen rule's help under them.
pub(super) fn draw(d: &mut Draw, m: &Menu) {
    let Some(at) = m.rules else { return };
    draw_box(d, at, &m.offbeat, m.first_serve_choice());
}

/// F28: the box over the Gauntlet Setup page, on the run's own rules.
pub(super) fn draw_gauntlet(d: &mut Draw, m: &Menu) {
    let Some(at) = m.rules else { return };
    let r = &m.gauntlet.rules;
    draw_box(d, at, &r.offbeat, r.serve(m.gauntlet_court_players()));
}

/// The box with rule `at` chosen, the rules `o` and First serve choice `serve`.
fn draw_box(d: &mut Draw, at: usize, o: &crate::play::offbeat::Offbeat, serve: u8) {
    d.anchor = super::Anchor::Span;
    d.q(super::Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::Anchor::Centre;
    d.popup(Some(Act::Press(Press { back: true, ..Default::default() })));
    let (sw, sh) = (300.0, 104.0 + 32.0 * PILLS as f32);
    let (sx, sy) = (320.0 - sw / 2.0, 224.0 - sh / 2.0);
    d.box3([sx, sy, sw, sh], 14.0, [Some(super::INK), Some(WHITE), Some(super::CREAM)], 128.0);
    d.label("Offbeat Rules", sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, super::BROWN);
    for (i, (name, choices, _)) in RULES.iter().enumerate() {
        let rect = [sx + 10.0, sy + 40.0 + 32.0 * i as f32, sw - 20.0, 27.0];
        let words = format!("{name}: {}", choices[o.get(i) as usize]);
        super::side_button(d, rect, &words, at == i, false);
        d.hit(rect, Act::Row(i, Press { ok: true, ..Default::default() }));
    }
    // F32b: First serve, Random or a player on court
    let rect = [sx + 10.0, sy + 40.0 + 32.0 * FIRST_SERVE as f32, sw - 20.0, 27.0];
    let words = format!("First serve: {}", super::first_serve::CHOICES[serve as usize]);
    super::side_button(d, rect, &words, at == FIRST_SERVE, false);
    d.hit(rect, Act::Row(FIRST_SERVE, Press { ok: true, ..Default::default() }));
    let help = RULES.get(at).map_or(FIRST_SERVE_HELP, |r| r.2);
    for (k, l) in super::wrap(help, 52).iter().take(2).enumerate() {
        d.label(l, sx + sw / 2.0, sy + sh - 52.0 + 12.0 * k as f32, 10.0, sw - 20.0, super::BROWN);
    }
    let note = "Rules can be mixed. Size, speed and stats: press again for the next choice.";
    d.label(note, sx + sw / 2.0, sy + sh - 22.0, 9.0, sw - 20.0, super::BROWN);
}

/// The rules box's pointer rows: a hover chooses the rule (`Menu::choose`).
pub(super) fn choose(m: &mut Menu, i: usize) -> Option<usize> {
    m.rules.replace(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::offbeat::Offbeat;
    use super::super::{Dev, Screen};

    /// Select opens the box, ✕ turns the chosen rule on, ↓ ✕ the next, ○ closes it; the match gets them as
    /// `--offbeat`, and nothing online.
    #[test]
    fn the_rules_box_sets_the_matchs_rules() {
        let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], sel: 0, ..Default::default() };
        let press = |f: fn(&mut Press)| {
            let mut k = Press::default();
            f(&mut k);
            k
        };
        let mut out = vec![];
        assert!(!m.rules_step(press(|k| k.ok = true), &mut out), "closed: ✕ isn't the box's");
        assert!(m.rules_step(press(|k| k.hand = true), &mut out));
        assert_eq!(m.rules, Some(0));
        m.rules_step(press(|k| k.ok = true), &mut out);
        m.rules_step(press(|k| k.down = true), &mut out);
        m.rules_step(press(|k| k.down = true), &mut out);
        m.rules_step(press(|k| k.ok = true), &mut out);
        m.rules_step(press(|k| k.back = true), &mut out);
        assert_eq!(m.rules, None);
        assert_eq!(m.offbeat, Offbeat { irregular: true, turbo: true, ..Default::default() });
        assert_eq!(m.offbeat_flags(), ["--offbeat", "irregular,turbo"]);
        assert_eq!(m.rules_label(), Some("Rules (2 on)"));
    }
}
