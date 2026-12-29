//! Tests of the eyes (exposure.rs): what the meter counts, on a graphics card, and what a plan is drawn at.

use super::*;

/// A plan shows its rooms by lamp light at night and does not wash out by day.
#[test]
fn a_plan_shows_its_rooms_by_night_and_by_day() {
    let look = Look::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/exposure.ron"))).expect("exposure.ron reads");
    // White paper under this much light, before the tone curve (0.8 is noon's, 7.24 full white).
    let paper = |sun_lux: f32, lux: f32| rooms_exposure(&look, sun_lux / LUX_PER_UNIT) * lux / LUX_PER_UNIT / std::f32::consts::PI;
    for lux in [100.0, 300.0] {
        assert!((0.1..1.0).contains(&paper(0.0, lux)), "a room at {lux} lux by night: {}", paper(0.0, lux));
    }
    // The sunline in the evening adds nothing to see by, and at noon it is what the plan shows.
    assert!((paper(10.0, 300.0) - paper(0.0, 300.0)).abs() < 1.0e-6);
    for sun in [32_000.0, 128_000.0] {
        assert!((0.3..1.2).contains(&paper(sun, sun)), "{sun} lux on the floor: {}", paper(sun, sun));
    }
}

/// WHAT COUNTS (exposure_meter.wgsl): a lit surface by its light; empty sky for next to nothing; a colour
/// chosen for the screen (3 in the motion target's w) for nothing at all, whatever it shows; sunlight that
/// was held back (5) for what it was before. A share from 0 to 1 on top of any mark changes nothing.
#[cfg(feature = "native")]
#[test]
fn the_meter_leaves_out_what_was_chosen_for_the_screen() {
    use crate::renderer::test_gpu;
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("exposure meter test")) else {
        println!("no GPU adapter; skipping the exposure meter test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = Look::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/exposure.ron"))).expect("exposure.ron reads");
    let pass = MeterPass::new(device);
    let (w, h) = (256u32, 128u32);
    // A picture whose left half holds one colour and its right half the other.
    let picture = |format: wgpu::TextureFormat, left: [f32; 4], right: [f32; 4]| -> wgpu::TextureView {
        use wgpu::util::DeviceExt;
        let row = (0..w).flat_map(|x| if x < w / 2 { left } else { right }).flat_map(|c| crate::renderer::atmo_luts::f32_to_f16_bits(c).to_le_bytes());
        let row: Vec<u8> = row.collect();
        let texture = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("exposure test picture"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            Default::default(),
            &row.repeat(h as usize),
        );
        texture.create_view(&Default::default())
    };
    // The Sun's glare in the lens: none, or this much light all over the picture (a Sun a radian to the
    // side, seen through so long a lens that the whole picture is one direction), and the share of the
    // disc in sight.
    let veil = |light: f32, share: f32| {
        use wgpu::util::DeviceExt;
        let on = if light > 0.0 { 1.0 } else { 0.0 };
        let params = crate::renderer::sun_glare::GlareParams { sun: [1f32.sin(), 0.0, -1f32.cos(), 0.0047], view: [1.0e3, 2.0, 0.0, on], amp: [light, light, light, 3.0] };
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("test glare"), contents: bytemuck::bytes_of(&params), usage: wgpu::BufferUsages::UNIFORM });
        (buffer, picture(super::super::scene_target::SCENE_FORMAT, [share; 4], [share; 4]))
    };
    let sky = crate::renderer::particle_pool::tests::a_sky_of(device, queue, [0.5, 0.25, 0.125, 1.0]);
    let rooms = picture(super::super::scene_target::SCENE_FORMAT, [9.0; 4], [2.0, 3.0, 4.0, 1.0]);
    // Each half is (light, alpha, the motion target's w).
    let read_through = |left: (f32, f32, f32), right: (f32, f32, f32), glare: (wgpu::Buffer, wgpu::TextureView)| -> Option<f32> {
        let scene = picture(super::super::scene_target::SCENE_FORMAT, [left.0, left.0, left.0, left.1], [right.0, right.0, right.0, right.1]);
        let motion = picture(super::super::taa::MOTION_FORMAT, [0.0, 0.0, 0.0, left.2], [0.0, 0.0, 0.0, right.2]);
        let mut eye = Eye::new(device);
        let mut encoder = device.create_command_encoder(&Default::default());
        // A new eye's exposure is 1: this much sunlight is drawn at an eighth.
        let sun = 8.0 * look.sunlit_at(1.0) * std::f32::consts::PI;
        assert!(pass.encode(device, queue, &mut encoder, &scene, &motion, (w, h), &eye, &look, sun, (&glare.0, &glare.1), (&sky, &rooms, Some([200, 3])), None));
        eye.ask(&encoder);
        queue.submit(std::iter::once(encoder.finish()));
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        eye.begin_frame(&look, 0.016, 0.0, None, true);
        assert_eq!(eye.snap, SNAP_READS - 1, "the reading came");
        // And the light round the eye came with it: the sky's sums from the middle of their rows, the room's from its texel.
        for (got, want) in eye.colours.into_iter().zip([[0.5, 0.25, 0.125], [0.5, 0.25, 0.125], [2.0, 3.0, 4.0]]) {
            assert!((got - Vec3::from_array(want)).abs().max_element() < 1e-3, "{got} is not {want:?}");
        }
        eye.nits()
    };
    let read = |left: (f32, f32, f32), right: (f32, f32, f32)| read_through(left, right, veil(0.0, 1.0));
    let nits = |light: f32| light * LUX_PER_UNIT;
    let near = |got: Option<f32>, want: f32, what: &str| {
        let got = got.unwrap_or_else(|| panic!("{what}: no light was read"));
        assert!((got / want).log2().abs() < 0.45, "{what}: {got} nits, not {want}");
    };
    near(read((0.1, 1.0, 1.0), (0.1, 1.0, 1.0)), nits(0.1), "an even wall");
    near(read((0.1, 1.0, 2.0), (0.1, 1.0, 1.4)), nits(0.1), "an even wall with a share on its mark");
    near(read((0.1, 1.0, 1.0), (3.0, 1.0, 3.0)), nits(0.1), "a wall beside a bright mark");
    near(read((0.1, 1.0, 5.0), (0.1, 1.0, 6.0)), nits(0.8), "sunlight drawn at an eighth");
    near(read((0.1, 1.0, 1.0), (0.0, 0.0, 0.0)), nits(0.1), "a wall beside empty sky");
    assert_eq!(read((3.0, 1.0, 3.0), (0.2, 1.0, 4.0)), None, "nothing but marks");
    // Light spread inside the lens counts like any other, by the share of the Sun in sight. Until 2026-12-23
    // it did not, and an eye used to the night drew a veil it had not counted as solid white.
    let dark = (0.0, 1.0, 1.0);
    near(read_through(dark, dark, veil(0.1, 1.0)), nits(0.1), "a black wall behind the Sun's glare");
    near(read_through(dark, dark, veil(0.1, 0.25)), nits(0.025), "the same with a quarter of the Sun in sight");
    near(read_through((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), veil(0.1, 1.0)), nits(0.1), "empty sky behind the Sun's glare");
    near(read_through((3.0, 1.0, 1.0), (0.0, 0.0, 0.0), veil(0.1, 1.0)), nits(3.1), "a sunlit wall beside empty sky");
}

/// THE LIGHT WHERE THE EYE IS: in the open the lamps', the Sun's and the sky's, in a room the lamps' and what its
/// walls send back, in a yard all of it, and with no sky no sky. Seen red 2026-12-23 with a yard's sky left out: noon
/// in the mall was lilac, to an eye used to its orange lamps alone.
#[test]
fn the_light_round_the_eye_is_the_rooms_or_the_skys() {
    let read = [Vec3::splat(0.5), Vec3::splat(0.25), Vec3::new(2048.0, 4096.0, 0.0)];
    let open = Falls { here: Vec3::X, room: false, sky: Some(Vec3::ZERO), plain: 0.0 };
    let near = |a: Vec3, b: Vec3| assert!((a - b).abs().max_element() < 1e-5, "{a}, not {b}");
    near(open.whole(read), Vec3::new(1.0 + 2.5 / 16.0, 2.5 / 16.0, 2.5 / 16.0));
    near(Falls { sky: Some(Vec3::Y * 256.0), ..open }.whole(read), Vec3::new(1.0 + 2.5 / 16.0, 1.0 + 2.5 / 16.0, 2.5 / 16.0));
    near(Falls { room: true, sky: None, ..open }.whole(read), Vec3::new(2.0, 2.0, 0.0));
    near(Falls { room: true, ..open }.whole(read), Vec3::new(2.0 + 2.5 / 16.0, 2.0 + 2.5 / 16.0, 2.5 / 16.0));
    near(Falls { sky: None, ..open }.whole(read), Vec3::X);
    // In the evening the sky's light counts for as much, and as white.
    let evening = Falls { plain: 1.0, here: Vec3::ZERO, ..open }.whole(read);
    let blue = Falls { here: Vec3::ZERO, ..open }.whole(read);
    assert!((evening.x - evening.z).abs() < 1e-6 && (evening.x - crate::renderer::light::luminance(blue.to_array())).abs() < 1e-6, "{evening} for {blue}");
}

/// THE EVENING STAYS GOLDEN: with the Sun two degrees up an eye takes the sky's light for white and not the Sun's orange, and by day
/// all is as it was. The Sun's colour there: cloud_sun_tests.rs; the sky's light, about 1,800 lux.
#[test]
fn a_setting_sun_is_not_taken_for_white() {
    let sun = Vec3::new(0.30, 0.10, 0.01) * (0.5 * 128_000.0 / LUX_PER_UNIT / std::f32::consts::PI);
    let sky = Vec3::new(0.9, 1.0, 1.25) * (1_800.0 / LUX_PER_UNIT / std::f32::consts::PI);
    let up = Vec3::new(0.6, 0.0, 0.8);
    let at = |degrees: f32| up * degrees.to_radians().sin() + Vec3::Y * degrees.to_radians().cos();
    let redder = |share: f32| { let c = sun * share + sky; c.x / c.z };
    assert!(redder(1.0) > 5.0, "counted whole the light is orange: {}", redder(1.0));
    let low = redder(on_level_ground(up, at(2.0) * 7.0));
    assert!((0.7..2.0).contains(&low), "an eye's white holds {low} times as much red as blue");
    assert_eq!([at(-3.0), at(30.1), at(90.0)].map(|s| on_level_ground(up, s)), [0.0, 1.0, 1.0], "set, and by day");
}

/// A STREET AT NIGHT IS SEEN BY ITS LAMPS, wherever between them you stand and however you hold your head; with no lamp
/// about, by the night's own amber. Seen red 2026-12-25 with the light counted at the eye alone: 18 m before the first lamp it
/// held 0.033 of blue, the night's.
#[test]
fn a_street_at_night_is_seen_by_its_lamps() {
    use crate::renderer::light::RoomLight;
    // The ship's night (data/ship/sunline.ron) and its lamps (data/ship/street_lamps.ron).
    let night = (Vec3::new(1.0, 0.312, 0.033) * (0.25 / LUX_PER_UNIT / std::f32::consts::PI)).to_array();
    let lamps: Vec<_> = (0..5).map(|i| RoomLight::lamp(Vec3::new(5.0, 4.0, -20.0 * i as f32), [1.0, 0.85, 0.6], 4800.0, 16.0)).collect();
    let seen = |lamps: &[RoomLight], street: Option<&StreetLight>, z: f32, right: Vec3| {
        let c = light_before(Vec3::new(0.0, 1.7, z), right, Vec3::Y, lamps, street, night, UNDER_M);
        c.z / c.x
    };
    let blue = |lamps: &[RoomLight], z: f32, right: Vec3| seen(lamps, None, z, right);
    for z in [18.0, 0.0, -10.0, -30.0, -50.0] {
        let b = blue(&lamps, z, Vec3::X);
        assert!((0.5..0.6).contains(&b), "at {z} m the light holds {b} of blue, the lamps 0.6 and the night 0.033");
        assert!((blue(&[], z, Vec3::X) - 0.033).abs() < 1e-3, "with no lamp at {z} m");
    }
    // Turned round with every lamp behind and out of reach.
    let away = blue(&lamps, 18.0, -Vec3::X);
    assert!((away - 0.033).abs() < 1e-3, "looking away from the last lamp: {away}");
    // The lamps along a ring's own streets stand in no list, and light the eye the same. Seen in the game on 2026-12-25 with
    // the list alone: on the town square the colours were right, and round its corner, on Main Street, they were not.
    let k = crate::renderer::light::RoomLight::lamp(Vec3::ZERO, [1.0, 0.85, 0.6], 4800.0, 16.0).intensity;
    let street = StreetLight {
        lamps: [[k, 0.85 * k, 0.6 * k, 16.0], [0.0, -1.0, 0.0, 4.0], [0.0, 5.0, 400.0, 20.0], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]],
        axis: Vec3::Y * 2286.0,
        along: Vec3::X,
        floor_radius_m: 2286.0,
        ends_m: [-1000.0, 1000.0],
    };
    for (z, right) in [(18.0, Vec3::X), (0.0, Vec3::X), (-10.0, Vec3::X), (-10.0, -Vec3::X), (5.0, Vec3::Z)] {
        let b = seen(&[], Some(&street), z, right);
        assert!((0.5..0.61).contains(&b), "at {z} m of a street the light holds {b} of blue, its lamps 0.6 and the night 0.033");
    }
    // From a balcony over the lamps, the street before the house.
    let above = |under: f32| light_before(Vec3::new(0.0, 6.0, 5.0), Vec3::X, Vec3::Y, &[], Some(&street), night, under);
    let (b, floating) = (above(5.5), above(UNDER_M));
    assert!((0.5..0.61).contains(&(b.z / b.x)), "from a balcony: {b}");
    assert!(floating.z / floating.x < 0.05, "the same places left hanging over the lamps find none: {floating}");
}
