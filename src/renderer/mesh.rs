//! Mesh primitives — vertex/index buffers for renderable geometry.
//!
//! The vertex itself is plain data and lives in the core (`humanity_core::vertex::Vertex`, since the
//! crate split's rung 0); what stays here is its GPU side: the buffer layouts that describe it
//! and the per-instance record to wgpu, and the buffers.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use humanity_core::vertex::Vertex;

/// wgpu vertex buffer layout of a `Vertex`, matching the PBR-lite shader. A free function
/// rather than a method because `Vertex` is the core's type and this layout is the renderer's
/// business.
pub fn vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            // position @ location(0)
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            // normal @ location(1)
            wgpu::VertexAttribute {
                offset: 12,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            },
            // uv @ location(2)
            wgpu::VertexAttribute {
                offset: 24,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x2,
            },
        ],
    }
}

/// Vertex buffer slot 2: the vertex's position LAST frame (temporal anti-aliasing's motion target,
/// renderer/taa.rs), read from a buffer in the `Vertex` layout: a compute-skinned near body's
/// last-frame copy (`Mesh::prev_vertex_buffer`), or the mesh's own vertex buffer again for every
/// mesh that does not deform. Location 3, the position at offset 0 of each 32-byte vertex.
pub fn prev_position_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[wgpu::VertexAttribute { offset: 0, shader_location: 3, format: wgpu::VertexFormat::Float32x3 }],
    }
}

/// Vertex buffer slot 1: per-INSTANCE data (draw-batching increment 2,
/// widened for grass strands in v0.1091). THREE vec4s per instance:
///
///   location 4 `inst_pos_fade`  xyz = translation, w = LOD fade
///   location 5 `inst_up_scale`  grass: local radial up, w = height in m
///   location 6 `inst_grass`     grass: yaw, wind phase, packed colour, -
///
/// Every PBR pipeline declares this slot; classic draws bind a 48-byte
/// zero dummy, terrain-batch draws bind the arena's instance buffer
/// (locations 5-6 zero), and the grass draw binds its own. Attribute
/// fetch (unlike the instance_index builtin) respects first_instance in
/// BOTH direct and indirect draws on every backend, which is what makes
/// one multi_draw_indexed_indirect over 12k patches portable.
///
/// WHY WIDEN A SHARED LAYOUT rather than give grass its own pipeline:
/// a fourth PBR PSO costs ~10 s of COLD BOOT on this GPU (the megashader
/// bakes whole into each PSO -- see the parallel-compile note in
/// pipeline.rs), permanently, for every user, to save 32 bytes per
/// terrain patch instance. The widened layout costs ~110 KB of extra
/// per-frame upload at a 3.4k-patch working set and nothing else; a
/// vertex layout may declare attributes a given entry point ignores.
pub fn instance_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: INSTANCE_STRIDE,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 4,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: 16,
                shader_location: 5,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: 32,
                shader_location: 6,
                format: wgpu::VertexFormat::Float32x4,
            },
        ],
    }
}

/// Bytes per per-instance record on vertex slot 1. Everything that binds
/// that slot must use this stride: the classic dummy, the patch arena's
/// instance buffer and the grass instance buffer.
pub const INSTANCE_STRIDE: wgpu::BufferAddress = 48;

/// One grass tiller for the instanced strand draw (v0.1091). Matches
/// `instance_layout` exactly -- 3 vec4s, 48 bytes.
///
/// The mesh (`terrain::planet_chunks::grass_tiller_mesh`) is ONE shared
/// unit-height Y-up tiller, so everything that makes a tiller individual
/// lives here: where it stands, which way its local up points, how tall it
/// is right now (height x emergence -- the vertex stage just scales), which
/// way it faces, when it sways and what colour it is.
///
/// The colour is packed into ONE float as 8:8:8. That is not a size
/// optimisation, it is what keeps the record at three vec4s and therefore
/// inside the shared layout; 8 bits per channel is exactly what an albedo
/// texture would carry anyway.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct GrassInstance {
    /// xyz = render-space base position, w = how far it leans along the first of [`Self::axes`], radians (0 stands).
    pub pos_fade: [f32; 4],
    /// xyz = render-space local radial UP (unit), w = drawn height in metres.
    pub up_scale: [f32; 4],
    /// x = yaw about up (radians) and 8 for each 255th of its tips' glow, y = wind phase and 8 times the color of that, z = packed rgb, w = the lean along
    /// the second axis.
    pub grass: [f32; 4],
}

impl GrassInstance {
    /// The two directions along the ground a lean is told in, `up` a unit vector: `grass_axes` in
    /// 00-bindings-vertex.wgsl, which a test compares on a graphics card.
    pub fn axes(up: glam::Vec3) -> [glam::Vec3; 2] {
        let away = if up.y.abs() > 0.9 { glam::Vec3::X } else { glam::Vec3::Y };
        let first = away.cross(up).normalize();
        [first, up.cross(first)]
    }

    /// Lean it over: the way it goes is `lean`'s own, along the ground, and how far its length, radians.
    pub fn leaning(mut self, lean: glam::Vec3) -> Self {
        let [a, b] = Self::axes(glam::Vec3::new(self.up_scale[0], self.up_scale[1], self.up_scale[2]));
        self.pos_fade[3] = lean.dot(a);
        self.grass[3] = lean.dot(b);
        self
    }

    /// Light its tips: `glow` of what the grass's material sends (0 to 1). The number goes with the yaw, which stays
    /// under 8.
    pub fn glowing(mut self, glow: f32, color: [f32; 3]) -> Self {
        self.grass[0] = self.grass[0].rem_euclid(std::f32::consts::TAU) + 8.0 * (glow.clamp(0.0, 1.0) * 255.0).round();
        // Four bits each, of the root: `grass_tint` in 87-road-paint.wgsl.
        let code = color.iter().fold(0.0, |n, c| n * 16.0 + (c.clamp(0.0, 1.0).sqrt() * 15.0).round());
        self.grass[1] = self.grass[1].rem_euclid(std::f32::consts::TAU) + 8.0 * code;
        self
    }

    /// Pack a linear 0..1 rgb into one f32 as an exact integer
    /// `r*65536 + g*256 + b` (max 16,777,215 -- f32 holds every integer up
    /// to 2^24, so this is lossless in transport). The shader unpacks with
    /// the same arithmetic; `grass_instance_colour_survives_packing` pins
    /// the round trip.
    pub fn pack_color(c: [f32; 3]) -> f32 {
        let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round();
        q(c[0]) * 65536.0 + q(c[1]) * 256.0 + q(c[2])
    }

    /// The inverse, for tests and for anything CPU-side that needs to see
    /// what the shader will see.
    pub fn unpack_color(p: f32) -> [f32; 3] {
        let v = p.round().max(0.0) as u32;
        [
            ((v >> 16) & 255) as f32 / 255.0,
            ((v >> 8) & 255) as f32 / 255.0,
            (v & 255) as f32 / 255.0,
        ]
    }
}

/// GPU-resident mesh with vertex and index buffers. A clone draws from the same buffers, which stay on the card until the last
/// of them is gone.
#[derive(Clone)]
pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    /// The same vertices LAST frame, in the same layout, for the motion target of temporal
    /// anti-aliasing (renderer/taa.rs): bound at vertex slot 2, whose position `vs_main` reads as
    /// the vertex's previous place. Only a compute-skinned near body has one (its pose moves its
    /// vertices); every other mesh's vertices stand still, and slot 2 binds `vertex_buffer` itself.
    pub prev_vertex_buffer: Option<wgpu::Buffer>,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    /// Where its indices start in `index_buffer`, and what is added to each before a vertex is read
    /// (2026-11-10): 0 and 0 for a mesh with buffers of its own; a region of a person's own body in
    /// the own-mesh pool (`renderer::mesh_pool`) is a range of the pool's shared buffers. Every
    /// draw of a registry mesh goes through `indices()` and `base_vertex`.
    pub first_index: u32,
    pub base_vertex: i32,
    /// A sphere holding every vertex, in the mesh's own space: (centre x, y, z, radius), the radius
    /// padded for a vertex shader's small sway (2026-11-10, the shadow atlas culls its casters per
    /// view with it, renderer/local_shadows.rs). A negative radius means unknown: never culled.
    pub bounds: [f32; 4],
    /// Its flat pieces when it is drawn see-through (renderer/see_through.rs); none for every other mesh.
    pub panes: Vec<super::see_through::Pane>,
    /// What it is in the blocks the bounced light walks through (renderer/room_blocks.rs).
    pub shape: super::room_blocks::Shape,
    /// One number its draws tell the vertex step (`obj_told` in 00-bindings-vertex.wgsl): how a patch of the sea
    /// meets its neighbours (renderer/sea_borders.rs). 0 for every other mesh.
    pub told: f32,
    /// Its patches, for a wide and heavy one that is cut into them (humanity_terrain::patches): each casts a shadow by itself. None for
    /// every other mesh.
    pub patches: Vec<humanity_terrain::patches::Patch>,
}

/// "Unknown" for `Mesh::bounds`: a caster with it is drawn into every shadow view.
pub const UNBOUNDED: [f32; 4] = [0.0, 0.0, 0.0, -1.0];

/// The sphere `Mesh::bounds` holds for these vertices: the box's centre, the farthest vertex from it,
/// padded by a tenth and 5 cm for the vertex shader's sway (wind on a plant). No vertices: radius 0.
pub fn bounding_sphere(vertices: &[Vertex]) -> [f32; 4] {
    let Some(first) = vertices.first() else { return [0.0; 4] };
    let mut lo = glam::Vec3::from(first.position);
    let mut hi = lo;
    for v in vertices {
        let p = glam::Vec3::from(v.position);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let c = (lo + hi) * 0.5;
    let r = vertices.iter().map(|v| glam::Vec3::from(v.position).distance_squared(c)).fold(0.0f32, f32::max).sqrt();
    [c.x, c.y, c.z, r * 1.1 + 0.05]
}

impl Mesh {
    /// The index range a draw of this mesh reads.
    pub fn indices(&self) -> std::ops::Range<u32> {
        self.first_index..self.first_index + self.index_count
    }

    /// A mesh id that draws nothing, over a few bytes of `buffer` (made with VERTEX and INDEX), so it
    /// holds on to no other memory.
    /// Bind this mesh's vertices for a `vs_main` draw: slot 0, and slot 2 with where they were last
    /// frame for temporal anti-aliasing's motion target (`prev_vertex_buffer`, or the same buffer).
    pub fn bind_vertices(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_vertex_buffer(2, self.prev_vertex_buffer.as_ref().unwrap_or(&self.vertex_buffer).slice(..));
    }

    pub fn nothing(buffer: &wgpu::Buffer) -> Self {
        Mesh { vertex_buffer: buffer.clone(), prev_vertex_buffer: None, index_buffer: buffer.clone(), index_count: 0, first_index: 0, base_vertex: 0, bounds: [0.0; 4], panes: Vec::new(), shape: Default::default(), told: 0.0, patches: Vec::new() }
    }

    /// Build a mesh from raw vertex and index data.
    pub fn from_vertices(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            // COPY_SRC: the shadow atlas's GPU arena copies a caster's mesh in on the GPU (shadow_gpu.rs).
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Index Buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_SRC,
        });
        let bounds = bounding_sphere(vertices);
        Self {
            vertex_buffer,
            prev_vertex_buffer: None,
            index_buffer,
            index_count: indices.len() as u32,
            first_index: 0,
            base_vertex: 0,
            bounds,
            panes: Vec::new(),
            shape: super::room_blocks::shape_of(vertices, indices, bounds),
            told: 0.0,
            patches: Vec::new(),
        }
    }

    /// The same, with its hard edges soft where the light meets them (renderer/soft_edges.rs).
    pub fn soft_edged(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let (told, turned) = super::soft_edges::mark(vertices, indices);
        Self::from_vertices(device, &told, &turned)
    }

    /// Unit cube centered at origin (side length 1).
    pub fn cube(device: &wgpu::Device) -> Self {
        let (v, idx) = Self::cube_data();
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `cube` uploads. Every generator in this file
    /// keeps its geometry in a `*_data` function like this one, with no GPU
    /// in it, so the tests at the bottom can check the winding of all of them
    /// (BUG-128: the sphere's was inside out from June to October 2026 and
    /// nothing checked it).
    pub(crate) fn cube_data() -> (Vec<Vertex>, Vec<u32>) {
        // 24 vertices (4 per face, unique normals)
        #[rustfmt::skip]
        let vertices: &[Vertex] = &[
            // +Z face (front)
            Vertex { position: [-0.5, -0.5,  0.5], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 1.0] },
            Vertex { position: [ 0.5, -0.5,  0.5], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 1.0] },
            Vertex { position: [ 0.5,  0.5,  0.5], normal: [ 0.0,  0.0,  1.0], uv: [1.0, 0.0] },
            Vertex { position: [-0.5,  0.5,  0.5], normal: [ 0.0,  0.0,  1.0], uv: [0.0, 0.0] },
            // -Z face (back)
            Vertex { position: [ 0.5, -0.5, -0.5], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 1.0] },
            Vertex { position: [-0.5, -0.5, -0.5], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 1.0] },
            Vertex { position: [-0.5,  0.5, -0.5], normal: [ 0.0,  0.0, -1.0], uv: [1.0, 0.0] },
            Vertex { position: [ 0.5,  0.5, -0.5], normal: [ 0.0,  0.0, -1.0], uv: [0.0, 0.0] },
            // +X face (right)
            Vertex { position: [ 0.5, -0.5,  0.5], normal: [ 1.0,  0.0,  0.0], uv: [0.0, 1.0] },
            Vertex { position: [ 0.5, -0.5, -0.5], normal: [ 1.0,  0.0,  0.0], uv: [1.0, 1.0] },
            Vertex { position: [ 0.5,  0.5, -0.5], normal: [ 1.0,  0.0,  0.0], uv: [1.0, 0.0] },
            Vertex { position: [ 0.5,  0.5,  0.5], normal: [ 1.0,  0.0,  0.0], uv: [0.0, 0.0] },
            // -X face (left)
            Vertex { position: [-0.5, -0.5, -0.5], normal: [-1.0,  0.0,  0.0], uv: [0.0, 1.0] },
            Vertex { position: [-0.5, -0.5,  0.5], normal: [-1.0,  0.0,  0.0], uv: [1.0, 1.0] },
            Vertex { position: [-0.5,  0.5,  0.5], normal: [-1.0,  0.0,  0.0], uv: [1.0, 0.0] },
            Vertex { position: [-0.5,  0.5, -0.5], normal: [-1.0,  0.0,  0.0], uv: [0.0, 0.0] },
            // +Y face (top)
            Vertex { position: [-0.5,  0.5,  0.5], normal: [ 0.0,  1.0,  0.0], uv: [0.0, 1.0] },
            Vertex { position: [ 0.5,  0.5,  0.5], normal: [ 0.0,  1.0,  0.0], uv: [1.0, 1.0] },
            Vertex { position: [ 0.5,  0.5, -0.5], normal: [ 0.0,  1.0,  0.0], uv: [1.0, 0.0] },
            Vertex { position: [-0.5,  0.5, -0.5], normal: [ 0.0,  1.0,  0.0], uv: [0.0, 0.0] },
            // -Y face (bottom)
            Vertex { position: [-0.5, -0.5, -0.5], normal: [ 0.0, -1.0,  0.0], uv: [0.0, 1.0] },
            Vertex { position: [ 0.5, -0.5, -0.5], normal: [ 0.0, -1.0,  0.0], uv: [1.0, 1.0] },
            Vertex { position: [ 0.5, -0.5,  0.5], normal: [ 0.0, -1.0,  0.0], uv: [1.0, 0.0] },
            Vertex { position: [-0.5, -0.5,  0.5], normal: [ 0.0, -1.0,  0.0], uv: [0.0, 0.0] },
        ];

        #[rustfmt::skip]
        let indices: &[u32] = &[
             0,  1,  2,   2,  3,  0, // +Z
             4,  5,  6,   6,  7,  4, // -Z
             8,  9, 10,  10, 11,  8, // +X
            12, 13, 14,  14, 15, 12, // -X
            16, 17, 18,  18, 19, 16, // +Y
            20, 21, 22,  22, 23, 20, // -Y
        ];

        (vertices.to_vec(), indices.to_vec())
    }

    /// Build a mesh from an icosphere (for planet rendering).
    /// Vertices are on a sphere of the given radius, normals point outward.
    pub fn from_icosphere(
        device: &wgpu::Device,
        icosphere: &humanity_terrain::icosphere::Icosphere,
        radius: f32,
    ) -> Self {
        let vertices: Vec<Vertex> = icosphere.vertices.iter().map(|v| {
            let pos = *v * radius;
            let normal = v.normalize();
            // Simple UV from spherical coordinates
            let u = 0.5 + normal.z.atan2(normal.x) / (2.0 * std::f32::consts::PI);
            let v_coord = 0.5 - normal.y.asin() / std::f32::consts::PI;
            Vertex {
                position: [pos.x, pos.y, pos.z],
                normal: [normal.x, normal.y, normal.z],
                uv: [u, v_coord],
            }
        }).collect();

        let mut indices = Vec::with_capacity(icosphere.faces.len() * 3);
        for face in &icosphere.faces {
            indices.push(face.v0);
            indices.push(face.v1);
            indices.push(face.v2);
        }

        Self::from_vertices(device, &vertices, &indices)
    }

    /// Build a mesh from procedural planet-surface data (v0.763).
    ///
    /// Per-face RGB colors (plus the water flag that gates the ocean sun
    /// glint) ride packed inside the UV channel (see
    /// `terrain::planet_surface::pack_color_to_uv`); the PBR shader's
    /// material type 12 decodes them. All three corners of a flat-shaded
    /// face carry identical UVs, so rasterizer interpolation cannot corrupt
    /// the packed value. No new vertex layout or pipeline needed.
    pub fn from_planet_surface(
        device: &wgpu::Device,
        data: &humanity_terrain::planet_surface::SurfaceMeshData,
    ) -> Self {
        let vertices = Self::planet_surface_vertices(data);
        Self::from_vertices(device, &vertices, &data.indices)
    }

    /// The CPU-side vertex conversion from_planet_surface performs, exposed
    /// separately so the patch-arena path (draw-batching increment 1) can
    /// upload the same bytes into the shared mega-buffer WITHOUT creating
    /// per-patch GPU buffers. Both paths must stay byte-identical -- the
    /// arena's fallback IS from_planet_surface.
    pub fn planet_surface_vertices(
        data: &humanity_terrain::planet_surface::SurfaceMeshData,
    ) -> Vec<Vertex> {
        data.vertices
            .iter()
            .map(|v| Vertex {
                position: v.position,
                normal: v.normal,
                // Sprite-card sentinel (v0.961): color[0] < 0 marks a
                // textured tree card - color[1] is the pre-encoded NEGATIVE
                // uv.x (tile + horizontal coord, see planet_chunks
                // emit_sprite_card) and color[2] the vertical coord. The
                // type-12 shader branches on uv.x < -0.5.
                uv: if v.color[0] < 0.0 {
                    [v.color[1], v.color[2]]
                } else {
                    humanity_terrain::planet_surface::pack_color_to_uv_flags(
                        v.color,
                        v.water,
                        v.tree_card,
                    )
                },
            })
            .collect()
    }

    /// Minimal degenerate mesh (one zero-area triangle at the origin) used
    /// to RECYCLE renderer mesh slots: the renderer's mesh Vec is
    /// append-only, so evicting a streamed planet patch (or any other
    /// transient mesh) swaps this in via replace_mesh, freeing the old GPU
    /// buffers while keeping every existing mesh index stable. Never
    /// referenced by a RenderObject; costs ~100 bytes per parked slot.
    pub fn placeholder(device: &wgpu::Device) -> Self {
        let v = Vertex { position: [0.0; 3], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] };
        Self::from_vertices(device, &[v, v, v], &[0, 1, 2])
    }

    /// Ground plane on XZ axis (centered at origin, 10x10 units).
    pub fn plane(device: &wgpu::Device) -> Self {
        let (v, idx) = Self::plane_data();
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `plane` uploads.
    pub(crate) fn plane_data() -> (Vec<Vertex>, Vec<u32>) {
        let s = 5.0;
        let vertices: &[Vertex] = &[
            Vertex { position: [-s, 0.0, -s], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [ s, 0.0, -s], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ s, 0.0,  s], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-s, 0.0,  s], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
        ];
        let indices: &[u32] = &[0, 2, 1, 0, 3, 2];
        (vertices.to_vec(), indices.to_vec())
    }

    /// Open cylinder (solid wall, no caps) along +Y: base ring at y=0, top ring at
    /// y=height, outward normals. A placeholder aeroponic-tower column. The two
    /// rings are laid out ROW-MAJOR, bottom ring first, and wound so each wall
    /// triangle is counter-clockwise seen from outside (the side the opaque
    /// pipeline draws; checked by the winding tests at the bottom of this file).
    ///
    /// (This comment used to say the winding was "identical to `Mesh::sphere`
    /// (which renders correctly)". The index pattern was the same, but the
    /// sphere's rows run top to bottom where these run bottom to top, so the
    /// same pattern faced OUT here and IN on the sphere, which did not render
    /// correctly: BUG-128.)
    pub fn cylinder(device: &wgpu::Device, radius: f32, height: f32, segments: u32) -> Self {
        let (v, idx) = Self::cylinder_data(radius, height, segments);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `cylinder` uploads.
    pub(crate) fn cylinder_data(radius: f32, height: f32, segments: u32) -> (Vec<Vertex>, Vec<u32>) {
        let seg = segments.max(3);
        let tau = std::f32::consts::TAU;
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        // Two rings (bottom y=0, top y=height), row-major: ring * (seg+1) + i.
        for ring in 0..2u32 {
            let y = if ring == 0 { 0.0 } else { height };
            for i in 0..=seg {
                let t = i as f32 / seg as f32;
                let a = t * tau;
                let (ca, sa) = (a.cos(), a.sin());
                v.push(Vertex {
                    position: [radius * ca, y, radius * sa],
                    normal: [ca, 0.0, sa],
                    uv: [t, 1.0 - ring as f32],
                });
            }
        }
        let stride = seg + 1;
        for i in 0..seg {
            let a = i;
            let b = a + stride;
            // a on the bottom ring, b straight above it, a + 1 the next step
            // round: (b - a) x (a+1 - a) points out of the wall, so this
            // order is counter-clockwise from outside.
            idx.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
        (v, idx)
    }

    /// Closed cylinder along +Y (base at y=0, top at y=height) WITH end caps. Like
    /// `cylinder` but the top + bottom are filled (triangle fans), so it reads as a solid
    /// pedestal/drum rather than an open tube. (v0.447: the showroom pedestal top was
    /// invisible because the open cylinder had no top face.)
    pub fn cylinder_capped(device: &wgpu::Device, radius: f32, height: f32, segments: u32) -> Self {
        let (v, idx) = Self::cylinder_capped_data(radius, height, segments);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `cylinder_capped` uploads.
    pub(crate) fn cylinder_capped_data(radius: f32, height: f32, segments: u32) -> (Vec<Vertex>, Vec<u32>) {
        let seg = segments.max(3);
        let tau = std::f32::consts::TAU;
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        // Side wall (same as `cylinder`): two rings, row-major.
        for ring in 0..2u32 {
            let y = if ring == 0 { 0.0 } else { height };
            for i in 0..=seg {
                let t = i as f32 / seg as f32;
                let a = t * tau;
                let (ca, sa) = (a.cos(), a.sin());
                v.push(Vertex {
                    position: [radius * ca, y, radius * sa],
                    normal: [ca, 0.0, sa],
                    uv: [t, 1.0 - ring as f32],
                });
            }
        }
        let stride = seg + 1;
        for i in 0..seg {
            idx.extend_from_slice(&[i, i + stride, i + 1, i + 1, i + stride, i + stride + 1]);
        }
        // Bottom cap (normal -Y), wound CCW *as seen from below* so its front face points -Y under
        // the renderer's CCW-front + back-cull convention -- else the cap is culled from outside and
        // the bottom looks open. (winding fix v0.624; the side wall above is the reference winding.)
        let bc = v.len() as u32;
        v.push(Vertex { position: [0.0, 0.0, 0.0], normal: [0.0, -1.0, 0.0], uv: [0.5, 0.5] });
        for i in 0..=seg {
            let a = (i as f32 / seg as f32) * tau;
            v.push(Vertex { position: [radius * a.cos(), 0.0, radius * a.sin()], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] });
        }
        for i in 0..seg {
            idx.extend_from_slice(&[bc, bc + 1 + i, bc + 1 + i + 1]);
        }
        // Top cap (normal +Y), wound CCW *as seen from above* so its front face points +Y -- the v0.622
        // bug was BOTH caps wound inward (fronts facing into the cylinder), so back-face culling ate
        // them and tanks/cisterns rendered with no top. (winding fix v0.624.)
        let tc = v.len() as u32;
        v.push(Vertex { position: [0.0, height, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.5, 0.5] });
        for i in 0..=seg {
            let a = (i as f32 / seg as f32) * tau;
            v.push(Vertex { position: [radius * a.cos(), height, radius * a.sin()], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] });
        }
        for i in 0..seg {
            idx.extend_from_slice(&[tc, tc + 1 + i + 1, tc + 1 + i]);
        }
        (v, idx)
    }

    /// UV sphere centered at origin (outward normals), seen from OUTSIDE: every
    /// triangle is counter-clockwise from outside, the side the opaque
    /// pipeline draws. Gizmos, bulbs, heads, the showroom planet and the
    /// figures' heads all draw it. Nothing in the engine wants a sphere seen
    /// from inside; if something ever does (a sky dome, a bubble the camera
    /// sits in), give it its own constructor that reverses the order on
    /// purpose rather than flipping this one.
    pub fn sphere(device: &wgpu::Device, radius: f32, stacks: u32, slices: u32) -> Self {
        let (v, idx) = Self::sphere_data(radius, stacks, slices);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `sphere` uploads. Row `i` is the ring at
    /// `phi = PI * i / stacks` down from the north pole (+Y), so ring `i + 1`
    /// is BELOW ring `i`; column `j` runs round at `theta = TAU * j / slices`.
    pub(crate) fn sphere_data(radius: f32, stacks: u32, slices: u32) -> (Vec<Vertex>, Vec<u32>) {
        let st = stacks.max(2);
        let sl = slices.max(3);
        let pi = std::f32::consts::PI;
        let tau = std::f32::consts::TAU;
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        for i in 0..=st {
            let phi = pi * (i as f32 / st as f32);
            let (sp, cp) = (phi.sin(), phi.cos());
            for j in 0..=sl {
                let theta = tau * (j as f32 / sl as f32);
                let (stt, ct) = (theta.sin(), theta.cos());
                let (nx, ny, nz) = (sp * ct, cp, sp * stt);
                v.push(Vertex {
                    position: [radius * nx, radius * ny, radius * nz],
                    normal: [nx, ny, nz],
                    uv: [j as f32 / sl as f32, i as f32 / st as f32],
                });
            }
        }
        let row = sl + 1;
        for i in 0..st {
            for j in 0..sl {
                let a = i * row + j;
                let b = a + row;
                // a is on ring i, b straight BELOW it on ring i + 1, a + 1
                // the next step round. Going down then round, (b - a) x
                // (a+1 - a) points into the sphere, so each triangle lists
                // the step round FIRST: (a+1 - a) x (b - a) points out, which
                // is counter-clockwise from outside, the side the opaque
                // pipeline draws (FrontFace::Ccw, back faces culled).
                //
                // BUG-128: this was [a, b, a + 1, a + 1, b, b + 1] from June
                // to October 2026, every triangle facing in, so every sphere
                // drawn opaque showed its far inside. The open `cylinder`
                // above uses that same pattern correctly, because its rings
                // run UP where these run down.
                idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
            }
        }
        (v, idx)
    }

    /// Axis-aligned box of size (w, h, d) meters, centered in x/z with its BASE at
    /// y=0 so it sits on a floor when placed at a floor position. Per-face normals,
    /// same winding as `cube`. A rudimentary machine stand-in (audit/First-Playable
    /// home population, 2026-06-13).
    pub fn box_xyz(device: &wgpu::Device, w: f32, h: f32, d: f32) -> Self {
        let (v, idx) = Self::box_xyz_data(w, h, d);
        Self::from_vertices(device, &v, &idx)
    }

    /// The same box with soft edges (`soft_edged`).
    pub fn soft_box(device: &wgpu::Device, w: f32, h: f32, d: f32) -> Self {
        let (v, idx) = Self::box_xyz_data(w, h, d);
        Self::soft_edged(device, &v, &idx)
    }

    /// The vertices and indices `box_xyz` uploads.
    pub(crate) fn box_xyz_data(w: f32, h: f32, d: f32) -> (Vec<Vertex>, Vec<u32>) {
        let (x, z) = (w * 0.5, d * 0.5);
        let (y0, y1) = (0.0, h);
        #[rustfmt::skip]
        let vertices: &[Vertex] = &[
            // +Z
            Vertex { position: [-x, y0,  z], normal: [0.0, 0.0,  1.0], uv: [0.0, 1.0] },
            Vertex { position: [ x, y0,  z], normal: [0.0, 0.0,  1.0], uv: [1.0, 1.0] },
            Vertex { position: [ x, y1,  z], normal: [0.0, 0.0,  1.0], uv: [1.0, 0.0] },
            Vertex { position: [-x, y1,  z], normal: [0.0, 0.0,  1.0], uv: [0.0, 0.0] },
            // -Z
            Vertex { position: [ x, y0, -z], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0] },
            Vertex { position: [-x, y0, -z], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0] },
            Vertex { position: [-x, y1, -z], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0] },
            Vertex { position: [ x, y1, -z], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0] },
            // +X
            Vertex { position: [ x, y0,  z], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0] },
            Vertex { position: [ x, y0, -z], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [ x, y1, -z], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ x, y1,  z], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0] },
            // -X
            Vertex { position: [-x, y0, -z], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0] },
            Vertex { position: [-x, y0,  z], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-x, y1,  z], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [-x, y1, -z], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0] },
            // +Y (top)
            Vertex { position: [-x, y1,  z], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
            Vertex { position: [ x, y1,  z], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [ x, y1, -z], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [-x, y1, -z], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
            // -Y (bottom)
            Vertex { position: [-x, y0, -z], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0] },
            Vertex { position: [ x, y0, -z], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [ x, y0,  z], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [-x, y0,  z], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] },
        ];
        #[rustfmt::skip]
        let indices: &[u32] = &[
            0,1,2, 2,3,0,    4,5,6, 6,7,4,      8,9,10, 10,11,8,
            12,13,14, 14,15,12,  16,17,18, 18,19,16,  20,21,22, 22,23,20,
        ];
        (vertices.to_vec(), indices.to_vec())
    }

    /// A flat thin RING (annulus) in the XZ plane at y=0, outer radius 1.0, facing +Y. Scaled by the
    /// radius for the editor's door interaction-distance ground ring. (v0.547)
    pub fn flat_ring(device: &wgpu::Device, segments: u32) -> Self {
        let (v, idx) = Self::flat_ring_data(segments);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `flat_ring` uploads.
    pub(crate) fn flat_ring_data(segments: u32) -> (Vec<Vertex>, Vec<u32>) {
        let (inner, outer) = (0.93_f32, 1.0_f32);
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        for i in 0..=segments {
            let a = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            let u = i as f32 / segments as f32;
            v.push(Vertex { position: [c * outer, 0.0, s * outer], normal: [0.0, 1.0, 0.0], uv: [u, 0.0] });
            v.push(Vertex { position: [c * inner, 0.0, s * inner], normal: [0.0, 1.0, 0.0], uv: [u, 1.0] });
        }
        for i in 0..segments {
            let o = i * 2;
            idx.extend([o, o + 1, o + 2, o + 1, o + 3, o + 2]);
        }
        (v, idx)
    }

    /// Square-base pyramid: base side `base` centered in x/z at y=0, apex at
    /// (0, height, 0). Flat per-face normals; each side's winding is chosen so the
    /// normal points OUTWARD (away from the y-axis), so back-face culling shows the
    /// outside without needing a visual check. A rudimentary stand-in.
    pub fn pyramid(device: &wgpu::Device, base: f32, height: f32) -> Self {
        let (v, idx) = Self::pyramid_data(base, height);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `pyramid` uploads.
    pub(crate) fn pyramid_data(base: f32, height: f32) -> (Vec<Vertex>, Vec<u32>) {
        let h = base * 0.5;
        let c = [[-h, 0.0, -h], [h, 0.0, -h], [h, 0.0, h], [-h, 0.0, h]];
        let apex = [0.0, height, 0.0];
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        for i in 0..4usize {
            let mut p0 = c[i];
            let mut p1 = c[(i + 1) % 4];
            // Face normal = cross(p1-p0, apex-p0); if it points toward the axis
            // (inward), swap p0/p1 so the winding + normal both face outward.
            let cross = |a: [f32; 3], b: [f32; 3]| {
                [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
            };
            let face_n = |p0: [f32; 3], p1: [f32; 3]| {
                let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                let e2 = [apex[0] - p0[0], apex[1] - p0[1], apex[2] - p0[2]];
                let n = cross(e1, e2);
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                [n[0] / l, n[1] / l, n[2] / l]
            };
            let mut n = face_n(p0, p1);
            // Centroid horizontal direction (outward from axis).
            let cx = (p0[0] + p1[0] + apex[0]) / 3.0;
            let cz = (p0[2] + p1[2] + apex[2]) / 3.0;
            if n[0] * cx + n[2] * cz < 0.0 {
                std::mem::swap(&mut p0, &mut p1);
                n = face_n(p0, p1);
            }
            let bi = v.len() as u32;
            v.push(Vertex { position: p0, normal: n, uv: [0.0, 1.0] });
            v.push(Vertex { position: p1, normal: n, uv: [1.0, 1.0] });
            v.push(Vertex { position: apex, normal: n, uv: [0.5, 0.0] });
            idx.extend_from_slice(&[bi, bi + 1, bi + 2]);
        }
        // Base (downward normal). Wind so the front faces -Y (viewed from below):
        // the corners c0 -> c1 -> c2 -> c3 run clockwise seen from above, so
        // counter-clockwise seen from BELOW, and the base lists them in that
        // order ((c1 - c0) x (c2 - c0) is straight down). BUG-128 audit,
        // 2026-10-03: this was [bi, bi+2, bi+1, bi, bi+3, bi+2], which faced
        // +Y, up into the pyramid, despite the comment; the winding test
        // below caught it.
        let bn = [0.0, -1.0, 0.0];
        let bi = v.len() as u32;
        for &p in &c {
            v.push(Vertex { position: p, normal: bn, uv: [0.0, 0.0] });
        }
        idx.extend_from_slice(&[bi, bi + 1, bi + 2, bi, bi + 2, bi + 3]);
        (v, idx)
    }

    /// A DIAMOND (octahedron) of half-extent `r`, centred at the origin (v0.572). Six apexes on the
    /// axes, eight triangular faces, outward-wound with centroid normals. Used as a distinct centre
    /// marker for placed LIGHTS (vs the sphere orb for wall corners).
    pub fn octahedron(device: &wgpu::Device, r: f32) -> Self {
        let (v, idx) = Self::octahedron_data(r);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `octahedron` uploads.
    pub(crate) fn octahedron_data(r: f32) -> (Vec<Vertex>, Vec<u32>) {
        let top = [0.0, r, 0.0];
        let bot = [0.0, -r, 0.0];
        let eq = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        let mut face = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
            // Outward normal = the normalized centroid (the shape is centred on the origin).
            let cen = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
            let l = (cen[0] * cen[0] + cen[1] * cen[1] + cen[2] * cen[2]).sqrt().max(1e-6);
            let n = [cen[0] / l, cen[1] / l, cen[2] / l];
            let bi = v.len() as u32;
            v.push(Vertex { position: a, normal: n, uv: [0.0, 0.0] });
            v.push(Vertex { position: b, normal: n, uv: [1.0, 0.0] });
            v.push(Vertex { position: c, normal: n, uv: [0.5, 1.0] });
            idx.extend_from_slice(&[bi, bi + 1, bi + 2]);
        };
        for i in 0..4usize {
            let e0 = eq[i];
            let e1 = eq[(i + 1) % 4];
            face(top, e1, e0); // top half (outward winding)
            face(bot, e0, e1); // bottom half
        }
        (v, idx)
    }

    /// A straight ROUND tube (pipe / cable) from world point `a` to `b` with the given
    /// outer `radius` and `sides` (cross-section polygon, 8 reads round). Built in world
    /// space and placed at the origin, since the render path is translation-only. This is
    /// the realistic-pipe successor to `segment`: round section reads as plumbing/conduit
    /// rather than ducting. Used for pipe bodies, collars (fat + short), and valve bodies.
    pub fn tube(device: &wgpu::Device, a: glam::Vec3, b: glam::Vec3, radius: f32, sides: u32) -> Self {
        let (v, idx) = Self::tube_data(a, b, radius, sides);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `tube` uploads.
    pub(crate) fn tube_data(a: glam::Vec3, b: glam::Vec3, radius: f32, sides: u32) -> (Vec<Vertex>, Vec<u32>) {
        let n = sides.max(3);
        let tau = std::f32::consts::TAU;
        let dir = (b - a).normalize_or_zero();
        let dir = if dir.length_squared() < 1e-6 { glam::Vec3::Y } else { dir };
        let up = if dir.dot(glam::Vec3::Y).abs() > 0.95 { glam::Vec3::X } else { glam::Vec3::Y };
        let right = dir.cross(up).normalize_or_zero();
        let realup = right.cross(dir).normalize_or_zero();
        let mut v: Vec<Vertex> = Vec::new();
        for &p in &[a, b] {
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let ang = t * tau;
                let off = right * (ang.cos() * radius) + realup * (ang.sin() * radius);
                let pos = p + off;
                let nrm = off.normalize_or_zero();
                v.push(Vertex {
                    position: [pos.x, pos.y, pos.z],
                    normal: [nrm.x, nrm.y, nrm.z],
                    uv: [t, 0.0],
                });
            }
        }
        let stride = n + 1;
        let mut idx: Vec<u32> = Vec::new();
        for i in 0..n {
            let a0 = i;
            let a1 = i + 1;
            let b0 = i + stride;
            let b1 = i + 1 + stride;
            // Same winding convention as `segment` (outward-facing; the
            // winding tests at the bottom of this file check it).
            idx.extend_from_slice(&[a0, b0, a1, a1, b0, b1]);
        }
        (v, idx)
    }

    /// A round tube CHAINED through a polyline of world points, as one mesh
    /// (v0.781, strip lights). Each consecutive pair becomes a `tube`-style
    /// segment sharing one vertex/index buffer; ring orientation is computed
    /// per segment, so sharp corners read as hard mitered joints and a densely
    /// sampled curve (see `light::sample_strip_path`) reads as smooth. Built in
    /// world space, placed at the origin. Degenerate input (<2 points) yields a
    /// tiny stub so callers never hold an empty buffer.
    pub fn polytube(device: &wgpu::Device, points: &[glam::Vec3], radius: f32, sides: u32) -> Self {
        let (v, idx) = Self::polytube_data(points, radius, sides);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `polytube` uploads.
    pub(crate) fn polytube_data(points: &[glam::Vec3], radius: f32, sides: u32) -> (Vec<Vertex>, Vec<u32>) {
        let n = sides.max(3);
        let tau = std::f32::consts::TAU;
        let mut v: Vec<Vertex> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        let pts: Vec<glam::Vec3> = if points.len() < 2 {
            let p = points.first().copied().unwrap_or(glam::Vec3::ZERO);
            vec![p, p + glam::Vec3::X * 0.05]
        } else {
            points.to_vec()
        };
        let stride = n + 1;
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let dir = (b - a).normalize_or_zero();
            let dir = if dir.length_squared() < 1e-6 { glam::Vec3::Y } else { dir };
            let up = if dir.dot(glam::Vec3::Y).abs() > 0.95 { glam::Vec3::X } else { glam::Vec3::Y };
            let right = dir.cross(up).normalize_or_zero();
            let realup = right.cross(dir).normalize_or_zero();
            let base = v.len() as u32;
            for &p in &[a, b] {
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let ang = t * tau;
                    let off = right * (ang.cos() * radius) + realup * (ang.sin() * radius);
                    let pos = p + off;
                    let nrm = off.normalize_or_zero();
                    v.push(Vertex {
                        position: [pos.x, pos.y, pos.z],
                        normal: [nrm.x, nrm.y, nrm.z],
                        uv: [t, 0.0],
                    });
                }
            }
            for i in 0..n {
                let a0 = base + i;
                let a1 = base + i + 1;
                let b0 = base + i + stride;
                let b1 = base + i + 1 + stride;
                idx.extend_from_slice(&[a0, b0, a1, a1, b0, b1]);
            }
        }
        (v, idx)
    }

    /// A straight square-section tube (pipe / cable / connection) from world point
    /// `a` to world point `b` with the given `radius`. Built directly in world space
    /// and placed at the origin, since the placeholder render path is translation-only
    /// (no per-object rotation). Used to draw connections between machines.
    pub fn segment(device: &wgpu::Device, a: glam::Vec3, b: glam::Vec3, radius: f32) -> Self {
        let (v, idx) = Self::segment_data(a, b, radius);
        Self::from_vertices(device, &v, &idx)
    }

    /// The vertices and indices `segment` uploads.
    pub(crate) fn segment_data(a: glam::Vec3, b: glam::Vec3, radius: f32) -> (Vec<Vertex>, Vec<u32>) {
        let dir = (b - a).normalize_or_zero();
        let dir = if dir.length_squared() < 1e-6 { glam::Vec3::Y } else { dir };
        // A frame perpendicular to dir.
        let up = if dir.dot(glam::Vec3::Y).abs() > 0.95 { glam::Vec3::X } else { glam::Vec3::Y };
        let right = dir.cross(up).normalize_or_zero() * radius;
        let upn = right.normalize_or_zero().cross(dir).normalize_or_zero() * radius;
        // 4 corners at each end.
        let ends = [a, b];
        let mut v: Vec<Vertex> = Vec::new();
        for &p in &ends {
            for &(s0, s1) in &[(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let off = right * s0 + upn * s1;
                let pos = p + off;
                let n = off.normalize_or_zero();
                v.push(Vertex {
                    position: [pos.x, pos.y, pos.z],
                    normal: [n.x, n.y, n.z],
                    uv: [0.0, 0.0],
                });
            }
        }
        // 4 side quads connecting end 0 (verts 0..3) to end 1 (verts 4..7).
        let mut idx: Vec<u32> = Vec::new();
        for i in 0..4u32 {
            let a0 = i;
            let a1 = (i + 1) % 4;
            let b0 = i + 4;
            let b1 = (i + 1) % 4 + 4;
            idx.extend_from_slice(&[a0, b0, a1, a1, b0, b1]);
        }
        (v, idx)
    }
}

/// Winding check shared by the mesh tests here and in other renderer files
/// (BUG-128). For each triangle, the normal its winding gives (`(b - a) x
/// (c - a)`, the side `wgpu::FrontFace::Ccw` in renderer/pipeline.rs treats
/// as the front, in this engine's right-handed world) is compared with the
/// normals written on its three corners. Returns how many triangles were
/// checked and the numbers of those whose winding faces the other way, so a
/// caller can assert both that nothing faces in AND that the check was not
/// vacuous. Triangles with no area (a UV sphere's pole slivers, whose corners
/// sit on the pole, or within an f32 rounding of it) have no facing at all
/// and are skipped: one is "degenerate" when the sine of its corner angle at
/// `a` is under 1e-5, a test that does not depend on the mesh's size.
#[cfg(test)]
pub(crate) fn triangles_facing_against_their_normals(vertices: &[Vertex], indices: &[u32]) -> (usize, Vec<usize>) {
    let mut checked = 0;
    let mut wrong = Vec::new();
    for (k, t) in indices.chunks(3).enumerate() {
        let p = |i: u32| glam::Vec3::from(vertices[i as usize].position);
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let (e1, e2) = (b - a, c - a);
        let face = e1.cross(e2);
        if face.length() <= 1.0e-5 * e1.length() * e2.length() {
            continue;
        }
        let said: glam::Vec3 = t.iter().map(|&i| glam::Vec3::from(vertices[i as usize].normal)).sum();
        checked += 1;
        if face.dot(said) <= 0.0 {
            wrong.push(k);
        }
    }
    (checked, wrong)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tuft leaned over on the graphics card (`grass_axes` and `grass_leans` in 00-bindings-vertex.wgsl) points
    /// where `leaning` was told, wherever on the planet it stands. Seen red (2026-12-23) with the shader's second
    /// axis turned round: "standing toward [0, 1, 0]: [-0.45482287, 0.87758255, -0.15160763], not [0.45482305, ...".
    #[cfg(feature = "native")]
    #[test]
    fn a_tuft_leans_the_way_it_is_told_on_the_card() {
        use crate::renderer::test_gpu;
        use glam::Vec3;
        use wgpu::util::DeviceExt;
        let Some(gpu) = test_gpu::open(test_gpu::Ask::new("grass lean test")) else { return println!("no graphics card: not checked") };
        let (device, queue) = (&gpu.device, &gpu.queue);
        let ups = [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::new(0.3, 0.899, -0.2).normalize(), Vec3::new(0.2, 0.95, 0.1).normalize(), Vec3::new(-0.6, -0.1, 0.7).normalize()];
        let cases: Vec<(Vec3, Vec3)> = ups.iter().flat_map(|&up| [0.5_f32, 1.2].map(|over| (up, up.cross(Vec3::new(0.3, 0.2, 0.9)).normalize() * over))).collect();
        let tufts: Vec<GrassInstance> = cases
            .iter()
            .map(|&(up, lean)| GrassInstance { pos_fade: [0.0; 4], up_scale: [up.x, up.y, up.z, 1.0], grass: [0.0; 4] }.leaning(lean))
            .collect();
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl")).replace('\r', "");
        let start = shader.find("struct GroundAxes").expect("the axes");
        let end = start + shader[start..].find("@vertex").expect("the vertex stage after them");
        let source = format!(
            "struct Tuft {{ pos_fade: vec4<f32>, up_scale: vec4<f32>, grass: vec4<f32> }}\n@group(0) @binding(0) var<storage, read_write> tufts: array<Tuft>;\n{}\n\
             @compute @workgroup_size(1) fn lean(@builtin(global_invocation_id) id: vec3<u32>) {{\n\
             let t = tufts[id.x];\nlet up = t.up_scale.xyz;\n\
             tufts[id.x].up_scale = vec4<f32>(grass_leans(up, up, grass_axes(up), vec2<f32>(t.pos_fade.w, t.grass.w)), 1.0);\n}}\n",
            &shader[start..end]
        );
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("grass lean test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("grass lean test"),
            layout: None,
            module: &module,
            entry_point: Some("lean"),
            compilation_options: Default::default(),
            cache: None,
        });
        let bytes: &[u8] = bytemuck::cast_slice(&tufts);
        let on_card = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC });
        let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes.len() as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: on_card.as_entire_binding() }],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(tufts.len() as u32, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&on_card, 0, &read, 0, bytes.len() as u64);
        queue.submit([encoder.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the tufts map"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
        let leaned: Vec<GrassInstance> = bytemuck::cast_slice(&read.slice(..).get_mapped_range().expect("mapped")).to_vec();
        for ((up, lean), got) in cases.iter().zip(&leaned) {
            let over = lean.length();
            let want = *up * over.cos() + *lean / over * over.sin();
            let got = Vec3::new(got.up_scale[0], got.up_scale[1], got.up_scale[2]);
            assert!((got - want).length() < 1.0e-5, "standing toward {up}: {got}, not {want}");
        }
    }

    /// The per-instance record and the vertex layout that reads it must agree
    /// on stride and on every offset. They are declared in two places (a
    /// #[repr(C)] struct and a wgpu attribute list) and a mismatch is silent:
    /// wgpu validates the layout against the SHADER, never against the Rust
    /// type, so every instance after the first would simply fetch the wrong
    /// bytes and the sward would scatter across the world.
    #[test]
    fn grass_instance_matches_the_shared_vertex_layout() {
        assert_eq!(
            std::mem::size_of::<GrassInstance>(),
            INSTANCE_STRIDE as usize,
            "GrassInstance is not one INSTANCE_STRIDE"
        );
        let l = instance_layout();
        assert_eq!(l.array_stride, INSTANCE_STRIDE);
        let offs: Vec<u64> = l.attributes.iter().map(|a| a.offset).collect();
        let locs: Vec<u32> = l.attributes.iter().map(|a| a.shader_location).collect();
        assert_eq!(offs, vec![0, 16, 32], "instance attribute offsets moved");
        assert_eq!(locs, vec![4, 5, 6], "instance shader locations moved");
        // The patch arena writes the same slot; if its record ever stops
        // matching the stride, every batched patch after the first draws its
        // terrain at another patch's anchor.
        assert_eq!(
            std::mem::size_of::<crate::renderer::patch_arena::PatchInstance>(),
            INSTANCE_STRIDE as usize,
            "PatchInstance no longer matches the shared instance stride"
        );
    }

    /// The colour packing has to round-trip through an f32 exactly, because
    /// the shader unpacks it with integer arithmetic on `round()`. 8 bits per
    /// channel means the worst error is half a quantization step.
    #[test]
    fn grass_instance_colour_survives_packing() {
        let mut worst = 0.0f32;
        for i in 0..=255u32 {
            for (j, k) in [(0u32, 255u32), (128, 7), (255, 0), (i, i)] {
                let c = [i as f32 / 255.0, j as f32 / 255.0, k as f32 / 255.0];
                let back = GrassInstance::unpack_color(GrassInstance::pack_color(c));
                for ch in 0..3 {
                    worst = worst.max((c[ch] - back[ch]).abs());
                }
            }
        }
        assert!(worst < 1.0e-6, "packed colour drifts by {worst} - not lossless on the grid");
        // And clamps, rather than wrapping into another channel.
        let over = GrassInstance::unpack_color(GrassInstance::pack_color([2.0, -1.0, 0.5]));
        assert_eq!(over[0], 1.0);
        assert_eq!(over[1], 0.0);
        assert!((over[2] - 128.0 / 255.0).abs() < 1.0e-6);
        // Every packed value stays inside f32's exact-integer range, which is
        // what makes `round()` in the shader safe.
        assert!(GrassInstance::pack_color([1.0, 1.0, 1.0]) <= 16_777_215.0);
    }

    /// The Rust side and the shipped WGSL have to agree about grass in four
    /// places, none of which any compiler checks: the two extra instance
    /// attributes, the vertex transform gate, the wind arm and the fragment
    /// branch. Same idiom as the atlas / wind-gate lockstep tests in
    /// tree_mesh.rs - scan the shipped source for the exact literals.
    #[test]
    fn grass_material_type_23_is_wired_through_the_shipped_shader() {
        let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
        for want in [
            // the two instance attributes this layout added
            "@location(5) inst_up_scale: vec4<f32>",
            "@location(6) inst_grass: vec4<f32>",
            // vertex: the per-instance transform gate
            "let is_grass = material.params.z >= 22.5 && material.params.z < 23.5 && !is_lawn();",
            // vertex: the wind arm
            "wind_mt >= 22.5 && wind_mt < 23.5",
            // vertex: grass wind constants (W3 - the tree cap renders a gale
            // on a 35 cm blade as a breeze)
            "min(6.0e-3 * v2, 0.85)",
            // fragment: the type-23 branch
            "material_type >= 22.5 && material_type < 23.5",
            // vertex: the glow and its color come off the yaw and the phase as `glowing` puts them there, and where on the blade a spot is off the mesh
            "let yaw = vertex.inst_grass.x - 8.0 * floor(vertex.inst_grass.x / 8.0);",
            "out.pack.y = floor(vertex.inst_grass.x / 8.0) / 255.0 + 2.0 * floor(vertex.inst_grass.y / 8.0);",
            "out.uv = vec2<f32>(vertex.uv.y, vertex.position.y);",
            // fragment: and lights its edges and its rib
            "material.base_color.rgb * grass_tint(told) * grass_glow(is_lawn(), in.pack.y - 2.0 * told, in.uv, abs(s.uv_dx.x) + abs(s.uv_dy.x))",
        ] {
            assert!(
                wgsl.contains(want),
                "the shipped PBR shader does not contain `{want}` - material type 23 (grass) \
                 is not wired end to end"
            );
        }
        // The dead bit-18 grass-card dissolve is GONE, and nothing may quietly
        // reintroduce it: the baked cards it dissolved no longer exist, so the
        // branch could only ever discard real geometry by accident.
        assert!(
            !wgsl.contains("262144u"),
            "the bit-18 grass-card dissolve is back in the shader; nothing sets that bit"
        );
        // Every use of the model matrix in the VERTEX stage has to go through
        // the accessor, or grass silently transforms by whatever object
        // uniform happened to be bound at slot 0. Comment lines are stripped
        // first - the block comments in that function discuss obj_model() by
        // name at length, and counting prose is how this test first went red
        // against correct code.
        let vs_code: String = {
            let at = wgsl.find("fn vs_main(").expect("vs_main");
            let end = wgsl[at..].find("\nfn ").map(|e| at + e).unwrap_or(wgsl.len());
            wgsl[at..end]
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(
            vs_code.matches("obj_model()").count(),
            0,
            "vs_main still calls obj_model() directly - grass needs vs_model()"
        );
        assert_eq!(
            vs_code.matches("obj_normal_matrix()").count(),
            1,
            "vs_main calls obj_normal_matrix() somewhere other than the water branch \
             (which has no instanced form) - grass needs vs_rot()"
        );
    }

    /// THE SPHERE FACES OUT (BUG-128, 2026-10-03). The opaque pipeline
    /// (renderer/pipeline.rs) draws counter-clockwise triangles
    /// (`FrontFace::Ccw`) and culls the rest (`Face::Back`); in this
    /// right-handed world (camera.rs: glam::camera::rh `look_at_mat4`, `proj::directx::perspective`) a
    /// triangle a, b, c is counter-clockwise on screen exactly when
    /// `(b - a) x (c - a)` points at the camera. So every triangle of a
    /// sphere seen from outside has that normal pointing AWAY from the
    /// sphere's centre, which here is the origin: it has to agree with the
    /// triangle's centroid, `(a + b + c) / 3`, taken as a direction.
    ///
    /// Red check, run 2026-10-03: with the order `sphere_data` shipped with,
    /// `[a, b, a + 1, a + 1, b, b + 1]`, this FAILS on the first size with
    /// every checked triangle facing in (the assert's message lists them). With
    /// the order swapped, `[a, a + 1, b, a + 1, b + 1, b]`, it passes.
    ///
    /// The sizes are the ones the engine draws: the build-mode gizmos and
    /// bulbs (unit, 12 x 16 and 10 x 14), the port nodes and flow beads, the
    /// avatar's head, the showroom planet (30 m, 24 x 32), the figures' heads
    /// (16 x 24), and the smallest the constructor allows (2 x 3).
    #[test]
    fn sphere_triangles_face_away_from_its_centre() {
        use glam::Vec3;
        for (radius, stacks, slices) in [
            (1.0f32, 12u32, 16u32),
            (1.0, 10, 14),
            (0.05, 10, 12),
            (0.10, 10, 10),
            (0.14, 12, 14),
            (30.0, 24, 32),
            (0.17, 16, 24),
            (1.0, 2, 3),
        ] {
            let (v, idx) = Mesh::sphere_data(radius, stacks, slices);
            let mut faced_out = 0usize;
            let mut faced_in = Vec::new();
            for (k, t) in idx.chunks(3).enumerate() {
                let p = |i: u32| Vec3::from(v[i as usize].position);
                let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                // The normal the winding gives, by the CCW-front rule.
                let n = (b - a).cross(c - a);
                // A triangle with two corners on a pole has no area and no
                // facing (f32's sin(PI) is -8.7e-8, so the south pole's
                // corners are a hair apart and the sign there is noise).
                if n.length() <= 1.0e-5 * (b - a).length() * (c - a).length() {
                    continue;
                }
                if n.dot(a + b + c) > 0.0 {
                    faced_out += 1;
                } else {
                    faced_in.push(k);
                }
            }
            assert!(
                faced_in.is_empty(),
                "sphere r {radius}, {stacks} x {slices}: {} of {} triangles face IN \
                 (toward the centre), so the opaque pipeline culls the near side and \
                 draws the far inside: {faced_in:?}",
                faced_in.len(),
                faced_in.len() + faced_out
            );
            // And the check saw the whole sphere: every triangle but the one
            // pole sliver per slice at each pole.
            assert_eq!(
                faced_out,
                (2 * stacks * slices - 2 * slices) as usize,
                "sphere r {radius}, {stacks} x {slices}: not every triangle off the poles was checked"
            );
        }
    }

    /// EVERY GENERATOR IN THIS FILE IS WOUND TO FACE THE WAY ITS NORMALS SAY
    /// (BUG-128, 2026-10-03). The sphere was not the only place a winding
    /// could go wrong unseen: a back face is simply not drawn, so a
    /// generator wound inside out still shows SOMETHING (its far inside) and
    /// passes a glance. This runs the shared check over every closed or
    /// one-sided shape here, at the sizes and directions the engine uses them
    /// (tubes along each axis, since their frame changes near vertical).
    ///
    /// Red check, run 2026-10-03: with the pyramid's base as it shipped,
    /// `[bi, bi + 2, bi + 1, bi, bi + 3, bi + 2]` (its comment said "front
    /// faces -Y"; the winding faced +Y, into the pyramid), this FAILS with
    /// "pyramid: triangles [4, 5] ...". The sphere's old order fails it too.
    ///
    /// Not here: `placeholder` (one triangle of no area, never drawn) and the
    /// two data-driven builders. `from_icosphere`'s faces come from
    /// terrain::icosphere and are checked by the next test; the planet
    /// surface's are built and tested in terrain/.
    #[test]
    fn every_generator_here_is_wound_to_face_its_normals() {
        use glam::Vec3;
        let (o, x, y, z) = (Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z);
        let path = [Vec3::new(0.0, 2.4, 0.0), Vec3::new(1.5, 2.4, 0.0), Vec3::new(1.5, 2.4, 2.0), Vec3::new(1.5, 0.3, 2.0)];
        let cases: Vec<(&str, (Vec<Vertex>, Vec<u32>))> = vec![
            ("cube", Mesh::cube_data()),
            ("plane", Mesh::plane_data()),
            ("cylinder", Mesh::cylinder_data(9.0, 0.06, 32)),
            ("cylinder_capped", Mesh::cylinder_capped_data(0.5, 0.15, 24)),
            ("sphere", Mesh::sphere_data(1.0, 12, 16)),
            ("box_xyz", Mesh::box_xyz_data(0.5, 1.55, 0.3)),
            ("flat_ring", Mesh::flat_ring_data(48)),
            ("pyramid", Mesh::pyramid_data(1.0, 1.0)),
            ("octahedron", Mesh::octahedron_data(1.0)),
            ("tube along x", Mesh::tube_data(o - x * 0.5, o + x * 0.5, 1.0, 12)),
            ("tube up", Mesh::tube_data(o, y * 2.0, 0.05, 8)),
            ("tube along z", Mesh::tube_data(z, o, 0.05, 8)),
            ("polytube", Mesh::polytube_data(&path, 0.02, 8)),
            ("segment along x", Mesh::segment_data(o, x * 3.0, 0.05)),
            ("segment up", Mesh::segment_data(o, y * 3.0, 0.05)),
        ];
        for (name, (v, idx)) in &cases {
            let (checked, wrong) = triangles_facing_against_their_normals(v, idx);
            assert!(checked > 0, "{name}: no triangle was checked");
            assert!(
                wrong.is_empty(),
                "{name}: triangles {wrong:?} are wound against their normals (of {checked}), \
                 so the opaque pipeline culls them from the side they are meant to be seen from"
            );
        }
    }

    /// `from_icosphere` passes terrain::icosphere's faces straight through, and
    /// the planet shells' fragment entries (`fs_shell`, `fs_cloud`) read the
    /// rasterizer's `front_facing` to tell the shell's near side from its far
    /// side, so they depend on those faces being wound outward. They are; this
    /// pins it, through two subdivisions (each splits a face into four and
    /// must keep its orientation).
    #[test]
    fn icosphere_faces_wind_outward() {
        use glam::Vec3;
        let mut ico = humanity_terrain::icosphere::Icosphere::new();
        ico.subdivide_n(2);
        assert_eq!(ico.faces.len(), 320);
        for (k, f) in ico.faces.iter().enumerate() {
            let p = |i: u32| ico.vertices[i as usize];
            let (a, b, c): (Vec3, Vec3, Vec3) = (p(f.v0), p(f.v1), p(f.v2));
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "icosphere face {k} faces in");
        }
    }
}
