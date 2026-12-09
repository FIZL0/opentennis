//! The lobby's mods: each settled to its looks (found, fetched or a stand-in), the prompts and the downloads' progress.

use super::*;

impl Menu {
    /// The lobby's mods, each to its looks: found here, fetched or a stand-in by the remembered answer, else asked
    /// (one at a time); once every one is settled, tell the host (the match waits for everyone).
    pub(in crate::play::main_menu) fn settle(&mut self, iso: &str, net: &Net) {
        if self.net.started {
            return;
        }
        // P52: lent out, not copied, as in `align`
        let Some(room) = self.net.room.take() else { return };
        self.settle_to(iso, net, &room);
        self.net.room = Some(room);
    }

    pub(in crate::play::main_menu) fn settle_to(&mut self, iso: &str, net: &Net, room: &Room) {
        let cache = mo::cache(iso);
        // B281: the host's wait is over: the mod still asked about plays as its stand-in
        if room.stand_in
            && let Some(h) = self.net.ask.take()
        {
            self.net.looks.insert(h, None);
        }
        let court = self.court_to_fetch(room);
        self.drop_unused(net, room, court.map(|c| c.looks));
        for h in room.mods().map(|(_, w)| w.looks).chain(court.map(|c| c.looks)).collect::<Vec<_>>() {
            if self.net.looks.contains_key(&h) || self.net.wanted.contains(&h) || self.net.ask == Some(h) {
                continue;
            }
            let own = self.own_mods();
            // B530: this machine's own pick always draws its own copy, whatever its pack hashes to now
            let mine = room.mods().find(|(s, w)| s.peer == self.net.me && w.looks == h).and_then(|(_, w)| self.mods[..own].iter().find(|m| m.id == w.id));
            let found = match (mine, room.mods().find(|(_, w)| w.looks == h)) {
                (Some(m), _) => Some(m.dir.clone()),
                // the browser: an installed copy's files read in first, then hashed (asked again next frame)
                (None, Some((_, w))) if self.mods[..own].iter().any(|m| m.id == w.id && !crate::modfs::ready(&m.dir)) => continue,
                (None, Some((s, w))) => mo::find(w, s.pick.costume, &self.mods, &cache),
                // the court: installed (by id), or fetched before
                (None, None) =>self.room_court_dir(room).or_else(|| Some(cache.join(format!("{h:016x}"))).filter(|d| crate::modfs::is_file(&d.join("mod.json")))),
            };
            if let Some(d) = found {
                self.net.looks.insert(h, Some(d));
                continue;
            }
            match self.settings.online_mods {
                Ask::Always => {
                    self.net.wanted.insert(h);
                    net.want(h, looks_id(room, h), &cache);
                }
                Ask::Never => drop(self.net.looks.insert(h, None)),
                _ if room.stand_in => drop(self.net.looks.insert(h, None)),
                _ if self.net.ask.is_none() => {
                    self.net.ask = Some(h);
                    // B484, B831: the screen's own cursor (the lobby's, the select's, the confirm's) stays put
                    self.net.ask_row = 0;
                }
                _ => {}
            }
        }
        // the court mod drawn here read in first (the browser's; asked every frame, so it stays in memory)
        let court_in = self.room_court_dir(room).is_none_or(|d| crate::modfs::ready(&d));
        let court_known = court.is_none_or(|c| self.net.looks.contains_key(&c.looks));
        // B530: and the mods' looks drawn here read in (the browser's, as the court's)
        let mods_in = room.mods().all(|(_, w)| self.net.looks.get(&w.looks).is_some_and(|d| d.as_ref().is_none_or(|d| crate::modfs::ready(d))));
        if self.net.ready != Some(room.ver) && court_in && court_known && mods_in && !self.net.faces {
            self.net.ready = Some(room.ver);
            net.send(Cmd::Ready(room.ver));
        }
    }

    /// B1017: each settle, before any new download: the downloads no seat's pick or the host's court (`court`) uses any
    /// more (a repick, a player gone) leave the wait and the progress bar; with Online Mod Downloads on Never, every one
    /// still waited for plays as its stand-in. B1020: each dropped one's download stops (`Net::unwant`: the mod store
    /// fetch, the stream from its owner or through the host); a pack that still came is dropped by `got_pack`.
    fn drop_unused(&mut self, net: &Net, room: &Room, court: Option<u64>) {
        if self.settings.online_mods == Ask::Never {
            for h in std::mem::take(&mut self.net.wanted) {
                self.net.looks.insert(h, None);
                net.unwant(h);
            }
        }
        let used: HashSet<u64> = room.mods().map(|(_, w)| w.looks).chain(court).collect();
        let dropped: Vec<u64> = self.net.wanted.iter().copied().filter(|h| !used.contains(h)).collect();
        for h in dropped {
            self.net.wanted.remove(&h);
            net.unwant(h);
        }
        let wanted = &self.net.wanted;
        self.net.progress.retain(|h, _| wanted.contains(h));
    }

    /// The prompt's row `i` chosen for the mod `h`: its looks asked for, or a stand-in, and the answer remembered.
    pub(in crate::play::main_menu) fn answer_ask(&mut self, h: u64, i: usize, out: &mut Vec<Effect>) {
        let (_, fetch, remember) = ASK_ROWS[i];
        self.net.ask = None;
        if fetch {
            self.net.wanted.insert(h);
            out.push(Effect::Online(Fx::Net(Cmd::Want(h))));
        } else {
            self.net.looks.insert(h, None);
        }
        // B289: kept with the settings (Settings → Online Mod Downloads changes it later)
        self.settings.online_mods = remember;
        out.extend([Effect::Sound(2), Effect::SaveSettings]);
    }

    /// The keep prompt's row `i`: the match's downloads added to the mods or not, and the answer remembered.
    pub(in crate::play::main_menu) fn answer_keep(&mut self, i: usize, out: &mut Vec<Effect>) {
        let (_, keep, remember) = KEEP_ROWS[i];
        let dirs: Vec<PathBuf> = std::mem::take(&mut self.net.keep).into_iter().map(|(d, _)| d).collect();
        if keep && let Some(s) = keep_downloads(&dirs) {
            self.net.status = s;
        }
        self.net.kept.extend(dirs);
        self.settings.keep_downloads = remember;
        out.extend([Effect::Sound(2), Effect::SaveSettings]);
    }

    /// B484: the prompt for the other side's mod is up over the select or the confirm (this side still picking).
    pub(in crate::play::main_menu) fn mod_asking(&self) -> bool {
        self.online() && self.net.ask.is_some() && matches!(self.screen, Screen::Chars | Screen::Confirm)
    }

    /// B484: a press while `mod_asking`: it answers the prompt (○: a stand-in this time), whoever's device it is;
    /// false when no prompt is up there.
    pub(in crate::play::main_menu) fn mod_ask_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(h) = self.net.ask.filter(|_| self.mod_asking()) else { return false };
        let n = ASK_ROWS.len();
        if k.up || k.down {
            self.net.ask_row = if k.down { (self.net.ask_row + 1) % n } else { (self.net.ask_row + n - 1) % n };
            out.push(Effect::Sound(0));
        }
        if k.back {
            self.answer_ask(h, 2, out);
        } else if k.ok {
            self.answer_ask(h, self.net.ask_row.min(n - 1), out);
        }
        true
    }

    /// B281: a mod in the lobby this machine hasn't chosen to download or not (asked, or not asked yet).
    pub(in crate::play::main_menu) fn undecided(&self) -> bool {
        let open = |h: &u64| !self.net.looks.contains_key(h) && !self.net.wanted.contains(h);
        self.net.room.as_ref().filter(|_| !self.net.started).is_some_and(|r| r.mods().any(|(_, w)| open(&w.looks)) || self.court_to_fetch(r).is_some_and(|c| open(&c.looks)))
    }

    /// B537: mod `h`'s looks are `got` bytes of `len` in, for its seat's note; only while still wanted (a late one after
    /// a new lobby is dropped).
    pub(in crate::play::main_menu) fn download_progress(&mut self, h: u64, got: u64, len: u64) {
        if self.net.wanted.contains(&h) {
            self.net.progress.insert(h, (got, len));
        }
    }

    /// M122: how far this machine's downloads of mods' looks are, all of them together (one not started counts as
    /// none in), in 5 % steps; `None` when it waits for none.
    pub(in crate::play::main_menu) fn fetching(&self) -> Option<u8> {
        if self.net.room.is_none() || self.net.started || self.net.wanted.is_empty() {
            return None;
        }
        let sum: u64 = self.net.wanted.iter().map(|h| self.net.progress.get(h).map_or(0, |&(got, len)| (got * 100 / len.max(1)).min(100))).sum();
        Some((sum / self.net.wanted.len() as u64 / 5 * 5) as u8)
    }

    /// B912: mod `h`'s looks won't come (the mod store hasn't them and there's no direct path to the mod's owner; a
    /// relay would take minutes): its stand-in, and the status line says why. B920: `theirs` when the relayed link is
    /// the owner's to the host, not this machine's; the store isn't said to lack a mod it couldn't be reached for.
    pub(in crate::play::main_menu) fn no_pack(&mut self, h: u64, theirs: bool) {
        self.net.progress.remove(&h);
        if !self.net.wanted.remove(&h) {
            return;
        }
        self.net.looks.insert(h, None);
        self.net.no_path.insert(h);
        let court = self.net.room.as_ref().and_then(|r| r.court_mod.as_ref()).is_some_and(|c| c.looks == h);
        let what = if court { "a court" } else { "a character" };
        let instead = if court { "a standard court" } else { "its base character" };
        let store = if self.net.store_down.contains(&h) { "the mod store couldn't be reached" } else { "it isn't on the mod store" };
        let link = if theirs { "its owner's connection to the host" } else { "your connection to its owner" };
        self.net.status = format!("Couldn't download {what} mod: {store} and {link} goes through a relay (too slow), so you'll see {instead} instead.");
    }

    /// A mod's looks arrived: checked and kept, or refused (a stand-in plays it).
    /// B920: one refused for want of a direct path that comes late (the path turned direct) replaces its stand-in, until
    /// the match starts.
    pub(in crate::play::main_menu) fn got_pack(&mut self, iso: &str, h: u64, pack: &[u8]) {
        self.net.progress.remove(&h);
        let late = !self.net.started && self.net.looks.get(&h) == Some(&None) && self.net.no_path.remove(&h);
        if !self.net.wanted.remove(&h) && !late {
            return;
        }
        if late {
            self.net.status = "A mod's files came after all (a direct connection was found).".into();
        }
        let dir = mo::unpack(pack, h, &mo::cache(iso)).map(|m| m.dir).map_err(|e| self.net.status = format!("A mod's files were broken, so you'll see its base character instead: {e}")).ok();
        self.net.looks.insert(h, dir);
    }
}

#[cfg(test)]
mod no_pack_tests;
#[cfg(test)]
mod stale_tests;
#[cfg(test)]
mod unwant_tests;
