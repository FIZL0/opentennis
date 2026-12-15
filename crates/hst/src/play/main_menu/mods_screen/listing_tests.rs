//! B1074: the mods folder read off the main thread ([`Listing`], [`prime_with`]) leaves the store pages as a plain
//! [`prime`] does.
use super::*;

#[test]
fn listing_read_ahead_primes_like_a_refresh() {
    let pack = root().join("t_listing_pack");
    crate::modfs::add(&pack.join("mod.json"), br#"{"standard": 1, "kind": "textures", "id": "t_listing_pack", "name": "Listing Pack"}"#.to_vec().into());
    crate::modfs::add(&pack.join("textures/court/net-0123456789abcdef.png"), b"png".to_vec().into());
    let (mut plain, mut ahead) = (Menu::default(), Menu::default());
    prime(&mut plain);
    prime_with(&mut ahead, Listing::read(root()));
    let ids = |l: &[Mod]| l.iter().map(|m| m.dir.clone()).collect::<Vec<_>>();
    assert!(ids(&ahead.add.textures).contains(&pack));
    assert_eq!((ids(&ahead.add.list), ids(&ahead.add.courts), ids(&ahead.add.umpires), ids(&ahead.add.textures)), (ids(&plain.add.list), ids(&plain.add.courts), ids(&plain.add.umpires), ids(&plain.add.textures)));
    assert_eq!(ahead.add.packs, plain.add.packs);
    assert_eq!(ahead.add.inst, plain.add.inst);
    assert_eq!(ahead.add.have, plain.add.have);
}
