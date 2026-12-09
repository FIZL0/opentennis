//! F113: account codes, the key they make and signed board entries.

use super::super::daily::{Entry, merged, on_doubles, readable, slot_of};
use super::*;

fn entry(id: &str, name: &str) -> Entry {
    Entry { name: name.into(), id: id.into(), character: 3, partner: None, names: None, mod_id: None, partner_mod: None, tiers: 4, games: [9, 5], rating: Some(70) }
}

/// A fresh code reads `HST-XXXX-XXXX-XXXX-XXXX` (80 bits of Crockford base 32), and typed back any which way it is
/// the same account: lower case, no dashes, spaces, without `HST`, O for 0 and I / L for 1.
#[test]
fn account_code_round_trip() {
    let a = Account::fresh();
    let code = a.code();
    assert_eq!(code.len(), 3 + 4 * 5, "{code}");
    assert!(code.starts_with("HST-") && code[4..].split('-').all(|g| g.len() == 4), "{code}");
    assert_ne!(Account::fresh().code(), code, "random");
    for typed in [code.clone(), code.to_lowercase(), code.replace('-', ""), code[4..].to_string(), code.replace('-', " ")] {
        assert_eq!(Account::from_code(&typed).as_ref().map(Account::id), Some(a.id()), "{typed}");
    }
    let b = Account::from_code("hst-0011-2233-4455-6611").unwrap();
    assert_eq!(Account::from_code("HST-OOII-2233-4455-66LL").map(|a| a.id()), Some(b.id()), "O is 0, I and L are 1");
    for bad in ["", "HST-0011-2233-4455", "HST-0011-2233-4455-667U", "HST-0011-2233-4455-66778", "hello"] {
        assert!(Account::from_code(bad).is_none(), "{bad}");
    }
}

/// The same code makes the same ID on every install (it's derived, nothing random kept), different codes different
/// IDs; an ID is a 52-character public key, the tag its first four characters.
#[test]
fn account_id_from_code() {
    let a = Account::from_code("HST-7K3Q-9XMF-2PDA-V4CE").unwrap();
    let again = Account::from_code("7k3q9xmf2pdav4ce").unwrap();
    assert_eq!(a.id(), again.id());
    assert_eq!(a.id().len(), ID_LEN);
    assert_ne!(Account::from_code("HST-7K3Q-9XMF-2PDA-V4CF").unwrap().id(), a.id());
    assert_eq!(a.tag(), format!("#{}", a.id()[..6].to_uppercase()));
    assert!(!format!("{a:?}").contains("7K3Q"), "the code never shows in logs");
}

/// A signed entry checks out on its day only; a changed name, score or ID, a missing signature or someone else's
/// signature are forgeries; an id from before accounts stays open. Read off the board, the signature comes off.
#[test]
fn account_signed_entries() {
    let (a, b) = (Account::fresh(), Account::fresh());
    let mut e = entry(&a.id(), "SUNNY");
    assert!(seal("20261209", &mut e, &a));
    assert_eq!(player(&e.id), a.id());
    assert_eq!(check("20261209", &e), Seal::Signed);
    assert_eq!(check("20261210", &e), Seal::Forged, "another day's board");
    assert_eq!(e.account_tag(), Some(a.tag()));
    let forged = |f: fn(&mut Entry)| {
        let mut x = e.clone();
        f(&mut x);
        check("20261209", &x)
    };
    assert_eq!(forged(|x| x.name = "SUNNY2".into()), Seal::Forged);
    assert_eq!(forged(|x| x.tiers = 5), Seal::Forged);
    assert_eq!(forged(|x| x.games = [10, 5]), Seal::Forged);
    assert_eq!(forged(|x| x.rating = Some(99)), Seal::Forged);
    assert_eq!(forged(|x| x.character = 7), Seal::Forged);
    assert_eq!(forged(|x| x.partner = Some(1)), Seal::Forged);
    assert_eq!(forged(|x| x.id = player(&x.id).to_string()), Seal::Forged, "no signature");
    assert_eq!(forged(|x| x.id = format!("{}.{}", player(&x.id), "AAAA")), Seal::Forged, "a broken signature");
    // b can't sign under a's ID, nor a's signature hold under b's
    let mut spoof = entry(&a.id(), "SUNNY");
    assert!(!seal("20261209", &mut spoof, &b));
    let mut theirs = entry(&b.id(), "SUNNY");
    seal("20261209", &mut theirs, &b);
    let sig = theirs.id.split_once('.').unwrap().1.to_string();
    assert_eq!(check("20261209", &Entry { id: format!("{}.{sig}", a.id()), ..theirs.clone() }), Seal::Forged);
    // an old id: open, no tag
    let old = entry("0123456789abcdef", "SUNNY");
    assert_eq!((check("20261209", &old), old.account_tag()), (Seal::Open, None));
    // the board's read: the forged one off, the signature off the ids
    let list = readable("20261209", vec![e.clone(), Entry { name: "FAKE".into(), ..e.clone() }, old.clone()]);
    let mut got: Vec<_> = list.iter().map(|x| (x.name.as_str(), x.id.as_str(), x.account_tag())).collect();
    got.sort();
    let id = a.id();
    let mut want = vec![("SUNNY", id.as_str(), Some(a.tag())), ("SUNNY", "0123456789abcdef", None)];
    want.sort();
    assert_eq!(got, want);
    // an unsigned name can't put on a tag of its own
    let fake = Entry { name: format!("SUNNY {}", a.tag()), ..entry("fedcba9876543210", "") };
    let list = readable("20261209", vec![fake]);
    assert_eq!((list[0].name.clone(), list[0].account_tag()), (format!("SUNNY {}", &a.tag()[1..]), None));
}

/// A Doubles daily's (`p`) and a team's (`t`) entries sign under the account too and keep their boards; the slot and
/// one-entry-per-player go by the ID, not the signature (a second run's new signature replaces the first run).
#[test]
fn account_entries_keep_slots_and_boards() {
    let a = Account::fresh();
    let mut pair = Entry { partner: Some(4), ..entry(&format!("{}p", a.id()), "SUNNY & Computer") };
    let slot = slot_of(&pair.id);
    assert!(seal("d", &mut pair, &a));
    assert_eq!((check("d", &pair), slot_of(&pair.id), on_doubles(&pair)), (Seal::Signed, slot, true));
    let mut team = Entry { partner: Some(4), ..entry(&format!("{}t", a.id()), "SUNNY & ROBIN") };
    assert!(seal("d", &mut team, &a));
    assert_eq!((check("d", &team), on_doubles(&team)), (Seal::Signed, false));
    let mut odd = entry(&format!("{}x", a.id()), "SUNNY");
    seal("d", &mut odd, &a);
    assert_eq!(check("d", &odd), Seal::Forged, "only p or t after an ID");
    let (mut one, mut two) = (entry(&a.id(), "SUNNY"), Entry { tiers: 6, ..entry(&a.id(), "SUNNY") });
    seal("d", &mut one, &a);
    seal("d", &mut two, &a);
    assert_ne!(one.id, two.id);
    let v = merged(vec![one], two.clone());
    assert_eq!(v, [two], "one entry a player, the better run");
}

/// The brief's check, over the real relays: install 1 makes an account and puts its name on the account's record;
/// install 2 types the code, finds the same name and ID, and its signed run shows on the (test) board under that
/// name, ID and tag. Run by hand: `cargo test -p hst-base account_live -- --ignored` (it writes the pkarr relays).
#[test]
#[ignore = "writes the pkarr relays"]
fn account_live_second_install() {
    let rt = crate::runtime();
    let one = Account::fresh();
    let text = serde_json::to_string(&Record { name: "F113 TEST".into() }).unwrap();
    rt.block_on(super::super::relay_put_as(&one.key, "account name", &text)).unwrap();
    // the second install knows only the code
    let two = Account::from_code(&one.code().to_lowercase()).unwrap();
    assert_eq!(two.id(), one.id());
    let got = rt.block_on(super::super::relay_get_at(&two.key.public())).unwrap().expect("the name record");
    let name = serde_json::from_str::<Record>(&got.0).unwrap().name;
    assert_eq!(name, "F113 TEST");
    let day = super::super::daily::today();
    let mut e = entry(&two.id(), &name);
    assert!(seal(&day, &mut e, &two));
    let board = rt.block_on(super::super::daily::post(&day, e)).unwrap();
    let mine = board.iter().find(|x| x.id == one.id()).expect("on the board under the ID");
    assert_eq!((mine.name.as_str(), mine.account_tag()), ("F113 TEST", Some(one.tag())));
}
