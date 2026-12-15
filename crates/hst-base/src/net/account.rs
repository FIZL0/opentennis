//! F113: the optional account code. A code such as `HST-7K3Q-9XMF-2PDA-V4CE` (16 symbols of Crockford's base 32: 80
//! random bits, nothing about the player) is the whole account: no email, no password. The code makes an ed25519 key;
//! its public half (z-base-32, 52 characters) is the account ID, which the Daily boards show (its first four
//! characters, as a tag beside the name) and key a player's entry by. Entries made under an account carry a signature
//! over the day, the ID and what the board shows of the run, so nobody else can put a run, or a name, under that ID.
//!
//! The code is kept in `account.txt` (the per-user folder; the browser's storage). The profile's name also goes on a
//! record of the account's own on the pkarr relay (the same relays the boards use), written with the account's key:
//! a second install that enters the code takes the name from there. Campaign progress and stats go in the account's
//! cloud save (`cloud_save`), locked with a key from the code. Without a code nothing changes: the boards key a
//! player's entries by the random id the Daily keeps, unsigned, as before.

use data_encoding::BASE64URL_NOPAD;
use iroh::{PublicKey, SecretKey, Signature};
use sha2::{Digest, Sha256};
use std::sync::Mutex;

use super::daily::Entry;

/// The code's symbols (Crockford's base 32: no I, L, O or U, so it reads back without mix-ups).
const SYMBOLS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Symbols in a code: 16 × 5 = 80 bits.
const LEN: usize = 16;
/// Written before the code's groups.
const PREFIX: &str = "HST";
/// An account ID's length (a public key in z-base-32).
pub const ID_LEN: usize = 52;
/// Hashes from a code to its key (`Account::of`).
const STRETCH: u32 = 1 << 14;
/// The characters of the ID a tag shows (30 bits).
const TAG_LEN: usize = 6;
/// Where the code is kept.
const FILE: &str = "account.txt";
/// The account's name record is written again this often while the game runs (relay records fade after hours).
const REFRESH_MICROS: i64 = 45 * 60 * 1_000_000;
/// A failed name lookup or write is tried again after this long.
const RETRY_MICROS: i64 = 30 * 1_000_000;

/// An account: its code and the key the code makes.
#[derive(Clone)]
pub struct Account {
    code: String,
    key: SecretKey,
}

impl PartialEq for Account {
    fn eq(&self, o: &Self) -> bool {
        self.code == o.code
    }
}

impl std::fmt::Debug for Account {
    // never the code: it is the account
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Account({})", self.id())
    }
}

impl Account {
    /// A new account with a random code.
    pub fn fresh() -> Self {
        let b = SecretKey::generate().to_bytes();
        let n = b[..10].iter().fold(0u128, |n, &x| n << 8 | x as u128);
        Self::of((0..LEN).rev().map(|i| SYMBOLS[(n >> (5 * i) & 31) as usize] as char).collect())
    }

    /// The account of code `text` as a person types it: any case, dashes and spaces anywhere, `HST` in front or not,
    /// O read as 0 and I or L as 1; `None` when it isn't a code.
    pub fn from_code(text: &str) -> Option<Self> {
        canonical(text).map(Self::of)
    }

    fn of(code: String) -> Self {
        // a hash chain, so a search through codes for any of the IDs on the boards costs STRETCH hashes a code
        let mut seed: [u8; 32] = Sha256::digest(format!("hst-account/1/{code}").as_bytes()).into();
        for _ in 0..STRETCH {
            seed = Sha256::digest(seed).into();
        }
        Account { code, key: SecretKey::from_bytes(&seed) }
    }

    /// The code as it's shown and written down: `HST-XXXX-XXXX-XXXX-XXXX`.
    pub fn code(&self) -> String {
        let groups: Vec<&str> = (0..LEN / 4).map(|g| &self.code[g * 4..g * 4 + 4]).collect();
        format!("{PREFIX}-{}", groups.join("-"))
    }

    /// The account ID: the key's public half.
    pub fn id(&self) -> String {
        self.key.public().to_z32()
    }

    /// The ID's tag, as the boards show it beside the name.
    pub fn tag(&self) -> String {
        tag(&self.id())
    }

    /// F114: the key's secret and public halves, for the cloud save's box and its lock (`cloud_save`).
    pub(super) fn halves(&self) -> ([u8; 32], [u8; 32]) {
        (self.key.to_bytes(), *self.key.public().as_bytes())
    }
}

/// Whether `text` reads as a code (`Account::from_code`, without making its key).
pub fn is_code(text: &str) -> bool {
    canonical(text).is_some()
}

/// A code's 16 symbols, read from `text` as a person types it (`Account::from_code`).
fn canonical(text: &str) -> Option<String> {
    let t: String = text.chars().filter(|c| !matches!(c, '-' | ' ' | '_')).collect::<String>().to_ascii_uppercase();
    let t = match t.strip_prefix(PREFIX) {
        Some(rest) if t.len() == PREFIX.len() + LEN => rest,
        _ => t.as_str(),
    };
    let t: String = t
        .chars()
        .map(|c| match c {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect();
    (t.len() == LEN && t.bytes().all(|b| SYMBOLS.contains(&b))).then_some(t)
}

/// An account ID's tag: `#` and its first [`TAG_LEN`] characters, upper case.
pub fn tag(id: &str) -> String {
    format!("#{}", id.chars().take(TAG_LEN).collect::<String>().to_ascii_uppercase())
}

/// A board entry id's player part: the id without its signature (`<player>.<signature>` under an account).
pub fn player(id: &str) -> &str {
    id.split_once('.').map_or(id, |(p, _)| p)
}

/// The account ID in an entry id's player part (an ID, then `p` for a Doubles daily's or `t` for a team's run), or
/// `None` for an id from before accounts (shorter than an ID).
pub fn account_of(id: &str) -> Option<&str> {
    let p = player(id);
    (p.len() >= ID_LEN).then(|| p.get(..ID_LEN).unwrap_or(p))
}

/// What a signature covers: the board's day, the entry's player part, the name and the run (tiers, games, rating, the
/// characters' numbers). Not the fields newer than a team's partner (shown names, mod ids): a game from before them
/// writes a slot back without them, which would break the signatures in it.
fn message(day: &str, player: &str, e: &Entry) -> Vec<u8> {
    let (r, p) = (e.rating.map_or(-1, i32::from), e.partner.map_or(-1, i32::from));
    format!("hst-daily/2\n{day}\n{player}\n{}\n{}\n{}\n{}\n{r}\n{}\n{p}", e.name, e.tiers, e.games[0], e.games[1], e.character).into_bytes()
}

/// `e` signed by `a` for day `day`'s board when its player part is `a`'s (its id then ends in the signature);
/// whether it was.
pub fn seal(day: &str, e: &mut Entry, a: &Account) -> bool {
    let p = player(&e.id).to_string();
    if account_of(&p) != Some(a.id().as_str()) {
        return false;
    }
    let sig = a.key.sign(&message(day, &p, e));
    e.id = format!("{p}.{}", BASE64URL_NOPAD.encode(&sig.to_bytes()));
    true
}

/// How an entry read from a board stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seal {
    /// No account: an id from before accounts, or a player without a code.
    Open,
    /// Under an account, its signature good for this day.
    Signed,
    /// Claims an account but its signature is missing or wrong: left off the board.
    Forged,
}

/// Whether entry `e` on day `day`'s board is signed by the account its id names.
pub fn check(day: &str, e: &Entry) -> Seal {
    let p = player(&e.id);
    let Some(id) = account_of(&e.id) else { return Seal::Open };
    let suffix_ok = matches!(&p[ID_LEN.min(p.len())..], "" | "p" | "t");
    let sig = e.id.split_once('.').and_then(|(_, s)| BASE64URL_NOPAD.decode(s.as_bytes()).ok()).and_then(|b| <[u8; 64]>::try_from(b).ok());
    let good = suffix_ok
        && sig.is_some_and(|s| PublicKey::from_z32(id).is_ok_and(|k| k.verify(&message(day, p, e), &Signature::from_bytes(&s)).is_ok()));
    if good { Seal::Signed } else { Seal::Forged }
}

/// The entry as the menus see it: its id without the signature (their own player id compares with it), and no `#` in
/// its name (only a signed entry wears a tag, `Entry::account_tag`).
pub fn unsealed(mut e: Entry) -> Entry {
    let n = player(&e.id).len();
    e.id.truncate(n);
    if e.name.contains('#') {
        e.name = e.name.replace('#', "");
    }
    e
}

/// The account in use and its name record's state.
#[derive(Default)]
struct State {
    loaded: bool,
    acct: Option<Account>,
    sync: Sync,
}

/// The name record: looked up once after the account is set, then kept up to date with the profile's name.
#[derive(Default)]
struct Sync {
    /// The code was just entered: the name found online becomes the profile's.
    adopt: bool,
    /// The lookup answered (found or not).
    looked: bool,
    busy: bool,
    /// The name the record holds, as last read or written, and when.
    online: Option<String>,
    written: i64,
    /// A name found to adopt, for the menu to take.
    found: Option<String>,
    /// No lookup or write before this time (after a failure).
    wait: i64,
}

static STATE: Mutex<State> = Mutex::new(State { loaded: false, acct: None, sync: Sync { adopt: false, looked: false, busy: false, online: None, written: 0, found: None, wait: 0 } });

fn state() -> std::sync::MutexGuard<'static, State> {
    let mut s = STATE.lock().unwrap_or_else(|p| p.into_inner());
    if !s.loaded {
        s.loaded = true;
        let text = crate::store::read_to_string(crate::store::file(FILE)).unwrap_or_default();
        s.acct = Account::from_code(&text);
    }
    s
}

/// The account in use (read from `account.txt` the first time), if the player has one.
pub fn current() -> Option<Account> {
    state().acct.clone()
}

/// The account ID in use, if any.
pub fn id() -> Option<String> {
    current().map(|a| a.id())
}

fn set(a: Option<Account>, adopt: bool) {
    let path = crate::store::file(FILE);
    if let Err(e) = crate::store::write(&path, a.as_ref().map(Account::code).unwrap_or_default()) {
        bevy::log::warn!("{}: {e}", path.display());
    }
    let mut s = state();
    s.acct = a;
    s.sync = Sync { adopt, ..Sync::default() };
}

/// A new account (a fresh code) in use from now on; the profile's name goes on its record.
pub fn make() -> Account {
    let a = Account::fresh();
    set(Some(a.clone()), false);
    a
}

/// The account of code `text` in use from now on (its name record's name becomes the profile's when found); `None`
/// when `text` isn't a code.
pub fn enter(text: &str) -> Option<Account> {
    let a = Account::from_code(text)?;
    set(Some(a.clone()), true);
    Some(a)
}

/// No account from now on: everything stays on this install, as without a code.
pub fn forget() {
    set(None, false);
}

/// Called now and again with the profile's name (`default`: still the default one): looks the account's name record
/// up once, then keeps it holding the name. Returns a name found online to make the profile's (once, after a code
/// was entered). Never touches the network without an account.
pub fn sync(name: &str, default: bool) -> Option<String> {
    let mut s = state();
    let acct = s.acct.clone()?;
    if let Some(n) = s.sync.found.take() {
        s.sync.online = Some(n.clone());
        return Some(n);
    }
    let now = super::unix_micros();
    // a code entered whose record had no name: the record stays as it is until the profile's name changes
    if s.sync.adopt && s.sync.looked {
        s.sync.adopt = false;
        if s.sync.online.is_none() {
            (s.sync.online, s.sync.written) = (Some(name.to_string()), now);
        }
    }
    if s.sync.busy || now < s.sync.wait {
        return None;
    }
    let key = acct.key.clone();
    if !s.sync.looked {
        s.sync.busy = true;
        drop(s);
        super::daily::spawn(async move {
            let r = super::relay_get_at(&key.public()).await;
            let mut s = STATE.lock().unwrap_or_else(|p| p.into_inner());
            if s.acct.as_ref().is_none_or(|a| a.key.public() != key.public()) {
                return;
            }
            s.sync.busy = false;
            match r {
                Ok(r) => {
                    let n = r.and_then(|(t, _)| serde_json::from_str::<Record>(&t).ok()).map(|r| r.name).filter(|n| !n.trim().is_empty());
                    s.sync.looked = true;
                    match n {
                        Some(n) if s.sync.adopt => s.sync.found = Some(n),
                        n => s.sync.online = n,
                    }
                }
                Err(e) => {
                    bevy::log::info!("account name: {e}");
                    s.sync.wait = super::unix_micros() + RETRY_MICROS;
                }
            }
        });
        return None;
    }
    let stale = now - s.sync.written > REFRESH_MICROS;
    if default || name.trim().is_empty() || (s.sync.online.as_deref() == Some(name) && !stale) {
        return None;
    }
    s.sync.busy = true;
    drop(s);
    let (name, text) = (name.to_string(), serde_json::to_string(&Record { name: name.to_string() }).unwrap_or_default());
    super::daily::spawn(async move {
        let r = super::relay_put_as(&key, "account name", &text).await;
        let mut s = STATE.lock().unwrap_or_else(|p| p.into_inner());
        // another code entered meanwhile: its own sync started over
        if s.acct.as_ref().is_none_or(|a| a.key.public() != key.public()) {
            return;
        }
        s.sync.busy = false;
        match r {
            Ok(()) => (s.sync.online, s.sync.written) = (Some(name), super::unix_micros()),
            Err(e) => {
                bevy::log::info!("account name: {e}");
                s.sync.wait = super::unix_micros() + RETRY_MICROS;
            }
        }
    });
    None
}

/// The account's name record.
#[derive(serde::Serialize, serde::Deserialize)]
struct Record {
    #[serde(rename = "n")]
    name: String,
}

#[cfg(test)]
#[path = "account_tests.rs"]
mod tests;
