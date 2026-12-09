# B1026: Court shadows flicker under the court

**Report.** On iPhone (build 2.3.0 10f5ccf, 2026-12-09) with a custom court (a Get a Grip court mod, its store name "Love Tennis Training Crt", stage 4), the person saw flicker "under the court". Settings were shadows low, fewer shadows on, render scale 67 and MSAA 2x.

**Cause.** It isn't shadow acne: court mod meshes don't cast into the shadow map. The court file holds opaque, depth-writing pieces that lie in the same plane over the same area. The under-floor end walls are two meshes with two textures, plus the floor-under piece. Both write the same depth, so the GPU picks a winner per pixel per frame: z-fighting. You see it through the court's see-through (additive) floor and glass, so it reads as flicker under the court. A scan of all 16 Get a Grip court mods found fights in every one, mostly net cover/buckle pieces in the net plane plus small pieces on props, roads and walls.

**Reproduced** on desktop on main's code. A fixed camera under the floor (HST_EYE="0,3,0,0,0,-1,0,1,0,0.9", --stage 4 --court 4 with the court mod, --scale 67 --shadows low --msaa 2x) showed the far under-floor wall as a jagged black/teal mix of two textures. After the fix the same view shows one clean wall. The match view and a fixed match-camera view look the same as before apart from animation timing.

**Fix.** New crates/hst-base/src/court_mod/coplanar.rs, called from court_mod.rs scene_off when a court glb loads. It looks at rigid pieces only: no skin, no animated node or ancestor, opaque triangles. Triangles of an earlier piece (in draw order) that lie in the same plane as a later piece (normals within 0.9995, planes within 2 mm) and overlap it in 2D (separating-axis test, more than 1 mm) get their corners pushed 2 cm along the plane normal, away from the match camera side (reference point 0,-5,15 in game space, which is off the net plane). The later piece always shows. This repeats up to 8 rounds for stacks of 3 or more pieces. Nothing is cut out. Tests: the `coplanar` tests in hst-base, including one that runs over every installed court mod when HST_MODS is set and checks that no piece still fights after the push.

## Not verified / not 1:1
- Not checked on an iPhone; only on desktop (Vulkan).
- Later-drawn-wins is a guess at what Get a Grip showed; it isn't verified against the PSP.
- Every court mod with fighting pieces changes slightly (nets, buckles, props): the earlier piece sits 2 cm back.
- A double-sided piece seen from the far side (away from the match camera) shows the earlier piece instead of the later one.
- Shadow-map flicker at shadows low wasn't ruled out on device; on desktop the shadow didn't flicker.
