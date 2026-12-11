//! The game's sound: SPU2 voices (`snd::Voice`) mixed into one 48 kHz stereo stream, playing bank sequences the
//! way the sound driver does — one sequence step a frame (800 samples), each key-on resolved to its tone, pitch and
//! L/R volume. `--sound <archive> <bank.hd> <program> <key>` auditions one sound. The music is a MIDI file on its
//! own bank, stepped a frame at a time by `snd::Sequencer`, each note-on resolved through the bank's programs.

use crate::Args;
use bevy::audio::{AddAudioSource, ChannelCount, Decodable, SampleRate, Source};
use bevy::prelude::*;
use hst_data::{exe, iso::Iso, snd::{self, Bank, KeyOn, Level, Voice}, xb::Archive};
use hst_sim::sound;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The listener sits behind the +z baseline instead of the original's fixed −z one (B230): positional sounds turn
/// round with the match camera this machine shows, so left and right stay on screen's left and right.
static TURNED: AtomicBool = AtomicBool::new(false);

pub fn set_turned(on: bool) {
    TURNED.store(on, Ordering::Relaxed);
}

/// M108: the app is in the background (`android.rs`): the mixer stands still where it is and the output is silence.
static MUTED: AtomicBool = AtomicBool::new(false);

pub fn set_muted(on: bool) {
    MUTED.store(on, Ordering::Relaxed);
}

/// B474: Settings → Sound → Emote Voices: off leaves the emotes' voice lines unheard on this machine (the motion still
/// plays, and the line's key memory still turns, so peers stay alike).
pub static EMOTE_VOICES: AtomicBool = AtomicBool::new(true);

/// A bearing (whole degrees) as heard from the listener's end.
fn heard(angle: i32) -> i32 {
    if TURNED.load(Ordering::Relaxed) { (angle + 180) % 360 } else { angle }
}

/// Output samples per 60 Hz frame.
const FRAME: usize = 48_000 / 60;
/// B1052: the envelope's second word an instant replay's cut sets on each sounding voice before its key-off: a linear
/// release at rate 8 (about 11 ms from full), as the original's replay start sends.
const CUT_RELEASE: u16 = 0x0008;

/// A sound bank: `.hd` header and `.bd` samples, or a mod's voice takes (`wav`, by program: mono samples and their
/// rate; empty on disc banks).
pub struct SoundBank {
    pub hd: Vec<u8>,
    pub bd: Vec<u8>,
    pub wav: std::collections::HashMap<usize, Vec<(Arc<[i16]>, u32)>>,
    /// M8f3: an umpire mod's calls over its donor's disc bank, by exact (program, key): heard by `play_centre` in
    /// place of the disc take (a key without one plays the donor's), never by `centre_frames` (the match times
    /// each word by the donor's length).
    pub takes: std::collections::HashMap<(usize, usize), (Arc<[i16]>, u32)>,
    /// M8f6: a court mod's BGM, a looping wav stream played in the BGM's place (`Sound::music`); `None` on disc banks.
    pub stream: Option<Arc<Track>>,
    /// added3: this bank's takes in the other voice languages (`voices::dub`): the chosen one's is heard in its place
    /// by every play; the match's timing (`centre_frames`, `take_ticks`) still plays this one.
    pub language: crate::voices::Dub,
}

/// M8f6: a looping PCM16 stream (a court mod's BGM or ambience layer): interleaved samples, `channels` a frame, its
/// rate, the loop's start and end frame, and the gain that brings its loudness to the disc court BGMs'.
pub struct Track {
    pub pcm: Arc<[i16]>,
    pub channels: usize,
    pub rate: u32,
    pub at: [usize; 2],
    pub gain: f32,
}

impl Track {
    /// The disc court BGMs' loudness at the match's level 55: the RMS of their mix, as a fraction of full scale
    /// (`court_bgm_loudness` measures it over their first 20 s: 0.051 to 0.080 over the eleven, this their median).
    pub const BGM_RMS: f32 = 0.069;

    /// M111: a stock court's continuous ambience: court 2's four surf loops at their spawn volumes, from the four
    /// bearings the game sweeps them over (`court_ambience_loudness`: 0.017 to 0.022 by bearing). A court mod's
    /// ambience layers together sit at this, about 10 dB under the BGM.
    pub const AMBIENCE_RMS: f32 = 0.02;

    /// A RIFF PCM16 wav or an Ogg Vorbis file looping over frames `at` (`[0, 0]`, or an end past the file: to its
    /// end), its gain set so its RMS over the loop is `rms` of full scale.
    pub fn read(d: &[u8], at: [u64; 2], rms: f32) -> Option<Track> {
        let (pcm, channels, rate) = pcm_frames(d).or_else(|| vorbis_frames(d))?;
        let len = pcm.len() / channels;
        let end = if at[1] == 0 || at[1] as usize > len { len } else { at[1] as usize };
        let start = if at[0] as usize >= end { 0 } else { at[0] as usize };
        if end == 0 {
            return None;
        }
        // every 7th sample is plenty for a level
        let body = &pcm[start * channels..end * channels];
        let (sum, n) = body.iter().step_by(7).fold((0.0f64, 0usize), |(s, n), &x| (s + (x as f64 / 32768.0).powi(2), n + 1));
        let own = (sum / n.max(1) as f64).sqrt() as f32;
        let gain = if own > 1e-4 { (rms / own).min(4.0) } else { 1.0 };
        Some(Track { pcm: pcm.into(), channels, rate, at: [start, end], gain })
    }
}

impl SoundBank {
    /// `hd` names the header inside the disc archive `xb`; the samples sit beside it as `.bd`.
    pub fn load(iso: &mut Iso, xb: &str, hd: &str) -> Option<Self> {
        crate::mid_match_load::note("sound bank", || xb.to_string());
        let data = iso.read(xb).ok()?;
        let arc = Archive::parse(&data).ok()?;
        let read = |name: &str| arc.read(arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(name))?).ok();
        Some(Self { hd: read(hd)?, bd: read(&hd.replace(".hd", ".bd"))?, wav: Default::default(), takes: Default::default(), stream: None, language: Default::default() })
    }

    /// A BGM: bank `data/sound/BGM/<dir>/<name>.hd` and the MIDI file beside it in `SND/BGM/<NAME>.XB`.
    pub fn music(iso: &mut Iso, dir: &str, name: &str) -> Option<(Self, Vec<u8>)> {
        let xb = format!("SND/BGM/{}.XB", name.to_uppercase());
        Some((Self::load(iso, &xb, &format!("data/sound/BGM/{dir}/{name}.hd"))?, midi(iso, &xb)?))
    }

    /// A mod's voice (standard §5): `dir/<program>_<key>.wav`, keys in order; `None` if there is none.
    pub fn wavs(dir: &std::path::Path) -> Option<Self> {
        crate::mid_match_load::note("sound bank", || dir.display().to_string());
        let mut wav: std::collections::HashMap<usize, Vec<(usize, (Arc<[i16]>, u32))>> = Default::default();
        for e in crate::modfs::read_dir(dir) {
            let name = e.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            let Some((p, k)) = name.strip_suffix(".wav").and_then(|s| s.split_once('_')) else { continue };
            let (Ok(p), Ok(k)) = (p.parse(), k.parse()) else { continue };
            match crate::modfs::read(&e).ok().and_then(|d| pcm(&d)) {
                Some((pcm, rate)) => wav.entry(p).or_default().push((k, (pcm.into(), rate))),
                None => warn!("{}: not a PCM16 wav, skipped", e.display()),
            }
        }
        let wav: std::collections::HashMap<_, _> = wav.into_iter().map(|(p, mut ks)| { ks.sort_by_key(|k| k.0); (p, ks.into_iter().map(|k| k.1).collect()) }).collect();
        (!wav.is_empty()).then(|| Self { hd: Vec::new(), bd: Vec::new(), wav, takes: Default::default(), stream: None, language: Default::default() })
    }

    /// M8f3: `self` (a disc umpire's bank) with an umpire mod's calls `dir/<program>_<key>.wav` as its [`takes`],
    /// each on its own key (a key the mod lacks stays the disc's); how many it found.
    ///
    /// [`takes`]: SoundBank::takes
    pub fn with_takes(mut self, dir: &std::path::Path) -> (Self, usize) {
        for e in crate::modfs::read_dir(dir) {
            let name = e.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            let Some((p, k)) = name.strip_suffix(".wav").and_then(|s| s.split_once('_')) else { continue };
            let (Ok(p), Ok(k)) = (p.parse(), k.parse()) else { continue };
            // B487: a read that fails (in the browser: still in its storage) says so, not "not a wav"
            match crate::modfs::read(&e).map(|d| pcm(&d)) {
                Ok(Some((pcm, rate))) => _ = self.takes.insert((p, k), (pcm.into(), rate)),
                Ok(None) => warn!("{}: not a PCM16 wav, skipped", e.display()),
                Err(err) => warn!("{}: {err}, skipped", e.display()),
            }
        }
        let n = self.takes.len();
        (self, n)
    }
}

/// A RIFF PCM16 wav as mono samples (channels averaged) and its sample rate.
pub fn pcm(d: &[u8]) -> Option<(Vec<i16>, u32)> {
    let (data, ch, rate) = pcm_frames(d)?;
    Some((data.chunks_exact(ch).map(|f| (f.iter().map(|&s| s as i32).sum::<i32>() / ch as i32) as i16).collect(), rate))
}

/// A RIFF PCM16 wav's interleaved samples, channels and sample rate.
// ponytail: PCM16 only (what the mod tools write)
fn pcm_frames(d: &[u8]) -> Option<(Vec<i16>, usize, u32)> {
    if d.get(0..4)? != b"RIFF" || d.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut fmt, mut data) = (12, None, None);
    while let Some(h) = d.get(at..at + 8) {
        let len = u32::from_le_bytes(h[4..8].try_into().unwrap()) as usize;
        let body = d.get(at + 8..(at + 8 + len).min(d.len()))?;
        match &h[0..4] {
            b"fmt " => fmt = Some((u16::from_le_bytes(body.get(0..2)?.try_into().ok()?), u16::from_le_bytes(body.get(2..4)?.try_into().ok()?), u32::from_le_bytes(body.get(4..8)?.try_into().ok()?), u16::from_le_bytes(body.get(14..16)?.try_into().ok()?))),
            b"data" => data = Some(body),
            _ => {}
        }
        at += 8 + len + (len & 1);
    }
    let ((1, ch @ 1.., rate @ 1.., 16), Some(data)) = (fmt?, data) else { return None };
    let ch = ch as usize;
    let whole = data.len() / (2 * ch) * 2 * ch;
    Some((data[..whole].as_chunks::<2>().0.iter().map(|s| i16::from_le_bytes([s[0], s[1]])).collect(), ch, rate))
}

/// B1054: an Ogg Vorbis file decoded whole to interleaved PCM16, its channel count and rate; `None` if it isn't one
/// or breaks before any sound.
fn vorbis_frames(d: &[u8]) -> Option<(Vec<i16>, usize, u32)> {
    if d.get(0..4)? != b"OggS" {
        return None;
    }
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(d)).ok()?;
    let (ch, rate) = (r.ident_hdr.audio_channels as usize, r.ident_hdr.audio_sample_rate);
    if ch == 0 || rate == 0 {
        return None;
    }
    let mut pcm = Vec::new();
    // a damaged tail keeps what decoded before it
    while let Ok(Some(p)) = r.read_dec_packet_itl() {
        pcm.extend_from_slice(&p);
    }
    // the last packet is padded out: the last page's granule position is the true length, so a loop over the
    // whole file meets itself with no gap
    let frames = r.get_last_absgp().map_or(usize::MAX, |g| g as usize);
    pcm.truncate((pcm.len() / ch).min(frames) * ch);
    (!pcm.is_empty()).then_some((pcm, ch, rate))
}

/// The tone every disc voice take keys on (all 14 characters' banks): set volume 127, tone volume 127, centred,
/// attack 0x80ff, release 0x9fe0. A mod's take plays through it at velocity 127.
const VOICE_TONE: snd::Tone = snd::Tone { raw: [0, 0, 0, 0, 0, 0, 0xff, 0x80, 0xe0, 0x9f, 1, 127, 64, 0, 0, 0] };

/// The SPU pitch register that plays `rate` Hz samples at play-speed word `scale` (0x1000 = as recorded), scaled
/// like a disc tone's (`snd::pitch`).
fn wav_pitch(rate: u32, scale: u32) -> u16 {
    let base = (rate as u64 * 4096 + 24_000) / 48_000;
    (((scale & 0xffff) as u64 * base) >> 12) as u16
}

/// The MIDI file in archive `xb`.
fn midi(iso: &mut Iso, xb: &str) -> Option<Vec<u8>> {
    let data = iso.read(xb).ok()?;
    let arc = Archive::parse(&data).ok()?;
    arc.read(arc.entries.iter().find(|e| e.name.ends_with(".mid"))?).ok()
}

/// The BGM playing: its bank, track, and per MIDI channel the program, volume (CC7), pan (CC10) and expression (CC11).
struct Music {
    bank: Arc<SoundBank>,
    /// `None`: the bank's `stream` plays instead, as the loop with the music's `id` (M8f6).
    seq: Option<snd::Sequencer>,
    channels: [[u8; 4]; 16],
    /// The sequence volume (the game's BGM volume, 55 at full).
    volume: u32,
    /// Channel `c`'s voices carry play id `id + c`.
    id: u64,
}

struct Playing {
    id: u64,
    bank: Arc<SoundBank>,
    events: Vec<KeyOn>,
    next: usize,
    frame: u32,
    level: Level,
    /// Play-speed scale word (0x1000 = as recorded).
    scale: u32,
}

struct Mix {
    pitch: Vec<u16>,
    pan: Vec<u16>,
    gain: Vec<u16>,
    stereo: [Vec<i32>; 2],
    bank_volumes: Vec<u32>,
    // ponytail: every key-on gets its own voice; the driver's 48-voice allocation by priority is not ported
    /// Each voice with its bank, play id, note, pitch word (a wav take's: its rate) and level (for `Sound::update`).
    voices: Vec<(Voice, Arc<SoundBank>, u64, u8, u32, Level)>,
    playing: Vec<Playing>,
    music: Option<Music>,
    ids: u64,
    tags: Tags,
    /// B77: the plays the match re-levels every frame (`update`, `turn`: the flight whistle and rush, the flyover).
    followed: Vec<u64>,
    vol: Vol,
    /// B203: the menu cues sounding, cut when the next of their lane starts; B307: [cursor move, every other cue].
    menu: [u64; 2],
    /// M8f6: the looping streams sounding (a court mod's BGM and ambience).
    loops: Vec<Looping>,
    /// B594: each character's emote voice sounding (`Sound::emote`; a card in the menus, a player in a match).
    emotes: [u64; 4],
}

/// A [`Track`] sounding: its play id, group, level (× the track's gain) and where it is (in its frames).
struct Looping {
    id: u64,
    track: Arc<Track>,
    group: Group,
    level: f32,
    at: f64,
}

impl Looping {
    /// The next 48 kHz output frame (L, R), linearly between the track's frames, round its loop.
    fn tick(&mut self) -> [i32; 2] {
        let t = &*self.track;
        let i = self.at as usize;
        let next = if i + 1 >= t.at[1] { t.at[0] } else { i + 1 };
        let f = (self.at - i as f64) as f32;
        let s = |k: usize, c: usize| t.pcm[k * t.channels + c.min(t.channels - 1)] as f32;
        let k = t.gain * self.level;
        let out = [0, 1].map(|c| ((s(i, c) + (s(next, c) - s(i, c)) * f) * k) as i32);
        self.at += t.rate as f64 / 48_000.0;
        if self.at >= t.at[1] as f64 {
            self.at -= (t.at[1] - t.at[0]) as f64;
        }
        out
    }
}

/// B442 (user 2026-10-15): the menu's select cue at about 80% of full (0x80): it stood out over the cursor tick.
pub const MENU_SELECT_VOLUME: i32 = 0x68;

/// B235: the volume settings' groups. Presentation only: applied to the output, never to a play's level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// The BGM and the jingles.
    Music,
    /// Court sounds, the crowd, weather, menu and system sounds.
    Sfx,
    /// The players' and the umpire's voices.
    Voices,
    /// M111: the court's ambience: its creature and emitter sounds (court bank program 7: birds, surf, chimes) and a
    /// court mod's ambience loops.
    Ambience,
}

impl Group {
    /// The group of a play on bank slot `slot`: 1..=4 the players' voices, 5 the umpire's, 0x16 the select's voice
    /// previews, 8 the jingles; the rest (court 0, gallery 6, system 9) sound effects.
    /// ponytail: character 9's lob shout is on the system bank (slot 9 key 7, `hst_sim::sound`) and counts as an SFX
    pub fn of(slot: u8) -> Self {
        match slot {
            1..=5 | 0x16 => Group::Voices,
            8 => Group::Music,
            _ => Group::Sfx,
        }
    }

    /// M111: the group of play `p`: `of` its slot, but the court bank's program 7 (its ambience) [`Group::Ambience`].
    pub fn of_play(p: &sound::Play) -> Self {
        if p.slot == 0 && p.program == 7 { Group::Ambience } else { Group::of(p.slot) }
    }
}

/// B235: the volume sliders in tenths (0..=10): master, music, sound effects, voices, ambience (M111). Saved in
/// settings.txt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Volumes(pub [u8; 5]);

impl Default for Volumes {
    fn default() -> Self {
        // music and ambience start at half (user 2026-10-17)
        Volumes([10, 5, 10, 10, 5])
    }
}

impl Volumes {
    pub const NAMES: [&str; 5] = ["master_volume", "music_volume", "sfx_volume", "voice_volume", "ambience_volume"];

    /// The volume lines of a settings.txt (others ignored; missing ones at their default).
    pub fn parse(text: &str) -> Self {
        let mut v = Volumes::default();
        for (k, x) in text.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
            if let (Some(i), Ok(x)) = (Self::NAMES.iter().position(|n| *n == k.trim()), x.trim().parse::<u8>()) {
                v.0[i] = x.min(10);
            }
        }
        v
    }

    pub fn text(&self) -> String {
        Self::NAMES.iter().zip(self.0).map(|(n, x)| format!("{n} = {x}\n")).collect()
    }

    /// Each group's gain (music, SFX, voices, ambience), the master's included.
    fn gains(&self) -> [f32; 4] {
        let [m, g @ ..] = self.0.map(|x| x as f32 / 10.0);
        g.map(|g| m * g)
    }
}

/// Each play's group and the groups' gains.
struct Vol {
    groups: std::collections::HashMap<u64, Group>,
    gain: [f32; 4],
}

impl Default for Vol {
    fn default() -> Self {
        Vol { groups: Default::default(), gain: [1.0; 4] }
    }
}

/// The match's sounds (B111): every play started while a match runs and isn't paused (SFX, voices, crowd, weather;
/// not the BGM, which the mode switch stops, nor the pause screen's own sounds). `held` freezes them in place.
#[derive(Default)]
struct Tags {
    on: bool,
    held: bool,
    ids: std::collections::HashSet<u64>,
    /// B846: each play `hold_followed` stilled, with its voices' pitches (in order) and its key-ons' play speed
    /// from before, given back when the pause closes.
    stilled: Vec<(u64, Vec<u16>, Option<u32>)>,
}

impl Mix {
    /// B846: the pause closed: every play `hold_followed` stilled and nothing has re-pitched since gets its pitch
    /// and play speed back (a play only re-panned, like the flyover's engine, would otherwise stay silent).
    fn unstill(&mut self) {
        for (id, pitches, scale) in std::mem::take(&mut self.tags.stilled) {
            self.voices.iter_mut().filter(|v| v.2 == id).zip(pitches).for_each(|(v, p)| v.0.pitch = p);
            if let Some(scale) = scale {
                self.playing.iter_mut().filter(|q| q.id == id).for_each(|q| q.scale = scale);
            }
        }
    }

    fn follow(&mut self, id: u64) {
        if !self.followed.contains(&id) {
            self.followed.push(id);
        }
    }

    /// The play call's part of the level for `p` at `pos`.
    fn level(&self, p: sound::Play, pos: [f32; 3]) -> Level {
        // turned: the listener's end and facing turned round the court's centre, as the sound's spot the other way
        let pos = if TURNED.load(Ordering::Relaxed) { [-pos[0], pos[1], -pos[2]] } else { pos };
        let (angle, dist) = sound::place(pos);
        let seq = sound::stereo(sound::falloff(p.volume, dist), angle, &self.stereo).map(|x| x as u32);
        Level { seq, bank: self.bank_volumes[p.slot as usize], pan: [0x40; 3], ..default() }
    }

    /// One frame: the sequences' events due now, then `FRAME` stereo samples.
    fn render(&mut self, out: &mut Vec<f32>) {
        let mut playing = std::mem::take(&mut self.playing);
        for p in &mut playing {
            if self.tags.held && self.tags.ids.contains(&p.id) {
                continue;
            }
            while let Some(&e) = p.events.get(p.next).filter(|e| e.frame == p.frame) {
                self.key_on(p, e);
                p.next += 1;
            }
            p.frame += 1;
        }
        playing.retain(|p| p.next < p.events.len());
        self.playing = playing;
        if let Some(mut m) = self.music.take() {
            for e in m.seq.as_mut().map(snd::Sequencer::frame).unwrap_or_default() {
                self.midi(&mut m, e);
            }
            self.music = Some(m);
        }
        // B235: each voice summed into its group, the groups scaled by their volume settings (all full: as before)
        let groups: Vec<usize> = self.voices.iter().map(|v| self.vol.groups.get(&v.2).map_or(Group::Sfx, |g| *g) as usize).collect();
        let gain = self.vol.gain;
        for _ in 0..FRAME {
            let mut s = [[0; 2]; 4];
            let tags = &self.tags;
            for ((v, b, ..), &g) in self.voices.iter_mut().zip(&groups).filter(|(v, _)| !(tags.held && tags.ids.contains(&v.2))) {
                let [l, r] = v.tick(&b.bd);
                s[g] = [s[g][0] + l, s[g][1] + r];
            }
            for lp in self.loops.iter_mut().filter(|l| !(tags.held && tags.ids.contains(&l.id))) {
                let ([l, r], g) = (lp.tick(), lp.group as usize);
                s[g] = [s[g][0] + l, s[g][1] + r];
            }
            // ponytail: dry voices only — no core/master volume or reverb
            out.extend([0, 1].map(|c| (0..4).map(|g| s[g][c] as f32 * gain[g]).sum::<f32>().clamp(-32768.0, 32767.0) / 32768.0));
        }
        self.voices.retain(|v| v.0.phase != 0);
        let (voices, playing, loops) = (&self.voices, &self.playing, &self.loops);
        self.tags.ids.retain(|&id| playing.iter().any(|q| q.id == id) || voices.iter().any(|v| v.2 == id) || loops.iter().any(|l| l.id == id));
        let music = self.music.as_ref().map(|m| m.id..m.id + 16);
        self.vol.groups.retain(|id, _| music.as_ref().is_some_and(|r| r.contains(id)) || playing.iter().any(|q| q.id == *id) || voices.iter().any(|v| v.2 == *id) || loops.iter().any(|l| l.id == *id));
    }

    /// A new play id, tagged as the match's while one runs unpaused.
    fn id(&mut self) -> u64 {
        self.ids += 1;
        if self.tags.on && !self.tags.held {
            self.tags.ids.insert(self.ids);
        }
        self.ids
    }

    /// One MIDI message of the BGM, as the sound driver takes it.
    // ponytail: controller changes apply to later notes only; the driver also re-levels the channel's sounding voices
    fn midi(&mut self, m: &mut Music, [status, a, b]: [u8; 3]) {
        let c = (status & 0xf) as usize;
        let id = m.id + c as u64;
        let ch = &mut m.channels[c];
        match status & 0xf0 {
            0x90 if b > 0 => {
                let Ok(bank) = Bank::parse(&m.bank.hd) else { return };
                let (tones, program_volume) = bank.program(ch[0] as usize, a);
                if ch[1] == 0 || ch[3] == 0 {
                    return;
                }
                for t in tones {
                    let mut level = Level { seq: [m.volume; 2], bank: 127, velocity: b as u32, pan: [0x40, ch[2].clamp(1, 127) as u32, 0], ..default() };
                    level.program(ch[1], ch[3], program_volume, t, &self.gain);
                    let word = (t.root() as u32) << 24 | (a as u32) << 16 | (t.fine() as u8 as u32) << 8 | 0x40;
                    let pitch = snd::pitch(&self.pitch, word, 0x0100_1000);
                    let voice = Voice::key_on(t.sample() as u32 / 2, t.adsr(), pitch, level.volume(&self.pan));
                    self.voices.push((voice, m.bank.clone(), id, a, word, level));
                }
            }
            0x80 | 0x90 => self.voices.iter_mut().filter(|v| v.2 == id && v.3 == a).for_each(|v| v.0.key_off()),
            0xb0 => match a {
                7 => ch[1] = b,
                10 => ch[2] = b,
                11 => ch[3] = b,
                _ => {} // ponytail: bank select and data entry (the reverb's parameters) do nothing here
            },
            0xc0 => ch[0] = a,
            _ => {}
        }
    }

    fn key_on(&mut self, p: &Playing, e: KeyOn) {
        if e.velocity == 0 {
            self.voices.iter_mut().filter(|v| v.2 == p.id && v.3 == e.note).for_each(|v| v.0.key_off());
            return;
        }
        let Ok(b) = Bank::parse(&p.bank.hd) else { return };
        let (Some(t), Some(set)) = (b.tone(e.set as usize, e.note), b.set_volume(e.set as usize)) else { return };
        let mut level = p.level;
        level.velocity = e.velocity as u32; // ponytail: raw velocity, the driver's velocity curve is not ported
        level.tone(set, t, &self.gain);
        let word = (t.root() as u32) << 24 | (e.note as u32) << 16 | (t.fine() as u8 as u32) << 8 | 0x40;
        let pitch = snd::pitch(&self.pitch, word, 0x0100_0000 | p.scale);
        let voice = Voice::key_on(t.sample() as u32 / 2, t.adsr(), pitch, level.volume(&self.pan));
        self.voices.push((voice, p.bank.clone(), p.id, e.note, word, level));
    }
}

/// The mixer the game plays its sounds on.
#[derive(Resource, Clone)]
pub struct Sound(Arc<Mutex<Mix>>);

impl Sound {
    /// Plays `(program, key)` of `bank`. `level` holds the play call's part: sequence volume per side, bank volume
    /// and the play and channel pans (`pan[0..2]`); the tone and velocity parts come from the sequence.
    /// Returns the play's id for `update` and `stop` (0 if the bank has no such sequence).
    pub fn play(&self, bank: &Arc<SoundBank>, program: usize, key: usize, level: Level, scale: u32) -> u64 {
        self.play_as(dubbed(bank), program, key, level, scale, Group::Sfx)
    }

    /// `play` in volume group `group`.
    fn play_as(&self, bank: &Arc<SoundBank>, program: usize, key: usize, level: Level, scale: u32, group: Group) -> u64 {
        hst_data::uselog::used("snd", &bank.hd, || format!(" {program}:{key}"));
        // a mod's take: a voice keyed on at once with the disc voices' tone at velocity 127, at the wav's rate; a
        // program the mod ships no wav for falls to `hd`, empty on a mod bank (B181: never its donor's), so silence
        // ponytail: a key past the takes wraps round them (the game only asks for keys its disc bank has)
        if let Some((w, rate)) = bank.wav.get(&program).and_then(|ks| ks.get(key % ks.len())) {
            return self.play_take(bank, w, *rate, level, scale, group);
        }
        let Some(events) = Bank::parse(&bank.hd).ok().and_then(|b| b.key_ons(program, key)) else { return 0 };
        let mut m = self.0.lock().unwrap();
        let id = m.id();
        m.vol.groups.insert(id, group);
        m.playing.push(Playing { id, bank: bank.clone(), events, next: 0, frame: 0, level, scale });
        id
    }

    /// A wav take `w` at `rate`: a voice keyed on at once with the disc voices' tone at velocity 127.
    fn play_take(&self, bank: &Arc<SoundBank>, w: &Arc<[i16]>, rate: u32, level: Level, scale: u32, group: Group) -> u64 {
        let mut m = self.0.lock().unwrap();
        let id = m.id();
        m.vol.groups.insert(id, group);
        let mut level = Level { velocity: 127, ..level };
        level.tone(127, VOICE_TONE, &m.gain);
        let voice = Voice::key_on_pcm(w.clone(), VOICE_TONE.adsr(), wav_pitch(rate, scale), level.volume(&m.pan));
        m.voices.push((voice, bank.clone(), id, 0, rate, level));
        id
    }

    /// Starts a BGM from the top at `volume` (the game's 55), replacing the one playing.
    pub fn music(&self, bank: &Arc<SoundBank>, mid: &[u8], volume: u32) {
        hst_data::uselog::used("snd", &bank.hd, || " music".to_string());
        let mut m = self.0.lock().unwrap();
        if let Some(old) = m.music.take() {
            m.voices.iter_mut().filter(|v| (old.id..old.id + 16).contains(&v.2)).for_each(|v| v.0.key_off());
            m.loops.retain(|l| l.id != old.id);
        }
        // M8f6: a court mod's BGM, a wav looping from its top, levelled as a sequence at `volume` would be
        let seq = match &bank.stream {
            Some(_) => None,
            None => match snd::Sequencer::new(mid) {
                Some(seq) => Some(seq),
                None => return,
            },
        };
        let id = m.ids + 1;
        m.ids += 16;
        m.vol.groups.extend((id..id + 16).map(|c| (c, Group::Music)));
        if let Some(track) = &bank.stream {
            m.loops.push(Looping { id, track: track.clone(), group: Group::Music, level: volume as f32 / 55.0, at: 0.0 });
        }
        m.music = Some(Music { bank: bank.clone(), seq, channels: [[0, 100, 0x40, 127]; 16], volume, id });
    }

    /// M8f6: a looping stream (a court mod's ambience layer) in volume group `group` at `level` (1 = the track's
    /// gain), from its top until `stop` or the match's end.
    pub fn play_loop(&self, track: &Arc<Track>, group: Group, level: f32) -> u64 {
        let mut m = self.0.lock().unwrap();
        let id = m.id();
        // the match's, whenever it starts: cut with it (`end_match`), held while paused
        m.tags.ids.insert(id);
        m.vol.groups.insert(id, group);
        m.loops.push(Looping { id, track: track.clone(), group, level, at: 0.0 });
        id
    }

    /// B235: the volume settings, applied at once to everything sounding and to come.
    pub fn set_volumes(&self, v: Volumes) {
        self.0.lock().unwrap().vol.gain = v.gains();
    }

    /// The BGM playing is one of `bank`'s (the court intro starts the match's BGM before the match ticks do).
    pub fn music_of(&self, bank: &Arc<SoundBank>) -> bool {
        self.0.lock().unwrap().music.as_ref().is_some_and(|m| Arc::ptr_eq(&m.bank, bank))
    }

    /// Stops the BGM: its sequence and its sounding notes.
    pub fn stop_music(&self) {
        let mut m = self.0.lock().unwrap();
        if let Some(old) = m.music.take() {
            m.voices.retain(|v| !(old.id..old.id + 16).contains(&v.2));
            m.loops.retain(|l| l.id != old.id);
        }
    }

    /// The BGM's sequence volume, its sounding notes included.
    pub fn music_volume(&self, volume: u32) {
        let mut m = self.0.lock().unwrap();
        let m = &mut *m;
        let Some(music) = &mut m.music else { return };
        music.volume = volume;
        if let Some(l) = m.loops.iter_mut().find(|l| l.id == music.id) {
            l.level = volume as f32 / 55.0;
        }
        for (v, .., level) in m.voices.iter_mut().filter(|v| (music.id..music.id + 16).contains(&v.2)) {
            level.seq = [volume; 2];
            v.volume = level.volume(&m.pan);
        }
    }

    /// The play `id` moved to `pos` at play speed `speed`: its voices re-placed (volume `p.volume`) and re-pitched.
    pub fn update(&self, id: u64, p: sound::Play, pos: [f32; 3]) {
        let mut m = self.0.lock().unwrap();
        let seq = m.level(p, pos).seq;
        let scale = sound::speed_word(p.speed);
        let m = &mut *m;
        m.follow(id);
        m.tags.stilled.retain(|s| s.0 != id);
        for q in m.playing.iter_mut().filter(|q| q.id == id) {
            (q.level.seq, q.scale) = (seq, scale);
        }
        for (v, .., word, level) in m.voices.iter_mut().filter(|v| v.2 == id) {
            level.seq = seq;
            v.volume = level.volume(&m.pan);
            v.pitch = if v.pcm.is_some() { wav_pitch(*word, scale) } else { snd::pitch(&m.pitch, *word, 0x0100_0000 | scale) };
        }
    }

    /// A match starts: from here its plays are tagged as match sounds.
    pub fn begin_match(&self) {
        self.0.lock().unwrap().tags.on = true;
    }

    /// The pause screen opened (`true`) or closed: the match's sounds freeze where they are, or go on. Sounds
    /// started while held (the pause screen's) aren't the match's.
    pub fn hold(&self, held: bool) {
        let mut m = self.0.lock().unwrap();
        m.tags.held = held;
        if !held {
            m.unstill();
        }
    }

    /// The match is left (any exit: quit, match end, disconnect): all its sounds cut, nothing tagged from here.
    pub fn end_match(&self) {
        let mut m = self.0.lock().unwrap();
        let ids = std::mem::take(&mut m.tags).ids;
        m.playing.retain(|q| !ids.contains(&q.id));
        m.voices.retain(|v| !ids.contains(&v.2));
        m.loops.retain(|l| !ids.contains(&l.id));
    }

    /// Match sounds still playing or held.
    pub fn match_sounds(&self) -> usize {
        self.0.lock().unwrap().tags.ids.len()
    }

    /// A mixer with no tables and no output, for tests that only follow plays.
    #[cfg(any(test, feature = "testing"))]
    pub fn bare() -> Self {
        Self(Arc::new(Mutex::new(Mix { pitch: Vec::new(), pan: Vec::new(), gain: Vec::new(), stereo: Default::default(), bank_volumes: Vec::new(), voices: Vec::new(), playing: Vec::new(), music: None, ids: 0, tags: Tags::default(), followed: Vec::new(), vol: Vol::default(), menu: [0; 2], loops: Vec::new(), emotes: [0; 4] })))
    }

    /// A play that never keys on and never ends (a weather loop's stand-in), for tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn endless(&self) -> u64 {
        let mut m = self.0.lock().unwrap();
        let id = m.id();
        let bank = Arc::new(SoundBank { hd: Vec::new(), bd: Vec::new(), wav: Default::default(), takes: Default::default(), stream: None, language: Default::default() });
        m.playing.push(Playing { id, bank, events: vec![KeyOn { frame: u32::MAX, channel: 0, note: 0, velocity: 0, set: 0 }], next: 0, frame: 0, level: default(), scale: 0x1000 });
        id
    }

    /// A non-positional play (the umpire's voice): centred, sequence volume `p.volume`.
    /// ponytail: the library's non-positional level is taken as the positional one straight ahead with no falloff
    /// An umpire mod's take for the call (`SoundBank::takes`) plays in place of the disc's.
    pub fn play_centre(&self, bank: &Arc<SoundBank>, p: sound::Play) -> u64 {
        self.centre(bank, p, true)
    }

    /// `play_centre`, the bank's `takes` heard (`takes`) or left out (the disc's play, as `centre_frames` times it).
    fn centre(&self, bank: &Arc<SoundBank>, p: sound::Play, takes: bool) -> u64 {
        let bank_volume = self.0.lock().unwrap().bank_volumes[p.slot as usize];
        let level = Level { seq: [p.volume as u32; 2], bank: bank_volume, pan: [0x40; 3], ..default() };
        let (program, key, scale) = (p.program as usize, p.key as usize, sound::speed_word(p.speed));
        if let Some((w, rate)) = bank.takes.get(&(program, key)).filter(|_| takes) {
            return self.play_take(bank, w, *rate, level, scale, Group::of_play(&p));
        }
        // added3: the voice language's take is heard; the timing (`takes` false) plays the disc's
        let bank = if takes { dubbed(bank) } else { bank };
        self.play_as(bank, program, key, level, scale, Group::of_play(&p))
    }

    /// B203: a menu cue (system bank key `key`, centred, full volume) that cuts the one before it, so mashing
    /// buttons or a held direction's repeat never stacks cues louder than one press. B307: the cursor move (key 0)
    /// only cuts the cursor move before it, so a select/back cue still sounding plays out under it; any other cue
    /// cuts both. B442: the select cue (key 2) plays a little under full ([`MENU_SELECT_VOLUME`]).
    pub fn play_menu(&self, bank: &Arc<SoundBank>, key: u8) -> u64 {
        let lane = usize::from(key != 0);
        let mut m = self.0.lock().unwrap();
        let menu = m.menu;
        let cut = &menu[..lane + 1];
        m.playing.retain(|q| !cut.contains(&q.id));
        m.voices.retain(|v| !cut.contains(&v.2));
        drop(m);
        let volume = if key == 2 { MENU_SELECT_VOLUME } else { 0x80 };
        let id = self.play_centre(bank, sound::Play { slot: 9, program: 0, key, volume, speed: 1.0 });
        self.0.lock().unwrap().menu[lane] = id;
        id
    }

    /// How many 60 Hz frames `play_centre(bank, p)` sounds for: rendered alone on a silent copy of the mixer, so
    /// the match can time the umpire's voice by ticks, the same on every machine (the live mixer runs on the audio
    /// device's clock). An umpire mod's `takes` are left out: a word lasts as long as the disc's take it replaces
    /// (M8f3). ponytail: capped at 30 s; a looping sequence would never end
    pub fn centre_frames(&self, bank: &Arc<SoundBank>, p: sound::Play) -> u32 {
        let solo = {
            let m = self.0.lock().unwrap();
            Mix { pitch: m.pitch.clone(), pan: m.pan.clone(), gain: m.gain.clone(), stereo: m.stereo.clone(), bank_volumes: m.bank_volumes.clone(), voices: Vec::new(), playing: Vec::new(), music: None, ids: 0, tags: Tags::default(), followed: Vec::new(), vol: Vol::default(), menu: [0; 2], loops: Vec::new(), emotes: [0; 4] }
        };
        let solo = Self(Arc::new(Mutex::new(solo)));
        let id = solo.centre(bank, p, false);
        let mut out = Vec::new();
        let mut n = 0;
        while id != 0 && solo.playing(id) && n < 30 * 60 {
            out.clear();
            solo.0.lock().unwrap().render(&mut out);
            n += 1;
        }
        n
    }

    /// B678: how many 60 Hz frames each of `plays` sounds for on `bank` (`centre_frames`), on a silent mixer of
    /// `iso`'s tables, so a match can time a take by ticks the same on every machine, with or without an audio
    /// device (the gallery's "This is it!" and match-end takes, `sound::Gallery::lengths`).
    pub fn take_ticks(iso: &mut Iso, bank: &Arc<SoundBank>, plays: &[sound::Play]) -> Vec<u32> {
        let solo = Self(Arc::new(Mutex::new(mix(iso))));
        plays.iter().map(|&p| solo.centre_frames(bank, p)).collect()
    }

    /// A mixer on `iso`'s banks with no output, for tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn test(iso: &mut Iso) -> Self {
        Self(Arc::new(Mutex::new(mix(iso))))
    }

    /// How many plays have started (the BGM counts 16), for tests.
    #[cfg(any(test, feature = "testing"))]
    /// added3: the bank play `id`'s sequence is playing from (tests).
    #[cfg(test)]
    pub(crate) fn bank_of(&self, id: u64) -> Option<Arc<SoundBank>> {
        self.0.lock().unwrap().playing.iter().find(|q| q.id == id).map(|q| q.bank.clone())
    }

    pub fn plays(&self) -> u64 {
        self.0.lock().unwrap().ids
    }

    /// M8f3: how many wav takes are sounding (an umpire mod's calls, a mod's voice), for tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn takes_sounding(&self) -> usize {
        self.0.lock().unwrap().voices.iter().filter(|v| v.0.pcm.is_some()).count()
    }

    /// One frame of the mix (`FRAME` stereo samples, interleaved), for tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn render_frame(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(FRAME * 2);
        self.0.lock().unwrap().render(&mut out);
        out
    }

    /// M8f6: how many loops (a court mod's BGM and ambience) are playing, for tests.
    #[cfg(any(test, feature = "testing"))]
    pub fn looping(&self) -> usize {
        self.0.lock().unwrap().loops.len()
    }

    /// B77: the match paused. As the original's per-frame update does while paused, every play the match re-levels
    /// each frame is held at play speed 0 (pitch 0: it stops where it is, silent); the match's next `update` after
    /// it resumes picks it up again. Every other voice (one-shots, the crowd, the BGM) plays on, as there.
    pub fn hold_followed(&self) {
        let mut m = self.0.lock().unwrap();
        let Mix { voices, playing, followed, tags, .. } = &mut *m;
        followed.retain(|id| voices.iter().any(|v| v.2 == *id) || playing.iter().any(|q| q.id == *id));
        for &id in followed.iter() {
            if tags.stilled.iter().any(|s| s.0 == id) {
                continue;
            }
            let pitches = voices.iter().filter(|v| v.2 == id).map(|v| v.0.pitch).collect();
            tags.stilled.push((id, pitches, playing.iter().find(|q| q.id == id).map(|q| q.scale)));
        }
        playing.iter_mut().filter(|q| followed.contains(&q.id)).for_each(|q| q.scale = 0);
        voices.iter_mut().filter(|v| followed.contains(&v.2)).for_each(|v| v.0.pitch = 0);
    }

    /// The play `id` still has key-ons to come or voices sounding.
    pub fn playing(&self, id: u64) -> bool {
        let m = self.0.lock().unwrap();
        m.playing.iter().any(|q| q.id == id) || m.voices.iter().any(|v| v.2 == id) || m.loops.iter().any(|l| l.id == id)
    }

    /// B594: an emote's voice line for character `who` (a card in the menus, a player in a match): the line that
    /// character's last emote started is cut first, so each character sounds one emote voice at a time; the other
    /// characters' and every other sound play on. `start` plays the line; its play id is returned.
    pub fn emote(&self, who: usize, start: impl FnOnce(&Self) -> u64) -> u64 {
        let last = std::mem::take(&mut self.0.lock().unwrap().emotes[who]);
        self.stop(last);
        let id = start(self);
        self.0.lock().unwrap().emotes[who] = id;
        id
    }

    /// B619: cuts character `who`'s emote voice (its post-point reaction starting).
    pub fn stop_emote(&self, who: usize) {
        let id = std::mem::take(&mut self.0.lock().unwrap().emotes[who]);
        self.stop(id);
    }

    /// Cuts every character's emote voice (a post-point reaction's line, B473).
    pub fn stop_emotes(&self) {
        let ids = std::mem::take(&mut self.0.lock().unwrap().emotes);
        ids.into_iter().for_each(|id| self.stop(id));
    }

    /// B677: drops the plays whose key-ons are still to come, but not a paused match's (they wait for it).
    pub fn drop_queued(&self) {
        let mut m = self.0.lock().unwrap();
        let Mix { playing, tags, .. } = &mut *m;
        playing.retain(|p| tags.held && tags.ids.contains(&p.id));
    }

    /// B1052: the original's cut as an instant replay starts: every match voice still sounding gets the fast release
    /// (`CUT_RELEASE`) and keys off, every match play still to key on is dropped. Sounds outside the match, the BGM
    /// and the streamed loops (`play_loop`) play on.
    pub fn cut_match(&self) {
        let mut m = self.0.lock().unwrap();
        let Mix { voices, playing, tags, .. } = &mut *m;
        playing.retain(|q| !tags.ids.contains(&q.id));
        for (v, ..) in voices.iter_mut().filter(|v| tags.ids.contains(&v.2)) {
            v.adsr = (0, CUT_RELEASE);
            v.key_off();
        }
    }

    /// Ends the play `id`: no more key-ons, its voices released.
    pub fn stop(&self, id: u64) {
        let mut m = self.0.lock().unwrap();
        m.playing.retain(|q| q.id != id);
        m.loops.retain(|l| l.id != id);
        m.voices.iter_mut().filter(|v| v.2 == id).for_each(|v| v.0.key_off());
    }

    /// A game sound at `pos` (game space): bearing and falloff from the fixed listener, L/R from the stereo
    /// tables, the bank volume of the play's slot and its play speed.
    pub fn play_at(&self, bank: &Arc<SoundBank>, p: sound::Play, pos: [f32; 3]) -> u64 {
        let level = self.0.lock().unwrap().level(p, pos);
        self.play_as(dubbed(bank), p.program as usize, p.key as usize, level, sound::speed_word(p.speed), Group::of_play(&p))
    }

    /// The play `id` (a `play_toward` one) turned to `angle`: its voices re-panned at sequence volume `volume`.
    pub fn turn(&self, id: u64, volume: i32, angle: i32) {
        let mut m = self.0.lock().unwrap();
        let m = &mut *m;
        let seq = sound::stereo(volume, heard(angle), &m.stereo).map(|x| x as u32);
        m.follow(id);
        m.playing.iter_mut().filter(|q| q.id == id).for_each(|q| q.level.seq = seq);
        for (v, .., level) in m.voices.iter_mut().filter(|v| v.2 == id) {
            level.seq = seq;
            v.volume = level.volume(&m.pan);
        }
    }

    /// A sound from the fixed `angle` (whole degrees) at its full volume, as the gallery plays its stands.
    pub fn play_toward(&self, bank: &Arc<SoundBank>, p: sound::Play, angle: i32) -> u64 {
        self.play_toward_as(bank, p, angle, Group::of_play(&p))
    }

    /// `play_toward`, heard under the volume slider of `group` instead of its slot's (B836: court 2's flyover engine,
    /// a court bank program 7 sound, under Sound Effects so it carries over the applause as in the original).
    pub fn play_toward_as(&self, bank: &Arc<SoundBank>, p: sound::Play, angle: i32, group: Group) -> u64 {
        let level = {
            let m = self.0.lock().unwrap();
            let seq = sound::stereo(p.volume, heard(angle), &m.stereo).map(|x| x as u32);
            Level { seq, bank: m.bank_volumes[p.slot as usize], pan: [0x40; 3], ..default() }
        };
        self.play_as(dubbed(bank), p.program as usize, p.key as usize, level, sound::speed_word(p.speed), group)
    }
}

/// added3: what a play of `bank` is heard from: its voice language's take (`SoundBank::language`), else itself.
fn dubbed(bank: &Arc<SoundBank>) -> &Arc<SoundBank> {
    bank.language.take(&bank.hd, crate::voices::chosen()).unwrap_or(bank)
}

#[derive(Asset, TypePath)]
struct Stream(Arc<Mutex<Mix>>);

struct StreamDecoder {
    mix: Arc<Mutex<Mix>>,
    buf: Vec<f32>,
    at: usize,
}

impl Iterator for StreamDecoder {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.at == self.buf.len() {
            self.buf.clear();
            if MUTED.load(Ordering::Relaxed) {
                self.buf.resize(FRAME * 2, 0.0);
            } else {
                self.mix.lock().unwrap().render(&mut self.buf);
            }
            self.at = 0;
        }
        self.at += 1;
        Some(self.buf[self.at - 1])
    }
}

impl Source for StreamDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(48_000).unwrap()
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

impl Decodable for Stream {
    type Decoder = StreamDecoder;
    fn decoder(&self) -> StreamDecoder {
        StreamDecoder { mix: self.0.clone(), buf: Vec::new(), at: 0 }
    }
}

pub fn plugin(app: &mut App) {
    app.add_audio_source::<Stream>().add_systems(Startup, start)
        // iOS with no disc yet (`disc::WAITING`): no sound until the ISO is copied in, then it starts
        .add_systems(Update, start.run_if(not(resource_exists::<Sound>)))
        .add_systems(PostUpdate, reopened);
}

/// B677: the output device came back (a new sink pulls the mix again): the one-shot sounds started while nothing
/// was listening would all key on at once, so they go; the music, the loops and the voices already sounding carry
/// on where they stopped.
fn reopened(mut reopened: MessageReader<bevy::audio::AudioOutputReopened>, sound: Option<Res<Sound>>) {
    if reopened.read().count() > 0
        && let Some(sound) = sound
    {
        sound.drop_queued();
    }
}

/// B1138/T164a: a test run (`--shot`, or an unattended runner's `HST_BG`) plays no sound and opens no audio output, unless
/// `HST_AUDIO=1` turns its sound back on (as it does for tools/pcsx2-hst.sh's copies)
pub fn silent_test_run(shot: bool) -> bool {
    let test_run = shot || std::env::var_os("HST_BG").is_some();
    test_run && std::env::var("HST_AUDIO").as_deref() != Ok("1")
}

fn start(mut commands: Commands, args: Res<Args>, mut streams: ResMut<Assets<Stream>>) {
    let Ok(mut iso) = Iso::open(&args.iso) else { return };
    let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
    // B235: the saved volumes (the menu's Sound screen sets them again as they change)
    let settings = crate::store::settings(&args.iso);
    let text = crate::store::read_to_string(settings).unwrap_or_default();
    sound.set_volumes(Volumes::parse(&text));
    // added3: the voice language, and the other releases' voices waiting in `voices/` read in the background
    crate::voices::set_dir(crate::store::path(&args.iso, "voices"));
    crate::voices::choose(crate::voices::parse_setting(&text));
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(crate::voices::import_waiting);
    // B1138: `--shot` and unattended runner windows (HST_BG) open no audio output at all, like a machine with no
    // sound device (main.rs opens no output device for them either)
    if !silent_test_run(args.shot.is_some()) {
        commands.spawn(AudioPlayer(streams.add(Stream(sound.0.clone()))));
    }
    if let Some((xb, hd, program, key)) = &args.sound {
        let bank = Arc::new(SoundBank::load(&mut iso, xb, hd).expect("sound bank on disc"));
        if let Some(mid) = midi(&mut iso, xb) {
            sound.music(&bank, &mid, 55);
        }
        sound.play(&bank, *program, *key, Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() }, 0x1000);
    }
    // the court's sound effects (bank slot 0); court 0 has no bank of its own
    let n = args.stage.map_or(args.court, |s| s as usize);
    commands.insert_resource(court_bank(&mut iso, n));
    commands.insert_resource(sound);
}

/// Court `n`'s sound effects (bank slot 0); court 0 has none.
pub fn court_bank(iso: &mut Iso, n: usize) -> CourtBank {
    CourtBank(SoundBank::load(iso, &format!("SND/COURT/C_SND{n:02}A.XB0"), &format!("data/sound/SE/court/co_se{n:02}.hd")).map(Arc::new))
}

/// Court `n`'s gallery bank (slot 6) for the setup's pick 0..3 (`Rngs::setup_gallery`): archive A (`galsg`) below
/// 2, else B (`galdv`); crowd a or b by its low bit.
pub fn gallery_bank(iso: &mut Iso, n: usize, pick: usize) -> Option<SoundBank> {
    let (xb, set) = if pick < 2 { ('A', "sg") } else { ('B', "dv") };
    let crowd = if pick & 1 == 0 { 'a' } else { 'b' };
    let hd = format!("data/sound/VOICE/GALLERY/gal{set}{n:02}{crowd}.hd");
    SoundBank::load(iso, &format!("SND/COURT/C_SND{n:02}{xb}.XB0"), &hd).map(|b| crate::voices::dub(b, &hd))
}

/// The players' voice banks (slots 1 and up), from `play.rs`'s line-up.
#[derive(Resource)]
pub struct VoiceBanks(pub Vec<Option<Arc<SoundBank>>>);

/// Character `c`'s voice bank for a game of `players` on `court`: the singles (`sgv`) or doubles (`dvv`) set,
/// variant a or b (`b`); court 7 has its own pair, c and d.
pub fn voice_bank(iso: &mut Iso, c: usize, players: usize, court: u32, b: bool) -> Option<SoundBank> {
    let (n, set, tag) = if players < 3 { (0, "SGL", "sgv") } else { (4, "DBL", "dvv") };
    let k = b as usize + if court == 7 { 2 } else { 0 };
    let v = (b'a' + k as u8) as char;
    let hd = format!("data/sound/VOICE/{set}/{tag}_vc{c:02}{v}.hd");
    SoundBank::load(iso, &format!("SND/VOICE/PC/PC{c:02}VCE{}.XB0", n + k), &hd).map(|b| crate::voices::dub(b, &hd))
}

/// The gallery's bank.
#[derive(Resource)]
pub struct GalleryBank(pub Option<Arc<SoundBank>>);

/// The umpire's voice bank (slot 5): umpire `n`'s set `v` (0..3 = a..d).
pub fn umpire_bank(iso: &mut Iso, n: u8, v: u8) -> Option<SoundBank> {
    let (big, small) = ((b'A' + v) as char, (b'a' + v) as char);
    let hd = format!("data/sound/UMPIRE/gag_vc{n:02}{small}.hd");
    SoundBank::load(iso, &format!("SND/UMP/UV{n:02}{big}.XB0"), &hd).map(|b| crate::voices::dub(b, &hd))
}

/// The jingle bank (slot 8) and the BGM's bank and MIDI file.
#[derive(Resource)]
pub struct MusicBanks {
    pub jingles: Option<Arc<SoundBank>>,
    pub bgm: Option<(Arc<SoundBank>, Vec<u8>)>,
}

/// The court's sound-effect bank.
#[derive(Resource)]
pub struct CourtBank(pub Option<Arc<SoundBank>>);

fn mix(iso: &mut Iso) -> Mix {
    let pitch = exe::pitch_table(&iso.read("MODULES2/SG2IOPM1.IRX").expect("sound driver")).expect("supported disc");
    let elf = iso.read("SCUS_976.10").expect("main program");
    let (pan, gain) = exe::sound_tables(&elf).expect("supported disc");
    let stereo = exe::stereo_tables(&elf).expect("supported disc");
    let bank_volumes = exe::bank_volumes(&elf).expect("supported disc");
    Mix { pitch, pan, gain, stereo, bank_volumes, voices: Vec::new(), playing: Vec::new(), music: None, ids: 0, tags: Tags::default(), followed: Vec::new(), vol: Vol::default(), menu: [0; 2], loops: Vec::new(), emotes: [0; 4] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B1052: an instant replay's cut fast-releases the match's sounding voices and drops its plays still to key on;
    /// a sound from outside the match plays on.
    #[test]
    fn a_replay_cut_silences_the_match_sounds() {
        let sound = Sound::bare();
        let outside = sound.endless();
        sound.begin_match();
        let (queued, voiced) = (sound.endless(), sound.endless());
        {
            let mut m = sound.0.lock().unwrap();
            m.playing.retain(|q| q.id != voiced);
            let bank = Arc::new(SoundBank { hd: Vec::new(), bd: Vec::new(), wav: Default::default(), takes: Default::default(), stream: None, language: Default::default() });
            m.voices.push((Voice::key_on(0, (0x80ff, 0x9fe0), 0x1000, [0x3fff; 2]), bank, voiced, 60, 0, default()));
        }
        sound.cut_match();
        let m = sound.0.lock().unwrap();
        let v = &m.voices.iter().find(|v| v.2 == voiced).expect("released, still fading").0;
        assert_eq!((v.phase, v.adsr), (4, (0, CUT_RELEASE)), "the match voice isn't on the cut's fast release");
        drop(m);
        assert!(!sound.playing(queued), "a match play still to key on stays queued");
        assert!(sound.playing(outside), "a sound outside the match was cut");
    }

    /// Every character's voice banks (0..13, singles and doubles, variants a and b, and court 7's c and d) load from
    /// the disc.
    #[test]
    fn loads_voice_banks() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let missing: Vec<_> = (0..14)
            .flat_map(|c| [2, 4].map(|players| [1, 7].map(|court| [false, true].map(|b| (c, players, court, b)))))
            .flatten()
            .flatten()
            .filter(|&(c, players, court, b)| voice_bank(&mut iso, c, players, court, b).is_none())
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// B678: the gallery's "This is it!" takes (program 9) time out at their length, about 0.6–0.8 s on court 4, on
    /// every court that says it; the match end's ovation and groan run longer.
    #[test]
    fn gallery_take_ticks() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let take = |program, key| sound::Play { slot: 6, program, key, volume: 0x4c, speed: 1.0 };
        for court in [1, 4, 6] {
            let bank = Arc::new(gallery_bank(&mut iso, court, 0).expect("gallery bank"));
            let t = Sound::take_ticks(&mut iso, &bank, &[take(9, 0), take(9, 1), take(3, 0), take(4, 0)]);
            eprintln!("court {court}: {t:?}");
            assert!(t[..2].iter().all(|n| (20..90).contains(n)), "court {court}: {t:?}");
            assert!(t[2..].iter().all(|&n| n > 60), "court {court}: {t:?}");
        }
    }

    /// B702: the gallery's "This is it!" keys on at the pitch the original sends. Recorded in PCSX2 (court 4, bank
    /// `galsg04b`, `research/journal/2026-11-05-b702-this-is-it-pitch`): each line is one key-on with ADSR 80ff/9fe0,
    /// pitch words 4630f940 (key 0) / 4731f940 (key 1) and scale 0x1000, never re-pitched while it sounds.
    #[test]
    fn gallery_this_is_it_pitch() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let bank = Arc::new(gallery_bank(&mut iso, 4, 1).expect("galsg04b"));
        let tones = Bank::parse(&bank.hd).unwrap();
        for (key, word) in [(0u8, 0x4630_f940u32), (1, 0x4731_f940)] {
            let p = sound::Play { slot: 6, program: sound::THIS_IS_IT, key, volume: 0x4c, speed: 1.0 };
            let id = sound.play_toward(&bank, p, 45);
            sound.render_frame();
            let m = sound.0.lock().unwrap();
            let (v, .., heard, _) = m.voices.iter().find(|v| v.2 == id).expect("a voice");
            let e = tones.key_ons(9, key as usize).unwrap()[0];
            let t = tones.tone(e.set as usize, e.note).unwrap();
            assert_eq!((*heard, v.adsr, t.sample() as u32 / 2), (word, (0x80ff, 0x9fe0), v.loop_start), "key {key}");
            assert_eq!(v.pitch, snd::pitch(&m.pitch, word, 0x0c00_1000), "key {key}");
        }
    }

    /// B594: a character's new emote line cuts its last one (silent within a frame or two of the release), while
    /// another character's emote line and a non-emote sound play on.
    #[test]
    fn one_emote_voice_per_character() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let bank = Arc::new(voice_bank(&mut iso, 2, 2, 0, false).unwrap());
        let line = |key| sound::Play { slot: 0x16, program: 8, key, volume: 0x80, speed: 1.0 };
        let first = sound.emote(0, |s| s.play_centre(&bank, line(0)));
        let other = sound.emote(1, |s| s.play_centre(&bank, line(1)));
        let shout = sound.play_centre(&bank, line(2));
        sound.render_frame();
        assert!([first, other, shout].iter().all(|&id| id != 0 && sound.playing(id)));
        let second = sound.emote(0, |s| s.play_centre(&bank, line(4)));
        for _ in 0..2 {
            sound.render_frame();
        }
        assert!(!sound.playing(first), "the character's last line is cut");
        assert!([second, other, shout].iter().all(|&id| sound.playing(id)));
        sound.stop_emotes();
        sound.render_frame();
        sound.render_frame();
        assert!(!sound.playing(second) && !sound.playing(other) && sound.playing(shout));
    }

    /// The court BGM and the jingles load and play: the music sounds, a jingle sounds and ends.
    #[test]
    fn plays_music_and_jingles() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14] {
            assert!(SoundBank::music(&mut iso, "Court", &format!("bgmg_{n:02}")).is_some(), "bgmg_{n:02}");
        }
        let (bank, mid) = SoundBank::music(&mut iso, "Court", "bgmg_01").unwrap();
        let bank = Arc::new(bank);
        sound.music(&bank, &mid, 55);
        // the court intro's BGM is the match's: the match doesn't start it again
        assert!(sound.music_of(&bank) && !sound.music_of(&Arc::new(SoundBank::music(&mut iso, "Court", "bgmg_02").unwrap().0)));
        let peak = |out: &[f32]| out.iter().fold(0f32, |a, x| a.max(x.abs()));
        let mut out = Vec::new();
        for _ in 0..600 {
            sound.0.lock().unwrap().render(&mut out);
        }
        eprintln!("music peak {}, voices {}", peak(&out), sound.0.lock().unwrap().voices.len());
        assert!(peak(&out) > 0.01);
        sound.music_volume(0);
        let jingles = Arc::new(SoundBank::load(&mut iso, "SND/JGL/JIG_00.XB", "data/sound/JINGLE/jig_00.hd").unwrap());
        let id = sound.play_centre(&jingles, sound::Play { slot: 8, program: 0, key: 1, volume: 0x80, speed: 1.0 });
        let mut frames = 0;
        while sound.playing(id) && frames < 3600 {
            sound.0.lock().unwrap().render(&mut out);
            frames += 1;
        }
        eprintln!("jingle 1: {frames} frames");
        assert!(frames > 30 && frames < 3600);
    }

    /// B386: the match-end sounds of a win, a loss and an annihilation (the banner differs, the sounds don't): the
    /// result music `bgmm_10`, the win and loss jingles (keys 3, 4), every character's prize voice (program 0 won,
    /// 1 lost, either line, the B court's set too) and each court's gallery ovation and groan (programs 3/7, 4/8)
    /// load and are heard.
    #[test]
    fn match_end_sounds_are_heard() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        // the loudest sample of one play over 2 s
        let peak = |bank: &Arc<SoundBank>, p: sound::Play| {
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
            sound.play_centre(bank, p);
            let mut out = Vec::new();
            for _ in 0..120 {
                sound.0.lock().unwrap().render(&mut out);
            }
            out.iter().fold(0f32, |a, x| a.max(x.abs()))
        };
        let (bgm, mid) = SoundBank::music(&mut iso, "Menu", "bgmm_10").expect("result music");
        let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
        sound.music(&Arc::new(bgm), &mid, 55);
        let mut out = Vec::new();
        for _ in 0..600 {
            sound.0.lock().unwrap().render(&mut out);
        }
        let music = out.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(music > 0.01, "result music peak {music}");
        let jingles = Arc::new(SoundBank::load(&mut iso, "SND/JGL/JIG_00.XB", "data/sound/JINGLE/jig_00.hd").unwrap());
        for key in [3, 4] {
            let p = peak(&jingles, sound::Play { slot: 8, program: 0, key, volume: 0x80, speed: 1.0 });
            assert!(p > 0.01, "jingle {key} peak {p}");
        }
        for c in 0..14 {
            for b in ["", "B"] {
                let voice = SoundBank::load(&mut iso, &format!("SND/VOICE/PRIZE/PC_HV{c:02}{b}.XB0"), &format!("data/sound/VOICE/PRIZE/sgv_vc{c:02}f{}.hd", b.to_lowercase()));
                let voice = Arc::new(voice.unwrap_or_else(|| panic!("prize voice {c:02}{b}")));
                for (program, key) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let p = peak(&voice, sound::Play { slot: 1, program, key, volume: 0x80, speed: 1.0 });
                    assert!(p > 0.01, "character {c}{b} program {program} key {key} peak {p}");
                }
            }
        }
        for n in 1..=11 {
            for pick in 0..4 {
                let Some(gallery) = gallery_bank(&mut iso, n, pick) else { continue };
                let gallery = Arc::new(gallery);
                for (program, key) in [(3, 0), (7, 0), (7, 1), (4, 0), (8, 0)] {
                    let p = peak(&gallery, sound::Play { slot: 6, program, key, volume: 0x80, speed: 1.0 });
                    assert!(p > 0.01, "court {n} gallery {pick} program {program} key {key} peak {p}");
                }
            }
        }
    }

    /// B576: every court's bank has the tiebreak score show's chime, and it is heard.
    #[test]
    fn tiebreak_chime_is_heard() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        let mut courts = 0;
        for n in 1..=11 {
            let CourtBank(Some(bank)) = court_bank(&mut iso, n) else { continue };
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
            sound.play_centre(&bank, sound::TIEBREAK_CHIME);
            let mut out = Vec::new();
            for _ in 0..60 {
                sound.0.lock().unwrap().render(&mut out);
            }
            let peak = out.iter().fold(0f32, |a, x| a.max(x.abs()));
            assert!(peak > 0.01, "court {n} tiebreak chime peak {peak}");
            courts += 1;
        }
        assert!(courts > 0);
    }

    /// B235: each volume slider at 0 silences only its group — the BGM (music), a system sound (SFX), the umpire
    /// (voices), court 2's surf (ambience, M111) — and master silences all; at full the output is as before (no gain
    /// applied).
    #[test]
    fn each_volume_silences_its_group() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        let (bgm, mid) = SoundBank::music(&mut iso, "Court", "bgmg_01").unwrap();
        let (bgm, sys) = (Arc::new(bgm), Arc::new(SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").unwrap()));
        let umpire = Arc::new(umpire_bank(&mut iso, 0, 0).unwrap());
        let court = court_bank(&mut iso, 2).0.unwrap();
        // the loudest sample of `group`'s source alone over 2 s at volumes `v`
        let peak = |group: Group, v: [u8; 5]| {
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
            sound.set_volumes(Volumes(v));
            match group {
                Group::Music => sound.music(&bgm, &mid, 55),
                Group::Sfx => _ = sound.play_centre(&sys, sound::Play { slot: 9, program: 0, key: 0, volume: 0x80, speed: 1.0 }),
                Group::Voices => _ = sound.play_centre(&umpire, sound::Play { slot: 5, program: 0, key: 0, volume: 0x80, speed: 1.0 }),
                Group::Ambience => _ = sound.play_toward(&court, sound::Play { slot: 0, program: 7, key: 25, volume: 43, speed: 1.0 }, 90),
            }
            let mut out = Vec::new();
            for _ in 0..120 {
                sound.0.lock().unwrap().render(&mut out);
            }
            out.iter().fold(0f32, |a, x| a.max(x.abs()))
        };
        for (g, group) in [Group::Music, Group::Sfx, Group::Voices, Group::Ambience].into_iter().enumerate() {
            let full = peak(group, [10; 5]);
            assert!(full > 0.01, "{group:?} sounds");
            for zero in 0..5 {
                let mut v = [10; 5];
                v[zero] = 0;
                let p = peak(group, v);
                assert_eq!(p == 0.0, zero == 0 || zero == g + 1, "{group:?} with slider {zero} at 0: peak {p}");
                if p != 0.0 {
                    assert_eq!(p, full);
                }
            }
            let half = peak(group, [5, 10, 10, 10, 10]);
            assert!(half > full * 0.4 && half < full * 0.6, "{group:?} at half master: {half} of {full}");
        }
        assert_eq!(Volumes::parse(&Volumes([3, 0, 10, 7, 4]).text()), Volumes([3, 0, 10, 7, 4]));
        assert_eq!(Volumes::parse("music_volume = 99\nbogus = 1\n"), Volumes([10, 10, 10, 10, 5]));
        // a settings.txt from before the ambience slider: ambience at its default
        assert_eq!(Volumes::parse("master_volume = 6\nvoice_volume = 2\n"), Volumes([6, 5, 10, 2, 5]));
        assert_eq!(Group::of(1), Group::Voices);
        assert_eq!(Group::of(0x16), Group::Voices);
        assert_eq!(Group::of(6), Group::Sfx);
        assert_eq!(Group::of(8), Group::Music);
        let court = |program| sound::Play { slot: 0, program, key: 0, volume: 0x80, speed: 1.0 };
        assert_eq!((Group::of_play(&court(7)), Group::of_play(&court(2))), (Group::Ambience, Group::Sfx));
        assert_eq!(Group::of_play(&sound::Play { slot: 6, ..court(7) }), Group::Sfx, "the gallery's program 7 is the crowd");
    }

    /// B836: court 2's flyover engine (program 7, key 30) is heard under the Sound Effects slider: started at its
    /// start volume from its bearing, it sounds and keeps sounding (Ambience at 0); re-levelled to 0 (out past ±550)
    /// it goes quiet, and back up it sounds again.
    #[test]
    fn flyover_engine_is_heard() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        let court = court_bank(&mut iso, 2).0.unwrap();
        let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
        let engine = sound::Play { slot: 0, program: 7, key: 30, volume: 77, speed: 1.0 };
        // program 7 is the court's ambience, but the flyover plays its engine under Sound Effects (user 2026-12-02)
        assert_eq!(Group::of_play(&engine), Group::Ambience);
        let id = sound.play_toward_as(&court, engine, 0, Group::Sfx);
        assert_ne!(id, 0, "the court bank has the engine's sequence");
        assert_eq!(sound.0.lock().unwrap().vol.groups.get(&id), Some(&Group::Sfx));
        // the Ambience slider all the way down doesn't silence it
        sound.set_volumes(Volumes([10, 5, 10, 10, 0]));
        // the loudest sample over `frames` frames
        let peak = |frames: usize| {
            let mut out = Vec::new();
            for _ in 0..frames {
                sound.0.lock().unwrap().render(&mut out);
            }
            out.iter().fold(0f32, |a, x| a.max(x.abs()))
        };
        let start = peak(60);
        assert!(start > 0.01, "engine at its start volume: peak {start}");
        // as the flyover re-levels it each tick: overhead, then gone past ±550, then back
        sound.turn(id, 127, 180);
        let overhead = peak(60);
        assert!(overhead > start && sound.playing(id), "overhead {overhead} vs start {start}");
        sound.turn(id, 0, 180);
        peak(30);
        assert!(peak(30) < 0.001 && sound.playing(id));
        sound.turn(id, 100, 90);
        assert!(peak(60) > 0.01);
    }

    /// B846: paused mid-flyover, the plane's engine (re-panned each tick, never re-pitched) stops where it is,
    /// silent, and the pause closing gives it its pitch back: the flyover's next re-level is heard again.
    #[test]
    fn engine_goes_on_after_a_pause() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let court = court_bank(&mut iso, 2).0.unwrap();
        let engine = sound::Play { slot: 0, program: 7, key: 30, volume: 77, speed: 1.0 };
        sound.begin_match();
        let id = sound.play_toward(&court, engine, 0);
        // the largest step between neighbouring samples of one side
        let render = |frames: usize| {
            let mut out = Vec::new();
            for _ in 0..frames {
                sound.0.lock().unwrap().render(&mut out);
            }
            out.windows(3).map(|w| (w[2] - w[0]).abs()).fold(0f32, f32::max)
        };
        let pitches = || sound.0.lock().unwrap().voices.iter().filter(|v| v.2 == id).map(|v| v.0.pitch).collect::<Vec<_>>();
        sound.turn(id, 127, 180);
        assert!(render(60) > 0.01, "the engine sounds");
        let before = pitches();
        assert!(!before.is_empty() && before.iter().all(|&p| p > 0));
        sound.hold(true);
        sound.hold_followed();
        sound.turn(id, 127, 180);
        let held = render(120);
        assert!(held < 1e-4 && sound.playing(id), "held: steps of {held}");
        assert!(pitches().iter().all(|&p| p == 0), "held at pitch 0");
        sound.hold(false);
        assert_eq!(pitches(), before, "its pitch given back");
        sound.turn(id, 127, 180);
        assert!(render(20) > 0.01, "the engine goes on");
    }

    /// B846: a play stilled twice in one pause (both pause paths) gets back its play speed from before the first.
    #[test]
    fn unstill_gives_back_the_first_pitch() {
        let sound = Sound::bare();
        sound.begin_match();
        let id = sound.endless();
        let scale = || sound.0.lock().unwrap().playing.iter().find(|q| q.id == id).map(|q| q.scale);
        let was = scale();
        sound.0.lock().unwrap().follow(id);
        sound.hold(true);
        sound.hold_followed();
        sound.hold_followed();
        assert_eq!(scale(), Some(0));
        sound.hold(false);
        assert_eq!(scale(), was);
    }
    /// The first system sound renders: the voice keys on, sounds, and ends.
    #[test]
    fn plays_a_system_sound() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let bank = Arc::new(SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").unwrap());
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        sound.play(&bank, 0, 0, Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() }, 0x1000);
        let mut out = Vec::new();
        let mut m = sound.0.lock().unwrap();
        for _ in 0..600 {
            m.render(&mut out);
        }
        let loud = out.iter().fold(0f32, |a, x| a.max(x.abs()));
        eprintln!("peak {loud}, voices left {}", m.voices.len());
        assert!(loud > 0.01 && m.voices.is_empty() && m.playing.is_empty());
    }

    /// B677: once the output device comes back, the sounds started while nothing pulled the mix go instead of all
    /// keying on at once; a paused match's sounds wait for the match and the music goes on.
    #[test]
    fn a_reopened_device_drops_the_sounds_queued_while_it_was_gone() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let bank = Arc::new(SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").unwrap());
        let (bgm, mid) = SoundBank::music(&mut iso, "Court", "bgmg_01").unwrap();
        let bgm = Arc::new(bgm);
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let level = Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() };
        sound.music(&bgm, &mid, 55);
        sound.begin_match();
        let held = sound.play(&bank, 0, 0, level, 0x1000);
        sound.hold(true);
        let queued: Vec<u64> = (0..20).map(|_| sound.play(&bank, 0, 0, level, 0x1000)).collect();
        sound.drop_queued();
        assert!(queued.iter().all(|&id| !sound.playing(id)) && sound.playing(held));
        assert!(sound.music_of(&bgm));
        sound.hold(false);
        let mut out = Vec::new();
        for _ in 0..10 {
            out.extend(sound.render_frame());
        }
        assert!(out.iter().any(|x| x.abs() > 0.01), "the held sound and the music play on");
    }

    /// B203: mashing a menu cue (every frame, as a held direction's repeat or fast presses) peaks no louder than
    /// one press: each cue cuts the one before.
    #[test]
    fn menu_cues_do_not_stack() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let bank = Arc::new(SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").unwrap());
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let peak = |presses: usize, every: usize| {
            let mut out = Vec::new();
            for f in 0..120 {
                if f % every == 0 && f / every < presses {
                    sound.play_menu(&bank, 0);
                }
                sound.0.lock().unwrap().render(&mut out);
            }
            assert!(sound.0.lock().unwrap().voices.len() <= 2);
            out.iter().fold(0f32, |a, x| a.max(x.abs()))
        };
        let one = peak(1, 1);
        for every in [1, 2, 4, 6] {
            let mashed = peak(usize::MAX, every);
            eprintln!("one {one}, every {every} frames {mashed}");
            assert!(mashed <= one * 1.01, "every {every}: {mashed} > {one}");
        }
    }

    /// B307: a cursor move right after a select lets the select cue play out under it; a select cuts both.
    #[test]
    fn cursor_move_keeps_select() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let bank = Arc::new(SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd").unwrap());
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let mut out = Vec::new();
        let select = sound.play_menu(&bank, 2);
        sound.0.lock().unwrap().render(&mut out);
        assert!(sound.playing(select));
        let mut moves = Vec::new();
        for _ in 0..3 {
            moves.push(sound.play_menu(&bank, 0));
            sound.0.lock().unwrap().render(&mut out);
            assert!(sound.playing(select), "a cursor move cut the select cue");
        }
        assert!(moves[..2].iter().all(|&id| !sound.playing(id)), "cursor moves stacked");
        let back = sound.play_menu(&bank, 1);
        assert!(!sound.playing(select) && !sound.playing(moves[2]) && sound.playing(back));
    }

    /// A mod's `voice/<program>_<key>.wav` takes load (stereo 22.05 kHz → mono), play at the sequence's full
    /// level and end; a key past the takes wraps round them; a program without wavs is silent, or the donor's.
    #[test]
    fn plays_mod_wavs() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("hst-wav-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let samples: Vec<u8> = (0..2205).flat_map(|i| { let x = ((i as f32 * 0.3).sin() * 16000.0) as i16; [x, x] }).flat_map(i16::to_le_bytes).collect();
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend([16u32.to_le_bytes(), [1, 0, 2, 0], 22050u32.to_le_bytes(), (22050u32 * 4).to_le_bytes(), [4, 0, 16, 0]].concat());
        wav.extend(b"data");
        wav.extend((samples.len() as u32).to_le_bytes());
        wav.extend(&samples);
        for f in ["1_0.wav", "1_1.wav", "3_0.wav"] {
            std::fs::write(dir.join(f), &wav).unwrap();
        }
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();
        let bank = Arc::new(SoundBank::wavs(&dir).unwrap());
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!((bank.wav[&1].len(), bank.wav[&3].len(), bank.wav[&1][0].0.len(), bank.wav[&1][0].1), (2, 1, 2205, 22050));
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        assert_eq!(sound.play(&bank, 2, 0, Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() }, 0x1000), 0);
        let id = sound.play(&bank, 1, 7, Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() }, 0x1000);
        let mut out = Vec::new();
        let mut frames = 0;
        while sound.playing(id) && frames < 60 {
            sound.0.lock().unwrap().render(&mut out);
            frames += 1;
        }
        let peak = out.iter().fold(0f32, |a, x| a.max(x.abs()));
        eprintln!("wav peak {peak}, {frames} frames");
        assert!(frames == 6 && peak > 0.1 && peak < 1.0);
        // with the donor's disc bank beside the wavs (`mod_match::apply`), a program the mod lacks plays the disc's
        let disc = voice_bank(&mut iso, 0, 2, 1, false).unwrap();
        let both = Arc::new(SoundBank { hd: disc.hd, bd: disc.bd, wav: bank.wav.clone(), takes: Default::default(), stream: None, language: Default::default() });
        assert_ne!(sound.play(&both, 2, 0, Level { seq: [127; 2], bank: 127, pan: [0x40; 3], ..default() }, 0x1000), 0);
    }

    /// Each of character 0's disc voice takes that keys on at once at full velocity and tone volume, written out as
    /// a mono wav at the rate its voice plays it, sounds sample for sample like the disc take through `Sound::play`:
    /// as recorded, at a slower play speed, and stopped part-way (the release).
    #[test]
    fn wav_from_a_disc_take_plays_like_it() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let disc = Arc::new(voice_bank(&mut iso, 0, 2, 1, false).unwrap());
        let b = Bank::parse(&disc.hd).unwrap();
        let mix = mix(&mut iso);
        let dir = std::env::temp_dir().join(format!("hst-take-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut takes = Vec::new();
        for (p, k) in (0..16).flat_map(|p| (0..8).map(move |k| (p, k))) {
            let Some(&[e]) = b.key_ons(p, k).as_deref() else { continue };
            let t = b.tone(e.set as usize, e.note).unwrap();
            if e.frame != 0 || e.velocity != 127 || t.volume() != 127 || b.set_volume(e.set as usize) != Some(127) {
                continue;
            }
            assert_eq!((t.adsr(), t.centre(), t.pan()), (VOICE_TONE.adsr(), true, 64));
            let word = (t.root() as u32) << 24 | (e.note as u32) << 16 | (t.fine() as u8 as u32) << 8 | 0x40;
            let pitch = snd::pitch(&mix.pitch, word, 0x0100_1000) as u32;
            let rate = (pitch * 48_000 + 2048) / 4096;
            assert_eq!(wav_pitch(rate, 0x1000) as u32, pitch);
            let pcm = snd::adpcm(&disc.bd, t.sample());
            let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
            wav.extend([16u32.to_le_bytes(), [1, 0, 1, 0], rate.to_le_bytes(), (rate * 2).to_le_bytes(), [2, 0, 16, 0]].concat());
            wav.extend(b"data");
            wav.extend((pcm.len() as u32 * 2).to_le_bytes());
            wav.extend(pcm.iter().flat_map(|x| x.to_le_bytes()));
            std::fs::write(dir.join(format!("{p}_{}.wav", takes.len())), &wav).unwrap();
            takes.push((p, k, takes.len()));
        }
        let mods = Arc::new(SoundBank::wavs(&dir).unwrap());
        std::fs::remove_dir_all(&dir).ok();
        eprintln!("{} takes", takes.len());
        assert!(takes.len() >= 5);
        let level = Level { seq: [100, 60], bank: 127, pan: [0x40; 3], ..default() };
        let run = |bank: &Arc<SoundBank>, p, k, scale, stop: u32| {
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&mix))));
            let id = sound.play(bank, p, k, level, scale);
            let mut out = Vec::new();
            for f in 0..600 {
                if f == stop {
                    sound.stop(id);
                }
                sound.0.lock().unwrap().render(&mut out);
            }
            assert!(!sound.playing(id));
            out
        };
        for &(p, k, w) in &takes {
            // a key wraps round the program's takes: find this take's index among program p's
            let wk = takes.iter().filter(|t| t.0 == p && t.2 < w).count();
            for (scale, stop) in [(0x1000, u32::MAX), (0x0c00, u32::MAX), (0x1000, 10)] {
                let (a, b) = (run(&disc, p, k, scale, stop), run(&mods, p, wk, scale, stop));
                assert!(a.iter().any(|&x| x != 0.0));
                assert!(a == b, "take {p}/{k} at {scale:#x}, stop {stop}: first difference at {:?}", a.iter().zip(&b).position(|(x, y)| x != y));
            }
        }
    }

    /// B111: a held match sound stands still (no key-ons, no samples) and goes on where it was when released;
    /// sounds from before the match aren't held.
    #[test]
    fn holds_match_sounds() {
        let sound = Sound::bare();
        let before = sound.endless();
        sound.begin_match();
        let in_match = sound.endless();
        let frames = || sound.0.lock().unwrap().playing.iter().map(|p| p.frame).collect::<Vec<_>>();
        let render = || sound.0.lock().unwrap().render(&mut Vec::new());
        render();
        sound.hold(true);
        render();
        assert_eq!(frames(), [2, 1]);
        sound.hold(false);
        render();
        assert_eq!(frames(), [3, 2]);
        assert!(sound.playing(before) && sound.playing(in_match));
    }

    /// B77: paused mid-flight, the lob's whistle (re-levelled every frame) stops where it is, silent, until the match's
    /// next update after the pause; its voice isn't released.
    #[test]
    fn pause_holds_the_whistle() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let bank = court_bank(&mut iso, 10).0.unwrap();
        let at = [1.0, 2.0, 5.0];
        let id = sound.play_at(&bank, sound::FLIGHT, at);
        // the largest step between neighbouring samples of one side
        let render = |frames: usize| {
            let mut out = Vec::new();
            for _ in 0..frames {
                sound.0.lock().unwrap().render(&mut out);
            }
            out.windows(3).map(|w| (w[2] - w[0]).abs()).fold(0f32, f32::max)
        };
        render(2);
        sound.update(id, sound::FLIGHT, at);
        assert!(render(20) > 0.01, "the whistle sounds");
        sound.hold_followed();
        let held = render(240);
        assert!(held < 1e-4 && sound.playing(id), "held: steps of {held}");
        sound.update(id, sound::FLIGHT, at);
        assert!(render(20) > 0.01, "the whistle goes on");
    }

    /// N3c7: the whistle's tail after the bounce is the game's. At the bounce the game keys its voice off (ring cmd 2
    /// word 8 in `hits_s05.bin`, all five whistles), keyed on with ADSR 0xa5ff/0x9fed: a held sustain at full level,
    /// then an exponential release at shift 13, which the SPU2 takes 0.93 s (56 frames) to silence, −20 dB after 0.65 s.
    #[test]
    fn whistle_rings_out_as_the_game_releases_it() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound(Arc::new(Mutex::new(mix(&mut iso))));
        let bank = court_bank(&mut iso, 10).0.unwrap();
        let id = sound.play_at(&bank, sound::FLIGHT, [1.0, 2.0, 5.0]);
        let render = || sound.0.lock().unwrap().render(&mut Vec::new());
        let voice = || sound.0.lock().unwrap().voices.iter().find(|v| v.2 == id).map(|v| (v.0.adsr, v.0.phase, v.0.level));
        (0..30).for_each(|_| render());
        assert_eq!(voice(), Some(((0xa5ff, 0x9fed), 3, 0x7fff)), "keyed as the game keys it, held at full level");
        sound.stop(id);
        let mut tail = Vec::new();
        while let Some((_, phase, level)) = voice() {
            assert_eq!(phase, 4, "released");
            render();
            tail.push(level);
        }
        assert_eq!(tail.len(), 56, "silent after 0.93 s");
        assert!(tail[38] > 0x7fff / 10 && tail[40] < 0x7fff / 10, "−20 dB after 0.65 s: {tail:x?}");
    }

    /// A RIFF PCM16 wav of `frames` (interleaved).
    fn wav(frames: &[[i16; 2]], rate: u32) -> Vec<u8> {
        let data: Vec<u8> = frames.iter().flatten().flat_map(|s| s.to_le_bytes()).collect();
        let mut w = b"RIFF".to_vec();
        w.extend((36 + data.len() as u32).to_le_bytes());
        w.extend(b"WAVEfmt ");
        w.extend(16u32.to_le_bytes());
        w.extend([1u16, 2].iter().flat_map(|x| x.to_le_bytes()));
        w.extend(rate.to_le_bytes());
        w.extend((rate * 4).to_le_bytes());
        w.extend([4u16, 16].iter().flat_map(|x| x.to_le_bytes()));
        w.extend(b"data");
        w.extend((data.len() as u32).to_le_bytes());
        w.extend(data);
        w
    }

    /// M8f6: a court mod's BGM plays through `Sound::music` as a stream at the disc BGMs' loudness, round its loop
    /// (frames past the loop's end never sound), follows `music_volume` and the music volume group, and stops with
    /// `stop_music`; an ambience layer plays until `stop`, and is held with the match's other sounds.
    #[test]
    fn a_court_mod_stream_loops_at_the_bgm_loudness() {
        // 0.5 s at 48 kHz: a square wave in the loop [4800, 19200), full scale after it
        let frames: Vec<[i16; 2]> = (0..24_000).map(|i| if i >= 19_200 { [i16::MAX; 2] } else if (i / 50) % 2 == 0 { [8000, -8000] } else { [-8000, 8000] }).collect();
        let track = Arc::new(Track::read(&wav(&frames, 48_000), [4800, 19_200], Track::BGM_RMS).unwrap());
        assert_eq!((track.channels, track.rate, track.at), (2, 48_000, [4800, 19_200]));
        let bank = Arc::new(SoundBank { hd: Vec::new(), bd: Vec::new(), wav: Default::default(), takes: Default::default(), stream: Some(track.clone()), language: Default::default() });
        let mix = Mix { pitch: Vec::new(), pan: Vec::new(), gain: Vec::new(), stereo: Default::default(), bank_volumes: Vec::new(), voices: Vec::new(), playing: Vec::new(), music: None, ids: 0, tags: Tags::default(), followed: Vec::new(), vol: Vol::default(), menu: [0; 2], loops: Vec::new(), emotes: [0; 4] };
        let sound = Sound(Arc::new(Mutex::new(mix)));
        let render = |n: usize| {
            let mut out = Vec::new();
            for _ in 0..n {
                sound.0.lock().unwrap().render(&mut out);
            }
            out
        };
        let rms = |o: &[f32]| (o.iter().map(|x| x * x).sum::<f32>() / o.len().max(1) as f32).sqrt();
        sound.music(&bank, &[], 55);
        assert!(sound.music_of(&bank));
        // 2 s: four times round the loop, never the full-scale tail
        let out = render(120);
        assert!((rms(&out) - Track::BGM_RMS).abs() < 0.005, "rms {}", rms(&out));
        assert!(out.iter().all(|x| x.abs() < 0.2));
        sound.music_volume(0);
        assert!(rms(&render(10)) < 1e-4);
        sound.music_volume(55);
        sound.set_volumes(Volumes([10, 0, 10, 10, 10]));
        assert!(rms(&render(10)) < 1e-4, "the music volume group");
        sound.set_volumes(Volumes([10; 5]));
        sound.stop_music();
        assert!(rms(&render(10)) < 1e-4);
        let id = sound.play_loop(&track, Group::Ambience, 1.0);
        assert!(sound.playing(id) && rms(&render(10)) > 0.05);
        sound.set_volumes(Volumes([10, 10, 10, 10, 0]));
        assert!(rms(&render(10)) < 1e-4, "the ambience volume group");
        sound.set_volumes(Volumes([10; 5]));
        sound.stop(id);
        assert!(!sound.playing(id) && rms(&render(10)) < 1e-4);
    }

    /// B1054: a court mod's `sound/bgm.ogg` (Ogg Vorbis) reads as a stream like a wav does: a 0.5 s stereo 440 Hz
    /// tone at 22.05 kHz, levelled to the disc BGMs' loudness, its loop clamped to the file.
    #[test]
    fn a_court_mod_ogg_reads_as_a_stream() {
        let ogg = include_bytes!("../tests/data/tone.ogg");
        let track = Track::read(ogg, [0, 0], Track::BGM_RMS).expect("an Ogg Vorbis BGM reads");
        assert_eq!((track.channels, track.rate), (2, 22_050));
        assert_eq!(track.at, [0, 11_025], "to the stream's true end, not its padded last packet");
        let rms = (track.pcm.iter().map(|&x| (x as f32 / 32768.0).powi(2)).sum::<f32>() / track.pcm.len() as f32).sqrt();
        assert!(rms > 0.04, "the tone sounds (an eighth of full scale): rms {rms}");
        assert!(Track::read(b"OggS but not really", [0, 0], Track::BGM_RMS).is_none());
    }

    /// The loudness `Track::BGM_RMS` levels a court mod's BGM to: each disc court BGM's RMS over its first 20 s at the
    /// match's level 55. Slow (eleven sequences played): `tools/check.sh -p hst court_bgm_loudness -- --ignored
    /// --nocapture` after touching the music mix.
    #[test]
    #[ignore]
    fn court_bgm_loudness() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        let mut all = Vec::new();
        for n in 1..=11 {
            let (bank, mid) = SoundBank::music(&mut iso, "Court", &format!("bgmg_{n:02}")).unwrap();
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
            sound.music(&Arc::new(bank), &mid, 55);
            let mut out = Vec::new();
            for _ in 0..1200 {
                sound.0.lock().unwrap().render(&mut out);
            }
            let rms = (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt();
            eprintln!("bgmg_{n:02}: rms {rms:.4}");
            all.push(rms);
        }
        let (lo, hi) = all.iter().fold((f32::MAX, 0f32), |(l, h), &r| (l.min(r), h.max(r)));
        assert!((lo..=hi).contains(&Track::BGM_RMS), "{lo}..{hi}");
    }

    /// M111: `Track::AMBIENCE_RMS`, the loudness a court mod's ambience is levelled to, is a stock court's: court 2's
    /// surf (program 7 key 25, its four loops at their spawn volumes 43, 32, 32, 43) over 10 s from each set of
    /// bearings its sweep passes through, and well under the BGM's.
    #[test]
    fn court_ambience_loudness() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let base = mix(&mut iso);
        let bank = court_bank(&mut iso, 2).0.unwrap();
        let mut all = Vec::new();
        for angles in [[0; 4], [90, 135, 225, 270], [45, 135, 225, 315]] {
            let sound = Sound(Arc::new(Mutex::new(mix_clone(&base))));
            for (volume, angle) in [43, 32, 32, 43].into_iter().zip(angles) {
                sound.play_toward(&bank, sound::Play { slot: 0, program: 7, key: 25, volume, speed: 1.0 }, angle);
            }
            let mut out = Vec::new();
            for _ in 0..600 {
                sound.0.lock().unwrap().render(&mut out);
            }
            all.push((out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt());
        }
        let (lo, hi) = all.iter().fold((f32::MAX, 0f32), |(l, h), &r| (l.min(r), h.max(r)));
        assert!((lo..=hi).contains(&Track::AMBIENCE_RMS), "{lo}..{hi}");
        const { assert!(Track::AMBIENCE_RMS < Track::BGM_RMS / 3.0) };
    }

    /// P0b4c: umpire 4 a's clips as the match times them (`centre_frames`), the lengths behind the slot-5 voice
    /// checks: her next word came clip + `VOICE_LAG` ticks after each of love, 15, 30, 40 and "game"; the fault and
    /// out-after-net sprites settled on clip + `VOICE_LAG` (hst-sim's `match_s05_post_point`), the match-over phase
    /// came clip + `VOICE_LAG` − 1 after the match call (`match_s05_match_over`).
    #[test]
    fn call_clips() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return;
        };
        let sound = Sound::test(&mut iso);
        let bank = Arc::new(umpire_bank(&mut iso, 4, 0).unwrap());
        let frames = |program, key| sound.centre_frames(&bank, sound::Play { slot: 5, program, key, volume: 0x80, speed: 1.0 });
        let words = [(0, 0), (0, 1), (0, 2), (0, 3), (2, 1)].map(|(p, k)| frames(p, k));
        assert_eq!(words, [40, 45, 37, 40, 33]);
        // fault, out after net, match
        assert_eq!([frames(1, 1), frames(1, 4), frames(2, 4)], [39, 32, 58]);
    }

    fn mix_clone(m: &Mix) -> Mix {
        Mix { pitch: m.pitch.clone(), pan: m.pan.clone(), gain: m.gain.clone(), stereo: m.stereo.clone(), bank_volumes: m.bank_volumes.clone(), voices: Vec::new(), playing: Vec::new(), music: None, ids: 0, tags: Tags::default(), followed: Vec::new(), vol: Vol::default(), menu: [0; 2], loops: Vec::new(), emotes: [0; 4] }
    }
}
