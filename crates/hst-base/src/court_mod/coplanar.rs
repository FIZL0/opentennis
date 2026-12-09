//! B1026: overlapping pieces in one plane. A court mod file can hold two depth-writing pieces lying in the same plane
//! over the same ground (Get a Grip's Shadows court: its under-floor end walls are in two meshes with two textures).
//! Both write the same depth there and the GPU picks a winner pixel by pixel, frame by frame: the wall flickered
//! through the court's see-through floor (iPhone). The earlier piece's fighting triangles are pushed [`PUSH`] back,
//! away from the match camera's side, so the later piece always shows (which one Get a Grip showed isn't known).
//! Nothing is cut out: a pushed triangle that overhangs the later piece still shows there, 2 cm back.

use std::collections::HashMap;

use bevy::prelude::*;

/// How far an earlier fighting triangle goes back (m).
pub(super) const PUSH: f32 = 0.02;

/// Two triangles lie in one plane when their normals are this parallel and their corners this close to it (m).
const PARALLEL: f32 = 0.9995;
const NEAR: f32 = 0.002;

/// They overlap when they share more than this much of the plane along every separating direction (m): touching edges
/// (a mesh's neighbouring triangles, a piece meeting the next) don't.
const OVERLAP: f32 = 0.001;

/// The side a plane's normal is turned to: a slant no wall, floor or roof lies along.
const SIDE: Vec3 = Vec3::new(0.267, 0.535, 0.802);

/// Where the match camera looks from (game space, up is −y): behind the near baseline, 5 m up. Off the net's plane, so
/// a net's two pieces lying in it go back from the side the match is seen from.
const EYE: Vec3 = Vec3::new(0.0, -5.0, 15.0);

/// A depth-writing piece in draw order: its corners in game space and its triangle list.
pub(super) struct Piece {
    pub at: Vec<Vec3>,
    pub idx: Vec<u32>,
}

/// For each piece (by its place in `pieces`, draw order), the corners that go back and how far (game space): the
/// corners of each triangle lying in one plane with a later piece's triangle over part of it, pushed [`PUSH`] along
/// that plane's normal away from [`EYE`]. A corner shared by pushed triangles of two planes goes back along their
/// mean; the piece stays closed.
pub(super) fn pushes(pieces: &[Piece]) -> HashMap<usize, Vec<(u32, Vec3)>> {
    // three or more pieces in one plane: the earlier ones meet again 2 cm back, and the earliest goes on back
    let mut at: Vec<Vec<Vec3>> = pieces.iter().map(|p| p.at.clone()).collect();
    let mut total: HashMap<(usize, u32), Vec3> = HashMap::new();
    for _ in 0..ROUNDS {
        let round = once(pieces, &at);
        if round.is_empty() {
            break;
        }
        for ((piece, c), d) in round {
            at[piece][c as usize] += d;
            *total.entry((piece, c)).or_default() += d;
        }
    }
    let mut out: HashMap<usize, Vec<(u32, Vec3)>> = HashMap::new();
    for ((piece, c), d) in total {
        out.entry(piece).or_default().push((c, d));
    }
    for v in out.values_mut() {
        v.sort_by_key(|&(c, _)| c);
    }
    out
}

/// Most pieces lying in one plane over each other (rounds of [`once`]).
const ROUNDS: usize = 8;

/// One round of [`pushes`] with the corners at `at`: each fighting triangle's corners, [`PUSH`] back.
fn once(pieces: &[Piece], at: &[Vec<Vec3>]) -> HashMap<(usize, u32), Vec3> {
    struct Tri {
        piece: usize,
        corners: [u32; 3],
        at: [Vec3; 3],
        n: Vec3,
        /// distance of its plane from the origin along `n`
        d: f32,
    }
    let mut tris = Vec::new();
    for (k, (p, at)) in pieces.iter().zip(at).enumerate() {
        for c in p.idx.as_chunks::<3>().0 {
            let Some(at) = c.iter().map(|&i| at.get(i as usize).copied()).collect::<Option<Vec<_>>>() else { continue };
            let at = [at[0], at[1], at[2]];
            let Some(n) = (at[1] - at[0]).cross(at[2] - at[0]).try_normalize() else { continue };
            // one side for both of two triangles in one plane, whatever their winding
            let n = if n.dot(SIDE) >= 0.0 { n } else { -n };
            tris.push(Tri { piece: k, corners: [c[0], c[1], c[2]], at, n, d: n.dot(at[0]) });
        }
    }
    // nearby planes next to each other: only a window of `d` is compared
    tris.sort_by(|a, b| a.d.total_cmp(&b.d));
    let mut sums: HashMap<(usize, u32), Vec3> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let fights = tris[i + 1..].iter().take_while(|o| o.d - t.d <= NEAR).chain(tris[..i].iter().rev().take_while(|o| t.d - o.d <= NEAR)).any(|o| o.piece > t.piece && same_plane(t.n, &t.at, o.n, &o.at) && overlap(&t.at, &o.at, t.n));
        if !fights {
            continue;
        }
        let mid = (t.at[0] + t.at[1] + t.at[2]) / 3.0;
        let back = if t.n.dot(mid - EYE) >= 0.0 { t.n } else { -t.n };
        for &c in &t.corners {
            *sums.entry((t.piece, c)).or_default() += back;
        }
    }
    sums.into_iter().map(|(k, sum)| (k, sum.normalize_or_zero() * PUSH)).collect()
}

/// Whether two triangles (unit normals `n`, `m`) lie in one plane.
fn same_plane(n: Vec3, a: &[Vec3; 3], m: Vec3, b: &[Vec3; 3]) -> bool {
    n.dot(m).abs() >= PARALLEL && a.iter().all(|p| m.dot(*p - b[0]).abs() <= NEAR) && b.iter().all(|p| n.dot(*p - a[0]).abs() <= NEAR)
}

/// Whether two triangles in one plane (normal `n`) cover some of the same ground: no edge of either separates them.
fn overlap(a: &[Vec3; 3], b: &[Vec3; 3], n: Vec3) -> bool {
    let span = |t: &[Vec3; 3], axis: Vec3| t.iter().map(|p| p.dot(axis)).fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
    (0..3).flat_map(|k| [a[(k + 1) % 3] - a[k], b[(k + 1) % 3] - b[k]]).all(|e| {
        let Some(axis) = n.cross(e).try_normalize() else { return true };
        let ((alo, ahi), (blo, bhi)) = (span(a, axis), span(b, axis));
        ahi.min(bhi) - alo.max(blo) > OVERLAP
    })
}

/// [`pushes`] for a `.glb`'s pieces as `scene_off` draws them (`drawn`: a node it spawns; `worlds`: the nodes' matrices,
/// `to_game` the file's game space undone), by node and primitive index: the triangle lists of every rigid node's
/// (no skin, not moved by an animation, nor anything over it) depth-writing primitives (not blended).
pub(super) fn of_file(doc: &gltf::Document, blob: &[u8], worlds: &[Mat4], to_game: Mat4, drawn: impl Fn(usize) -> bool) -> HashMap<(usize, usize), Vec<(u32, Vec3)>> {
    let (keys, pieces) = pieces_of(doc, blob, worlds, to_game, drawn);
    pushes(&pieces).into_iter().map(|(k, v)| (keys[k], v)).collect()
}

/// [`of_file`]'s pieces in draw order, each with its node and primitive index.
fn pieces_of(doc: &gltf::Document, blob: &[u8], worlds: &[Mat4], to_game: Mat4, drawn: impl Fn(usize) -> bool) -> (Vec<(usize, usize)>, Vec<Piece>) {
    let mut parent = vec![None; doc.nodes().len()];
    for n in doc.nodes() {
        n.children().for_each(|c| parent[c.index()] = Some(n.index()));
    }
    let animated: Vec<usize> = doc.animations().flat_map(|a| a.channels().map(|c| c.target().node().index()).collect::<Vec<_>>()).collect();
    let moves = |mut i: usize| {
        for _ in 0..=1024 {
            if animated.contains(&i) {
                return true;
            }
            let Some(p) = parent[i] else { return false };
            i = p;
        }
        true
    };
    let (mut keys, mut pieces) = (Vec::new(), Vec::new());
    for n in doc.nodes().filter(|n| drawn(n.index()) && n.skin().is_none() && !moves(n.index())) {
        let Some(mesh) = n.mesh() else { continue };
        let to = to_game * worlds[n.index()];
        for p in mesh.primitives() {
            if p.mode() != gltf::mesh::Mode::Triangles || p.material().alpha_mode() == gltf::material::AlphaMode::Blend {
                continue;
            }
            let r = p.reader(|_| Some(blob));
            let Some(pos) = r.read_positions() else { continue };
            let at: Vec<Vec3> = pos.map(|v| to.transform_point3(Vec3::from(v))).collect();
            let idx = r.read_indices().map_or_else(|| (0..at.len() as u32).collect(), |i| i.into_u32().collect());
            keys.push((n.index(), p.index()));
            pieces.push(Piece { at, idx });
        }
    }
    (keys, pieces)
}

/// A drawn piece's corners pushed back as [`pushes`] says (`rest`: its node's matrix to game space).
pub(super) fn apply(mesh: &mut Mesh, push: &[(u32, Vec3)], rest: Mat4) {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else { return };
    let back = rest.inverse();
    for &(c, d) in push {
        if let Some(p) = pos.get_mut(c as usize) {
            *p = (Vec3::from(*p) + back.transform_vector3(d)).to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square `half` m each way round `c` in the plane across `u` and `v`, as two triangles.
    fn square(c: Vec3, u: Vec3, v: Vec3, half: f32) -> Piece {
        Piece { at: vec![c - (u + v) * half, c + (u - v) * half, c + (u + v) * half, c + (v - u) * half], idx: vec![0, 1, 2, 0, 2, 3] }
    }

    /// An end wall 20 m behind the court (game z −20), in two pieces over each other: the first goes back 2 cm, away
    /// from the court, the second stays.
    #[test]
    fn the_earlier_of_two_pieces_in_one_wall_goes_back() {
        let wall = |half| square(Vec3::new(0.0, 4.0, -20.0), Vec3::X, Vec3::Y, half);
        let p = pushes(&[wall(4.0), wall(3.0)]);
        assert_eq!(p.len(), 1, "{p:?}");
        let first = &p[&0];
        assert_eq!(first.len(), 4);
        for &(_, d) in first {
            assert!((d - Vec3::new(0.0, 0.0, -PUSH)).length() < 1e-6, "{d}");
        }
    }

    /// Ground under the court's floor level (game y 8: below it) and its copy: pushed down, away from the court.
    #[test]
    fn ground_below_the_court_goes_down() {
        let g = || square(Vec3::new(0.0, 8.0, 0.0), Vec3::X, Vec3::Z, 5.0);
        let p = pushes(&[g(), g()]);
        assert!(p[&0].iter().all(|&(_, d)| (d - Vec3::new(0.0, PUSH, 0.0)).length() < 1e-6), "{p:?}");
    }

    /// Pieces that only meet at an edge, or lie 1 cm apart, or cross, don't fight; nor do a piece's own triangles.
    #[test]
    fn meeting_parallel_or_crossing_pieces_stay() {
        let at = |x: f32, z: f32| square(Vec3::new(x, 0.0, z), Vec3::X, Vec3::Z, 1.0);
        assert!(pushes(&[at(0.0, 0.0), at(2.0, 0.0)]).is_empty());
        let mut lifted = at(0.0, 0.0);
        lifted.at.iter_mut().for_each(|p| p.y -= 0.01);
        assert!(pushes(&[at(0.0, 0.0), lifted]).is_empty());
        assert!(pushes(&[at(0.0, 0.0), square(Vec3::ZERO, Vec3::X, Vec3::Y, 1.0)]).is_empty());
        let mut twice = at(0.0, 0.0);
        twice.idx.extend([0, 1, 2]);
        assert!(pushes(&[twice]).is_empty());
    }

    /// A triangle over part of a later one is found even with no corner inside it (two crossing strips).
    #[test]
    fn crossing_strips_in_one_plane_fight() {
        let strip = |u: Vec3, v: Vec3| Piece { at: vec![-u * 3.0 - v * 0.5, u * 3.0 - v * 0.5, u * 3.0 + v * 0.5, -u * 3.0 + v * 0.5], idx: vec![0, 1, 2, 0, 2, 3] };
        let p = pushes(&[strip(Vec3::X, Vec3::Z), strip(Vec3::Z, Vec3::X)]);
        assert!(p.contains_key(&0) && !p.contains_key(&1), "{p:?}");
    }

    /// Every court mod under `$HST_MODS` (the mods repo's `out/mods`): once pushed, no two pieces of its court or
    /// gimmick file fight in one plane any more. Get a Grip's Shadows court (the bug report's) had some.
    #[test]
    fn no_court_mod_piece_fights_once_pushed() {
        let Ok(root) = std::env::var("HST_MODS") else { return eprintln!("no HST_MODS, skipped") };
        let courts = crate::mods_court::list(std::path::Path::new(&root));
        let mut fought = Vec::new();
        for c in &courts {
            for file in ["court.glb", "gimmick.glb"] {
                let Ok((doc, blob)) = crate::mods::open(&c.dir.join(file)) else { continue };
                let worlds = super::super::worlds(&doc);
                let space = doc.nodes().find(|n| n.name() == Some("game_space")).map_or(Mat4::IDENTITY, |n| worlds[n.index()]);
                let (_, mut pieces) = pieces_of(&doc, &blob, &worlds, space.inverse(), |_| true);
                let first = pushes(&pieces);
                if !first.is_empty() {
                    fought.push(format!("{}/{file}", c.id));
                }
                for (k, push) in &first {
                    for &(i, d) in push {
                        pieces[*k].at[i as usize] += d;
                    }
                }
                assert!(pushes(&pieces).is_empty(), "{}/{file} still fights", c.id);
            }
        }
        eprintln!("{} court mods, fighting pieces pushed in {fought:?}", courts.len());
        if courts.iter().any(|c| c.id == "gag_c17_shadows") {
            assert!(fought.contains(&"gag_c17_shadows/court.glb".to_string()), "{fought:?}");
        }
    }
}
