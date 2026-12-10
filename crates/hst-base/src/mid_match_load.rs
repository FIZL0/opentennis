//! B1093: the mid-match load guard. While a match runs with its loading screen down ([`arm`]), any image, mesh,
//! sound bank, disc read or render pipeline that is made logs a warning naming it, once per name: everything a match
//! can show or play is meant to load (and its pipelines compile) under the loading screen, so a first use that loads
//! mid-match (a stutter on a phone) shows up in a bug report's log. Always on, not only with `HST_FPS`.

use bevy::prelude::*;
use bevy::render::render_resource::{PipelineCache, PipelineDescriptor};
use bevy::render::{Render, RenderApp, RenderSystems};
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// Whether a match is on screen with nothing left to load.
static ARMED: AtomicBool = AtomicBool::new(false);

/// Mid-match loads since the guard was last armed.
static LOADS: AtomicU32 = AtomicU32::new(0);

/// Disc bytes read when the guard last looked.
static READ_AT: AtomicU64 = AtomicU64::new(0);

/// Names already warned about since the guard was last armed.
static SEEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// The match's loading screen came down (`true`) or went up / the match ended (`false`).
pub fn arm(on: bool) {
    if ARMED.swap(on, Ordering::Relaxed) == on {
        return;
    }
    if on {
        LOADS.store(0, Ordering::Relaxed);
        READ_AT.store(hst_data::iso::READ.load(Ordering::Relaxed), Ordering::Relaxed);
        *SEEN.lock().unwrap() = Some(HashSet::new());
    } else if LOADS.load(Ordering::Relaxed) > 0 {
        warn!("mid-match loads: {} in that match", LOADS.load(Ordering::Relaxed));
    }
}

/// Whether the guard is on (a match on screen, its loading screen down).
pub fn armed() -> bool {
    ARMED.load(Ordering::Relaxed)
}

/// Mid-match loads since the guard was armed.
pub fn loads() -> u32 {
    LOADS.load(Ordering::Relaxed)
}

/// A `kind` of thing named `name` was made: a warning if a match is running, once per name.
pub fn note(kind: &str, name: impl FnOnce() -> String) {
    if !armed() {
        return;
    }
    let line = format!("{kind} {}", name());
    warn_once(line.clone(), &line);
}

/// Warns `line` unless `key` was already warned about this match.
fn warn_once(key: String, line: &str) {
    if SEEN.lock().unwrap().get_or_insert_default().insert(key) {
        LOADS.fetch_add(1, Ordering::Relaxed);
        warn!("mid-match load: {line} at {:.2} s", crate::stall::since_start());
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Last, (images, meshes, disc, name_images).chain());
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.add_systems(Render, pipelines.in_set(RenderSystems::Cleanup));
    }
}

/// Names given to images made at run time from no texture key ([`label`]), while armed: id -> what it shows.
static LABELS: Mutex<Option<std::collections::HashMap<AssetId<Image>, String>>> = Mutex::new(None);

/// Image `id`, just made, shows `what` (a name tag's words, a chip's): the warning says so if it was made mid-match.
pub fn label(id: AssetId<Image>, what: impl FnOnce() -> String) {
    if armed() {
        LABELS.lock().unwrap().get_or_insert_default().insert(id, what());
    }
}

/// An image's name for the warning: the texture key it was made from, else its size and format.
fn image_name(id: AssetId<Image>, img: Option<&Image>) -> String {
    let size = img.map_or(String::new(), |i| format!("{}x{} {:?}", i.width(), i.height(), i.texture_descriptor.format));
    let label = LABELS.lock().unwrap().as_mut().and_then(|l| l.remove(&id));
    match label.or_else(|| crate::textures::key(id)) {
        Some(k) => format!("{k} ({size})"),
        None => size,
    }
}

/// Images made while armed, waiting to be named by what shows them: (image, its name, frames waited).
static PENDING: Mutex<Vec<(AssetId<Image>, String, u32)>> = Mutex::new(Vec::new());

/// Frames an image made mid-match waits for something to show it before it is logged without.
const NAME_WAIT: u32 = 30;

fn images(mut events: MessageReader<AssetEvent<Image>>, images: Option<Res<Assets<Image>>>) {
    for e in events.read() {
        if let AssetEvent::Added { id } = e
            && armed()
        {
            PENDING.lock().unwrap().push((*id, image_name(*id, images.as_ref().and_then(|a| a.get(*id))), 0));
        }
    }
}

/// The game's own components on `e` (and its `Name`), short, else its parent's: what the image or mesh belongs to.
fn owner(world: &World, e: Entity) -> String {
    let mut parts: Vec<String> = world.get::<Name>(e).map(|n| n.as_str().to_string()).into_iter().collect();
    if let Ok(infos) = world.inspect_entity(e) {
        for i in infos {
            let n = i.1.name().to_string();
            if ["hst::", "hst_base::", "hst_play::"].iter().any(|p| n.starts_with(p)) && !n.contains('<') {
                parts.push(n.split_once("::").map_or(n.clone(), |(_, rest)| rest.to_string()));
            }
        }
    }
    match world.get::<ChildOf>(e) {
        Some(c) if parts.is_empty() => format!("a child of {}", owner(world, c.parent())),
        _ => parts.join(" "),
    }
}

/// Every entity with a `C`, and a copy of it.
fn each<C: Component + Clone>(world: &World) -> Vec<(Entity, C)> {
    world.try_query::<(Entity, &C)>().map_or_else(Vec::new, |mut q| q.iter(world).map(|(e, c)| (e, c.clone())).collect())
}

/// Names each pending image by the entity that shows it (a UI image or a 3D material's texture), else after
/// [`NAME_WAIT`] frames by itself.
fn name_images(world: &World) {
    let pending = std::mem::take(&mut *PENDING.lock().unwrap());
    if pending.is_empty() {
        return;
    }
    let mut users: std::collections::HashMap<AssetId<Image>, Entity> = Default::default();
    for (e, i) in each::<ImageNode>(world) {
        users.insert(i.image.id(), e);
    }
    let std_images = |m: &StandardMaterial| [&m.base_color_texture, &m.emissive_texture].into_iter().flatten().map(|h| h.id()).collect::<Vec<_>>();
    if let Some(mats) = world.get_resource::<Assets<StandardMaterial>>() {
        for (e, m) in each::<MeshMaterial3d<StandardMaterial>>(world) {
            users.extend(mats.get(&m.0).into_iter().flat_map(std_images).map(|id| (id, e)));
        }
    }
    if let Some(mats) = world.get_resource::<Assets<crate::effects::Fx>>() {
        for (e, m) in each::<MeshMaterial3d<crate::effects::Fx>>(world) {
            users.extend(mats.get(&m.0).into_iter().flat_map(|m| std_images(&m.base)).map(|id| (id, e)));
        }
    }
    if let Some(mats) = world.get_resource::<Assets<crate::gs::GsMaterial>>() {
        for (e, m) in each::<MeshMaterial3d<crate::gs::GsMaterial>>(world) {
            users.extend(mats.get(&m.0).and_then(|m| m.texture.as_ref()).map(|t| (t.id(), e)));
        }
    }
    let mut left = Vec::new();
    for (id, name, waited) in pending {
        match users.get(&id) {
            Some(&e) => note("image", || format!("{name} on {}", owner(world, e))),
            None if waited >= NAME_WAIT => note("image", || name),
            None => left.push((id, name, waited + 1)),
        }
    }
    PENDING.lock().unwrap().extend(left);
}

fn meshes(mut events: MessageReader<AssetEvent<Mesh>>, meshes: Option<Res<Assets<Mesh>>>) {
    for e in events.read() {
        if let AssetEvent::Added { id } = e {
            let m = meshes.as_ref().and_then(|a| a.get(*id));
            note("mesh", || m.map_or("?".into(), |m| format!("{} vertices {:?}", m.count_vertices(), m.primitive_topology())));
        }
    }
}

/// Bytes read off the disc (or its pack) while armed: a bank or model read on first use.
fn disc() {
    let now = hst_data::iso::READ.load(Ordering::Relaxed);
    let before = READ_AT.swap(now, Ordering::Relaxed);
    // once a match: the first read's size, later ones add nothing new to the log
    if armed() && now > before {
        warn_once("disc read".into(), &format!("disc read {} kB", (now - before).div_ceil(1024)));
    }
}

/// Render pipelines queued while armed: a first draw the loading screen's warm-up missed.
fn pipelines(cache: Res<PipelineCache>, mut seen: Local<usize>) {
    let n = cache.pipelines().count();
    if armed() && n > *seen {
        for (i, p) in cache.pipelines().enumerate().skip(*seen) {
            let label = match &p.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(d) => d.label.as_deref().unwrap_or("?").to_string(),
                PipelineDescriptor::ComputePipelineDescriptor(d) => d.label.as_deref().unwrap_or("?").to_string(),
                _ => "mesh pipeline".to_string(),
            };
            note("pipeline", || format!("{label} #{i}"));
        }
    }
    *seen = n;
}

#[cfg(test)]
#[path = "mid_match_load_tests.rs"]
mod tests;
