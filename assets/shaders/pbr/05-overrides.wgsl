// ── PIPELINE PERMUTATION SWITCHES (increment P1 of the frame-cost arc,
//    docs/design/frame-cost-arc.md section 1, 2026-09-18) ──
//
// One megashader source, several compiled programs. These are WGSL
// pipeline-overridable constants: every pipeline that compiles this module
// may set them through wgpu::PipelineCompilationOptions::constants, and naga
// substitutes the value BEFORE the backend sees the source. A switch left at
// its default keeps the branch; a switch set to false turns the guarded
// dispatch (in its class entry, 90-fragment-main.wgsl) into
// `if (false && ...)`, which DXC folds away together with every function and
// every `var<private>` table only that branch reached.
//
// Why this exists, in one paragraph. The colour fragment dispatches on
// material type, and three of its early-return branches are heavyweight
// whole programs: the atmosphere integrator (type 14, 30-atmosphere.wgsl),
// the volumetric cloud march (type 15, 40-clouds.wgsl + 41-cloud-bodies.wgsl)
// and the ocean shell (type 16, the `ocean_shell` function in
// 90-fragment-main.wgsl). The cloud march declares per-invocation private
// storage (`g_bc_lc`, 180 x vec4, zero-initialised and dynamically indexed)
// and the backend charges that frame to EVERY fragment of every pipeline
// whose entry point can reach it, whether or not the fragment ever takes the
// branch. Measured on the terrain pass with the branches made unreachable
// (phase A of P1, same boot, same frozen clock): moon-surface-200m
// gpu.celestial 44.11 -> 7.43 ms, sahara-noon-ground 31.38 -> 5.43 ms with
// the cloud branch alone removed, and the Sahara's atmosphere shell in the
// transparent pass 10.44 -> 0.19 ms, all with the image unchanged inside the
// rig's frame-to-frame noise.
//
// Which pipeline sets what lives in ONE place, `PSO_REGISTRY` in
// src/renderer/pipeline.rs, and tests there pin these declarations, the
// guards and that table against each other. The table is organised by
// MATERIAL CLASS (`shader_class` there, seven classes, each
// with its OWN fragment entry in 90-fragment-main.wgsl): the surface,
// terrain and vegetation pipelines compile all three switches off and their
// entries contain no shell dispatch at all, the water pipelines keep the
// ocean (its guard lives in fs_water), the shell pipeline keeps the
// atmosphere (fs_shell) and the cloud pipeline keeps the march (fs_cloud).
// The draw loops pick the pipeline from the material's class, so the only
// fragments that ever pay for the march's private frame are the cloud
// shell's own. With per-class entries the switches are belt and braces on
// top of the entry split: they keep the guard shape the tests pin, they let
// the gate refuse a stale pre-permutation tree, and a future heavyweight
// branch that has to live inside a shared entry still gets one. Add a
// switch here when a new branch drags a large per-invocation frame into the
// module; name it HAS_<THING>_BRANCH, default it to true, guard the dispatch
// with it as the FIRST operand of the condition inside its class entry, and
// register it in the class's live set there.
//
// Keys: wgpu carries every override value as an f64 and naga maps it onto a
// bool as `value != 0.0`, so "off" is 0.0 in the Rust map.
override HAS_ATMOSPHERE_BRANCH: bool = true;
override HAS_CLOUD_BRANCH: bool = true;
override HAS_OCEAN_BRANCH: bool = true;

// FEATURE SWITCHES (2026-09-27): a second kind. A feature switch guards a
// block in the SHARED tail (80-fragment-shared.wgsl) rather than a dispatch in
// one class entry, so it may be live in several classes; pipeline.rs
// (`ShaderClass::live_features`) says which, and every other PSO compiles the
// block out. Same rules otherwise: bool, `= true`, the FIRST operand of its
// guard, refused by validate_wgsl if missing.
//
// HAS_ROOM_GI: the per-room irradiance probe sample in frag_tail's indirect
// term (85-room-gi.wgsl, docs/design/room-gi.md). Live in the surface and
// vegetation PSOs, the classes that draw the inside of a room; off in the
// terrain, water, shell and cloud PSOs, which never draw a fragment in one.
override HAS_ROOM_GI: bool = true;

// HAS_SLAB_OCCLUSION (ship homes increment 7, lane L): the floors between a
// home's storeys keep lamp light and sunlight on their own side. Two guards,
// both on the room GI table's slab rows (85-room-gi.wgsl): the light loop in
// frag_tail tests each light's run of slabs right after its range reject, and
// sun_shadow_offset (00-bindings-vertex.wgsl) tests the sun against every slab
// ahead of the shadow map, so the tail's sun term and every in-entry
// sun_shadow call (leaf and grass transmission, the type-19 lobe: the BUG-060
// rule) are blocked alike. Live where room GI is, in the surface and vegetation
// PSOs, the classes that draw a home's inside; folded out of every other.
override HAS_SLAB_OCCLUSION: bool = true;

// HAS_ROOM_AMBIENT (2026-10-21, docs/design/room-gi.md "The room's ambient
// colour"): the room's ambient colour in frag_tail's indirect term, one texel
// of the probe atlas's last row (room_gi_ambient, 85-room-gi.wgsl). All of a
// room's indirect light on the Bounced light detail level "Ambient" and while
// the room's probes are not resident (probe streaming), the rest of the blend
// while they fade out. Live where room GI is, in the surface and vegetation
// PSOs; folded out of every other.
override HAS_ROOM_AMBIENT: bool = true;

// HAS_SHADOW_ATLAS (2026-11-10, docs/design/local-light-shadows.md): the shadow
// atlas at group 0 bindings 8-10 (renderer/local_shadows.rs). Two guards: the
// light loop in frag_tail (a shadowed room light's visibility, after its
// attenuation) and sun_shadow_offset (the near sun view, multiplied after the
// far map, so every sun term sees the people, furniture and homes near you).
// Live in the surface and vegetation PSOs and the terrain's (the ground under a
// person or a hut); folded out of the water, shell and cloud PSOs.
override HAS_SHADOW_ATLAS: bool = true;

// HAS_ROOM_SPECULAR (2026-12-22, 86-shiny.wgsl): a model with its own metal and gloss (material type
// 30) reflects the room it stands in and the shape of its lamps. Two guards in frag_tail, the light
// loop's and the indirect term's, both also behind g_shiny. Live in the surface PSOs only, the one
// class that draws such a model.
override HAS_ROOM_SPECULAR: bool = true;

// HAS_HOLES (2026-12-25): whether a surface or a plant may leave a dot out. Off in the pipelines that draw what is solid (`pipeline::SOLID`),
// and every `discard` the two can come to asks it: a graphics card that may still drop a dot cannot leave the hidden ones out before
// they are worked out, and most of the scene drops none. Neither a branch nor a feature: every other pipeline keeps it on.
override HAS_HOLES: bool = true;

// HAS_PAVING (2026-12-26): the streets' stones, lines, paint and drawings (87-path-stones.wgsl, 87-art.wgsl). On in one pipeline alone
// (`pipeline::PAVED`), which draws the grounds a street can lie on; no wall, thing or plant carries them. Like HAS_HOLES it is no class's.
override HAS_PAVING: bool = true;

// HAS_FINISHES (2026-12-23, 88-surface-finishes.wgsl): skin, cloth, clear coats, eyes and hair. Guards in frag_tail, each
// also behind the material's own word that it has one. Live in the people PSOs only (fs_people):
// in every wall's shader it cost 2.4 ms with nobody in sight.
override HAS_FINISHES: bool = true;

