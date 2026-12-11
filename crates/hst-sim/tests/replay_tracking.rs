//! B1086: instant replays never track on the fixed cameras 0xe, 0xf and 0x10 (bug reports 20261210-153355 and
//! -153449: a replay held one for seconds, missing the play). Where a replay's tracking pair names one, the pair's
//! other camera stands in, or the moving tracking camera 0x8 (0x9 with more than two players) when both are fixed.

mod discs;
use hst_data::exe::Game;
use hst_sim::cutaway::ReplayPicks;

const FIXED: std::ops::RangeInclusive<u8> = 0xe..=0x10;

#[test]
fn replays_never_track_on_a_fixed_camera() {
    for disc in discs::present() {
        let mut iso = disc.iso();
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let lists = Game::new(&cnf, &bin).unwrap().replay_cameras();
        eprintln!("{}: tracking pairs {:x?}", disc.name(), lists.tracking);
        for players in [2, 4] {
            let mut picks = ReplayPicks::new(lists.clone());
            for replay in 0..10 {
                for _ in 0..4 {
                    let n = picks.tracking(replay, players);
                    assert!(!FIXED.contains(&n), "{}: replay {replay} tracks on fixed camera {n:#x}", disc.name());
                    assert!(n != 0, "{}: replay {replay} tracks on no camera", disc.name());
                }
            }
        }
    }
}

/// Both cameras of a pair fixed: the moving tracking camera, 0x9 with four players.
#[test]
fn an_all_fixed_pair_tracks_on_the_moving_camera() {
    for disc in discs::present() {
        let mut iso = disc.iso();
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let mut lists = Game::new(&cnf, &bin).unwrap().replay_cameras();
        lists.tracking = [[0xe, 0xf], [0x10, 0], [0xf, 0x6], [0x7, 0x10], [0x6, 0x7]];
        let mut picks = ReplayPicks::new(lists.clone());
        let got: Vec<u8> = (0..5).flat_map(|r| [picks.tracking(r, 2), picks.tracking(r, 2)]).collect();
        assert_eq!(got, [8, 8, 8, 8, 6, 6, 7, 7, 6, 7], "{}", disc.name());
        let mut picks = ReplayPicks::new(lists);
        assert_eq!(picks.tracking(0, 4), 9, "{}", disc.name());
    }
}
