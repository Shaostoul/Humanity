//! The clouds' shade on everything under them (2026-12-22, renderer-roadmap.md 0a, O1): a map of the land
//! round the camera that says how much of the Sun the clouds stop there, how much of the sky they hide and
//! how much light they pass on.
//!
//! The clouds' own sun atlas (`cloud_temporal.rs`) already knows how much cloud lies between any place
//! among them and the Sun, and the map asks it for the light from overhead. The shadow itself is looked for
//! along the Sun's own rays (`shade_ray`, since 2026-12-26): the atlas is too coarse near the ground.
//! `fs_cloud_shade` (45-cloud-temporal.wgsl) lays it out as 256 x 256 texels, 150 m each at the middle and wider outward,
//! 48 km to each side, and the map is copied beside the sky's picture (`sky_view.rs`), which every surface
//! already reads. `cloud_shade` in 08-sky-light.wgsl reads it back. Drawn every frame, nothing kept.
//!
//! No map (clouds off, the camera above them, no planet near): everything stands in the open, and a
//! planet's ground guesses from the weather's own cover (`fs_terrain`), as it does past the map's rim.

use super::Renderer;
use glam::Vec3;

/// The map's side, texels (`CLOUD_MAP` in the shaders).
pub const MAP: u32 = 256;

/// So far from every cloud the far view alone draws them (`CLOUD_FAR_ALONE_KM`, 42-cloud-far.wgsl), metres.
pub const FAR_ALONE_M: f64 = 100_000.0;

/// Whether anything can read this map or the sun atlas it comes from, with the camera `eye_m` from the planet's centre. From
/// `FAR_ALONE_M` over the highest cloud no ray is marched among them, and no surface is both near enough to ask the map and
/// under their top (`cloud_shade`, 08-sky-light.wgsl), so neither is drawn: aboard the ship they were 1.1 ms of every
/// picture for nobody (2027-01-01).
pub fn read_from(eye_m: f64, f: &super::cloud_temporal::CloudLightFrame) -> bool {
    let top = (f.shell_ratio * f.radius_m).max(f.slab_rb * f.radius_m + f64::from(super::reflect::CLOUD_TOP_M));
    eye_m - top < FAR_ALONE_M
}

/// The rows of `ShadowUniforms.clouds`: straight up at the camera (w = there is a map), across the map
/// from there, and the planet's centre with how far out the clouds begin. `sphere` is the planet the
/// camera is at (its centre as the renderer places it, its radius), `base_m` the clouds' lowest height
/// from its centre. None where there is no planet.
pub fn rows(eye: Vec3, sphere: [f32; 4], base_m: f64) -> Option<[[f32; 4]; 3]> {
    let centre = Vec3::new(sphere[0], sphere[1], sphere[2]);
    let up = (eye - centre).normalize_or_zero();
    if sphere[3] <= 0.0 || up == Vec3::ZERO || !(base_m > 0.0) {
        return None;
    }
    let side = if up.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let east = side.cross(up).normalize();
    Some([[up.x, up.y, up.z, 1.0], [east.x, east.y, east.z, 0.0], [centre.x, centre.y, centre.z, base_m as f32]])
}

/// The one pipeline that draws the map's colours.
pub fn target() -> wgpu::ColorTargetState {
    wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: None, write_mask: wgpu::ColorWrites::ALL }
}

impl Renderer {
    /// Where this frame's map lies, seen from `eye`; nought (no map) when there is no sky's picture to keep
    /// it in or no atlas to draw it from. A map that is not drawn after all (its pipeline still compiling)
    /// is black, which is no shade.
    pub(super) fn cloud_shade_rows(&self, eye: Vec3) -> [[f32; 4]; 3] {
        let drawn = self.cloud_shade && self.sky_view_uniform.is_some() && self.cloud_light_active().is_some();
        self.cloud_light_frame.filter(|_| drawn).and_then(|f| rows(eye, self.frame_body_sphere, f.slab_rb * f.radius_m)).unwrap_or_default()
    }

    /// Draw the map out of the sun atlas just baked (`atlas`; `object` and `material` are the cloud shell's
    /// own) and put it beside the sky's picture.
    pub(super) fn encode_cloud_shade(&self, encoder: &mut wgpu::CommandEncoder, object: u32, material: &wgpu::BindGroup, atlas: &wgpu::BindGroup) {
        if !self.cloud_shade {
            return;
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Cloud Shade Pass"),
            timestamp_writes: self.pass_timer("gpu.cloud_shade"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.sky_view.clouds_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline.cloud_shade_pipeline);
        pass.set_bind_group(0, &self.camera_bind_group, &[]);
        pass.set_bind_group(1, &self.object_bind_group, &[object]);
        pass.set_bind_group(2, material, &[]);
        pass.set_bind_group(3, atlas, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.sky_view.put_clouds(encoder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const READER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/08-sky-light.wgsl"));

    fn number(name: &str) -> f32 {
        let line = READER.lines().find(|l| l.starts_with(&format!("const {name}:"))).unwrap_or_else(|| panic!("{name} is in 08-sky-light.wgsl"));
        line.split_once('=').and_then(|(_, v)| v.split(';').next()).and_then(|v| v.trim().parse().ok()).unwrap_or_else(|| panic!("{line}"))
    }

    /// `cloud_map_metres` and `cloud_map_at`.
    fn metres(s: f32) -> f32 {
        number("CLOUD_MAP_NEAR_M") * s / (1.0 - number("CLOUD_MAP_BEND") * s.abs())
    }
    fn at(m: f32) -> f32 {
        m / (number("CLOUD_MAP_NEAR_M") + number("CLOUD_MAP_BEND") * m.abs())
    }

    /// The pass and its readers lay the map out the same way, it reaches as far as the atlas knows, and
    /// its middle is as fine as the atlas.
    #[test]
    fn cloud_shade_the_map_reads_back_where_it_was_drawn() {
        assert_eq!(number("CLOUD_MAP"), MAP as f32);
        for s in [-1.0f32, -0.7, -0.01, 0.0, 0.3, 0.99] {
            assert!((at(metres(s)) - s).abs() < 1.0e-5, "{s} came back {}", at(metres(s)));
        }
        let atlas_reach = super::super::cloud_temporal::CLOUD_LC_COARSE_NX as f32 * super::super::cloud_temporal::CLOUD_LC_COARSE_CELL_H_M * 0.5;
        assert!(metres(1.0) <= atlas_reach && metres(1.0) > 0.9 * atlas_reach, "{} of {atlas_reach} m", metres(1.0));
        let middle = metres(2.0 / MAP as f32);
        assert!(middle < super::super::cloud_temporal::CLOUD_LC_FINE_CELL_H_M, "{middle} m a texel");
    }

    /// A shadow lies where the Sun's ray through its cloud meets the ground. A cloud 400 m up, the Sun 30
    /// degrees high: its shadow is 693 m to the far side, and that spot reads the map at the cloud.
    #[test]
    fn cloud_shade_falls_away_from_the_sun() {
        let radius = 6_371_000.0f64;
        let base = radius + 400.0;
        // The renderer's own frame: the camera near nought, the planet's centre far under it.
        let [up, east, centre] = rows(Vec3::ZERO, [0.0, -radius as f32, 0.0, radius as f32], base).expect("a planet");
        assert_eq!((up, east[1]), ([0.0, 1.0, 0.0, 1.0], 0.0));
        let sun = glam::DVec3::new(30f64.to_radians().cos(), 30f64.to_radians().sin(), 0.0);
        // cloud_shade's steps.
        let q = glam::DVec3::new(-693.0, 0.0, 0.0) - glam::DVec3::new(centre[0] as f64, centre[1] as f64, centre[2] as f64);
        let b = q.dot(sun);
        let t = ((b * b - q.length_squared() + base * base).max(0.0).sqrt() - b).max(0.0);
        let met = q + sun * t;
        assert!(met.x.abs() < 2.0, "the ray meets the clouds' base {} m from over the camera", met.x);
        assert!((met.length() - base).abs() < 1.0e-3);
        // A Sun high enough to have come through no cloud for a place already over them.
        let peak = glam::DVec3::new(0.0, base + 2000.0, 0.0);
        let b = peak.dot(sun);
        assert!(((b * b - peak.length_squared() + base * base).max(0.0).sqrt() - b).max(0.0) == 0.0);
    }

    /// From where the far view draws every cloud alone, nothing reads the map or the atlas and neither is drawn; anywhere nearer
    /// both are. The shader's own numbers say where that is.
    /// Seen red 2027-01-01 with the far end a million times further: "117 km up".
    #[test]
    fn cloud_shade_is_drawn_only_where_it_can_be_read() {
        let far = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/42-cloud-far.wgsl"));
        assert!(far.contains(&format!("const CLOUD_FAR_ALONE_KM: f32 = {:.1};", FAR_ALONE_M / 1000.0)), "the shader's far view begins elsewhere");
        assert_eq!(number("CLOUD_MAP_TOP_M"), super::super::reflect::CLOUD_TOP_M);
        let radius_m = 6_371_000.0;
        let f = super::super::cloud_temporal::CloudLightFrame {
            ground_local_m: glam::DVec3::Y * radius_m,
            sun_local: glam::DVec3::X,
            radius_m,
            shell_ratio: 1.0025,
            slab_rb: 1.0001,
        };
        let top = f.shell_ratio * radius_m;
        // On the ground, in an aeroplane, and 99 km over the highest cloud; then 101 km over it and at the ship.
        for (height, read) in [(radius_m, true), (radius_m + 11_000.0, true), (top + 99_000.0, true), (top + 101_000.0, false), (radius_m + 35_786_000.0, false)] {
            assert_eq!(read_from(height, &f), read, "{:.0} km up", (height - radius_m) / 1000.0);
        }
    }

    #[test]
    fn cloud_shade_needs_a_planet() {
        assert!(rows(Vec3::ZERO, [0.0; 4], 1.0).is_none());
        assert!(rows(Vec3::ZERO, [0.0, -10.0, 0.0, 9.0], 0.0).is_none());
        // Straight up along the axis the map's side is taken from.
        let [up, east, _] = rows(Vec3::Y * 10.0, [0.0, 0.0, 0.0, 9.0], 9.5).unwrap();
        assert!(up[1] == 1.0 && east.iter().all(|v| v.is_finite()) && (Vec3::from_slice(&east[..3]).length() - 1.0).abs() < 1.0e-6);
    }
}
