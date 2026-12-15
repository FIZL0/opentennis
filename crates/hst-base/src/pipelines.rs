//! P55: the match's render pipelines compiled before it starts. A cold match load compiled ~105 of them one after
//! another behind its loading screen (hst-log 10: ~15 s of a 19 s load in the browser, 1–2 s page freezes). Every render
//! pipeline the game asks for is recorded, its descriptor with the shaders by path, into `pipelines.json` beside
//! settings.txt (localStorage on the web); the next run queues them again ahead of time ([`Warmup::feed`], driven by
//! the menu: `mode.rs` `warm_up`) through the pipeline cache's `prewarm_render_pipeline` (third_party/bevy_render),
//! which hands the game's own later request for an equal descriptor that pipeline's id, compiled or on its way.
//! A record from another GPU or backend is dropped; one no match asked for in [`KEEP`] matches is left out on save.
//! Each recorded shader carries a hash of its source and everything it imports (P136): a pipeline whose shader changed
//! since (a new build that moved its bindings) is left out, never compiled against its stale layout, which fails
//! validation and quits the app.
//! An iPhone, iPad or Mac with no record of its own starts from [`SEED`] (P145: recorded on an iPhone 18 Pro), so even a
//! fresh install warms the menu's and the match's pipelines up front instead of compiling them behind the loading
//! screen (a Mac compiles in the frame, [`IN_PLACE`]). Refresh it from a device's `pipelines.json` after a few matches
//! on different courts: entries this build no longer asks for only cost a compile in the menu.
//! B1154: a recorded pipeline that needs a device feature this device lacks (on the iOS Simulator, the seed's bindless
//! StandardMaterial layouts need texture binding arrays, its shadow prepasses unclipped depth and its 2x MSAA
//! pipelines a sample count the simulator's formats lack) is left out of the warm-up, never created: it would fail
//! validation and quit the app. The game's own pipelines on that device ask for no such layout.
//! `HST_PREWARM=0` turns it off (neither recorded nor warmed).

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, CachedPipelineState, CachedRenderPipelineId, ColorTargetState, DepthStencilState, FragmentState, MultisampleState, PipelineCache,
    PipelineDescriptor, PrimitiveState, RenderPipelineDescriptor, VertexAttribute, VertexState, VertexStepMode,
};
use bevy::mesh::VertexBufferLayout;
use bevy::render::renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice};
use bevy::render::render_resource::{BindingType, BufferBindingType};
use bevy::render::settings::WgpuFeatures;
use bevy::render::{Render, RenderApp, RenderSystems as R};
use bevy::shader::{Shader, ShaderDefVal, ShaderImport, Source};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Where pipelines compile on the render thread, one at a time inside the frame (the browser, macOS: `PipelineCache`'s
/// `compiles_in_place`): there the menu feeds the record a pipeline a frame while nobody touches the controls.
/// Elsewhere they compile on the async pool and the whole record goes at once.
pub const IN_PLACE: bool = cfg!(any(target_arch = "wasm32", target_os = "macos"));

/// The record an Apple device starts from when it has none of its own (any Apple GPU, all Metal; `collect` gives it
/// this device's name).
#[cfg(any(target_vendor = "apple", test))]
const SEED: Option<&str> = Some(include_str!("pipelines-apple.json"));
#[cfg(not(any(target_vendor = "apple", test)))]
const SEED: Option<&str> = None;

/// Matches a recorded pipeline is kept for without one asking for it.
const KEEP: u32 = 8;

/// The most pipelines the record holds (the newest kept).
const MAX: usize = 1000;

/// The record's format; another one is dropped. A shader edit needs no bump: the source hashes catch it (P136).
/// 3 = the shaders' source hashes. 4 = Bevy 0.20's (WESL) shaders, every one renamed and rewritten (P143).
const VERSION: u32 = 4;

/// How long the feed waits for a recorded pipeline's shader (one the asset server loads, or one it imports) to load
/// before leaving the pipeline out.
const WAIT_MAX: std::time::Duration = std::time::Duration::from_secs(10);

/// The quiet after the last newly asked-for pipeline before the record is saved.
const SAVE_AFTER: std::time::Duration = std::time::Duration::from_secs(2);

/// `Match`: the match's resource (`play::Game`): pipelines asked for while it's on count as a match's.
pub fn plugin<Match: Resource>(app: &mut App) {
    if std::env::var("HST_PREWARM").is_ok_and(|v| v == "0") {
        return;
    }
    let link = Link::default();
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
    r.insert_resource(link.clone()).add_systems(Render, (prewarm.in_set(R::Prepare), report.in_set(R::Cleanup)));
    app.insert_resource(Warmup { link, ..default() }).add_systems(Last, collect::<Match>);
}

/// Descriptors between the worlds: to pre-warm (main → render) and newly asked for (render → main).
#[derive(Resource, Clone, Default)]
struct Link {
    warm: Arc<Mutex<Vec<RenderPipelineDescriptor>>>,
    asked: Arc<Mutex<Vec<RenderPipelineDescriptor>>>,
}

/// The record and how far the menu fed it to the pipeline cache.
#[derive(Resource, Default)]
pub struct Warmup {
    link: Link,
    /// Read from the store (once the renderer and `Args` are up).
    loaded: bool,
    path: std::path::PathBuf,
    record: Record,
    /// The record's entries from the last run still to feed, in order.
    todo: std::collections::VecDeque<usize>,
    /// A match asked for a pipeline this run: `record.matches` counted it.
    counted: bool,
    /// Newly asked-for pipelines not saved yet, since this.
    dirty: Option<Instant>,
    /// Recorded pipelines left out: a shader not loaded.
    skipped: usize,
    /// Recorded pipelines left out: a shader changed since.
    stale: usize,
    /// Since when the feed has had only pipelines whose shaders are still loading.
    waiting: Option<Instant>,
    /// Shader paths → this run's shaders (built when a path doesn't resolve).
    shaders: HashMap<String, AssetId<Shader>>,
    /// This run's shaders' source hashes.
    hashes: Hashes,
}

impl Warmup {
    /// Recorded pipelines not fed to the pipeline cache yet.
    pub fn pending(&self) -> usize {
        self.todo.len()
    }

    /// Queue the next `n` recorded pipelines to compile (all left: `usize::MAX`). One whose shader isn't there, or
    /// changed since it was recorded, is skipped; it compiles when the game asks for it. One whose shader is still
    /// loading waits for a later call (at most [`WAIT_MAX`]).
    pub fn feed(&mut self, server: &AssetServer, shaders: &mut Assets<Shader>, n: usize) {
        let mut out = Vec::new();
        let mut later = Vec::new();
        while out.len() < n
            && let Some(i) = self.todo.pop_front()
        {
            match self.record.descriptor(&self.record.pipelines[i].0, server, shaders, &mut self.shaders, &mut self.hashes) {
                Ok(d) => out.push(d),
                Err(Miss::Loading) => later.push(i),
                Err(Miss::Gone) => self.skipped += 1,
                Err(Miss::Changed) => self.stale += 1,
            }
        }
        if out.is_empty() && !later.is_empty() && self.todo.is_empty() {
            if self.waiting.get_or_insert_with(Instant::now).elapsed() >= WAIT_MAX {
                self.skipped += later.len();
                later.clear();
            }
        } else {
            self.waiting = None;
        }
        self.todo.extend(later);
        if self.todo.is_empty() && !out.is_empty() {
            info!(
                "pipelines: the record fed to the pipeline cache ({} skipped: a shader not loaded; {} changed since) at {:.2} s",
                self.skipped,
                self.stale,
                crate::stall::since_start()
            );
        }
        if !out.is_empty() {
            self.link.warm.lock().unwrap().extend(out);
        }
    }
}

/// `pipelines.json`: the GPU it's for, the matches played, and the pipelines with their layouts, shader paths and
/// shader def lists interned.
#[derive(Serialize, Deserialize, Default)]
struct Record {
    version: u32,
    device: String,
    /// Matches that asked for a pipeline (the age [`KEEP`] counts in).
    matches: u32,
    shaders: Vec<String>,
    layouts: Vec<Layout>,
    defs: Vec<Vec<ShaderDefVal>>,
    /// Each with the match count when one last asked for it.
    pipelines: Vec<(Pipeline, u32)>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Layout {
    label: String,
    entries: Vec<BindGroupLayoutEntry>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Stage {
    shader: u32,
    /// The shader's [`Hashes::get`] when recorded.
    hash: u64,
    defs: u32,
    entry: Option<String>,
    /// The stage's pipeline-overridable constants (none in records made before Bevy 0.20).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    constants: Vec<(String, f64)>,
}

/// Why a recorded pipeline can't be queued (yet).
#[derive(Debug, PartialEq)]
enum Miss {
    /// A shader (or one it imports) is still loading.
    Loading,
    /// A shader isn't in this build, or the record is damaged.
    Gone,
    /// A shader's source changed since it was recorded: its bindings may not fit the recorded layout.
    Changed,
}

/// Shaders' source hashes, each over its own source and those of everything it imports, all the way down: equal
/// across runs and platforms (FNV-1a, not std's hasher) for the same sources. Kept per shader for the run.
#[derive(Default)]
struct Hashes(HashMap<AssetId<Shader>, u64>);

impl Hashes {
    /// `id`'s hash; `None` while it isn't loaded. P143: only WESL shaders have imports (Bevy 0.20), scanned so that
    /// each item is named twice, as the module and as `module::item`, along with modules behind an `@if` that may never
    /// load; Bevy's shader cache follows those that resolve and skips the rest, and so does the hash. An import that
    /// loads late changes the hash, which leaves the pipeline out of this run's warm-up, never compiled stale.
    fn get(&mut self, shaders: &Assets<Shader>, id: AssetId<Shader>) -> Option<u64> {
        if let Some(&h) = self.0.get(&id) {
            return Some(h);
        }
        let root = shaders.get(id)?;
        let by_import: HashMap<&ShaderImport, &Shader> = shaders.iter().map(|(_, s)| (&s.import_path, s)).collect();
        let mut h = Fnv::default();
        let mut seen = std::collections::HashSet::from([root.import_path.clone()]);
        let mut stack = vec![root];
        while let Some(s) = stack.pop() {
            match &s.source {
                Source::Wgsl(t) | Source::Wesl(t) => h.chunk(t.as_bytes()),
                Source::SpirV(b) => h.chunk(b),
            }
            h.chunk(format!("{:?}", s.shader_defs).as_bytes());
            for import in &s.imports {
                if seen.insert(import.clone())
                    && let Some(found) = by_import.get(import)
                {
                    stack.push(found);
                }
            }
        }
        self.0.insert(id, h.0);
        Some(h.0)
    }
}

/// 64-bit FNV-1a, each chunk length-prefixed.
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn chunk(&mut self, bytes: &[u8]) {
        for &b in (bytes.len() as u64).to_le_bytes().iter().chain(bytes) {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Buffer {
    stride: u64,
    step: VertexStepMode,
    attributes: Vec<VertexAttribute>,
}

/// One render pipeline's descriptor.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct Pipeline {
    label: Option<String>,
    layout: Vec<u32>,
    immediate: u32,
    vertex: Stage,
    buffers: Vec<Buffer>,
    primitive: PrimitiveState,
    depth: Option<DepthStencilState>,
    multisample: MultisampleState,
    fragment: Option<(Stage, Vec<Option<ColorTargetState>>)>,
    zero_init: bool,
}

/// `v`'s index in `table`, added if new.
fn intern<T: PartialEq>(table: &mut Vec<T>, v: T) -> u32 {
    (table.iter().position(|t| *t == v).unwrap_or_else(|| {
        table.push(v);
        table.len() - 1
    })) as u32
}

impl Record {
    /// `d` as a record entry; `None` when a shader has no path (or isn't all loaded).
    fn entry(&mut self, d: &RenderPipelineDescriptor, shaders: &Assets<Shader>, hashes: &mut Hashes) -> Option<Pipeline> {
        type Constants = [(std::borrow::Cow<'static, str>, f64)];
        let mut stage = |shader: &Handle<Shader>, defs: &[ShaderDefVal], entry: &Option<std::borrow::Cow<'static, str>>, constants: &Constants| {
            let path = shaders.get(shader.id()).map(|s| s.path.clone()).filter(|p| !p.is_empty())?;
            let hash = hashes.get(shaders, shader.id())?;
            Some(Stage {
                shader: intern(&mut self.shaders, path),
                hash,
                defs: intern(&mut self.defs, defs.to_vec()),
                entry: entry.as_ref().map(|e| e.to_string()),
                constants: constants.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            })
        };
        let vertex = stage(&d.vertex.shader, &d.vertex.shader_defs, &d.vertex.entry_point, &d.vertex.constants)?;
        let fragment = match &d.fragment {
            Some(f) => Some((stage(&f.shader, &f.shader_defs, &f.entry_point, &f.constants)?, f.targets.clone())),
            None => None,
        };
        Some(Pipeline {
            label: d.label.as_ref().map(|l| l.to_string()),
            layout: d.layout.iter().map(|l| intern(&mut self.layouts, Layout { label: l.label.to_string(), entries: l.entries.clone() })).collect(),
            immediate: d.immediate_size,
            vertex,
            buffers: d.vertex.buffers.iter().map(|b| Buffer { stride: b.array_stride, step: b.step_mode, attributes: b.attributes.clone() }).collect(),
            primitive: d.primitive,
            depth: d.depth_stencil.clone(),
            multisample: d.multisample,
            fragment,
            zero_init: d.zero_initialize_workgroup_memory,
        })
    }

    /// Entry `p` as this run's descriptor, if its shaders are all there and unchanged since it was recorded.
    fn descriptor(
        &self,
        p: &Pipeline,
        server: &AssetServer,
        shaders: &mut Assets<Shader>,
        ids: &mut HashMap<String, AssetId<Shader>>,
        hashes: &mut Hashes,
    ) -> Result<RenderPipelineDescriptor, Miss> {
        let mut handle = |s: &Stage| {
            let handle = Self::shader(self.shaders.get(s.shader as usize).ok_or(Miss::Gone)?, server, shaders, ids)?;
            match hashes.get(shaders, handle.id()) {
                Some(h) if h == s.hash => Ok(handle),
                Some(_) => Err(Miss::Changed),
                None if server.load_state(handle.id()).is_failed() => Err(Miss::Gone),
                None => Err(Miss::Loading),
            }
        };
        let vertex_shader = handle(&p.vertex)?;
        let fragment = match &p.fragment {
            Some((s, targets)) => Some(FragmentState {
                shader: handle(s)?,
                shader_defs: self.defs.get(s.defs as usize).ok_or(Miss::Gone)?.clone(),
                entry_point: s.entry.clone().map(Into::into),
                targets: targets.clone(),
                constants: s.constants.iter().map(|(k, v)| (k.clone().into(), *v)).collect(),
            }),
            None => None,
        };
        let layout = p
            .layout
            .iter()
            .map(|&i| self.layouts.get(i as usize).map(|l| BindGroupLayoutDescriptor { label: l.label.clone().into(), entries: l.entries.clone() }))
            .collect::<Option<_>>()
            .ok_or(Miss::Gone)?;
        Ok(RenderPipelineDescriptor {
            label: p.label.clone().map(Into::into),
            layout,
            immediate_size: p.immediate,
            vertex: VertexState {
                shader: vertex_shader,
                shader_defs: self.defs.get(p.vertex.defs as usize).ok_or(Miss::Gone)?.clone(),
                entry_point: p.vertex.entry.clone().map(Into::into),
                constants: p.vertex.constants.iter().map(|(k, v)| (k.clone().into(), *v)).collect(),
                buffers: p.buffers.iter().map(|b| VertexBufferLayout { array_stride: b.stride, step_mode: b.step, attributes: b.attributes.clone() }).collect(),
            },
            primitive: p.primitive,
            depth_stencil: p.depth.clone(),
            multisample: p.multisample,
            fragment,
            zero_initialize_workgroup_memory: p.zero_init,
        })
    }

    /// This run's shader at a recorded path.
    fn shader(path: &str, server: &AssetServer, shaders: &mut Assets<Shader>, ids: &mut HashMap<String, AssetId<Shader>>) -> Result<Handle<Shader>, Miss> {
        // an asset path (`embedded://…`) through the asset server, which hands the game's own load of it this
        // handle's asset while the pre-warmed pipeline holds it (one only `Assets` holds, it would load anew)
        if path.contains("://") {
            if let Some(handle) = server.get_handle(path.to_string()) {
                return Ok(handle);
            }
            // one a newer build embedded and this one didn't (B876): left out, not loaded (it would log every frame)
            if let Some(embedded) = path.strip_prefix("embedded://")
                && !Self::embedded(server, embedded)
            {
                return Err(Miss::Gone);
            }
            return Ok(server.load(path.to_string()));
        }
        if !ids.contains_key(path) {
            // by path, a path two shaders share left out
            ids.clear();
            let mut seen = std::collections::HashSet::new();
            let mut shared = std::collections::HashSet::new();
            for (id, s) in shaders.iter() {
                if !seen.insert(s.path.clone()) {
                    shared.insert(s.path.clone());
                }
                ids.insert(s.path.clone(), id);
            }
            ids.retain(|p, _| !shared.contains(p));
        }
        ids.get(path).and_then(|&id| shaders.get_strong_handle(id)).ok_or(Miss::Gone)
    }

    /// Whether this build embeds an asset at `path` (an `embedded://` path without the prefix). The embedded source
    /// reads from memory, so the read is ready at once.
    fn embedded(server: &AssetServer, path: &str) -> bool {
        server
            .get_source(bevy::asset::io::embedded::EMBEDDED)
            .is_ok_and(|source| bevy::tasks::block_on(source.reader().read(std::path::Path::new(path))).is_ok())
    }

    /// The record to save: the entries a match asked for within [`KEEP`] matches (the newest [`MAX`]), tables rebuilt.
    fn pruned(&self) -> Record {
        let mut keep: Vec<&(Pipeline, u32)> = self.pipelines.iter().filter(|p| p.1 + KEEP > self.matches).collect();
        if keep.len() > MAX {
            keep.sort_by_key(|p| std::cmp::Reverse(p.1));
            keep.truncate(MAX);
        }
        let mut out = Record { version: VERSION, device: self.device.clone(), matches: self.matches, ..default() };
        for (p, last) in keep {
            let mut p = p.clone();
            let stage = |s: &mut Stage, out: &mut Record| {
                s.shader = intern(&mut out.shaders, self.shaders[s.shader as usize].clone());
                s.defs = intern(&mut out.defs, self.defs[s.defs as usize].clone());
            };
            stage(&mut p.vertex, &mut out);
            if let Some((s, _)) = &mut p.fragment {
                stage(s, &mut out);
            }
            for l in &mut p.layout {
                *l = intern(&mut out.layouts, self.layouts[*l as usize].clone());
            }
            out.pipelines.push((p, *last));
        }
        out
    }
}

/// The GPU and backend a record is for.
fn device(info: &RenderAdapterInfo) -> String {
    format!("{} | {:?} | {}", info.name, info.backend, info.driver_info)
}

/// The device features a bind group layout entry needs (B1154): only a binding array (`count`) needs any, as wgpu
/// validates them.
fn needs(e: &BindGroupLayoutEntry) -> WgpuFeatures {
    if e.count.is_none() {
        return WgpuFeatures::empty();
    }
    match e.ty {
        BindingType::Buffer { ty: BufferBindingType::Storage { .. }, .. } => WgpuFeatures::BUFFER_BINDING_ARRAY | WgpuFeatures::STORAGE_RESOURCE_BINDING_ARRAY,
        BindingType::Buffer { .. } => WgpuFeatures::BUFFER_BINDING_ARRAY,
        BindingType::Sampler(_) | BindingType::Texture { .. } => WgpuFeatures::TEXTURE_BINDING_ARRAY,
        BindingType::StorageTexture { .. } => WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::STORAGE_RESOURCE_BINDING_ARRAY,
        _ => WgpuFeatures::empty(),
    }
}

/// The device features entry `p` needs apart from its layouts (B1154), as wgpu validates a render pipeline: its
/// primitive state, immediates, 64-bit vertex attributes, dual-source blending and its texture formats.
fn pipeline_needs(p: &Pipeline) -> WgpuFeatures {
    use bevy::render::render_resource::{PolygonMode, VertexFormat};
    let mut f = WgpuFeatures::empty();
    let primitive = &p.primitive;
    f.set(WgpuFeatures::DEPTH_CLIP_CONTROL, primitive.unclipped_depth);
    f.set(WgpuFeatures::POLYGON_MODE_LINE, primitive.polygon_mode == PolygonMode::Line);
    f.set(WgpuFeatures::POLYGON_MODE_POINT, primitive.polygon_mode == PolygonMode::Point);
    f.set(WgpuFeatures::CONSERVATIVE_RASTERIZATION, primitive.conservative);
    f.set(WgpuFeatures::IMMEDIATES, p.immediate != 0);
    let wide = |a: &VertexAttribute| matches!(a.format, VertexFormat::Float64 | VertexFormat::Float64x2 | VertexFormat::Float64x3 | VertexFormat::Float64x4);
    f.set(WgpuFeatures::VERTEX_ATTRIBUTE_64BIT, p.buffers.iter().any(|b| b.attributes.iter().any(wide)));
    if let Some(d) = &p.depth {
        f |= d.format.required_features();
    }
    for t in p.fragment.iter().flat_map(|(_, targets)| targets.iter().flatten()) {
        f |= t.format.required_features();
        let second = t.blend.iter().flat_map(|b| [b.color, b.alpha]).flat_map(|c| [c.src_factor, c.dst_factor]).any(|x| x.ref_second_blend_source());
        f.set(WgpuFeatures::DUAL_SOURCE_BLENDING, f.contains(WgpuFeatures::DUAL_SOURCE_BLENDING) || second);
    }
    f
}

/// What a device can make (B1154): its features, and whether a texture format takes a sample count there.
struct Can<'a> {
    features: WgpuFeatures,
    samples: &'a dyn Fn(bevy::render::render_resource::TextureFormat, u32) -> bool,
}

impl Record {
    /// Entry `p` can be made on a device that `can` (B1154): the pipeline, its formats at its sample count, and every
    /// layout it names.
    fn fits(&self, p: &Pipeline, can: &Can) -> bool {
        let count = p.multisample.count;
        let mut formats = p.depth.iter().map(|d| d.format).chain(p.fragment.iter().flat_map(|(_, targets)| targets.iter().flatten().map(|t| t.format)));
        can.features.contains(pipeline_needs(p))
            && (count == 1 || formats.all(|f| (can.samples)(f, count)))
            && p.layout.iter().all(|&i| self.layouts.get(i as usize).is_none_or(|l| l.entries.iter().all(|e| can.features.contains(needs(e)))))
    }

    /// The entries to feed on a device that `can`, in order, and how many were left out.
    fn feedable(&self, can: &Can) -> (std::collections::VecDeque<usize>, usize) {
        let todo: std::collections::VecDeque<usize> = (0..self.pipelines.len()).filter(|&i| self.fits(&self.pipelines[i].0, can)).collect();
        let left_out = self.pipelines.len() - todo.len();
        (todo, left_out)
    }
}

/// Main world: loads the record once the renderer is up, adds the pipelines the game newly asked for and saves it once
/// they stop coming.
fn collect<Match: Resource>(
    mut w: ResMut<Warmup>,
    args: Option<Res<crate::Args>>,
    info: Option<Res<RenderAdapterInfo>>,
    render_device: Option<Res<RenderDevice>>,
    adapter: Option<Res<RenderAdapter>>,
    shaders: Res<Assets<Shader>>,
    game: Option<Res<Match>>,
) {
    let w = &mut *w;
    if !w.loaded {
        let (Some(args), Some(info), Some(render_device), Some(adapter)) = (args, info, render_device, adapter) else { return };
        w.loaded = true;
        w.path = crate::store::settings(&args.iso).with_file_name("pipelines.json");
        let device = device(&info);
        let parse = |t: &str| serde_json::from_str::<Record>(t).ok().filter(|r| r.version == VERSION);
        w.record = crate::store::read_to_string(&w.path)
            .ok()
            .and_then(|t| parse(&t))
            .filter(|r| r.device == device)
            .or_else(|| SEED.and_then(parse).map(|r| Record { device: device.clone(), ..r }))
            .unwrap_or(Record { version: VERSION, device, ..default() });
        // the format features wgpu validates sample counts against: the adapter's own where the device has them
        let features = render_device.features();
        let own = features.contains(WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
            || !adapter.get_downlevel_capabilities().flags.contains(bevy::render::render_resource::DownlevelFlags::WEBGPU_TEXTURE_FORMAT_SUPPORT);
        let samples = |f: bevy::render::render_resource::TextureFormat, n| {
            let formats = if own { adapter.get_texture_format_features(f) } else { f.guaranteed_format_features(features) };
            formats.flags.sample_count_supported(n)
        };
        let (todo, left_out) = w.record.feedable(&Can { features, samples: &samples });
        w.todo = todo;
        info!("pipelines: {} recorded for this GPU ({left_out} left out: they need a feature it lacks)", w.todo.len());
    }
    let asked = std::mem::take(&mut *w.link.asked.lock().unwrap());
    if !asked.is_empty() {
        if game.is_some() && !std::mem::replace(&mut w.counted, true) {
            w.record.matches += 1;
        }
        let last = w.record.matches;
        for d in &asked {
            let Some(p) = w.record.entry(d, &shaders, &mut w.hashes) else { continue };
            match w.record.pipelines.iter_mut().find(|q| q.0 == p) {
                Some(q) => q.1 = last,
                None => w.record.pipelines.push((p, last)),
            }
        }
        w.dirty = Some(Instant::now());
    }
    if w.dirty.is_some_and(|t| t.elapsed() >= SAVE_AFTER) {
        w.dirty = None;
        let record = w.record.pruned();
        match serde_json::to_string(&record) {
            Ok(text) => {
                if let Err(e) = crate::store::write(&w.path, &text) {
                    warn!("pipelines: couldn't save {}: {e}", w.path.display());
                }
            }
            Err(e) => warn!("pipelines: {e}"),
        }
    }
}

/// Render world: the menu's pre-warm descriptors into the pipeline cache.
fn prewarm(link: Res<Link>, cache: Res<PipelineCache>) {
    for d in std::mem::take(&mut *link.warm.lock().unwrap()) {
        let _: CachedRenderPipelineId = cache.prewarm_render_pipeline(d);
    }
}

/// Render world: each render pipeline the game asked for, once it's built, to the main world's record.
fn report(link: Res<Link>, cache: Res<PipelineCache>, mut done: Local<Vec<bool>>) {
    let mut asked = Vec::new();
    let n = cache.pipelines().count();
    if done.len() < n {
        done.resize(n, false);
    }
    for (id, p) in cache.pipelines().enumerate() {
        if done[id] {
            continue;
        }
        let PipelineDescriptor::RenderPipelineDescriptor(d) = &p.descriptor else {
            done[id] = true;
            continue;
        };
        if matches!(p.state, CachedPipelineState::Ok(_)) && cache.requested(id) {
            asked.push((**d).clone());
            done[id] = true;
        }
    }
    if !asked.is_empty() {
        link.asked.lock().unwrap().extend(asked);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{BindingType, BufferBindingType, ShaderStages, TextureFormat, VertexFormat};

    fn desc(shader: &Handle<Shader>, label: &str, def: i32) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some(label.to_string().into()),
            layout: vec![BindGroupLayoutDescriptor {
                label: "view".into(),
                entries: vec![BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX_FRAGMENT,
                    ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None },
                    count: None,
                }],
            }],
            vertex: VertexState {
                shader: shader.clone(),
                shader_defs: vec!["SKINNED".into(), ShaderDefVal::Int("LAYER".into(), def)],
                buffers: vec![VertexBufferLayout::from_vertex_formats(VertexStepMode::Vertex, [VertexFormat::Float32x3, VertexFormat::Float32x2])],
                ..default()
            },
            fragment: Some(FragmentState {
                shader: shader.clone(),
                shader_defs: vec!["SKINNED".into()],
                targets: vec![Some(TextureFormat::Rgba8UnormSrgb.into())],
                ..default()
            }),
            ..default()
        }
    }

    /// A descriptor goes into the record, through the JSON and back out equal; one no match asked for in [`KEEP`]
    /// matches is left out of the saved record, with the tables only it used.
    #[test]
    fn the_seed_is_this_format() {
        let Some(seed) = SEED else { return };
        let seed: Record = serde_json::from_str(seed).expect("pipelines-apple.json parses");
        assert_eq!(seed.version, VERSION, "re-record pipelines-apple.json on an Apple device after a format change");
        assert!(seed.pipelines.len() > 50);
    }

    /// B1154: the seed's pipelines (recorded on an iPhone) that need binding arrays or unclipped depth aren't fed on a
    /// device without them (the iOS Simulator); the rest are, and all of them where every feature is on.
    #[test]
    fn a_pipeline_the_device_cant_make_is_left_out() {
        let Some(seed) = SEED else { return };
        let seed: Record = serde_json::from_str(seed).unwrap();
        let any = |_, _| true;
        let can = |features| Can { features, samples: &any };
        let (all, none_out) = seed.feedable(&can(WgpuFeatures::all()));
        assert_eq!((all.len(), none_out), (seed.pipelines.len(), 0));
        let (fed, left_out) = seed.feedable(&can(WgpuFeatures::empty()));
        assert!(left_out > 0, "the seed has bindless pipelines");
        assert_eq!(fed.len() + left_out, seed.pipelines.len());
        for &i in &fed {
            let p = &seed.pipelines[i].0;
            assert!(p.layout.iter().all(|&l| seed.layouts[l as usize].entries.iter().all(|e| e.count.is_none())), "{:?} fed with a binding array", p.label);
            assert!(!p.primitive.unclipped_depth, "{:?} fed with unclipped depth", p.label);
        }
        assert!(fed.iter().zip(fed.iter().skip(1)).all(|(a, b)| a < b), "in the record's order");
        assert!(seed.pipelines.iter().any(|p| p.0.primitive.unclipped_depth), "the seed has unclipped-depth prepasses");
        let unclipped = WgpuFeatures::all() - WgpuFeatures::DEPTH_CLIP_CONTROL;
        assert!(seed.feedable(&can(unclipped)).1 > 0, "left out for unclipped depth alone");
        // the simulator's formats take 1 or 4 samples, the iPhone's 2 too
        let no_two = |_, n| n != 2;
        let (fed, left_out) = seed.feedable(&Can { features: WgpuFeatures::all(), samples: &no_two });
        assert!(left_out > 0, "the seed has 2x MSAA pipelines");
        assert!(fed.iter().all(|&i| seed.pipelines[i].0.multisample.count != 2));
    }

    #[test]
    fn binding_arrays_need_their_features() {
        let entry = |ty, count| BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::FRAGMENT, ty, count };
        let texture = BindingType::Texture { sample_type: bevy::render::render_resource::TextureSampleType::Float { filterable: true }, view_dimension: bevy::render::render_resource::TextureViewDimension::D2, multisampled: false };
        let storage = BindingType::Buffer { ty: BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None };
        assert_eq!(needs(&entry(texture, None)), WgpuFeatures::empty());
        assert_eq!(needs(&entry(texture, std::num::NonZeroU32::new(16))), WgpuFeatures::TEXTURE_BINDING_ARRAY);
        assert_eq!(needs(&entry(storage, std::num::NonZeroU32::new(16))), WgpuFeatures::BUFFER_BINDING_ARRAY | WgpuFeatures::STORAGE_RESOURCE_BINDING_ARRAY);
    }

    #[test]
    fn a_recorded_pipeline_comes_back_equal() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default())).init_asset::<Shader>();
        let w = app.world_mut();
        let server = w.resource::<AssetServer>().clone();
        let mut shaders = w.remove_resource::<Assets<Shader>>().unwrap();
        let shader = shaders.add(Shader::from_wgsl("@vertex fn vertex() {}", "test/pipelines.wgsl"));
        let mut record = Record { version: VERSION, device: "test".into(), ..default() };
        let (old, new) = (desc(&shader, "old", 1), desc(&shader, "new", 2));
        let mut hashes = Hashes::default();
        let p = record.entry(&old, &shaders, &mut hashes).unwrap();
        record.pipelines.push((p, 0));
        record.matches = KEEP;
        let p = record.entry(&new, &shaders, &mut hashes).unwrap();
        record.pipelines.push((p, KEEP));
        assert_eq!(record.defs.len(), 3);
        let saved: Record = serde_json::from_str(&serde_json::to_string(&record.pruned()).unwrap()).unwrap();
        assert_eq!(saved.pipelines.len(), 1, "the old one dropped");
        assert_eq!(saved.defs.len(), 2, "its LAYER=1 defs with it");
        let back = saved.descriptor(&saved.pipelines[0].0, &server, &mut shaders, &mut HashMap::new(), &mut Hashes::default()).unwrap();
        assert!(back == new, "the same descriptor back");
    }

    /// A recorded pipeline whose shader, or a module it imports, changed in a later build (its bindings may have moved
    /// under the recorded layout) is left out instead of compiled; one whose shaders are as recorded comes back.
    #[test]
    fn a_pipeline_whose_shader_changed_is_left_out() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default())).init_asset::<Shader>();
        let w = app.world_mut();
        let server = w.resource::<AssetServer>().clone();
        // WESL modules named `test::view`/`test::main` (as from `embedded://`), at plain paths so the record finds
        // them in `Assets` by path rather than through the asset server
        let wesl = |source: String, name: &str| Shader { path: format!("test/{name}.wesl"), ..Shader::from_wesl(source, format!("embedded://test/{name}.wesl")) };
        let build = |module: &str, main: &str| {
            let mut shaders = Assets::<Shader>::default();
            shaders.add(wesl(module.to_string(), "view"));
            let main = shaders.add(wesl(format!("import test::view::a;\n{main}"), "main"));
            (shaders, main)
        };
        let (shaders, main) = build("@group(0) @binding(0) var<uniform> a: f32;", "@vertex fn vertex() { let x = a; }");
        let mut record = Record { version: VERSION, device: "test".into(), ..default() };
        let p = record.entry(&desc(&main, "p", 1), &shaders, &mut Hashes::default()).unwrap();
        record.pipelines.push((p, 0));
        let record: Record = serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
        let fed = |(mut shaders, _): (Assets<Shader>, Handle<Shader>)| {
            record.descriptor(&record.pipelines[0].0, &server, &mut shaders, &mut HashMap::new(), &mut Hashes::default()).map(|_| ())
        };
        assert_eq!(fed(build("@group(0) @binding(0) var<uniform> a: f32;", "@vertex fn vertex() { let x = a; }")), Ok(()), "the same build");
        assert_eq!(fed(build("@group(0) @binding(0) var<uniform> a: f32;", "@vertex fn vertex() { let y = a; }")), Err(Miss::Changed), "the shader edited");
        assert_eq!(fed(build("@group(0) @binding(1) var<uniform> a: f32;", "@vertex fn vertex() { let x = a; }")), Err(Miss::Changed), "an import edited");
        let mut shaders = Assets::<Shader>::default();
        shaders.add(wesl("import test::view::a;\n@vertex fn vertex() { let x = a; }".into(), "main"));
        assert_eq!(fed((shaders, Handle::default())), Err(Miss::Changed), "an import not loaded yet");
    }

    /// A recorded `embedded://` shader this build doesn't embed (written by a newer build) is left out without a load,
    /// so the asset server never logs it missing; one this build embeds loads through the asset server.
    #[test]
    fn a_shader_this_build_never_embedded_is_left_out() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default())).init_asset::<Shader>();
        app.world().resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>().insert_asset(
            "hst_base/here.wesl".into(),
            std::path::Path::new("hst_base/here.wesl"),
            b"@vertex fn vertex() {}".as_slice(),
        );
        let w = app.world_mut();
        let server = w.resource::<AssetServer>().clone();
        let mut shaders = w.remove_resource::<Assets<Shader>>().unwrap();
        let mut ids = HashMap::new();
        assert_eq!(Record::shader("embedded://hst_base/nope.wesl", &server, &mut shaders, &mut ids).err(), Some(Miss::Gone));
        assert!(server.get_handle::<Shader>("embedded://hst_base/nope.wesl").is_none(), "nothing loaded");
        // a record entry naming it, as a newer build writes one
        let mut record = Record { version: VERSION, device: "test".into(), ..default() };
        let shader = shaders.add(Shader::from_wgsl("@vertex fn vertex() {}", "test/pipelines.wgsl"));
        let p = record.entry(&desc(&shader, "p", 1), &shaders, &mut Hashes::default()).unwrap();
        record.pipelines.push((p, 0));
        record.shaders = vec!["embedded://hst_base/nope.wesl".into()];
        assert_eq!(record.descriptor(&record.pipelines[0].0, &server, &mut shaders, &mut ids, &mut Hashes::default()).err(), Some(Miss::Gone));
        assert!(server.get_handle::<Shader>("embedded://hst_base/nope.wesl").is_none(), "nothing loaded");
        assert!(Record::shader("embedded://hst_base/here.wesl", &server, &mut shaders, &mut ids).is_ok(), "an embedded one loads");
    }
}
