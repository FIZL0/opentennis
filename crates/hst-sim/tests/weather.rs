use hst_data::exe::Release;
use hst_data::fixture;
use hst_sim::weather::{schedule, Mt, Odds, Rand, Wind};

/// Each release's recorded match schedule, as in RAM (match object +0xd8 weathers, +0x11c speed/direction pairs),
/// out of the shared MT19937 seeded with a newlib `rand()` output, under that disc's court odds and wind. US and
/// European: slot 5's match (court 10, doubles, 4 games, 1 set), seeded with output 0x28c7c4a1, the one 2641 calls
/// before the match seed (research/journal/2026-10-07-p17-court-rendering/scripts/p17k_seed_search.py walks the LCG
/// back from the live state). Japanese: its bot match (`fixtures/ram/jp-match.bin`: court 2, singles, 4 games, 1 set),
/// seeded with output 0x78fe0e7d, the 30 886th from boot (found by trying each output before the state's seed until
/// one drew its whole schedule, weathers and wind directions); court 2 is windless there.
#[test]
fn slot5_schedule_from_the_game_generator() {
    struct Recorded {
        court: u32,
        players: i32,
        seed: u32,
        weathers: &'static str,
        degrees: [i32; 65],
        speed: f32,
    }
    const US: Recorded = Recorded {
        court: 10,
        players: 4,
        seed: 0x28c7_c4a1,
        weathers: "00000000000000000000000000000000111000110000000000000000000000001",
        degrees: [
            315, 0, 315, 0, 0, 0, 315, 315, 45, 315, 0, 0, 45, 45, 45, 315, 45, 45, 45, 315, 0, 45, 45, 45, 315, 45, 0, 45, 315, 45, 315, 0, 0, 45, 45,
            315, 315, 45, 45, 0, 0, 45, 45, 315, 315, 0, 315, 45, 0, 315, 45, 0, 315, 45, 315, 315, 0, 315, 315, 315, 0, 315, 45, 315, 315,
        ],
        speed: 2.0,
    };
    const JAPAN: Recorded = Recorded {
        court: 2,
        players: 2,
        seed: 0x78fe_0e7d,
        weathers: "01100000000000000000000000000000000000000000000000010000000000000",
        degrees: [
            180, 225, 135, 180, 135, 180, 225, 225, 225, 135, 180, 225, 180, 225, 225, 180, 225, 135, 135, 225, 135, 225, 180, 135, 180, 225, 180, 180,
            180, 135, 135, 180, 225, 180, 180, 225, 135, 225, 180, 225, 225, 180, 180, 180, 225, 135, 180, 180, 135, 180, 225, 135, 135, 180, 225, 225,
            225, 225, 135, 180, 225, 135, 180, 135, 180,
        ],
        speed: 0.0,
    };
    for disc in fixture::discs() {
        let r = match disc.release {
            Release::Us | Release::Europe => &US,
            Release::Japan => &JAPAN,
        };
        eprintln!("on {}", disc.name());
        let mut iso = disc.iso();
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let exe = hst_data::exe::Game::new(&cnf, &bin).unwrap();
        let o = exe.weather_odds(r.court);
        let odds = Odds { cloudy: o[0], cloudy_len: [o[1], o[2]], rain: o[3], rain_len: [o[4], o[5]], no_border: o[7] != 0, heavy: o[8] != 0 };
        let ((directions, speed), (chance, kind)) = (exe.wind(r.court), exe.gusts(r.court));
        let wind = Wind { chance, kind, directions, speed };
        let mut mt = Mt::new(r.seed);
        let s = schedule(&odds, &wind, 4, 1, r.players, || mt.next());
        let weathers: String = s.iter().map(|g| char::from(b'0' + g.weather)).collect();
        assert_eq!(weathers, r.weathers, "{}", disc.name());
        assert_eq!(s.map(|g| g.degrees as i32), r.degrees, "{}", disc.name());
        assert!(s.iter().all(|g| g.speed == r.speed), "{}", disc.name());
    }
}

/// newlib's rand: state 1 at boot; and the match seed (0x387a9ad) sits 2641 outputs after the schedule's.
#[test]
fn rand_chain() {
    let mut r = Rand(0xa8c7_c4a1_ec47_6463);
    for _ in 0..2640 {
        r.next();
    }
    assert_eq!(r.next(), 0x387_a9ad);
    assert_eq!(Rand::default().next(), (0x5851_f42d_4c95_7f2eu64 >> 32) as u32 & 0x7fff_ffff);
}
