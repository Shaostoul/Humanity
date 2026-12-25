//! The light in the shade: what the megashader does with the sky's light, and what stands in for it
//! where there is no sky.
//!
//! `sky_ambient` in `assets/shaders/pbr/90-fragment-main.wgsl` lights a surface with the whole sky as it
//! is drawn this frame. How much light that is, is `atmo_luts::SkyLight`'s (the CPU twin, tested against
//! measured figures). Two things are held here:
//!
//! 1. THE FLOOR. With no sky (ship interiors, deep space) a surface in the dark keeps a faint light, a
//!    level on the screen, so an unlit hull never quite vanishes.
//! 2. LOCKSTEP. The shader pins the world size of a shadow texel as a literal; the test here fails if
//!    either side drifts.
//!
//! Pure math: no wgpu, no GPU state. `renderer` compiles under the relay feature too, so this module must
//! stay that way.

/// The megashader's `AMBIENT_FLOOR`.
pub const AMBIENT_FLOOR: [f32; 3] = [0.005, 0.005, 0.006];

/// The whole ambient expression at the bottom of `frag_tail` (the shared tail every class entry calls,
/// 80-fragment-shared.wgsl) at an exposure of 1: `albedo * max(sky, AMBIENT_FLOOR) * ao`.
pub fn ambient_term(albedo: [f32; 3], sky: [f32; 3], ao: f32) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for c in 0..3 {
        out[c] = albedo[c] * sky[c].max(AMBIENT_FLOOR[c]) * ao;
    }
    out
}

/// World size of one sun-shadow-map texel, in metres. The megashader pins this
/// as the literal `SHADOW_TEXEL_M`; the lockstep test below compares them.
pub fn shadow_texel_m() -> f32 {
    2.0 * super::SUN_SHADOW_EXTENT_M / super::SUN_SHADOW_MAP_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE FLOOR (ship interiors, deep space): with no sky the light on a surface is exactly the floor's,
    /// and a sky brighter than the floor replaces it rather than adding to it, which would lift every
    /// surface in the world. Occlusion scales this light and no other.
    #[test]
    fn the_floor_stands_in_for_a_sky_and_never_adds_to_one() {
        for albedo in [[1.0f32, 1.0, 1.0], [0.0, 0.0, 0.0], [0.831_23, 0.017_9, 0.999_9]] {
            let dark = ambient_term(albedo, [0.0; 3], 1.0);
            let sky = [0.05, 0.08, 0.11];
            let lit = ambient_term(albedo, sky, 1.0);
            let corner = ambient_term(albedo, sky, 0.4);
            for c in 0..3 {
                assert_eq!(dark[c].to_bits(), (albedo[c] * AMBIENT_FLOOR[c]).to_bits());
                assert_eq!(lit[c].to_bits(), (albedo[c] * sky[c]).to_bits());
                assert!((corner[c] - lit[c] * 0.4).abs() < 1e-7);
            }
        }
        let src = crate::renderer::shader_loader::assembled_pbr_source();
        let want = format!("const AMBIENT_FLOOR: vec3<f32> = vec3<f32>({}, {}, {});", AMBIENT_FLOOR[0], AMBIENT_FLOOR[1], AMBIENT_FLOOR[2]);
        assert!(src.contains(&want), "the shader's floor is not {want}");
    }

    /// LOCKSTEP: the megashader pins the world size of a shadow texel as a
    /// literal because ShadowUniforms has no free slot and adding one is a
    /// bind-group-layout change (the v0.1029-v0.1038 incident). Fail loudly if
    /// the map size or the ortho extent moves without the shader following.
    #[test]
    fn shadow_texel_constant_matches_the_shader() {
        let src = crate::renderer::shader_loader::assembled_pbr_source();
        let needle = "const SHADOW_TEXEL_M: f32 = ";
        let i = src.find(needle).expect("SHADOW_TEXEL_M missing from the megashader");
        let rest = &src[i + needle.len()..];
        let lit: String = rest.chars().take_while(|c| *c != ';').collect();
        let in_shader: f32 = lit.trim().parse().expect("SHADOW_TEXEL_M is not a float literal");
        assert_eq!(
            in_shader.to_bits(),
            shadow_texel_m().to_bits(),
            "shader says {in_shader}, renderer says {}",
            shadow_texel_m()
        );
    }

    /// The shadow strength is no longer a hardcoded constant in the render
    /// loop: if someone re-hardcodes it, the Settings slider silently stops
    /// working, which is exactly the failure the settings-persistence lint
    /// exists to catch on the other end of the wire.
    ///
    /// The write itself lives in the sun-shadow section of the celestial
    /// pass, which was part of `mod.rs` until v0.1319 and is now
    /// `celestial.rs`. BOTH files are scanned, because that boundary is the
    /// one this text has actually moved across; a move to a THIRD file still
    /// fails this test loudly, which is the behaviour we want - a scan that
    /// quietly finds nothing is a check that cannot fail.
    #[test]
    fn shadow_strength_comes_from_the_renderer_field() {
        let src = concat!(include_str!("mod.rs"), include_str!("celestial.rs"));
        assert!(
            src.contains("su[17] = self.shadow_strength"),
            "su[17] must read the renderer field, not a literal"
        );
        assert!(
            !src.contains("su[17] = 0.6"),
            "the v0.899 hardcoded 0.6 shadow strength is back"
        );
    }
}
