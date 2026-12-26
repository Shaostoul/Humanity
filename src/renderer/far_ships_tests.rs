//! The ships out there: the light in one number is the light of the ship's shape, the spots neither twinkle nor step, and
//! the graphics card does what its twins here do.

use super::*;
use crate::renderer::test_gpu::{self, Ask};
use glam::{Mat3, Mat4};

/// A frame with the eye at the origin looking along +y (ahead along the path), the planet far below and the star at `sun`.
fn frame(sun: Vec3, ships: usize) -> FarFrame {
    // Right is x, up is z, and the way back is -y.
    let look = Mat4::from_mat3(Mat3::from_cols(Vec3::X, Vec3::Z, -Vec3::Y).transpose());
    let sun = sun.normalize();
    FarFrame {
        to_clip: (humanity_terrain::celestial_projection::celestial_projection(60.0, 1.0) * look).to_cols_array_2d(),
        sun: [sun.x, sun.y, sun.z, 2.5],
        planet: [-4.2241e7, 0.0, 0.0, 6.371e6],
        eye: [256.0, 256.0, 2.0 * 30.0f32.to_radians().tan() / 256.0, 1.0],
        rules: [ships as f32, 1e9, 2e9, 0.14],
        more: [0.5, 60.0, 3.0, 6.0],
        lamps: [3e-5, 2e-5, 1e-5, 0.12],
        inside: [0.17, 0.19, 0.12, 4.2241e7],
        slices: std::array::from_fn(|i| [i as f32 * 10.0, 0.0, 0.0, i as f32 * 5e-5]),
    }
}

/// Day from 6 to 18 at half a unit, the lamps the rest of the time; three hulls.
fn some_tables() -> Vec<[f32; 4]> {
    let hours = std::array::from_fn(|i| if (16..48).contains(&i) { [0.6, 0.5, 0.4, 0.0] } else { [0.0, 0.0, 0.0, 1.0] });
    tables(&hours, &[[0.9, 0.7, 0.2], [0.5, 0.3, 0.9]], &[[0.4, 0.4, 0.45], [0.7, 0.69, 0.66], [0.2, 0.24, 0.28]])
}

/// Well-mixed numbers, the same every run.
fn mixed(seed: u32) -> impl FnMut() -> u32 {
    let mut s = seed;
    move || {
        s = s.wrapping_add(0x9E37_79B9);
        let z = (s ^ (s >> 16)).wrapping_mul(0x21F0_AAAD);
        let z = (z ^ (z >> 15)).wrapping_mul(0x735A_2D97);
        z ^ (z >> 15)
    }
}

/// A half float as the graphics card writes it.
fn half_float(bits: u16) -> f32 {
    let (sign, up, part) = (if bits >> 15 == 1 { -1.0 } else { 1.0 }, i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    sign * if up == 0 { part * 2f32.powi(-14) } else { (1.0 + part) * 2f32.powi(up - 15) }
}

fn some_looks(n: usize) -> Vec<Look> {
    let mut r = mixed(7);
    (0..n)
        .map(|i| {
            let (radius, ring) = (1200 + r() % 9000, 1000 + r() % 11000);
            // Every eighth place is nobody's.
            let state = u32::from(i % 8 != 0);
            [radius | ring << 16, 2 | (r() % 64) << 8 | (r() % 3 | (r() % 64) << 2) << 16 | (r() % 256) << 24, r() % 3 | (r() % 2 | (r() % 16) << 4) << 8 | state << 16 | 200 << 24, r()]
        })
        .collect()
}

/// A CLOSED-FORM LIGHT IS THE SHAPE'S LIGHT. A drum cut into flat strips, each strip that both the star and the eye see
/// giving its share, adds up to what `light_of` says, from every side and for every way it points.
#[test]
fn a_ships_light_in_one_number_is_its_shapes_light_added_up() {
    let t = some_tables();
    for (sun, eye) in [(Vec3::X, Vec3::X), (Vec3::new(1.0, 0.4, -0.3), Vec3::new(-0.5, 0.7, 0.2)), (Vec3::new(0.0, -1.0, 0.2), Vec3::new(0.9, -0.1, 0.6)), (Vec3::Y, Vec3::new(0.1, 0.99, 0.0))] {
        let f = frame(sun, 1);
        let (sun, eye) = (sun.normalize(), eye.normalize());
        for facing in [1u32, 2, 1 | 17 << 2, 63 << 2] {
            // A drum with closed ends, by day aboard: all of its light is the star's on its hull.
            let ship = Ship { radius: 500.0, ring: 600.0, rings: 2.0, parts: 0, facing, clock: 0, hull: 1, sail: 0, state: 1, lived: 1.0 };
            let axis = axis_of(&f, &ship);
            assert!((axis.length() - 1.0).abs() < 1e-5);
            let u = axis.any_orthonormal_vector();
            let v = axis.cross(u);
            let strips = 20_000;
            let mut sum = 0.0f64;
            for i in 0..strips {
                let a = (i as f32 + 0.5) / strips as f32 * std::f32::consts::TAU;
                let n = u * a.cos() + v * a.sin();
                sum += f64::from(n.dot(sun).max(0.0) * n.dot(eye).max(0.0)) * f64::from(std::f32::consts::TAU * 500.0 / strips as f32 * 1200.0);
            }
            for n in [axis, -axis] {
                sum += f64::from(n.dot(sun).max(0.0) * n.dot(eye).max(0.0) * std::f32::consts::PI * 500.0 * 500.0);
            }
            let want = sum * f64::from(0.7 * 2.5 / std::f32::consts::PI);
            let got = f64::from(light_of(&f, &t, &ship, eye, 1.0).x);
            assert!((got - want).abs() <= 1e-3 * want.max(1e3), "star {sun}, eye {eye}, facing {facing}: {got} against {want}");
        }
    }
}

/// The parts that shine: an open end by day aboard and not by night, the lamps by night and not by day, a sail from both
/// sides, and in the planet's shadow only the ship's own light.
#[test]
fn a_ship_shines_by_its_star_its_own_day_and_its_lamps() {
    let t = some_tables();
    let f = frame(Vec3::X, 1);
    let ship = |parts, clock| Ship { radius: 500.0, ring: 600.0, rings: 2.0, parts, facing: 1, clock, hull: 0, sail: 0, state: 1, lived: 1.0 };
    let bow = axis_of(&f, &ship(BAND, 0));
    // Our own hour is noon; a clock 128 ahead has midnight.
    let (noon, midnight) = (light_of(&f, &t, &ship(BAND, 0), bow, 0.0), light_of(&f, &t, &ship(BAND, 128), bow, 0.0));
    assert!(noon.x > 50.0 * midnight.x && midnight.x > 0.0, "{noon} by day, {midnight} by night");
    assert!(light_of(&f, &t, &ship(0, 0), bow, 0.0).x == 0.0, "a drum's steel ends let nothing out by day");
    assert!(light_of(&f, &t, &ship(BAND | DISC, 0), -bow, 0.0).x == 0.0, "the disc closes the stern");
    let sail = Ship { facing: 0, ..ship(BAND | DISC | SAIL, 128) };
    let axis = axis_of(&f, &sail);
    let with = |s: &Ship, eye| light_of(&f, &t, s, eye, 1.0).x;
    let none = Ship { parts: BAND | DISC, ..sail };
    assert!((with(&sail, axis) - with(&none, axis) - (with(&sail, -axis) - with(&none, -axis))).abs() < 0.01 * with(&sail, axis), "a sail is as bright from behind");

    // The planet's shadow: whole behind it, none beside it, and part at its edge.
    let behind = |off: f32| sunlit(&f, Vec3::new(-8.0e7, off, 0.0));
    assert_eq!((behind(0.0), behind(7.0e6)), (0.0, 1.0));
    assert!(behind(6.371e6) > 0.4 && behind(6.371e6) < 0.6, "{}", behind(6.371e6));
    assert_eq!(sunlit(&f, Vec3::new(1.0e7, 0.0, 0.0)), 1.0, "a ship before the planet is in the light");
}

/// The shader's numbers are this file's.
#[test]
fn the_shader_and_this_file_say_the_same_numbers() {
    for line in [format!("const SLICES: u32 = {SLICES}u;"), format!("const HOURS: u32 = {HOURS}u;"), format!("const SAILS_AT: u32 = {HOURS}u;"), format!("const HULLS_AT: u32 = {}u;", HOURS + SAILS), format!("const DISC: u32 = {DISC}u;"), format!("const HAS_SAIL: u32 = {SAIL}u;"), format!("const BAND: u32 = {BAND}u;")] {
        assert!(FAR_SHIPS_WGSL.contains(&line), "the shader has no \"{line}\"");
    }
    assert_eq!(slice_len(160_000), 1250);
    assert_eq!((slice_len(10), slice_len(129), slice_len(0)), (1, 2, 1));
}

/// Where ship `i` is from the eye: `place_of` in the shader.
fn place_of(f: &FarFrame, places: &[Place], i: usize) -> Vec3 {
    let p = places[i];
    let (at, v, s) = (Vec3::new(p[0], p[1], p[2]), Vec3::new(p[3], p[4], p[5]), f.slices[i / slice_len(places.len())]);
    let (a, off, t) = (f.inside[3], xyz(s), s[3]);
    let r = (at + off - xyz(f.planet)) / a;
    let bend = (Vec3::new(r.x, r.y, 0.0) - r / r.length().powi(3)) * a + Vec3::new(2.0 * v.y, -2.0 * v.x, 0.0);
    at + off + v * t + bend * (0.5 * t * t)
}

/// THE CARD'S LIST IS THE TWINS'. Two thousand ships all round the eye: the card lists exactly those in the picture that are
/// somebody's, each where the twin says and as bright, and all the light in the drawn picture is all the light listed.
#[test]
fn the_card_lights_a_ship_as_its_twin_does() {
    const PX: u32 = 256;
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut r = mixed(3);
    let mut within = move |m: f32| (r() as f32 / u32::MAX as f32 * 2.0 - 1.0) * m;
    let n = 2000;
    let places: Vec<Place> = (0..n).map(|_| [within(6e6), within(9e6), within(6e6), within(8e6), within(1.2e7), within(5e6)]).collect();
    let (looks, tables) = (some_looks(n), some_tables());
    let mut f = frame(Vec3::new(0.3, -0.8, 0.5), n);
    f.eye[3] = 1e4;
    let mut ships = FarShips::default();
    ships.set(device, queue, crate::renderer::scene_target::SCENE_FORMAT, &looks, &tables);
    ships.place(queue, 0, &places);

    let picture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("far ships test"),
            size: wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    };
    let color = picture(crate::renderer::scene_target::SCENE_FORMAT, wgpu::TextureUsages::COPY_SRC);
    let depth = picture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty());
    let (color_view, depth_view) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
    let mut encoder = device.create_command_encoder(&Default::default());
    ships.choose(queue, &mut encoder, &f, None);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("far ships test"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        ships.draw(&mut pass, false);
    }
    let b = ships.ships.as_ref().unwrap();
    let back = |size| device.create_buffer(&wgpu::BufferDescriptor { label: Some("read back"), size, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let reads = [back(16), back(n as u64 * POINT_BYTES), back(u64::from(PX * PX * 8))];
    encoder.copy_buffer_to_buffer(&b.point_draw, 0, &reads[0], 0, 16);
    encoder.copy_buffer_to_buffer(&b.points, 0, &reads[1], 0, n as u64 * POINT_BYTES);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &color, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &reads[2], layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(PX * 8), rows_per_image: Some(PX) } },
        wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    for r in &reads {
        r.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    }
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let [draw, points, pixels] = reads.map(|r| r.slice(..).get_mapped_range().expect("the readback is mapped").to_vec());
    let listed = u32::from_le_bytes([draw[4], draw[5], draw[6], draw[7]]) as usize;
    let word = |b: &[u8], i: usize| u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
    let half = |w: u32, hi: bool| half_float(if hi { (w >> 16) as u16 } else { w as u16 });
    let mut got: Vec<([f32; 2], Vec3)> = (0..listed)
        .map(|i| {
            let w: [u32; 5] = std::array::from_fn(|k| word(&points, 5 * i + k));
            ([f32::from_bits(w[0]), f32::from_bits(w[1])], Vec3::new(half(w[3], false), half(w[3], true), half(w[4], false)))
        })
        .collect();

    let clip = Mat4::from_cols_array_2d(&f.to_clip);
    let mut want: Vec<([f32; 2], Vec3)> = Vec::new();
    for i in 0..n {
        let (at, ship) = (place_of(&f, &places, i), Ship::of(looks[i]));
        let c = clip * at.extend(1.0);
        let ndc = [c.x / c.w, c.y / c.w];
        if c.w <= 0.0 || ndc.iter().any(|v| v.abs() > 1.0 + 4.0 / PX as f32) || ship.state == 0 {
            continue;
        }
        let far = at.length();
        let sky = f.eye[2] * f.eye[2] * (c.w / far).powi(3) * far * far;
        let light = light_of(&f, &tables, &ship, -at / far, sunlit(&f, at)) * (f.eye[3] / sky);
        if light.max_element() >= 1e-5 {
            want.push((ndc, light));
        }
    }
    assert!(want.len() > 100, "{} in the picture", want.len());
    assert_eq!(got.len(), want.len());
    let order = |a: &([f32; 2], Vec3), b: &([f32; 2], Vec3)| a.0[0].total_cmp(&b.0[0]);
    got.sort_by(order);
    want.sort_by(order);
    for (g, w) in got.iter().zip(&want) {
        assert!((g.0[0] - w.0[0]).abs() < 1e-4 && (g.0[1] - w.0[1]).abs() < 1e-4, "{:?} against {:?}", g.0, w.0);
        assert!((g.1 - w.1).length() <= 4e-3 * w.1.length() + 1e-4, "at {:?}: {} against {}", g.0, g.1, w.1);
    }
    // Every spot whole inside the picture leaves all its light there.
    let inside: Vec3 = want.iter().filter(|w| w.0.iter().all(|v| v.abs() < 1.0 - 5.0 / PX as f32)).map(|w| w.1).sum();
    let all: Vec3 = want.iter().map(|w| w.1).sum();
    let drawn: Vec3 = pixels.chunks_exact(8).map(|p| Vec3::new(half(u32::from(p[0]) | u32::from(p[1]) << 8, false), half(u32::from(p[2]) | u32::from(p[3]) << 8, false), half(u32::from(p[4]) | u32::from(p[5]) << 8, false))).sum();
    assert!(drawn.x > inside.x * 0.99 && drawn.x < all.x * 1.01, "{} drawn; {} listed, {} of it well inside", drawn.x, all.x, inside.x);
}
