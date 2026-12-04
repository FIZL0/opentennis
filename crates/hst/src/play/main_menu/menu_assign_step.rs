//! The controllers screen's presses.
use super::*;

impl Menu {
    /// The controllers screen: seats, computers, Keep / Undo (`host`: the device that drives it).
    pub(super) fn assign_step(&mut self, dev: Dev, k: Press, host: Option<Dev>, out: &mut Vec<Effect>) {
        use Effect::*;
        let n = self.players();
        let seated = self.seats[..n].iter().position(|s| *s == Some(dev));
        if host != Some(dev) && seated == Some(self.first_seat()) && k != Press::default() {
            // a controller moved onto 1P takes the screen over at its first press (user 2026-10-21: B437 left it
            // stuck there, not even Done working, until the one that moved it left)
            (self.assign_lead, self.held) = (None, false);
            return self.assign_step(dev, k, Some(dev), out);
        }
        if host == Some(dev) {
            let p = self.sel.min(n - 1);
            self.held &= self.pickable(p);
            if let Some(a) = self.keep {
                // over a match, ○ after a change: Keep / Undo (○ again stays on the screen)
                if k.up || k.down || k.left || k.right {
                    self.keep = Some(1 - a);
                    out.push(Sound(0));
                } else if k.ok {
                    self.keep = None;
                    self.assign_leave(a == 0, host, out);
                } else if k.back {
                    self.keep = None;
                    out.push(Sound(1));
                }
            } else if k.ok && seated.is_none() && self.open(p) && !(self.online() && p >= self.local_max()) {
                // a driver that gave up its seat takes the focused free one back
                self.seats[p] = Some(dev);
                out.push(Sound(2));
            } else if k.ok && (self.held || self.pickable(p)) {
                // ✕ picks up the focused seat's controller, or puts it down
                self.held = !self.held;
                out.push(Sound(if self.held { 2 } else { 1 }));
            } else if k.name {
                // Start (a pad's Start, N); ✕ only selects
                self.assign_leave(true, host, out);
            } else if self.held && (k.left || k.right) {
                // the held controller trades places with the next seat that way (1P is never left empty)
                if let Some((p, q)) = self.host_swap(k.right) {
                    // B437: the swap is shown at once, but this device drives the screen until it leaves
                    self.assign_lead = host;
                    self.seats.swap(p, q);
                    if !self.paused {
                        self.bots.swap(p, q);
                    }
                    self.sel = q;
                    out.push(Sound(0));
                }
            } else if self.held && k.back {
                self.held = false;
                out.push(Sound(1));
            } else if !self.held && (k.left || k.right || k.up || k.down) {
                // the focus goes about the cards as they lie (two rows of two on a tall view)
                let per = self.assign_per();
                let (row, col) = (p / per, p % per);
                self.sel = if k.left || k.right {
                    row * per + if k.right { (col + 1) % per } else { (col + per - 1) % per }
                } else if per < n {
                    (p + per) % n
                } else {
                    p
                };
                if self.sel != p {
                    out.push(Sound(0));
                }
            } else if k.page && self.drop_seat(p) {
                out.push(Sound(1));
            } else if k.card && self.drop_in_toggle(p) {
                // F75: over a paused match, a person's seat to the computer or a computer's opened for a controller
                out.push(Sound(if self.bots[p] { 1 } else { 2 }));
            } else if k.card && self.can_bot(p) {
                // B216: △ adds a computer player to the focused empty seat (or takes it off)
                self.bots[p] = !self.bots[p];
                out.push(Sound(if self.bots[p] { 2 } else { 1 }));
            } else if k.back && self.paused && self.assign_was.is_some_and(|w| w != (self.seats, self.bots)) {
                self.keep = Some(0);
                out.push(Sound(2));
            } else if k.back {
                self.assign_leave(false, host, out);
            }
        } else if k.ok && dev == Dev::Keys && let Some(q) = self.keys_target(seated) {
            // the keyboard's ✕ takes the seat the pointer / 1P's focus is on: a free one, or 1P's from a pad
            // (which goes to the keyboard's old seat, else the first free one, else off)
            let bumped = self.seats[q].take();
            if let Some(s) = seated {
                self.seats[s] = bumped;
            } else if let Some(f) = (0..n).find(|&f| self.open(f) && f != q && !(self.online() && f >= self.local_max())) {
                self.seats[f] = bumped;
            }
            self.seats[q] = Some(dev);
            self.assign_lead = None;
            self.held = false;
            out.push(Sound(2));
        } else if k.ok && seated.is_none() {
            let n = if self.online() { self.local_max() } else { n };
            if let Some(p) = (0..n).find(|&p| self.seats[p].is_none() && !self.bots[p]) {
                if p == 0 {
                    // concept: a new controller takes 1P (left by the old one): it drives from here
                    (self.assign_lead, self.p1) = (None, Some(dev));
                }
                self.seats[p] = Some(dev);
                out.push(Sound(2));
            } else if self.drop_in_join(dev) {
                // F75: over a paused match, a free controller takes a computer player's seat
                out.push(Sound(2));
            }
        } else if (k.left || k.right || k.up || k.down) && let Some(p) = seated.filter(|&p| p > 0) {
            // the next free seat that way (1P stays the host's)
            let d = if k.right || k.down { 1 } else { n - 2 };
            let to = (1..n - 1).map(|j| 1 + (p - 1 + d * j) % (n - 1)).find(|&q| self.seats[q].is_none() && !self.bots[q] && !(self.online() && q >= self.local_max()));
            if let Some(q) = to {
                self.seats.swap(p, q);
                out.push(Sound(0));
            }
        } else if k.back && let Some(p) = seated.filter(|&p| p > 0) {
            // B437: (the device the driver moved onto 1P stays there; the driver can take it off); F75: over a paused
            // match, its seat goes back to the computer
            if !self.drop_in_leave(p) {
                self.seats[p] = None;
            }
            out.push(Sound(1));
        }
    }

}
