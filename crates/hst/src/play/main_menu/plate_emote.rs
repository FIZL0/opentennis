//! B460: emotes in the online lobby and on the local Ready to play? screen (ours, layered on top). Each human there
//! flicks the right stick fully up / down / left / right (keys 1–4, the match's emote keys; the browser's and phone
//! apps' touch pad: L1 / R1 for left / right, as in a match, B271) and their card's 3D model (`previews.rs`) plays
//! that emote's motion (`play::emote::MOTIONS`) with its match voice line, then goes back to its pose. As in a match a
//! new one waits for the last to play out. The menus never read the right stick, so nothing clashes with moving about;
//! the touch pad's L1 / R1 there are the emote's, not the costume step's. Not while a picker (court, umpire), the
//! lobby's question covers the cards.
//!
//! Online a seat's emote goes to the other peers over the lobby channel (`net::Msg::Emote`, the host checking the seat
//! is the sender's) so every machine plays it on that seat's card. It is the menu's only: never the match's input,
//! nothing from the match's generators.
//!
//! B463: the character select too (`Screen::Chars`, `roster.rs`), on each seat's 3D preview: the keyboard's 1–4 all
//! four, a pad's right stick left / right the last two (its up / down stay B422's win / loss, `previews::buttons`,
//! the same two motions); the touch pad's L1 / R1 stay the costume there. Not for Random (no figure) or while that
//! seat names itself.
//!
//! `HST_EMOTE=0..3` (for `--shot`s): every card plays that emote as the screen opens.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use bevy::prelude::*;
use hst_data::iso::Iso;
use hst_sim::sound;

use super::previews::{Card, Hidden, Pending};
use super::{Dev, Menu, Screen, Who};
use crate::audio::{Sound, SoundBank};
use crate::character::{self, CharacterData, Motion};
use crate::inspect::{self, Preview, UvClock};
use crate::net::{Cmd, Net};
use crate::play::controls::Bindings;
use crate::play::emote::{self, KEYS, MOTIONS};

/// A flick waits this long (seconds) for its card's live model to load, then is dropped.
const WAIT: f32 = 3.0;

#[derive(Resource, Default)]
struct Plates {
    /// Each card's flick still to play (and when it came), and once playing its motion's set (`Motion::sets`) and
    /// the frame it ends on: the card's own motion clock ends it, not a timer beside it (which drifted off the
    /// motion, holding its last frame or cutting it short).
    queued: [Option<(u8, f32)>; 4],
    playing: [Option<(u32, f32)>; 4],
    /// Each pad's last flick (a new one starts an emote, as the match's `tick_input` does).
    held: HashMap<Entity, Option<u8>>,
    /// The voice banks heard (by bank path), and each card's last key per emote (the takes come round in turn, as
    /// the match's).
    banks: HashMap<String, Option<Arc<SoundBank>>>,
    keys: [[u8; 4]; 4],
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Plates>().add_systems(Update, (input.before(super::step), play.after(super::step).before(super::draw), character::racket_shown.after(play), character::seats.after(play)));
}

fn on(menu: &Menu) -> bool {
    matches!(menu.screen, Screen::Lobby | Screen::Confirm | Screen::Chars)
}

/// The screens whose emotes go to (and come from) the other peers.
fn shared(menu: &Menu) -> bool {
    menu.screen == Screen::Lobby || menu.screen == Screen::Chars && menu.online()
}

/// This machine's seats' flicks, and (online) the other peers'.
fn input(
    menu: Res<Menu>,
    mut plates: ResMut<Plates>,
    keys: Res<ButtonInput<KeyCode>>,
    bind: Res<Bindings>,
    mut pads: Query<(Entity, &mut Gamepad, Option<&Name>)>,
    net: Option<Res<Net>>,
    time: Res<Time>,
    mut shot: Local<bool>,
) {
    let heard = net.as_ref().map(|n| n.emotes()).unwrap_or_default();
    if !on(&menu) {
        plates.queued = [None; 4];
        return;
    }
    let now = time.elapsed_secs();
    let mut flicks = Vec::new();
    // a picker over the cards (the court's or umpire's: its L1 / R1 page), the lobby's question: no flicks
    let covered = menu.picking.is_some() || menu.lobby_asking();
    let select = menu.screen == Screen::Chars;
    // B797: online, a controller emotes only in the window in front, as it steps the menus (`pad_heard`)
    let pads_heard = super::pad_heard(true, menu.online(), super::WINDOW_FOCUSED.load(std::sync::atomic::Ordering::Relaxed));
    for (e, mut g, name) in pads.iter_mut().filter(|_| !covered) {
        let touch = name.is_some_and(|n| emote::is_touch(n));
        // B463: on the select only the stick's left / right (up / down are the preview's win / loss), no touch L1 / R1
        let d = if select { emote::flick(g.right_stick()).filter(|d| *d >= 2) } else { emote::bound(&g, &bind).or(emote::flick(g.right_stick())).or(emote::touch(&g, name)) };
        let was = plates.held.insert(e, d).flatten();
        if touch && !select {
            // the touch pad's L1 / R1 are the emotes here, not the costume step (`step` reads them after this)
            let b = g.digital_mut();
            b.clear_just_pressed(GamepadButton::LeftTrigger);
            b.clear_just_pressed(GamepadButton::RightTrigger);
        }
        if !select {
            // buttons bound to emotes are emotes here, not what `step` would do with them
            let b = g.digital_mut();
            for i in 9..13 /* controls.txt rows emote_up..emote_right */ {
                for x in bind.pads_of(i) {
                    b.clear_just_pressed(x);
                }
            }
        }
        if let Some(d) = d.filter(|d| pads_heard && Some(*d) != was) {
            flicks.push((Dev::Pad(e), d));
        }
    }
    // the keyboard's 1–4 are letters while a name is typed
    if !covered
        && !(0..4).any(|q| menu.naming(q))
        && let Some(d) = KEYS.iter().position(|a| bind.key_just_pressed(&keys, *a))
    {
        flicks.push((Dev::Keys, d as u8));
    }
    for (dev, d) in flicks {
        // B463: the select's Random has no figure to play it, a seat naming itself takes its presses
        let idle = |p: usize| !select || !menu.players[p].random && !menu.naming(p);
        // on the select a ready human picking for a computer emotes that computer's card (`Menu::driven`)
        let mine: Vec<usize> = if select { menu.driven(dev).into_iter().collect() } else { (0..4).filter(|&p| menu.seats[p] == Some(dev)).collect() };
        for p in mine.into_iter().filter(|&p| idle(p)) {
            if start(&mut plates, p, d, now) && shared(&menu)
                && let Some(net) = &net
            {
                net.send(Cmd::Emote(p as u8, d));
            }
        }
    }
    // `HST_EMOTE=0..3` (for `--shot`s): every card flicks that way once, as the screen opens
    if !std::mem::replace(&mut *shot, true)
        && let Some(d) = std::env::var("HST_EMOTE").ok().and_then(|v| v.parse::<u8>().ok()).filter(|d| *d < 4)
    {
        (0..4).for_each(|p| _ = start(&mut plates, p, d, now));
    }
    for (seat, d) in heard {
        let p = seat as usize;
        if shared(&menu) && p < 4 && d < 4 && menu.seats[p].is_none() {
            start(&mut plates, p, d, now);
        }
    }
}

/// Card `p` takes flick `d` unless its last emote is still playing (or waiting to): whether it did.
fn start(plates: &mut Plates, p: usize, d: u8, now: f32) -> bool {
    let busy = plates.queued[p].is_some_and(|(_, t)| now - t < WAIT) || plates.playing[p].is_some();
    if !busy {
        plates.queued[p] = Some((d, now));
    }
    !busy
}

/// The flicks onto the cards' live models (a card still on its picture loads its model first, `previews::Pending`),
/// with the voice; a played-out emote back to the pose.
#[allow(clippy::too_many_arguments)]
fn play(
    menu: Res<Menu>,
    mut plates: ResMut<Plates>,
    mut cams: Query<(&mut Preview, &Card)>,
    data: Query<&character::Rig>,
    mut rigs: Query<(&mut Motion, &mut Transform, &mut UvClock)>,
    mut pending: ResMut<Pending>,
    (args, sound, time): (Res<crate::Args>, Option<Res<Sound>>, Res<Time>),
    (mut commands, hidden): (Commands, Res<Hidden>),
) {
    let now = time.elapsed_secs();
    let mut live = [false; 4];
    for (mut p, Card(i)) in &mut cams {
        let i = *i;
        let Ok(rig) = data.get(p.rig) else { continue };
        live[i] = true;
        let d = rig.data.clone();
        if let Some((sets, end)) = plates.playing[i] {
            match rigs.get(p.rig) {
                // played out: back to the pose
                Ok((m, ..)) if m.sets == sets && m.drawn.sampled >= end => {
                    plates.playing[i] = None;
                    inspect::apply(&mut p, inspect::Act::Pose, &mut rigs, &d);
                }
                Ok((m, ..)) if m.sets == sets => {}
                // something else restarted the card's motion (the select's win / loss): it's over
                _ => plates.playing[i] = None,
            }
        }
        if hidden.0[i] {
            continue;
        }
        let Some((dir, _)) = plates.queued[i].take() else { continue };
        // B945: the select's win / loss still playing: the flick is dropped, as one during an emote
        if rigs.get(p.rig).is_ok_and(|(m, ..)| reacting(m, &d)) {
            continue;
        }
        let id = MOTIONS[dir as usize];
        if !inspect::react(&mut p, id, &mut rigs, &d) {
            continue;
        }
        // the take drawn plays to its end, a mod's own clip only until it stops moving (`emote_ticks`, as the match)
        let sets = rigs.get(p.rig).map_or(0, |(m, ..)| m.sets);
        plates.playing[i] = Some((sets, reaction_end(&d, id, sets)));
        // B474's mute covers these too
        if let Some(s) = sound.as_ref().filter(|_| crate::audio::EMOTE_VOICES.load(std::sync::atomic::Ordering::Relaxed)) {
            let who = menu.pick(i).0;
            let Plates { keys, banks, .. } = &mut *plates;
            let key = &mut keys[i][dir as usize];
            if let Some((bank, mut play)) = voice(id, who, &menu.mods, banks, key, Path::new(&args.iso))
                && let Some(k) = crate::character::Talk::key(&d, &bank, play.program, id, sets, play.key)
            {
                // a mod's take with a line of its own says that one, and its mouth moves with it
                play.key = k;
                // B594: one emote voice per card, its last one (a select's win / loss too) cut first
                let line = s.emote(i, |s| s.play_centre(&bank, play));
                if let Some(talk) = crate::character::Talk::of(&d, &bank, play.program, play.key, line, time.elapsed_secs_f64()) {
                    commands.entity(p.rig).insert(talk);
                }
            }
        }
    }
    for (i, &up) in live.iter().enumerate() {
        if !up {
            plates.playing[i] = None;
            match plates.queued[i] {
                Some((_, t)) if now - t >= WAIT || !on(&menu) => plates.queued[i] = None,
                // its picture gives way to the live model (`previews::sync` loads it for a press)
                Some(_) if pending.0[i].is_none() => pending.0[i] = Some(inspect::Act::Pose),
                _ => {}
            }
        }
    }
}

/// The frame a card's reaction `id` started by the `sets`-th motion set plays out on: the take drawn to its end, a
/// mod's own clip only until it stops moving (`emote_ticks`, as the match).
fn reaction_end(d: &CharacterData, id: usize, sets: u32) -> f32 {
    let length = d.drawn_take(id, sets).map_or(0.0, |c| c.length);
    d.emote_ticks(id, sets).map_or(length, |t| (t as f32).min(length))
}

/// B945: whether a card's model is still in a reaction (a plate emote, the select's win / loss) that hasn't played
/// out: a new one waits for it to end, as an emote does in a match.
pub(super) fn reacting(m: &Motion, d: &CharacterData) -> bool {
    m.id != character::POSE && inspect::MOTIONS.contains(&m.id) && m.drawn.sampled < reaction_end(d, m.id, m.sets)
}

/// The emote's match voice line (`play::emote::voice_keys`), from the character's singles voice bank (set a); a mod's
/// own `voice/` program of the same number (every one of its takes, B596), a costume pack its disc character's, a mod
/// with none silent. `key` is the card's last key for this emote: the takes come round in turn.
fn voice(id: usize, who: Who, mods: &[crate::mods::Mod], banks: &mut HashMap<String, Option<Arc<SoundBank>>>, key: &mut u8, iso: &Path) -> Option<(Arc<SoundBank>, sound::Play)> {
    let next = |(_, lo, hi): (u8, i32, i32)| if (*key as i32) < hi && *key as i32 >= lo { *key + 1 } else { lo as u8 };
    let (program, ..) = emote::voice_keys(id)?;
    let c = match who {
        Who::Disc(c) => c,
        Who::Mod(i) => {
            let m = mods.get(i).filter(|m| crate::modfs::ready(&m.dir))?;
            let own = banks.entry(format!("mod {} {}", m.dir.join(&m.voice).display(), crate::voices::chosen())).or_insert_with(|| crate::mods::voice(m).map(Arc::new)).clone();
            if let Some(own) = own.filter(|o| o.wav.contains_key(&(program as usize))) {
                *key = next(emote::own_voice_keys(id, |p| own.wav.get(&(p as usize)).map_or(0, Vec::len))?);
                return Some((own, sound::Play { slot: 0x16, program, key: *key, volume: 0x80, speed: 1.0 }));
            }
            m.disc_voice()?
        }
    };
    *key = next(emote::voice_keys(id)?);
    let bank = banks.entry(format!("disc {c} {}", crate::voices::chosen())).or_insert_with(|| Iso::open(iso).ok().and_then(|mut iso| crate::audio::voice_bank(&mut iso, c, 2, 0, false)).map(Arc::new)).clone()?;
    Some((bank, sound::Play { slot: 0x16, program, key: *key, volume: 0x80, speed: 1.0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keyboard's 3 on the lobby flicks left for the seat it holds; a second flick while that emote waits or plays
    /// is dropped, one after it has played out goes; another screen takes none.
    #[test]
    fn a_seats_flick_waits_for_its_last() {
        let mut app = App::new();
        app.init_resource::<Plates>().init_resource::<ButtonInput<KeyCode>>().init_resource::<Bindings>().init_resource::<Time>();
        app.insert_resource(Menu { screen: Screen::Lobby, seats: [None, Some(Dev::Keys), None, None], ..default() });
        app.add_systems(Update, input);
        let press = |app: &mut App, k: KeyCode| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(k);
            app.update();
            app.world().resource::<Plates>().queued
        };
        let q = press(&mut app, KeyCode::Digit3);
        assert_eq!(q.map(|q| q.map(|q| q.0)), [None, Some(2), None, None]);
        assert_eq!(press(&mut app, KeyCode::Digit1)[1].map(|q| q.0), Some(2), "the waiting one stays");
        // played (`play` took it), still playing, then out
        let mut plates = app.world_mut().resource_mut::<Plates>();
        (plates.queued[1], plates.playing[1]) = (None, Some((1, 30.0)));
        assert_eq!(press(&mut app, KeyCode::Digit1)[1], None, "while it plays");
        app.world_mut().resource_mut::<Plates>().playing[1] = None;
        assert_eq!(press(&mut app, KeyCode::Digit1)[1].map(|q| q.0), Some(0));
        app.world_mut().resource_mut::<Menu>().screen = Screen::Mods;
        assert_eq!(press(&mut app, KeyCode::Digit2), [None; 4], "not on the Mods page");
        app.world_mut().resource_mut::<Menu>().screen = Screen::Lobby;
        app.world_mut().resource_mut::<Menu>().picking = Some(0);
        assert_eq!(press(&mut app, KeyCode::Digit2), [None; 4], "not under the court picker");
    }

    /// B463: on the select the keyboard's 1–4 play on its seat's preview (not Random's, not while it names itself), a
    /// pad's right stick only left / right (up / down are the preview's win / loss); the touch pad's L1 stays the
    /// costume's.
    #[test]
    fn the_selects_emote_keys() {
        let mut app = App::new();
        app.init_resource::<Plates>().init_resource::<ButtonInput<KeyCode>>().init_resource::<Bindings>().init_resource::<Time>();
        let pad = app.world_mut().spawn((Gamepad::default(), Name::new("Xbox Controller"))).id();
        let touch = app.world_mut().spawn((Gamepad::default(), Name::new("Touch controls (STANDARD GAMEPAD)"))).id();
        app.insert_resource(Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(Dev::Pad(pad)), Some(Dev::Pad(touch)), None], ..default() });
        app.add_systems(Update, input);
        let queued = |app: &mut App| std::mem::take(&mut app.world_mut().resource_mut::<Plates>().queued).map(|q| q.map(|q| q.0));
        let keys = |app: &mut App, k: KeyCode| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(k);
            app.update();
            queued(app)
        };
        for (k, d) in [(KeyCode::Digit1, 0), (KeyCode::Digit2, 1), (KeyCode::Digit3, 2), (KeyCode::Digit4, 3)] {
            assert_eq!(keys(&mut app, k), [Some(d), None, None, None], "{k:?}");
        }
        app.world_mut().resource_mut::<Menu>().players[0].random = true;
        assert_eq!(keys(&mut app, KeyCode::Digit1), [None; 4], "Random has no figure");
        app.world_mut().resource_mut::<Menu>().players[0].random = false;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        let stick = |app: &mut App, e: Entity, x: f32, y: f32| {
            let mut g = app.world_mut().get_mut::<Gamepad>(e).unwrap();
            let a = g.analog_mut();
            a.set(GamepadAxis::RightStickX, x);
            a.set(GamepadAxis::RightStickY, y);
            app.update();
            queued(app)
        };
        assert_eq!(stick(&mut app, pad, 0.0, 1.0), [None; 4], "up is the preview's win");
        assert_eq!(stick(&mut app, pad, 0.0, 0.0), [None; 4]);
        assert_eq!(stick(&mut app, pad, -1.0, 0.0), [None, Some(2), None, None]);
        assert_eq!(stick(&mut app, pad, 0.0, 0.0), [None; 4]);
        assert_eq!(stick(&mut app, pad, 1.0, 0.0), [None, Some(3), None, None]);
        app.world_mut().get_mut::<Gamepad>(touch).unwrap().digital_mut().press(GamepadButton::LeftTrigger);
        app.update();
        assert_eq!(queued(&mut app), [None; 4], "the touch pad's L1 is the costume");
        assert!(app.world().get::<Gamepad>(touch).unwrap().just_pressed(GamepadButton::LeftTrigger));
    }

    /// A ready human picking for a computer player emotes that computer's card, not its own.
    #[test]
    fn a_driven_computers_card_emotes() {
        let mut app = App::new();
        app.init_resource::<Plates>().init_resource::<ButtonInput<KeyCode>>().init_resource::<Bindings>().init_resource::<Time>();
        // B828a: a computer player added (it isn't an open slot's)
        let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
        m.players[0].ready = true;
        app.insert_resource(m);
        app.add_systems(Update, input);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit3);
        app.update();
        assert_eq!(app.world().resource::<Plates>().queued.map(|q| q.map(|q| q.0)), [None, Some(2), None, None]);
    }

    /// B271's touch pad: its L1 is the left flick here, and the menu's costume step no longer sees the press; a real
    /// pad's L1 stays the menu's.
    #[test]
    fn the_touch_pads_l1_emotes() {
        for (name, touch) in [("Touch controls (STANDARD GAMEPAD)", true), ("Xbox Controller", false)] {
            let mut app = App::new();
            app.init_resource::<Plates>().init_resource::<ButtonInput<KeyCode>>().init_resource::<Bindings>().init_resource::<Time>();
            let pad = app.world_mut().spawn((Gamepad::default(), Name::new(name))).id();
            app.insert_resource(Menu { screen: Screen::Confirm, seats: [Some(Dev::Pad(pad)), None, None, None], ..default() });
            app.add_systems(Update, input);
            app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(GamepadButton::LeftTrigger);
            app.update();
            let g = app.world().get::<Gamepad>(pad).unwrap();
            assert_eq!(app.world().resource::<Plates>().queued[0].map(|q| q.0), touch.then_some(2), "{name}");
            assert_eq!(g.just_pressed(GamepadButton::LeftTrigger), !touch, "{name}");
        }
    }

    /// The emotes' voice lines: the match's programs (gu_set 9, di_set 10, gu 7, di 8), every take in turn (B500).
    #[test]
    fn emote_voices_take_turns() {
        let iso = Path::new(hst_data::fixture::ISO_PATH);
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut banks = HashMap::new();
        for (id, program, keys) in [(0x2e, 9, &[1, 0, 1][..]), (0x2f, 10, &[1, 0, 1]), (0x2c, 7, &[1, 2, 0, 1]), (0x2d, 8, &[1, 2, 3, 4, 0, 1])] {
            let mut key = 0;
            let got: Vec<_> = keys.iter().map(|_| voice(id, Who::Disc(2), &[], &mut banks, &mut key, iso).map(|(_, p)| (p.program, p.key)).unwrap()).collect();
            assert_eq!(got, keys.iter().map(|&k| (program, k)).collect::<Vec<_>>(), "motion {id:#x}");
        }
    }

    /// B596: a mod's emote voices go through all of its own takes (T-Bone's 9, 7 and 8, past the disc's keys or short
    /// of them). Needs the ISO and the mods repo's packaged mods in `mods/hst-mods`; the take counts come from the
    /// mod's voice folder (`<program>_<take>.wav`), so a repackage with more or fewer takes doesn't break it.
    #[test]
    fn a_mods_emote_voices_take_turns() {
        let iso = Path::new(hst_data::fixture::ISO_PATH);
        let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../mods/hst-mods/fore_pc17_tbone"));
        if !hst_data::fixture::has_iso() {
            return;
        }
        if !dir.is_dir() {
            return eprintln!("no mods/hst-mods, skipped");
        }
        let mods = [crate::mods::read(dir).unwrap()];
        let mut banks = HashMap::new();
        let files: Vec<String> = std::fs::read_dir(dir.join("voice")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        for (id, program) in [(0x2e, 9u8), (0x2c, 7), (0x2d, 8)] {
            let n = files.iter().filter(|f| f.strip_suffix(".wav").and_then(|f| f.split_once('_')).is_some_and(|(p, k)| p == program.to_string() && k.parse::<u8>().is_ok())).count() as u8;
            assert!(n >= 2, "motion {id:#x}: T-Bone has {n} takes of program {program}, the test wants at least two");
            // from take 1 round to 0 and on to 1 again
            let keys: Vec<u8> = (1..=n + 1).map(|i| i % n).collect();
            let mut key = 0;
            let got: Vec<_> = keys.iter().map(|_| voice(id, Who::Mod(0), &mods, &mut banks, &mut key, iso).map(|(_, p)| (p.program, p.key)).unwrap()).collect();
            assert_eq!(got, keys.iter().map(|&k| (program, k)).collect::<Vec<_>>(), "motion {id:#x}");
        }
    }

    /// B945: a card mid-reaction takes no other one until it has played out, whichever started it: a plate emote
    /// (the right stick's left / right on the select) drops the select's stick up / down win or loss meanwhile, and a
    /// win or loss playing drops a plate emote, and on the lobby an emote drops another; once played out the next one
    /// goes.
    #[test]
    fn a_card_mid_reaction_takes_no_other() {
        use super::super::previews::{Voices, buttons};
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut m, mut t, mut i, mut b) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>::default());
        let Ok(data) = crate::character::load_disc_with(&mut iso, 2, 0, &mut m, &mut t, &mut i, &mut b, Some(&inspect::MOTIONS)) else { return };
        let data = Arc::new(data);
        let mut app = App::new();
        app.init_resource::<Plates>().init_resource::<Pending>().init_resource::<Hidden>().init_resource::<Voices>().init_resource::<Time>();
        app.insert_resource(crate::Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: false, singles: true, chars: vec![], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() });
        app.add_systems(Update, (play, buttons).chain());
        let rig = app.world_mut().spawn((character::Rig { data: data.clone(), joints: vec![] }, Motion::default(), Transform::default(), UvClock(hst_sim::motion::Clock::start(1.0, false, None)))).id();
        app.world_mut().spawn((Preview { rect: Rect::default(), crop: Rect::default(), n: 2, rig, centre: false }, Card(0)));
        let motion = |app: &App| app.world().get::<Motion>(rig).unwrap().id;
        let out = |app: &mut App| {
            let mut m = app.world_mut().get_mut::<Motion>(rig).unwrap();
            m.drawn.sampled = 1000.0;
        };
        // a plate emote (gu) starts, then the stick's up (the win) comes while it plays
        app.world_mut().resource_mut::<Plates>().queued[0] = Some((2, 0.0));
        app.update();
        assert_eq!(motion(&app), MOTIONS[2]);
        app.world_mut().resource_mut::<Pending>().0[0] = Some(inspect::Act::Win);
        app.update();
        assert_eq!(motion(&app), MOTIONS[2], "the win waits for the emote to end");
        // played out (the next update returns it to the pose), the win goes
        out(&mut app);
        app.update();
        app.world_mut().resource_mut::<Pending>().0[0] = Some(inspect::Act::Win);
        app.update();
        assert_eq!(motion(&app), 0x2e);
        // a plate emote while the win plays is dropped
        app.world_mut().resource_mut::<Plates>().queued[0] = Some((3, 0.0));
        app.update();
        assert_eq!(motion(&app), 0x2e, "the emote waits for the win to end");
        assert_eq!(app.world().resource::<Plates>().queued[0], None);
        out(&mut app);
        app.world_mut().resource_mut::<Plates>().queued[0] = Some((3, 0.0));
        app.update();
        assert_eq!(motion(&app), MOTIONS[3]);
        // the lobby: a second emote during one is dropped, even with the card's record of it gone (its model is
        // what counts), and goes once it has played out
        app.world_mut().resource_mut::<Menu>().screen = Screen::Lobby;
        (app.world_mut().resource_mut::<Plates>().playing[0], app.world_mut().resource_mut::<Plates>().queued[0]) = (None, Some((0, 0.0)));
        app.update();
        assert_eq!(motion(&app), MOTIONS[3], "the second emote waits for the first to end");
        out(&mut app);
        app.update();
        app.world_mut().resource_mut::<Plates>().queued[0] = Some((0, 0.0));
        app.update();
        assert_eq!(motion(&app), MOTIONS[0]);
    }
}
