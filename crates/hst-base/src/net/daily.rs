//! F41: the Daily challenge's online leaderboard. There is no server of ours behind it: like the lobby board's slots,
//! each day has [`SLOTS`] signed records on the pkarr relays (and through them the DHT), under keys anyone can derive
//! from the day, so every player reads and writes the same ones. A player's entry always goes in the same slot (its
//! id picks it), replacing their own older one; a full slot keeps its best entries.
//!
//! The day is the US Eastern date (F97: it rolls over at 12:00 AM in New York, EST or EDT), so two machines anywhere
//! read the same board and play the same challenge.
//!
//! F58: each day has two boards, Singles and Doubles, on records of their own: a doubles run's entry (one with a
//! partner: a local Doubles daily's or a Team up lobby's) goes on the Doubles board.
//!
//! F59: an entry names a mod character by its id ([`CharId`]) beside a disc character's number, which stays for games
//! from before (they read the slot whole, and would otherwise drop it on their next write).

use serde::{Deserialize, Serialize};

/// Records per day: the browser reads every one through the pkarr relay, which answers about 10 at once.
pub const SLOTS: usize = 8;
/// A slot's text at most: a DHT item holds 1000 bytes, the DNS packet around it takes some.
const SLOT_BYTES: usize = 900;
/// F43: a Team up lobby playing the day's tiers as a doubles run (`Room::team`, beside `TEAM_GAUNTLET` and
/// `TEAM_CHALLENGE`).
pub const TEAM_DAILY: u8 = 3;
/// A slot written longer ago than this is written again by the next player who reads it (DHT items fade in hours).
const REFRESH_MICROS: i64 = 45 * 60 * 1_000_000;

/// One player's finished run on the board.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Their name, as their lobby seats show it.
    #[serde(rename = "n")]
    pub name: String,
    /// This player's own id (random, kept by their game), so a second run replaces the first.
    #[serde(rename = "i")]
    pub id: String,
    /// The character they played.
    #[serde(rename = "c")]
    pub character: u8,
    /// F43: a team's entry: the teammate's character (the name holds both players').
    #[serde(rename = "p", default, skip_serializing_if = "Option::is_none")]
    pub partner: Option<u8>,
    /// F58: the players' characters as the board shows them, when one is a mod character (the numbers above are
    /// only disc characters'); `None`: the numbers' names.
    #[serde(rename = "w", default, skip_serializing_if = "Option::is_none")]
    pub names: Option<String>,
    /// F59: the player's and the partner's mod character ids, when they played one (`character` / `partner` then hold
    /// a disc character's number as a stand-in, so a game from before reads the slot whole). Absent in older entries.
    #[serde(rename = "k", default, skip_serializing_if = "Option::is_none")]
    pub mod_id: Option<String>,
    #[serde(rename = "q", default, skip_serializing_if = "Option::is_none")]
    pub partner_mod: Option<String>,
    /// Tiers cleared.
    #[serde(rename = "t")]
    pub tiers: u8,
    /// Games won and lost over the run.
    #[serde(rename = "g")]
    pub games: [u16; 2],
    /// Their average Match Rating over the run's matches, when the matches had one.
    #[serde(rename = "r", default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u16>,
}

/// F59: a character as a board entry names it: a disc character by its number, or a mod character by its id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CharId {
    Disc(u8),
    Mod(String),
}

impl Entry {
    /// F113: the tag of the account the entry was signed under (`#` and the account ID's start), if any (a board
    /// read drops entries whose signature doesn't hold).
    pub fn account_tag(&self) -> Option<String> {
        super::account::account_of(&self.id).map(super::account::tag)
    }

    /// F59: the character the player played.
    pub fn char_id(&self) -> CharId {
        self.mod_id.clone().map_or(CharId::Disc(self.character), CharId::Mod)
    }

    /// F59: the partner's character, on a team's entry.
    pub fn partner_id(&self) -> Option<CharId> {
        self.partner_mod.clone().map(CharId::Mod).or(self.partner.map(CharId::Disc))
    }

    /// F59: `who` (and the partner `mate`, on a team's entry) on the entry: a mod character by its id, its number a disc
    /// character's stand-in (the first).
    pub fn set_chars(&mut self, who: CharId, mate: Option<CharId>) {
        let split = |c: CharId| match c {
            CharId::Disc(n) => (n, None),
            CharId::Mod(id) => (0, Some(id)),
        };
        (self.character, self.mod_id) = split(who);
        match mate.map(split) {
            Some((n, id)) => (self.partner, self.partner_mod) = (Some(n), id),
            None => (self.partner, self.partner_mod) = (None, None),
        }
    }

    /// Its place's order: furthest first, then the better game difference, more games won, the better rating.
    fn order(&self) -> impl Ord + '_ {
        let diff = self.games[0] as i32 - self.games[1] as i32;
        (std::cmp::Reverse((self.tiers, diff, self.games[0], self.rating.unwrap_or(0))), &self.name, &self.id)
    }
}

/// The board in its order, one entry per player (their best).
pub fn ranked(mut v: Vec<Entry>) -> Vec<Entry> {
    v.sort_by(|a, b| a.order().cmp(&b.order()));
    let mut seen = std::collections::HashSet::new();
    v.retain(|e| seen.insert(super::account::player(&e.id).to_string()));
    v
}

/// The slot a player's entry goes in.
pub fn slot_of(id: &str) -> usize {
    // F113: an account's signature (the id's end) moves nothing
    let id = super::account::player(id);
    (id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)) % SLOTS as u64) as usize
}

/// A slot's entries with `e` in: its player's better run kept, the slot's best that fit in a record.
pub fn merged(slot: Vec<Entry>, e: Entry) -> Vec<Entry> {
    let mut v = ranked(slot.into_iter().chain([e]).collect());
    while v.len() > 1 && slot_text(&v).len() > SLOT_BYTES {
        v.pop();
    }
    v
}

fn slot_text(v: &[Entry]) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

/// Day `day`'s (YYYYMMDD) slot `i`'s record name on the Singles board, or (`doubles`, F58) the Doubles board (a short
/// code's key seed: 15 characters at most); the tests' own.
fn record(day: &str, i: usize, doubles: bool) -> String {
    format!("{}{}{day}{i}", if cfg!(test) { "t" } else { "" }, if doubles { "dd1" } else { "dc1" })
}

/// Today's US Eastern date as YYYYMMDD (F97: the day rolls over at 12:00 AM in New York).
pub fn today() -> String {
    // T35: the bug recording's clock (a replay plays the recorded day)
    eastern_day_of(crate::bug_record::unix_micros() / 1_000_000)
}

/// F97: the US Eastern date (America/New_York) of unix time `secs` as YYYYMMDD.
pub fn eastern_day_of(secs: i64) -> String {
    day_of(secs + i64::from(eastern_offset(secs)))
}

/// F97: US Eastern time's offset east of UTC at unix time `secs`: EDT (-4 h) from the second Sunday of March at
/// 2:00 AM EST to the first Sunday of November at 2:00 AM EDT, else EST (-5 h).
fn eastern_offset(secs: i64) -> i32 {
    let year: i64 = day_of(secs)[..4].parse().unwrap_or(1970);
    // both switches happen at 2:00 AM local: 07:00 UTC in March (from EST), 06:00 UTC in November (from EDT)
    let start = days_from_civil(year, 3, nth_sunday(year, 3, 2)) * 86_400 + 7 * 3600;
    let end = days_from_civil(year, 11, nth_sunday(year, 11, 1)) * 86_400 + 6 * 3600;
    if (start..end).contains(&secs) { -4 * 3600 } else { -5 * 3600 }
}

/// F97: the unix time of the next US Eastern midnight after `secs` (the day's rollover).
pub fn next_reset(secs: i64) -> i64 {
    let local = secs + i64::from(eastern_offset(secs));
    let midnight = (local.div_euclid(86_400) + 1) * 86_400;
    // a switch is at 2:00 AM, so the offset at midnight is the one an hour or so later still
    midnight - i64::from(eastern_offset(midnight + 5 * 3600))
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The day of the month of month `m`'s `n`th Sunday in year `y`.
fn nth_sunday(y: i64, m: i64, n: i64) -> i64 {
    // 1970-01-01 was a Thursday: weekday 0 = Sunday
    let first = (days_from_civil(y, m, 1) + 4).rem_euclid(7);
    1 + (7 - first) % 7 + 7 * (n - 1)
}

/// The UTC date of unix time `secs` as YYYYMMDD.
pub fn day_of(secs: i64) -> String {
    // days since 1970-01-01 to a civil date (Howard Hinnant's algorithm)
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}")
}

/// F78: how the player's locale writes a date: month first (12/04/2026), day first (04/12/2026) or year first
/// (2026/12/04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateOrder {
    Mdy,
    Dmy,
    Ymd,
}

/// F78: how the player's locale writes dates and times, read from a locale tag such as `en-US` or `de_DE.UTF-8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalStyle {
    pub order: DateOrder,
    /// A 12-hour clock with AM/PM (7:00 PM), else 24-hour (19:00).
    pub clock12: bool,
}

impl LocalStyle {
    /// The style of locale tag `tag` (language, then region after `-` or `_`): none (or C/POSIX) US English's, an unknown
    /// one day first, 24-hour.
    pub fn of(tag: &str) -> Self {
        let tag = match tag.split(['.', '@']).next().unwrap_or("") {
            "" | "C" | "POSIX" => "en-US",
            t => t,
        };
        let mut parts = tag.split(['-', '_']);
        let lang = parts.next().unwrap_or("").to_ascii_lowercase();
        // the region: the first two-letter part after the language (zh-Hant-TW's TW)
        let region = parts.find(|p| p.len() == 2).unwrap_or("").to_ascii_uppercase();
        let (lang, region) = (lang.as_str(), region.as_str());
        let order = match (lang, region) {
            ("en", "US" | "PH" | "") | (_, "US" | "PH" | "FM" | "MH" | "PW") => DateOrder::Mdy,
            ("zh" | "ja" | "ko" | "hu" | "lt" | "mn" | "fa", _) | (_, "CN" | "JP" | "KR" | "TW" | "HU" | "LT" | "MN" | "IR") => DateOrder::Ymd,
            ("en", "CA") => DateOrder::Ymd,
            _ => DateOrder::Dmy,
        };
        let clock12 = match (lang, region) {
            ("fr", _) => false,
            ("en", "US" | "CA" | "AU" | "NZ" | "IN" | "PH" | "PK" | "") => true,
            (_, "US" | "PH" | "IN" | "PK" | "BD" | "EG" | "SA" | "KR" | "TW" | "MY") | ("ko" | "ar" | "hi" | "bn" | "ur", _) => true,
            _ => false,
        };
        Self { order, clock12 }
    }

    /// The player's own: the time locale's (Unix's `LC_ALL`, then `LC_TIME`), else the system language's; none found
    /// (or C/POSIX): US English's.
    pub fn system() -> Self {
        let env = ["LC_ALL", "LC_TIME"].into_iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty());
        let tag = env.or_else(sys_locale::get_locale).unwrap_or_default();
        Self::of(&tag)
    }
}

/// F78: day `day` (YYYYMMDD) with slashes in `order` (`20261204`: 12/04/2026, 04/12/2026 or 2026/12/04).
pub fn slashed(day: &str, order: DateOrder) -> String {
    match (day.get(..4), day.get(4..6), day.get(6..8)) {
        (Some(y), Some(m), Some(d)) => match order {
            DateOrder::Mdy => format!("{m}/{d}/{y}"),
            DateOrder::Dmy => format!("{d}/{m}/{y}"),
            DateOrder::Ymd => format!("{y}/{m}/{d}"),
        },
        _ => day.into(),
    }
}

/// F78: the local time the day next rolls over (F97: the next US Eastern midnight after unix time `secs`) in a zone
/// `offset` seconds east of UTC at that moment (-8 h in winter: 9:00 PM or 21:00).
pub fn reset_time(secs: i64, offset: i32, clock12: bool) -> String {
    let mins = ((next_reset(secs) + i64::from(offset)) / 60).rem_euclid(24 * 60);
    let (h, m) = (mins / 60, mins % 60);
    if clock12 {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        format!("{h12}:{m:02} {}", if h < 12 { "AM" } else { "PM" })
    } else {
        format!("{h:02}:{m:02}")
    }
}

/// F86: how long until the day rolls over (F97: the next US Eastern midnight; 23 or 25 hours apart on a clock change)
/// from unix time `secs`: "Resets in 5h 12m", "Resets in 12m", "Resets in under a minute".
pub fn reset_in(secs: i64) -> String {
    let mins = (next_reset(secs) - secs) / 60;
    match (mins / 60, mins % 60) {
        (0, 0) => "Resets in under a minute".into(),
        (0, m) => format!("Resets in {m}m"),
        (h, m) => format!("Resets in {h}h {m}m"),
    }
}

/// One slot's entries and when it was written (Ok(None): nobody wrote it today).
async fn read(day: &str, i: usize, doubles: bool) -> Result<Option<(Vec<Entry>, i64)>, String> {
    let r = n0_future::time::timeout(std::time::Duration::from_secs(20), super::relay_get(&record(day, i, doubles))).await;
    let r = r.unwrap_or_else(|_| Err("the leaderboard didn't answer in 20 s".into()))?;
    Ok(r.and_then(|(t, seq)| Some((serde_json::from_str(&t).ok()?, seq))))
}

async fn write(day: &str, i: usize, doubles: bool, v: &[Entry]) -> Result<(), String> {
    super::relay_put(&record(day, i, doubles), &slot_text(v)).await
}

/// Day `day`'s whole Singles board (or, `doubles`, its Doubles board) in its order; Err only when no slot could be
/// read.
pub async fn board(day: &str, doubles: bool) -> Result<Vec<Entry>, String> {
    let all = n0_future::join_all((0..SLOTS).map(|i| read(day, i, doubles))).await;
    let why = all.iter().find_map(|r| r.as_ref().err().cloned());
    if all.iter().all(Result::is_err) {
        return Err(why.unwrap_or_default());
    }
    // the oldest slot written again, so the day's board outlives the DHT's few hours
    // ponytail: one a read, by whoever reads; a quiet day's board can still fade
    let now = super::unix_micros();
    let stale = all.iter().enumerate().filter_map(|(i, r)| Some((i, r.as_ref().ok()?.as_ref()?))).filter(|(_, (_, seq))| now - seq > REFRESH_MICROS).min_by_key(|(_, (_, seq))| *seq);
    if let Some((i, (v, _))) = stale
        && let Err(e) = write(day, i, doubles, v).await
    {
        bevy::log::info!("daily board slot {i}: {e}");
    }
    Ok(readable(day, all.into_iter().filter_map(|r| r.ok().flatten()).flat_map(|(v, _)| v).collect()))
}

/// F113: a board's entries as the menus see them, in order: those claiming an account without its signature left
/// off, the signatures taken off the ids.
pub fn readable(day: &str, v: Vec<Entry>) -> Vec<Entry> {
    ranked(v.into_iter().filter(|e| super::account::check(day, e) != super::account::Seal::Forged).map(super::account::unsealed).collect())
}

/// Puts `e` on day `day`'s board (in its player's slot; a Doubles daily run's, [`on_doubles`], on the Doubles board), then
/// reads that whole board back.
// ponytail: two players writing one slot at the same moment: the later write wins and the other's entry is lost
pub async fn post(day: &str, mut e: Entry) -> Result<Vec<Entry>, String> {
    let (i, doubles) = (slot_of(&e.id), on_doubles(&e));
    // F113: an entry under the player's account goes signed
    let sealed = super::account::current().is_some_and(|a| super::account::seal(day, &mut e, &a));
    // (an account's run the account in use can't sign: the code changed since the run; the board would drop it)
    if !sealed && super::account::account_of(&e.id).is_some() && super::account::check(day, &e) != super::account::Seal::Signed {
        return Err("this run belongs to another account code".into());
    }
    let slot = read(day, i, doubles).await?.map(|(v, _)| v).unwrap_or_default();
    let slot = slot.into_iter().filter(|e| super::account::check(day, e) != super::account::Seal::Forged).collect();
    write(day, i, doubles, &merged(slot, e)).await?;
    board(day, doubles).await
}

/// F58: the end of a Doubles daily run's entry id (beside the player's Singles one); a Team up run keeps posting to
/// the Singles board, as before.
pub const PAIR: char = 'p';

/// F58: whether an entry goes on the Doubles board: a Doubles daily run.
pub fn on_doubles(e: &Entry) -> bool {
    e.partner.is_some() && super::account::player(&e.id).ends_with(PAIR)
}

/// Runs `f` off the app's thread (the tokio runtime natively, the page's event loop in the browser).
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn(f: impl std::future::Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || crate::runtime().block_on(f));
}

#[cfg(target_arch = "wasm32")]
pub fn spawn(f: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, tiers: u8, games: [u16; 2]) -> Entry {
        Entry { name: name.into(), id: format!("id-{name}"), character: 0, partner: None, names: None, mod_id: None, partner_mod: None, tiers, games, rating: None }
    }

    /// A finished run posted to today's (test) board shows up there, read back by a second reader as by the poster.
    /// Run by hand: `cargo test -p hst-base daily_board_live -- --ignored` (it writes the pkarr relays).
    #[test]
    #[ignore = "writes the pkarr relays"]
    fn daily_board_live_post_and_read_back() {
        let day = today();
        let e = Entry { name: "F41 TEST".into(), id: format!("{:016x}", crate::net::unix_micros()), character: 9, partner: None, names: None, mod_id: None, partner_mod: None, tiers: 3, games: [11, 7], rating: Some(77) };
        let posted = crate::runtime().block_on(post(&day, e.clone())).unwrap();
        assert!(posted.contains(&e), "{posted:?}");
        // F43: a team's entry (its teammate's character on it) beside it
        let t = Entry { name: "F43 A & B".into(), id: format!("{}t", e.id), partner: Some(4), ..e.clone() };
        crate::runtime().block_on(post(&day, t.clone())).unwrap();
        let read = crate::runtime().block_on(board(&day, false)).unwrap();
        assert!(read.contains(&e) && !read.contains(&t), "{read:?}");
        let read = crate::runtime().block_on(board(&day, true)).unwrap();
        assert!(read.contains(&t), "F58: a team's entry on the Doubles board: {read:?}");
    }

    /// The UTC date of a unix time, both sides of midnight and a leap day.
    #[test]
    fn daily_board_day_of() {
        assert_eq!(day_of(0), "19700101");
        assert_eq!(day_of(1_764_547_200), "20251201");
        assert_eq!(day_of(1_764_547_199), "20251130");
        assert_eq!(day_of(1_709_164_800), "20240229");
    }

    /// F78: the day in each date order, and the locale styles.
    #[test]
    fn daily_board_local_date() {
        assert_eq!(slashed("20261204", DateOrder::Mdy), "12/04/2026");
        assert_eq!(slashed("20261204", DateOrder::Dmy), "04/12/2026");
        assert_eq!(slashed("20261204", DateOrder::Ymd), "2026/12/04");
        assert_eq!(LocalStyle::of("en_US.UTF-8"), LocalStyle { order: DateOrder::Mdy, clock12: true });
        assert_eq!(LocalStyle::of("de-DE"), LocalStyle { order: DateOrder::Dmy, clock12: false });
        assert_eq!(LocalStyle::of("en-GB"), LocalStyle { order: DateOrder::Dmy, clock12: false });
        assert_eq!(LocalStyle::of("ja-JP"), LocalStyle { order: DateOrder::Ymd, clock12: false });
        assert_eq!(LocalStyle::of("zh-Hant-TW").order, DateOrder::Ymd);
        assert_eq!(LocalStyle::of(""), LocalStyle::of("en_US"));
        assert_eq!(LocalStyle::of("C.UTF-8"), LocalStyle::of("en_US"));
    }

    /// Unix time of a UTC date and time.
    fn at(y: i64, m: i64, d: i64, h: i64, min: i64) -> i64 {
        days_from_civil(y, m, d) * 86_400 + h * 3600 + min * 60
    }

    /// F97: the day rolls over at Eastern midnight: 05:00 UTC in winter, 04:00 UTC in summer.
    #[test]
    fn daily_board_eastern_rollover() {
        assert_eq!(at(2025, 12, 1, 0, 0), 1_764_547_200);
        // winter (EST)
        assert_eq!(eastern_day_of(at(2026, 12, 6, 4, 59)), "20261205");
        assert_eq!(eastern_day_of(at(2026, 12, 6, 5, 0)), "20261206");
        assert_eq!(eastern_day_of(at(2026, 1, 1, 4, 59)), "20251231", "the year's rollover");
        assert_eq!(eastern_day_of(at(2026, 1, 1, 5, 0)), "20260101");
        // summer (EDT)
        assert_eq!(eastern_day_of(at(2026, 7, 15, 3, 59)), "20260714");
        assert_eq!(eastern_day_of(at(2026, 7, 15, 4, 0)), "20260715");
        // the plain UTC day stays for the bug report
        assert_eq!(day_of(at(2026, 7, 15, 3, 59)), "20260715");
    }

    /// F97: the US clock changes: the 2nd Sunday of March and the 1st Sunday of November, at 2:00 AM local.
    #[test]
    fn daily_board_eastern_dst_days() {
        assert_eq!((nth_sunday(2026, 3, 2), nth_sunday(2026, 11, 1)), (8, 1));
        assert_eq!((nth_sunday(2025, 3, 2), nth_sunday(2025, 11, 1)), (9, 2));
        assert_eq!((nth_sunday(2027, 3, 2), nth_sunday(2027, 11, 1)), (14, 7));
        // 2026-03-08: 1:59 AM EST is 06:59 UTC, 3:00 AM EDT is 07:00 UTC
        assert_eq!(eastern_offset(at(2026, 3, 8, 6, 59)), -5 * 3600);
        assert_eq!(eastern_offset(at(2026, 3, 8, 7, 0)), -4 * 3600);
        // 2026-11-01: 1:59 AM EDT is 05:59 UTC, then 1:00 AM EST at 06:00 UTC
        assert_eq!(eastern_offset(at(2026, 11, 1, 5, 59)), -4 * 3600);
        assert_eq!(eastern_offset(at(2026, 11, 1, 6, 0)), -5 * 3600);
        // the switch days' own midnights: still EST on March 8 (05:00 UTC), still EDT on November 1 (04:00 UTC)
        assert_eq!(eastern_day_of(at(2026, 3, 8, 4, 59)), "20260307");
        assert_eq!(eastern_day_of(at(2026, 3, 8, 5, 0)), "20260308");
        assert_eq!(eastern_day_of(at(2026, 3, 9, 3, 59)), "20260308");
        assert_eq!(eastern_day_of(at(2026, 3, 9, 4, 0)), "20260309");
        assert_eq!(eastern_day_of(at(2026, 11, 1, 3, 59)), "20261031");
        assert_eq!(eastern_day_of(at(2026, 11, 1, 4, 0)), "20261101");
        assert_eq!(eastern_day_of(at(2026, 11, 2, 4, 59)), "20261101");
        assert_eq!(eastern_day_of(at(2026, 11, 2, 5, 0)), "20261102");
        assert_eq!(next_reset(at(2026, 3, 8, 12, 0)), at(2026, 3, 9, 4, 0));
        assert_eq!(next_reset(at(2026, 11, 1, 12, 0)), at(2026, 11, 2, 5, 0));
    }

    /// F97: the rollover in local time for zones either side of New York, in both seasons, and on a half hour.
    #[test]
    fn daily_board_reset_time_zones() {
        let (winter, summer) = (at(2026, 12, 6, 12, 0), at(2026, 7, 15, 12, 0));
        let h = |n: i32| n * 3600;
        // New York itself
        assert_eq!(reset_time(winter, h(-5), true), "12:00 AM");
        assert_eq!(reset_time(summer, h(-4), true), "12:00 AM");
        // Los Angeles
        assert_eq!(reset_time(winter, h(-8), true), "9:00 PM");
        assert_eq!(reset_time(summer, h(-7), false), "21:00");
        // London
        assert_eq!(reset_time(winter, 0, false), "05:00");
        assert_eq!(reset_time(summer, h(1), false), "05:00");
        // in March's gap, when New York has changed and London not yet
        assert_eq!(reset_time(at(2026, 3, 20, 12, 0), 0, false), "04:00");
        // Tokyo (no clock change) and India (half hour)
        assert_eq!(reset_time(winter, h(9), true), "2:00 PM");
        assert_eq!(reset_time(summer, h(9), true), "1:00 PM");
        assert_eq!(reset_time(winter, h(5) + 1800, false), "10:30");
        assert_eq!(reset_time(summer, h(5) + 1800, false), "09:30");
    }

    /// F86: the countdown to the next Eastern midnight (F97), 23 and 25 hours long over a clock change.
    #[test]
    fn daily_board_reset_in() {
        let mid = at(2026, 12, 6, 5, 0);
        assert_eq!(reset_in(mid), "Resets in 24h 0m");
        assert_eq!(reset_in(mid + 86_400 - 5 * 3600 - 12 * 60 - 30), "Resets in 5h 12m");
        assert_eq!(reset_in(mid + 86_400 - 12 * 60), "Resets in 12m");
        assert_eq!(reset_in(mid + 86_400 - 59), "Resets in under a minute");
        assert_eq!(reset_in(mid - 60), "Resets in 1m");
        // March 8 2026 is 23 hours long, November 1 2026 25
        assert_eq!(reset_in(at(2026, 3, 8, 5, 0)), "Resets in 23h 0m");
        assert_eq!(reset_in(at(2026, 3, 8, 6, 0)), "Resets in 22h 0m");
        assert_eq!(reset_in(at(2026, 11, 1, 4, 0)), "Resets in 25h 0m");
        assert_eq!(reset_in(at(2026, 11, 1, 7, 0)), "Resets in 22h 0m");
    }

    /// Furthest first, then the game difference; a player's second run keeps only their better one.
    #[test]
    fn daily_board_order_and_one_per_player() {
        let b = ranked(vec![e("A", 2, [8, 2]), e("B", 3, [9, 9]), e("C", 2, [9, 2]), e("A", 1, [3, 0])]);
        let names: Vec<&str> = b.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["B", "C", "A"]);
        assert_eq!(b[2].tiers, 2);
    }

    /// A slot keeps its best entries that fit a DHT record, and the same id always goes to the same slot.
    #[test]
    fn daily_board_slot_fits_a_record() {
        let mut slot = Vec::new();
        for k in 0..40u8 {
            slot = merged(slot, Entry { name: format!("PLAYER NAME {k:02}"), id: format!("{k:016x}"), character: k % 14, partner: None, names: None, mod_id: None, partner_mod: None, tiers: k % 6, games: [k as u16, 3], rating: Some(80) });
        }
        assert!(slot_text(&slot).len() <= SLOT_BYTES && slot.len() >= 5, "{} entries", slot.len());
        assert!(slot.iter().all(|e| e.tiers >= 4), "the best kept");
        assert_eq!(slot_of("abcdef0123456789"), slot_of("abcdef0123456789"));
        assert!(record("20261201", SLOTS - 1, true).len() <= 15);
        assert_ne!(record("20261201", 0, true), record("20261201", 0, false), "F58: the Doubles board's own records");
    }

    /// F43: a team's entry keeps its teammate's character through a record; a player's own carries none.
    #[test]
    fn daily_board_team_entry_round_trip() {
        let t = Entry { name: "Ana & Bo".into(), id: "abc t".into(), character: 2, partner: Some(7), names: Some("Ana & Zed".into()), mod_id: None, partner_mod: None, tiers: 3, games: [9, 4], rating: None };
        let v = merged(vec![e("A", 1, [3, 0])], t.clone());
        let back: Vec<Entry> = serde_json::from_str(&slot_text(&v)).unwrap();
        assert_eq!(back[0], t);
        assert_eq!(back[1].partner, None);
        assert!(!slot_text(&[e("A", 1, [3, 0])]).contains("\"p\""));
        assert!(!slot_text(&[e("A", 1, [3, 0])]).contains("\"w\""), "F58: no names unless a mod character played");
        let pair = Entry { id: "abcp".into(), ..t.clone() };
        assert!(on_doubles(&pair) && !on_doubles(&t) && !on_doubles(&e("A", 1, [3, 0])), "F58: a team run stays on the Singles board");
    }

    /// F59: an entry from before mod character ids still reads (its characters disc ones); one with a mod character
    /// round-trips by id, and a game from before (no `k`/`q`) still reads the new one whole, its stand-in numbers.
    #[test]
    fn daily_board_old_entries_still_read() {
        let old = r#"[{"n":"Ana","i":"abc","c":3,"t":2,"g":[7,4],"r":81},{"n":"Ana & Bo","i":"abct","c":2,"p":7,"t":3,"g":[9,4]}]"#;
        let v: Vec<Entry> = serde_json::from_str(old).unwrap();
        assert_eq!((v[0].char_id(), v[0].partner_id()), (CharId::Disc(3), None));
        assert_eq!((v[1].char_id(), v[1].partner_id()), (CharId::Disc(2), Some(CharId::Disc(7))));
        let mut m = e("M", 4, [12, 5]);
        m.set_chars(CharId::Mod("hsg_ace".into()), Some(CharId::Disc(5)));
        let text = slot_text(&[m.clone()]);
        let back: Vec<Entry> = serde_json::from_str(&text).unwrap();
        assert_eq!((back[0].char_id(), back[0].partner_id()), (CharId::Mod("hsg_ace".into()), Some(CharId::Disc(5))));
        #[derive(Deserialize)]
        struct Before {
            #[serde(rename = "c")]
            character: u8,
            #[serde(rename = "p")]
            partner: Option<u8>,
        }
        let before: Vec<Before> = serde_json::from_str(&text).unwrap();
        assert_eq!((before[0].character, before[0].partner), (0, Some(5)));
        assert!(!slot_text(&[e("A", 1, [3, 0])]).contains("\"k\""), "no ids for disc characters");
    }
}
