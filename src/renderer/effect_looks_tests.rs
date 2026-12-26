//! The looks: the shipped file, one with a mistake, and what the card draws for them.

use super::*;

/// THE SHIPPED LOOKS READ, each has its name and its line of words, and one with a wild number, a
/// misspelt name or no outline is refused.
/// Seen red 2026-12-23 with the numbers not looked at: a look with a mistake was read.
#[test]
fn the_shipped_looks_read_and_a_mistake_is_refused() {
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/looks.ron"));
    let shipped = Looks::parse(text).expect("data/looks.ron");
    for id in ["cartoon", "sketch", "pixels", "night", "heat"] {
        assert!(shipped.looks.contains_key(id), "the plan's own {id}");
    }
    assert!(shipped.moments.values().all(|m| *m != Look::default()));
    for id in shipped.looks.keys() {
        for key in [format!("looks.name.{id}"), format!("looks.says.{id}")] {
            assert!(humanity_core::words::known(&key).is_some(), "{key} is not in data/i18n/en.json");
        }
        assert!(shipped.looks[id] != Look::default(), "{id} changes nothing");
    }
    assert!(Looks::parse(&text.replace("strength: 0.9", "strength: -1.0")).is_err());
    assert!(Looks::parse(&text.replace("(heat: 1.0", "(heat: inf")).unwrap_err().contains("heat"));
    assert!(Looks::parse(&text.replace("(heat: 1.0", "(heet: 1.0")).is_err());
}

/// WHAT IS WARM STANDS UP: a person's middle line begins and ends inside them, a crate's too.
/// Seen red 2026-12-23 with the ends not held inside it: a foot at 2.6 m under a top at 2.25 m.
#[test]
fn a_warm_thing_is_warm_inside_itself() {
    for (tall, reach) in [(1.8, 0.45), (0.5, 0.6)] {
        let w = standing(Vec3::new(1.0, 2.0, 3.0), Vec3::Y, tall, reach, 0.7);
        assert!(w.foot[1] >= 2.0 && w.top[1] <= 2.0 + tall + 1e-6 && w.foot[1] <= w.top[1] + 1e-6, "{w:?}");
    }
}

/// THE CHOSEN LOOK AND A MOMENT'S MIX: nothing chosen is nothing drawn, a moment comes and goes over
/// what was chosen, a name nobody wrote is no look, and Reduce motion keeps the picture from streaking.
/// Seen red 2026-12-23 with the streaks kept with Reduce motion: "left: (2.0, 1.0), right: (2.0, 0.0)".
#[test]
fn a_moment_comes_over_the_chosen_look_and_goes_again() {
    let looks = Looks::parse("(outline: (width_px: 2.0, strength: 1.0), looks: { \"grey\": (saturation: 0.0) }, moments: { \"leap\": (streaks: 1.0, bright: 2.0) })").unwrap();
    let (gray, bright) = (6, 11);
    assert_eq!((looks.now("", None, false), looks.now("gone", Some(("gone", 1.0)), false), looks.now("", Some(("leap", 0.0)), false)), (None, None, None));
    let chosen = looks.now("grey", None, false).unwrap();
    assert_eq!((chosen[gray], chosen[bright], chosen[STREAKS]), (0.0, 1.0, 0.0));
    let half = looks.now("grey", Some(("leap", 0.5)), false).unwrap();
    assert_eq!((half[gray], half[bright], half[STREAKS]), (0.5, 1.5, 0.5));
    let still = looks.now("", Some(("leap", 1.0)), true).unwrap();
    assert_eq!((still[bright], still[STREAKS]), (2.0, 0.0));
    assert_eq!(Look { heat: 0.7, ..Default::default() }.numbers()[HEAT], 0.7);
    assert_eq!(Look { streaks: 0.7, ..Default::default() }.numbers()[STREAKS], 0.7);
    assert_eq!(Look { veil: 0.7, ..Default::default() }.numbers()[27], 0.7);
}

/// On a real card (never on GitHub's, which has none).
#[cfg(feature = "native")]
mod on_the_card {
    use super::*;
    use crate::renderer::test_gpu::{open, Ask, Gpu};

    const SIDE: u32 = 64;
    type Dot = [u8; 4];

    fn texture(gpu: &Gpu, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
        let size = wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 };
        gpu.device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] })
    }

    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    /// A scene `far_m` metres away everywhere, seen from the middle along -z: its depth.
    fn wall(gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, far_m: f32) -> wgpu::TextureView {
        let depth = texture(gpu, wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
        let clip = Camera::new().projection_matrix() * Vec3::new(0.0, 0.0, -far_m).extend(1.0);
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(clip.z / clip.w), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        }));
        depth
    }

    /// Send the work and read the picture back.
    fn read(gpu: &Gpu, mut encoder: wgpu::CommandEncoder, screen: &wgpu::Texture) -> Vec<Dot> {
        let back = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(SIDE * SIDE * 4), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        encoder.copy_texture_to_buffer(screen.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * 4), rows_per_image: None } }, screen.size());
        gpu.queue.submit([encoder.finish()]);
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let bytes = back.slice(..).get_mapped_range().expect("mapped").to_vec();
        bytes.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
    }

    /// The picture whose dots `f` gives, in `look`, everything in it 5 metres away.
    fn looked(gpu: &Gpu, look: &Look, warm: &[Warm], f: impl Fn(u32, u32) -> Dot) -> Vec<Dot> {
        let mut pass = LookPass::new(&gpu.device, FORMAT);
        let from = texture(gpu, FORMAT, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        let dots: Vec<u8> = (0..SIDE * SIDE).flat_map(|i| f(i % SIDE, i / SIDE)).collect();
        gpu.queue.write_texture(from.as_image_copy(), &dots, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE * 4), rows_per_image: None }, from.size());
        pass.picture = Some(Picture { size: (SIDE, SIDE), view: from.create_view(&Default::default()) });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let depth = wall(gpu, &mut encoder, 5.0);
        let projection = Camera::new().projection_matrix();
        let screen = texture(gpu, FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        pass.draw(&gpu.device, &gpu.queue, &mut encoder, (projection, projection), look.numbers(), 0.0, warm, &depth, &screen.create_view(&Default::default()), None);
        read(gpu, encoder, &screen)
    }

    /// WHAT EACH NUMBER DOES TO A PICTURE: as it is it stays, dot for dot; without saturation it is grey; big
    /// pixels are squares of one colour; a line is drawn where two colours meet and nowhere else; and the
    /// heat view is hot where the warm thing is and cold beside it.
    #[test]
    #[ignore]
    fn each_number_does_what_it_says() {
        let Some(gpu) = open(Ask::new("looks")) else { return };
        let halves = |x: u32, _: u32| if x < SIDE / 2 { [200, 60, 40, 255] } else { [20, 40, 90, 255] };
        let at = |p: &[Dot], x: u32, y: u32| p[(y * SIDE + x) as usize];
        let near = |a: Dot, b: Dot| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 1);
        let same = looked(&gpu, &Look::default(), &[], halves);
        assert!(near(at(&same, 5, 5), halves(5, 5)) && near(at(&same, 60, 60), halves(60, 60)), "{:?}", at(&same, 5, 5));
        let gray = at(&looked(&gpu, &Look { saturation: 0.0, ..Default::default() }, &[], halves), 5, 5);
        assert!(gray[0] == gray[1] && gray[1] == gray[2] && gray[0] > 40, "{gray:?}");
        let steep = |x: u32, _: u32| [(x * 4) as u8, 0, 0, 255];
        let big = looked(&gpu, &Look { pixel_px: 8.0, ..Default::default() }, &[], steep);
        assert_eq!((at(&big, 8, 3), at(&big, 8, 0)), (at(&big, 15, 7), at(&big, 15, 7)));
        assert_ne!(at(&big, 7, 3), at(&big, 8, 3));
        let day_and_night = |x: u32, _: u32| if x < SIDE / 2 { [240, 200, 180, 255] } else { [20, 40, 90, 255] };
        let lined = looked(&gpu, &Look { lines: 1.0, line_color: (0.0, 1.0, 0.0), ..Default::default() }, &[], day_and_night);
        assert!(at(&lined, SIDE / 2, 20)[1] > 200 && near(at(&lined, 5, 20), day_and_night(5, 20)), "{:?}", at(&lined, SIDE / 2, 20));
        let hot = [standing(Vec3::new(0.0, -0.5, -5.0), Vec3::Y, 1.0, 0.4, 1.0)];
        let heat = looked(&gpu, &Look { heat: 1.0, ..Default::default() }, &hot, |_, _| [90, 90, 90, 255]);
        let (there, beside) = (at(&heat, SIDE / 2, SIDE / 2), at(&heat, 2, SIDE / 2));
        assert!(there[0] > 200 && beside[0] < 100 && beside[2] > beside[1], "{there:?} {beside:?}");
        let white = looked(&gpu, &Look { veil: 0.9, ..Default::default() }, &[], |x, _| if x < SIDE / 2 { [0, 0, 0, 255] } else { [90, 90, 90, 255] });
        assert!(at(&white, 5, 5)[0] > 225 && at(&white, 60, 5)[1] > at(&white, 5, 5)[1], "{:?}", at(&white, 5, 5));
    }

    /// THE LINE IS ROUND THE THING: beside it and not on it, only where the thing is seen, and nothing at
    /// all round one that is behind a wall.
    #[test]
    #[ignore]
    fn the_line_is_round_what_is_seen() {
        let Some(gpu) = open(Ask::new("outline")) else { return };
        let line = |wall_m: f32| {
            let mut pass = LookPass::new(&gpu.device, FORMAT);
            let mesh = crate::renderer::mesh::Mesh::box_xyz(&gpu.device, 1.0, 1.0, 1.0);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            let depth = wall(&gpu, &mut encoder, wall_m);
            let screen = texture(&gpu, FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
            let view = screen.create_view(&Default::default());
            drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[onto(&view, wgpu::LoadOp::Clear(wgpu::Color::BLACK))], ..Default::default() }));
            let camera = Camera::new().projection_matrix();
            let place = Mat4::from_translation(Vec3::new(0.0, -0.5, -4.0));
            pass.outline(&gpu.device, &gpu.queue, &mut encoder, camera, &[(&mesh, place)], Outline { width_px: 2.0, strength: 1.0 }, [1.0, 0.5, 0.0], (SIDE, SIDE), &depth, (&view, wgpu::LoadOp::Load), [None, None]);
            read(&gpu, encoder, &screen)
        };
        let seen = line(5.0);
        let lit: Vec<u32> = (0..SIDE).filter(|x| seen[(SIDE / 2 * SIDE + x) as usize][0] > 100).collect();
        assert_eq!(seen[(SIDE / 2 * SIDE + SIDE / 2) as usize], [0, 0, 0, 255], "not on the thing");
        assert!(lit.len() >= 2 && lit.len() <= 8, "a line on each side of it: {lit:?}");
        assert!(lit[0] > 4 && lit[0] < SIDE / 2 && *lit.last().unwrap() > SIDE / 2, "{lit:?}");
        assert!(line(2.0).iter().all(|d| d[0] == 0), "behind a wall there is none");
    }
}
