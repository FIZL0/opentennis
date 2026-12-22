//! The court, umpire and launch arguments a match gets.
use super::*;

impl Menu {
    pub(super) fn go(&mut self, s: Screen, out: &mut Vec<Effect>) {
        self.screen = s;
        self.sel = 0;
        out.push(Effect::Sound(2));
    }

    /// The court and umpire the match gets: a random choice resolved by `roll`.
    pub(super) fn venue(&self) -> (usize, u8) {
        (self.court_layout(self.court_pick()), self.umpire_donor(self.umpire_pick()) as u8)
    }

    /// The court value the match gets: Random drawn by `roll` from the disc courts and the court mods on the picker.
    pub(super) fn court_pick(&self) -> usize {
        if self.court != COURTS {
            return self.court;
        }
        let all: Vec<usize> = (0..COURTS).chain(court_mods::values(self)).collect();
        all[(self.roll % all.len() as u64) as usize]
    }

    /// The umpire value the match gets: Random drawn by `roll` from the disc umpires and the umpire mods (B432: online
    /// only the disc ones, the umpires every peer has; peers don't announce their umpire mods as they do courts).
    pub(super) fn umpire_pick(&self) -> usize {
        if self.umpire as usize != UMPIRES {
            return self.umpire as usize;
        }
        let all: Vec<usize> = (0..UMPIRES).chain(umpire_mods::values(self).filter(|_| !self.online())).collect();
        all[(self.roll / 0x1_0000 % all.len() as u64) as usize]
    }

    /// The match's flags (`pads`: each device's index among the sorted gamepads).
    pub(super) fn args(&self, pads: &[Entity]) -> Vec<String> {
        let (court, umpire) = self.venue();
        let court = court + 1;
        // menu player → match player
        let order: &[usize] = if self.doubles { &[0, 2, 1, 3] } else { &[0, 1] };
        let mut chars = vec![0; order.len()];
        let mut outfits = vec![0; order.len()];
        let mut slot_mods = Vec::new();
        let mut swaps = vec!["0"; order.len()];
        for (p, &m) in order.iter().enumerate() {
            chars[m] = self.players[p].char();
            if self.players[p].swap {
                swaps[m] = "1";
            }
            let (who, costume) = self.pick(p);
            outfits[m] = costume;
            if let Who::Mod(i) = who {
                // the donor's number: the match's tables and voice draw go by it
                chars[m] = self.mods[i].donor;
                slot_mods.extend(["--slot-mod".to_string(), m.to_string(), self.mods[i].dir.display().to_string()]);
            }
        }
        let join = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        let seat = |p: usize| match self.seats[p] {
            Some(Dev::Keys) => Some(Seat::Keys),
            Some(Dev::Pad(e)) => pads.iter().position(|x| *x == e).map(Seat::Pad),
            Some(Dev::Open) | None => None,
        };
        let seats: Vec<_> = (0..self.players()).map(seat).collect();
        let mut a = vec!["--play".to_string(), "--stage".into(), court.to_string(), "--court".into(), court.to_string()];
        if !self.doubles {
            a.push("--singles".into());
        }
        a.extend([
            "--chars".into(),
            join(&chars),
            "--outfits".into(),
            join(&outfits),
            "--umpire".into(),
            umpire.to_string(),
            "--sets".into(),
            ((SETS[self.sets] + 1) / 2).to_string(),
            "--games".into(),
            self.games.to_string(),
            "--pads".into(),
            Seat::flag(&seats),
        ]);
        if self.no_marks {
            a.push("--no-shot-markers".into());
        }
        // M176: Settings → Match Speed
        a.extend(crate::match_speed::flags(crate::match_speed::chosen()));
        // F107: Settings → Instant Replays, Replays per Point
        a.extend(crate::replay_choice::flags(crate::replay_choice::chosen()));
        a.extend(slot_mods);
        a.extend(self.umpire_mod_flags());
        a.extend(self.court_mod_flags());
        a.extend(self.name_flags(order));
        a.extend(self.handicap_flags(order));
        a.extend(self.offbeat_flags());
        a.extend(self.first_server_flags());
        a.extend(self.human_cpu_flags());
        if swaps.contains(&"1") {
            a.extend(["--swap-hands".into(), swaps.join(",")]);
        }
        a.extend(self.settings.flags());
        a
    }
}
