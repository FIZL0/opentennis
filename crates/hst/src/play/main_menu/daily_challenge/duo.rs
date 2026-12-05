//! C51: Friends here's Daily challenge: the Doubles daily with player 2 as the partner.

use super::*;

impl Menu {
    /// The Clubhouse's Daily tile with Friends here: the page opens on the Doubles daily.
    pub(in super::super) fn daily_duo_open(&mut self) {
        if !self.co_op() {
            return;
        }
        let d = &mut self.net.daily;
        d.duo = true;
        self.sel = d.first_row();
        self.daily_refresh();
    }

    /// A press from another device than player 1's on the Doubles daily's page (true: taken): ✕ takes the partner's
    /// seat (they pick on the roster at Play), their ○ leaves it to a computer partner.
    pub(in super::super) fn daily_duo_press(&mut self, dev: super::super::Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let d = &self.net.daily;
        if self.screen != Screen::Online || !d.open || !d.duo || d.team || d.playing || dev == super::super::Dev::Open {
            return false;
        }
        if d.mate_dev != Some(dev) {
            if k.ok && d.mate_dev.is_none() && (!self.co_op() || self.co_op_joins(dev)) {
                self.daily_mate_seat(Some(dev));
                out.push(Effect::Sound(2));
                return true;
            }
            return false;
        }
        if k.back {
            self.daily_mate_seat(None);
            out.push(Effect::Sound(1));
        }
        true
    }

    /// F58: the second human in the partner's seat (`None`: a computer partner), Friends here's player 2 too.
    pub(in super::super) fn daily_mate_seat(&mut self, dev: Option<super::super::Dev>) {
        self.net.daily.mate_dev = dev;
        // M201: player 2 seated on the Doubles daily is Friends here
        if !self.net.daily.team {
            self.daily_friends_follow(self.net.daily.duo, dev);
        }
        if self.co_op() {
            self.co_op_set_mate(dev);
        }
    }
}
