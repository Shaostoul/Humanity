// Child of gui/widgets/icons/pictures.rs (#[path]): the icons' files, data/gui/icons/<name>.svg, drawn
// as the app draws them (2026-12-22). Each was seen red once; what it saw is at the test.

use super::*;
use crate::gui::theme::icon_look::IconLook;

/// How much of a drawing is inked: its alpha summed, as a share of the square.
fn inked(image: &egui::ColorImage) -> f32 {
    image.pixels().iter().map(|p| p.a() as f32 / 255.0).sum::<f32>() / image.pixels().len() as f32
}

/// EVERY FILE IS A PICTURE AT EVERY SIZE THE APP SHOWS IT: it reads, it draws something, it leaves its
/// square's edge free (a line running off the square would be cut), and it is not a filled square. It
/// found two on its first runs (2026-12-23), drawn again since: "door: a line runs off its square's edge",
/// then the same of tasklist.
#[test]
fn every_file_draws_inside_its_square() {
    let names = names();
    assert!(names.len() >= 100, "data/{FOLDER} holds the icons: {}", names.len());
    for name in names.iter().filter(|n| !is_picture(n)) {
        let svg = read(name).unwrap_or_else(|| panic!("{name} is read by its name (small letters, digits and hyphens)"));
        for px in [18, 20, 25, 48, 96] {
            let (image, _) = draw(&svg, px, &IconLook::default()).unwrap_or_else(|e| panic!("{name} at {px}: {e}"));
            assert_eq!(image.resolution(), [px as usize; 2], "{name}");
            let share = inked(&image);
            assert!((0.02..0.6).contains(&share), "{name} at {px}: {:.1}% of its square is inked", share * 100.0);
            if px == 96 {
                let last = px as usize - 1;
                let cut = (0..=last).any(|i| [(i, 0), (i, last), (0, i), (last, i)].iter().any(|&(x, y)| image[(x, y)].a() > 128));
                assert!(!cut, "{name}: a line runs off its square's edge");
            }
        }
    }
}

/// EVERY PAGE'S ICON HAS ITS FILE, AND THE APP'S OWN DRAWING FOR WHEN THERE IS NONE: each name the menu
/// file gives an icon by is a file here, and one `icons::painted` can draw too, so an exe without its
/// data folder still has its menu. The brand H is letters, not a file. Seen red 2026-12-23 with one file
/// taken away: "data/gui/icons/mappin.svg is there".
#[test]
fn every_icon_the_menu_names_is_a_file_here() {
    let menu = crate::gui::navigation::menu();
    let mut wanted: Vec<String> = menu.realms.iter().map(|r| r.icon.clone()).collect();
    for r in &menu.realms {
        for b in r.groups.iter().flat_map(|g| &g.items) {
            wanted.push(b.icon.clone());
            wanted.extend(b.parts.iter().map(|p| p.icon.clone()));
        }
    }
    assert!(wanted.len() > 30, "the menu was read: {} icons", wanted.len());
    for name in wanted.iter().filter(|n| *n != "humanity") {
        assert!(has(name), "data/{FOLDER}/{name}.svg is there");
        assert!(super::super::painted(name).is_some(), "{name}: the app has a drawing of its own to stand in");
    }
}

/// A PICTURE CAN BE AN ICON (Life's, the sunflower ship, and Play's, the helmet's seal): its file is small, it is cut round with nothing in its
/// corners, keeps its own colours whatever ink is asked for, and one that is not square is cut to its middle.
#[test]
fn a_picture_is_shown_round_in_its_own_colours() {
    let life = crate::gui::navigation::menu().realms.iter().find(|r| r.id == "life").expect("Life").icon.clone();
    assert!(is_picture(&life) && !is_picture("home"), "{life} is a picture and home a drawing");
    let bytes = std::fs::read(file(&life)).expect("its file");
    assert!(bytes.len() < 40_000, "{} bytes", bytes.len());
    let image = round_picture(&bytes, 56).expect("a picture");
    assert_eq!(image.resolution(), [56, 56]);
    assert!([(0, 0), (55, 0), (0, 55), (55, 55)].iter().all(|&p| image[p].a() == 0), "its corners are empty");
    let yellow = image.pixels().iter().filter(|p| p.r() > 150 && p.g() > 90 && p.b() < 110).count();
    assert!(yellow > 56 * 56 / 8, "its petals are yellow: {yellow} of {}", 56 * 56);

    // Play's, at a corner's own 28 pixels: its orange ring, and the helmet's white lines whole and not a grey blur.
    let play = crate::gui::navigation::menu().realms.iter().find(|r| r.id == "play").expect("Play").icon.clone();
    assert!(is_picture(&play), "{play} is a picture");
    let bytes = std::fs::read(file(&play)).expect("its file");
    assert!(bytes.len() < 40_000, "{} bytes", bytes.len());
    let image = round_picture(&bytes, 28).expect("a picture");
    let count = |is: &dyn Fn(&Color32) -> bool| image.pixels().iter().filter(|p| is(p)).count();
    let orange = count(&|p| p.r() > 150 && (60..160).contains(&p.g()) && p.b() < 60);
    let white = count(&|p| p.r() > 200 && p.g() > 200 && p.b() > 200);
    assert!(orange >= 40 && white >= 60, "an orange ring of {orange} pixels, {white} white ones");

    // Three wide: red, green, red. The middle is what shows.
    let wide = image::RgbaImage::from_fn(90, 30, |x, _| image::Rgba(if (30..60).contains(&x) { [0, 255, 0, 255] } else { [255, 0, 0, 255] }));
    let mut png = std::io::Cursor::new(Vec::new());
    wide.write_to(&mut png, image::ImageFormat::Png).expect("a PNG");
    let image = round_picture(png.get_ref(), 20).expect("a picture");
    assert_eq!((image[(10, 10)], image[(1, 10)].r()), (Color32::GREEN, 0), "cut to its middle");
    assert!(round_picture(b"no picture", 20).is_err());
}

/// AN ICON IS DRAWN FROM ITS FILE, SHARP AND IN THE THEME'S COLOUR: one picture on whole screen pixels
/// at any scale of the window, as many pixels as it takes, tinted; a file with colours of its own keeps
/// them; and a name with no file paints nothing and says so. Seen red 2026-12-23 with the rounding off:
/// "at 1: on whole pixels: [[10.3 7.7] - [30.3 27.7]]".
#[test]
fn an_icon_is_drawn_from_its_file_on_whole_pixels() {
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        let ctx = crate::gui::headless::context();
        ctx.set_pixels_per_point(scale);
        let ink = Color32::from_rgb(255, 170, 187); // theme-exempt: a test's ink, never on screen
        let square = Rect::from_min_size(Pos2::new(10.3, 7.7), Vec2::splat(20.0));
        let mut drawn = Vec::new();
        for _ in 0..2 {
            let mut said = (false, true);
            let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
                let p = ctx.layer_painter(egui::LayerId::background());
                said = (paint(&p, square, ink, "settings"), paint(&p, square, ink, "no-such-icon"));
                paint(&p, square, ink, "dot-green");
            });
            assert_eq!(said, (true, false), "the cog has a file, the other has none");
            drawn = out
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Mesh(m) => Some((m.calc_bounds(), m.vertices[0].color)),
                    _ => None,
                })
                .collect();
        }
        assert_eq!(drawn.len(), 2, "at {scale}: the cog and the dot, a picture each");
        let (at, colour) = drawn[0];
        assert_eq!(colour, ink, "at {scale}: tinted");
        assert_eq!(drawn[1].1, Color32::from_white_alpha(255), "at {scale}: the green dot keeps its green"); // theme-exempt: no tint
        for v in [at.left(), at.top(), at.width(), at.height()] {
            assert!((v * scale - (v * scale).round()).abs() < 0.01, "at {scale}: on whole pixels: {at:?}");
        }
        assert!((at.width() - 20.0).abs() <= 0.5 / scale && (at.center() - square.center()).length() <= 1.0 / scale, "at {scale}: in the square asked for: {at:?}");
    }
}

/// A SMALL ICON'S LINES STAY PLAIN: at 12 pixels its lines are drawn thicker for its size than at 48, so
/// they do not thin to a grey haze; at 48 they are the file's own. Seen red 2026-12-23 with no thinnest
/// line: "more ink for its size when small: 0.088, at 48 0.086".
#[test]
fn a_small_icon_is_drawn_with_heavier_lines() {
    let plus = read("plus").expect("the plus");
    let solid = |px: u32| draw(&plus, px, &IconLook::default()).expect("it draws").0.pixels().iter().map(|p| p.a()).max().unwrap_or(0);
    assert!(solid(12) >= 150, "at 12 pixels its darkest pixel is {} of 255", solid(12));
    let thick = |px: u32| inked(&draw(&plus, px, &IconLook::default()).expect("it draws").0);
    assert!(thick(12) > thick(48) * 1.3, "more ink for its size when small: {:.3}, at 48 {:.3}", thick(12), thick(48));
}

/// KEPT WHILE ITS FILE IS THE SAME, DRAWN AGAIN WHEN THE FOLDER CHANGES OR WITH REUSE OFF (CLAUDE.md, the
/// reuse rule). Seen red 2026-12-23 with every drawing kept for good: "after a save: drawn again".
#[test]
fn a_drawing_is_kept_until_the_folder_changes() {
    let ctx = crate::gui::headless::context();
    let drawings = Drawings::default();
    let id = |reuse: bool| drawings.picture(&ctx, "settings", 20, &look::looks(&ctx), reuse).expect("the cog").texture.id();
    let first = id(true);
    assert_eq!(id(true), first, "asked for again: the same drawing");
    let fresh = id(false);
    assert_ne!(fresh, first, "with reuse off: drawn again");
    // Another version than it was drawn at, as after a save in the folder. (The version itself is left
    // alone: it is the whole program's, and other tests are drawing.)
    for k in drawings.0.lock().unwrap_or_else(|e| e.into_inner()).values_mut() {
        k.version.0 = k.version.0.wrapping_sub(1);
    }
    let saved = id(true);
    assert_ne!(saved, fresh, "after a save: drawn again");
    look::set(&ctx, &IconLook { border: 3.0, ..Default::default() }, &Default::default());
    assert_ne!(id(true), saved, "with another look: drawn again");
}

/// A BORDER IS PAINTED UNDER THE ICON, PAST ITS SQUARE, IN ITS OWN COLOUR: two pictures, the first wider by
/// the border on every side and untinted, the second the icon where it always was, in the ink asked for.
#[test]
fn a_border_goes_under_the_icon_and_past_its_square() {
    let ctx = crate::gui::headless::context();
    look::set(&ctx, &IconLook { border: 3.0, ..Default::default() }, &Default::default());
    let ink = Color32::from_rgb(255, 170, 187); // theme-exempt: a test's ink, never on screen
    let square = Rect::from_min_size(Pos2::new(40.0, 40.0), Vec2::splat(20.0));
    let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
        assert!(paint(&ctx.layer_painter(egui::LayerId::background()), square, ink, "settings"));
    });
    let drawn: Vec<(Rect, Color32)> = out.shapes.iter().filter_map(|c| match &c.shape {
        egui::Shape::Mesh(m) => Some((m.calc_bounds(), m.vertices[0].color)),
        _ => None,
    }).collect();
    assert_eq!(drawn.len(), 2, "the border and the icon");
    assert_eq!(drawn[1], (square, ink), "the icon, where it always was");
    let (under, tint) = drawn[0];
    assert_eq!(tint, Color32::WHITE, "the border keeps its own colour"); // theme-exempt: no tint
    assert!(under.contains_rect(square.expand(3.0)) && under.center() == square.center(), "past the icon on every side: {under:?}");
}
