//! The flash limit of films, on made-up films. The judge counts flashes by itself, in blocks of its own.

use super::*;
use crate::renderer::flash_guard::FlashGuard;

const W: usize = 320;
const H: usize = 180;
type Film<'a> = &'a dyn Fn(f64, usize, usize) -> [u8; 3];

fn picture(film: Film, t: f64) -> Vec<u8> {
    (0..W * H).flat_map(|i| { let [r, g, b] = film(t, i % W, i / W); [r, g, b, 255] }).collect()
}

fn gray(v: u8) -> [u8; 3] {
    [v; 3]
}

/// The pictures as they came and as they are shown, each with its time: `seconds` of the film at 30 a second, with `may`
/// to ask.
fn play(film: Film, seconds: f64, may: &mut dyn FnMut(f64, Ask) -> Option<Yes>) -> Vec<(f64, Vec<u8>, Vec<u8>)> {
    let mut limit = FlashLimit::default();
    (0..(seconds * 30.0) as usize).map(|i| {
        let t = i as f64 / 30.0;
        let came = picture(film, t);
        let shown = limit.show_at(came.clone(), W as u32, H as u32, t, &mut |ask| may(t, ask));
        assert_eq!(limit.waits(), shown != came, "it waits exactly while it is shown darker");
        (t, came, shown)
    }).collect()
}

/// Alone on the screen.
fn alone(film: Film, seconds: f64) -> Vec<(f64, Vec<u8>, Vec<u8>)> {
    let mut guard = FlashGuard::new();
    play(film, seconds, &mut |t, ask| guard.answer(t, ask))
}

/// THE JUDGE: when at least a quarter of the picture, in blocks of 16 by 18 dots, came up by a tenth of white after it was
/// darker, within a tenth of a second; or turned to a saturated red.
fn flashes<'a>(shown: impl Iterator<Item = (f64, &'a Vec<u8>)>, red: bool) -> Vec<f64> {
    const BLOCKS: usize = (W / 16) * (H / 18);
    let light = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    // For each block the darkest since it was last bright, the brightest since, and when it came up last.
    let mut blocks = vec![(0.0_f32, 0.0_f32, false, f64::NEG_INFINITY); BLOCKS];
    let mut found = Vec::new();
    for (t, picture) in shown {
        for (n, b) in blocks.iter_mut().enumerate() {
            let (bx, by) = (n % (W / 16) * 16, n / (W / 16) * 18);
            let mut sum = [0.0_f32; 3];
            for i in (0..18).flat_map(|y| (0..16).map(move |x| ((by + y) * W + bx + x) * 4)) {
                for c in 0..3 {
                    sum[c] += light(f32::from(picture[i + c]) / 255.0) / 288.0;
                }
            }
            let [r, g, b2] = sum;
            // Red as a part of all: 1 when saturated, and so a step up of its own.
            let v = if red { if r > 0.035 && r >= 0.8 * (r + g + b2) { 1.0 } else { 0.0 } } else { 0.2126 * r + 0.7152 * g + 0.0722 * b2 };
            let (low, high, up, at) = b;
            if *up {
                *high = high.max(v);
                if v <= *high - 0.1 && v < 0.8 {
                    (*low, *up) = (v, false);
                }
            } else {
                *low = low.min(v);
                if v >= *low + 0.1 && *low < 0.8 {
                    (*high, *up, *at) = (v, true, t);
                }
            }
        }
        if blocks.iter().filter(|b| b.2 && t - b.3 < 0.1).count() * 4 >= BLOCKS {
            found.push(t);
            blocks.iter_mut().filter(|b| b.2).for_each(|b| b.3 = f64::NEG_INFINITY);
        }
    }
    found
}

fn worst_second(times: &[f64]) -> usize {
    times.iter().map(|t| times.iter().filter(|u| **u >= *t && **u < t + 1.0).count()).max().unwrap_or(0)
}

fn on_off(t: f64, times_a_second: f64) -> bool {
    (t * times_a_second + 1.0e-6).fract() < 0.5
}

/// NO FILM FLASHES MORE THAN ONCE IN A SECOND: black and white, two grays, half the picture, a quarter after another
/// quarter, bright things on a picture that never changes, all ten times a second; and three that change by steps: black,
/// gray and then white; light that comes up slowly, hardly far enough to count, and goes at once; and light that comes up
/// almost far enough, stays, and then goes a little farther. What is left of it still plays: it comes up about once a
/// second, and it is not black in between.
/// Seen red 2026-12-23: with no limit "black and white: 10 flashes in a second"; with a film taking both places, or with
/// what goes dark in the same picture not counted, "one quarter after another: 2 flashes in a second". On the website's twin,
/// with a point's last change taken by a third of a step: "by way of gray: 2 flashes in a second, 0.23, 0.53".
#[test]
fn a_film_that_flashes_is_held_to_one_a_second() {
    let encoded = |v: f64| (255.0 * (1.055 * v.powf(1.0 / 2.4) - 0.055)).round() as u8;
    let films: [(&str, Film); 8] = [
        ("black and white", &|t, _, _| gray(if on_off(t, 10.0) { 255 } else { 0 })),
        ("two grays", &|t, _, _| gray(if on_off(t, 7.5) { 230 } else { 160 })),
        ("half of it", &|t, x, _| gray(if x < W / 2 { 90 } else if on_off(t, 10.0) { 240 } else { 20 })),
        ("one quarter after another", &|t, x, y| {
            let turn = (t * 10.0 + 1.0e-6) as usize % 4;
            gray(if (x * 2 / W) + (y * 2 / H) * 2 == turn { 250 } else { 10 })
        }),
        ("from dim to bright", &|t, x, _| gray(if on_off(t, 6.0) { 40 + (x * 200 / W) as u8 } else { 0 })),
        ("by way of gray", &|t, _, _| gray([0, 75, 75, 75, 75, 75, 75, 255, 255][(t * 30.0 + 1.0e-6) as usize % 9])),
        ("a saw", &|t, _, _| gray(encoded(0.02 + 0.115 * (t * 3.3).fract()))),
        ("almost far enough, then a little", &|t, _, _| gray(encoded([0.0, 0.088, 0.088, 0.088, 0.088, 0.088, 0.088, 0.117][(t * 30.0 + 1.0e-6) as usize % 8]))),
    ];
    for (name, film) in films {
        let shown = alone(film, 6.0);
        let (came, held) = (flashes(shown.iter().map(|s| (s.0, &s.1)), false), flashes(shown.iter().map(|s| (s.0, &s.2)), false));
        assert!(worst_second(&came) > 3, "{name}: the judge sees the film flash, {came:?}");
        assert!(worst_second(&held) <= 1, "{name}: {} flashes in a second, {held:.2?}", worst_second(&held));
        assert!(held.len() >= 4, "{name}: it still comes up, {held:.2?}");
        let brightest = |from: f64| shown.iter().filter(|s| s.0 >= from && s.0 < from + 0.3).flat_map(|s| s.2.iter().step_by(4)).max().copied();
        assert!((0..19).all(|i| brightest(f64::from(i) * 0.3) > Some(60)), "{name}: never black for long");
    }
}

/// WHAT STANDS STILL IN IT DOES NOT FLICKER: beside a half that flashes ten times a second, a bright or a dim half that
/// never changes comes up no more than once a second either.
/// Seen red 2026-12-23 with a refused picture not held dim: "90 came up at [0.00, 0.17, 0.27, 0.37".
#[test]
fn what_stands_still_beside_a_flash_does_not_flicker() {
    for still in [200, 90] {
        let shown = alone(&|t, x, _| gray(if x < W / 2 { still } else if on_off(t, 10.0) { 250 } else { 5 }), 6.0);
        let mut was = 0;
        let ups: Vec<f64> = shown.iter().filter_map(|(t, _, s)| (s[0] > std::mem::replace(&mut was, s[0]).saturating_add(12)).then_some(*t)).collect();
        assert!(worst_second(&ups) <= 1 && ups.len() >= 4, "{still} came up at {ups:.2?}");
    }
}

/// RED THAT COMES AND GOES IS A FLASH however dark it is: too dark to count by its light, ten times a second. Held to one a
/// second as well, by taking its colour and not its light.
/// Seen red 2026-12-23 with red not looked at: "10 red flashes in a second".
#[test]
fn a_dark_red_that_flashes_is_held_too() {
    let film: Film = &|t, _, _| if on_off(t, 10.0) { [150, 0, 0] } else { [30, 30, 30] };
    let shown = alone(film, 6.0);
    let came = flashes(shown.iter().map(|s| (s.0, &s.1)), true);
    let held = flashes(shown.iter().map(|s| (s.0, &s.2)), true);
    assert!(flashes(shown.iter().map(|s| (s.0, &s.1)), false).is_empty() && worst_second(&came) > 3, "by its red alone: {came:.2?}");
    assert!(worst_second(&held) <= 1 && held.len() >= 4, "{} red flashes in a second, {held:.2?}", worst_second(&held));
    assert!(shown.iter().filter(|s| s.1[0] == 150).all(|s| s.2[0] > 45), "it is weaker, never gone");
}

/// WITH THE GAME'S OWN EFFECTS: two films that flash ten times a second and an effect that asks whenever it can are never
/// more than three flashes in a second together, and the effect keeps its place beside them.
/// Seen red 2026-12-23: with no limit "20 flashes in a second"; with films taking both places "effect []".
#[test]
fn films_and_effects_share_one_count() {
    let guard = std::cell::RefCell::new(FlashGuard::new());
    let mut effect = Vec::new();
    let films: [Film; 2] = [&|t, _, _| gray(if on_off(t, 10.0) { 255 } else { 0 }), &|t, x, _| gray(if on_off(t, 8.0) && x > 60 { 220 } else { 15 })];
    let mut limits = [FlashLimit::default(), FlashLimit::default()];
    let mut shown = [Vec::new(), Vec::new()];
    for i in 0..240 {
        let t = f64::from(i) / 30.0;
        for ((film, limit), shown) in films.iter().zip(&mut limits).zip(&mut shown) {
            shown.push((t, limit.show_at(picture(film, t), W as u32, H as u32, t, &mut |ask| guard.borrow_mut().answer(t, ask))));
        }
        // It goes off now and then, as effects do.
        if i % 17 == 0 && guard.borrow_mut().ask(t) {
            effect.push(t);
        }
    }
    let mut all: Vec<f64> = shown.iter().flat_map(|s| flashes(s.iter().map(|s| (s.0, &s.1)), false)).collect();
    assert!(all.len() >= 4 && effect.len() >= 4, "films {all:.2?}, effect {effect:.2?}");
    all.extend(&effect);
    assert!(worst_second(&all) <= 3, "{} flashes in a second: films and effect {all:.2?}", worst_second(&all));
}

/// AN ORDINARY FILM IS SHOWN AS IT IS, to the dot: cuts from dark to light and back every 0.6 seconds, a sunrise, a pan
/// over leaves, a small lamp that blinks, coarse grain, and what only goes by: our own demo clip's red bar, a white one
/// that is as wide and goes five times as fast, walls, light and red, that slide over half of the picture, and narrow lights
/// that blink before a dark gray, a sixth of the picture in all.
/// Seen red 2026-12-23 with a step of a hundredth of white: "a pan over leaves: darker at [0.13, 0.17, 0.20". And with
/// every point counted that is not as black as before the film: "a wall that slides by: darker at [0.90, 0.93, 0.97".
/// And with all of a field counted, not its points that changed: "narrow lights: darker at [0.20, 0.23, 0.27".
#[test]
fn an_ordinary_film_is_not_touched() {
    fn noise(x: usize, y: usize, z: usize) -> u8 {
        let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ (z as u32).wrapping_mul(2_147_483_647);
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        (n >> 24) as u8
    }
    let bar = |t: f64, x: usize, wide: f64, fast: f64| (0.0..wide).contains(&(x as f64 - (t * fast) % (W as f64 + wide) + wide));
    let films: [(&str, Film); 10] = [
        ("a red bar", &|t, x, _| if bar(t, x, 40.0, 140.0) { [220, 20, 20] } else { [40; 3] }),
        ("a quick white bar", &|t, x, _| gray(if bar(t, x, 40.0, 700.0) { 235 } else { 40 })),
        ("a wall that slides by", &|t, x, _| gray(if bar(t, x, 160.0, 250.0) { 210 } else { 40 })),
        ("a red wall that slides by", &|t, x, _| if bar(t, x, 160.0, 250.0) { [200, 0, 0] } else { [40; 3] }),
        ("cuts", &|t, x, _| gray(if (t / 0.6 + 1.0e-6) as usize % 2 == 0 { 25 } else { 120 + (x * 100 / W) as u8 })),
        ("a sunrise", &|t, _, y| gray((t / 5.0 * (155 + y * 100 / H) as f64) as u8)),
        ("a pan over leaves", &|t, x, y| gray(30 + noise((x + (t * 200.0) as usize) / 3, y / 3, 0) / 2)),
        ("a small lamp", &|t, x, y| gray(if x < W / 3 && y < H / 3 && on_off(t, 5.0) { 255 } else { 60 })),
        ("grain", &|t, x, y| gray(90 + noise(x / 2, y / 2, (t * 30.0) as usize) / 4)),
        ("narrow lights", &|t, x, y| gray(if !on_off(t, 5.0) { 0 } else if x % 20 < 7 && y < 80 { 255 } else { 40 })),
    ];
    for (name, film) in films {
        let shown = alone(film, 5.0);
        let touched: Vec<f64> = shown.iter().filter(|s| s.1 != s.2).map(|s| s.0).collect();
        assert!(touched.is_empty(), "{name}: darker at {touched:.2?}");
    }
}

/// A PICTURE THAT WAITED COMES UP BY ITSELF, as it came, when no other follows it (a film paused on it).
/// Seen red 2026-12-23 with no limit: it came as bright as it is.
#[test]
fn a_paused_picture_comes_up_when_it_may() {
    let mut guard = FlashGuard::new();
    let mut limit = FlashLimit::default();
    let mut show = |v: u8, t: f64| {
        let shown = limit.show_at(vec![v; W * H * 4], W as u32, H as u32, t, &mut |ask| guard.answer(t, ask));
        shown[0]
    };
    assert_eq!((show(255, 0.0), show(0, 0.1)), (255, 0));
    let dim = show(255, 0.2);
    assert!(dim > 60 && dim < 100, "{dim}");
    let mut again = |t: f64| limit.show_again_at(t, &mut |ask| guard.answer(t, ask));
    assert_eq!(again(0.5), None);
    assert_eq!(again(1.3), Some((vec![255; W * H * 4], W as u32, H as u32)));
    assert_eq!(again(1.4), None, "nothing waits any more");
}

/// WHAT THE LIVE VIEWER HANDS OUT HAS PASSED IT: a white picture while two flashes count already is darker, and comes as it
/// is a little later though the stream sends no other.
/// Seen red 2026-12-23 with the viewer passing it by: "[255, 255, 255, 255]".
#[test]
fn a_picture_that_would_flash_waits_in_the_live_viewer() {
    use crate::net::live_viewer::LiveViewer;
    // Nobody listens there: its thread ends, and the pictures are put in by hand.
    let viewer = LiveViewer::start("http://127.0.0.1:9", "nobody", for_live());
    while flash_guard::may_flash(false) {}
    *viewer.shared().latest.lock().unwrap() = Some(DecodedFrame { width: 64, height: 36, rgba: vec![255; 64 * 36 * 4] });
    let first = viewer.take_latest().expect("a picture");
    assert!(first.rgba[0] < 100 && first.rgba[3] == 255, "{:?}", &first.rgba[..4]);
    let started = Instant::now();
    let again = loop {
        if let Some(f) = viewer.take_latest() {
            break f;
        }
        assert!(started.elapsed().as_secs() < 20, "it never came up");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!((again.width, again.height, again.rgba[0]), (64, 36, 255));
    assert!(viewer.take_latest().is_none());
}

/// A WHOLE PICTURE IS PAINTED AS EACH OF ITS DOTS IS SHOWN, of whatever size, and what was in that room before is gone.
/// Seen red 2026-12-23 with how solid it is made darker too: "1 dots, Shown { light: 0, color: 256 }".
#[test]
fn a_picture_is_painted_as_its_dots_are_shown() {
    for dots in [1, 3, 4, 7, 5000] {
        let came: Vec<u8> = (0..dots * 4).map(|i| (i * 37 % 256) as u8).collect();
        for shown in [Shown { light: 0, color: 256 }, Shown { light: 77, color: 256 }, Shown { light: 255, color: 256 }, Shown { light: 256, color: WEAK }, Shown { light: 77, color: WEAK }] {
            let mut into = vec![9; 20_004];
            shown.paint(&came, &mut into);
            let right: Vec<u8> = came.chunks(4).flat_map(|d| { let [r, g, b] = shown.of([d[0], d[1], d[2]]); [r, g, b, d[3]] }).collect();
            assert!(into == right, "{dots} dots, {shown:?}");
        }
    }
}

/// What it costs, on this computer: `just test-lib` does not run it; ask for it by name.
#[test]
#[ignore]
fn how_long_it_takes() {
    let (w, h) = (1920_u32, 1080_u32);
    let mut limit = FlashLimit::default();
    for (name, bright) in [("a picture as it is", [0_u8; 4]), ("a picture that is shown darker", [255; 4]), ("a red one in weak colours", [255, 0, 0, 255])] {
        // Every other one is black, and they come thirty times a second, as in a film. On a busy computer the best says more.
        let mut took: Vec<f64> = (0..120).filter_map(|i| {
            let rgba = if i % 2 == 0 { bright } else { [0; 4] }.repeat((w * h) as usize);
            let began = Instant::now();
            let shown = limit.show_at(rgba, w, h, f64::from(i) / 30.0, &mut |_| None);
            let ms = began.elapsed().as_secs_f64() * 1000.0;
            std::hint::black_box(shown);
            (i % 2 == 0).then_some(ms)
        }).collect();
        took.sort_by(f64::total_cmp);
        eprintln!("{name}: {:.2} ms at best, {:.2} the middle one", took[0], took[30]);
    }
}
