//! F113 / F122: the Profile pop-up's Account row and its pop-up: Make an account shows the code in its card, Copy
//! asks for the clipboard and shows Copied, Import code reads the clipboard (a code there opens Import code with Use /
//! Type it; none opens the code keys, whose Paste reads it again), a wrong code is refused, Remove account opens its
//! own pop-up with Keep it chosen first. The account in use is the game's own (one per process), so the tests that
//! touch it hold [`ACCOUNT_TESTS`].

use super::account::Paste;
use super::super::osk;
use super::*;
use crate::net::account;

/// Held by every test that makes, takes or forgets the process's account.
pub(super) static ACCOUNT_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

fn pop(m: &Menu) -> &super::account::Pop {
    m.club.account.as_ref().expect("the Account pop-up")
}

/// Home with the Account pop-up up (through the chip and the Profile pop-up's second row).
fn opened() -> Menu {
    let mut m = home();
    key(&mut m, |k| k.ok = true);
    key(&mut m, |k| k.down = true);
    assert_eq!(m.club.profile, Some(1));
    key(&mut m, |k| k.ok = true);
    m
}

#[test]
fn account_make_copy_and_import() {
    let _one = ACCOUNT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    account::forget();
    let mut m = opened();
    assert_eq!(pop(&m).row, 0, "on Make an account");
    assert!(legend_has(&m, "Choose") && legend_has(&m, "Back"));
    // Make an account: a fresh code in use
    key(&mut m, |k| k.ok = true);
    let first = account::current().expect("an account made");
    assert!(first.code().starts_with("HST-"));
    // Copy code (now the first row) asks for the clipboard; done, Copied shows a while
    key(&mut m, |k| k.ok = true);
    assert!(pop(&m).copy);
    m.account_copied(Some(true));
    assert!(!pop(&m).copy && pop(&m).copied > 0);
    // the browser's card took it instead: the line says to tap Copy there
    m.account_copied(None);
    assert!(pop(&m).note.is_some_and(|n| n.contains("card")));
    // Import code reads the clipboard; a code there (spaces and a line end around it) opens Import code
    key(&mut m, |k| k.down = true);
    key(&mut m, |k| k.ok = true);
    assert_eq!(pop(&m).paste, Paste::Ask);
    let other = account::Account::fresh();
    let mut out = Vec::new();
    m.account_pasted(Some(format!("  {}\n", other.code().to_lowercase())), false, &mut out);
    assert_eq!((pop(&m).paste, pop(&m).import.clone()), (Paste::No, Some((other.code(), 0))));
    assert!(legend_has(&m, "Choose"));
    // ○ backs out of it, the account untouched; again, then Use takes it
    key(&mut m, |k| k.back = true);
    assert!(pop(&m).import.is_none() && account::id() == Some(first.id()));
    m.account_pasted(Some(other.code()), false, &mut out);
    key(&mut m, |k| k.ok = true);
    assert_eq!((account::id(), pop(&m).import.as_ref()), (Some(other.id()), None));
    // Type it opens the keys with the clipboard's code in them, the cursor on Use
    m.account_pasted(Some(first.code()), false, &mut out);
    key(&mut m, |k| k.right = true);
    key(&mut m, |k| k.ok = true);
    assert_eq!(pop(&m).typing, Some((first.code(), osk::DONE)));
    assert!(legend_has(&m, "Use"));
    key(&mut m, |k| k.ok = true);
    assert_eq!((account::id(), m.account_code_typing()), (Some(first.id()), false));
}

#[test]
fn account_import_without_a_code_on_the_clipboard() {
    let _one = ACCOUNT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    account::forget();
    let mut m = opened();
    // Import code (the second row with no account): nothing on the clipboard opens the code keys
    key(&mut m, |k| k.down = true);
    key(&mut m, |k| k.ok = true);
    let mut out = Vec::new();
    m.account_pasted(Some("hello".into()), false, &mut out);
    assert!(m.account_code_typing() && pop(&m).import.is_none());
    // a wrong code typed buzzes and stays
    "HST-1234".chars().for_each(|c| m.account_code_type(Some(c)));
    m.club.account.as_mut().unwrap().typing.as_mut().unwrap().1 = osk::DONE;
    assert!(!legend_has(&m, "Use"), "Use only for a code");
    let out = key(&mut m, |k| k.ok = true);
    assert!(out.contains(&Effect::Sound(1)) && m.account_code_typing(), "{out:?}");
    // the keys' wide key is Paste: it reads the clipboard; still nothing there buzzes, a code fills the field
    m.club.account.as_mut().unwrap().typing.as_mut().unwrap().1 = osk::SPACE;
    key(&mut m, |k| k.ok = true);
    assert_eq!(pop(&m).paste, Paste::Ask);
    let mut out = Vec::new();
    m.account_pasted(None, false, &mut out);
    assert!(out.contains(&Effect::Sound(1)) && m.account_code_typing());
    // the browser wants another tap first: it says so and keeps waiting
    m.account_pasted(None, true, &mut out);
    assert_eq!(pop(&m).paste, Paste::Waiting);
    let code = account::Account::fresh();
    m.account_pasted(Some(code.code()), false, &mut out);
    assert_eq!(pop(&m).typing, Some((code.code(), osk::DONE)));
    // a code typed lower case, without dashes, is taken too
    m.club.account.as_mut().unwrap().typing.as_mut().unwrap().0.clear();
    code.code().replace('-', "").to_lowercase().chars().for_each(|c| m.account_code_type(Some(c)));
    key(&mut m, |k| k.ok = true);
    assert_eq!((account::id(), m.account_code_typing()), (Some(code.id()), false));
    // the keys' ○ closes them, the pop-up's ○ goes back to the Profile pop-up, the next ○ closes it
    key(&mut m, |k| k.down = true);
    key(&mut m, |k| k.ok = true);
    m.account_pasted(None, false, &mut Vec::new());
    assert!(m.account_code_typing());
    key(&mut m, |k| k.back = true);
    assert!(!m.account_code_typing() && m.club.account.is_some());
    key(&mut m, |k| k.back = true);
    assert_eq!((m.club.account.as_ref(), m.club.profile), (None, Some(1)));
    key(&mut m, |k| k.back = true);
    assert_eq!(m.club.profile, None);
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "ROBIN", "the name untouched");
    account::forget();
}

#[test]
fn account_remove_pop_up() {
    let _one = ACCOUNT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let made = account::make();
    let mut m = opened();
    // Remove account, the last row: its own pop-up, on Keep it
    key(&mut m, |k| k.up = true);
    assert_eq!(pop(&m).row, 2);
    key(&mut m, |k| k.ok = true);
    assert_eq!(pop(&m).removing, Some(0));
    assert!(legend_has(&m, "Move"));
    // Keep it closes it and keeps the account; ○ does too
    key(&mut m, |k| k.ok = true);
    assert_eq!((pop(&m).removing, account::id()), (None, Some(made.id())));
    key(&mut m, |k| k.ok = true);
    key(&mut m, |k| k.back = true);
    assert_eq!((pop(&m).removing, account::id()), (None, Some(made.id())));
    // its card's Copy (↑, or a tap) copies the code without removing it
    key(&mut m, |k| k.ok = true);
    key(&mut m, |k| k.up = true);
    key(&mut m, |k| k.ok = true);
    assert!(pop(&m).copy && account::id() == Some(made.id()));
    m.account_copied(Some(true));
    assert_eq!(m.account_code_choose(1), Some(2), "a tap on Remove");
    // Remove forgets it: back on the pop-up with no account, on Make an account
    key(&mut m, |k| k.ok = true);
    assert_eq!((pop(&m).removing, pop(&m).row, account::current()), (None, 0, None));
    assert!(pop(&m).note.is_some());
}
