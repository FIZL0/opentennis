//! F32b: who serves first when the setup leaves it to chance. The menus (and online, the host) throw their own dice
//! for it, never the match's generators. Players go in menu order (1P..4P): singles 1P against 2P, doubles 1P and 2P
//! against 3P and 4P.

/// The match slot (`--first-server`) of menu player `p` (0-3): doubles seats the teams' players alternately.
pub fn slot_of(p: usize, doubles: bool) -> u8 {
    if doubles { [0, 2, 1, 3][p & 3] } else { p.min(1) as u8 }
}

/// The Random draw: one of the players on court (2, or 4 in doubles), as menu player, picked by `dice`. Only when both
/// sides have a person on them (`human` by menu player); with a side all computer players it is `None`, and 1P's side
/// serves as in the original.
pub fn random(human: &[bool], doubles: bool, dice: u64) -> Option<usize> {
    let n = if doubles { 4 } else { 2 };
    let side = |s: usize| (0..n).filter(|&p| p * 2 / n == s).any(|p| human.get(p).copied().unwrap_or(false));
    (side(0) && side(1)).then(|| ((dice >> 24) % n as u64) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_first_server_needs_a_person_on_both_sides() {
        assert_eq!(random(&[true, false], false, 7), None, "against the computer: 1P's side serves");
        assert_eq!(random(&[true, true, false, false], true, 7), None, "two people on one side");
        let drawn = |human: &[bool], doubles| (0..64u64).filter_map(|d| random(human, doubles, d << 24)).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(drawn(&[true, true], false), [0, 1].into());
        assert_eq!(drawn(&[true, false, true, false], true), [0, 1, 2, 3].into(), "computer partners can be drawn too");
        assert_eq!([0, 1, 2, 3].map(|p| slot_of(p, true)), [0, 2, 1, 3]);
        assert_eq!([0, 1].map(|p| slot_of(p, false)), [0, 1]);
    }
}
