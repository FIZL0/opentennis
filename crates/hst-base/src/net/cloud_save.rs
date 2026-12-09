//! F114: the account's cloud save. With an account code (`account`), the player's campaign progress and stats go to a
//! small server (a Cloudflare Worker with a KV store, `tools/cloud-save/`) as one blob, and come back from it on a
//! second install that entered the same code. The server learns nothing about the player: the blob's box is named by a
//! hash of the account's public key (not the ID the boards show), and its contents are locked (AES-256-GCM) with a key
//! made from the code, which never leaves the install. The newest copy wins: each install keeps when its own files last
//! changed (`cloud.json`), the blob carries the same time inside the lock, and the later of the two is kept.
//!
//! When it talks to the server: once after launch (and once after a code is made or entered), to fetch the blob and
//! compare; then whenever the files change (a save), to send them. A fetched copy that wins replaces the local files
//! (the menu writes them); what they held before is kept in `cloud-backup.json`. Without a code, or with the server
//! turned off (`HST_CLOUD_URL=` empty), nothing goes anywhere.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::account::Account;

/// A save's files by name (the menu's: `challenge`, `gauntlet`, `career`), each its text.
pub type Files = BTreeMap<String, String>;

/// The server (`tools/cloud-save/`); `HST_CLOUD_URL` names another, or none when empty.
pub const URL: &str = "https://hst-cloud-save.ry-ha.workers.dev";
/// The local files' state as last seen, and when they last changed.
const STAMP: &str = "cloud.json";
/// What the local files held before a newer cloud copy replaced them.
const BACKUP: &str = "cloud-backup.json";
/// The local files are looked at this often.
const CHECK_MICROS: i64 = 3_000_000;
/// After a failed fetch or send, the next try waits this long.
const RETRY_MICROS: i64 = 60_000_000;
/// Sends are at least this far apart (several saves in a row go as one).
const SEND_GAP_MICROS: i64 = 5_000_000;
/// The largest blob the server takes.
pub const MAX_BYTES: usize = 256 * 1024;
/// A request gives up after this long.
const TIMEOUT_SECS: u64 = 15;
/// The lock's nonce length.
const NONCE: usize = 12;

/// What the blob holds, inside the lock: when its files last changed (unix µs) and the files.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Save {
    #[serde(rename = "t")]
    pub at: i64,
    #[serde(rename = "f")]
    pub files: Files,
}

/// The name of the account's box on the server: a hash of its public key, so it can't be told from the board ID.
pub fn box_id(a: &Account) -> String {
    let (_, public) = a.halves();
    hex(&Sha256::digest([b"hst-cloud/box/1/".as_slice(), &public].concat()))
}

/// The lock's key: a hash of the account's secret key, which only the code makes.
fn key(a: &Account) -> [u8; 32] {
    let (secret, _) = a.halves();
    Sha256::digest([b"hst-cloud/key/1/".as_slice(), &secret].concat()).into()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// F128: what an upload of `blob` into `a`'s box at unix second `at` carries to show it comes from the account (the
/// server refuses an upload without it): the public key, the time, and the account's signature over the box, the
/// time and the blob's hash (`tools/cloud-save/worker.js`), as header names and values.
pub fn upload_proof(a: &Account, blob: &[u8], at: i64) -> [(&'static str, String); 3] {
    let (secret, public) = a.halves();
    let what = format!("hst-cloud/put/1/{}/{at}/{}", box_id(a), hex(&Sha256::digest(blob)));
    let sig = iroh::SecretKey::from_bytes(&secret).sign(what.as_bytes());
    [("X-Key", hex(&public)), ("X-At", at.to_string()), ("X-Sig", hex(&sig.to_bytes()))]
}

/// `save` locked for the server: a fresh nonce, then the ciphertext.
pub fn seal(a: &Account, save: &Save) -> Vec<u8> {
    let nonce: [u8; NONCE] = iroh::SecretKey::generate().to_bytes()[..NONCE].try_into().expect("12 bytes");
    let text = serde_json::to_vec(save).unwrap_or_default();
    let mut out = nonce.to_vec();
    out.extend(Aes256Gcm::new(&key(a).into()).encrypt(Nonce::from_slice(&nonce), text.as_slice()).unwrap_or_default());
    out
}

/// The save in `blob`, if it was locked with `a`'s key and isn't damaged.
pub fn open(a: &Account, blob: &[u8]) -> Option<Save> {
    if blob.len() <= NONCE {
        return None;
    }
    let (nonce, body) = blob.split_at(NONCE);
    let text = Aes256Gcm::new(&key(a).into()).decrypt(Nonce::from_slice(nonce), body).ok()?;
    serde_json::from_slice(&text).ok()
}

/// A digest of `files`, to tell whether they changed.
pub fn digest(files: &Files) -> String {
    hex(&Sha256::digest(serde_json::to_vec(files).unwrap_or_default()))
}

/// What a fetched cloud copy means for the local files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The cloud's copy is newer: it replaces the local files.
    Take,
    /// The local files are newer (or the cloud has none): they go up.
    Send,
    /// Both hold the same.
    Keep,
}

/// The newest wins: local files that changed at `at` (0: not known, older than any cloud copy) with digest `hash`,
/// against the cloud's copy.
pub fn pick(hash: &str, at: i64, empty: bool, cloud: Option<&Save>) -> Pick {
    match cloud {
        None if empty => Pick::Keep,
        None => Pick::Send,
        Some(c) if digest(&c.files) == hash => Pick::Keep,
        Some(c) if c.at > at => Pick::Take,
        Some(_) => Pick::Send,
    }
}

/// The local files as last seen, under which box, and when they last changed.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Stamp {
    #[serde(rename = "b")]
    box_id: String,
    #[serde(rename = "h")]
    hash: String,
    #[serde(rename = "t")]
    at: i64,
}

/// One install's sync with the server.
#[derive(Clone)]
pub struct Cloud {
    inner: Arc<Mutex<Inner>>,
    url: String,
    stamp: PathBuf,
    backup: PathBuf,
    /// How often the local files are looked at, and how far apart sends are (µs).
    every: i64,
    gap: i64,
}

#[derive(Default)]
struct Inner {
    /// The box being synced (another account: start over).
    box_id: Option<String>,
    /// The cloud's copy was fetched and compared.
    fetched: bool,
    busy: bool,
    /// No fetch or send before this (after a failure).
    wait: i64,
    /// No look at the local files before this.
    next: i64,
    /// The last send's time.
    sent_at: i64,
    stamp: Option<Stamp>,
    /// The digest of what the cloud holds, as last fetched or sent.
    cloud: Option<String>,
    /// A newer cloud copy, for the menu to write.
    found: Option<Files>,
}

impl Cloud {
    /// A sync with the server at `url`, keeping its stamp and backup in folder `dir`.
    pub fn new(url: impl Into<String>, dir: impl Into<PathBuf>) -> Self {
        let dir = dir.into();
        Cloud { inner: Arc::default(), url: url.into(), stamp: dir.join(STAMP), backup: dir.join(BACKUP), every: CHECK_MICROS, gap: SEND_GAP_MICROS }
    }

    /// The same, looking and sending at once whenever asked (tests).
    pub fn eager(url: impl Into<String>, dir: impl Into<PathBuf>) -> Self {
        Cloud { every: 0, gap: 0, ..Self::new(url, dir) }
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn read_stamp(&self, box_id: &str) -> Option<Stamp> {
        let t = crate::store::read_to_string(&self.stamp).ok()?;
        serde_json::from_str::<Stamp>(&t).ok().filter(|s| s.box_id == box_id)
    }

    fn write_stamp(&self, s: &Stamp) {
        if let Err(e) = crate::store::write(&self.stamp, serde_json::to_string(s).unwrap_or_default()) {
            bevy::log::warn!("{}: {e}", self.stamp.display());
        }
    }

    /// Called now and again (every frame is fine) with account `a` and a way to read the local files: notes when they
    /// change, fetches the cloud's copy once, sends the files when they're newer. Returns a newer cloud copy's files
    /// for the caller to write in place of its own (once).
    pub fn tick(&self, a: &Account, local: impl FnOnce() -> Files) -> Option<Files> {
        let now = super::unix_micros();
        let mut s = self.inner();
        if let Some(f) = s.found.take() {
            return Some(f);
        }
        if now < s.next {
            return None;
        }
        s.next = now + self.every;
        let id = box_id(a);
        if s.box_id.as_deref() != Some(id.as_str()) {
            *s = Inner { box_id: Some(id.clone()), stamp: self.read_stamp(&id), next: s.next, ..Inner::default() };
        }
        if s.busy || now < s.wait {
            return None;
        }
        let files = local();
        let hash = digest(&files);
        let changed = match &mut s.stamp {
            // a box this install never synced: its files' age isn't known, so any cloud copy is newer
            None => {
                s.stamp = Some(Stamp { box_id: id.clone(), hash: hash.clone(), at: 0 });
                true
            }
            Some(st) if st.hash != hash => {
                (st.hash, st.at) = (hash.clone(), now);
                true
            }
            Some(_) => false,
        };
        let stamp = s.stamp.clone().unwrap_or_default();
        if changed {
            self.write_stamp(&stamp);
        }
        if !s.fetched {
            s.busy = true;
            drop(s);
            let (me, a) = (self.clone(), a.clone());
            super::daily::spawn(async move { me.fetched(&a, files, get(&me.url, &id).await) });
            return None;
        }
        if s.cloud.as_deref() == Some(hash.as_str()) || now - s.sent_at < self.gap || files.is_empty() {
            return None;
        }
        s.busy = true;
        s.sent_at = now;
        drop(s);
        self.send(a, Save { at: stamp.at.max(1), files }, hash);
        None
    }

    /// The fetch's answer: the cloud's copy taken, the local files sent, or nothing to do.
    fn fetched(&self, a: &Account, local: Files, r: Result<Option<Vec<u8>>, String>) {
        let mut s = self.inner();
        if s.box_id.as_deref() != Some(box_id(a).as_str()) {
            return;
        }
        s.busy = false;
        let blob = match r {
            Ok(b) => b,
            Err(e) => {
                bevy::log::info!("cloud save: {e}");
                s.wait = super::unix_micros() + RETRY_MICROS;
                return;
            }
        };
        let cloud = blob.as_deref().and_then(|b| {
            let save = open(a, b);
            if save.is_none() {
                bevy::log::warn!("cloud save: the stored copy can't be read; it will be replaced");
            }
            save
        });
        s.fetched = true;
        let Some(mut stamp) = s.stamp.clone() else { return };
        match pick(&stamp.hash, stamp.at, local.is_empty(), cloud.as_ref()) {
            Pick::Keep => s.cloud = Some(stamp.hash.clone()),
            Pick::Take => {
                let c = cloud.expect("a copy to take");
                if !local.is_empty()
                    && let Err(e) = crate::store::write(&self.backup, serde_json::to_string(&local).unwrap_or_default())
                {
                    bevy::log::warn!("{}: {e}", self.backup.display());
                }
                (stamp.hash, stamp.at) = (digest(&c.files), c.at);
                self.write_stamp(&stamp);
                (s.stamp, s.cloud, s.found) = (Some(stamp.clone()), Some(stamp.hash), Some(c.files));
            }
            Pick::Send => {
                // files of unknown age are sent as of now, so they win over the copies of installs that sync later
                if stamp.at == 0 {
                    stamp.at = super::unix_micros();
                    self.write_stamp(&stamp);
                    s.stamp = Some(stamp);
                }
                s.next = 0;
            }
        }
    }

    fn send(&self, a: &Account, save: Save, hash: String) {
        let (me, id, blob) = (self.clone(), box_id(a), seal(a, &save));
        let proof = upload_proof(a, &blob, super::unix_micros() / 1_000_000);
        super::daily::spawn(async move {
            let r = put(&me.url, &id, blob, proof).await;
            let mut s = me.inner();
            if s.box_id.as_deref() != Some(id.as_str()) {
                return;
            }
            s.busy = false;
            match r {
                Ok(()) => s.cloud = Some(hash),
                Err(e) => {
                    bevy::log::info!("cloud save: {e}");
                    s.wait = super::unix_micros() + RETRY_MICROS;
                }
            }
        });
    }

    /// Whether the cloud holds the local files as last seen (tests).
    pub fn in_step(&self) -> bool {
        let s = self.inner();
        s.fetched && !s.busy && s.cloud.is_some() && s.cloud.as_ref() == s.stamp.as_ref().map(|st| &st.hash)
    }
}

async fn timed<T>(f: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    n0_future::time::timeout(std::time::Duration::from_secs(TIMEOUT_SECS), f).await.map_err(|_| "timed out".to_string())?
}

/// The blob in box `id` (`None`: the box is empty).
async fn get(url: &str, id: &str) -> Result<Option<Vec<u8>>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
    timed(async {
        let r = crate::modstore::client().get(format!("{url}/v1/{id}")).send().await.map_err(|e| e.to_string())?;
        match r.status().as_u16() {
            404 => Ok(None),
            s if (200..300).contains(&s) => Ok(Some(r.bytes().await.map_err(|e| e.to_string())?.to_vec())),
            s => Err(format!("HTTP {s}")),
        }
    })
    .await
}

/// `blob` into box `id`, signed with `proof` (`upload_proof`).
async fn put(url: &str, id: &str, blob: Vec<u8>, proof: [(&'static str, String); 3]) -> Result<(), String> {
    if blob.len() > MAX_BYTES {
        return Err(format!("the save is {} bytes, over the server's {MAX_BYTES}", blob.len()));
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = rustls::crypto::ring::default_provider().install_default();
    timed(async {
        let mut req = crate::modstore::client().put(format!("{url}/v1/{id}"));
        for (name, value) in proof {
            req = req.header(name, value);
        }
        let r = req.body(blob).send().await.map_err(|e| e.to_string())?;
        match r.status().as_u16() {
            s if (200..300).contains(&s) => Ok(()),
            s => Err(format!("HTTP {s}")),
        }
    })
    .await
}

/// The game's sync: the server [`URL`] (or `HST_CLOUD_URL`; empty: off), its stamp in the per-user folder.
static GAME: Mutex<Option<Option<Cloud>>> = Mutex::new(None);

/// The game's cloud save, called from the menu now and again with a way to read the local files: with an account (and
/// a server), keeps the cloud's copy up to date and returns a newer one's files to write in place of the local ones.
pub fn sync(local: impl FnOnce() -> Files) -> Option<Files> {
    let a = super::account::current()?;
    let cloud = GAME
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(|| {
            let url = std::env::var("HST_CLOUD_URL").unwrap_or_else(|_| URL.to_string());
            let dir = crate::store::file(STAMP).parent().map(PathBuf::from).unwrap_or_default();
            (!url.trim().is_empty()).then(|| Cloud::new(url.trim().trim_end_matches('/'), dir))
        })
        .clone()?;
    cloud.tick(&a, local)
}

#[cfg(test)]
#[path = "cloud_save_tests.rs"]
mod tests;
