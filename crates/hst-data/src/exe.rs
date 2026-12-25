//! Tuning data that only exists inside the game program (the GAME overlay, `ZZBIN/GAME.BIN`), read from the
//! user's own disc at runtime.
//!
//! This is the one place that knows retail locations, and only for *data*: each read names what it is, the
//! disc is identified first ([`Release`]), and nothing here is code addresses or game logic.
//!
//! Reads are written against the US 1.00 program (SCUS-97610). Another release keeps the same tables in the same
//! order, shifted: its [`Layout`] says by how much from each US location on, and which tables it doesn't have. A new
//! read has to be checked on every release (`tests/tables.rs`): a table the other releases moved or lack needs a
//! line in their layouts.

use crate::xb::Error;

/// A retail release the remaster plays from, told apart by the boot line in its `SYSTEM.CNF`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Release {
    /// Hot Shots Tennis, USA (SCUS-97610), the release the remaster is proven against.
    Us,
    /// Minna no Tennis, Japan (SCPS-15113): the same game an update earlier, with its own tuning in a few tables
    /// (shot blends, rain odds, AI and trajectory files) and no strong-toss serve error table.
    Japan,
    /// Everybody's Tennis, Europe (SCES-54535): the US game rebuilt for 50 Hz. Its program data is the US data with
    /// the per-frame shot amounts ×1.2 ([`Game::shot_params`] gives them back as the US values) and its trajectory
    /// tables re-solved for 50 Hz. Alone, the remaster plays it at 60 Hz on tables regenerated from them
    /// (`hst_sim::shot::powered::regen`): close to the US game, not the original.
    Europe,
}

/// Where one release keeps what this module reads.
struct Layout {
    name: &'static str,
    /// Its main program, as named on the disc and in SYSTEM.CNF's boot line.
    boot: &'static str,
    boot_size: usize,
    /// From each US location on (ascending), how far the boot program's data lies from the US one's.
    boot_shift: &'static [(usize, isize)],
    /// GAME overlay: size and load address.
    game_size: usize,
    game_load: u32,
    /// From each US location on (ascending), how far this release's GAME overlay data lies from the US one's in the
    /// file; `None` where it has no such table.
    game_shift: &'static [(u32, Option<i32>)],
    /// MENU overlay: size, load address, and where the character grades are.
    menu_size: usize,
    menu_load: u32,
    grades: u32,
    /// B1179: where the MENU overlay keeps the character select's names, for a release whose menus have no text
    /// table of their own (the US and European ones name them in it).
    names: Option<u32>,
    /// The umpire's word countdowns exist for the Japanese language only (the US program's language 0xb).
    japanese_umpire_only: bool,
}

const US: Layout = Layout {
    name: "SCUS-97610 US 1.00",
    boot: "SCUS_976.10",
    boot_size: 864_720,
    boot_shift: &[(0, 0)],
    // Metrowerks header "MWo3", overlay id 2
    game_size: 0x10_0280,
    game_load: 0x32_2d00,
    game_shift: &[(0, Some(0))],
    // "MWo3", overlay id 3, loaded where GAME.BIN loads
    menu_size: 0x7_1e00,
    menu_load: 0x32_2d00,
    grades: 0x38_d310,
    names: None,
    japanese_umpire_only: false,
};

const JAPAN: Layout = Layout {
    name: "SCPS-15113 Japan 1.00",
    boot: "SCPS_151.13",
    boot_size: 873_936,
    boot_shift: &[(0, 0x1df0), (0x1b_b880, 0x1de0), (0x1b_d038, 0x1e00), (0x1c_e970, 0x2430)],
    game_size: 0xf_ff80,
    game_load: 0x32_4900,
    game_shift: &[
        (0, Some(0x5e0)),
        // strong-toss serve error: not in this release
        (0x3f_c760, None),
        (0x3f_c980, Some(0x5a0)),
        (0x40_40b0, Some(0x5b0)),
        // umpire word countdowns: only the Japanese language's (`japanese_umpire_only`)
        (0x41_3e20, None),
        (0x41_4910, Some(-0x540)),
        (0x41_4b40, None),
        (0x41_4f28, Some(-0x928)),
        (0x41_5000, Some(-0x920)),
        (0x41_6650, Some(-0x860)),
        (0x41_aec0, Some(-0x480)),
        (0x41_dac0, Some(-0x430)),
        (0x41_e410, Some(-0x460)),
        (0x41_eee0, Some(-0x3b0)),
        (0x42_1e80, Some(-0x2e0)),
    ],
    menu_size: 0x7_a680,
    menu_load: 0x32_4900,
    grades: 0x39_1ed0,
    names: Some(0x39_9940),
    japanese_umpire_only: true,
};

/// The releases, in the order they are recognised.
const RELEASES: [Release; 3] = [Release::Us, Release::Japan, Release::Europe];

/// The European release: the US data shifted as a whole (its program loads elsewhere), the per-frame shot amounts
/// scaled for 50 Hz ([`Game::shot_params`]). Its boot program's tables sit in two runs.
const EUROPE: Layout = Layout {
    name: "SCES-54535 Europe 1.00",
    boot: "SCES_545.35",
    boot_size: 949_968,
    boot_shift: &[(0, 0x7100), (0x1c_e970, 0x1_4d00)],
    game_size: 0x10_0400,
    game_load: 0x33_7a00,
    game_shift: &[(0, Some(0x180))],
    menu_size: 0x7_2780,
    menu_load: 0x33_7a00,
    grades: 0x3a_2970,
    names: None,
    japanese_umpire_only: false,
};

impl Release {
    /// The release whose `SYSTEM.CNF` this is.
    pub fn of(system_cnf: &[u8]) -> Result<Self, Error> {
        let cnf = String::from_utf8_lossy(system_cnf);
        let boot = cnf.lines().find(|l| l.trim_start().starts_with("BOOT2")).unwrap_or_default();
        if let Some(r) = RELEASES.into_iter().find(|r| boot.contains(r.layout().boot)) {
            return Ok(r);
        }
        Err(Error("unsupported disc: Hot Shots Tennis USA (SCUS-97610) is the one the game plays".into()))
    }

    /// Whether a match can be played from it. All three play: the Japanese one by its own earlier build's rules
    /// (`hst_sim::build`, task M163a1), checked against a bot match on that disc (M163a1a); the European one at 60 Hz
    /// on regenerated trajectory tables ([`Release::regenerated_shots`]: close, not exact; online its digest meets
    /// only other European discs), or exactly as the US game when the player's US disc lends it its data
    /// (`crossplay::lend`, M174: the disc then reads as the US release). An `Err` names why a release can't play;
    /// none do today.
    pub fn playable(self) -> Result<(), Error> {
        match self {
            Release::Us | Release::Japan | Release::Europe => Ok(()),
        }
    }

    /// Its trajectory tables are timed for another tick rate: a 60 Hz match on it regenerates them, so it plays
    /// close to the original, not exactly (the European disc, 50 Hz).
    pub fn regenerated_shots(self) -> bool {
        self == Release::Europe
    }

    fn layout(self) -> &'static Layout {
        match self {
            Release::Us => &US,
            Release::Japan => &JAPAN,
            Release::Europe => &EUROPE,
        }
    }

    /// Its serial, region and version (`"SCUS-97610 US 1.00"`), as [`crate::iso::KNOWN_PACKS`] names it.
    pub fn name(self) -> &'static str {
        self.layout().name
    }

    /// Its main program's file name (`SCUS_976.10`).
    pub fn boot(self) -> &'static str {
        self.layout().boot
    }

    /// The release whose main program this is (by its size and load segment).
    fn of_boot(elf: &[u8]) -> Result<Self, Error> {
        let elf_ok = elf.get(..4) == Some(b"\x7fELF") && elf.get(0x3c..0x40) == Some(&0x10_0000u32.to_le_bytes());
        RELEASES
            .into_iter()
            .find(|r| elf_ok && elf.len() == r.layout().boot_size)
            .ok_or_else(|| Error("the main program does not match a supported release (SCUS_976.10 US 1.00, SCPS_151.13 Japan 1.00, SCES_545.35 Europe)".into()))
    }
}

/// The 50 Hz program's shot records back at 60 Hz: the per-frame amounts (record fields 0 and 1, the launch's
/// per-frame speeds, 7 the launch spin and 9 the first-bounce spin, every one that isn't zero) are the US values
/// ×1.2, which ÷1.2 and rounded to six significant digits gives back exactly (all 151 of them, `tests/tables.rs`).
fn sixty_hz(base: &mut [f32]) {
    for (i, v) in base.iter_mut().enumerate() {
        if matches!(i % 13, 0 | 1 | 7 | 9) && *v != 0.0 {
            *v = format!("{:.5e}", *v as f64 / 1.2).parse::<f64>().unwrap() as f32;
        }
    }
}

/// The step `table` takes at US location `at`: its last entry at or before it.
fn shift<A: PartialOrd + Copy, S: Copy>(table: &[(A, S)], at: A) -> S {
    table.iter().rev().find(|&&(from, _)| from <= at).unwrap_or(&table[0]).1
}

/// Whether `bin` is an "MWo3" overlay with this id, size and load address.
fn overlay(bin: &[u8], id: u32, size: usize, load: u32) -> bool {
    bin.len() == size && bin.get(..4) == Some(b"MWo3") && bin.get(4..8) == Some(&id.to_le_bytes()) && bin.get(8..12) == Some(&load.to_le_bytes())
}

/// The GAME overlay of a supported disc.
pub struct Game<'a> {
    bin: &'a [u8],
    release: Release,
}

impl<'a> Game<'a> {
    /// `system_cnf` and `game_bin` are `SYSTEM.CNF` and `ZZBIN/GAME.BIN` from the disc.
    pub fn new(system_cnf: &[u8], game_bin: &'a [u8]) -> Result<Self, Error> {
        let release = Release::of(system_cnf)?;
        let l = release.layout();
        if !overlay(game_bin, 2, l.game_size, l.game_load) {
            return Err(Error(format!("GAME.BIN does not match the {} overlay", l.name)));
        }
        Ok(Self { bin: game_bin, release })
    }

    /// The disc's release.
    pub fn release(&self) -> Release {
        self.release
    }

    /// `len` bytes of the table the US program keeps at `addr`, wherever this release keeps it.
    /// A read that runs over a place where this release's data moves (bytes it inserted or left out) is put
    /// together piece by piece, so it comes out as the US bytes would.
    fn at(&self, addr: u32, len: usize) -> Vec<u8> {
        let l = self.release.layout();
        let end = addr + len as u32;
        let mut out = Vec::with_capacity(len);
        let mut a = addr;
        while a < end {
            let moved = shift(l.game_shift, a).unwrap_or_else(|| panic!("{}: no table at the US program's {a:#x}", l.name));
            let next = l.game_shift.iter().map(|&(from, _)| from).find(|&from| from > a).map_or(end, |from| from.min(end));
            let o = ((a - US.game_load) as i64 + moved as i64) as usize;
            out.extend_from_slice(&self.bin[o..o + (next - a) as usize]);
            a = next;
        }
        out
    }
    /// `len` bytes at `addr` in this release's own address space (a pointer read from one of its tables).
    fn own(&self, addr: u32, len: usize) -> &'a [u8] {
        let o = (addr - self.release.layout().game_load) as usize;
        &self.bin[o..o + len]
    }
    fn f32s(&self, addr: u32, n: usize) -> Vec<f32> {
        self.at(addr, n * 4).as_chunks::<4>().0.iter().map(|&c| f32::from_le_bytes(c)).collect()
    }
    fn f32(&self, addr: u32) -> f32 {
        self.f32s(addr, 1)[0]
    }

    /// Shot parameter source data (see `hst_sim::params`).
    pub fn shot_params(&self) -> ShotParamSource {
        self.shot_params_at(60)
    }

    /// `shot_params` for a match at `hz`: at 50 a European disc's table as it is on the disc (its own 50 Hz
    /// speeds, for a match played at 50 Hz), at 60 rescaled to 60 Hz as `shot_params` does.
    pub fn shot_params_at(&self, hz: u32) -> ShotParamSource {
        let mut base = self.f32s(0x40_4810, 4 * 0x451);
        if self.release == Release::Europe && hz != 50 {
            sixty_hz(&mut base);
        }
        ShotParamSource {
            // per shot class: 0x451 floats = up to 5 kinds × 0xdd floats = 17 records × 13 floats
            base,
            kinds: self.at(0x40_3b90, 16).as_chunks::<4>().0.iter().map(|&c| i32::from_le_bytes(c)).collect(),
            // 17 rows of 0x7c bytes; rows 3..16 (= character + 3) hold the blend weights
            weights: (0..17).flat_map(|r| self.f32s(0x40_3f60 + r * 0x7c, 0x7c / 4)).collect(),
            middle_mix: self.f32(0x41_0a18),
        }
    }

    /// A character's shot variants (the `up1`/`dw1`/`dw2`/`dw3` trajectory tables): 0x48-byte entries, ended by
    /// a zero weight. The 13-float record in each entry is blank on disc; `hst_sim::params` builds it.
    pub fn shot_variants(&self, character: usize) -> Vec<ShotVariant> {
        let mut at = 0x40_8e60 + character as u32 * 0x8b8;
        let mut out = Vec::new();
        loop {
            let e = self.at(at, 0x10);
            let weight = f32::from_le_bytes(e[8..12].try_into().unwrap());
            if weight == 0.0 {
                return out;
            }
            let kind = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            out.push(ShotVariant { class: e[0] as usize, kind, weight, uses: e[12..16].try_into().unwrap() });
            at += 0x48;
        }
    }

    /// A character's shot effects (one 0x7c-byte row per character).
    pub fn shot_effects(&self, character: usize) -> ShotEffects {
        let row = 0x40_40d0 + character as u32 * 0x7c;
        let f = |o: u32| self.f32(row + o);
        ShotEffects { bend: [f(0x24), f(0x28), f(0x2c)], curve: f(0x30), up1_slice: f(0x38) != 0.0, turn: f(0x40) }
    }

    /// Tolerance the line calls add to every court line (metres).
    pub fn line_margin(&self) -> f32 {
        self.f32(0x40_3bec)
    }

    /// How the ball bounces off each collision material id (256 rows of 16 bytes).
    pub fn surfaces(&self) -> Vec<Surface> {
        self.at(0x41_0b70, 256 * 16)
            .as_chunks::<16>().0.iter()
            .map(|r| Surface {
                court: r[0] != 0,
                special: r[1] != 0,
                restitution: f32::from_le_bytes(r[4..8].try_into().unwrap()),
                spin_loss: f32::from_le_bytes(r[8..12].try_into().unwrap()),
                effect: r[12],
                sound: r[13],
            })
            .collect()
    }

    /// Per court (13) how ball bounces look on it: the dust and the mark colours and whether dust puffs rise.
    pub fn bounce_looks(&self) -> Vec<BounceLook> {
        let rgb = |r: &[u8], o: usize| std::array::from_fn(|k| f32::from_le_bytes(r[o + 4 * k..o + 4 * k + 4].try_into().unwrap()));
        self.at(0x41_5000, 13 * 0x90).as_chunks::<0x90>().0.iter().map(|r| BounceLook { dust: rgb(r, 0), mark: rgb(r, 0x60), puffs: r[0x80] != 0 }).collect()
    }

    /// The running players' footstep effects: per character (0..13) the step rule, the dry and wet puff rows,
    /// the puffs' speed decay and wind share, and per court (13) its footprints.
    pub fn foot(&self) -> Foot {
        let i = |a: u32| i32::from_le_bytes(self.at(a, 4).try_into().unwrap());
        let row = |a: u32| FootPuff {
            fade_in: i(a),
            fade_out: i(a + 4),
            fade_out2: i(a + 8),
            alpha: i(a + 0xc),
            alpha2: i(a + 0x10),
            size: self.f32(a + 0x14),
            grow: self.f32(a + 0x18),
            speed: self.f32(a + 0x1c),
            rise: self.f32(a + 0x20),
            ring_size: [self.f32(a + 0x24), self.f32(a + 0x28)],
            ring_speed: [self.f32(a + 0x2c), self.f32(a + 0x30)],
            ring_rise: self.f32(a + 0x34),
        };
        let steps = (0..14u32)
            .map(|c| {
                let t = 0x41_1620 + c * 0x144;
                FootStep { cooldown: i(0x41_1520 + c * 0xc), lift: self.f32(0x41_1524 + c * 0xc), runs: self.at(t, 56).iter().map(|&b| b != 0).collect(), scale: self.f32s(t + 0x38, 53), burst: self.at(t + 0x10c, 56).iter().map(|&b| b != 0).collect() }
            })
            .collect();
        let rgb = |r: &[u8], o: usize| std::array::from_fn(|k| f32::from_le_bytes(r[o + 4 * k..o + 4 * k + 4].try_into().unwrap()));
        let n = |r: &[u8], o: usize| i32::from_le_bytes(r[o..o + 4].try_into().unwrap());
        let courts = self
            .at(0x41_5000, 13 * 0x90)
            .as_chunks::<0x90>().0.iter()
            .map(|r| FootCourt {
                dusty: r[0x80] != 0,
                prints: r[0x83] != 0,
                print_rgb: [rgb(r, 0x40), rgb(r, 0x50)],
                print_alpha: [n(r, 0x70), n(r, 0x74)],
                print_life: [n(r, 0x78), n(r, 0x7c)],
                grass: r[0x81] != 0,
                clay: r[0x82] != 0,
                blade_rgb: [rgb(r, 0x10), rgb(r, 0x20)],
                clod_rgb: rgb(r, 0x30),
            })
            .collect();
        let pair = |a: u32| [self.f32(a), self.f32(a + 4)];
        let bits = |a: u32| DebrisRow {
            reach: self.f32(a),
            spread: self.f32(a + 4),
            speed: pair(a + 8),
            power: self.f32(a + 0x10),
            decay: self.f32(a + 0x14),
            size: pair(a + 0x18),
            shrink: self.f32(a + 0x20),
            fall: self.f32(a + 0x24),
            offset: [pair(a + 0x28), pair(a + 0x30)],
            spin: [pair(a + 0x38), pair(a + 0x40), pair(a + 0x48)],
            push: self.f32(a + 0x50),
        };
        let cells = |a: u32| std::array::from_fn(|k| [i(a + 4 * k as u32), i(a + 0x10 + 4 * k as u32)]);
        let debris = Debris { rows: [bits(0x41_13f0), bits(0x41_1444)], cells: [cells(0x41_15d0), cells(0x41_1600)], lift: self.f32(0x41_15f0), sink: self.f32(0x41_1510) };
        Foot { steps, puffs: [row(0x41_14a0), row(0x41_14d8)], decay: self.f32(0x41_13d8), wind: self.f32(0x41_13e0), courts, debris }
    }

    /// The ball's bounce debris (B680): bits per burst and the clod and blade rows (the same layout as the dive
    /// debris' rows, its own values), and a blade's sink per frame. Clods and blades share the dive debris' cells
    /// and least fall speed ([`Foot::debris`]).
    pub fn bounce_debris(&self) -> BounceDebris {
        let i = |a: u32| i32::from_le_bytes(self.at(a, 4).try_into().unwrap());
        let pair = |a: u32| [self.f32(a), self.f32(a + 4)];
        let row = |a: u32| DebrisRow {
            reach: self.f32(a),
            spread: self.f32(a + 4),
            speed: pair(a + 8),
            power: self.f32(a + 0x10),
            decay: self.f32(a + 0x14),
            size: pair(a + 0x18),
            shrink: self.f32(a + 0x20),
            fall: self.f32(a + 0x24),
            offset: [pair(a + 0x28), pair(a + 0x30)],
            spin: [pair(a + 0x38), pair(a + 0x40), pair(a + 0x48)],
            push: self.f32(a + 0x50),
        };
        BounceDebris { counts: [i(0x41_6720), i(0x41_6778)], rows: [row(0x41_6724), row(0x41_677c)], sink: self.f32(0x41_67d0) }
    }

    /// Frames the ball's wind tornado takes to fade out once grown.
    pub fn tornado_fade(&self) -> i32 {
        i32::from_le_bytes(self.at(0x41_6650, 4).try_into().unwrap())
    }

    /// The lowest alpha (0..128) the tornado's slow-motion in-between frames draw at.
    pub fn tornado_floor(&self) -> i32 {
        i32::from_le_bytes(self.at(0x41_6658, 4).try_into().unwrap())
    }

    /// How far inside the court lines shots are pulled: per shot class (serve, stroke, volley, smash) and kind
    /// (0..4) the margins (across, along) for a shot mode ≥ 0 then < 0; and per character (0..13) the widest
    /// sideline margin a short angled topspin stroke can get.
    pub fn court_margins(&self) -> ([[[f32; 4]; 5]; 4], [f32; 14]) {
        let m = self.f32s(0x40_8d20, 80);
        let lines = std::array::from_fn(|c| std::array::from_fn(|k| std::array::from_fn(|j| m[c * 20 + k * 4 + j])));
        (lines, self.f32s(0x41_09c4, 14).try_into().unwrap())
    }

    /// Per character (0..13) the volley-class launch blend below which it plays from its `dw2` tables.
    pub fn down2_blend(&self) -> [f32; 14] {
        self.f32s(0x3f_c980, 14).try_into().unwrap()
    }

    /// Per character (0..13) the computer player's chance (%) of a strong toss on a second serve (else weak).
    pub fn second_toss(&self) -> [i32; 14] {
        std::array::from_fn(|k| i32::from_le_bytes(self.at(0x41_e410 + 4 * k as u32, 4).try_into().unwrap()))
    }

    /// The strong toss's serve mistiming error (cm) per skill level 0..2: depth, along the stick, random sideways.
    /// The Japanese release has no such table: zero there (task M163a1 checks what its serve does instead).
    pub fn serve_miss(&self) -> [[i32; 3]; 3] {
        if self.release == Release::Japan {
            return [[0; 3]; 3];
        }
        std::array::from_fn(|l| std::array::from_fn(|k| i32::from_le_bytes(self.at(0x3f_c760 + 12 * l as u32 + 4 * k as u32, 4).try_into().unwrap())))
    }

    /// The match's scripted camera shots (cut-aways after a point, court views): per shot number its 0xbc-byte
    /// record and its script of (op, value) pairs up to the end op 0x1a. The scripts are stored back to back.
    pub fn camera_shots(&self) -> Vec<CameraShot> {
        let mut at = 0x40_1d30;
        (0..CAMERA_SHOTS)
            .map(|n| {
                let mut script = Vec::new();
                loop {
                    let e = self.at(at, 8);
                    at += 8;
                    if e[0] == 0x1a {
                        break;
                    }
                    script.push((e[0], f32::from_le_bytes(e[4..8].try_into().unwrap())));
                }
                CameraShot { record: self.at(0x3f_cde0 + n as u32 * 0xbc, 0xbc).to_vec(), script }
            })
            .collect()
    }

    /// The shot numbers the post-point cut-away cycles through: a point, a game-ending point, a doubles team
    /// reaction.
    pub fn cutaway_lists(&self) -> [Vec<u8>; 3] {
        [self.at(0x3f_cce0, 6).to_vec(), self.at(0x3f_cce8, 4).to_vec(), self.at(0x3f_ccf0, 7).to_vec()]
    }

    /// The instant replay's camera shots: see [`ReplayCameras`].
    pub fn replay_cameras(&self) -> ReplayCameras {
        let pair = |a: u32| -> [u8; 2] { self.at(a, 2).try_into().unwrap() };
        let three = |a: u32| -> [u8; 3] { self.at(a, 3).try_into().unwrap() };
        let short = |a: u32| i16::from_le_bytes(self.at(a, 2).try_into().unwrap());
        ReplayCameras {
            by_type: [
                self.at(0x3f_cc98, 7).to_vec(),
                self.at(0x3f_cca0, 9).to_vec(),
                self.at(0x3f_ccb0, 6).to_vec(),
                self.at(0x3f_ccb8, 5).to_vec(),
                self.at(0x3f_ccc0, 2).to_vec(),
            ],
            tracking: std::array::from_fn(|k| pair(0x3f_ccc8 + 2 * k as u32)),
            end: [three(0x3f_cc80), three(0x3f_cc88)],
            serve: three(0x3f_ccd8),
            windows: std::array::from_fn(|k| (short(0x3f_ca6c + 0x38 * k as u32), short(0x3f_ca6e + 0x38 * k as u32))),
        }
    }

    /// The umpire's word countdowns in ticks (after this long her next word plays even if the last still
    /// sounds): score words (program 0, 14 keys) and announcements (program 2, 5 keys), for the game's language
    /// setting `language`, umpire `umpire` (0..5) and her voice set `set` (0..2).
    pub fn umpire_words(&self, language: u8, umpire: u8, set: u8) -> ([i32; 14], [i32; 5]) {
        let japanese = language == 0xb || self.release.layout().japanese_umpire_only;
        let l = if japanese { 5 } else { language as u32 };
        let (u, v) = (umpire as u32, set as u32);
        let i = |a, k: u32| i32::from_le_bytes(self.at(a + 4 * k, 4).try_into().unwrap());
        (
            std::array::from_fn(|k| i(0x41_3e20 + l * 0x230 + u * 0x70 + v * 0x38, k as u32)),
            std::array::from_fn(|k| i(0x41_4b40 + l * 0xc8 + u * 0x28 + v * 0x14, k as u32)),
        )
    }

    /// Per court (0..12): the umpire's chair is on the side that mirrors her turns.
    pub fn umpire_side(&self, court: usize) -> bool {
        self.at(0x41_3e08 + court as u32, 1)[0] != 0
    }

    /// Court `court`'s (1-based) creature roster: which `npcNN` entry becomes which background figure, in the
    /// game's order (the first entry with a creature's name wins).
    pub fn npc_roster(&self, court: u32) -> Vec<NpcEntry> {
        let n = i32::from_le_bytes(self.at(0x41_27e0 + 4 * court, 4).try_into().unwrap()).max(0) as u32;
        (0..n)
            .filter_map(|k| {
                let e = self.at(0x41_2820 + court * 0xc0 + k * 12, 12);
                let name = u32::from_le_bytes(e[0..4].try_into().unwrap());
                (name != 0).then(|| {
                    let s = self.own(name, 16);
                    NpcEntry { name: String::from_utf8_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(16)]).into(), kind: e[4] }
                })
            })
            .collect()
    }

    /// Court `court`'s six walking spectators (npc00..npc05): model number, animation set, and whether they also
    /// come out in doubles.
    pub fn walkers(&self, court: u32) -> [[u8; 3]; 6] {
        let t = self.at(0x41_39c0 + court * 0x12, 0x12);
        std::array::from_fn(|k| [t[3 * k], t[3 * k + 1], t[3 * k + 2]])
    }

    /// Court `court`'s wind (1..11): the directions it may blow from (degrees, the game picks one at random; none
    /// allowed = 0) and its speed (0 = calm).
    pub fn wind(&self, court: u32) -> (Vec<f32>, f32) {
        let row = self.at(0x41_cf90 + (court - 1) * 0x14, 0x14);
        let i32_at = |o: usize| i32::from_le_bytes(row[o..o + 4].try_into().unwrap());
        let degrees = self.at(0x41_d070, 32).as_chunks::<4>().0.iter().map(|&c| i32::from_le_bytes(c) as f32).collect::<Vec<_>>().into_iter();
        let allowed: Vec<f32> = degrees.zip(&row[8..16]).filter(|(_, f)| **f != 0).map(|(d, _)| d).collect();
        let speed = if i32_at(0) > 0 { i32_at(0x10) as f32 } else { 0.0 };
        (if allowed.is_empty() { vec![0.0] } else { allowed }, speed)
    }

    /// Court `court`'s (1..11) gust odds: the chance per set of a gusty set and how gusty it is (0..2).
    pub fn gusts(&self, court: u32) -> (i32, i32) {
        let row = self.at(0x41_cf90 + (court - 1) * 0x14, 8);
        (i32::from_le_bytes(row[..4].try_into().unwrap()), i32::from_le_bytes(row[4..].try_into().unwrap()))
    }

    /// The heavy-rain weathers' (3, 5) cloud layout: how many clouds, and the square's half-width and lowest and highest
    /// y in cloud units (the other weathers' are code: the court's count, 50, −5, −10).
    pub fn rain_clouds(&self) -> (usize, [f32; 3]) {
        let n = i32::from_le_bytes(self.at(0x3f_bf40, 4).try_into().unwrap());
        (n.max(0) as usize, self.f32s(0x3f_bf44, 3).try_into().unwrap())
    }

    /// Court `court`'s (1..11) weather odds: cloudy chance, its min and max length, rain chance, its min and max
    /// length, (unused), no cloudy border, heavy rain.
    pub fn weather_odds(&self, court: u32) -> [i32; 9] {
        let row = self.at(0x41_ce00 + (court - 1) * 0x24, 0x24);
        std::array::from_fn(|k| i32::from_le_bytes(row[4 * k..4 * k + 4].try_into().unwrap()))
    }

    /// Court `court`'s (1..11) light for the players: ambient and light factors (× the court light's RGB), the third
    /// light's factor and a fog value.
    pub fn player_light(&self, court: u32) -> [f32; 4] {
        self.f32s(0x41_dac0 + court * 16, 4).try_into().unwrap()
    }

    /// Each weather's (0..5) look row: sky, bg and far fog amounts, fog z range (−1 = the court's own), light scale.
    pub fn weather_looks(&self) -> [[f32; 6]; 6] {
        let v = self.f32s(0x3f_c060, 36);
        std::array::from_fn(|w| std::array::from_fn(|k| v[6 * w + k]))
    }

    /// Trigger creature type `ty`'s (0..53) sound (program 7 key, −1 none) and, for the types that play it now and
    /// then, the mean gap between plays in ticks and the gap's jitter.
    pub fn emitter(&self, ty: u8) -> EmitterRow {
        let row = self.at(0x41_aec0 + 0x74 * ty as u32, 0x74);
        EmitterRow {
            sound: i32::from_le_bytes(self.at(0x41_c6e4 + 0x18 * ty as u32, 4).try_into().unwrap()),
            base: i16::from_le_bytes(row[0x54..0x56].try_into().unwrap()),
            jitter: f32::from_le_bytes(row[0x58..0x5c].try_into().unwrap()),
        }
    }

    /// A trigger creature type's model under `data/azuma/trgCreMdl/`: the model's stem, the stem of its other files,
    /// and its clip count (0 none, 1 `<base>.ANI`, else `<base>_a.ANI`, `<base>_b.ANI`); `None` where it has no model.
    pub fn trigger_model(&self, ty: u8) -> Option<(String, String, u8)> {
        let r = self.at(0x41_c6d0 + 0x18 * ty as u32, 0x18);
        let s = |o: usize| {
            let a = u32::from_le_bytes(r[o..o + 4].try_into().unwrap());
            let s = if a == 0 { &[0][..] } else { self.own(a, 32) };
            String::from_utf8_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(32)]).into_owned()
        };
        let mdl = u32::from_le_bytes(r[0..4].try_into().unwrap());
        (ty < 53 && mdl != 0).then(|| (s(0).split('.').next().unwrap_or_default().into(), s(4), if r[8] != 0 { r[9] } else { 0 }))
    }

    /// Court 2's surf (trigger type 8): each of its four stereo loops' starting bearing (whole degrees), by spawn.
    pub fn surf_bearings(&self) -> [i32; 4] {
        let r = self.at(0x41_cbe0, 16);
        std::array::from_fn(|k| i32::from_le_bytes(r[4 * k..4 * k + 4].try_into().unwrap()))
    }

    /// A trigger creature type's parameter row (the part the creature engine uses).
    pub fn trigger(&self, ty: u8) -> TriggerRow {
        let r = self.at(0x41_aec0 + 0x74 * ty as u32, 0x74);
        let h = |o: usize| i16::from_le_bytes([r[o], r[o + 1]]);
        let f = |o: usize| f32::from_le_bytes(r[o..o + 4].try_into().unwrap());
        TriggerRow {
            start: r[0],
            mode: r[1],
            stage: h(8),
            exact: r[0xa] != 0,
            reverse_roll: r[0xc] != 0,
            reset_wait: (h(0xe), f(0x10)),
            end_wait: (h(0x14), f(0x18)),
            retarget: r[0x1c] != 0,
            speed: f(0x20),
            steer: f(0x24),
            every: (h(0x28), f(0x2c)),
            pause: (h(0x30), f(0x34)),
            snap: r[0x38] as i8,
            wake: r[0x3a] != 0,
            repeat: (h(0x3c), f(0x40)),
            orient: r[0x45],
            near: [f(0x48), f(0x4c)],
            stages: h(0x50),
            idle: (h(0x54), f(0x58)),
            sound: i32::from_le_bytes(self.at(0x41_c6e4 + 0x18 * ty as u32, 4).try_into().unwrap()),
            rearm: r[0x6c] != 0,
            // the ball-hit obstacles' speed blocks (half-extents, then the km/h)
            hit_kmh: match ty {
                14 => self.f32s(0x41_cc00, 1)[0],
                21 => self.f32s(0x41_cc20, 1)[0],
                38 => self.f32s(0x41_cc40, 1)[0],
                43 => self.f32s(0x41_cc60, 1)[0],
                _ => 0.0,
            },
        }
    }

    /// Court 4's passing ball (trigger type 15): its routes 1–3 as (start, a point it heads toward); route 0 is its
    /// home. ponytail: where its four bounce sounds play (by route, at 0x41ccd0) is left until creature sounds play.
    pub fn court5_marks(&self) -> Vec<[f32; 4]> {
        self.f32s(0x41_3270, 93 * 4).chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
    }

    /// The cheer marks' sprites by kind (0 the walkers', 1 court 5's): scale, the near and far size factors (of the
    /// view's half height at the mark), how far above the mark it hangs, and the on-screen size of a metre it hides at.
    pub fn cheer_sprites(&self) -> [[f32; 5]; 2] {
        let v = self.f32s(0x41_31e0, 10);
        std::array::from_fn(|k| std::array::from_fn(|i| v[5 * k + i]))
    }

    pub fn ball_routes(&self) -> [[[f32; 4]; 2]; 3] {
        let v = self.f32s(0x41_cc70, 24);
        std::array::from_fn(|r| std::array::from_fn(|p| std::array::from_fn(|c| v[8 * r + 4 * p + c])))
    }

    /// Court 4's passing ball: where its four bounce sounds play, by route (0–3).
    pub fn ball_sounds(&self) -> [[[f32; 4]; 4]; 4] {
        let v = self.f32s(0x41_ccd0, 64);
        std::array::from_fn(|r| std::array::from_fn(|p| std::array::from_fn(|c| v[16 * r + 4 * p + c])))
    }

    /// The deciding-set crowd voices (trigger type 44), in the order the creatures are made (later ones are
    /// silent): (pan in degrees, ticks between calls).
    pub fn deciding_voices(&self) -> [(i32, i32); 4] {
        let i = |a| i32::from_le_bytes(self.at(a, 4).try_into().unwrap());
        std::array::from_fn(|k| (i(0x42_2240 + 4 * k as u32), i(0x42_2250 + 4 * k as u32)))
    }

    /// How long the scoreboard takes over the score after a point.
    /// `voice` (the umpire's voice set, 0 a / 1 b) and `umpire` pick the call sprite's countdowns (slot 5's match:
    /// voice 0, umpire 4).
    pub fn scoreboard_timing(&self, voice: u8, umpire: u8) -> ScoreboardTiming {
        let i = |a| i32::from_le_bytes(self.at(a, 4).try_into().unwrap());
        let calls = 0x41_0f0c + voice as u32 * 0x14 + umpire as u32 * 0x28;
        ScoreboardTiming {
            call_wait: std::array::from_fn(|k| i(calls + 4 * k as u32)),
            point_wait: i(0x41_0e90),
            game_wait: i(0x41_0e98),
            point_hold: self.f32(0x41_0ea8),
            game_hold: self.f32(0x41_0eb0),
            game_rise: i(0x41_0eb8),
            game_drop: i(0x41_0ec0),
        }
    }

    /// The in-match panel's per-player colours, by player 0..3 (GS colour, 128 = the texture's own): the tint
    /// of each player's pill and slot label, and of their rank label. Two-player matches use the first two.
    pub fn hud_colours(&self) -> ([[u8; 3]; 4], [[u8; 3]; 4]) {
        let i = |a| i32::from_le_bytes(self.at(a, 4).try_into().unwrap()) as u8;
        // the tables list pink, orange, blue, green; players take pink, blue, orange, green
        let read = |base: u32| [0u32, 2, 1, 3].map(|k| std::array::from_fn(|c| i(base + 12 * k + 4 * c as u32)));
        (read(0x41_5930), read(0x41_5960))
    }
}

/// The sound driver's pitch table (`snd::pitch`): 608 steps, 192 per octave, 0x1000 at the root note. Read from the
/// IOP sound driver `MODULES2/SG2IOPM1.IRX` of a supported disc (the same file on each).
pub fn pitch_table(irx: &[u8]) -> Result<Vec<u16>, Error> {
    if irx.len() != 28093 || !irx.windows(13).any(|w| w == b"sg2iop_driver") {
        return Err(Error("SG2IOPM1.IRX does not match the driver of a supported release".into()));
    }
    Ok(irx[0x4880..0x4880 + 2 * 608].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
}

/// The sound library's voice volume tables (`snd::Level`), read from the main program `SCUS_976.10` of the supported
/// disc: `pan` 128 × u16 (high byte left gain, low byte right, 0x7f = full) and `gain` 129 × u16 (32767 · cos of
/// i · 90° / 128, the centre-panned tones' L/R gains).
pub fn sound_tables(elf: &[u8]) -> Result<(Vec<u16>, Vec<u16>), Error> {
    let u16s = |addr: usize, n: usize| -> Vec<u16> { boot_at(elf, addr, 2 * n).as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect() };
    check_boot(elf)?;
    Ok((u16s(0x1b_b880, 128), u16s(0x1b_b988, 129)))
}

/// The sound library's positional stereo tables (`hst_sim::sound::stereo`): left and right gains, 720 × i32 each,
/// 2048 · cos over half-degree steps, −4096 where the gain is zero. From `SCUS_976.10` of the supported disc.
pub fn stereo_tables(elf: &[u8]) -> Result<[Vec<i32>; 2], Error> {
    let i32s = |addr: usize| -> Vec<i32> { boot_at(elf, addr, 4 * 720).as_chunks::<4>().0.iter().map(|&c| i32::from_le_bytes(c)).collect() };
    check_boot(elf)?;
    Ok([i32s(0x1b_db78), i32s(0x1b_d038)])
}

/// The volume the sound library gives each of its 24 bank slots (slot 0 the court's SE bank: 118), by the slot's
/// category. From `SCUS_976.10` of the supported disc.
pub fn bank_volumes(elf: &[u8]) -> Result<Vec<u32>, Error> {
    let u32s = |addr: usize, n: usize| -> Vec<u32> { boot_at(elf, addr, 4 * n).as_chunks::<4>().0.iter().map(|&c| u32::from_le_bytes(c)).collect() };
    check_boot(elf)?;
    let volume = u32s(0x1b_bf00, 5);
    Ok(u32s(0x1c_e970, 24).into_iter().map(|c| volume[c as usize]).collect())
}

/// The court intro's title plate rows per court number (0..13): surface (0 grass, 1 clay, 2 hard) and the two ball
/// ratings (bright balls out of 4). From `SCUS_976.10` of the supported disc.
pub fn court_plates(elf: &[u8]) -> Result<Vec<[u8; 3]>, Error> {
    check_boot(elf)?;
    Ok(boot_at(elf, 0x1b_b790, 3 * 14).as_chunks::<3>().0.iter().map(|c| [c[0], c[1], c[2]]).collect())
}

fn check_boot(elf: &[u8]) -> Result<(), Error> {
    Release::of_boot(elf).map(|_| ())
}

/// `n` bytes of the table the US boot program keeps at `addr`, wherever this one keeps it: one loadable segment
/// from file offset 0x100 to vaddr 0x100000. `elf` has passed [`check_boot`].
fn boot_at(elf: &[u8], addr: usize, n: usize) -> &[u8] {
    let moved = Release::of_boot(elf).map_or(0, |r| shift(r.layout().boot_shift, addr));
    &elf[(addr - 0x10_0000 + 0x100).wrapping_add_signed(moved)..][..n]
}

/// One roster line: a creature entry name (`npc06`) and the figure it becomes — a trigger creature type (0..53),
/// a walking spectator (54..59 = npc00..npc05's own rows of [`Game::walkers`]), the umpire (60) or one of court 5's
/// own creatures (61..66).
#[derive(Clone, Debug, PartialEq)]
pub struct NpcEntry {
    pub name: String,
    pub kind: u8,
}

/// A trigger creature type's ambient sound: `sound` played every `base`·(1 − `jitter`·r) ticks, r uniform in [0, 1).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EmitterRow {
    pub sound: i32,
    pub base: i16,
    pub jitter: f32,
}

/// A trigger creature type's parameters. Pairs are (ticks, jitter): the ticks are scaled by 1 − jitter·random.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TriggerRow {
    /// Where a reset puts it: 0 home, 1 its start node, 2 a random point, 3 circling a node.
    pub start: u8,
    /// Path mode: 0 random point, 1 loop, 2 ping-pong, 3 cycle, 4 spline, 5 one-shot, 6 circle, 7 none.
    pub mode: u8,
    pub stage: i16,
    /// Waypoints are the nodes themselves (no random offset).
    pub exact: bool,
    /// A reset draws its direction along the path.
    pub reverse_roll: bool,
    /// Pause after a reset.
    pub reset_wait: (i16, f32),
    /// Pause at a loop's end.
    pub end_wait: (i16, f32),
    /// Retarget every `every.0` ticks of a leg.
    pub retarget: bool,
    /// Distance per tick (circling: degrees per tick).
    pub speed: f32,
    pub steer: f32,
    /// Leg length unit, and the pause taken every that many ticks.
    pub every: (i16, f32),
    pub pause: (i16, f32),
    /// Ground snap period (−1 snaps each waypoint, −2 the start).
    pub snap: i8,
    /// Restart the idle animation when a pause ends.
    pub wake: bool,
    /// Idle-animation repeat gap.
    pub repeat: (i16, f32),
    /// Face the direction of travel (2: level).
    pub orient: u8,
    /// Animation slows within these distances of the leg's start and end.
    pub near: [f32; 2],
    pub stages: i16,
    /// Gap between idle animations or sounds (the emitters' and deciding-set crowd's).
    pub idle: (i16, f32),
    /// Its sound (−1 none).
    pub sound: i32,
    /// A reset brings it back after it has played its one go (else the reset leaves it inactive).
    pub rearm: bool,
    /// Ball-hit obstacles: the ball speed (km/h) its animation and sound need (14, 21, 43), or the one that picks
    /// type 38's other animation.
    pub hit_kmh: f32,
}

/// Scoreboard timing after a point (frames unless noted).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScoreboardTiming {
    /// Ticks the umpire's call sprite stays up at most, by the judge's call (1 out, 2 fault, 3 double fault,
    /// 4 let; 5 out after net reads past this umpire's row, as the game does); it settles earlier when her
    /// voice line ends.
    pub call_wait: [i32; 6],
    /// Wait before a point's score is shown, when no player is mid-reaction.
    pub point_wait: i32,
    /// Wait before a game's or set's score is shown.
    pub game_wait: i32,
    /// Seconds a point (or tiebreak point) score stays up.
    pub point_hold: f32,
    /// Seconds a game or set score stays up.
    pub game_hold: f32,
    /// Game/set show: frames the new score rises, then falls.
    pub game_rise: i32,
    pub game_drop: i32,
}

/// Raw inputs of the shot parameter table builder.
pub struct ShotParamSource {
    pub base: Vec<f32>,
    pub kinds: Vec<i32>,
    pub weights: Vec<f32>,
    pub middle_mix: f32,
}

/// One per-character shot variant: its record is the character's record of (class, kind) moved by |weight|
/// toward archetype 0 (weight > 0) or 2 (weight < 0). `uses[v]` is set when variant table v (0 up1, 1 dw1,
/// 2 dw2, 3 dw3) takes this record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotVariant {
    pub class: usize,
    pub kind: usize,
    pub weight: f32,
    pub uses: [u8; 4],
}

/// A character's special-shot effects, applied when the shot is hit under the special condition
/// (`hst_sim::shot::special`). ponytail: the row's enable byte is set for every character, so it isn't read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShotEffects {
    /// Sideways bend of the topspin serve, the slice serve and the rally slice.
    pub bend: [f32; 3],
    /// Vertical curve of the rally lob.
    pub curve: f32,
    /// The slice serve flies by its `up1` variant table and record.
    pub up1_slice: bool,
    /// The topspin serve's turn at its first bounce, in degrees.
    pub turn: f32,
}

/// One row of the collision material table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Bounces by the court's own surface table (the playing surface).
    pub court: bool,
    /// Soft obstacle (the net): counted separately, the first touch kills most of the slide.
    pub special: bool,
    pub restitution: f32,
    /// Share of spin lost per bounce (and how fast spin relaxes) off the court surface.
    pub spin_loss: f32,
    /// Bounce effect kind (0 none; 2 a soft surface heard once in a row; 5 silent).
    pub effect: u8,
    /// Court program 2 key a bounce plays (0 none).
    pub sound: u8,
}

/// One court's bounce effects look (colours 0..128 per channel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BounceLook {
    pub dust: [f32; 3],
    pub mark: [f32; 3],
    pub puffs: bool,
}

/// See [`Game::foot`].
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Foot {
    pub steps: Vec<FootStep>,
    /// Puff rows: dusty court, wet court.
    pub puffs: [FootPuff; 2],
    /// Per-frame factor on a puff's speed.
    pub decay: f32,
    /// Share of the wind a puff drifts with per frame.
    pub wind: f32,
    pub courts: Vec<FootCourt>,
    pub debris: Debris,
}

/// The instant replay's dive debris: rows for clods (clay courts) and blades (grass courts), each bit's texture
/// cell (x, y pixels, 32 square) per kind, a clod's least fall speed (game space is Y-down: −0.03 is up) and a
/// blade's sink per frame.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Debris {
    pub rows: [DebrisRow; 2],
    pub cells: [[[i32; 2]; 4]; 2],
    pub lift: f32,
    pub sink: f32,
}

/// See [`Game::bounce_debris`]: per kind (clods, blades) the bits a burst throws and its row.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BounceDebris {
    pub counts: [i32; 2],
    pub rows: [DebrisRow; 2],
    pub sink: f32,
}

/// One debris kind: thrown from `reach` m ahead of the toe, spread up to `spread` across, at a speed in `speed`
/// (times the dive's push, raised to `power` when that is positive), slowed by `decay` and shrunk by `shrink` per frame, falling
/// `fall`; size in `size`. Blades start offset in x and y (`offset`), spin per frame in `spin` (x, y, z degrees)
/// and take `push` of the dive's push.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DebrisRow {
    pub reach: f32,
    pub spread: f32,
    pub speed: [f32; 2],
    pub power: f32,
    pub decay: f32,
    pub size: [f32; 2],
    pub shrink: f32,
    pub fall: f32,
    pub offset: [[f32; 2]; 2],
    pub spin: [[f32; 2]; 3],
    pub push: f32,
}

/// A character's footstep rule: a foot lifted above 0.08 m lands at `lift`; then it can't step again for `cooldown`
/// frames. Per motion whether it steps at all, its puff scale and whether it throws a burst as the hips hit the court.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FootStep {
    pub cooldown: i32,
    pub lift: f32,
    pub runs: Vec<bool>,
    pub scale: Vec<f32>,
    pub burst: Vec<bool>,
}

/// A footstep puff's look: frames to fade in and out, peak alpha, start size, growth over its life, drift speed,
/// rise per frame. Bursts and dive rings fade out over `fade_out2` from `alpha2`; a dive ring's start size and
/// outward speed are drawn in their ranges, and it rises `ring_rise` per frame.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FootPuff {
    pub fade_in: i32,
    pub fade_out: i32,
    pub fade_out2: i32,
    pub alpha: i32,
    pub alpha2: i32,
    pub size: f32,
    pub grow: f32,
    pub speed: f32,
    pub rise: f32,
    pub ring_size: [f32; 2],
    pub ring_speed: [f32; 2],
    pub ring_rise: f32,
}

/// A court's footstep look: dust puffs rise, footprints stay; footprint colour, alpha and life (frames) dry, wet.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FootCourt {
    pub dusty: bool,
    pub prints: bool,
    pub print_rgb: [[f32; 3]; 2],
    pub print_alpha: [i32; 2],
    pub print_life: [i32; 2],
    /// Replay dive debris: grass blades (unless raining) take precedence over clay clods; blade colours (the first
    /// 11 bits of a throw, the rest) and the clod colour.
    pub grass: bool,
    pub clay: bool,
    pub blade_rgb: [[f32; 3]; 2],
    pub clod_rgb: [f32; 3],
}

/// Number of scripted camera shots.
pub const CAMERA_SHOTS: usize = 108;

/// The instant replay's camera shot lists.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReplayCameras {
    /// A recorded shot's camera by its shot type: 0 (the serve), 1–2 (strokes; any other type shares this list
    /// under its own counter), 3, 5, 6 (a dive).
    pub by_type: [Vec<u8>; 5],
    /// The tracking camera between shots, a pair per replay (0 = none).
    pub tracking: [[u8; 2]; 5],
    /// The closing shot: after a close-up of the hitter, else.
    pub end: [[u8; 3]; 2],
    /// A fast-forwarded replay's first shot.
    pub serve: [u8; 3],
    /// Per recorder kind: ticks from the shot to its camera's pick, and to the end of its window.
    pub windows: [(i16, i16); 9],
}

/// One scripted camera shot.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CameraShot {
    pub record: Vec<u8>,
    pub script: Vec<(u8, f32)>,
}

/// The MENU overlay of a supported disc (`ZZBIN/MENU.BIN`).
pub struct Menu<'a> {
    bin: &'a [u8],
    release: Release,
}

impl<'a> Menu<'a> {
    pub fn new(system_cnf: &[u8], menu_bin: &'a [u8]) -> Result<Self, Error> {
        let release = Release::of(system_cnf)?;
        let l = release.layout();
        if !overlay(menu_bin, 3, l.menu_size, l.menu_load) {
            return Err(Error(format!("MENU.BIN does not match the {} overlay", l.name)));
        }
        Ok(Self { bin: menu_bin, release })
    }

    /// The character select's attribute grades per character (0..13): Serve, Stroke, Volley, Impact, Footwork, each
    /// 0..5 shown as the letter `"ABCDEF"[5 - v]`. A character's grades are the same in every costume.
    pub fn grades(&self) -> [[u8; 5]; 14] {
        let l = self.release.layout();
        let o = (l.grades - l.menu_load) as usize;
        std::array::from_fn(|c| self.bin[o + 5 * c..o + 5 * c + 5].try_into().unwrap())
    }

    /// B1179: the character select's name for each character (0..13) as the overlay spells them (Shift-JIS, without
    /// the text's leading colour code), on a release that keeps them here; `None` on the others.
    pub fn names(&self) -> Option<[Vec<u8>; 14]> {
        let l = self.release.layout();
        let mut o = (l.names? - l.menu_load) as usize;
        let mut out: [Vec<u8>; 14] = Default::default();
        for name in &mut out {
            // each name sits on its own run of zero padding
            while *self.bin.get(o)? == 0 {
                o += 1;
            }
            let end = o + self.bin.get(o..)?.iter().position(|&b| b == 0)?;
            *name = self.bin[o..end].strip_prefix(b"\x07\x7f").unwrap_or(&self.bin[o..end]).to_vec();
            o = end;
        }
        Some(out)
    }
}
