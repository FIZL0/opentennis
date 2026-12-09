//! B932: a saved online match resumed with other players. The lobby may change a seat's character, costume, hand or
//! handicap before Resume; the match is then set up for the new line-up and picks up at the save's score (the same
//! sets, games, points, server, receiver and ends), the point played from its serve. With the line-up unchanged the
//! save's whole state goes in, as before.

use bevy::prelude::*;

use super::save_game::{MatchSave, Setup};
use super::{Game, snapshot};

/// Puts `save` into the match `w` just set up: its whole state when the players are the save's, else its score only.
pub(super) fn resume(w: &mut World, save: &MatchSave) -> Result<(), String> {
    let now = Setup::of(w, Vec::new()).ok_or("no match set up")?;
    if same_players(&now, &save.head.setup) {
        return snapshot::decode(w, &save.state);
    }
    let fresh = snapshot::save(w);
    let decoded = snapshot::decode(w, &save.state);
    let score = w.get_resource::<Game>().map(|g| g.score.clone());
    snapshot::restore(w, &fresh);
    decoded?;
    let score = score.ok_or("no match set up")?;
    let mut g = w.resource_mut::<Game>();
    at_score(&mut g, score);
    info!("online: the saved match resumes at its score with the players changed");
    Ok(())
}

/// The players the match was set up with are `b`'s: characters, costumes, hands, handicaps and mods alike (who's a
/// person doesn't count: the save's state takes who's human as it is now).
fn same_players(a: &Setup, b: &Setup) -> bool {
    (&a.chars, &a.outfits, a.swap_hands, a.handicaps, &a.mods) == (&b.chars, &b.outfits, b.swap_hands, b.handicaps, &b.mods)
}

/// The match `g` at `score` (taken at a point's start): the point set up again from its serve, as a let replays it.
fn at_score(g: &mut Game, score: hst_sim::score::Score) {
    g.score = hst_sim::score::Score { let_: true, second_serve: false, ..score };
    g.rally.let_ = true;
    super::next_point(g, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the players' looks and data count, not who's a person.
    #[test]
    fn the_players_are_their_characters_costumes_hands_and_handicaps() {
        let a = Setup { chars: vec![3, 5, 7, 9], outfits: vec![1, 0, 0, 0], ..Setup::default() };
        assert!(same_players(&a, &Setup { humans: [true, true, false, false], ..a.clone() }));
        for b in [
            Setup { chars: vec![3, 11, 7, 9], ..a.clone() },
            Setup { outfits: vec![1, 2, 0, 0], ..a.clone() },
            Setup { swap_hands: [false, true, false, false], ..a.clone() },
            Setup { handicaps: [0, 1, 0, 0].map(crate::grades::Handicap::from_weights), ..a.clone() },
        ] {
            assert!(!same_players(&a, &b), "{b:?}");
        }
    }
}
