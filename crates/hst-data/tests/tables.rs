//! Every release's program reads the same way (M163a): each disc's tables come out equal to the US disc's except
//! where its release differs (a per-release table: the Japanese disc's own tuning, the European disc's two retimed
//! camera script times), its files answer to the US names, and it plays. Each disc present runs
//! (`hst_data::fixture::discs`); the US one is the reference.

use hst_data::exe::{Game, Menu, Release, bank_volumes, court_plates, sound_tables, stereo_tables};
use hst_data::fixture;
use hst_data::iso::Iso;

/// The disc's program files: `SYSTEM.CNF`, the GAME and MENU overlays, the boot program.
struct Program([Vec<u8>; 4]);

impl Program {
    fn read(iso: &mut Iso) -> Self {
        Program(["SYSTEM.CNF", "ZZBIN/GAME.BIN", "ZZBIN/MENU.BIN", Release::Us.boot()].map(|f| iso.read(f).unwrap()))
    }
    fn game(&self) -> Game<'_> {
        Game::new(&self.0[0], &self.0[1]).unwrap()
    }
    fn menu(&self) -> Menu<'_> {
        Menu::new(&self.0[0], &self.0[2]).unwrap()
    }
    fn boot(&self) -> &[u8] {
        &self.0[3]
    }
}

/// Every table `Game` reads, as text, keyed by what it is.
fn tables(g: &Game) -> Vec<(String, String)> {
    let mut t: Vec<(String, String)> = Vec::new();
    let mut put = |k: String, v: String| t.push((k, v));
    let p = g.shot_params();
    put("shot base".into(), format!("{:?}", (p.base, p.kinds, p.middle_mix)));
    for (r, w) in p.weights.chunks(31).enumerate() {
        put(format!("shot weights {r}"), format!("{w:?}"));
    }
    for c in 0..14 {
        put(format!("shot_variants {c}"), format!("{:?}", g.shot_variants(c)));
        put(format!("shot_effects {c}"), format!("{:?}", g.shot_effects(c)));
        put(format!("umpire_side {c}"), format!("{:?}", g.umpire_side(c)));
    }
    // material ids past 121 are no material: whatever program bytes follow the table
    put("misc".into(), format!("{:?}", (g.line_margin(), &g.surfaces()[..122], g.bounce_looks(), g.foot(), g.bounce_debris(), g.tornado_fade(), g.tornado_floor())));
    put("court_margins".into(), format!("{:?}", g.court_margins()));
    put("second_toss".into(), format!("{:?}", g.second_toss()));
    put("serve_miss".into(), format!("{:?}", g.serve_miss()));
    // a camera shot's bytes 64..68 are a pointer into the program (which sits elsewhere in each release), unused
    let shots: Vec<_> = g.camera_shots().into_iter().map(|mut s| (s.record.splice(64..68, [0; 4]).count(), s)).collect();
    put("camera".into(), format!("{:?}", (shots, g.cutaway_lists(), g.replay_cameras())));
    for l in [0u8, 1, 2, 3, 4, 0xb] {
        for u in 0..4 {
            for s in 0..2 {
                put(format!("umpire_words {l} {u} {s}"), format!("{:?}", g.umpire_words(l, u, s)));
            }
        }
    }
    for c in 0..13u32 {
        put(format!("court {c}"), format!("{:?}", (g.npc_roster(c), g.walkers(c), g.player_light(c))));
    }
    for c in 1..13u32 {
        put(format!("wind {c}"), format!("{:?}", (g.wind(c), g.gusts(c))));
        put(format!("weather_odds {c}"), format!("{:?}", g.weather_odds(c)));
    }
    put("looks".into(), format!("{:?}", (g.rain_clouds(), g.weather_looks(), g.surf_bearings(), g.cheer_sprites(), g.ball_routes(), g.ball_sounds())));
    put("voices".into(), format!("{:?}", (g.deciding_voices(), g.hud_colours())));
    for ty in 0..53u8 {
        put(format!("trigger {ty}"), format!("{:?}", (g.emitter(ty), g.trigger_model(ty), g.trigger(ty))));
    }
    for v in 0..2u8 {
        for u in 0..2u8 {
            put(format!("scoreboard {v} {u}"), format!("{:?}", g.scoreboard_timing(v, u)));
        }
    }
    t
}

/// Which of [`tables`] differ from the US release's on `release`'s disc: on the Japanese disc its own tuning
/// (M163a's journal lists each); on the European one, two camera script times retuned for 50 Hz (a few hundredths of
/// a second shorter: presentation only, kept), its shot records' per-frame amounts being stored ×1.2 but read back as
/// the US values to the bit.
fn differs(release: Release, key: &str) -> bool {
    match release {
        Release::Us => false,
        Release::Europe => key == "camera",
        Release::Japan => japan_differs(key),
    }
}

fn japan_differs(key: &str) -> bool {
    let n = |k: &str| key.strip_prefix(k).map(|r| r.trim().to_string());
    // its rain is likelier on these courts
    if let Some(c) = n("weather_odds") {
        return ["1", "2", "4", "5", "6", "10"].contains(&c.as_str());
    }
    // its umpire speaks only Japanese, whatever language is asked for
    if let Some(r) = n("umpire_words") {
        return !r.starts_with("11 ") && !r.starts_with("5 ");
    }
    // its characters' shot blend weights, all but character 12's (rows 3.. are characters 0..)
    if let Some(r) = n("shot weights") {
        return (3..17).contains(&r.parse::<usize>().unwrap()) && r != "15";
    }
    // no missed-serve table
    key == "serve_miss"
}


/// Each disc's tables against the US disc's: equal but for [`differs`]; the boot program's sound and court tables
/// and the character select's grades equal everywhere. The shot records come back as the US values to the bit (the
/// European disc stores them ×1.2 for 50 Hz). Each plays: the Japanese one by its own rules (M163a1a), the European
/// one at 60 Hz on regenerated trajectory tables, offline.
#[test]
fn tables_read_as_the_us_ones_but_for_each_releases_own() {
    let discs = fixture::discs();
    let Some(us_disc) = discs.first() else { return };
    let us = Program::read(&mut us_disc.iso());
    let (us_game, us_elf, us_menu) = (us.game(), us.boot(), us.menu());
    let us_tables = tables(&us_game);
    let bits = |b: &[f32]| b.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    for disc in &discs {
        let mut iso = disc.iso();
        let own = Program::read(&mut iso);
        let (game, elf, menu) = (own.game(), own.boot(), own.menu());
        let name = disc.name();
        // under HST_DISC_EU the "US" disc is the European one with the US disc lent: it reads as the US one
        assert_eq!(game.release(), disc.release, "{name}");
        assert!(iso.playable().is_ok(), "{name}");
        assert_eq!(game.release().regenerated_shots(), disc.release == Release::Europe, "{name}");
        assert_eq!(bits(&game.shot_params().base), bits(&us_game.shot_params().base), "{name}");
        let wrong: Vec<String> = us_tables.iter().zip(tables(&game)).filter(|((k, a), (_, b))| (a == b) == differs(disc.release, k)).map(|((k, _), _)| k.clone()).collect();
        assert!(wrong.is_empty(), "{name}: unexpected (in)equality: {wrong:?}");
        assert_eq!(sound_tables(elf).unwrap(), sound_tables(us_elf).unwrap(), "{name}");
        assert_eq!(stereo_tables(elf).unwrap(), stereo_tables(us_elf).unwrap(), "{name}");
        assert_eq!(bank_volumes(elf).unwrap(), bank_volumes(us_elf).unwrap(), "{name}");
        assert_eq!(court_plates(elf).unwrap(), court_plates(us_elf).unwrap(), "{name}");
        assert_eq!(menu.grades(), us_menu.grades(), "{name}");
        if disc.release == Release::Japan {
            // no missed-serve table; its umpire's word timing is the US table's Japanese row
            assert_eq!(game.serve_miss(), [[0; 3]; 3]);
            assert_eq!(game.umpire_words(0, 0, 0), us_game.umpire_words(0xb, 0, 0));
        }
    }
}

/// Every disc answers to the US file names: the boot program, a language archive, a motion archive and a voice set.
/// The Japanese disc keeps its motions and voices under other names (both in its motions archive) and maps them.
#[test]
fn files_answer_to_the_us_names() {
    for disc in fixture::discs() {
        let mut iso = disc.iso();
        let name = disc.name();
        assert_eq!(&iso.read(Release::Us.boot()).unwrap()[..4], b"\x7fELF", "{name}");
        assert!(iso.read("AZUMA/INPANE/INPANE.XB0").is_ok(), "{name}");
        let motions = iso.read("PCANI/PC00ANI.XB").unwrap();
        let voices = iso.read("SND/VOICE/PC/PC03VCE5.XB0").unwrap();
        if disc.release == Release::Japan {
            assert_eq!(motions, iso.read("PCANI/PC00ANI0.XB").unwrap());
            assert_eq!(voices, iso.read("PCANI/PC03ANI5.XB").unwrap());
        }
        assert!(iso.read("NOT/THERE.XB0").is_err(), "{name}");
    }
}

/// Archive `data`'s entries (lower-case names), decoded, sorted.
fn entries(data: &[u8]) -> Vec<(String, Vec<u8>)> {
    let arc = hst_data::xb::Archive::parse(data).unwrap();
    let mut v: Vec<_> = arc.entries.iter().map(|e| (e.name.to_ascii_lowercase(), arc.read(e).unwrap())).collect();
    v.sort();
    v
}

/// M174: the European disc with the US disc lent to it (`crossplay::lend`, a player with both) plays the US game: it
/// digests as the US disc; its program, shot tables (both copies), character data and courts read as the US ones (court
/// 3's plant layout and its two European-only sign models included); its menus, text, voices, mode pictures and court 5's
/// drawn models stay its own. It plays, is still the European disc, and reads as itself again once nothing is lent.
#[test]
fn the_european_disc_plays_the_us_game_with_the_us_disc_lent() {
    if std::env::var_os("HST_DISC_EU").is_some() {
        return eprintln!("skipped: HST_DISC_EU already lends the US disc");
    }
    let discs = fixture::discs();
    let Some(eu_disc) = discs.iter().find(|d| d.release == Release::Europe) else {
        // the Japanese disc plays by its own rules: what the US disc lends it is checked in `crossplay`'s own tests
        return eprintln!("skipped: no European disc");
    };
    let (mut bare, mut us) = (eu_disc.iso(), discs[0].iso());
    // a link of its own, so the other tests read the European disc alone
    let link = std::env::temp_dir().join(format!("hst-lend-{}.iso", std::process::id()));
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(eu_disc.path.canonicalize().unwrap(), &link).unwrap();
    struct Gone(std::path::PathBuf);
    impl Drop for Gone {
        fn drop(&mut self) {
            hst_data::crossplay::unlend(&self.0);
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let _gone = Gone(link.clone());
    let us_digest = hst_data::digest::of(&mut us).unwrap();
    assert_eq!(hst_data::crossplay::lend(&link, &discs[0].path), Ok(us_digest));
    assert!(hst_data::crossplay::lent(&link));
    let mut eu = Iso::open(&link).unwrap();
    assert_eq!(hst_data::digest::of(&mut Iso::open_own(&link).unwrap()), Ok(us_digest));

    // the program: the US one (shot records as stored, the two camera script times, every table)
    let (us_cnf, us_bin) = (us.read("SYSTEM.CNF").unwrap(), us.read("ZZBIN/GAME.BIN").unwrap());
    let (cnf, bin) = (eu.read("SYSTEM.CNF").unwrap(), eu.read("ZZBIN/GAME.BIN").unwrap());
    assert!(cnf == us_cnf && bin == us_bin);
    let game = Game::new(&cnf, &bin).unwrap();
    assert_eq!(game.release(), Release::Us);
    assert_eq!(tables(&game), tables(&Game::new(&us_cnf, &us_bin).unwrap()));
    assert!(eu.playable().is_ok());
    assert!(eu.read("ZZBIN/MENU.BIN").unwrap() == us.read("ZZBIN/MENU.BIN").unwrap());
    // still the European disc: its own serial, boot program (whose tables are the US ones) and edition
    assert_eq!(eu.read_disc("SYSTEM.CNF").unwrap(), bare.read("SYSTEM.CNF").unwrap());
    assert!(eu.read(Release::Us.boot()).unwrap() == bare.read(Release::Us.boot()).unwrap());
    assert_eq!(hst_data::discs::Edition::of(&mut eu), Some(hst_data::discs::Edition::Europe));

    // shot tables, both copies, every character: the US ones
    for c in 0..14 {
        for ab in ["A", "B"] {
            let p = format!("TRAJ/TRAJ{c:02}{ab}.XB");
            assert!(entries(&eu.read(&p).unwrap()) == entries(&us.read(&p).unwrap()), "{p}");
        }
        let p = format!("SAITOU/TRAJ/TRAJPC{c:02}.XB");
        if us.files.contains_key(&p) {
            assert!(eu.read(&p).unwrap() == us.read(&p).unwrap(), "{p}");
            assert!(bare.read(&p).unwrap() != us.read(&p).unwrap(), "{p}: the European copy is timed for 50 Hz");
        }
    }
    // court 3: the US plant layout; the European-only signs it places are gone, its pictures stay the disc's own
    for p in ["COURT/03/HOL01.XB", "COURT/03/SSN1/HOL01.XB"] {
        let (got, want, own) = (entries(&eu.read(p).unwrap()), entries(&us.read(p).unwrap()), entries(&bare.read(p).unwrap()));
        let data = |v: &[(String, Vec<u8>)]| v.iter().filter(|(n, _)| !n.ends_with(".mti")).cloned().collect::<Vec<_>>();
        assert!(data(&got) == data(&want), "{p}");
        assert!(own.iter().any(|(n, _)| n.contains("banktitle")) && !got.iter().any(|(n, _)| n.contains("banktitle.mdl")), "{p}");
    }
    // presentation stays European: menus and their text, voices, the mode screens' pictures, court 5's drawn figures
    for p in ["MENU/MENU00B.XB0", "SND/VOICE/PC/PC03VCE0.XB0", "SAITOU/HSMODE/HSM.XB0", "COURTSET/05/HOLE01.XB"] {
        let own = bare.read(p).unwrap();
        assert!(eu.read(p).unwrap() == own, "{p}");
    }
    for p in ["SAITOU/HSMODE/HSM.XB0", "COURTSET/05/HOLE01.XB"] {
        assert!(us.read(p).unwrap() != bare.read(p).unwrap(), "{p}: the US disc's differs");
    }

    drop(_gone);
    assert!(!hst_data::crossplay::lent(&link));
}
