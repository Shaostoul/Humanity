//! The sharp lamps' pictures of what stands still (still_faces.rs): when one is used, when it is made, where it lies, and that a face
//! with one laid in has the same depths as one drawn whole.

use super::*;
use crate::renderer::local_shadows::{levels, parse_levels};

/// A level with so many lamps, in an atlas of 1024 texels.
fn level(lights: u32) -> ShadowLevel {
    let text = format!(r#"{{"levels":[{{"id":"t","lights":{lights},"atlas":1024,"face":128,"face_min":64}}]}}"#);
    parse_levels(Some(&text)).remove(0)
}

fn lamp(x: f32, round: u64) -> Of {
    Of { at: Vec3::new(x, 2.5, 0.0), way: Vec3::ZERO, wide: 1.02, reach: 9.0, round }
}

/// One frame as the shadow pass goes through it, each lamp with casters on all six sides: how many faces were laid in from a picture
/// that was there, how many pictures were made, and how many faces were drawn whole.
fn frame(book: &mut StillFaces, level: &ShadowLevel, reuse: bool, lamps: &[Of]) -> [u32; 3] {
    book.begin(level, Quat::IDENTITY, reuse);
    let (mut may_make, mut out, mut asked) = (FACES_A_FRAME, [0; 3], Vec::new());
    for (rank, of) in lamps.iter().enumerate() {
        let size = face_for_rank(rank, level.face, level.face_min);
        let (held, mut made) = (book.holds(size, of), 0u8);
        for f in 0..6 {
            match held {
                Some((_, there)) if there & 1 << f != 0 => out[0] += 1,
                Some(_) if may_make > 0 => {
                    may_make -= 1;
                    made |= 1 << f;
                    out[1] += 1;
                }
                _ => out[2] += 1,
            }
        }
        asked.push((size, *of, made));
    }
    book.settle(&asked);
    out
}

#[test]
fn still_faces_in_a_hall_where_nothing_moves_hardly_anything_is_drawn() {
    let (mut book, level) = (StillFaces::default(), level(4));
    let hall: Vec<Of> = (0..4).map(|n| lamp(n as f32 * 6.0, 7 + n as u64)).collect();
    assert_eq!(frame(&mut book, &level, true, &hall), [0, 0, 24], "nobody has asked before");
    for lamps in 1..=4 {
        assert_eq!(frame(&mut book, &level, true, &hall), [(lamps - 1) * 6, 6, 24 - lamps * 6], "a lamp a frame");
    }
    // From here on one picture in `AGAIN_EVERY` frames, each of them in its turn.
    let (mut made, frames) = (0, 24 * AGAIN_EVERY as u32);
    for _ in 0..frames {
        let [laid, new, whole] = frame(&mut book, &level, true, &hall);
        assert!(whole == 0 && laid + new == 24);
        made += new;
    }
    assert_eq!(made, 24, "in {frames} frames");
    let oldest = book.slots.iter().filter(|k| k.used > 0).flat_map(|k| k.drawn).min().expect("drawn");
    assert!(book.frame - oldest <= u64::from(frames) + AGAIN_EVERY, "one is {} frames old", book.frame - oldest);
}

#[test]
fn still_faces_a_picture_is_not_used_once_something_stands_elsewhere() {
    let (mut book, level) = (StillFaces::default(), level(2));
    let mut two = vec![lamp(0.0, 1), lamp(6.0, 2)];
    for _ in 0..3 {
        frame(&mut book, &level, true, &two);
    }
    assert_eq!(frame(&mut book, &level, true, &two), [12, 0, 0]);
    // A door by the first lamp begins to open: drawn whole in that very frame, and a picture without the door in the next.
    two[0].round = 9;
    assert_eq!(frame(&mut book, &level, true, &two), [6, 0, 6]);
    assert_eq!(frame(&mut book, &level, true, &two), [6, 6, 0]);
    assert_eq!(frame(&mut book, &level, true, &two), [12, 0, 0]);
    // A lamp that is carried is elsewhere in every frame, and so is one whose cone turns: neither ever has a picture made.
    for n in 1..40 {
        let mut carried = two.clone();
        carried[1].at.x += n as f32 * 0.05;
        let [laid, new, whole] = frame(&mut book, &level, true, &carried);
        assert!(whole == 6 && laid + new == 6, "frame {n}: {laid} {new} {whole}");
    }
}

#[test]
fn still_faces_one_that_was_out_of_view_finds_its_own_again() {
    let (mut book, level) = (StillFaces::default(), level(2));
    let (here, there) = ([lamp(0.0, 1), lamp(6.0, 2)], [lamp(20.0, 3), lamp(26.0, 4)]);
    for lamps in [&here, &there] {
        for _ in 0..4 {
            frame(&mut book, &level, true, lamps);
        }
    }
    let [laid, new, whole] = frame(&mut book, &level, true, &here);
    assert!(whole == 0 && laid >= 11 && new <= 1, "{laid} {new} {whole}");
    // Others take the places of those nobody has asked for the longest.
    for _ in 0..4 {
        frame(&mut book, &level, true, &[lamp(50.0, 5), lamp(56.0, 6)]);
    }
    assert_eq!(frame(&mut book, &level, true, &there), [0, 0, 12], "theirs went");
}

#[test]
fn still_faces_a_lamp_that_flickers_keeps_its_reach() {
    let (mut book, level) = (StillFaces::default(), level(2));
    frame(&mut book, &level, true, &[lamp(0.0, 1)]);
    let at = lamp(0.0, 1).at;
    for wanted in [9.0, 8.7, 8.0] {
        assert_eq!(book.reach(at, wanted), 9.0);
    }
    for wanted in [9.01, 7.5] {
        assert_eq!(book.reach(at, wanted), wanted, "further than the picture, or much less far");
    }
    assert_eq!(book.reach(Vec3::X, 8.7), 8.7, "another lamp");
}

#[test]
fn still_faces_nothing_is_kept_without_reuse_or_when_it_is_switched_off_or_when_the_home_turns() {
    let (mut book, level) = (StillFaces::default(), level(2));
    let two = [lamp(0.0, 1), lamp(6.0, 2)];
    for _ in 0..5 {
        assert_eq!(frame(&mut book, &level, false, &two), [0, 0, 12]);
    }
    book.off = true;
    for _ in 0..5 {
        assert_eq!(frame(&mut book, &level, true, &two), [0, 0, 12]);
    }
    book.off = false;
    for _ in 0..4 {
        frame(&mut book, &level, true, &two);
    }
    assert!(book.holds(level.face, &two[0]).is_some_and(|(_, there)| there == 63));
    book.begin(&level, Quat::from_rotation_y(0.01), true);
    assert!(book.holds(level.face, &two[0]).is_none(), "its faces look another way");
}

#[test]
fn still_faces_every_picture_has_a_place_of_its_own() {
    for l in levels().iter().chain(&[level(2), level(4)]).filter(|l| l.lights > 0) {
        let mut book = StillFaces::default();
        book.begin(l, Quat::IDENTITY, true);
        assert!(book.on, "{} has room for them", l.id);
        let (wide, high) = book.side;
        assert_eq!(bytes(l), u64::from(wide) * u64::from(high) * 4);
        let mut taken: Vec<(u32, u32, u32)> = Vec::new();
        for s in &book.shelves {
            for slot in s.first..s.first + s.lamps {
                for f in 0..6 {
                    let (x, y) = book.corner(slot, f);
                    assert!(x + s.size <= wide && y + s.size <= high && x % TILE_UNIT == 0 && y % TILE_UNIT == 0, "{}: {slot} {f} at {x} {y}", l.id);
                    assert!(taken.iter().all(|&(a, b, c)| x + s.size <= a || a + c <= x || y + s.size <= b || b + c <= y), "{}: {slot} {f} lies over another", l.id);
                    taken.push((x, y, s.size));
                }
            }
        }
        assert_eq!(taken.len(), l.lights as usize * SPARE * 6, "{}", l.id);
    }
}

/// What the picture holds lands in the face's place to the bit, nothing lands outside it, and what is drawn on top is nearer or not
/// there at all. Needs a graphics card (any).
#[test]
fn still_faces_a_picture_laid_in_has_the_depths_it_was_drawn_with() {
    use crate::renderer::test_gpu;
    let Some(gpu) = test_gpu::open(test_gpu::Ask::new("still faces test")) else {
        println!("no graphics card here: skipped");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let level = level(2);
    let mut book = StillFaces::default();
    book.begin(&level, Quat::IDENTITY, true);
    book.ready(device);
    let (from, to, size) = (book.corner(3, 4), (512u32, 704u32), level.face);
    let atlas = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: 1024, height: 1024, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let onto = atlas.create_view(&Default::default());
    // A leaning sheet over half of a face: every place in it has a depth of its own.
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl("@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            let c = vec2<f32>(f32(i & 1u) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0);
            return vec4<f32>(c, 0.5 + 0.21 * c.x + 0.17 * c.y, 1.0);
        }".into()),
    });
    let sheet = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    for (n, view) in [book.view().expect("made"), &onto].into_iter().enumerate() {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let mut place = |(x, y): (u32, u32)| {
            pass.set_viewport(x as f32, y as f32, size as f32, size as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, size, size);
        };
        if n == 0 {
            place(from);
            pass.set_pipeline(&sheet);
            pass.draw(0..3, 0..1);
        } else {
            // Drawn straight beside the one laid in.
            place((0, 0));
            pass.set_pipeline(&sheet);
            pass.draw(0..3, 0..1);
            pass.set_viewport(to.0 as f32, to.1 as f32, size as f32, size as f32, 0.0, 1.0);
            pass.set_scissor_rect(to.0, to.1, size, size);
            book.lay(&mut pass, from_to(from, to));
        }
    }
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 1024 * 1024 * 4, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &atlas, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::DepthOnly },
        wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4096), rows_per_image: Some(1024) } },
        wgpu::Extent3d { width: 1024, height: 1024, depth_or_array_layers: 1 },
    );
    queue.submit(Some(encoder.finish()));
    back.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read back"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let depths: Vec<f32> = bytemuck::cast_slice(&back.slice(..).get_mapped_range().expect("mapped")).to_vec();
    let at = |x: u32, y: u32| depths[(y * 1024 + x) as usize];
    let (mut covered, mut wrong) = (0, 0);
    for y in 0..size {
        for x in 0..size {
            let (straight, laid) = (at(x, y), at(to.0 + x, to.1 + y));
            covered += u32::from(straight < 1.0);
            wrong += u32::from((straight - laid).abs() > 1.0e-6);
        }
    }
    assert!(covered > size * size / 3 && covered < size * size * 2 / 3, "the sheet covers {covered} places");
    assert_eq!(wrong, 0, "of {} places", size * size);
    let outside = (0..1024).flat_map(|y| (0..1024).map(move |x| (x, y))).filter(|&(x, y)| !(x < size && y < size) && !((to.0..to.0 + size).contains(&x) && (to.1..to.1 + size).contains(&y)));
    assert_eq!(outside.filter(|&(x, y)| at(x, y) < 1.0).count(), 0, "nothing outside its place");
}
