//! Tests for the picture on an HDR display (hdr_display.rs): what the file and Windows' word turn into, the curve above
//! white, and both pictures on a real graphics card.

use super::*;
use crate::renderer::atmo_luts::f32_to_f16_bits;
use crate::renderer::tone_curve::tone_curve;

const SHIPPED: &str = humanity_core::embedded_data::LIGHTING_HDR_DISPLAY_RON;
const AUTO: Choice = Choice { on: true, from_display: true, peak: 900.0, white: 150.0 };
const GOOD: Told = Told { hdr: Some(true), peak: Some(1000.0), white: Some(200.0) };

/// The number a constant of present.wgsl has.
fn number(name: &str) -> f32 {
    let src = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/present.wgsl"));
    let at = src.find(&format!("const {name}: f32 = ")).unwrap_or_else(|| panic!("present.wgsl lost {name}"));
    src[at..].split(['=', ';']).nth(1).and_then(|v| v.trim().parse().ok()).expect("a number")
}

/// present.wgsl's `shown_on`, one channel.
fn shown_on(light: f32, peak: f32) -> f32 {
    let (from, shown, rise) = (number("BRIGHT_FROM"), number("BRIGHT_SHOWN"), number("BRIGHT_RISE"));
    if light <= from || peak <= 1.0 {
        return tone_curve(light);
    }
    let (room, up) = (peak - shown, (light - from) * rise);
    shown + up * room / (up + room)
}

#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    let l = parse(SHIPPED).expect("the shipped file");
    assert!(l.least_room >= 1.0);
    assert!(parse(&SHIPPED.replace("least_room: 1.2", "least_room: 0.5")).unwrap_err().contains("least_room"));
    assert!(parse(&SHIPPED.replace("(80.0, 500.0)", "(500.0, 80.0)")).unwrap_err().contains("lower number"));
    assert!(parse(&SHIPPED.replace("unknown_white: 200.0", "unknown_white: 5.0")).unwrap_err().contains("unknown"));
}

/// Only a display that is in HDR, says so and has room above white gets a picture of its own.
#[test]
fn an_ordinary_display_keeps_the_ordinary_picture() {
    let l = parse(SHIPPED).unwrap();
    assert_eq!(aim(AUTO, GOOD, &l), Some(Aim { peak: 1000.0, white: 200.0 }));
    assert_eq!(aim(Choice { on: false, ..AUTO }, GOOD, &l), None, "switched off");
    assert_eq!(aim(AUTO, Told { hdr: Some(false), ..GOOD }, &l), None, "standard range, whatever its peak");
    assert_eq!(aim(AUTO, Told::default(), &l), None, "nobody said");
    assert_eq!(aim(AUTO, Told { white: Some(900.0), ..GOOD }, &l), None, "white is nearly the brightest there is");
    assert_eq!(aim(AUTO, Told { peak: None, white: None, ..GOOD }, &l), Some(Aim { peak: l.unknown_peak, white: l.unknown_white }));
    assert_eq!(aim(Choice { from_display: false, ..AUTO }, GOOD, &l), Some(Aim { peak: 900.0, white: 150.0 }), "the person's own numbers");
    // Windows' own answer, as wgpu gives it.
    let said = wgpu::DisplayHdrInfo {
        luminance: Some(wgpu::DisplayLuminance { max_nits: Some(1000.0), sdr_white_nits: Some(200.0), ..Default::default() }),
        coarse: Some(wgpu::DisplayCoarseRange { high_dynamic_range: Some(true), gamut: None }),
        ..Default::default()
    };
    assert_eq!(Told::from(said), GOOD);
    assert_eq!(Aim::parse("1000:200"), Some(Aim { peak: 1000.0, white: 200.0 }));
    assert_eq!((Aim::parse("auto"), Aim::parse("100:200")), (None, None));
}

/// Up to white paper in the Sun the curve is the one everybody sees; from there it goes on without a corner, never
/// falls, and never passes the display's brightest.
#[test]
fn above_white_paper_the_curve_goes_on_rising() {
    let (from, shown, rise) = (number("BRIGHT_FROM"), number("BRIGHT_SHOWN"), number("BRIGHT_RISE"));
    assert!((tone_curve(from) - shown).abs() < 1.0e-5, "the curve shows {} at {from}", tone_curve(from));
    let slope = (tone_curve(from + 0.001) - tone_curve(from - 0.001)) / 0.002;
    assert!((slope - rise).abs() < 1.0e-3, "it rises by {slope} there");
    for peak in [1.5, 5.0, 20.0] {
        let mut last = 0.0;
        for i in 0..6000 {
            let light = 1.0e-3 * 1.003f32.powi(i);
            let v = shown_on(light, peak);
            assert!(v >= last && v <= peak, "light {light} shows {v} of {peak}, {last} before it");
            last = v;
        }
        assert!(last > 0.98 * peak, "the brightest light shows {last} of {peak}");
    }
    // A lamp ten times as bright as paper is twice as bright as white on a display of 1,000 nits over 200.
    assert!((2.0..2.6).contains(&shown_on(8.0, 5.0)), "{}", shown_on(8.0, 5.0));
}

const SIZE: (u32, u32) = (8, 4);

fn half(h: u16) -> f32 {
    let (exp, man) = (((h >> 10) & 0x1f) as i32, (h & 0x3ff) as f32);
    let v = if exp == 0 { man * 2f32.powi(-24) } else { (1.0 + man / 1024.0) * 2f32.powi(exp - 15) };
    if h & 0x8000 == 0 { v } else { -v }
}

fn write(queue: &wgpu::Queue, texture: &wgpu::Texture, bytes: &[u8], pixel: u32) {
    queue.write_texture(
        texture.as_image_copy(),
        bytes,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE.0 * pixel), rows_per_image: Some(SIZE.1) },
        wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
    );
}

fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, pixel: u32) -> Vec<Vec<u8>> {
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(256 * SIZE.1), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None } },
        texture.size(),
    );
    queue.submit([encoder.finish()]);
    out.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("polled");
    let data = out.slice(..).get_mapped_range().expect("mapped").to_vec();
    (0..SIZE.0 * SIZE.1).map(|i| ((i / SIZE.0) * 256 + (i % SIZE.0) * pixel) as usize).map(|at| data[at..at + pixel as usize].to_vec()).collect()
}

/// The real passes: a row of ever brighter lights with a see-through menu over the right half, on a display of 1,000
/// nits over a white of 200, and the ordinary picture beside it.
#[test]
fn both_pictures_have_the_world_and_the_menus() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("hdr display test")) else {
        println!("no graphics card: skipped");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let format = wgpu::TextureFormat::Bgra8UnormSrgb;
    let mut present = PresentPass::new(device, format);
    present.set_dither(queue, false);
    let scene = SceneTarget::new(device, &present, SIZE.0, SIZE.1);
    let aim = Aim { peak: 1000.0, white: 200.0 };
    let live = Live::new(device, &present, aim, SIZE);
    let lights = [0.0, 0.05, 0.2, 0.8, 0.0, 0.2, 2.0, 50.0];
    let row: Vec<u8> = lights.iter().flat_map(|l| [*l, *l * 0.5, 0.0, 1.0]).flat_map(|v| f32_to_f16_bits(v).to_le_bytes()).collect();
    write(queue, &scene.texture, &row.repeat(SIZE.1 as usize), 8);
    let screen = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screen"),
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SCREEN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let screen_view = screen.create_view(&Default::default());

    // The menus: nothing on the left, half-covering white in columns 4 to 6, whole white in column 7. Their colours are
    // already multiplied by their cover, and 188 is the code of half in sRGB.
    let mut encoder = device.create_command_encoder(&Default::default());
    present.encode(&mut encoder, &scene, &live.picture.view, None);
    live.encode_world(&mut encoder, &scene, &screen_view, None);
    drop(begin(&mut encoder, "menus", &live.menus.view, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), None));
    queue.submit([encoder.finish()]);
    let (world_screen, world_picture) = (read(device, queue, &screen, 8), read(device, queue, &live.picture.texture, 4));
    let lay = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("menu"),
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let menu: Vec<u8> = (0..8).flat_map(|x| match x { 0..=3 => [0u8; 4], 7 => [255; 4], _ => [188, 188, 188, 128] }).collect();
    write(queue, &lay, &menu.repeat(SIZE.1 as usize), 4);
    let lay_view = lay.create_view(&Default::default());
    let group = |white: &wgpu::Buffer| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("menu"),
            layout: &live.lay_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&lay_view) },
                wgpu::BindGroupEntry { binding: 1, resource: white.as_entire_binding() },
            ],
        })
    };
    // The menus' own picture is drawn by the interface; here it is filled by laying the picture above on it.
    let from_menu = group(&live.plain);
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = begin(&mut encoder, "menus", &live.menus.view, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), None);
        pass.set_pipeline(&live.lay_picture);
        pass.set_bind_group(0, &from_menu, &[]);
        pass.draw(0..3, 0..1);
    }
    live.encode_menus(&mut encoder, &screen_view, true, None);
    queue.submit([encoder.finish()]);
    let (screen_after, picture_after) = (read(device, queue, &screen, 8), read(device, queue, &live.picture.texture, 4));

    let light = |p: &[u8], c: usize| half(u16::from_le_bytes([p[c * 2], p[c * 2 + 1]]));
    let decode = |code: u8| {
        let e = f32::from(code) / 255.0;
        if e <= 0.04045 { e / 12.92 } else { ((e + 0.055) / 1.055).powf(2.4) }
    };
    let white = 200.0 / 80.0;
    for (x, l) in lights.iter().enumerate() {
        // The world alone: the display's red is the curve above white, the picture's (blue first) is the tone curve.
        let want = shown_on(*l, 5.0) * white;
        let got = light(&world_screen[x], 0);
        assert!((got - want).abs() < 0.004 * want.max(0.25), "light {l}: the display got {got}, not {want}");
        let got = decode(world_picture[x][2]);
        assert!((got - tone_curve(*l)).abs() < 0.006, "light {l}: the ordinary picture got {got}");
        // Under the menu.
        let (cover, menu) = match x { 0..=3 => (0.0, 0.0), 7 => (1.0, 1.0), _ => (128.0 / 255.0, decode(188)) };
        let want = (shown_on(*l, 5.0) * (1.0 - cover) + menu) * white;
        let got = light(&screen_after[x], 0);
        assert!((got - want).abs() < 0.01 * want.max(0.25), "light {l} under the menu: the display got {got}, not {want}");
        let want = tone_curve(*l) * (1.0 - cover) + menu;
        let got = decode(picture_after[x][2]);
        assert!((got - want).abs() < 0.012, "light {l} under the menu: the ordinary picture got {got}, not {want}");
    }
    // The menus' white is the display's white, not its brightest, and a light outshines it.
    assert!((light(&screen_after[7], 0) - white).abs() < 0.01);
    assert!(light(&world_screen[7], 0) > 3.0 * white, "a lamp shows {} where white is {white}", light(&world_screen[7], 0));

    // A frame a page covers: the ordinary picture, whole, whatever was on the display before.
    let mut encoder = device.create_command_encoder(&Default::default());
    live.encode_menus(&mut encoder, &screen_view, false, None);
    queue.submit([encoder.finish()]);
    let page = read(device, queue, &screen, 8);
    for x in 0..8 {
        let (got, want) = (light(&page[x], 0), decode(picture_after[x][2]) * white);
        assert!((got - want).abs() < 0.004 * want.max(0.25), "column {x} of a page: {got}, not {want}");
    }
}

/// The line round what can be used is drawn before the menus and stays under them. Seen red 2026-12-23 with a clean
/// picture for each.
#[test]
fn the_menus_picture_is_cleaned_once_a_frame() {
    let hdr = HdrDisplay::default();
    assert!(matches!(hdr.menus_load(), wgpu::LoadOp::Clear(_)));
    assert!(matches!(hdr.menus_load(), wgpu::LoadOp::Load));
    hdr.menus_begun.set(false);
    assert!(matches!(hdr.menus_load(), wgpu::LoadOp::Clear(_)));
}
