//! Tests for the scene target and the present pass (scene_target.rs). A
//! file of their own so the pass stays readable; `#[path]`-included as
//! `scene_target::tests`, so `super::*` is the pass.

use super::*;

/// The uniform lanes: the dither scaled by the output's code count, the sRGB lane from the output
/// format. (That the shader parses and validates is tone_curve.rs's test of every module behind the
/// shared curve.)
#[test]
fn present_flags_follow_the_output_and_the_switch() {
    use wgpu::TextureFormat as F;
    assert_eq!(present_flags(F::Bgra8UnormSrgb, true, 0.04, &Seen::PLAIN).flags, [255.0, 1.0, 0.04, 0.0]);
    assert_eq!(present_flags(F::Bgra8UnormSrgb, false, 0.0, &Seen::PLAIN).flags, [0.0, 1.0, 0.0, 0.0]);
    assert_eq!(present_flags(F::Rgba8Unorm, true, 0.0, &Seen::PLAIN).flags, [255.0, 0.0, 0.0, 0.0]);
    assert_eq!(present_flags(F::Rgb10a2Unorm, true, 0.0, &Seen::PLAIN).flags[0], 1023.0);
    // A float output does not quantise, so there is nothing to dither.
    assert_eq!(present_flags(F::Rgba16Float, true, 0.0, &Seen::PLAIN).flags, [0.0, 0.0, 0.0, 0.0]);
}

/// The 8-bit formats a surface can pick.
#[cfg(feature = "native")]
const DISPLAY_FORMATS: [wgpu::TextureFormat; 4] = [
    wgpu::TextureFormat::Bgra8UnormSrgb,
    wgpu::TextureFormat::Rgba8UnormSrgb,
    wgpu::TextureFormat::Bgra8Unorm,
    wgpu::TextureFormat::Rgba8Unorm,
];

/// A device, or None (no adapter, or the operator's GPU game is running: crates/humanity-core/src/test_gpu.rs).
#[cfg(feature = "native")]
fn device() -> Option<crate::renderer::test_gpu::Gpu> {
    crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("present pass test"))
}

/// sRGB encode and decode, the IEC 61966-2-1 pair, on the CPU.
#[cfg(feature = "native")]
fn srgb_encode(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

#[cfg(feature = "native")]
fn srgb_decode(e: f32) -> f32 {
    if e <= 0.04045 {
        e / 12.92
    } else {
        ((e + 0.055) / 1.055).powf(2.4)
    }
}

/// Half bits back to f32 (normal, subnormal and zero; the tests never
/// upload an infinity or a NaN through this path).
#[cfg(feature = "native")]
fn f16_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = ((h >> 10) & 0x1f) as i32;
    let man = (h & 0x3ff) as f32;
    sign * if exp == 0 { man * 2f32.powi(-24) } else { (1.0 + man / 1024.0) * 2f32.powi(exp - 15) }
}

/// Upload `values` (rgba per pixel, row-major) into a Rgba16Float target.
#[cfg(feature = "native")]
fn upload_f16(queue: &wgpu::Queue, scene: &SceneTarget, values: &[[f32; 4]], w: u32, h: u32) {
    let mut bytes = Vec::with_capacity(values.len() * 8);
    for px in values {
        for c in px {
            bytes.extend_from_slice(&super::super::atmo_luts::f32_to_f16_bits(*c).to_le_bytes());
        }
    }
    upload(queue, scene, &bytes, w, h, 8);
}

#[cfg(feature = "native")]
fn upload(queue: &wgpu::Queue, scene: &SceneTarget, bytes: &[u8], w: u32, h: u32, bpp: u32) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &scene.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * bpp), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

/// Present `scene` into a fresh display texture and read it back.
#[cfg(feature = "native")]
fn present_and_read(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    present: &PresentPass,
    scene: &SceneTarget,
    format: wgpu::TextureFormat,
) -> Vec<u8> {
    let (w, h) = scene.size();
    let out = display_texture(device, w, h, format);
    let mut enc = device.create_command_encoder(&Default::default());
    present.encode(&mut enc, scene, &out.create_view(&Default::default()), None);
    queue.submit(std::iter::once(enc.finish()));
    read_back(device, queue, &out, w, h)
}

/// Channel offsets of r, g, b in a readback of `format`.
#[cfg(feature = "native")]
fn rgb_offsets(format: wgpu::TextureFormat) -> [usize; 3] {
    match format {
        wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Bgra8Unorm => [2, 1, 0],
        _ => [0, 1, 2],
    }
}

/// THE ONE TONE CURVE, on a real device (increments 5 and 6, 2026-12-22).
/// 1. The light the curve shows as each code presents as that code, in every channel, and the
///    picture is opaque whatever the scene's alpha says: the GPU's curve is the CPU twin's, and half precision holds it.
/// 2. Light past display white shows white, up to the target's own ceiling and infinity; negative
///    light and a NaN show black; and black and white stay exact under the dither.
/// Seen red 2026-12-23 with the present writing `light` instead of `tone_curve(light)`.
#[cfg(feature = "native")]
#[test]
fn the_present_shows_light_through_the_one_curve() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the tone curve test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = (256u32, 4u32);
    for format in DISPLAY_FORMATS {
        let srgb = format.is_srgb();
        let mut present = PresentPass::new(&device, format);
        present.set_dither(&queue, false);
        let scene = SceneTarget::new(&device, &present, w, h);
        let rgb = rgb_offsets(format);

        // 1. Every code, in every channel (row y shifts the channels apart).
        let code_of = |x: u32, y: u32, ch: u32| ((x + y * 37 + ch * 91) % 256) as u8;
        let light_of = |code: u8| {
            let shown = if srgb { srgb_decode(code as f32 / 255.0) } else { code as f32 / 255.0 };
            super::super::tone_curve::tone_curve_inverse(shown)
        };
        let mut values = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let [r, g, b] = [0, 1, 2].map(|ch| light_of(code_of(x, y, ch)));
                values.push([r, g, b, code_of(x, y, 3) as f32 / 255.0]);
            }
        }
        upload_f16(&queue, &scene, &values, w, h);
        let back = present_and_read(&device, &queue, &present, &scene, format);
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                for ch in 0..3u32 {
                    assert_eq!(back[i + rgb[ch as usize]], code_of(x, y, ch), "{format:?}: code at ({x},{y}) ch {ch}");
                }
                assert_eq!(back[i + 3], 255, "{format:?}: alpha at ({x},{y})");
            }
        }

        // 2. The ends, with the dither off and then on.
        let specials = [7.3f32, 60_000.0, f32::INFINITY, -0.3, f32::NAN, 0.0];
        let want = [255u8, 255, 255, 0, 0, 0];
        let mut vals = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                let v = specials[(x as usize) % specials.len()];
                vals.push([v, v, v, 1.0]);
            }
        }
        // f32_to_f16_bits maps NaN to a half NaN and inf to half inf.
        upload_f16(&queue, &scene, &vals, w, h);
        for dither in [false, true] {
            present.set_dither(&queue, dither);
            let back = present_and_read(&device, &queue, &present, &scene, format);
            for x in 0..w {
                let i = (x * 4) as usize;
                let expect = want[(x as usize) % want.len()];
                for ch in rgb {
                    assert_eq!(back[i + ch], expect, "{format:?} dither {dither}: special {} at x {x}", specials[(x as usize) % 6]);
                }
            }
        }
    }
}

/// THE ONE DITHER, on a real device. The light that shows as a LINEAR 0 to 0.02 ramp
/// (codes 0 to 38.7 on an sRGB output; the same codes on a plain UNORM one,
/// whose ramp is the encoded values) is 8192 px wide and 64 rows tall, so
/// undithered it is a staircase of flat bands: code 0 is 62 px wide, every
/// later code 124 px (in the linear toe) to 374 px (at 0.02).
///
/// N = 64, THE LONGEST RUN OF ONE NONZERO CODE ALLOWED ALONG A ROW. Every
/// real band (124 px and up) must be broken, so N sits under the narrowest.
/// With the dither, a pixel on a whole code keeps it in the next pixel with
/// probability at most 0.75 (triangular noise of one code rounds back to the
/// same code three times in four), so a run of 64 has probability about
/// 0.75^63 = 1.3e-8 per run, and the image holds about 213,000 runs: 0.003
/// expected. Code 0 is left out: within half a code of black the amplitude
/// narrows so black stays exactly black (present.wgsl), which is the point,
/// not a band. The undithered ramp is the positive control: it must FAIL the
/// same check, or the check proves nothing.
///
/// THE MEAN: in blocks of 64 columns (4,096 px each, a noise floor of about
/// 0.008 code) the dithered mean code is within 0.1 of the exact code of the
/// ramp, and the whole-ramp mean within 0.1 of the undithered one. A card that
/// is a program (Mesa's, on GitHub) has 0.2 where it writes into an sRGB
/// picture, which a card may round by up to 0.6 of a code: it was 0.156 off on
/// 2027-01-01. A real card passed with 0.1 on 2026-09-27 (docs/design/hdr-scene-target.md; its number was
/// not written down), and noise off its middle, the fault looked for, moves the
/// mean by half a code. Near
/// black the narrowed noise costs at most 0.08 (present.wgsl, THE ENDS).
#[cfg(feature = "native")]
#[test]
fn the_dither_breaks_every_band_of_a_dark_ramp_and_keeps_the_mean() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the dither ramp test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    const N: usize = 64;
    let (w, h) = (8192u32, 64u32);
    for format in DISPLAY_FORMATS {
        let srgb = format.is_srgb();
        let mut present = PresentPass::new(&device, format);
        let scene = SceneTarget::new(&device, &present, w, h);
        let mut values = Vec::new();
        for _ in 0..h {
            for x in 0..w {
                let lin = 0.02 * x as f32 / w as f32;
                let v = super::super::tone_curve::tone_curve_inverse(if srgb { lin } else { srgb_encode(lin) });
                values.push([v, v, v, 1.0]);
            }
        }
        upload_f16(&queue, &scene, &values, w, h);
        // The exact code of each column, from the half the GPU really holds.
        let exact: Vec<f64> = (0..w as usize)
            .map(|x| {
                let held = super::super::tone_curve::tone_curve(f16_to_f32(super::super::atmo_luts::f32_to_f16_bits(values[x][0])));
                255.0 * if srgb { srgb_encode(held) } else { held } as f64
            })
            .collect();
        let g = rgb_offsets(format)[1];
        let codes = |bytes: &[u8]| -> Vec<u8> { bytes.iter().skip(g).step_by(4).copied().collect() };

        present.set_dither(&queue, false);
        let plain = codes(&present_and_read(&device, &queue, &present, &scene, format));
        present.set_dither(&queue, true);
        let dithered = codes(&present_and_read(&device, &queue, &present, &scene, format));

        let plain_run = longest_run(&plain, w as usize, 0);
        let dithered_run = longest_run(&dithered, w as usize, 0);
        assert!(plain_run > N, "{format:?}: the undithered ramp's longest band is only {plain_run} px (control)");
        assert!(dithered_run <= N, "{format:?}: a band of {dithered_run} px survived the dither (limit {N})");

        let mean = |c: &[u8], x0: usize, x1: usize| -> f64 {
            let mut s = 0.0;
            for y in 0..h as usize {
                for x in x0..x1 {
                    s += c[y * w as usize + x] as f64;
                }
            }
            s / ((x1 - x0) * h as usize) as f64
        };
        let mut worst: (f64, usize) = (0.0, 0);
        for b in 0..(w as usize / 64) {
            let (x0, x1) = (b * 64, b * 64 + 64);
            let want = exact[x0..x1].iter().sum::<f64>() / 64.0;
            let d = (mean(&dithered, x0, x1) - want).abs();
            if d > worst.0 {
                worst = (d, b);
            }
        }
        let room = if srgb && gpu.info.device_type == wgpu::DeviceType::Cpu { 0.2 } else { 0.1 };
        assert!(worst.0 < room, "{format:?}: the dithered mean is off by {:.3} code in block {}, the limit here is {room}", worst.0, worst.1);
        let shift = (mean(&dithered, 0, w as usize) - mean(&plain, 0, w as usize)).abs();
        assert!(shift < 0.1, "{format:?}: the dither moved the ramp's mean by {shift:.3} code");
        println!(
            "{format:?}: longest run {plain_run} px undithered, {dithered_run} dithered; \
             worst block mean error {:.3} code; whole-ramp mean shift {shift:.4} code",
            worst.0
        );
    }
}

/// The longest run of equal codes along any row of a `w`-wide image, not
/// counting runs of the code `skip`.
fn longest_run(codes: &[u8], w: usize, skip: u8) -> usize {
    let mut best = 0;
    for row in codes.chunks(w) {
        let mut run = 0;
        for x in 0..row.len() {
            if row[x] == skip {
                run = 0;
            } else if x > 0 && row[x] == row[x - 1] {
                run += 1;
            } else {
                run = 1;
            }
            best = best.max(run);
        }
    }
    best
}

#[test]
fn longest_run_counts_runs_within_rows_only() {
    // Two rows of four: row 0 has a run of 3, row 1 a run of 2, and the
    // last code of row 0 equals the first of row 1 (not a run across rows).
    assert_eq!(longest_run(&[1, 1, 1, 2, 2, 3, 3, 4], 4, 0), 3);
    assert_eq!(longest_run(&[5, 5, 5, 5, 5, 5, 5, 5], 4, 0), 4);
    // The skipped code never counts, however long its run.
    assert_eq!(longest_run(&[0, 0, 0, 0, 0, 0, 7, 7], 8, 0), 2);
}

#[cfg(feature = "native")]
fn display_texture(device: &wgpu::Device, w: u32, h: u32, format: wgpu::TextureFormat) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("present test display"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

#[cfg(feature = "native")]
fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    // The card wants each row to begin on a multiple of 256 bytes.
    let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("present test readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let out = slice.get_mapped_range().expect("the readback buffer is mapped").chunks_exact(row as usize).flat_map(|r| r[..(w * 4) as usize].to_vec()).collect();
    buffer.unmap();
    out
}

/// THE LOOK OF THE PICTURE (2026-12-23, renderer/picture_look.rs) on a real device: every shipped look over a spread
/// of light and colour comes out as the same sums worked out here, no look leaves no colour in a black and white
/// picture, middle grey keeps its brightness, and half a look is half way.
#[cfg(feature = "native")]
#[test]
fn a_look_changes_the_light_as_its_numbers_say() {
    use super::super::picture_look::{looks, PictureLook};
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the picture look test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // Seven brightnesses, four stops under middle grey to two over, in four colours.
    let colours = [[1.0f32, 1.0, 1.0], [1.6, 0.8, 0.4], [0.4, 0.9, 1.8], [0.5, 1.2, 0.6]];
    let light: Vec<[f32; 3]> = (0..28).map(|i| colours[i / 7].map(|c| c * 0.18 * 2f32.powi(i as i32 % 7 - 4))).collect();
    let scene = SceneTarget::new(device, &present, 28, 1);
    upload_f16(queue, &scene, &light.iter().map(|c| [c[0], c[1], c[2], 1.0]).collect::<Vec<_>>(), 28, 1);
    let weigh = |c: [f32; 3]| c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
    let even = |c: (f32, f32, f32)| [c.0, c.1, c.2].map(|v| v / weigh([c.0, c.1, c.2]));
    for look in looks().iter() {
        for strength in [1.0f32, 0.5] {
            let asked = PictureLook { id: look.id.clone(), strength, pin: None };
            present.set_look(queue, &asked.rows());
            let got = present_and_read(device, queue, &present, &scene, format);
            for (i, was) in light.iter().enumerate() {
                let stops = (weigh(*was) / 0.18).log2();
                let s = ((stops + 3.0) / 6.0).clamp(0.0, 1.0);
                let t = s * s * (3.0 - 2.0 * s);
                let (dark, bright) = (even(look.dark), even(look.bright));
                let tinted: [f32; 3] = std::array::from_fn(|k| was[k] * (dark[k] + (bright[k] - dark[k]) * t));
                let y = weigh(tinted);
                let wide = (y / 0.18).powf(look.contrast - 1.0);
                let want: [f32; 3] = std::array::from_fn(|k| {
                    let done = ((y + (tinted[k] - y) * look.colour) * wide).max(0.0);
                    super::super::tone_curve::tone_curve(was[k] + (done - was[k]) * strength) * 255.0
                });
                let seen: [f32; 3] = std::array::from_fn(|k| f32::from(got[i * 4 + k]));
                assert!((0..3).all(|k| (seen[k] - want[k]).abs() <= 1.1), "{} at {strength}, {was:?}: {seen:?}, not {want:?}", look.id);
                if look.colour == 0.0 && strength == 1.0 {
                    assert!(seen[0] == seen[1] && seen[1] == seen[2], "no colour is left: {seen:?}");
                }
            }
            // Middle grey (the fifth) is as bright as it was, whatever it leans to.
            let (now, then) = (weigh(std::array::from_fn(|k| f32::from(got[4 * 4 + k]))), super::super::tone_curve::tone_curve(0.18) * 255.0);
            assert!((now - then).abs() < 4.0, "{}: middle grey went from {then} to {now}", look.id);
        }
    }
}

/// COLOURS FADE IN THE DARK (2026-12-23, renderer/eye_night.rs) on a real device: at 10 nits every colour is as it was; at
/// a thousandth of a nit none is left but the tint, a red thing is darker than a blue one as bright as it, and white is as bright as
/// before; between them it is part of the way. Seen red with the cones left at one.
#[cfg(feature = "native")]
#[test]
fn colours_fade_in_the_dark() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the night sight test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // White, and red, green and blue of one brightness, over a little white.
    let light = [[0.2f32, 0.2, 0.2], [0.6, 0.082, 0.082], [0.05, 0.264, 0.05], [0.1, 0.1, 1.486]];
    let scene = SceneTarget::new(device, &present, 4, 1);
    upload_f16(queue, &scene, &light.map(|c| [c[0], c[1], c[2], 1.0]), 4, 1);
    let mut seen_at = |nits: f32| {
        // What is shown at 0.2 is this bright, and the eye is used to it.
        present.set_seen(queue, Seen { night: [0.9, 1.0, 1.3, nits / 0.2 * nits], own: [0.0, 0.0, 0.0, nits / 0.2], ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, format);
        [0, 1, 2, 3].map(|i| [0, 1, 2].map(|k| f32::from(got[i * 4 + k])))
    };
    let as_it_is = light.map(|c| c.map(|v| super::super::tone_curve::tone_curve(v) * 255.0));
    let near = |a: [f32; 3], b: [f32; 3], by: f32| (0..3).all(|k| (a[k] - b[k]).abs() <= by);
    let (lit, dusk, stars) = (seen_at(10.0), seen_at(0.16), seen_at(0.001));
    for i in 0..4 {
        assert!(near(lit[i], as_it_is[i], 1.1), "by a lamp {i} keeps its colour: {:?}, not {:?}", lit[i], as_it_is[i]);
    }
    // How much more of one colour there is than of another, as light: the curve pulls the dark ones apart.
    let spread = |c: [f32; 3]| {
        let l = c.map(|v| super::super::tone_curve::tone_curve_inverse(v.max(1.0) / 255.0));
        l.iter().copied().fold(0.0, f32::max) / l.iter().copied().fold(f32::MAX, f32::min)
    };
    for i in 1..4 {
        assert!(spread(stars[i]) < 1.5 && stars[i][2] > stars[i][0], "by the stars {i} has only the tint: {:?}", stars[i]);
        assert!(spread(dusk[i]) > spread(stars[i]) && spread(dusk[i]) < spread(lit[i]), "{i} at dusk: {:?}", dusk[i]);
    }
    assert!(stars[1][1] * 1.5 < stars[3][1], "red goes dark before blue: {:?} and {:?}", stars[1], stars[3]);
    assert!((stars[0][1] - as_it_is[0][1]).abs() < 12.0, "white is as bright: {:?}", stars[0]);
}

/// THE NORTHERN LIGHTS KEEP THEIR COLOR (2026-12-27, `keeps_color` in data/environment/region_kinds.ron) on a real device: by starlight a green
/// curtain is green, over the sky and over the ground, where a wall as green and as bright beside it has only the tint. Without the lights'
/// mark every number is what it was, and by a lamp the mark changes nothing.
/// Seen red (run 52094513651) without the mark: "the lights over the sky have lost their green: [59, 67, 88]".
#[cfg(feature = "native")]
#[test]
fn northern_lights_keep_their_color_at_night() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the northern lights' color test");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut present = PresentPass::new(device, wgpu::TextureFormat::Rgba8Unorm);
    present.set_dither(queue, false);
    let green = [0.05f32, 0.264, 0.05];
    let mark = 0.9 * 1024.0 * (0.2126 * green[0] + 0.7152 * green[1] + 0.0722 * green[2]);
    // Over the sky, over the ground, and seen through a pane that keeps half of all light back; then a wall, a thin haze and the bare sky.
    let light = |by: f32, a: f32| [green[0] * by, green[1] * by, green[2] * by, a];
    let scene = SceneTarget::new(device, &present, 6, 1);
    upload_f16(queue, &scene, &[light(1.0, -mark), light(1.0, 1.0 + mark), light(0.5, 0.5 - 0.5 * mark), light(1.0, 1.0), light(1.0, 0.5), light(1.0, 0.0)], 6, 1);
    let mut seen_at = |nits: f32| {
        present.set_seen(queue, Seen { night: [0.9, 1.0, 1.3, nits / 0.2 * nits], own: [0.0, 0.0, 0.0, nits / 0.2], ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, wgpu::TextureFormat::Rgba8Unorm);
        [0, 1, 2, 3, 4, 5].map(|i| [0, 1, 2].map(|k| got[i * 4 + k]))
    };
    let (lit, stars) = (seen_at(10.0), seen_at(0.001));
    let times = |c: [u8; 3]| {
        let l = c.map(|v| super::super::tone_curve::tone_curve_inverse(f32::from(v.max(1)) / 255.0));
        l[1] / l[0]
    };
    for (i, what) in ["the sky", "the ground", "a pane"].iter().enumerate() {
        assert!(times(stars[i]) > 3.4, "the lights over {what} have lost their green: {:?}", stars[i]);
    }
    for i in 3..6 {
        assert!(times(stars[i]) < 1.5, "{i} is no light of theirs and is green all the same: {:?}", stars[i]);
        assert_eq!(stars[i], stars[3]);
        assert_eq!(lit[i], lit[0], "by a lamp the mark counts");
    }
    // What the emission pass writes and what is read here are one.
    let by = "const KEEPS_COLOR_BY: f32 = 1024.0;";
    for (name, text) in [("present.wgsl", PRESENT), ("95-emission-pass.wgsl", EMISSION)] {
        assert!(text.contains(by), "{name} counts the mark otherwise");
    }
}
#[cfg(feature = "native")]
const PRESENT: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/present.wgsl"));
#[cfg(feature = "native")]
const EMISSION: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/95-emission-pass.wgsl"));

/// WHAT HAS A LAMP OF ITS OWN KEEPS ITS COLOUR (2026-12-23, renderer/eye_white.rs) on a real device: an eye used to amber street
/// light sees a page under it as nearly white and a green thing under it greener, but a white window eight times
/// as bright as that page is white, not blue; and an amber one that bright is the page's colour.
/// Seen red with the whole picture whitened: the window's blue twice its red.
#[cfg(feature = "native")]
#[test]
fn what_has_its_own_lamp_keeps_its_colour() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the window across the street");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let numbers = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads").white;
    let amber = glam::Vec3::new(1.0, 0.45, 0.08) * 0.1;
    let mut eye = super::super::exposure::white::White::default();
    eye.step(amber, 0.0, &numbers, true);
    let shown = eye.shown(&numbers, 1.0);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    present.set_seen(queue, Seen { white: shown, ..Seen::PLAIN });
    let leaf = amber * glam::Vec3::new(0.1, 0.5, 0.1);
    let light = [amber, leaf, glam::Vec3::splat(0.4), amber * 8.0, glam::Vec3::splat(0.02)];
    let scene = SceneTarget::new(device, &present, 5, 1);
    upload_f16(queue, &scene, &light.map(|c| c.extend(1.0).to_array()), 5, 1);
    let got = present_and_read(device, queue, &present, &scene, format);
    let seen = |i: usize| [0, 1, 2].map(|k| f32::from(got[i * 4 + k]));
    let want = |c: glam::Vec3| c.to_array().map(|v| super::super::tone_curve::tone_curve(v.max(0.0)) * 255.0);
    let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() <= 2.1);
    for (i, what) in [(0, "a page"), (1, "a leaf"), (3, "an amber window")] {
        assert!(near(seen(i), want(shown.to * light[i])), "{what}: {:?}, not {:?}", seen(i), want(shown.to * light[i]));
    }
    assert!(near(seen(2), want(light[2])), "a white window: {:?}, not {:?}", seen(2), want(light[2]));
    // Between the two it turns over a couple of doublings, so nothing has an edge of its own.
    let dim = seen(4);
    assert!(dim[2] >= want(light[4])[2] - 1.0 && dim[2] <= want(shown.to * light[4])[2] + 1.0, "{dim:?}");
}

/// A PAINTED ROOM ACROSS A DARK STREET (2026-12-25, renderer/eye_white.rs) on a real device: its red and its yellow wall are
/// red and yellow to an eye used to an amber night, though they hold next to no blue; the same walls out in that night are
/// seen by its light.
#[cfg(feature = "native")]
#[test]
fn a_painted_room_across_a_dark_street_keeps_its_paints() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the painted room across the street");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let numbers = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads").white;
    let night = glam::Vec3::new(1.0, 0.312, 0.033) * 1.0e-3;
    let mut eye = super::super::exposure::white::White::default();
    eye.step(night, 0.0, &numbers, true);
    let shown = eye.shown(&numbers, 1.0);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    present.set_seen(queue, Seen { white: shown, ..Seen::PLAIN });
    let (red, yellow) = (glam::Vec3::new(0.61, 0.071, 0.026), glam::Vec3::new(0.73, 0.40, 0.013));
    let room = glam::Vec3::new(1.0, 0.8, 0.55) * 0.8;
    let light = [red * room, yellow * room, red * night * 20.0, yellow * night * 20.0];
    let scene = SceneTarget::new(device, &present, 4, 1);
    upload_f16(queue, &scene, &light.map(|c| c.extend(1.0).to_array()), 4, 1);
    let got = present_and_read(device, queue, &present, &scene, format);
    let want = |c: glam::Vec3| c.to_array().map(|v| super::super::tone_curve::tone_curve(v.max(0.0)) * 255.0);
    for (i, what, want) in [
        (0, "the room's red wall", want(light[0])),
        (1, "its yellow wall", want(light[1])),
        (2, "a red wall in the night", want(shown.to * light[2])),
        (3, "a yellow one", want(shown.to * light[3])),
    ] {
        let seen = [0, 1, 2].map(|k| f32::from(got[i * 4 + k]));
        assert!((0..3).all(|k| (seen[k] - want[k]).abs() <= 2.1), "{what}: {seen:?}, not {want:?}");
    }
}

/// A LIT ROOM ACROSS A DARK STREET (2026-12-23, renderer/eye_own.rs) on a real device: its walls and its lamp are shown
/// one brighter than the other and in their own colour, where a camera set for the street makes them all white; the street itself is the same to the bit.
/// Seen red with `own_share` always one.
#[cfg(feature = "native")]
#[test]
fn a_lit_room_across_a_dark_street_is_no_white_hole() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the room across the street");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let used_to = 0.4;
    let exposure = look.exposure_for(used_to);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    let warm = glam::Vec3::new(1.0, 0.72, 0.42);
    let warm = warm / warm.dot(glam::Vec3::new(0.2126, 0.7152, 0.0722));
    // The ground, a pool of light four times as bright (exposure.ron's `own` begins at five here), then a room's floor, wall and
    // lampshade, in nits.
    let light = [0.4f32, 1.6, 12.0, 40.0, 160.0].map(|nits| warm * nits * exposure / super::super::exposure::curve::LUX_PER_UNIT);
    let scene = SceneTarget::new(device, &present, 5, 1);
    upload_f16(queue, &scene, &light.map(|c| c.extend(1.0).to_array()), 5, 1);
    let mut seen = |own: [f32; 4]| {
        present.set_seen(queue, Seen { own, ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, format);
        [0, 1, 2, 3, 4].map(|i| [0, 1, 2].map(|k| f32::from(got[i * 4 + k])))
    };
    let camera = seen([0.0; 4]);
    let [from, keeps] = look.own.told(exposure, used_to);
    let eye = seen([from, keeps, 0.0, 0.0]);
    assert_eq!(eye[..2], camera[..2], "the street is as it was");
    assert!(camera[4].iter().all(|&v| v > 250.0), "a camera's window is a white hole: {:?}", camera[4]);
    assert!(eye[2][1] + 8.0 < eye[3][1] && eye[3][1] + 8.0 < eye[4][1], "floor, wall and shade each brighter than the last: {eye:?}");
    for i in 2..4 {
        assert!(eye[i][0] > eye[i][2] * 1.2, "{i} keeps its warm colour: {:?}", eye[i]);
    }
}

/// A TINY VERY BRIGHT THING IS NOT PRINTED ROUND ITSELF (2026-12-26, present.wgsl `own_share`) on a real device: the Sun's disc is
/// smaller than the gaps between the twelve places each pixel looks at, and each look that met it drew a dark copy of it. A lit wall with such a
/// spot in its middle is the same shade all over.
#[cfg(feature = "native")]
#[test]
fn the_sun_has_no_dark_copies_round_it() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the Sun's copies");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let used_to = 0.4;
    let exposure = look.exposure_for(used_to);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // A wall of 12 nits, which that part of the eye closes down on, and a spot of 3 by 3 pixels ten thousand times as bright.
    let n = 256u32;
    let spot = |x: u32, y: u32| (127..130).contains(&x) && (127..130).contains(&y);
    let light: Vec<[f32; 4]> = (0..n * n)
        .map(|i| {
            let l = if spot(i % n, i / n) { 120_000.0 } else { 12.0 } * exposure / super::super::exposure::curve::LUX_PER_UNIT;
            [l, l, l, 1.0]
        })
        .collect();
    let scene = SceneTarget::new(device, &present, n, n);
    upload_f16(queue, &scene, &light, n, n);
    let [from, keeps] = look.own.told(exposure, used_to);
    present.set_seen(queue, Seen { own: [from, keeps, 0.0, 0.0], ..Seen::PLAIN });
    let got = present_and_read(device, queue, &present, &scene, format);
    let at = |x: u32, y: u32| got[((y * n + x) * 4 + 1) as usize];
    let wall = at(20, 20);
    assert!(wall > 40 && wall < 250, "the wall is shown at {wall}: neither black nor white, so a copy would be seen");
    let marked = (0..n * n).filter(|&i| !spot(i % n, i / n) && at(i % n, i / n).abs_diff(wall) > 1).count();
    assert_eq!(marked, 0, "{marked} pixels of an even wall are another shade");
}

/// A DARK ROOF OVER A SUNLIT SQUARE (2026-12-24, renderer/eye_own.rs) on a real device: by day its steel is shown well over
/// what a camera shows of it, a rib still darker than the plate beside it and no brighter at its edge than in its middle; the square beside it
/// and a black sky are the same to the bit. Seen red with `own_share` one for what is dark.
#[cfg(feature = "native")]
#[test]
fn a_dark_roof_over_a_sunlit_square_is_no_black_shape() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the roof over the square");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let used_to = 4000.0;
    let exposure = look.exposure_for(used_to);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // The roof over the upper half, plates of 320 nits with a rib of 160 every 16; the square under it; and stars at the right.
    let n = 128u32;
    let nits = |x: u32, y: u32| if x >= 112 { 0.5 } else if y >= 64 { 5400.0 } else if x % 16 < 4 { 160.0 } else { 320.0 };
    let light: Vec<[f32; 4]> = (0..n * n)
        .map(|i| {
            let l = nits(i % n, i / n) * exposure / super::super::exposure::curve::LUX_PER_UNIT;
            [l, l, l, if i % n >= 112 { 0.0 } else { 1.0 }]
        })
        .collect();
    let scene = SceneTarget::new(device, &present, n, n);
    upload_f16(queue, &scene, &light, n, n);
    let mut seen = |dark: [f32; 4]| {
        present.set_seen(queue, Seen { dark, ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, format);
        move |x: u32, y: u32| f32::from(got[((y * n + x) * 4 + 1) as usize])
    };
    let camera = seen([0.0; 4]);
    let eye = seen(look.own.dark.told(exposure, used_to));
    let (plate, rib) = (eye(56, 30), eye(50, 30));
    println!("plate {} -> {plate}, rib {} -> {rib}, at the edge {}", camera(56, 30), camera(50, 30), eye(56, 63));
    assert!(plate > camera(56, 30) * 1.4 && rib < plate * 0.8, "plate {plate} from {}, rib {rib}", camera(56, 30));
    assert!((eye(56, 63) - plate).abs() <= 3.0, "the roof's edge is {}, its middle {plate}", eye(56, 63));
    for y in 0..n {
        for x in (0..n).filter(|&x| x >= 112 || y >= 64) {
            assert_eq!(eye(x, y), camera(x, y), "the square, or the sky, at {x}, {y}");
        }
    }
}

/// A DARK NUMBER PAINTED ON A LIT WALL IS NOT PRINTED ROUND ITSELF (2027-01-01, present.wgsl `own_share`) on a real device: an even wall round it
/// is one shade all over, by day and under lamps, from a wall in the shade to one well lit. Seen in the game in a hall under the homes: a ring
/// of pale copies of an "18", worked out at up to 27 steps of 255.
#[cfg(feature = "native")]
#[test]
fn a_dark_number_has_no_pale_copies_round_it() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the number on the wall");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    let n = 256u32;
    let paint = |x: u32, y: u32| (124..131).contains(&x) && (100..150).contains(&y);
    for used_to in [4.0, 4000.0] {
        let exposure = look.exposure_for(used_to);
        let dark = look.own.dark.told(exposure, used_to);
        present.set_seen(queue, Seen { dark, ..Seen::PLAIN });
        for wall in [0.3f32, 0.6, 0.8, 1.0, 1.5, 2.0] {
            for darker in [1.5f32, 2.0, 5.0, 12.0] {
                let light: Vec<[f32; 4]> = (0..n * n)
                    .map(|i| {
                        let l = dark[0] * wall / if paint(i % n, i / n) { darker } else { 1.0 };
                        [l, l, l, 1.0]
                    })
                    .collect();
                let scene = SceneTarget::new(device, &present, n, n);
                upload_f16(queue, &scene, &light, n, n);
                let got = present_and_read(device, queue, &present, &scene, format);
                let at = |i: u32| got[(i * 4 + 1) as usize];
                let marked = (0..n * n).filter(|&i| !paint(i % n, i / n) && at(i).abs_diff(at(0)) > 1).count();
                assert_eq!(marked, 0, "used to {used_to} nits, a wall {wall} times where it begins, paint {darker} times darker");
            }
        }
    }
}

/// THE SEA HAS NO CIRCLE INSIDE EARTH'S EDGE (2026-12-26, present.wgsl `own_share`) on a real device: a sea a little darker than the
/// eye is used to is shown the same to the bit beside black space as far from it, and a shaded sea is still lifted right up to it.
/// Seen red with what is darker than the sea counted.
#[cfg(feature = "native")]
#[test]
fn the_sea_has_no_circle_inside_earths_edge() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the sea beside black space");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let used_to = 4000.0;
    let exposure = look.exposure_for(used_to);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // Space at the left, the sea at the right; what a place in the shade begins under is 1,000 nits here.
    let n = 128u32;
    let mut shown = |sea: f32, dark: [f32; 4]| {
        let light: Vec<[f32; 4]> = (0..n * n)
            .map(|i| {
                let l = if i % n < 40 { 0.0 } else { sea * exposure / super::super::exposure::curve::LUX_PER_UNIT };
                [l, l, l, if i % n < 40 { 0.0 } else { 1.0 }]
            })
            .collect();
        let scene = SceneTarget::new(device, &present, n, n);
        upload_f16(queue, &scene, &light, n, n);
        present.set_seen(queue, Seen { dark, ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, format);
        (40..n).map(|x| got[((64 * n + x) * 4 + 1) as usize]).collect::<Vec<u8>>()
    };
    let eye = look.own.dark.told(exposure, used_to);
    let sunlit = shown(2_000.0, eye);
    println!("beside space {}, far from it {}", sunlit[0], sunlit[60]);
    assert!(sunlit.iter().all(|&v| v == sunlit[60]), "a circle in the sea: {sunlit:?}");
    let (shade, camera) = (shown(600.0, eye), shown(600.0, [0.0; 4]));
    println!("shaded {} -> {}", camera[0], shade[0]);
    assert!(f32::from(shade[0]) > f32::from(camera[0]) * 1.15 && shade.iter().all(|&v| v.abs_diff(shade[60]) <= 2), "a shaded sea: {shade:?} from {}", camera[0]);
}

/// WHAT STANDS IN A LIT ROOM IS SEEN FROM THE STREET (2026-12-24, renderer/eye_own.rs) on a real device: behind a window two hundred
/// times as bright as the street, things four times apart are shown well over twice apart (1.4 times while each pixel
/// was held back by its own light: seen red), its edge is as bright as its middle, and the street right beside it is the same
/// to the bit.
#[cfg(feature = "native")]
#[test]
fn what_stands_in_a_lit_room_is_seen_from_the_street() {
    let Some(gpu) = device() else {
        println!("no GPU adapter; skipping the things in the room across the street");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let look = super::super::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let used_to = 0.4;
    let exposure = look.exposure_for(used_to);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    // A window from 32 to 96, its room a chessboard of squares of 4: 40 nits and 160.
    let n = 128u32;
    let inside = |v: u32| (32..96).contains(&v);
    let nits = |x: u32, y: u32| if !(inside(x) && inside(y)) { 0.4 } else if (x / 4 + y / 4) % 2 == 0 { 40.0 } else { 160.0 };
    let light: Vec<[f32; 4]> = (0..n * n)
        .map(|i| {
            let l = nits(i % n, i / n) * exposure / super::super::exposure::curve::LUX_PER_UNIT;
            [l, l, l, 1.0]
        })
        .collect();
    let scene = SceneTarget::new(device, &present, n, n);
    upload_f16(queue, &scene, &light, n, n);
    let mut seen = |own: [f32; 4]| {
        present.set_seen(queue, Seen { own, ..Seen::PLAIN });
        let got = present_and_read(device, queue, &present, &scene, format);
        move |x: u32, y: u32| super::super::tone_curve::tone_curve_inverse(f32::from(got[((y * n + x) * 4 + 1) as usize]) / 255.0)
    };
    let camera = seen([0.0; 4]);
    let [from, keeps] = look.own.told(exposure, used_to);
    let eye = seen([from, keeps, 0.0, 0.0]);
    // The mean of the squares of one kind between two columns, over the window's height.
    let mean = |a: u32, b: u32, bright: bool| {
        let all: Vec<f32> = (32..96).flat_map(|y| (a..b).map(move |x| (x, y))).filter(|&(x, y)| (nits(x, y) > 100.0) == bright).map(|(x, y)| eye(x, y)).collect();
        all.iter().sum::<f32>() / all.len() as f32
    };
    let (dark, bright) = (mean(56, 72, false), mean(56, 72, true));
    assert!(bright / dark > 2.5, "four times apart in the room, {} on the screen: {dark} and {bright}", bright / dark);
    let edge = mean(32, 40, false);
    assert!((edge / dark - 1.0).abs() < 0.25, "the window's edge is {edge}, its middle {dark}");
    for y in 0..n {
        for x in (0..32).chain(96..n) {
            assert_eq!(eye(x, y), camera(x, y), "the street at {x}, {y}");
        }
    }
}
