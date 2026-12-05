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
            // B918: the lone Quickplay lobby closed to join another one: still finding, as a guest now
            Event::Merging => quick_mode::merging(v),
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
                // B916: the host hears of a guest stepping away from the lobby, or back
                if let Some(note) = v.hosting.then(|| kept::stepped_away_note(v.room.as_ref(), &r)).flatten() {
                    v.status = note;
                }
                // B922: a guest hears of the host stepping away from its own lobby kept open, or back
                if let Some(note) = (!v.hosting).then(|| kept::host_away_note(v.room.as_ref(), &r)).flatten() {
                    v.status = note;
                }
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
            // B912: a mod's looks can't come (not on the store, no direct path to its owner): its stand-in
            Event::NoPack { looks, theirs } => self.no_pack(looks, theirs),
            Event::StoreDown(h) => drop(v.store_down.insert(h)),
            Event::Match(..) | Event::Dropped(_) | Event::Datagram(..) | Event::Pack(..) | Event::Progress(..) | Event::Chat { .. } | Event::Emote { .. } => {}
        }
    }
}
