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
        square(gpu, SIDE, format, usage)
    }

    fn square(gpu: &Gpu, side: u32, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
        let size = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 };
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

    /// The same, with its right half `beyond_m` away: a wall's end, and what is behind it.
    fn wall_and_beyond(gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, far_m: f32, beyond_m: f32) -> wgpu::TextureView {
        let depth = wall(gpu, encoder, far_m);
        let text = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0); }";
        let module = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(text.into()) });
        let pipeline = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: None,
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let clip = Camera::new().projection_matrix() * Vec3::new(0.0, 0.0, -beyond_m).extend(1.0);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let half = SIDE as f32 / 2.0;
        pass.set_viewport(half, 0.0, half, SIDE as f32, clip.z / clip.w, 1.0);
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
        drop(pass);
        depth
    }

    /// Send the work and read the picture back.
    fn read(gpu: &Gpu, mut encoder: wgpu::CommandEncoder, screen: &wgpu::Texture) -> Vec<Dot> {
        let side = screen.width();
        let back = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(side * side * 4), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        encoder.copy_texture_to_buffer(screen.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(side * 4), rows_per_image: None } }, screen.size());
        gpu.queue.submit([encoder.finish()]);
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let bytes = back.slice(..).get_mapped_range().expect("mapped").to_vec();
        bytes.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
    }

    /// The picture whose dots `f` gives, in `look`, everything in it 5 metres away.
    fn looked(gpu: &Gpu, look: &Look, warm: &[Warm], f: impl Fn(u32, u32) -> Dot) -> Vec<Dot> {
        looked_at(gpu, look, warm, 5.0, f)
    }

    /// The same, with its right half `beyond_m` away.
    fn looked_at(gpu: &Gpu, look: &Look, warm: &[Warm], beyond_m: f32, f: impl Fn(u32, u32) -> Dot) -> Vec<Dot> {
        looked_on(gpu, SIDE, look, warm, beyond_m, f)
    }

    /// The same, on a picture `side` dots wide and high.
    fn looked_on(gpu: &Gpu, side: u32, look: &Look, warm: &[Warm], beyond_m: f32, f: impl Fn(u32, u32) -> Dot) -> Vec<Dot> {
        let mut pass = LookPass::new(&gpu.device, FORMAT);
        let from = square(gpu, side, FORMAT, wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        let dots: Vec<u8> = (0..side * side).flat_map(|i| f(i % side, i / side)).collect();
        gpu.queue.write_texture(from.as_image_copy(), &dots, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(side * 4), rows_per_image: None }, from.size());
        pass.picture = Some(Picture { size: (side, side), view: from.create_view(&Default::default()) });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let depth = wall_and_beyond(gpu, &mut encoder, 5.0, beyond_m);
        let projection = Camera::new().projection_matrix();
        let screen = square(gpu, side, FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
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

    /// THE DRAWN LOOKS ON A DARK SHIP (seen in the pictures, 2026-12-23: "most of the roof and walls are solid black, the
    /// smoke is cut into stripes, and the signs can't be read"): a dim wall keeps its tone and is darker than a less
    /// dim one; words on a dark board stand out from it as thin strokes; and no line goes through smoke at the end
    /// of a wall behind it, while the bare wall's end has one.
    /// RED 2026-12-23, each cure taken out by itself: "comic: a dim wall is 7" (black under the first step), "comic: a dim
    /// wall is 43, a less dim one 50" (the dark not opened), "sketch: a stroke is 36, the board beside it 119" (lines on
    /// both sides), "cartoon: over the wall's end the smoke is 101, beside it 191" (lines by distance alone).
    #[test]
    #[ignore]
    fn the_drawn_looks_keep_the_dark_the_words_and_the_smoke() {
        let Some(gpu) = open(Ask::new("drawn looks")) else { return };
        let shipped = Looks::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/looks.ron"))).expect("data/looks.ron");
        let gray = |v: u8| [v, v, v, 255];
        let mean = |p: &[Dot], xs: std::ops::Range<u32>, ys: std::ops::Range<u32>| {
            let of: Vec<f32> = ys.flat_map(|y| xs.clone().map(move |x| (y * SIDE + x) as usize)).map(|i| p[i][..3].iter().map(|c| f32::from(*c)).sum::<f32>() / 3.0).collect();
            of.iter().sum::<f32>() / of.len() as f32
        };
        for name in ["cartoon", "comic", "sketch"] {
            let look = &shipped.looks[name];
            // Two dim walls, one above the other, a third apart as the eye has it.
            let dim = looked(&gpu, look, &[], |_, y| if y < SIDE / 2 { gray(22) } else { gray(66) });
            let (dark, less) = (mean(&dim, 4..60, 4..28), mean(&dim, 4..60, 36..60));
            assert!(dark > 14.0 && less > dark + 14.0, "{name}: a dim wall is {dark}, a less dim one {less}");
            // Strokes two dots wide, six apart, on a board.
            let word = |x: u32, _: u32| if x % 8 < 2 { gray(190) } else { gray(10) };
            let words = looked(&gpu, look, &[], word);
            let faintest = (16..48).filter(|x| x % 8 < 2).map(|x| mean(&words, x..x + 1, 8..56)).fold(f32::MAX, f32::min);
            // The brightest dot of it, not its mean: bare paper between pencil strokes is as light as a letter.
            let board = (16..48).filter(|x| x % 8 >= 2).flat_map(|x| (8..56).map(move |y| (y * SIDE + x) as usize)).map(|i| words[i][1]).max().unwrap();
            assert!(faintest > f32::from(board) + 40.0, "{name}: a stroke is {faintest}, a dot of the board beside it {board}");
            // One gray over all of it, as thick smoke is, and a wall's end behind that; then the bare wall and what is beyond.
            let end = SIDE / 2 - 3..SIDE / 2 + 3;
            let smoke = looked_at(&gpu, look, &[], 50.0, |_, _| gray(170));
            let (across, beside) = (mean(&smoke, end.clone(), 8..56), mean(&smoke, 8..20, 8..56));
            assert!((across - beside).abs() < 8.0, "{name}: over the wall's end the smoke is {across}, beside it {beside}");
            let bare = looked_at(&gpu, look, &[], 50.0, |x, _| if x < SIDE / 2 { gray(190) } else { gray(150) });
            let darkest = end.map(|x| mean(&bare, x..x + 1, 8..56)).fold(f32::MAX, f32::min);
            assert!(darkest < 80.0, "{name}: the wall's end has a line, {darkest}");
        }
    }

    /// One row of numbers as the waves in it (Cooley and Tukey's way); its length is a power of two.
    fn waves(re: &mut [f64], im: &mut [f64]) {
        let n = re.len();
        let mut j = 0;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j ^= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            for (i, k) in (0..n).step_by(len).flat_map(|i| (0..len / 2).map(move |k| (i, k))) {
                let (s, c) = (-std::f64::consts::TAU * k as f64 / len as f64).sin_cos();
                let (a, b) = (i + k, i + k + len / 2);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
            len *= 2;
        }
    }

    /// The strongest even stripe that goes over the whole picture at least five times, whatever its way (fewer is no pattern:
    /// dark corners are one): from its darkest to its lightest, as a part of white, as light.
    fn strongest_stripe(picture: &[Dot], side: usize) -> f64 {
        let light = |v: u8| if v <= 10 { f64::from(v) / 255.0 / 12.92 } else { ((f64::from(v) / 255.0 + 0.055) / 1.055).powf(2.4) };
        let mut re: Vec<f64> = picture.iter().map(|d| 0.2126 * light(d[0]) + 0.7152 * light(d[1]) + 0.0722 * light(d[2])).collect();
        let mut im = vec![0.0; re.len()];
        for _ in 0..2 {
            re.chunks_mut(side).zip(im.chunks_mut(side)).for_each(|(re, im)| waves(re, im));
            // Turned over, so that the second time the columns are the rows.
            for v in [&mut re, &mut im] {
                *v = (0..side * side).map(|i| v[i % side * side + i / side]).collect();
            }
        }
        let times = |k: usize| k.min(side - k) as f64;
        let most = (0..side * side).filter(|i| times(i % side).hypot(times(i / side)) >= 5.0).map(|i| re[i].hypot(im[i])).fold(0.0, f64::max);
        4.0 * most / (side * side) as f64
    }

    /// NO LOOK DRAWS STRIPES OVER THE WHOLE PICTURE as strong as a flash: a tenth of white from the dark stripe to the light
    /// one, on evenly lit places of every shade (ITU-R BT.1702-3, guideline 2; the finding of 2026-12-23 on flashes and
    /// patterns). And the strokes are there still.
    /// RED 2026-12-23: with the strokes one way over all of it "(0.469, "sketch", 75)"; with the old screen's lines a third
    /// darker everywhere "(0.587, "old_screen", 235)". As they are the strongest is 0.091.
    #[test]
    #[ignore]
    fn no_look_draws_even_stripes_over_the_whole_picture() {
        const WIDE: u32 = 256;
        let Some(gpu) = open(Ask::new("stripes")) else { return };
        let shipped = Looks::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/looks.ron"))).expect("data/looks.ron");
        // The measure itself: stripes seven dots apart, slanting, a fifth of white from dark to light.
        let known: Vec<Dot> = (0..WIDE * WIDE).map(|i| {
            let light = 0.5 + 0.1 * (std::f64::consts::TAU * (f64::from(i % WIDE) * 26.0 + f64::from(i / WIDE) * 26.0) / f64::from(WIDE)).sin();
            [((1.055 * light.powf(1.0 / 2.4) - 0.055) * 255.0).round() as u8; 4]
        }).collect();
        assert!((strongest_stripe(&known, WIDE as usize) - 0.2).abs() < 0.01, "{}", strongest_stripe(&known, WIDE as usize));
        let (mut all, mut stroked) = (Vec::new(), false);
        for (name, look) in &shipped.looks {
            for shade in [15, 40, 75, 115, 140, 190, 235] {
                let drawn = looked_on(&gpu, WIDE, look, &[], 5.0, |_, _| [shade, shade, shade, 255]);
                all.push((strongest_stripe(&drawn, WIDE as usize), name.as_str(), shade));
                let (dark, bright) = drawn.iter().fold((255, 0), |(a, b), d| (a.min(d[1]), b.max(d[1])));
                stroked |= name == "sketch" && bright - dark > 80;
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        eprintln!("the strongest: {:.3?}", &all[..6]);
        assert!(stroked, "the sketch is drawn with strokes");
        assert!(all[0].0 < 0.1, "stripes over the whole picture: {:.3?}", all.iter().filter(|a| a.0 >= 0.1).collect::<Vec<_>>());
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
