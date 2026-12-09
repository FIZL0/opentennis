//! F107: Settings → Gameplay → Instant Replays and Replays per Point, so players can't ask for the same replay over
//! and over. Instant Replays: On (the game's own: its replays, and □ asks for one), Asked Only (□ only, the game shows
//! none by itself), Off (none at all). Replays per Point: how many times □ may replay the same point (1, 2, 3, or
//! Unlimited; 1 by default). The match reads them from its flags (`--replays`, `--replays-per-point`), as the menu or
//! the lobby gave them; online the host's Instant Replays reaches every machine (`Room::replays`) and □ replays a
//! point at most once whatever the setting (`play::instant_replay`).

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// Instant Replays' choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Replays {
    /// The game's own replays, and □ asks for one.
    #[default]
    On,
    /// Only those □ asks for.
    Asked,
    /// None.
    Off,
}

impl Replays {
    pub const ALL: [Replays; 3] = [Replays::On, Replays::Asked, Replays::Off];

    /// The wire's byte (`Room::replays`; 0 On).
    pub fn byte(self) -> u8 {
        self as u8
    }

    /// From the wire's byte (On for anything unknown).
    pub fn from_byte(b: u8) -> Self {
        Self::ALL.get(b as usize).copied().unwrap_or_default()
    }

    /// The word in settings.txt and in the flags.
    pub fn word(self) -> &'static str {
        match self {
            Replays::On => "on",
            Replays::Asked => "asked",
            Replays::Off => "off",
        }
    }

    fn from_word(w: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.word() == w.trim().to_ascii_lowercase())
    }

    /// The row's word.
    pub fn name(self) -> &'static str {
        match self {
            Replays::On => "On",
            Replays::Asked => "Asked Only",
            Replays::Off => "Off",
        }
    }
}

/// Replays per Point's choices, Unlimited (0) last.
pub const PER_POINT: [u8; 4] = [1, 2, 3, 0];
/// Replays per Point's default.
pub const DEFAULT_PER_POINT: u8 = 1;

/// A match's replay rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, bevy::prelude::Resource)]
pub struct Choice {
    pub replays: Replays,
    /// How many times □ may replay one point; 0 Unlimited.
    pub per_point: u8,
}

impl Default for Choice {
    fn default() -> Self {
        Choice { replays: Replays::On, per_point: DEFAULT_PER_POINT }
    }
}

/// Replays per Point's word for `n`.
pub fn per_point_name(n: u8) -> String {
    if n == 0 { "Unlimited".into() } else { n.to_string() }
}

fn valid_per_point(n: u8) -> u8 {
    if PER_POINT.contains(&n) { n } else { DEFAULT_PER_POINT }
}

/// The saved choice (the menus', and the lobby this app hosts).
static CHOSEN: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(DEFAULT_PER_POINT)];
/// The running (or next) match's, set from its flags each time they are read.
static MATCH: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(DEFAULT_PER_POINT)];

fn load(a: &[AtomicU8; 2]) -> Choice {
    Choice { replays: Replays::from_byte(a[0].load(Relaxed)), per_point: valid_per_point(a[1].load(Relaxed)) }
}

fn store(a: &[AtomicU8; 2], c: Choice) {
    a[0].store(c.replays.byte(), Relaxed);
    a[1].store(valid_per_point(c.per_point), Relaxed);
}

/// The setting.
pub fn chosen() -> Choice {
    load(&CHOSEN)
}

/// Settings picks `c`.
pub fn choose(c: Choice) {
    store(&CHOSEN, c);
}

/// The match being started or played: what its flags said (the defaults without them).
pub fn current() -> Choice {
    load(&MATCH)
}

/// A match's flags were read.
pub fn set_current(c: Choice) {
    store(&MATCH, c);
}

/// The flags that start a match with `c` (none at the defaults, so a default match's flags are the ones it always had).
pub fn flags(c: Choice) -> Vec<String> {
    let mut a = Vec::new();
    if c.replays != Replays::On {
        a.extend(["--replays".into(), c.replays.word().into()]);
    }
    if valid_per_point(c.per_point) != DEFAULT_PER_POINT {
        a.extend(["--replays-per-point".into(), per_point_word(c.per_point)]);
    }
    a
}

fn per_point_word(n: u8) -> String {
    if n == 0 { "unlimited".into() } else { n.to_string() }
}

fn parse_per_point(v: &str) -> Option<u8> {
    let v = v.trim().to_ascii_lowercase();
    if v == "unlimited" { Some(0) } else { v.parse().ok().filter(|n| PER_POINT.contains(n)) }
}

/// One flag of a match's (`flag`, its value): folded into `c` when it is one of ours; false otherwise.
pub fn read_flag(c: &mut Choice, flag: &str, value: Option<&str>) -> bool {
    match flag {
        "--replays" => c.replays = value.and_then(Replays::from_word).unwrap_or_default(),
        "--replays-per-point" => c.per_point = value.and_then(parse_per_point).unwrap_or(DEFAULT_PER_POINT),
        _ => return false,
    }
    true
}

/// The settings.txt lines.
pub fn setting_lines(c: Choice) -> String {
    format!("instant_replays = {}\nreplays_per_point = {}\n", c.replays.word(), per_point_word(c.per_point))
}

/// The choice a settings.txt holds (its last lines), else the defaults.
pub fn parse_setting(text: &str) -> Choice {
    let last = |key: &str| text.lines().rev().filter_map(|l| l.split('#').next()?.split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string());
    Choice {
        replays: last("instant_replays").and_then(|v| Replays::from_word(&v)).unwrap_or_default(),
        per_point: last("replays_per_point").and_then(|v| parse_per_point(&v)).unwrap_or(DEFAULT_PER_POINT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_no_flags_and_choices_round_trip() {
        assert!(flags(Choice::default()).is_empty());
        for r in Replays::ALL {
            for n in PER_POINT {
                let c = Choice { replays: r, per_point: n };
                assert_eq!(parse_setting(&setting_lines(c)), c);
                let f = flags(c);
                let mut back = Choice::default();
                for p in f.chunks(2) {
                    assert!(read_flag(&mut back, &p[0], p.get(1).map(String::as_str)));
                }
                assert_eq!(back, c);
                assert_eq!(Replays::from_byte(r.byte()), r);
            }
        }
        assert_eq!(parse_setting("replays_per_point = 9\ninstant_replays = maybe\n"), Choice::default());
    }
}
