//! The per-frame step system: pads, keys, mouse and touch into the menu.
use super::*;

#[allow(clippy::too_many_arguments)]
/// B247: the page is played by touch (a phone or tablet, `web/touch.js`; M91a1: the iPhone app, `touch_pad.rs`): its
/// 1P seat is the screen's.
pub(super) fn touch_page() -> bool {
    #[cfg(target_arch = "wasm32")]
    return crate::web::touched();
    #[cfg(not(target_arch = "wasm32"))]
    super::super::touch_pad::on()
}

pub(super) fn step(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    time: Res<Time>,
    mut menu: ResMut<Menu>,
    mut bind: ResMut<Bindings>,
    args: Res<Args>,
    art: Option<Res<Art>>,
    sound: Option<Res<Sound>>,
    mut repeat: Local<std::collections::HashMap<(Option<Entity>, usize), Repeat>>,
    #[cfg(not(target_arch = "wasm32"))] mut exit: MessageWriter<AppExit>,
    mut gfx: ResMut<Graphics>,
    (net, mut clipboard, mut pending): (Option<Res<crate::net::Net>>, ResMut<bevy::clipboard::Clipboard>, Option<ResMut<pointer::Pending>>),
    // Preview Voice: each umpire's voice bank once read, the call playing, and (B487) one waiting for the browser
    mut voice: Local<(std::collections::HashMap<(u8, Option<std::path::PathBuf>), Option<Arc<crate::audio::SoundBank>>>, Option<u64>, Option<(u8, u8, u8)>)>,
    // B336: a launch waiting for the browser to read its mods in
    mut launching: Local<bool>,
    // the picks' faces being baked for the match HUD, and since when (`previews::picks_drawn`)
    (mut loader, baker, mut baking): (Option<ResMut<previews::Loader>>, Option<Res<previews::Baker>>, Local<Option<f32>>),
) {
    let play = |key: u8| {
        if let (Some(s), Some(Art(_, Some(b), _))) = (&sound, art.as_deref()) {
            s.play_menu(b, key);
        }
    };
    let mut pads: Vec<_> = gamepads.iter().filter(|(_, g)| controls::readable(g)).map(|(e, _)| e).collect();
    pads.sort();
    // the controls screen waiting for a key or button
    if let Some(i) = menu.rebinding {
        // a tap or click cancels too (a phone has no key to bind)
        if keys.just_pressed(KeyCode::Escape) || pending.as_mut().is_some_and(|p| !std::mem::take(&mut p.0).is_empty()) {
            menu.rebinding = None;
            play(1);
            return;
        }
        // B291: the Keyboard & mouse column takes a key, the Controller column a pad button
        let key = keys.get_just_pressed().find(|k| Bindings::bindable_key(**k)).copied().filter(|_| menu.keys_tab);
        let button = gamepads.iter().filter(|(_, g)| controls::readable(g)).flat_map(|(_, g)| g.get_just_pressed().copied().collect::<Vec<_>>()).find(|b| Bindings::bindable_pad(*b)).filter(|_| !menu.keys_tab);
        if key.is_some() || button.is_some() {
            if let Some(k) = key {
                bind.rebind_key(i, k);
            }
            if let Some(b) = button {
                bind.rebind_pad(i, b);
            }
            if let Err(e) = bind.save(&args.iso) {
                warn!("controls.txt: {e}");
            }
            menu.rebinding = None;
            play(2);
        }
        return;
    }
    #[cfg(target_arch = "wasm32")]
    crate::web::touch_buzz(menu.settings.vibration);
    #[cfg(not(target_arch = "wasm32"))]
    super::super::touch_pad::BUZZ.store(menu.settings.vibration, std::sync::atomic::Ordering::Relaxed);
    // B1004: Fixed Stick, live as it's changed
    super::super::touch_pad::FIXED_STICK.store(menu.settings.touch_fixed_stick, std::sync::atomic::Ordering::Relaxed);
    let dt = time.delta_secs();
    // B221: the pointer's acts (`pointer.rs`), as its device's
    let mut acts = pending.as_mut().map(|p| std::mem::take(&mut p.0)).unwrap_or_default();
    if trace::on() && !acts.is_empty() {
        eprintln!("{:9.3} pointer acts {acts:?}", time.elapsed_secs());
    }
    // B1004: Edit Touch Layout over the court has every touch; the pause under it (hidden) takes nothing
    let editing = super::super::touch_pad::editing();
    // F123: the Hint Viewer over the page takes its own presses (`hints_page::drive`)
    let viewing = super::hints_page::is_open();
    if editing || viewing {
        acts.clear();
    }
    let pointed = pointer::device(&menu, &pads);
    let mut devices = vec![(Dev::Keys, None)];
    devices.extend(pads.iter().map(|&e| (Dev::Pad(e), Some(e))));
    // B968: a controller's Start this frame (a pad that also types a key for it: Start wins on the main menu)
    let pad_start = pads.iter().any(|&e| gamepads.get(e).is_ok_and(|(_, g)| g.just_pressed(GamepadButton::Start)));
    let on_main = menu.start_opens_settings();
    for (dev, id) in devices {
        let held: [bool; 4];
        let mut k = Press::default();
        match id {
            None => {
                let any = |a: Action, extra: KeyCode| bind.key_pressed(&keys, a) || keys.pressed(extra);
                held = [any(Action::Up, KeyCode::ArrowUp), any(Action::Down, KeyCode::ArrowDown), any(Action::Left, KeyCode::ArrowLeft), any(Action::Right, KeyCode::ArrowRight)];
                k.ok = bind.key_just_pressed(&keys, Action::Normal) || keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
                k.back = bind.key_just_pressed(&keys, Action::Cut) || keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace]);
                k.card = bind.key_just_pressed(&keys, Action::Lob);
                // M195: Del deletes a save on the Continue screen too
                k.card |= menu.saved.open && keys.just_pressed(KeyCode::Delete);
                k.prev = keys.any_just_pressed([KeyCode::KeyQ, KeyCode::PageUp]);
                k.next = keys.any_just_pressed([KeyCode::KeyE, KeyCode::PageDown]);
                k.page = keys.just_pressed(KeyCode::Tab);
                k.hand = bind.key_just_pressed(&keys, Action::Camera);
                k.name = keys.just_pressed(KeyCode::KeyN);
                k.kind_prev = keys.just_pressed(KeyCode::Digit1);
                k.kind_next = keys.just_pressed(KeyCode::Digit3);
                k.settings = keys.just_pressed(KeyCode::KeyO);
                // F71f: Shift+B steps the brain back
                let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
                k.brain = keys.just_pressed(KeyCode::KeyB) && !shift;
                k.brain_back = keys.just_pressed(KeyCode::KeyB) && shift;
                k.mode = keys.just_pressed(KeyCode::KeyM);
                // the Controllers screen: Enter starts, the bound Normal key (J) / Space selects
                if menu.screen == Screen::Assign {
                    k.name |= keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
                    k.ok = bind.key_just_pressed(&keys, Action::Normal) || keys.just_pressed(KeyCode::Space);
                }
                // B817 / B842: on the main menu the keyboard's N is Start (Settings); B966: Enter / J / Space choose the tile
                if menu.start_opens_settings() {
                    super::start_settings::main_menu_keys(&keys, &mut k);
                }
                // B463: on the select Q / E are the sections (Settings' tab keys), Z / X the costume; 1–4 its emotes
                if menu.screen == Screen::Chars {
                    (k.kind_prev, k.kind_next) = (k.prev, k.next);
                    k.prev = keys.just_pressed(KeyCode::KeyZ);
                    k.next = keys.just_pressed(KeyCode::KeyX);
                }
            }
            Some(e) => {
                let Ok((_, g)) = gamepads.get(e) else { continue };
                let s = g.left_stick();
                held = [g.pressed(GamepadButton::DPadUp) || s.y > 0.5, g.pressed(GamepadButton::DPadDown) || s.y < -0.5, g.pressed(GamepadButton::DPadLeft) || s.x < -0.5, g.pressed(GamepadButton::DPadRight) || s.x > 0.5];
                k.ok = g.just_pressed(GamepadButton::South) || g.just_pressed(GamepadButton::Start);
                k.back = g.just_pressed(GamepadButton::East);
                k.card = g.just_pressed(GamepadButton::North);
                k.prev = g.just_pressed(GamepadButton::LeftTrigger);
                k.next = g.just_pressed(GamepadButton::RightTrigger);
                k.page = g.just_pressed(GamepadButton::West);
                k.hand = g.just_pressed(GamepadButton::Select);
                k.name = g.just_pressed(GamepadButton::Start);
                k.brain = g.just_pressed(GamepadButton::LeftThumb);
                // the Controllers screen: Start starts, ✕ selects
                if menu.screen == Screen::Assign {
                    k.ok = g.just_pressed(GamepadButton::South);
                }
                k.kind_prev = g.just_pressed(GamepadButton::LeftTrigger2);
                k.kind_next = g.just_pressed(GamepadButton::RightTrigger2);
                k.settings = g.just_pressed(GamepadButton::RightThumb);
                k.mode = g.just_pressed(GamepadButton::LeftThumb);
            }
        }
        Menu::start_wins(on_main, id.is_some(), pad_start, &mut k);
        let mut dirs = [false; 4];
        for (i, h) in held.into_iter().enumerate() {
            dirs[i] = repeat.entry((id, i)).or_default().step(h, dt);
        }
        [k.up, k.down, k.left, k.right] = dirs;
        // F110: Back (Esc, a phone's back gesture) shuts Edit Touch Layout, its unsaved moves undone (`touch_pad::drive`)
        if editing && (k.back || id.is_none() && keys.just_pressed(KeyCode::BrowserBack)) {
            super::super::touch_pad::EDITING.store(false, std::sync::atomic::Ordering::Relaxed);
            play(1);
        }
        // B795: online, a controller drives only the window in front (`pad_heard`)
        if editing || viewing || !pad_heard(id.is_some(), menu.online(), WINDOW_FOCUSED.load(std::sync::atomic::Ordering::Relaxed)) {
            k = Press::default();
        }
        // B752: the on-screen pad is the screen's own: it takes what a tap took
        if k != Press::default() {
            menu.touch_pad_takes_taps(dev);
        }
        // B656: unless the on-screen pad holds a seat beside another human (or the controller screen has a seat open
        // to join): then it keeps it, and the controller joins as the next player
        // M127: where the takeover prompt may ask, it asks instead (and its Yes does the same)
        if k != Press::default() && touch_page() && (!hst_base::seats::touch_held() || menu.pad_replaces_touch()) && !menu.takeover_asking() && !menu.takeover_here() {
            menu.pad_takes_touch_seat(dev, &pads);
        }
        // a click or tap is the keyboard's while 1P's pad is out (`pointer::device`)
        if k != Press::default() || dev == pointed && !acts.is_empty() {
            menu.takes_lost_1p(dev, &pads);
            menu.takes_lost_p1(dev, &pads);
        }
        let mut fx = Vec::new();
        if dev == pointed {
            for (a, tap) in std::mem::take(&mut acts) {
                fx.extend(menu.point(dev, a, tap));
            }
        }
        if trace::on() && (k != Press::default() || !fx.is_empty()) {
            eprintln!("{:9.3} step {dev:?} {k:?} pointer fx {fx:?}", time.elapsed_secs());
        }
        if dev == Dev::Keys && std::mem::take(&mut *launching) {
            fx.push(Effect::Launch);
        }
        // B1004: Edit Touch Layout's Done: its layout saved with the rest
        if dev == Dev::Keys && super::super::touch_pad::SAVE_REQUESTED.swap(false, std::sync::atomic::Ordering::Relaxed) {
            menu.settings.touch_custom = super::super::touch_pad::custom_layout();
            fx.push(Effect::SaveSettings);
        }
        // M196: the result screen's choice, back from the match
        if dev == Dev::Keys {
            menu.after_result(&mut fx);
        }
        // M140: a newer version found: the Update? popup, or (Always) its install
        if dev == Dev::Keys {
            menu.update_offer();
        }
        if dev == Dev::Keys && let Some((u, program, key)) = voice.2.take().filter(|h| h.0 == menu.umpire) {
            fx.push(Effect::Hear(u, program, key));
        }
        // B526: Paste's clipboard read answered (the browser's is async)
        #[cfg(target_arch = "wasm32")]
        if dev == Dev::Keys && let Some((text, again)) = crate::web::clipboard_read() {
            fx.push(Effect::Online(online::Fx::Clip(text, again)));
        }
        // M203: the Find a lobby tile's count looked for now and again while Online is on
        if dev == Dev::Keys {
            menu.lobby_count_due(time.elapsed_secs(), &mut fx);
            // F88: the name chip's name, read once home is up
            menu.profile_due(&mut fx);
        }
        // F22: a Clubhouse tile's press, opened once its squash has played
        if dev == Dev::Keys && let Some((d, k)) = menu.club_due(dt) {
            fx.extend(menu.step(d, k));
        }
        if k == Press::default() && fx.is_empty() {
            continue;
        }
        if k != Press::default() {
            // F147: a real key on the touch screen's card picks as off touch: the face shows
            if dev == Dev::Keys {
                menu.keys_show_face();
            }
            fx.extend(menu.step(dev, k));
        }
        // F126: a save's controllers step just opened: its seats on today's guess
        continue_screen::resume_prefill(&mut menu, &pads);
        // B815: back home from a tile's page, on that tile from this frame on
        menu.club_return();
        for e in fx {
            match e {
                Effect::Sound(s) => play(s),
                Effect::SaveSettings => {
                    // applied live: the menu draws with them too
                    gfx.set_if_neq(menu.settings.graphics);
                    // M140: Updates' choice, put back too when ○ undoes it
                    crate::update::CHECK.store(menu.settings.update_check, std::sync::atomic::Ordering::Relaxed);
                    crate::update::ALWAYS.store(menu.settings.updates_always, std::sync::atomic::Ordering::Relaxed);
                    if let Some(s) = &sound {
                        s.set_volumes(menu.settings.volumes);
                    }
                    let path = Settings::path(&args.iso);
                    if let Err(e) = crate::store::write(&path, menu.settings.text()) {
                        warn!("{}: {e}", path.display());
                    }
                    #[cfg(target_arch = "wasm32")]
                    crate::web::renderer(RENDERERS[menu.settings.renderer as usize].0);
                    // B707: a Rendering switch the popup confirmed restarts into it
                    crate::render_mode::restart(menu.settings.software);
                }
                #[cfg(not(target_arch = "wasm32"))]
                Effect::Quit => {
                    exit.write(AppExit::Success);
                }
                Effect::AskResetControls => {
                    if *bind != Bindings::default() {
                        menu.reset_ask = Some(0);
                    }
                }
                Effect::SwapCrossCircle => {
                    let on = !bind.swapped();
                    bind.set_swapped(on);
                    if let Err(e) = bind.save(&args.iso) {
                        warn!("controls.txt: {e}");
                    }
                }
                Effect::ResetControls => {
                    *bind = Bindings::default();
                    if let Err(e) = bind.save(&args.iso) {
                        warn!("controls.txt: {e}");
                    }
                }
                Effect::Launch => {
                    // called off while it waited (Back on the Starting… button)
                    if menu.screen != Screen::Playing {
                        *baking = None;
                        continue_screen::cancelled(&mut menu);
                        continue;
                    }
                    // B904: a doubles Gauntlet run's second human gone: the select, their seat open to join
                    if menu.gauntlet_partner_gone(&pads, &mut Vec::new()) {
                        *baking = None;
                        play(2);
                        continue;
                    }
                    // M195: a saved match resumed: its own setup
                    // F8: a cup's match: its people on controllers, its names
                    menu.tour_seats(&pads);
                    let a = continue_screen::launch_flags(&menu, &pads).unwrap_or_else(|| menu.daily_flags(menu.challenge_flags(menu.gauntlet_flags(menu.tour_flags(menu.args(&pads))))));
                    // every one asked at once (no short-circuit), then tried again next frame
                    if !a.windows(3).filter(|w| w[0] == "--slot-mod").fold(true, |ok, w| crate::modfs::ready(std::path::Path::new(&w[2])) & ok) | !umpire_mods::launch_ready(&a) {
                        *launching = true;
                        continue;
                    }
                    // ponytail: a fixed cap on the wait (a first bake takes ~0.5 s; one that never lands can't hold the start;
                    // B649: a mod pick's longer, `picks_wait`)
                    let since = *baking.get_or_insert(time.elapsed_secs());
                    let drawn = match (loader.as_deref_mut(), baker.as_deref()) {
                        (Some(l), Some(b)) => previews::picks_drawn(&menu, l, b),
                        _ => true,
                    };
                    if !drawn && time.elapsed_secs() - since < previews::picks_wait(&menu) {
                        *launching = true;
                        continue;
                    }
                    *baking = None;
                    info!("starting the match: {}", a.join(" "));
                    // B905: the menu mode into the match debug report (asked before `started` clears a resume)
                    crate::debug_report::started_from(menu.report_mode(continue_screen::launch_flags(&menu, &pads).is_some()));
                    continue_screen::started(&mut menu);
                    crate::rules_choice::settle();
                    // F13: a Challenge match's loading hint, picked before the menu is kept
                    menu.challenge_hint(&args.iso);
                    // the match in this app; its quit comes back to this menu as it is now
                    // the offbeat rules don't carry over: back from this match (rematch too), they're all off
                    let (base, kept) = (args.clone(), Menu { offbeat: default(), ..menu.clone() });
                    // B914: a lobby kept open stays open through the match
                    let back = online::local_back(&menu, &mut commands, move |app| {
                        app.insert_resource(base).insert_resource(Kept(kept));
                        crate::menu_mode(app);
                    });
                    commands.insert_resource(crate::mode::Next(Some(crate::match_mode(&args.iso, &a, back))));
                }
                Effect::TourSave => tour::save(&menu),
                Effect::GauntletSave => gauntlet::save(&menu),
                Effect::ChallengeSave => challenge_screen::save(&menu),
                Effect::SaveFavorites => {
                    let path = tabs::path(&args.iso);
                    if let Err(e) = crate::store::write(&path, tabs::text(&menu.favs)) {
                        warn!("{}: {e}", path.display());
                    }
                }
                Effect::Hear(u, program, key) => {
                    let Some(s) = &sound else { continue };
                    // B487: a mod's calls still in the browser's storage: asked for, heard once they're in
                    // M153: an umpire mod's bank by its folder too (a reload re-numbers them)
                    let at = (u, menu.umpire_mod_of(u as usize).map(|x| x.dir.clone()));
                    if !voice.0.contains_key(&at) && !umpire_mods::voice_ready(&menu, u) {
                        voice.2 = Some((u, program, key));
                        continue;
                    }
                    let bank = voice.0.entry(at).or_insert_with(|| umpire_mods::preview_bank(&args.iso, &menu, u).map(Arc::new)).clone();
                    if let Some(bank) = bank {
                        if let Some(id) = voice.1.take() {
                            s.stop(id);
                        }
                        voice.1 = Some(s.play_centre(&bank, sound::Play { slot: 5, program, key, volume: 0x80, speed: 1.0 }));
                    }
                }
                Effect::Online(fx) => {
                    for s in online::apply(fx, &mut menu, &mut commands, net.as_deref(), &mut clipboard, &args.iso) {
                        play(s);
                    }
                }
            }
        }
        return;
    }
}
