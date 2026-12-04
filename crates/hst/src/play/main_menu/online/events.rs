use super::*;

impl Menu {
    /// The pasted text as Join by Code's code: on to the picks if it parses.
    pub(in crate::play::main_menu) fn pasted(&mut self, text: Option<String>, out: &mut Vec<Effect>) {
        if self.net.url {
            // B323: a relay URL replaces what's typed
            match text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                Some(t) => {
                    self.net.entry.clear();
                    t.chars().for_each(|c| self.type_char(c));
                    self.net.status.clear();
                    self.sel = URL_KEYS.len() + 2;
                    out.push(Effect::Sound(0));
                }
                None => {
                    self.net.status = "Copy the relay's URL first, then choose Paste.".into();
                    out.push(Effect::Sound(1));
                }
            }
        } else if let Some(code) = text.as_deref().and_then(crate::net::code_in) {
            self.net.paste = code;
            self.join_code(out);
        } else {
            self.net.status = if cfg!(target_arch = "wasm32") {
                "Copy a lobby link or code first, then choose Paste (on a computer, Ctrl+V on the page works too)."
            } else {
                "Copy a lobby link or code first, then choose Paste."
            }
            .into();
            out.push(Effect::Sound(1));
        }
    }

    /// A network event into the view.
    pub(in crate::play::main_menu) fn heard(&mut self, e: Event) {
        // M203: the Clubhouse's lobby count's own search
        if self.lobby_count_heard(&e) {
            return;
        }
        let v = &mut self.net;
        match e {
            Event::Pinged(id, ms) => _ = v.pings.insert(id, ms),
            // F77: Join by code's lookup, if it's still the code typed
            Event::Peeked(code, id) => {
                if let Some(p) = v.peek.as_mut().filter(|p| p.code == code) {
                    p.id = Some(id);
                }
            }
            // M204: the lookup failed or was cut short
            Event::PeekFailed(code, why) => code_page::peek_failed(v, &code, why),
            // the Online screen's background search (`Fx::Load`): its card says how it goes
            // B906: a quick match's search started
            Event::Status(s) if s == crate::net::QUICK_LOOKING && v.go == Some(Go::Quick) => quick_mode::started(v, s),
            Event::Status(_) if self.screen == Screen::Online => {}
            Event::Status(s) => v.status = s,
            // the lobby's gone (refused, taken out, the host left, or it couldn't open): only Leave is left
            // the Online screen's own search failing: its card says none found
            Event::Failed(s) if self.screen == Screen::Online && v.finding > 0 => (v.finding, v.why) = (0, s),
            // B545: a dropped search's last answer, come in after a lobby was chosen: not this join's failure
            Event::Failed(s) if v.pick_next && v.finding == 0 && s.starts_with(crate::net::LIST_UNREAD) => {}
            // B545: Quickplay's join of one lobby found failing: it tries the next, else opens one (`Hosting` first, so
            // a failure while hosting is still the real one)
            Event::Failed(s) if v.go == Some(Go::Quick) && v.pick_next && !v.hosting && v.finding == 0 => v.status = crate::update::refused(s),
            // B908: the kept lobby closed (the host left, taken out) while on other menus: gone, the menu as it is
            Event::Failed(s) if v.away.is_some() => {
                v.status = crate::update::refused(s);
                self.kept_drop();
            }
            Event::Failed(s) => {
                v.status = crate::update::refused(s);
                v.fail = Some(match v.go {
                    _ if v.finding > 0 => "Couldn't search for lobbies",
                    Some(Go::Host) if v.pick_next => "Couldn't create the lobby",
                    Some(Go::Quick) if v.pick_next => "Couldn't find or create a lobby",
                    _ if v.pick_next => "Couldn't join the lobby",
                    _ => "The lobby closed",
                });
                v.finding = 0;
                if !v.started {
                    (v.room, v.hosting, v.prepared, v.pick_next) = (None, false, false, false);
                    self.sel = 0;
                    // gone while picking: the lobby screen says why
                    if matches!(self.screen, Screen::Chars | Screen::Confirm) {
                        self.screen = Screen::Lobby;
                    }
                }
            }
            Event::Hosting => (v.hosting, v.me) = (true, "host".into()),
            Event::Me(me) => v.me = me,
            Event::Code(c) => v.code = c,
            Event::Short(c) => v.short = c,
            Event::Joinable => v.joinable = true,
            // B545: a dropped search's list, come in after a lobby was chosen
            Event::Found(_) if v.finding == 0 && (v.pick_next || v.room.is_some()) => {}
            Event::Found(l) => {
                v.finding = v.finding.saturating_sub(1);
                v.why.clear();
                // B910: the slow board's list after a failed answer: its lobbies show, the failure is over
                if self.screen == Screen::Lobbies && !l.is_empty() {
                    v.fail = None;
                }
                // the Online screen's card shows them (the lobby count on its chip)
                if self.screen != Screen::Online {
                    v.status = match l.len() {
                    0 if v.finding > 0 => "None found yet: still looking...".into(),
                    0 => "No open lobbies found: Refresh to look again, or host one from the Online tiles.".into(),
                        n => format!("{n} open lobb{}.", if n == 1 { "y" } else { "ies" }),
                    };
                }
                v.list = l;
            }
            // B908: the kept lobby's room while on other menus (the select is set right when it opens again)
            Event::Room(r) if v.away.is_some() => v.room = Some(r),
            // B393: one still on its way from a lobby left (F55: for the Clubhouse; none is open from there)
            Event::Room(_) if matches!(self.screen, Screen::Online | Screen::Main) => {}
            // B906: a search the mode pill dropped found or opened this lobby, in the old mode
            Event::Room(_) if quick_mode::stale(v) => quick_mode::drop_stale(v),
            Event::Room(r) => {
                // the lobby's singles or doubles is everyone's (a code join didn't choose)
                self.doubles = r.doubles;
                // B322: a guest shows the host's short code and its link (the host's own comes as `Event::Short`)
                if !v.hosting && !r.short.is_empty() {
                    v.short = r.short.clone();
                }
                // M171: a guest joining a lobby on another disc's rules is told how they differ
                if !v.hosting && v.room.is_none() {
                    v.rules_note = super::super::rules_note::on_join(&r.rules);
                }
                v.room = Some(r);
                // M120: the host and a guest are already on the select (or done picking): they stay where they are
                if v.pick_next {
                    (v.pick_next, v.first) = (false, self.screen == Screen::Chars);
                }
                self.align();
            }
            Event::Start(r, _) => {
                v.room = Some(r);
                v.started = true;
                v.status = "Starting the match...".into();
            }
            Event::Match(_, Msg::Lobby(r)) if v.away.is_some() => (v.room, v.started) = (Some(r), false),
            // B279: the host left the result screen after this machine: the lobby is open again
            Event::Match(_, Msg::Lobby(r)) => {
                (v.room, v.started) = (Some(r), false);
                v.status = "Back in the lobby.".into();
                self.align();
            }
            Event::Match(..) | Event::Dropped(_) | Event::Datagram(..) | Event::Pack(..) | Event::Progress(..) | Event::Chat { .. } | Event::Emote { .. } => {}
        }
    }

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

    /// A mod's looks arrived: checked and kept, or refused (a stand-in plays it).
    pub(in crate::play::main_menu) fn got_pack(&mut self, iso: &str, h: u64, pack: &[u8]) {
        self.net.progress.remove(&h);
        if !self.net.wanted.remove(&h) {
            return;
        }
        let dir = mo::unpack(pack, h, &mo::cache(iso)).map(|m| m.dir).map_err(|e| self.net.status = format!("A mod's files were broken, so you'll see its base character instead: {e}")).ok();
        self.net.looks.insert(h, dir);
    }
}
