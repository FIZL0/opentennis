//! B1066: a post-point cut-away that can't see its player on a court mod gives way; a disc court's cut-aways and
//! match are as before.

use super::super::super::*;
use super::super::hold_tests::app_of;
use super::{Blind, ReplaySight};
use hst_sim::camera::View;

/// What a bot match's live cut-aways showed on `court` (a disc court with `None`; no sight check at all without
/// `sight`): each cut-away frame's eye and whether the court's scenery hides its player, and the match's generators,
/// ball and score at the end.
fn cut_aways(sight: bool, court: Option<&std::path::Path>, frames: usize) -> (Vec<([f32; 3], bool)>, String) {
    let mut app = app_of(vec![6, 1]);
    if sight {
        app.init_resource::<ReplaySight>().add_systems(Update, super::build);
    }
    if let Some(dir) = court {
        let c = crate::mods_court::read(dir).expect("court mod");
        app.world_mut().insert_resource(crate::mods_court::MatchCourt(c));
    }
    let mut shown = vec![];
    for _ in 0..frames {
        app.update();
        let w = app.world();
        let (g, d) = (w.resource::<Game>(), w.resource::<cutaway::Director>());
        if g.instant.replaying || !d.on_screen() {
            continue;
        }
        let Some(i) = d.subject() else { continue };
        let p = &g.players[i];
        let eye = g.cam.view.eye;
        let blind = w
            .get_resource::<ReplaySight>()
            .and_then(|s| s.cut_away_blind(Vec3::from(eye), Vec3::new(p.pos[0], p.pos[1], p.pos[2])))
            .is_some();
        shown.push((eye, blind));
    }
    let g = app.world().resource::<Game>();
    (shown, format!("{:?} {:?} {:?}", g.rng, g.flight.ball.pos, g.score))
}

/// A cut-away's eye behind a wall can't see its player; one in front can; one past the scenery's plan is out; a disc
/// court checks nothing.
#[test]
fn a_cut_away_behind_scenery_is_blind() {
    let (a, b, c, d) = (Vec3::new(-30.0, 0.0, -30.0), Vec3::new(30.0, 0.0, -30.0), Vec3::new(30.0, 0.0, 30.0), Vec3::new(-30.0, 0.0, 30.0));
    let (w0, w1, w2, w3) = (Vec3::new(-30.0, 0.0, 20.0), Vec3::new(30.0, 0.0, 20.0), Vec3::new(30.0, -10.0, 20.0), Vec3::new(-30.0, -10.0, 20.0));
    let s = ReplaySight::new(vec![[a, b, c], [a, c, d], [w0, w1, w2], [w0, w2, w3]]);
    let feet = Vec3::new(2.0, 0.0, 12.0);
    assert!(s.checks());
    assert_eq!(s.cut_away_blind(Vec3::new(1.0, -1.5, 25.0), feet), Some(Blind::Players));
    assert_eq!(s.cut_away_blind(Vec3::new(1.0, -1.5, 15.0), feet), None);
    assert_eq!(s.cut_away_blind(Vec3::new(40.0, -1.5, 15.0), feet), Some(Blind::Outside));
    let disc = ReplaySight::default();
    assert!(!disc.checks());
    assert_eq!(disc.cut_away_blind(Vec3::new(1.0, -1.5, 25.0), feet), None);
}

/// The view seen on the TV studio court mod (a replay's post-point cut-away, all-CPU singles): the layout court's
/// ball kid stands at its eye, on the mod's stage, and fills the picture; the same box a few metres aside doesn't.
#[test]
fn a_person_at_the_eye_blinds_a_cut_away() {
    let v = View {
        rot: [[0.97871107, 0.0, -0.2052427], [0.0, 1.0, 0.0], [0.2052427, 0.0, 0.97871107]],
        eye: [-2.0139787, -0.8563157, -18.05333],
        fov: 0.17453292,
    };
    let (lo, hi) = (Vec3::new(-2.3, -1.3, -18.3), Vec3::new(-1.7, 0.0, -17.8));
    assert!(net_hide::in_front(&v, lo, hi));
    let aside = Vec3::new(4.0, 0.0, 0.0);
    assert!(!net_hide::in_front(&v, lo + aside, hi + aside));
}

/// On a disc court the sight check changes nothing; on the TV studio court mod no cut-away opens where scenery hides
/// its player, and one that comes to gives way within `HIDDEN_FRAMES`.
#[test]
fn cut_aways_see_their_player_on_a_court_mod() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let frames = 60 * 60 * 3;
    let plain = cut_aways(false, None, frames);
    assert!(plain.0.len() > 300, "only {} cut-away frames", plain.0.len());
    assert_eq!(cut_aways(true, None, frames), plain, "a disc court's cut-aways changed");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods/hst-mods/gag_c16_tvstudio");
    if !dir.join("mod.json").exists() {
        return eprintln!("no mods/hst-mods/gag_c16_tvstudio, skipped");
    }
    let (studio, _) = cut_aways(true, Some(&dir), frames);
    assert!(studio.len() > 100, "only {} cut-away frames on the studio", studio.len());
    let mut run = 0;
    for (i, &(e, blind)) in studio.iter().enumerate() {
        // a cut-away's first frame: the eye jumps
        let opens = i == 0 || Vec3::from(studio[i - 1].0).distance(Vec3::from(e)) > 2.0;
        assert!(!(blind && opens), "cut-away frame {i}: opens blind at eye {e:?}");
        run = if blind { run + 1 } else { 0 };
        assert!(run < super::HIDDEN_FRAMES, "cut-away frame {i}: blind {run} frames, eye {e:?}");
    }
}
