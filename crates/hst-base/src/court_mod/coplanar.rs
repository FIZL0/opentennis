//! B1026: overlapping pieces in one plane. A court mod file can hold two depth-writing pieces lying in the same plane
//! over the same ground (Get a Grip's Shadows court: its under-floor end walls are in two meshes with two textures).
//! Both write the same depth there and the GPU picks a winner pixel by pixel, frame by frame: the wall flickered
//! through the court's see-through floor (iPhone). One piece's fighting triangles are pushed [`PUSH`] back, away from
//! the court, so the other always shows (which one Get a Grip showed isn't known). The one that shows (B1033): a cut-out
//! (alpha mask) piece over a solid one, else the smaller piece (a decal over its floor), else the later one in the file.
//! Nothing is cut out: a pushed triangle that overhangs the other piece still shows there, 2 cm back.

use std::collections::HashMap;

use bevy::prelude::*;

/// How far a fighting triangle that doesn't show goes back (m).
pub(super) const PUSH: f32 = 0.02;

/// Two triangles lie in one plane when their normals are this parallel and their corners this close to it (m).
const PARALLEL: f32 = 0.9995;
const NEAR: f32 = 0.002;

/// They overlap when they share more than this much of the plane along every separating direction (m): touching edges
/// (a mesh's neighbouring triangles, a piece meeting the next) don't.
const OVERLAP: f32 = 0.001;

/// The side a plane's normal is turned to: a slant no wall, floor or roof lies along.
const SIDE: Vec3 = Vec3::new(0.267, 0.535, 0.802);

/// The middle of the court's air (game space, up is −y): every camera looks from this side of a wall, floor or roof, so
/// a piece goes back away from it.
const MIDDLE: Vec3 = Vec3::new(0.0, -2.0, 0.0);

/// A plane passing this near [`MIDDLE`] (m; the net's) is seen from both ends: it goes back away from [`EYE`].
const THROUGH: f32 = 1.0;

/// Where the match camera looks from (game space): behind the near baseline, 5 m up.
const EYE: Vec3 = Vec3::new(0.0, -5.0, 15.0);

/// The planes' buckets: normals snapped to this step, distances from the origin to [`NEAR`] × this.
const NORMAL_STEP: f32 = 1.0 / 16.0;
const D_STEP: f32 = 2.0;

/// A depth-writing piece in draw order: its corners in game space and its triangle list.
pub(super) struct Piece {
    pub at: Vec<Vec3>,
    pub idx: Vec<u32>,
    /// cut out by its texture's alpha (glTF `MASK`)
    pub mask: bool,
}

/// For each piece (by its place in `pieces`, draw order), the corners that go back and how far (game space): the
/// corners of each triangle lying in one plane with a showing piece's triangle over part of it ([`showing`]), pushed
/// [`PUSH`] along that plane's normal away from the court ([`MIDDLE`]). A corner shared by pushed triangles of two planes goes back along their
/// mean; the piece stays closed.
pub(super) fn pushes(pieces: &[Piece]) -> HashMap<usize, Vec<(u32, Vec3)>> {
    // three or more pieces in one plane: the hidden ones meet again 2 cm back, and the lowest goes on back
    let mut at: Vec<Vec<Vec3>> = pieces.iter().map(|p| p.at.clone()).collect();
    let mut total: HashMap<(usize, u32), Vec3> = HashMap::new();
    let rank = showing(pieces);
    for _ in 0..ROUNDS {
        let round = once(pieces, &at, &rank);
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

/// Each piece's place in which shows over which (higher shows): cut-out pieces over solid ones (a fence's see-through
/// parts show what's behind anyway), then the smaller piece over the bigger (a decal over its floor), then the later one.
fn showing(pieces: &[Piece]) -> Vec<usize> {
    let area = |p: &Piece| -> f32 {
        p.idx.as_chunks::<3>().0.iter().filter_map(|c| Some((p.at.get(c[1] as usize)? - p.at.get(c[0] as usize)?).cross(p.at.get(c[2] as usize)? - p.at[c[0] as usize]).length())).sum()
    };
    let mut order: Vec<(bool, f32, usize)> = pieces.iter().enumerate().map(|(k, p)| (p.mask, -area(p), k)).collect();
    order.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut rank = vec![0; pieces.len()];
    for (r, &(_, _, k)) in order.iter().enumerate() {
        rank[k] = r;
    }
    rank
}

/// One round of [`pushes`] with the corners at `at`: each fighting triangle's corners, [`PUSH`] back.
fn once(pieces: &[Piece], at: &[Vec<Vec3>], rank: &[usize]) -> HashMap<(usize, u32), Vec3> {
    struct Tri {
        piece: usize,
        corners: [u32; 3],
        at: [Vec3; 3],
        n: Vec3,
        /// distance of its plane from the origin along `n`
        d: f32,
        /// its box
        lo: Vec3,
        hi: Vec3,
    }
    type Key = [i32; 4];
    let mut tris = Vec::new();
    for (k, (p, at)) in pieces.iter().zip(at).enumerate() {
        for c in p.idx.as_chunks::<3>().0 {
            let Some(at) = c.iter().map(|&i| at.get(i as usize).copied()).collect::<Option<Vec<_>>>() else { continue };
            let at = [at[0], at[1], at[2]];
            let Some(n) = (at[1] - at[0]).cross(at[2] - at[0]).try_normalize() else { continue };
            // one side for both of two triangles in one plane, whatever their winding
            let n = if n.dot(SIDE) >= 0.0 { n } else { -n };
            let (lo, hi) = (at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]));
            tris.push(Tri { piece: k, corners: [c[0], c[1], c[2]], at, n, d: n.dot(at[0]), lo, hi });
        }
    }
    // triangles bucketed by snapped plane, then by piece: a triangle is only compared with other pieces' triangles in
    // its own and the neighbouring buckets (a big flat floor's own triangles never with each other)
    let key = |t: &Tri| -> Key {
        let s = (t.n / NORMAL_STEP).round();
        [s.x as i32, s.y as i32, s.z as i32, (t.d / (NEAR * D_STEP)).round() as i32]
    };
    let mut buckets: HashMap<Key, HashMap<usize, Vec<usize>>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        buckets.entry(key(t)).or_default().entry(t.piece).or_default().push(i);
    }
    let mut sums: HashMap<(usize, u32), Vec3> = HashMap::new();
    for (k, here) in &buckets {
        // the triangles of each piece in this bucket and the ones round it
        let mut near: Vec<(usize, &Vec<usize>)> = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for dd in -1..=1 {
                        if let Some(b) = buckets.get(&[k[0] + dx, k[1] + dy, k[2] + dz, k[3] + dd]) {
                            near.extend(b.iter().map(|(&p, v)| (p, v)));
                        }
                    }
                }
            }
        }
        for (&piece, mine) in here {
            let over: Vec<&Vec<usize>> = near.iter().filter(|(p, _)| rank[*p] > rank[piece]).map(|&(_, v)| v).collect();
            if over.is_empty() {
                continue;
            }
            for &i in mine {
                let t = &tris[i];
                let fights = over.iter().flat_map(|v| v.iter()).map(|&j| &tris[j]).any(|o| (o.d - t.d).abs() <= NEAR && boxes_meet(t.lo, t.hi, o.lo, o.hi) && same_plane(t.n, &t.at, o.n, &o.at) && overlap(&t.at, &o.at, t.n));
                if !fights {
                    continue;
                }
                // away from the court; a plane through its middle (the net's) away from the match camera
                let side = t.n.dot(MIDDLE) - t.d;
                let from = if side.abs() >= THROUGH { MIDDLE } else { EYE };
                let mid = (t.at[0] + t.at[1] + t.at[2]) / 3.0;
                let back = if t.n.dot(mid - from) >= 0.0 { t.n } else { -t.n };
                for &c in &t.corners {
                    *sums.entry((t.piece, c)).or_default() += back;
                }
            }
        }
    }
    sums.into_iter().map(|(k, sum)| (k, sum.normalize_or_zero() * PUSH)).collect()
}

/// Whether two triangles' boxes meet (within [`NEAR`]): the quick test before [`same_plane`] and [`overlap`].
fn boxes_meet(alo: Vec3, ahi: Vec3, blo: Vec3, bhi: Vec3) -> bool {
    alo.cmple(bhi + NEAR).all() && blo.cmple(ahi + NEAR).all()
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
            let mask = p.material().alpha_mode() == gltf::material::AlphaMode::Mask;
            let r = p.reader(|_| Some(blob));
            let Some(pos) = r.read_positions() else { continue };
            let at: Vec<Vec3> = pos.map(|v| to.transform_point3(Vec3::from(v))).collect();
            let idx = r.read_indices().map_or_else(|| (0..at.len() as u32).collect(), |i| i.into_u32().collect());
            keys.push((n.index(), p.index()));
            pieces.push(Piece { at, idx, mask });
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
        Piece { at: vec![c - (u + v) * half, c + (u - v) * half, c + (u + v) * half, c + (v - u) * half], idx: vec![0, 1, 2, 0, 2, 3], mask: false }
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
        let strip = |u: Vec3, v: Vec3| Piece { at: vec![-u * 3.0 - v * 0.5, u * 3.0 - v * 0.5, u * 3.0 + v * 0.5, -u * 3.0 + v * 0.5], idx: vec![0, 1, 2, 0, 2, 3], mask: false };
        let p = pushes(&[strip(Vec3::X, Vec3::Z), strip(Vec3::Z, Vec3::X)]);
        assert!(p.contains_key(&0) && !p.contains_key(&1), "{p:?}");
    }

    /// B1033: a court decal (a small logo on the floor) listed before the floor it lies on stays on top: the floor goes
    /// back, not the decal.
    #[test]
    fn a_decal_listed_before_its_floor_stays_on_top() {
        let decal = square(Vec3::new(2.0, 0.0, 3.0), Vec3::X, Vec3::Z, 1.0);
        let floor = square(Vec3::ZERO, Vec3::X, Vec3::Z, 20.0);
        let p = pushes(&[decal, floor]);
        assert!(p.contains_key(&1) && !p.contains_key(&0), "{p:?}");
    }

    /// B1033: a board behind the near baseline in two pieces goes back away from the court, so the far end's camera
    /// sees the later piece too (not away from the near end's camera, which stands behind it).
    #[test]
    fn a_board_behind_the_near_baseline_goes_back_away_from_the_court() {
        let board = |half| square(Vec3::new(0.0, -1.0, 13.0), Vec3::X, Vec3::Y, half);
        let p = pushes(&[board(3.0), board(2.0)]);
        assert!(p[&0].iter().all(|&(_, d)| (d - Vec3::new(0.0, 0.0, PUSH)).length() < 1e-6), "{p:?}");
    }

    /// B1033: one big flat floor of 80 000 triangles with a small decal on it is sorted out quickly: its own triangles
    /// aren't compared with each other.
    #[test]
    fn a_big_flat_floor_loads_quickly() {
        let n = 200;
        let mut at = Vec::new();
        for i in 0..=n {
            for j in 0..=n {
                at.push(Vec3::new(i as f32 * 0.2 - 20.0, 0.0, j as f32 * 0.2 - 20.0));
            }
        }
        let mut idx = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let c = (i * (n + 1) + j) as u32;
                idx.extend([c, c + 1, c + n as u32 + 2, c, c + n as u32 + 2, c + n as u32 + 1]);
            }
        }
        let floor = Piece { at, idx, ..square(Vec3::ZERO, Vec3::X, Vec3::Z, 1.0) };
        let t = std::time::Instant::now();
        let p = pushes(&[floor, square(Vec3::new(0.1, 0.0, 0.1), Vec3::X, Vec3::Z, 0.5)]);
        let took = t.elapsed();
        assert!(p.contains_key(&0) && !p.contains_key(&1), "{:?}", p.keys());
        assert!(took.as_secs_f32() < 2.0, "{took:?}");
    }

    /// Every court mod under `$HST_MODS` (the mods repo's `out/mods`): once pushed, no two pieces of its court or
    /// gimmick file fight in one plane any more. Get a Grip's Shadows court (the bug report's) had some.
    #[test]
    fn no_court_mod_piece_fights_once_pushed() {
        let Ok(root) = std::env::var("HST_MODS") else { return eprintln!("no HST_MODS, skipped") };
        let courts = crate::mods_court::list(std::path::Path::new(&root));
        let mut fought = Vec::new();
        let mut slowest = None;
        for c in &courts {
            for file in ["court.glb", "gimmick.glb"] {
                let Ok((doc, blob)) = crate::mods::open(&c.dir.join(file)) else { continue };
                let worlds = super::super::worlds(&doc);
                let space = doc.nodes().find(|n| n.name() == Some("game_space")).map_or(Mat4::IDENTITY, |n| worlds[n.index()]);
                let (_, mut pieces) = pieces_of(&doc, &blob, &worlds, space.inverse(), |_| true);
                let t = std::time::Instant::now();
                let first = pushes(&pieces);
                let tris = pieces.iter().map(|p| p.idx.len() / 3).sum::<usize>();
                if slowest.as_ref().is_none_or(|(_, took, _)| t.elapsed() > *took) {
                    slowest = Some((format!("{}/{file}", c.id), t.elapsed(), tris));
                }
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
        eprintln!("slowest to sort out (file, time, triangles): {slowest:?}");
        if courts.iter().any(|c| c.id == "gag_c17_shadows") {
            assert!(fought.contains(&"gag_c17_shadows/court.glb".to_string()), "{fought:?}");
        }
    }
}
