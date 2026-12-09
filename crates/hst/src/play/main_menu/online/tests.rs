use super::*;

/// B823: two network effects in one frame (Host, then a court change) start one network, and the lobby comes back
/// on the one kept (with a network each, the kept one was the last and never heard Host).
#[test]
fn one_frames_network_effects_start_one_network() {
    let cfg = Online { relay: Relay::Off, ..default() };
    let mut cmds = bevy::ecs::world::CommandQueue::default();
    let mut w = World::new();
    for c in [Cmd::Host(Menu::default().room()), Cmd::Courts(vec![])] {
        let (cfg, courts) = (cfg.clone(), Cmd::Courts(vec![]));
        Commands::new(&mut cmds, &w).queue(move |w: &mut World| start_or_send(w, cfg, [courts, Cmd::Seat(None), c]));
    }
    cmds.apply(&mut w);
    let n = w.resource::<Net>();
    let t = std::time::Instant::now();
    while t.elapsed() < std::time::Duration::from_secs(5) {
        if n.poll().into_iter().any(|e| matches!(e, crate::net::Event::Room(_))) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the kept network never got Host");
}

/// B269: a computer player the host adds opens on the cell the last pick readied on (Random here).
#[test]
fn an_added_bot_starts_on_the_last_pick() {
    let mut m = Menu { doubles: true, last: Some(None), ..default() };
    m.edit_bot(2, Some(&Pick::disc(6, 0)), &mut vec![]);
    assert!(m.players[2].random && !m.players[2].ready);
    m.last = Some(Some(super::super::Who::Disc(4)));
    m.edit_bot(3, Some(&Pick::disc(6, 0)), &mut vec![]);
    assert_eq!((m.players[3].char(), m.players[3].random), (4, false));
}

#[test]
fn back_on_the_select_goes_where_it_came_from() {
    // B393: the select joining or opening the lobby opened: Back leaves the lobby (F55: for the tile that opened it)
    let dev = super::super::Dev::Keys;
    let (ok, back) = (Press { ok: true, ..default() }, Press { back: true, ..default() });
    let mut m = Menu { seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let room = |fx: Vec<Effect>| fx.into_iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Host(r))) = e { Some(r) } else { None }).unwrap();
    let open = |m: &mut Menu| {
        let mut fx = Vec::new();
        m.club.came = Some(super::super::home::Row::Tournament);
        m.club_online(super::super::home::Row::Tournament, &mut fx);
        room(fx)
    };
    let r = open(&mut m);
    m.heard(Event::Room(r.clone()));
    // B825: Tournament's lobby opens on the cup's Who's playing?, not the select; Back goes home on its tile (B935:
    // the lobby kept, as Match's)
    assert_eq!(m.screen, Screen::Tournament);
    // B938: the first ○ closes the Mode menu over it (the cup kept), the next is the page's Back
    assert!(m.mode_menu_page_up());
    m.step(dev, back);
    assert!(!m.mode_menu_page_up() && m.screen == Screen::Tournament);
    let fx = m.step(dev, back);
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::SteppedAway(true)))), "{fx:?}");
    assert_eq!((m.screen, m.sel, m.lobby_kept()), (Screen::Main, m.main_at(super::super::home::Row::Tournament), true));
    m.heard(Event::Room(r));
    assert_eq!(m.screen, Screen::Main, "a line-up from the kept lobby moves no screen");
    m.kept_drop();
    // opened again (B825: a Doubles lobby, as Tournament's opens on the cup's page); seen once, the lobby is where
    // the select goes back to
    let mut fx = Vec::new();
    (m.net.go, m.net.fit, m.doubles) = (Some(Go::Host), 0, true);
    m.online_enter(&mut fx);
    m.heard(Event::Room(room(fx)));
    assert_eq!(m.screen, Screen::Chars);
    m.step(dev, ok);
    assert_eq!(m.screen, Screen::Lobby);
    // B396: no Characters button, its own seat's card picks again
    m.sel = m.items().iter().position(|i| matches!(*i, Item::Seat(s) if m.mine(s))).unwrap();
    m.step(dev, ok);
    assert_eq!(m.screen, Screen::Chars);
    m.step(dev, back);
    assert_eq!(m.screen, Screen::Lobby);
}

#[test]
fn online_singles_quickplays_singles() {
    // F25: online Match looks for (or opens) a singles lobby, whatever the last local match was (F55: the Clubhouse
    // tile, its Tournament a doubles lobby)
    let dev = super::super::Dev::Keys;
    for (row, want) in [(super::super::home::Row::Local, false), (super::super::home::Row::Tournament, true)] {
        let mut m = Menu { doubles: !want, seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..default() }, ..default() };
        let mut fx = Vec::new();
        m.club_online(row, &mut fx);
        // B906: Match asks Singles or Doubles first (Singles on it)
        if row == super::super::home::Row::Local {
            assert_eq!(m.screen, Screen::Mode);
            fx = m.step(dev, Press { ok: true, ..default() });
        }
        let room = fx.iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Quick(r) | Cmd::Host(r))) = e { Some(r.clone()) } else { None });
        assert_eq!(room.map(|r| (r.doubles, r.seats.len())), Some((want, if want { 4 } else { 2 })), "{fx:?}");
        assert_eq!(m.doubles, want);
    }
}

#[test]
fn back_unpicks_then_unseats_then_leaves() {
    // concept: from the lobby ○ undoes 1P's pick, then takes 1P off its seat, then (B929) goes home with the lobby kept
    let dev = super::super::Dev::Keys;
    let (ok, back) = (Press { ok: true, ..default() }, Press { back: true, ..default() });
    let mut m = Menu { seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let mut fx = Vec::new();
    // a Doubles lobby (B825: Tournament's opens on the cup's page instead)
    (m.net.go, m.net.fit, m.doubles) = (Some(Go::Host), 0, true);
    m.online_enter(&mut fx);
    let Some(Effect::Online(Fx::Net(Cmd::Host(mut r)))) = fx.into_iter().find(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Host(_))))) else { panic!() };
    m.heard(Event::Room(r.clone()));
    m.step(dev, ok);
    assert_eq!((m.screen, m.players[0].ready), (Screen::Lobby, true));
    m.step(dev, back);
    assert_eq!((m.screen, m.players[0].ready, m.seats[0]), (Screen::Chars, false, Some(dev)));
    m.step(dev, back);
    assert_eq!((m.screen, m.seats[0], m.lead()), (Screen::Lobby, Some(super::super::Dev::Open), Some(dev)));
    r.names.insert("g".into(), "Guest".into());
    m.heard(Event::Room(r));
    // B929: with others in too, no prompt: home, the lobby kept (left only by switching Online off)
    let fx = m.step(dev, back);
    assert_eq!((m.screen, m.net.leave, m.lobby_kept()), (Screen::Main, None, true));
    assert!(!fx.contains(&Effect::Online(Fx::Net(Cmd::Leave))), "{fx:?}");
}

#[test]
fn online_flow_host_and_code() {
    let mut m = Menu { net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    // F53 / F77: the Clubhouse's Online toggle on, its tiles open lobbies
    m.party_flip(&mut Vec::new());
    m.sel = m.main_at(super::super::home::Row::Tournament);
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    // B195 / B392: Host → the lobby (no character yet, 1P alone) → its select → lobby. F25: Tournament hosts, its
    // lobby opened on Tournament
    let fx = m.step(dev, ok);
    // B825: Tournament's lobby opens on the cup's Who's playing?; the rest walks the lobby's select as any host's
    assert_eq!((m.screen, m.net.go), (Screen::Tournament, Some(Go::Host)), "B825: the cup's page");
    (m.screen, m.tour.online) = (Screen::Chars, false);
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "{fx:?}");
    let Some(Effect::Online(Fx::Net(Cmd::Host(r)))) = fx.into_iter().find(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Host(_))))) else { panic!() };
    assert_eq!((r.doubles, r.open(), r.picking.contains("host")), (true, 3, true));
    // the host's □ cycled it back round to Singles (B792)
    let r = Room { doubles: false, seats: r.seats[..2].to_vec(), ..r };
    assert_eq!(r.open(), 1);
    // B392 / F81: on the lobby's select the host's L3 swaps it (the lobby's room comes back doubles); a guest's doesn't
    m.heard(Event::Room(r.clone()));
    assert_eq!(m.screen, Screen::Chars);
    let mode = Press { mode: true, ..default() };
    let pad = super::super::Dev::Pad(Entity::from_raw_u32(9).unwrap());
    assert!(m.step(pad, mode).is_empty(), "not 1P's device");
    // B938 / F81: by way of the Mode menu on L3 (on Match: Singles; Doubles beside it), back on the select
    assert!(m.step(dev, mode).iter().all(|e| !matches!(e, Effect::Online(_))) && m.net.team.ask);
    m.step(dev, Press { right: true, ..default() });
    assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Net(Cmd::Doubles(true)))));
    assert_eq!(m.screen, Screen::Chars);
    let r = Room { doubles: true, seats: r.seats.iter().cloned().chain([None, None]).collect(), ..r };
    assert_eq!(r.open(), 3);
    m.heard(Event::Room(r.clone()));
    assert_eq!((m.screen, m.doubles, m.players(), m.seats[0]), (Screen::Chars, true, 4, Some(dev)));
    // concept: another pad's ✕ joins the first open seat, from the lobby onto the select
    let mut join = m.clone();
    join.screen = Screen::Lobby;
    let fx = join.step(pad, ok);
    assert_eq!((join.screen, join.seats[1]), (Screen::Chars, Some(pad)), "{fx:?}");
    assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(p))) if p.len() == 2)), "{fx:?}");
    let mut guest = m.clone();
    guest.net.hosting = false;
    // B522: a guest's □ is its team instead
    assert!(!guest.step(dev, Press { page: true, ..default() }).iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Doubles(_))))), "only the host swaps");
    let mut full = m.clone();
    full.net.room.as_mut().unwrap().seats = r.seats.iter().map(|_| r.seats[0].clone()).collect();
    // B792: four seated, the host's L3 (F81) goes on to Tournament as the lobby's pill does
    // (B938: by way of the Mode menu, Tournament under the lobby's Match)
    full.step(dev, mode);
    full.step(dev, Press { down: true, ..Default::default() });
    assert!(full.step(dev, Press { ok: true, ..Default::default() }).contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "four seated: on to Tournament");
    // B792: three seated (a doubles lobby, two guests in) the same, and Tournament's next is Singles
    let mut three = m.clone();
    three.net.room.as_mut().unwrap().seats = r.seats.iter().enumerate().map(|(i, s)| if i < 3 { r.seats[0].clone() } else { s.clone() }).collect();
    three.step(dev, mode);
    three.step(dev, Press { down: true, ..Default::default() });
    assert!(three.step(dev, Press { ok: true, ..Default::default() }).contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "three seated: on to Tournament");
    three.net.room.as_mut().unwrap().tour = true;
    // B938: from Tournament the same Mode menu (on Tournament: Doubles; Match: Singles up and left of it)
    assert!(three.step(dev, mode).iter().all(|e| !matches!(e, Effect::Online(Fx::Net(_)))) && three.net.team.ask, "Tournament: the Mode menu");
    three.step(dev, Press { up: true, ..Default::default() });
    three.step(dev, Press { left: true, ..Default::default() });
    assert!(three.step(dev, Press { ok: true, ..Default::default() }).contains(&Effect::Online(Fx::Net(Cmd::Doubles(false)))), "Tournament: back to Singles");
    // B305: the court and umpire start on Random as offline; the host throws the dice once and every peer gets the
    // same resolved pair, in the lobby and again at Start
    assert_eq!((m.court, m.umpire as usize), (super::super::COURTS, super::super::UMPIRES));
    assert!(r.court < super::super::COURTS && (r.umpire as usize) < super::super::UMPIRES, "{r:?}");
    let mut start = Vec::new();
    m.clone().online_host(&mut start);
    assert!(start.contains(&Effect::Online(Fx::Net(Cmd::Venue(r.court, m.sets, m.games, r.umpire)))), "{start:?}");
    m.heard(Event::Room(r));
    assert_eq!(m.screen, Screen::Chars, "the lobby open: its character select");
    let fx = m.step(dev, ok);
    assert_eq!(m.screen, Screen::Lobby, "{fx:?}: one local player ready is everyone here");
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Picks(m.picks())))), "{fx:?}");
    // B449: the host's strip: court and umpire open their select (back on the cell, sent to everyone), ✕ steps
    // sets, games (wrapping) and mods on, a tap on a ‹ half back; ←→ go along it
    let r = Press { right: true, ..default() };
    let venue = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(Cmd::Venue(c, s, g, u))) = e { Some((*c, *s, *g, *u)) } else { None });
    (m.screen, m.net.hosting, m.court, m.sets, m.games, m.umpire) = (Screen::Lobby, true, 0, 0, 4, 1);
    m.sel = m.items().iter().position(|i| *i == Item::Set(0)).unwrap();
    m.step(dev, ok);
    assert_eq!((m.screen, m.sel, m.picking), (Screen::Confirm, 1, Some(0)), "Select Court");
    m.court = 1;
    assert_eq!(venue(&m.step(dev, ok)), Some((1, 0, 4, 1)), "kept: the court to everyone");
    assert_eq!((m.screen, m.items()[m.sel]), (Screen::Lobby, Item::Set(0)));
    m.step(dev, r);
    assert_eq!(m.items()[m.sel], Item::Set(1));
    m.step(dev, r);
    assert_eq!(venue(&m.step(dev, Press { ok: true, left: true, ..default() })), Some((1, 2, 4, 1)), "one set back: five");
    m.step(dev, r);
    assert_eq!(venue(&m.step(dev, ok)), Some((1, 2, 6, 1)));
    assert_eq!(venue(&m.step(dev, ok)), Some((1, 2, 2, 1)), "games wrap");
    m.step(dev, r);
    assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Net(Cmd::Vanilla(true)))), "mods off: a vanilla lobby");
    assert_eq!(m.items()[m.sel], Item::Set(4));
    m.sel = m.items().iter().position(|i| *i == Item::Set(1)).unwrap();
    m.step(dev, ok);
    assert_eq!((m.screen, m.sel), (Screen::Confirm, 4), "Select Umpire");
    m.step(dev, Press { back: true, ..default() });
    assert_eq!((m.screen, m.items()[m.sel], m.umpire), (Screen::Lobby, Item::Set(1), 1), "put back");
    // a bad paste stays put
    let mut m = Menu { screen: Screen::Online, sel: 3, ..default() };
    let mut out = Vec::new();
    m.pasted(Some("hello".into()), &mut out);
    assert_eq!(m.screen, Screen::Online);
    m.pasted(Some(iroh::SecretKey::generate().public().to_string()), &mut out);
    assert_eq!((m.screen, m.net.go), (Screen::Chars, Some(Go::Code)), "M120: straight onto the select");
}

/// B519 (M120): a host's code is greyed until the relay's up (`Event::Joinable`), but already copies; relay off says
/// offline; a guest ready before the lobby's line-up came stays on the select, its picks held (`early`).
#[test]
fn the_code_waits_for_the_relay() {
    let mut m = Menu { screen: Screen::Chars, ..default() };
    sample(&mut m);
    (m.net.hosting, m.net.joinable) = (true, false);
    assert_eq!(reach(&m.net), Reach::Connecting);
    assert!(shared(&m.net).is_some(), "copied before it's live");
    assert!(reach_line(&m.net).is_some_and(|(t, _)| t.contains("can't join yet")));
    m.heard(Event::Joinable);
    assert_eq!(reach(&m.net), Reach::Up);
    assert!(shared(&m.net).is_some() && reach_line(&m.net).is_none());
    let mut off = m.clone();
    off.net.joinable = false;
    off.net.cfg = Some(Online { relay: Relay::Off, ..Online::default() });
    assert_eq!(reach(&off.net), Reach::Offline);
    // a guest ready while it still joins
    let mut g = Menu { screen: Screen::Chars, ..default() };
    (g.net.go, g.net.hosting) = (Some(Go::Code), false);
    let mut out = Vec::new();
    g.online_ready(&mut out);
    assert!(g.net.early && out.is_empty() && g.screen == Screen::Chars);
    assert_eq!(reach(&g.net), Reach::Connecting);
}

/// B733: a seat card's ping says whether the link is direct or relayed.
#[test]
fn ping_line_shows_the_path() {
    use hst_base::net::PathKind;
    assert_eq!(ping_line(35, Some(PathKind::Direct)), "Direct - 35 ms");
    assert_eq!(ping_line(165, Some(PathKind::Relayed)), "Relayed - 165 ms");
    assert_eq!(ping_line(80, None), "Online - 80 ms");
}

#[test]
fn join_by_typing_a_short_code() {
    let mut m = Menu { seats: [Some(super::super::Dev::Keys), None, None, None], ..default() };
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    // F25: Join by Code is on Find a lobby's list (its row after Refresh, or □)
    m.club_online(super::super::home::Row::FindLobby, &mut Vec::new());
    assert_eq!(m.screen, Screen::Lobbies);
    m.step(dev, Press { page: true, ..default() });
    assert_eq!(m.screen, Screen::Code);
    // "k" from the keyboard ("0" isn't a code's), the rest on the popup's QWERTY keys: 7, Q, X
    m.type_char('k');
    m.type_char('0');
    // a Join with the code short sounds no and stays
    m.sel = osk::DONE;
    assert_eq!((m.step(dev, ok), m.screen), (vec![Effect::Sound(1)], Screen::Code));
    for i in [6, 10, 31] {
        m.sel = i;
        m.step(dev, ok);
    }
    assert_eq!((m.net.entry.as_str(), m.sel), ("K7QX", osk::DONE), "full: on Join");
    // B225 / B392: no singles/doubles or controllers; M120: straight onto the lobby's select
    let fx = m.step(dev, ok);
    assert_eq!((m.screen, m.net.go), (Screen::Chars, Some(Go::Code)));
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Join("K7QX".into(), m.picks())))), "{fx:?}");
    assert_eq!(reach(&m.net), Reach::Connecting);
    // the lobby's mode, whatever this machine had: a singles lobby's select is singles
    m.heard(Event::Room(Room { doubles: false, seats: vec![None; 2], ..Default::default() }));
    assert_eq!((m.screen, m.doubles, m.players()), (Screen::Chars, false, 2));
    // B322: the guest shows the host's short code and its link once the host's code is online
    assert_eq!(shared(&m.net), None);
    m.heard(Event::Room(Room { doubles: false, seats: vec![None; 2], short: "K7QX".into(), ..Default::default() }));
    assert_eq!((m.net.short.as_str(), shared(&m.net)), ("K7QX", Some(crate::net::link("K7QX"))));
    // B239: □ deletes one character, ○ leaves at once
    let mut m = Menu { screen: Screen::Code, net: View { entry: "AB".into(), ..default() }, ..default() };
    m.step(dev, Press { page: true, ..default() });
    assert_eq!((m.screen, m.net.entry.as_str()), (Screen::Code, "A"));
    m.step(dev, Press { back: true, ..default() });
    // F55: no Online menu: home
    assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(super::super::home::Row::Local)));
    // the popup's Paste key reads the clipboard
    let mut m = Menu { screen: Screen::Code, sel: osk::SPACE, ..default() };
    assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Paste)));
    // a pasted link joins its code
    let mut out = Vec::new();
    m.pasted(Some(crate::net::link("K7QX")), &mut out);
    assert_eq!((m.screen, m.net.paste.as_str()), (Screen::Chars, "K7QX"));
    // B392: a lobby link's start: the first device to press anything joins it, no controllers screen
    let mut m = Menu { screen: Screen::Assign, doubles: true, net: View { paste: "K7QX".into(), go: Some(Go::Code), ..default() }, ..default() };
    let fx = m.step(dev, Press { down: true, ..default() });
    assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(dev), None, None, None]));
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Join("K7QX".into(), m.picks())))), "{fx:?}");
}

/// Concept: a pad joining the lobby takes its open seat onto the select; the keyboard's Back still goes back
#[test]
fn keys_back_after_a_pad_joins() {
    let mut m = Menu { screen: Screen::Lobby, seats: [Some(super::super::Dev::Keys), None, None, None], ..default() };
    sample(&mut m);
    m.net.me = "host".into();
    m.players[0].ready = true;
    let pad = super::super::Dev::Pad(Entity::from_raw_u32(9).unwrap());
    m.step(pad, Press { ok: true, ..default() });
    assert_eq!((m.screen, m.seats[3]), (Screen::Chars, Some(pad)));
    m.step(super::super::Dev::Keys, Press { back: true, ..default() });
    assert_eq!((m.screen, m.players[0].ready, m.seats[3]), (Screen::Lobby, true, Some(pad)));
}

/// Concept: a pad went into the lobby as 1P; the keyboard (no seat) still backs out of it; and whoever works the
/// online menus goes in as 1P.
#[test]
fn keys_back_out_of_a_pads_lobby() {
    use super::super::Dev;
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Lobby, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
    sample(&mut m);
    m.net.me = "host".into();
    m.net.hosting = true;
    let fx = m.step(Dev::Keys, Press { back: true, ..default() });
    assert!(m.screen != Screen::Lobby || fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Leave)))), "{:?} {fx:?}", m.screen);
    let mut m = Menu { screen: Screen::Online, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
    m.step(Dev::Keys, Press { ok: true, ..default() });
    assert_eq!((m.seats[0], m.p1), (Some(Dev::Keys), Some(Dev::Keys)));
    // the pad opened Join by Code: the keyboard types the code and its Enter joins, the pad stays 1P
    let mut m = Menu { screen: Screen::Code, p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
    "AB23".chars().for_each(|c| m.type_char(c));
    m.sel = osk::DONE;
    m.step(Dev::Keys, Press { ok: true, ..default() });
    assert_eq!((m.seats[0], m.p1, m.net.go), (Some(pad), Some(pad), Some(Go::Code)));
}

#[test]
fn creating_lobby_ok_leaves() {
    // no room yet: the hidden side panel isn't there, ✕ is on Leave (not Select Court)
    let mut m = Menu { screen: Screen::Lobby, net: View { hosting: true, pick_next: true, ..default() }, ..default() };
    assert_eq!(m.items(), [Item::Button("Leave")]);
    let fx = m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Leave))), "{fx:?}");
}

#[test]
fn lobby_taps_hit_items() {
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    m.net.hosting = true;
    let at = |m: &Menu, x: f32, y: f32| match super::super::pointer::tests::act_at(m, x, y) {
        Some(Act::Row(i, _)) => Some(i),
        _ => None,
    };
    // B396 the host: every seat's card, the side panel, the invite box, the bottom bar:
    // each one's middle hits it
    let rects = m.lobby_rects();
    assert_eq!(rects.len(), m.items().len());
    assert!(m.items().len() >= 14, "{:?}", m.items());
    for (k, [x, y, w, h]) in rects.iter().enumerate() {
        assert_eq!(at(&m, x + w / 2.0, y + h / 2.0), Some(k), "{:?}", m.items()[k]);
    }
    // every item inside the 4:3 screen
    assert!(rects.iter().all(|r| r[0] >= 0.0 && r[0] + r[2] <= 640.0 && r[1] >= 0.0 && r[1] + r[3] <= 448.0), "{rects:?}");
    // a guest: their own card, then Code, Copy Link, Leave, Ready
    (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
    let items = m.items();
    assert_eq!((items[0], items[1], *items.last().unwrap()), (Item::Seat(1), Item::Button("Code"), Item::Button("Ready")));
    for (k, [x, y, w, h]) in m.lobby_rects().iter().enumerate() {
        assert_eq!(at(&m, x + w / 2.0, y + h / 2.0), Some(k), "{:?}", items[k]);
    }
    let [x, y, ..] = m.lobby_geo().plates[0];
    assert_eq!(at(&m, x + 20.0, y + 60.0), None, "the host's seat, to a guest");
}

/// M161: Start with a player still downloading holds the start (sent as Start; the host waits); held, or in the
/// wait for a choice about a mod, Start and Ready are Cancel.
#[test]
fn a_held_start_is_cancelled_from_start_and_ready() {
    let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
    let net = |fx: &[Effect]| fx.iter().rev().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    m.net.hosting = true;
    m.sel = m.items().iter().position(|x| *x == Item::Button("Start")).unwrap();
    m.net.room.as_mut().unwrap().fetching.insert("k51qzi5uqu5d".into(), 40);
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Start"), Some(Cmd::Start)));
    m.net.room.as_mut().unwrap().held = true;
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
    let r = m.net.room.as_mut().unwrap();
    (r.held, r.wait) = (false, 7);
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
    // a guest's Ready
    m.net.room.as_mut().unwrap().wait = 0;
    (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
    m.sel = m.items().iter().position(|x| *x == Item::Button("Ready")).unwrap();
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(true)));
    m.net.room.as_mut().unwrap().held = true;
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
}

#[test]
fn lobby_start_ready_kick_and_name() {
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
    let to = |m: &mut Menu, it: Item| m.sel = m.items().iter().position(|x| *x == it).unwrap();
    // B396 the host: every seat, the side panel, then the buttons; Start (a countdown, ready or not), which Cancel
    // stops
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    m.net.hosting = true;
    let items = m.items();
    assert_eq!(items[..11], [Item::Seat(0), Item::Seat(1), Item::Seat(2), Item::Seat(3), Item::Set(0), Item::Set(1), Item::Set(2), Item::Set(3), Item::Set(4), Item::Set(5), Item::Mode]);
    assert_eq!(items[11..14], [Item::Button("Code"), Item::Button("Copy Link"), Item::Button("Public")]);
    assert_eq!(*items.last().unwrap(), Item::Button("Start"));
    // B523: a guest's card: ✕ picks it up (○ puts it back); □ (B880) asks to kick them (its hint on the card), Kick takes
    // them out
    to(&mut m, Item::Seat(1));
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok)), m.net.grab), (Some("Move"), None, Some(1)));
    assert_eq!((net(&m.step(dev, Press { back: true, ..default() })), m.net.grab, m.items()[m.sel]), (None, None, Item::Seat(1)));
    assert_eq!((net(&m.step(dev, Press { page: true, ..default() })), m.net.kick, m.net.ask_row), (None, Some((1, 1)), 1), "asked, on Cancel");
    m.step(dev, Press { up: true, ..default() });
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Kick("k51qzi5uqu5d".into())));
    assert_eq!((m.items()[m.sel], m.net.kick), (Item::Seat(1), None));
    to(&mut m, Item::Button("Start"));
    let fx = m.step(dev, ok);
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Start))), "ACE-42 isn't ready: B215 starts the countdown anyway");
    // the open seat goes to a computer player on Random, on a character nobody has
    let Some(Cmd::Bot(3, Some(p))) = net(&fx) else { panic!("{fx:?}") };
    assert!(p.random && ![(6, 0), (1, 0)].contains(&(p.char, p.costume)), "{p:?}");
    m.net.room.as_mut().unwrap().seats[3] = None;
    m.net.room.as_mut().unwrap().count = 4;
    assert_eq!((m.lobby_ok(), net(&m.step(dev, ok))), (Some("Cancel"), Some(Cmd::Cancel)));
    m.net.room.as_mut().unwrap().count = 0;
    // the host's own card: OK picks again; L1 / R1 the costume and Select the hand, sent to everyone
    to(&mut m, Item::Seat(0));
    assert_eq!(m.lobby_ok(), Some("Change Character"));
    let picks = |fx: &[Effect]| fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(_)))));
    let c = m.players[0].costume;
    assert!(picks(&m.step(dev, Press { next: true, ..default() })));
    assert_ne!(m.players[0].costume, c);
    let swap = m.players[0].swap;
    assert!(picks(&m.step(dev, Press { hand: true, ..default() })));
    assert_ne!(m.players[0].swap, swap);
    m.step(dev, ok);
    assert_eq!(m.screen, Screen::Chars);
    m.screen = Screen::Lobby;
    // B213: Public / Private, remembered for the next Host
    to(&mut m, Item::Button("Public"));
    assert_eq!(m.lobby_ok(), Some("Make Private"));
    let fx = m.step(dev, ok);
    assert_eq!(net(&fx), Some(Cmd::Private(true)));
    assert!(fx.contains(&Effect::Online(Fx::SaveCfg)) && m.net.cfg.as_ref().is_some_and(|c| c.private));
    assert!(m.room().private);
    // a guest: Ready toggles; Leave leaves
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
    to(&mut m, Item::Button("Ready"));
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(true)));
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(false)));
    // B215: a countdown running: Ready is Cancel
    m.net.room.as_mut().unwrap().count = 3;
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Cancel));
    m.net.room.as_mut().unwrap().count = 0;
    // their own card: unready (it was), back to the select
    m.net.prepared = true;
    to(&mut m, Item::Seat(1));
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Prepared(false)));
    assert_eq!(m.screen, Screen::Chars);
    m.screen = Screen::Lobby;
    // no Leave button: Back (B929) goes home, the lobby kept (no prompt, no Leave)
    assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), Some(Cmd::SteppedAway(true)));
    assert_eq!((m.screen, m.lobby_kept(), m.net.leave), (Screen::Main, true, None));
    // taken out: only Leave is left
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    m.net.hosting = false;
    m.heard(Event::Failed("the host took you out of the lobby".into()));
    assert_eq!(m.items(), vec![Item::Button("Leave")]);
    // Name (F55: Settings › Online & Mods' first row): typed, saved to online.txt's name
    let mut m = Menu { screen: Screen::ModSettings, sel: 0, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    m.step(dev, ok);
    assert_eq!((m.screen, m.net.naming, m.net.entry.as_str()), (Screen::Code, true, "PLAYER"));
    m.net.entry.clear();
    "Sunny Day~".chars().for_each(|c| m.type_char(c));
    // B441: the popup's keys type capitals: ✕ on its "a", Space; ○ leaves the name as it was
    m.sel = 20;
    m.step(dev, ok);
    m.sel = osk::SPACE;
    m.step(dev, ok);
    assert_eq!(m.net.entry, "Sunny DayA ");
    let back = m.step(dev, Press { back: true, ..default() });
    assert_eq!((m.screen, m.sel, m.net.naming, m.net.cfg.as_ref().unwrap().name.as_str(), back), (Screen::ModSettings, 0, false, "Player", vec![Effect::Sound(1)]));
    m.step(dev, ok);
    m.net.entry = "Sunny Day".into();
    // a blank name isn't saved; Save keeps one that isn't
    let keep = std::mem::replace(&mut m.net.entry, " ".into());
    m.sel = osk::DONE;
    assert_eq!((m.step(dev, ok), m.screen), (vec![Effect::Sound(1)], Screen::Code));
    m.net.entry = keep;
    let fx = m.step(dev, ok);
    assert!(fx.contains(&Effect::Online(Fx::SaveCfg)), "{fx:?}");
    assert_eq!((m.screen, m.sel, m.net.cfg.unwrap().name.as_str()), (Screen::ModSettings, 0, "Sunny Day"));
}

/// B323: the relay URL's keys (F55: Settings › Online & Mods › Relay › Own relay...): a bad URL isn't saved, a
/// pasted one is trimmed and lands on Save, Save keeps it (the network restarts on it: Host and Join start from
/// this `cfg`) and its row shows its host; the name's entry is untouched by it.
#[test]
fn relay_custom_url() {
    let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
    let mut m = Menu { screen: Screen::ModSettings, sel: 1, net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let relay = |m: &Menu| m.net.cfg.as_ref().unwrap().relay.clone();
    m.step(dev, ok);
    m.step(dev, Press { up: true, ..default() });
    m.step(dev, ok);
    assert_eq!((m.screen, m.net.url, m.net.entry.as_str(), m.keys().len()), (Screen::Code, true, "https://", URL_KEYS.len()));
    m.net.entry = "relay.example.org".into();
    m.sel = URL_KEYS.len() + 2;
    assert!(!m.step(dev, ok).contains(&Effect::Online(Fx::SaveCfg)) && m.screen == Screen::Code && !m.net.status.is_empty());
    m.net.entry.clear();
    m.pasted(Some(" https://Relay.Example.org:8443 \n".into()), &mut vec![]);
    assert_eq!((m.net.entry.as_str(), m.sel), ("https://Relay.Example.org:8443", URL_KEYS.len() + 2));
    let fx = m.step(dev, ok);
    assert!(fx.contains(&Effect::Online(Fx::SaveCfg)) && fx.contains(&Effect::Online(Fx::Off)), "{fx:?}");
    let url = "https://relay.example.org:8443/";
    assert_eq!((m.screen, m.sel, m.net.url, relay(&m)), (Screen::ModSettings, 1, false, Relay::Own(url.into())));
    let cfg = m.net.cfg.clone().unwrap();
    assert_eq!((Online::parse(&cfg.text()), settings::relay_name(&cfg).as_str()), (cfg.clone(), "relay.example.org:"));
    m.sel = 0;
    m.step(dev, ok);
    assert_eq!((m.net.url, m.net.naming), (false, true));
}

/// A computer player on Random draws this machine's custom characters too, but not in a vanilla lobby.
#[test]
fn bot_random_draws_mods() {
    let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    // this machine's own (installed) mod: no skeleton carried over the wire
    m.mods = vec![crate::mods::Mod { skeleton: None, costumes: vec!["model/c00.glb".into()], ..crate::mods_online::for_match(&w, None) }];
    let modded = |m: &Menu| (0..2_000u64).any(|s| matches!(m.bot_draw(3, s.wrapping_mul(0x9e37_79b9_7f4a_7c15)), Some((super::super::Who::Mod(0), _))));
    assert!(modded(&m));
    m.net.room.as_mut().unwrap().vanilla = true;
    assert!(!modded(&m));
}

/// B520: mods off: this machine's own player on a custom character (the host's too) goes to its donor as the room's
/// seat did, hand kept; one still choosing on the select isn't moved; Random draws only disc characters and
/// costumes; a Random court is drawn again from the disc's.
#[test]
fn mods_off_puts_own_mods_on_their_donors() {
    let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.hosting, m.net.me, m.net.go, m.seats[0]) = (true, "host".into(), Some(Go::Host), Some(super::super::Dev::Keys));
    m.mods = vec![crate::mods::Mod { skeleton: None, costumes: vec!["model/c00.glb".into()], ..crate::mods_online::for_match(&w, None) }];
    m.align();
    m.put(0, Some(super::super::Who::Mod(0)));
    (m.players[0].ready, m.players[0].swap) = (true, true);
    let drawn = |m: &Menu| (0..2_000u64).map(|s| m.draw(0, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).collect::<Vec<_>>();
    assert!(drawn(&m).iter().any(|d| matches!(d, Some((super::super::Who::Mod(0), _)))));
    let r = m.net.room.as_mut().unwrap();
    r.vanilla = true;
    r.seats[0].as_mut().unwrap().pick = Pick { swap: true, ..Pick::disc(4, 0) };
    // still choosing on the select: left on it
    let mut chars = m.clone();
    (chars.screen, chars.players[0].ready) = (Screen::Chars, false);
    chars.align();
    assert_eq!(chars.who(0), super::super::Who::Mod(0));
    m.align();
    assert_eq!((m.who(0), m.players[0].costume, m.players[0].swap, m.players[0].ready), (super::super::Who::Disc(4), 0, true, true));
    assert_eq!(m.vanilla_repick(), None, "the room has it already");
    assert!(drawn(&m).iter().all(|d| matches!(d, Some((super::super::Who::Disc(_), c)) if *c < super::super::COSTUMES)));
    // a custom character readied after (the host refused it, the seat kept the pick before): on its donor, sent again
    m.net.room.as_mut().unwrap().seats[0].as_mut().unwrap().pick.char = 9;
    m.put(0, Some(super::super::Who::Mod(0)));
    m.players[0].ready = true;
    m.align();
    assert_eq!(m.vanilla_repick().map(|p| p[0].char), Some(4));
    // the host's mods pill on a Random court: the court drawn again
    m.court = super::super::COURTS;
    m.net.room.as_mut().unwrap().vanilla = false;
    let mut out = Vec::new();
    m.change_setting(4, 1, &mut out);
    assert!(out.contains(&Effect::Online(Fx::Net(Cmd::Vanilla(true)))) && out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Venue(c, ..))) if *c < super::super::COURTS)), "{out:?}");
    assert_eq!(out.iter().filter(|e| matches!(e, Effect::Sound(_))).count(), 1);
}

/// B234: a mod pick is named by the mod, not its donor, on the peer that has it and on one that doesn't (the
/// name rides along with the live place and the seat's pick).
#[test]
fn mod_name_not_donor() {
    let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
    // the guest with the mod, on it: its live place carries the name
    let mut a = Menu { screen: Screen::Chars, ..default() };
    a.mods = vec![crate::mods_online::for_match(&w, None)];
    a.seats[0] = Some(super::super::Dev::Keys);
    (a.players[0].modded, a.players[0].pick) = (true, 0);
    let live = a.lives();
    assert_eq!((live[0].char, live[0].r#mod.as_deref(), live[0].name.as_str()), (4, Some("emi"), "Emi"));
    // the host without it: still choosing, then ready with the mod's pick in the seat
    let mut b = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut b);
    (b.net.me, b.net.go) = ("host".into(), Some(Go::Code));
    let r = b.net.room.as_mut().unwrap();
    r.live.insert("k51qzi5uqu5d".into(), live);
    assert_eq!(b.remote_mod_name(1), Some("Emi"));
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(4, 0) };
    assert_eq!((b.remote_mod_name(1), b.remote_mod_name(2)), (Some("Emi"), None), "a disc pick keeps the sheet's name");
    // with the mod installed the select draws it as this machine's own (its name from its pack)
    b.mods = vec![crate::mods_online::for_match(&w, None)];
    assert_eq!(b.remote_mod_name(1), None);
    b.seats[0] = Some(super::super::Dev::Keys);
    b.align();
    assert_eq!(b.pick(1), (super::super::Who::Mod(0), 0));
}

/// The mod prompt up on the lobby with the cursor left far down by another screen (15 of its 4 rows): its first
/// row, not a panic.
#[test]
fn mod_prompt_with_a_stale_cursor() {
    let mut b = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut b);
    (b.net.ask, b.sel) = (Some(7), 15);
    let out = b.step(super::super::Dev::Keys, OK);
    assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Want(7))))), "{out:?}");
}

/// B484: the other side's mod is settled while this side still picks: asked about over the select (its cursors
/// kept), answered there (○: a stand-in this time), fetched at once with "always" on the confirm; the seat's note
/// says which.
#[test]
fn remote_mod_asked_on_the_select() {
    use super::super::Dev;
    let w = Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks: 7, dir: None };
    let iso = "/nonexistent-b484/hst.iso";
    let (net, mut rx) = Net::wired();
    let mut b = Menu { screen: Screen::Chars, ..default() };
    sample(&mut b);
    (b.net.me, b.net.go, b.settings.online_mods) = ("host".into(), Some(Go::Code), Ask::Each);
    b.seats[0] = Some(Dev::Keys);
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(4, 0) };
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("You don't have this mod: you'll be asked"));
    b.sel = 3;
    b.settle(iso, &net);
    assert_eq!((b.net.ask, b.sel, b.mod_asking()), (Some(7), 3, true), "asked on the select, its cursor left alone");
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("You don't have this mod: download it?"));
    let cursor = b.players[0].cursor;
    b.step(Dev::Keys, Press { down: true, ..default() });
    assert_eq!((b.net.ask_row, b.players[0].cursor), (1, cursor), "the prompt takes the press, not the grid");
    let out = b.step(Dev::Keys, OK);
    assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Want(7))))), "{out:?}");
    assert_eq!((b.net.ask, b.net.wanted.contains(&7), b.settings.online_mods, b.mod_asking()), (None, true, Ask::Each, false));
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod..."));
    // B537: how far, as its bytes come; another mod's (not wanted here) changes nothing
    b.download_progress(7, 0, 200);
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod: 0%"));
    b.download_progress(7, 101, 200);
    b.download_progress(8, 200, 200);
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod: 50%"));
    assert!(!b.net.progress.contains_key(&8));
    // M122: and to the lobby, in 5 % steps over all of them (one not started yet counts as none in)
    assert_eq!(b.fetching(), Some(50));
    b.net.wanted.insert(9);
    assert_eq!(b.fetching(), Some(25));
    b.net.wanted.remove(&9);
    // every player sees who is still downloading and how far, on its card and in Start
    let r = b.net.room.as_mut().unwrap();
    let peer = r.seats[1].as_ref().unwrap().peer.clone();
    r.fetching.insert(peer.clone(), 45);
    r.fetching.insert("host".into(), 50);
    let who = format!("you (50%), {} (45%)", name_of(r, &peer));
    assert_eq!(downloading(&b, b.net.room.as_ref().unwrap()).as_deref(), Some(who.as_str()));
    assert_eq!(status_line(&b), Some(format!("Still downloading a mod: {who}.")));
    b.net.room.as_mut().unwrap().fetching.clear();
    b.got_pack(iso, 7, b"not a pack");
    assert_eq!((b.net.progress.get(&7), b.remote_mod_note(1).as_deref()), (None, Some(STAND_IN)), "refused");
    b.net.looks.clear();
    b.net.wanted.insert(7);
    // asked again (its looks never came): ○ plays it as a stand-in
    b.net.wanted.clear();
    b.settle(iso, &net);
    assert!(b.mod_asking());
    b.step(Dev::Keys, Press { back: true, ..default() });
    assert_eq!((b.screen, b.net.ask, b.net.looks.get(&7)), (Screen::Chars, None, Some(&None)), "○ answers, it doesn't leave the select");
    assert_eq!(b.remote_mod_note(1).as_deref(), Some(STAND_IN));
    // "always": fetched with no prompt, on the confirm too
    while rx.try_recv().is_ok() {}
    (b.screen, b.settings.online_mods) = (Screen::Confirm, Ask::Always);
    b.net.looks.clear();
    b.settle(iso, &net);
    assert_eq!((b.net.ask, b.net.wanted.contains(&7)), (None, true));
    assert_eq!(rx.try_recv().ok(), Some(Cmd::Want(7)));
}

/// The host's court mod this guest doesn't have: fetched as a pick's looks ("always"), the guest not ready until
/// it's here, then the match draws the fetched copy (`--court-mod`).
#[test]
fn a_missing_court_mod_is_fetched_from_the_host() {
    let tmp = std::env::temp_dir().join(format!("hst-court-fetch-{}", std::process::id()));
    let host = tmp.join("host/gag_c07");
    std::fs::create_dir_all(&host).unwrap();
    let json = br#"{"asset":{"version":"2.0"}}"#;
    let glb = [&b"glTF"[..], &2u32.to_le_bytes(), &(20 + json.len() as u32).to_le_bytes(), &(json.len() as u32).to_le_bytes(), b"JSON", json].concat();
    std::fs::write(host.join("court.glb"), glb).unwrap();
    std::fs::write(host.join("mod.json"), r#"{"standard": 1, "kind": "court", "id": "gag_c07", "name": "Wonderland", "layout": 6}"#).unwrap();
    let wire = mo::CourtWire::of(&crate::mods_court::read(&host).unwrap());
    let pack = mo::pack(&host).unwrap();
    assert_eq!(wire.looks, mo::hash(&pack));
    let iso = tmp.join("guest/hst.iso").display().to_string();
    let (net, mut rx) = Net::wired();
    let mut b = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut b);
    (b.net.me, b.net.go, b.net.hosting, b.settings.online_mods) = ("g".into(), Some(Go::Code), false, Ask::Always);
    let r = b.net.room.as_mut().unwrap();
    r.seats.iter_mut().flatten().for_each(|s| s.pick.r#mod = None);
    r.court_mod = Some(mo::CourtWire { dir: None, ..wire.clone() });
    b.settle(&iso, &net);
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(sent.contains(&Cmd::Want(wire.looks)) && !sent.iter().any(|c| matches!(c, Cmd::Ready(_))), "{sent:?}");
    assert!(b.undecided() || b.net.wanted.contains(&wire.looks));
    b.got_pack(&iso, wire.looks, &pack);
    let dir = b.room_court_dir(b.net.room.as_ref().unwrap()).expect("fetched");
    assert!(dir.starts_with(mo::cache(&iso)));
    b.settle(&iso, &net);
    assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(c, Cmd::Ready(_))), "ready once it's here");
    // after the match: asked whether to keep it; "Not this time" isn't asked again this session, Never not at all
    b.net.keep = fetched(&b, &iso);
    assert_eq!(b.net.keep, [(dir.clone(), "Wonderland".to_string())]);
    assert!(b.lobby_asking());
    b.answer_keep(NOT_NOW, &mut Vec::new());
    assert!(!b.lobby_asking() && b.net.kept.contains(&dir) && fetched(&b, &iso).is_empty() && b.settings.keep_downloads == Ask::Each);
    b.net.kept.clear();
    b.settings.keep_downloads = Ask::Never;
    assert!(fetched(&b, &iso).is_empty());
    let _ = std::fs::remove_dir_all(&tmp);
}

/// B285: a mod pick shows as the mod for its owner (its pick carries it, its looks are its own folder) and, in the
/// lobby and the select, for a peer that downloaded it (kept after the roster, off the grid); a stand-in otherwise.
#[test]
fn own_and_downloaded_mods_show_as_themselves() {
    let dir = &hst_data::fixture::path("fixtures/mods/test_pc00");
    if !dir.is_dir() {
        return hst_data::fixture::skip("no fixtures/mods/test_pc00");
    }
    let m = crate::mods::read(dir).unwrap();
    let tmp = std::env::temp_dir().join(format!("hst-b285-{}", std::process::id()));
    // the owner: the pick carries the mod, and its looks are found in the roster
    let mut a = Menu { screen: Screen::Chars, mods: vec![m.clone()], ..default() };
    a.seats[0] = Some(super::super::Dev::Keys);
    (a.players[0].modded, a.players[0].pick) = (true, 0);
    let w = *a.wire(0).r#mod.expect("the owner's pick carries its mod");
    assert_eq!(mo::find(&w, 0, &a.mods, &tmp), Some(m.dir.clone()));
    // a guest that downloaded it: drawn as the mod in its seat, not on its own roster
    let got = mo::unpack(&mo::pack(dir).unwrap(), w.looks, &tmp).unwrap();
    let mut b = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut b);
    (b.net.me, b.net.go) = ("host".into(), Some(Go::Code));
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.picking.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(w.donor, 0) };
    let mut text = super::super::Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    b.borrow(&mut text);
    assert!(b.mods.is_empty(), "no looks yet: the donor stands in");
    b.net.looks.insert(w.looks, Some(got.dir));
    b.borrow(&mut text);
    assert_eq!((b.mods.len(), text.mods.len(), b.own_mods(), b.mods[0].id.as_str()), (1, 1, 0, w.id.as_str()));
    assert!(!b.roster().contains(&Some(super::super::Who::Mod(0))));
    // back in the lobby after the match: the menu's text is new, the borrowed mod's is put back
    text.mods.clear();
    b.borrow(&mut text);
    assert_eq!(text.mods.len(), 1);
    b.seats[0] = Some(super::super::Dev::Keys);
    b.align();
    assert_eq!((b.pick(1), b.remote_mod_name(1)), ((super::super::Who::Mod(0), 0), None));
    // gone with the lobby
    b.net.room = None;
    b.borrow(&mut text);
    assert!(b.mods.is_empty() && text.mods.is_empty());
    let _ = std::fs::remove_dir_all(&tmp);
}

/// B641: the host's countdown runs out while a guest is still on the select on a custom character: its seat held
/// the pick it joined with (Ashley, the grid's first), so the match played that, and with no mod in the line-up
/// nobody was asked about its looks. Its picks now go in as it stands once the countdown is on, the mod's wire with
/// them (read in first), and again when it moves on.
#[test]
fn a_countdown_takes_the_select_as_it_stands() {
    let src = &hst_data::fixture::path("fixtures/mods/getagrip_pc00_emi");
    if !src.is_dir() {
        return hst_data::fixture::skip("no fixtures/mods/getagrip_pc00_emi");
    }
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let p = std::fs::canonicalize(e.path()).unwrap();
            if p.is_dir() {
                copy(&p, &to.join(e.file_name()));
            } else {
                std::fs::copy(&p, to.join(e.file_name())).unwrap();
            }
        }
    }
    let tmp = std::env::temp_dir().join(format!("hst-b641-{}", std::process::id()));
    let dir = tmp.join("mods/getagrip_pc00_emi");
    copy(src, &dir);
    let m = crate::mods::read(&dir).unwrap();
    let (net, mut rx) = Net::wired();
    let mut g = Menu { screen: Screen::Chars, mods: vec![m.clone()], ..default() };
    sample(&mut g);
    (g.net.me, g.net.go, g.net.hosting) = ("r8mxw2pa0c1e".into(), Some(Go::Code), false);
    g.seats[0] = Some(super::super::Dev::Keys);
    // the seat holds what it joined with; the player is on the mod, not ready
    g.net.room.as_mut().unwrap().seats[2].as_mut().unwrap().pick = Pick::disc(0, 0);
    (g.players[0].modded, g.players[0].pick) = (true, 0);
    g.rush_picks(&net);
    assert!(rx.try_recv().is_err(), "no countdown: still choosing");
    g.net.room.as_mut().unwrap().count = 4;
    // a costume still in the browser's storage: read in first
    crate::modfs::add_lazy(&dir.join(&m.costumes[0]), 1);
    g.rush_picks(&net);
    assert!(rx.try_recv().is_err(), "still being read in");
    crate::modfs::loaded(&dir.display().to_string());
    g.rush_picks(&net);
    let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("the countdown takes the select as it stands") };
    assert_eq!((p.len(), p[0].char, p[0].r#mod.as_ref().map(|w| w.id.as_str())), (1, m.donor, Some(m.id.as_str())));
    g.rush_picks(&net);
    assert!(rx.try_recv().is_err(), "once for the same picks");
    // moved on to a disc character before the start: that goes in instead
    (g.players[0].modded, g.players[0].cursor) = (false, super::super::GRID.iter().position(|c| c.0 == 4).unwrap());
    g.rush_picks(&net);
    let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("sent again") };
    assert_eq!((p[0].char, p[0].r#mod.is_none()), (4, true));
    // ready (into the lobby) or no countdown: nothing more from here
    g.players[0].ready = true;
    (g.players[0].modded, g.players[0].pick) = (true, 0);
    g.rush_picks(&net);
    assert!(rx.try_recv().is_err());
    // on the Random card (where a guest's select opens, its join pick the grid's first): drawn once, sent as drawn
    g.net.room.as_mut().unwrap().count = 0;
    g.rush_picks(&net);
    g.players[0] = super::super::Player { random: true, ..default() };
    g.net.room.as_mut().unwrap().count = 3;
    g.rush_picks(&net);
    let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("the Random card drawn") };
    assert!(p[0].random && g.players[0].random, "still the ? card");
    let drawn = g.pick(0);
    g.rush_picks(&net);
    assert_eq!((g.pick(0), rx.try_recv().is_err()), (drawn, true), "drawn once");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// B530: the browser reads a mod's files in only when asked, so a pick readied before then went out as the bare
/// donor (every peer, the owner too, played the plain donor, and nobody was asked). Once read in it goes out again
/// with the mod, and the owner's own pick draws its own folder without being asked.
#[test]
fn a_mod_pick_goes_out_again_once_read_in() {
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let p = std::fs::canonicalize(e.path()).unwrap();
            if p.is_dir() {
                copy(&p, &to.join(e.file_name()));
            } else {
                std::fs::copy(&p, to.join(e.file_name())).unwrap();
            }
        }
    }
    let src = &hst_data::fixture::path("fixtures/mods/getagrip_pc00_emi");
    if !src.is_dir() {
        return hst_data::fixture::skip("no fixtures/mods/getagrip_pc00_emi");
    }
    let tmp = std::env::temp_dir().join(format!("hst-b530-{}", std::process::id()));
    let dir = tmp.join("mods/getagrip_pc00_emi");
    copy(src, &dir);
    let m = crate::mods::read(&dir).unwrap();
    // a costume still in the browser's storage
    crate::modfs::add_lazy(&dir.join(&m.costumes[0]), 1);
    let (net, mut rx) = Net::wired();
    let mut a = Menu { screen: Screen::Lobby, mods: vec![m.clone()], ..default() };
    sample(&mut a);
    (a.net.me, a.net.go, a.settings.online_mods) = ("host".into(), Some(Go::Code), Ask::Each);
    a.seats[0] = Some(super::super::Dev::Keys);
    (a.players[0].modded, a.players[0].pick) = (true, 0);
    let p = a.picks();
    assert_eq!((p.len(), p[0].char, p[0].r#mod.is_none()), (1, m.donor, true), "not read in: the donor alone");
    a.net.room.as_mut().unwrap().seats[0].as_mut().unwrap().pick = p[0].clone();
    a.mod_picks_out(&net);
    assert!(rx.try_recv().is_err(), "still being read in");
    crate::modfs::loaded(&dir.display().to_string());
    a.mod_picks_out(&net);
    let Ok(Cmd::Picks(p)) = rx.try_recv() else { panic!("sent again once read in") };
    let w = p[0].r#mod.clone().expect("with its mod now");
    assert_eq!((w.id.as_str(), w.looks), (m.id.as_str(), mo::hash(&mo::pack(&dir).unwrap())));
    a.mod_picks_out(&net);
    assert!(rx.try_recv().is_err(), "once per line-up");
    // the host seats it: the owner draws its own folder (even with a looks hash it no longer packs to), unasked
    let r = a.net.room.as_mut().unwrap();
    r.seats[0].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(Wire { dir: None, looks: w.looks ^ 1, ..*w })), ..p[0].clone() };
    r.ver += 1;
    a.settle("/nonexistent-b530/hst.iso", &net);
    assert_eq!((a.net.ask, a.net.looks.get(&(w.looks ^ 1))), (None, Some(&Some(dir.clone()))));
    assert!(std::iter::from_fn(|| rx.try_recv().ok()).any(|c| matches!(c, Cmd::Ready(_))), "settled: ready");
    a.mod_picks_out(&net);
    assert!(rx.try_recv().is_err(), "the seat has it: nothing to send");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Every lobby item reachable with ↑↓←→ from every other, whatever the seats hold (host and guest).
#[test]
fn arrows_reach_every_lobby_item() {
    let dev = super::super::Dev::Keys;
    let cpu = || Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(9, 4) });
    let guest = || Some(Seat { peer: "k51qzi5uqu5d".into(), pick: Pick::disc(1, 0) });
    let host = || Some(Seat { peer: "host".into(), pick: Pick::disc(6, 0) });
    for doubles in [false, true] {
        for mask in 0..if doubles { 27 } else { 3 } {
            for hosting in [true, false] {
                let mut m = Menu { screen: Screen::Lobby, ..default() };
                sample(&mut m);
                (m.net.me, m.net.go, m.seats[0], m.doubles, m.net.hosting) = ("host".into(), Some(Go::Host), Some(dev), doubles, hosting);
                let r = m.net.room.as_mut().unwrap();
                r.doubles = doubles;
                r.seats = vec![host()];
                let mut k = mask;
                for _ in 1..if doubles { 4 } else { 2 } {
                    r.seats.push([None, cpu(), guest()][k % 3].clone());
                    k /= 3;
                }
                let n = m.items().len();
                for from in 0..n {
                    let mut seen = vec![false; n];
                    let mut todo = vec![from];
                    while let Some(i) = todo.pop() {
                        if std::mem::replace(&mut seen[i], true) {
                            continue;
                        }
                        for f in [|k: &mut Press| k.up = true, |k: &mut Press| k.down = true, |k: &mut Press| k.left = true, |k: &mut Press| k.right = true] {
                            let mut c = m.clone();
                            c.sel = i;
                            let mut k = Press::default();
                            f(&mut k);
                            c.step(dev, k);
                            assert_eq!((c.screen, c.net.room.as_ref().map(|r| r.seats.len())), (Screen::Lobby, m.net.room.as_ref().map(|r| r.seats.len())));
                            todo.push(c.sel);
                        }
                    }
                    assert!(seen.iter().all(|&s| s), "doubles {doubles} mask {mask} hosting {hosting}: from {:?} not {:?}", m.items()[from], m.items().iter().zip(&seen).filter(|p| !p.1).collect::<Vec<_>>());
                }
            }
        }
    }
}

/// B370: a guest's hand toggle and Random card travel live (`Live`) and in the pick it readies on (`Pick`); the host's
/// lobby mirrors them onto the guest's seat, so its card and preview follow, and the match flags get the hand.
#[test]
fn hand_and_random_travel_live() {
    let mut g = Menu { screen: Screen::Chars, ..default() };
    sample(&mut g);
    (g.net.hosting, g.net.me, g.net.go, g.seats[0]) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(super::super::Dev::Keys));
    g.align();
    g.players[1].swap = true;
    let live = g.lives();
    assert_eq!(live.len(), 1);
    assert!(live[0].swap && !live[0].random);
    assert!(g.wire(1).swap);
    g.players[1].random = true;
    assert!(g.lives()[0].random && g.wire(1).random);
    // the host: Sunny Day's live place on seat 1, left-handed
    let mut h = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut h);
    (h.net.me, h.net.go, h.seats[0]) = ("host".into(), Some(Go::Host), Some(super::super::Dev::Keys));
    h.net.room.as_mut().unwrap().live.insert("k51qzi5uqu5d".into(), vec![Live { char: 1, swap: true, ..Default::default() }]);
    h.align();
    assert!(h.players[1].swap && !h.players[2].swap && !h.players[1].random);
    // the guest on the Random card: the host's lobby shows Random, not the card under it
    h.net.room.as_mut().unwrap().live.insert("k51qzi5uqu5d".into(), vec![Live { char: 1, random: true, ..Default::default() }]);
    h.align();
    assert!(h.players[1].random);
    // readied: the pick carries it
    let r = h.net.room.as_mut().unwrap();
    r.live.remove("k51qzi5uqu5d");
    let pick = &mut r.seats[1].as_mut().unwrap().pick;
    (pick.swap, pick.random) = (true, true);
    h.players[1].swap = false;
    h.align();
    assert!(h.players[1].swap && h.players[1].random);
}

/// B522: a guest's □ moves its player to the other team on the roster, its △ in the lobby (B880: □ is Remove
/// there), the legend saying so; the host's stays Singles / Doubles.
#[test]
fn a_guests_square_swaps_team() {
    let (dev, page) = (super::super::Dev::Keys, Press { page: true, ..default() });
    let mut g = Menu { screen: Screen::Chars, ..default() };
    sample(&mut g);
    (g.net.hosting, g.net.me, g.net.go, g.seats[0]) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(dev));
    g.align();
    assert_eq!(g.seats[1], Some(dev));
    let says = |m: &Menu, act| super::super::legend::acts(m, dev).into_iter().any(|(a, l)| a == act && l == "Swap team");
    let legend = |m: &Menu| says(m, super::super::legend::Act::Page);
    let in_lobby = |m: &Menu| says(m, super::super::legend::Act::Card);
    let card = Press { card: true, ..default() };
    assert!(legend(&g));
    let fx = g.step(dev, page);
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Team(1)))) && !fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Doubles(_))))), "{fx:?}");
    assert_eq!((g.seats[1], g.seats[3]), (None, Some(dev)), "the open seat on the far team");
    // the host's room comes back with the guest moved
    let r = g.net.room.as_mut().unwrap();
    r.seats.swap(1, 3);
    g.align();
    assert_eq!(g.seats[3], Some(dev));
    // from the lobby back (the near team has the host and an open seat now)
    g.screen = Screen::Lobby;
    g.sel = 0;
    assert!(in_lobby(&g) && !legend(&g));
    assert!(g.step(dev, card).contains(&Effect::Online(Fx::Net(Cmd::Team(3)))));
    assert_eq!(g.seats[1], Some(dev));
    // nowhere to go: a person in every seat over there
    let mut full = g.clone();
    full.net.room.as_mut().unwrap().seats = vec![Some(Seat { peer: "host".into(), pick: Pick::disc(0, 0) }), Some(Seat { peer: "k51qzi5uqu5d".into(), pick: Pick::disc(1, 0) })];
    full.net.room.as_mut().unwrap().doubles = false;
    full.align();
    assert!(!in_lobby(&full));
    assert_eq!(full.step(dev, card), vec![Effect::Sound(1)]);
    // F81: the host's △ never swaps team (F105b: it opens the seat's handicap sheet; ○ closes it); L3 is the Mode
    // menu
    let mut h = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut h);
    (h.net.hosting, h.net.me, h.net.go, h.seats[0]) = (true, "host".into(), Some(Go::Host), Some(dev));
    h.net.room.as_mut().unwrap().seats[2] = None;
    let fx = h.step(dev, card);
    assert!(!h.net.team.ask && !fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(_)))), "△: {fx:?}");
    h.step(dev, Press { back: true, ..default() });
    assert!(h.sheet.is_none());
    let fx = h.step(dev, Press { mode: true, ..default() });
    assert!(h.net.team.ask && !fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(_)))), "{fx:?}");
    // B938: the Mode menu, its Tournament under the lobby's Match
    h.step(dev, Press { down: true, ..default() });
    let fx = h.step(dev, Press { ok: true, ..default() });
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "{fx:?}");
    assert!(h.lobby_team().is_none());
}

/// Hosting with the relay down: Copy Link (and the code pill) copy the long code, which works without it.
#[test]
fn copy_long_code_while_the_relay_is_down() {
    let dev = super::super::Dev::Keys;
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.net.go, m.seats[0], m.net.hosting, m.net.joinable) = ("host".into(), Some(Go::Host), Some(dev), true, false);
    m.net.code = "endpointacxfr74igmsbvsbnn73wcecg5vt3kbzncqwfrdiampuufwnhkublmaa".into();
    assert!(crate::net::is_ticket(&m.net.code));
    m.sel = m.items().iter().position(|&i| i == Item::Button("Copy Link")).unwrap();
    assert_eq!(m.lobby_ok(), Some("Copy Long Code"));
    assert!(m.clone().step(dev, Press { ok: true, ..default() }).contains(&Effect::Online(Fx::Copy)));
    m.net.joinable = true;
    assert_eq!(m.lobby_ok(), Some("Copy Link"), "the short code's link once the relay's up");
}

/// B370: ←→ go along the seat cards (a computer's card onto its ✕ and back), ↓ from a card to the bottom row, ↑ to
/// the settings row, and from the settings row on up to the top bar; the code pill's OK copies the link (as
/// Copy Link).
#[test]
fn arrows_cross_the_lobby_cards() {
    let dev = super::super::Dev::Keys;
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.net.go, m.seats[0], m.net.hosting) = ("host".into(), Some(Go::Host), Some(dev), true);
    m.doubles = true;
    m.net.room.as_mut().unwrap().seats[3] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(9, 4) });
    let items = m.items();
    let at = |it: Item| items.iter().position(|&i| i == it).unwrap();
    let go = |from: Item, f: fn(&mut Press)| {
        let mut c = m.clone();
        c.sel = at(from);
        let mut k = Press::default();
        f(&mut k);
        c.step(dev, k);
        items[c.sel]
    };
    assert_eq!(go(Item::Seat(0), |k| k.right = true), Item::Seat(1));
    assert_eq!(go(Item::Seat(1), |k| k.right = true), Item::Seat(2), "across VS");
    assert_eq!(go(Item::Seat(2), |k| k.left = true), Item::Seat(1));
    assert_eq!(go(Item::Seat(3), |k| k.right = true), Item::Seat(3), "the court's edge");
    assert!(matches!(go(Item::Seat(1), |k| k.down = true), Item::Set(_)), "↓ onto the strip");
    assert!(matches!(go(Item::Seat(0), |k| k.up = true), Item::Button(_) | Item::Mode), "↑ onto the bar");
    // B616: Start under the strip where its cells and Start won't fit one row (4:3), inline with them where they do
    assert_eq!(go(Item::Set(5), |k| k.down = true), Item::Button("Start"), "Start under the settings");
    let mut wide = Menu { grid: super::super::Grid::fit(16.0 / 9.0), ..m.clone() };
    wide.sel = at(Item::Set(5));
    wide.step(dev, Press { right: true, ..default() });
    assert_eq!(items[wide.sel], Item::Button("Start"), "Start inline with the settings");
    // the code pill: OK copies the link
    let mut c = m.clone();
    c.sel = at(Item::Button("Code"));
    let out = c.step(dev, Press { ok: true, ..default() });
    assert!(out.iter().any(|e| matches!(e, Effect::Online(Fx::Copy))), "{out:?}");
    assert_eq!(c.screen, Screen::Lobby);
}

/// B201: the select's panels are the lobby's seats (this machine's player in the one it holds, the others' live
/// places beside it, their ready costumes taken); the host's computer players and singles / doubles.
#[test]
fn shared_select_and_host_bots() {
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
    // a guest holding seat 1: its player moves there, the host's and ACE-42's live places fill the others
    let mut m = Menu { screen: Screen::Chars, ..default() };
    sample(&mut m);
    let r = m.net.room.as_mut().unwrap();
    r.live.insert("host".into(), vec![Live { char: 6, costume: 2, ready: true, r#mod: None, name: String::new(), ..Default::default() }]);
    r.live.insert("r8mxw2pa0c1e".into(), vec![Live { char: 4, costume: 1, ready: false, r#mod: None, name: String::new(), ..Default::default() }]);
    (m.net.hosting, m.net.me, m.net.go, m.seats[0], m.doubles) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(dev), false);
    m.players[0].cursor = 3;
    m.align();
    assert_eq!((m.doubles, m.seats), (true, [None, Some(dev), None, None]));
    assert_eq!(m.players[1].cursor, 3, "this machine's own place kept");
    assert_eq!((m.pick(0), m.players[0].ready), ((super::super::Who::Disc(6), 2), true));
    assert_eq!((m.pick(2), m.players[2].ready), ((super::super::Who::Disc(4), 1), false));
    assert_eq!((m.players[3].ready, m.remote(3).is_none(), m.remote(1).is_none()), (false, true, true));
    // B66: the host's ready costume is passed over; this machine's place goes out
    m.players[1].cursor = super::super::GRID.iter().position(|g| g.0 == 6).unwrap();
    m.players[1].costume = 2;
    assert!(m.blocked(1));
    assert_eq!(m.lives(), vec![Live { char: 6, costume: 2, ready: false, r#mod: None, name: String::new(), ..Default::default() }]);
    // the host: OK on the open seat adds a computer player nobody has and opens the select on it (B216): the
    // host's device drives its cursor; ready, its pick goes to the lobby
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.net.go, m.seats[0]) = ("host".into(), Some(Go::Host), Some(dev));
    m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
    let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, ok)) else { panic!() };
    assert!(!m.bot_taken(3).unwrap().contains(&(p.char, p.costume)));
    // B217: added on Random: every character and costume comes up, never a taken one
    let taken = m.bot_taken(3).unwrap();
    assert!(!taken.is_empty());
    let drawn: HashSet<(usize, usize)> = (0..20_000u64).map(|s| m.bot_random(3, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).map(|p| p.map(|p| (p.char, p.costume)).unwrap()).collect();
    assert_eq!(drawn.len(), super::super::CHARS * super::super::COSTUMES - taken.len());
    assert!(drawn.iter().all(|t| !taken.contains(t)));
    assert_eq!((m.screen, m.net.edit, m.driven(dev), m.players[3].ready), (Screen::Chars, Some(3), Some(3), false));
    m.align();
    assert_eq!(m.players[3].char(), p.char, "the seat being picked isn't overwritten by the room");
    // from the grid's first card (the add drew a random one), so the steps below land on known picks
    (m.players[3].cursor, m.players[3].costume) = (0, 0);
    // (from Jun, ← onto Cody)
    m.players[3].cursor = super::super::GRID.iter().position(|g| g.0 == 2).unwrap();
    m.step(dev, Press { left: true, ..default() });
    m.step(dev, Press { next: true, ..default() });
    let c = m.players[3].char();
    let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, ok)) else { panic!() };
    // Cody: Sunny Day is ready on costume 1, so it landed on 2 and R1 took it to 3
    assert_eq!((p.char, p.costume, m.screen, m.net.edit), (c, 2, Screen::Lobby, None));
    assert_eq!(m.items()[m.sel], Item::Seat(3), "the cursor stays on the computer's card");
    let mut r = m.net.room.clone().unwrap();
    r.seats[3] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick::disc(6, 0) });
    m.heard(Event::Room(r));
    assert_eq!(m.items()[m.sel], Item::Seat(3), "and once the lobby has it");
    // OK on a computer's seat: its pick on the select again; ○ back to the lobby as it was
    m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
    assert_eq!(net(&m.step(dev, ok)), None);
    assert_eq!((m.screen, m.players[3].char(), m.players[3].ready), (Screen::Chars, 6, false));
    assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), None);
    assert_eq!((m.screen, m.net.edit, m.items()[m.sel]), (Screen::Lobby, None, Item::Seat(3)), "back on the computer's card");
    let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { next: true, ..default() })) else { panic!() };
    assert_eq!((p.char, p.costume, m.items()[m.sel]), (6, 1, Item::Seat(3)), "the host's costume 0 of the same character taken");
    m.net.room.as_mut().unwrap().seats[3].as_mut().unwrap().pick.random = true;
    let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { next: true, ..default() })) else { panic!() };
    assert!(p.random, "a new costume keeps a Random computer hidden");
    // the arrows never take it off (no ✕ to land on); □ does (B880), its hint on the card
    for k in [Press { right: true, ..default() }, Press { left: true, ..default() }, ok] {
        let mut c = m.clone();
        c.sel = c.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
        let fx = c.step(dev, k);
        assert!(!fx.contains(&Effect::Online(Fx::Net(Cmd::Bot(3, None)))), "{k:?}: {fx:?}");
        let fx = c.step(dev, ok);
        assert!(!fx.contains(&Effect::Online(Fx::Net(Cmd::Bot(3, None)))), "{k:?} then OK: {fx:?}");
    }
    assert_eq!((m.items()[m.sel], net(&m.step(dev, Press { page: true, ..default() }))), (Item::Seat(3), Some(Cmd::Bot(3, None))));
    // F9: a full doubles lobby goes on to Tournament, and Tournament back to Singles
    m.sel = m.items().iter().position(|it| *it == Item::Mode).unwrap();
    // B938: by way of the Mode menu (on Match: Doubles; Tournament: Doubles under it)
    assert_eq!((net(&m.step(dev, ok)), m.net.team.ask), (None, true));
    m.step(dev, Press { down: true, ..default() });
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Tour(true)));
    m.net.room.as_mut().unwrap().tour = true;
    m.sel = m.items().iter().position(|it| *it == Item::Mode).unwrap();
    // and back: on Tournament: Doubles, up to Match, left to Singles
    assert_eq!((net(&m.step(dev, ok)), m.net.team.ask), (None, true));
    m.step(dev, Press { up: true, ..default() });
    m.step(dev, Press { left: true, ..default() });
    assert_eq!(net(&m.step(dev, ok)), Some(Cmd::Doubles(false)));
}

/// B311: a computer player the host adds starts on the last pick readied, else the default an open seat gets at
/// Start, never on Random by itself; ○ leaves the lobby on that pick.
#[test]
fn an_added_computer_keeps_the_last_or_default_pick() {
    let dev = super::super::Dev::Keys;
    let net = |fx: &[Effect]| fx.iter().find_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None });
    let add = |last: Option<Option<super::super::Who>>| {
        let mut m = Menu { screen: Screen::Lobby, ..default() };
        sample(&mut m);
        (m.net.me, m.net.go, m.seats[0], m.last) = ("host".into(), Some(Go::Host), Some(dev), last);
        m.sel = m.items().iter().position(|it| *it == Item::Seat(3)).unwrap();
        let Some(Cmd::Bot(3, Some(p))) = net(&m.step(dev, Press { ok: true, ..default() })) else { panic!() };
        (m, p)
    };
    // nothing readied yet: the first character nobody holds (the host has Sunny Day's 1 and its own 6)
    let (mut m, p) = add(None);
    assert_eq!((p.char, p.costume, p.random), (0, 0, false));
    assert_eq!((m.players[3].char(), m.players[3].random), (0, false), "the select opens on it too");
    assert_eq!(net(&m.step(dev, Press { back: true, ..default() })), None, "○ leaves the lobby's pick as it is");
    assert_eq!(m.screen, Screen::Lobby);
    // the last ready on the host's own character: its next free costume
    let (m, p) = add(Some(Some(super::super::Who::Disc(6))));
    assert_eq!((p.char, p.costume, p.random), (6, 1, false));
    assert_eq!((m.players[3].char(), m.players[3].costume), (6, 1), "the select on the lobby's costume");
    // the last ready on the Random card: a Random draw
    let (m, p) = add(Some(None));
    assert!(p.random && m.players[3].random);
}

/// B214: ←→↑↓ walk the host's lobby grid (seats, then the buttons three to a row; F55: the Online menu's column
/// went with it).
#[test]
fn cursor_walks_the_grids() {
    let dev = super::super::Dev::Keys;
    let [l, r, u, d] = [0, 1, 2, 3].map(|i| Press { left: i == 0, right: i == 1, up: i == 2, down: i == 3, ..default() });
    // B449, the host's lobby: the plates left to right; ↓ the strip
    // along, ↓ the bottom row; ↑ the bar
    let walk = |m: &mut Menu, steps: &[(Press, Item)]| {
        for (n, (k, to)) in steps.iter().enumerate() {
            m.step(dev, *k);
            assert_eq!(m.items()[m.sel], *to, "step {n}");
        }
    };
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.hosting, m.sel) = (true, 0);
    let (seat, set, b) = (Item::Seat, Item::Set, Item::Button);
    walk(&mut m, &[(r, seat(1)), (r, seat(2)), (l, seat(1)), (r, seat(2)), (r, seat(3))]);
    m.sel = m.items().iter().position(|i| *i == set(0)).unwrap();
    walk(&mut m, &[(r, set(1)), (r, set(2)), (r, set(3)), (r, set(4)), (l, set(3))]);
    // M121: the top bar left to right: Copy link, Public, the code, Singles / Doubles
    m.sel = m.items().iter().position(|i| *i == b("Copy Link")).unwrap();
    walk(&mut m, &[(r, b("Public")), (r, b("Code")), (r, Item::Mode), (l, b("Code"))]);
    m.sel = m.items().iter().position(|i| *i == set(5)).unwrap();
    // B616: at 4:3 Start is under the strip (its cells and Start don't fit one row)
    walk(&mut m, &[(d, b("Start"))]);
    // every item reachable with the arrows, the host's and a guest's
    for guest in [false, true] {
        if guest {
            (m.net.hosting, m.net.me) = (false, "k51qzi5uqu5d".into());
        }
        let n = m.items().len();
        let mut seen = vec![false; n];
        let mut todo = vec![0];
        while let Some(at) = todo.pop() {
            if std::mem::replace(&mut seen[at], true) {
                continue;
            }
            for k in [l, r, u, d] {
                let mut c = m.clone();
                c.sel = at;
                c.step(dev, k);
                todo.push(c.sel);
            }
        }
        assert!(seen.iter().all(|&s| s), "guest {guest}: {:?} {seen:?}", m.items());
    }
}

/// B195: Find lists every open lobby before any pick; choosing one takes this machine's controllers (no more
/// than its open seats), joins on placeholder picks, and the seat opens the character select.
#[test]
fn loading_states_end() {
    // B236: Find spins until both lists are in (or it fails); a join spins until seated or refused
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let mut m = Menu { seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let _ = ok;
    m.club_online(super::super::home::Row::FindLobby, &mut Vec::new());
    // B267: one list per lookup (LAN, DHT board, slots), each as it answers
    assert_eq!(m.net.finding, crate::net::FINDS);
    for left in (0..crate::net::FINDS).rev() {
        m.heard(Event::Found(vec![]));
        assert_eq!(m.net.finding, left);
    }
    assert_eq!((m.net.finding, m.net.fail), (0, None));
    assert!(m.net.status.starts_with("No open lobbies"), "{}", m.net.status);
    m.net.finding = 2;
    m.heard(Event::Failed("DHT: down".into()));
    assert_eq!((m.net.finding, m.net.fail), (0, Some("Couldn't search for lobbies")));
    (m.net.go, m.net.pick_next, m.screen) = (Some(Go::Code), true, Screen::Lobby);
    m.heard(Event::Failed("timed out".into()));
    assert_eq!((m.net.pick_next, m.net.fail), (false, Some("Couldn't join the lobby")));
}

/// B467: the Online screen's own search failing keeps its reason for the card (not "none open"), and the next
/// answer clears it; on the Find screen the reason is the status under "Couldn't search for lobbies".
#[test]
fn online_card_says_why_it_found_none() {
    let mut m = Menu { screen: Screen::Online, net: View { cfg: Some(Online::default()), finding: 1, ..default() }, ..default() };
    m.heard(Event::Failed("Couldn't read the lobby list: busy.".into()));
    assert_eq!((m.net.finding, m.net.fail, m.net.why.as_str()), (0, None, "Couldn't read the lobby list: busy."));
    assert!(m.net.status.is_empty());
    m.heard(Event::Found(vec![]));
    assert!(m.net.why.is_empty());
    let mut m = Menu { screen: Screen::Lobbies, net: View { finding: 1, go: Some(Go::Find), ..default() }, ..default() };
    m.heard(Event::Failed("Couldn't read the lobby list: busy.".into()));
    assert_eq!((m.net.fail, m.net.status.as_str()), (Some("Couldn't search for lobbies"), "Couldn't read the lobby list: busy."));
}

/// B279: a guest back from the results ahead of its host has only Leave until the host's lobby comes.
#[test]
fn waits_for_the_hosts_lobby() {
    let room = Room { seats: vec![None, None], ..default() };
    let mut m = Menu { screen: Screen::Lobby, net: View { room: Some(room.clone()), me: "g".into(), started: true, ..default() }, ..default() };
    assert_eq!(m.items(), [Item::Button("Leave")]);
    m.heard(Event::Match("host".into(), Msg::Lobby(Room { ver: 7, ..room })));
    assert_eq!((m.net.started, m.net.room.as_ref().map(|r| r.ver)), (false, Some(7)));
    // no seat of its own in this room yet: the buttons
    assert_eq!(m.items(), GUEST_BUTTONS.map(Item::Button));
}

/// M22: another build's lobby is listed greyed out; OK on it says why and doesn't join.
#[test]
fn another_builds_lobby_is_not_joined() {
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let mut m = Menu { screen: Screen::Lobbies, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let l = |build: &str| Listing { id: "X".into(), name: "Kim".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: build.into(), rules: String::new(), ..Default::default() };
    m.heard(Event::Found(vec![l("0.0.0 1a2b3c4"), l(crate::handshake::build())]));
    let fx = m.step(dev, ok);
    assert_eq!(m.screen, Screen::Lobbies);
    assert!(!fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Join(..))))), "{fx:?}");
    assert!(m.net.status.contains(&format!("host 0.0.0 1a2b3c4, you {}", crate::handshake::build())), "{}", m.net.status);
    m.sel = 1;
    let fx = m.step(dev, ok);
    assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Join(..))))), "the same build's joins: {fx:?}");
}

#[test]
fn find_first_then_pick_in_the_lobby() {
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let mut m = Menu { seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..default() }, ..default() };
    let mut fx = Vec::new();
    m.club_online(super::super::home::Row::FindLobby, &mut fx);
    assert_eq!(m.screen, Screen::Lobbies);
    assert!(fx.contains(&Effect::Online(Fx::Net(Cmd::Find))), "{fx:?}");
    // a singles and a doubles lobby side by side
    let l = |id: &str, doubles, taken| Listing { id: id.into(), name: id.into(), doubles, court: 1, taken, seats: if doubles { 4 } else { 2 }, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new(), ..Default::default() };
    m.heard(Event::Found(vec![l("S", false, 1), l("D", true, 2)]));
    assert_eq!(m.net.list.len(), 2);
    for (sel, id, doubles, fit) in [(0, "S", false, 1), (1, "D", true, 2)] {
        m.screen = Screen::Lobbies;
        m.sel = sel;
        let fx = m.step(dev, ok);
        assert_eq!((m.screen, m.doubles, m.local_max()), (Screen::Chars, doubles, fit), "B392/M120: straight into its select");
        let Some(Effect::Online(Fx::Net(Cmd::Join(code, picks)))) = fx.into_iter().find(|e| matches!(e, Effect::Online(_))) else { panic!() };
        assert_eq!((code.as_str(), picks.len()), (id, 1));
        // seated: the lobby's character select; ready there: the picks into the held seat
        let mut r = Room { doubles, seats: vec![None; if doubles { 4 } else { 2 }], ..Default::default() };
        r.seats[1] = Some(Seat { peer: "me".into(), pick: picks[0].clone() });
        r.picking.insert("me".into());
        m.heard(Event::Room(r));
        assert_eq!(m.screen, Screen::Chars);
        let fx = m.step(dev, ok);
        assert_eq!(m.screen, Screen::Lobby);
        assert!(fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Picks(p))) if p.len() == 1)), "{fx:?}");
        // a later line-up doesn't reopen the select
        m.heard(Event::Room(m.net.room.clone().unwrap()));
        assert_eq!(m.screen, Screen::Lobby);
    }
    // turned away while picking: the lobby screen says why
    m.screen = Screen::Chars;
    m.heard(Event::Failed("Refused: full".into()));
    assert_eq!(m.screen, Screen::Lobby);
}

/// B545: while a join is on its way in nothing says it can't join: the open seat says it's joining (not the host's
/// "friends can join once the relay is up"), a dropped search's late answers don't touch it, and Quickplay's
/// failed try at one lobby isn't the end of it (it goes on to the next, or opens one).
#[test]
fn joining_shows_no_failure_before_it_fails() {
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let l = Listing { id: "S".into(), name: "Kim".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new(), ..Default::default() };
    let mut m = Menu { screen: Screen::Lobbies, seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), finding: 2, ..default() }, ..default() };
    m.heard(Event::Found(vec![l.clone()]));
    m.step(dev, ok);
    assert_eq!((m.screen, m.net.pick_next), (Screen::Chars, true));
    let joining = |m: &Menu| {
        assert_eq!((m.screen, m.net.fail), (Screen::Chars, None));
        assert_eq!(reach(&m.net), Reach::Connecting);
        assert!(reach_line(&m.net).is_some_and(|(t, _)| t == "Joining the lobby..."), "{:?}", reach_line(&m.net));
        assert_eq!(super::super::roster::open_line(m), "Joining the lobby...");
    };
    joining(&m);
    // the Find it cut short, still answering
    m.heard(Event::Found(vec![]));
    m.heard(Event::Failed(format!("{}: busy.", crate::net::LIST_UNREAD)));
    joining(&m);
    assert!(m.net.status.is_empty(), "{}", m.net.status);
    m.heard(Event::Status("Joining Kim...".into()));
    joining(&m);
    // the host's line-up: in
    let mut r = Room { seats: vec![None; 2], ..Default::default() };
    r.seats[0] = Some(Seat { peer: "host".into(), pick: m.picks()[0].clone() });
    r.seats[1] = Some(Seat { peer: "me".into(), pick: m.picks()[0].clone() });
    m.heard(Event::Room(r));
    assert_eq!((m.screen, reach(&m.net)), (Screen::Chars, Reach::Up));
    // a real refusal still says so
    m.net.room = None;
    m.screen = Screen::Lobbies;
    m.sel = 0;
    m.net.list = vec![l];
    m.step(dev, ok);
    m.heard(Event::Failed("Refused: full".into()));
    assert_eq!((m.screen, m.net.fail), (Screen::Lobby, Some("Couldn't join the lobby")));
    // Quickplay: one stale lobby unreachable, then this machine hosts
    m.back_to_online(&mut Vec::new());
    m.club_online(super::super::home::Row::Local, &mut Vec::new());
    // B906: Singles or Doubles first
    assert_eq!((m.net.go, m.screen), (Some(Go::Quick), Screen::Mode));
    m.step(dev, ok);
    assert_eq!((m.net.go, m.screen), (Some(Go::Quick), Screen::Chars));
    assert_eq!(super::super::roster::open_line(&m), "Finding a lobby...");
    m.heard(Event::Failed("Couldn't find the host's address".into()));
    assert_eq!((m.screen, m.net.fail, m.net.pick_next), (Screen::Chars, None, true));
    m.heard(Event::Hosting);
    m.heard(Event::Failed("relay down".into()));
    assert_eq!((m.screen, m.net.fail), (Screen::Lobby, Some("Couldn't find or create a lobby")));
}

/// B496: Find's list comes from discovery (late, stale or different per player): Join by Code is a row under
/// Refresh and □ from anywhere on the list, and its Back goes back to the list (M210).
#[test]
fn find_offers_join_by_code() {
    let dev = super::super::Dev::Keys;
    let l = Listing { id: "S".into(), name: "S".into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new(), ..Default::default() };
    for (sel, p) in [(2, Press { ok: true, ..default() }), (0, Press { page: true, ..default() }), (1, Press { page: true, ..default() })] {
        let net = View { cfg: Some(Online::default()), list: vec![l.clone()], go: Some(Go::Find), finding: 1, ..default() };
        let mut m = Menu { screen: Screen::Lobbies, sel, seats: [Some(dev), None, None, None], net, ..default() };
        m.step(dev, p);
        assert_eq!((m.screen, m.net.naming, m.net.url, m.net.go, m.net.entry.as_str()), (Screen::Code, false, false, None, ""));
        assert!(m.net.from_find);
        // M210: its Back is back on Find a lobby's Join by code pill, the list kept; Find's Back goes home
        m.step(dev, Press { back: true, ..default() });
        assert_eq!((m.screen, m.sel, m.net.go, m.net.list.len(), m.net.from_find), (Screen::Lobbies, 2, Some(Go::Find), 1, false));
        m.step(dev, Press { back: true, ..default() });
        assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(super::super::home::Row::Local)));
    }
    // Back is the last row, after Join by Code
    let mut m = Menu { screen: Screen::Lobbies, sel: 3, net: View { cfg: Some(Online::default()), list: vec![l], go: Some(Go::Find), ..default() }, ..default() };
    m.step(dev, Press { ok: true, ..default() });
    assert_eq!(m.screen, Screen::Main);
}

/// B159: Enter on the keyboard finishes the entry, it doesn't type the hovered key.
#[test]
fn enter_finishes_entry() {
    use bevy::input::{ButtonState, keyboard::{Key, KeyboardInput}};
    let mut app = App::new();
    app.add_message::<KeyboardInput>().init_resource::<ButtonInput<KeyCode>>().add_systems(Update, typing);
    let mut m = Menu { screen: Screen::Code, net: View { naming: true, entry: "SUNNY".into(), cfg: Some(Online::default()), ..default() }, ..default() };
    m.sel = 0; // hovering "A"
    app.insert_resource(m);
    for code in [KeyCode::Enter, KeyCode::NumpadEnter] {
        app.world_mut().resource_mut::<Menu>().sel = 0;
        app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: Key::Enter, state: ButtonState::Pressed, text: None, repeat: false, window: Entity::PLACEHOLDER });
        app.update();
        assert_eq!(app.world().resource::<Menu>().sel, osk::DONE, "{code:?}: on Save");
    }
    let mut m = app.world_mut().remove_resource::<Menu>().unwrap();
    m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
    assert_eq!((m.screen, m.net.cfg.unwrap().name.as_str()), (Screen::ModSettings, "SUNNY"), "saved without the hovered A");
}

/// B207: Start on a pad finishes the entry from any hovered key, as Enter.
#[test]
fn start_finishes_entry() {
    use bevy::input::keyboard::KeyboardInput;
    let mut app = App::new();
    app.add_message::<KeyboardInput>().init_resource::<ButtonInput<KeyCode>>().add_systems(Update, typing);
    let mut m = Menu { screen: Screen::Code, net: View { naming: true, entry: "SUNNY".into(), cfg: Some(Online::default()), ..default() }, ..default() };
    m.sel = 5; // hovering "F"
    app.insert_resource(m);
    let mut g = Gamepad::default();
    g.digital_mut().press(GamepadButton::Start);
    app.world_mut().spawn(g);
    app.update();
    let mut m = app.world_mut().remove_resource::<Menu>().unwrap();
    assert_eq!(m.sel, osk::DONE, "on Save");
    // the same Start is the pad's OK
    m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
    assert_eq!((m.screen, m.net.cfg.unwrap().name.as_str()), (Screen::ModSettings, "SUNNY"), "saved without the hovered F");
}

/// B526: a browser's LAN host has Paste (a guest's link back) where Public is; a guest waiting on the host, Copy Link.
#[test]
fn a_lan_lobby_pastes_and_copies_links_back() {
    use crate::net::rtc::{ANSWER, OFFER, Sig};
    let dev = super::super::Dev::Keys;
    let ok = Press { ok: true, ..default() };
    let sig = Sig { ufrag: "abcd".into(), pwd: "p".repeat(22), fingerprint: [1; 32], ..default() };
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.net.hosting, m.net.code) = ("host".into(), true, sig.code(OFFER));
    let items = m.items();
    assert!(items.contains(&Item::Button("Paste")) && !items.contains(&Item::Button("Public")), "{items:?}");
    m.sel = items.iter().position(|i| *i == Item::Button("Paste")).unwrap();
    assert_eq!(m.lobby_ok(), Some("Paste"));
    assert!(m.step(dev, ok).contains(&Effect::Online(Fx::Paste)));
    // the open seats' note fits its three lines
    assert!(super::super::wrap(HOST_LAN, 30).len() <= 3);
    // the guest's answer, before the host's room reaches it
    let mut g = Menu { screen: Screen::Lobby, ..default() };
    g.net.code = Sig { to: "abcd".into(), ..sig }.code(ANSWER);
    assert_eq!(g.items(), vec![Item::Button("Copy Link"), Item::Button("Leave")]);
    assert!(g.step(dev, ok).contains(&Effect::Online(Fx::Copy)));
}

/// M197: an unfinished match on offer: resuming, the settings and seats don't change and Start waits for the
/// dropped player; the Match picker's New match frees them, the host's own court and rules again.
#[test]
fn a_saved_match_is_resumed_or_not() {
    let mut m = Menu { screen: Screen::Lobby, grid: super::super::Grid::fit(16.0 / 9.0), ..default() };
    sample(&mut m);
    let (dev, ok) = (super::super::Dev::Keys, Press { ok: true, ..default() });
    let r = m.net.room.as_mut().unwrap();
    r.picking.clear();
    let saved = Box::new(r.clone());
    r.seats[2] = None;
    r.resume = Some(crate::net::Resume { chip: "3-5 · 40-40 · MAYA to serve".into(), score: "3-5".into(), on: true, saved });
    let net = |fx: &[Effect]| fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect::<Vec<_>>();
    let at = |m: &Menu, it: Item| m.items().iter().position(|x| *x == it).unwrap();
    // B932: the seats' players may change (resume_tests.rs), the settings not
    for it in [Item::Set(2), Item::Set(0), Item::Button("Start")] {
        m.sel = at(&m, it);
        let fx = m.step(dev, ok);
        assert!(net(&fx).iter().all(|c| !matches!(c, Cmd::Start | Cmd::Venue(..))) && m.screen == Screen::Lobby, "{it:?}: {fx:?}");
    }
    m.sel = at(&m, Item::Button("Match"));
    assert_eq!(m.lobby_ok(), Some("New Match"));
    let sent = net(&m.step(dev, ok));
    assert!(matches!(sent[..], [Cmd::ResumeOn(false), Cmd::Venue(..), ..]), "{sent:?}");
    m.net.room.as_mut().unwrap().resume.as_mut().unwrap().on = false;
    assert_eq!(m.lobby_ok(), Some("Resume"));
    assert_eq!(net(&m.step(dev, ok)), vec![Cmd::ResumeOn(true)]);
}

/// B921: the online lobby's and select's Mode / Swap team button shows the art of the device that last pressed,
/// whichever device is seated (a click seats the keyboard): pad glyphs while a pad plays, keys on the keyboard; its
/// glyph the lobby's △ (B880), the select's □; the host's Mode L3 on both (F81).
#[test]
fn mode_pill_art_follows_the_device_that_last_pressed() {
    use super::super::legend::Style;
    use super::lobby::{self, LOBBY_MODE_GLYPH as TRI};
    use super::super::{Dev, roster::MODE_GLYPH};
    use super::super::legend::MODE_GLYPH as L3;
    let pad = Dev::Pad(bevy::prelude::Entity::from_raw_u32(7).unwrap());
    for seated in [Dev::Keys, pad] {
        for last in [Style::Keys, Style::Ps, Style::Xbox] {
            // the host: Singles / Doubles
            let mut h = Menu { screen: Screen::Lobby, ..default() };
            sample(&mut h);
            (h.net.hosting, h.seats) = (true, [Some(seated), None, None, None]);
            // F81: the host's Mode is L3 on both
            assert_eq!(lobby::mode_glyph(&h, last), Some((last, L3)), "host lobby, {seated:?} seated, {last:?} last");
            h.screen = Screen::Chars;
            assert_eq!(lobby::mode_glyph(&h, last), Some((last, L3)), "host select, {seated:?} seated, {last:?} last");
            // a guest: Swap team
            let mut g = Menu { screen: Screen::Chars, ..default() };
            sample(&mut g);
            (g.net.hosting, g.net.me, g.net.go, g.seats[0]) = (false, "k51qzi5uqu5d".into(), Some(Go::Code), Some(seated));
            g.align();
            assert_eq!(lobby::mode_glyph(&g, last), Some((last, MODE_GLYPH)), "guest select, {seated:?} seated, {last:?} last");
            (g.screen, g.sel) = (Screen::Lobby, 0);
            assert_eq!(lobby::mode_glyph(&g, last), Some((last, TRI)), "guest lobby, {seated:?} seated, {last:?} last");
        }
    }
}
