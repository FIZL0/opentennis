//! F113: the Profile pop-up's Account code row: Make an account code shows a code and the ID's tag, I have a code
//! takes a code typed on the keys (refusing anything else), Stop using this code needs a second press. One test: the
//! account in use is the game's own (one per process), so its steps run in order.

use super::super::osk;
use super::*;
use crate::net::account;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

fn home() -> Menu {
    let cfg = crate::net::Online { name: "ROBIN".into(), ..Default::default() };
    let net = super::super::online::View { cfg: Some(cfg), ..Default::default() };
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.sel = m.main_at(Row::Profile);
    m
}

fn key(m: &mut Menu, f: fn(&mut Press)) -> Vec<Effect> {
    m.step(Dev::Keys, press(f))
}

fn legend_has(m: &Menu, w: &str) -> bool {
    m.profile_legend().is_some_and(|v| v.iter().any(|&(_, x)| x == w))
}

#[test]
fn account_code_rows() {
    account::forget();
    let mut m = home();
    // the chip, then Account code (the second row)
    key(&mut m, |k| k.ok = true);
    key(&mut m, |k| k.down = true);
    assert_eq!(m.club.profile, Some(1));
    key(&mut m, |k| k.ok = true);
    assert_eq!(m.club.account.as_ref().map(|p| p.row), Some(0), "its pop-up, on Make an account code");
    assert!(legend_has(&m, "Choose") && legend_has(&m, "Back"));
    // Make an account code: a fresh code in use
    key(&mut m, |k| k.ok = true);
    let a = account::current().expect("an account made");
    assert!(a.code().starts_with("HST-"));
    let first = a.id();
    // Enter another code: the keys; a wrong code buzzes and stays
    key(&mut m, |k| k.ok = true);
    assert!(m.account_code_typing());
    "HST-1234".chars().for_each(|c| m.account_code_type(Some(c)));
    m.club.account.as_mut().unwrap().typing.as_mut().unwrap().1 = osk::DONE;
    assert!(!legend_has(&m, "Use"), "Use only for a code");
    let out = key(&mut m, |k| k.ok = true);
    assert!(out.contains(&Effect::Sound(1)) && m.account_code_typing(), "{out:?}");
    // a real code typed lower case, without dashes: taken, the keys down
    let other = account::Account::fresh();
    m.club.account.as_mut().unwrap().typing.as_mut().unwrap().0.clear();
    other.code().replace('-', "").to_lowercase().chars().for_each(|c| m.account_code_type(Some(c)));
    assert!(legend_has(&m, "Use"));
    key(&mut m, |k| k.ok = true);
    assert!(!m.account_code_typing());
    assert_eq!(account::id(), Some(other.id()));
    assert_ne!(account::id(), Some(first));
    // Stop using this code: the first press only asks
    key(&mut m, |k| k.down = true);
    key(&mut m, |k| k.ok = true);
    assert_eq!((account::id(), m.club.account.as_ref().unwrap().stopping), (Some(other.id()), true));
    key(&mut m, |k| k.ok = true);
    assert_eq!(account::current(), None, "the second press forgets it");
    // the keys' ○ closes them, the pop-up's ○ goes back to the Profile pop-up, the next ○ closes it
    key(&mut m, |k| k.down = true);
    key(&mut m, |k| k.ok = true);
    assert!(m.account_code_typing());
    key(&mut m, |k| k.back = true);
    assert!(!m.account_code_typing() && m.club.account.is_some());
    key(&mut m, |k| k.back = true);
    assert_eq!((m.club.account.as_ref(), m.club.profile), (None, Some(1)));
    key(&mut m, |k| k.back = true);
    assert_eq!(m.club.profile, None);
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "ROBIN", "the name untouched");
}
