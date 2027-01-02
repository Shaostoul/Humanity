//! What lies behind the pages, as a frame hands it to the painter.

use super::*;
use egui::{pos2, vec2, FullOutput};

const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1000.0, 600.0));
const LEFT: f32 = 300.0;
const CARD: Rect = Rect::from_min_max(pos2(400.0, 100.0), pos2(600.0, 200.0));

fn themed(change: impl Fn(&mut Theme)) -> Theme {
    let mut theme = Theme::as_shipped().clone();
    theme.ground = GroundLook::default(); // plain, and each test lays its own (the app is shipped with our galaxy)
    // The box and the panels in colours of their own, so each is known by its fill.
    (theme.bg_panel, theme.bg_sidebar, theme.bg_card) = ((0.0, 0.0, 0.2, 1.0), (0.0, 0.2, 0.0, 1.0), (0.3, 0.0, 0.0, 1.0));
    change(&mut theme);
    theme
}

/// Two panels side by side, a box with words on the right one, and a popup over both.
fn frame(ctx: &egui::Context, theme: &Theme) -> FullOutput {
    theme.apply_to_egui(ctx);
    let pass = || {
        ctx.run_pass(egui::RawInput { screen_rect: Some(SCREEN), ..Default::default() }, |ctx| {
            ctx.root_ui(|root| {
                egui::Panel::left("left").exact_size(LEFT).resizable(false).show_separator_line(false).frame(egui::Frame::NONE.fill(theme.bg_sidebar())).show(root, |ui| {
                    ui.label("aside");
                });
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel())).show(root, |ui| {
                    ui.painter().rect_filled(CARD, 4.0, theme.bg_card());
                    ui.painter().text(CARD.center(), egui::Align2::CENTER_CENTER, "words", egui::FontId::proportional(14.0), theme.text_primary());
                });
            });
            // At its full strength from the start: a popup fades in over its first frames, and two are drawn here.
            egui::Area::new(egui::Id::unique("popup")).order(egui::Order::Foreground).fade_in(false).fixed_pos(pos2(700.0, 300.0)).show(ctx, |ui| {
                egui::Frame::NONE.fill(theme.bg_card()).show(ui, |ui| ui.allocate_space(vec2(200.0, 100.0)));
            });
        })
    };
    pass();
    pass()
}

/// Every shape drawn, groups opened, in the order they are painted.
fn flat(out: &FullOutput) -> Vec<Shape> {
    fn open(shape: &Shape, into: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Noop => {}
            one => into.push(one.clone()),
        }
    }
    let mut all = Vec::new();
    out.shapes.iter().for_each(|s| open(&s.shape, &mut all));
    all
}

fn boxes(all: &[Shape]) -> Vec<(usize, &RectShape)> {
    all.iter().enumerate().filter_map(|(at, s)| if let Shape::Rect(r) = s { Some((at, r)) } else { None }).collect()
}

/// The boxes filled with a pattern or a picture: their place in the order, their rectangle, and the part of
/// the file each shows.
fn laid(all: &[Shape]) -> Vec<(usize, Rect, Rect)> {
    boxes(all).into_iter().filter_map(|(at, r)| r.brush.as_ref().map(|b| (at, r.rect, b.uv))).collect()
}

/// A PATTERN LIES ON EVERY PANEL AS ONE PIECE, over the panel's colour and under everything on it; the
/// boxes are as solid as asked and their words are not touched; a popup stays solid; and nothing of it is
/// there while the look is plain.
#[test]
fn a_pattern_lies_under_the_pages_and_not_the_popups() {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = themed(|t| (t.ground.file, t.ground.boxes) = ("dots.svg".to_string(), 0.5));
    let all = flat(&frame(&ctx, &theme));
    let pieces = laid(&all);
    assert_eq!(pieces.iter().map(|p| p.1.width()).collect::<Vec<_>>(), [LEFT, SCREEN.width() - LEFT], "one on each panel, as large as it is");
    // One piece: the same point of the window shows the same point of the pattern on either panel.
    let scale = |(_, on, of): &(usize, Rect, Rect)| of.width() / on.width();
    assert!((scale(&pieces[0]) - scale(&pieces[1])).abs() < 1e-5, "one size");
    assert!((pieces[1].2.left() - (pieces[0].2.right())).abs() < 1e-3, "the second goes on where the first ends");
    let place = |fill: Color32| boxes(&all).into_iter().find(|(_, r)| r.fill == fill).unwrap_or_else(|| panic!("a box in {fill:?}")).0;
    let words = all.iter().position(|s| matches!(s, Shape::Text(t) if t.galley.text() == "words")).expect("the words");
    let half = place(theme.bg_card().gamma_multiply(0.5));
    assert!(place(theme.bg_panel()) < pieces[1].0 && pieces[1].0 < half && half < words, "the panel, the pattern, the box, the words");
    let popup = boxes(&all).into_iter().find(|(_, r)| r.fill == theme.bg_card()).expect("the popup is as solid as ever").1.rect;
    assert!(popup.left() >= 700.0, "and it is the popup: {popup:?}");

    let all = flat(&frame(&ctx, &themed(|_| {})));
    assert!(laid(&all).is_empty(), "taken off again");
    assert_eq!(boxes(&all).iter().filter(|(_, r)| r.fill == theme.bg_card()).count(), 2, "and both boxes are solid");
}

/// The app opens on our own galaxy, as the website's pages do, as strong as there (2027-01-01, docs/design/page-walk-2027-01.md),
/// and every word stays easy to read on it. Seen red 2027-01-01 with the plain black of before: "the app's own sky".
#[test]
fn the_app_opens_on_the_galaxy_the_website_has() {
    let theme = Theme::as_shipped();
    assert_eq!(theme.ground.file, "galaxy.jpg", "the app's own sky");
    let shell = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("web/shared/shell.js")).unwrap();
    let web = shell.split(".hos-space .hos-space-img{").nth(1).and_then(|s| s.split("opacity:").nth(1)).and_then(|s| s.split(';').next());
    assert_eq!(web.and_then(|s| s.parse().ok()), Some(theme.ground.strength), "as strong as on the website");
    let same = |p: &str| std::fs::read(Path::new(env!("HUMANITY_REPO_ROOT")).join(p)).unwrap();
    assert!(same("data/gui/backgrounds/galaxy.jpg") == same("web/shared/bg/galaxy-core-2560.jpg"), "the same picture");
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    frame(&ctx, theme);
    assert!(matches!(read(&ctx, &theme.ground.file, 1.0), Read::There(_)), "its file is read");
    assert!(!hard_to_read(&ctx, theme), "its words are easy to read");
}

/// A TILE SHOWS ITS OWN FILE and not the ground of the page it stands on.
#[test]
fn a_tile_is_not_taken_for_a_panel() {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = themed(|t| t.ground.file = "galaxy.jpg".to_string());
    theme.apply_to_egui(&ctx);
    let pass = || {
        ctx.run_pass(egui::RawInput { screen_rect: Some(SCREEN), ..Default::default() }, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel())).show(root, |ui| {
                    sample(ui.painter(), CARD, CornerRadius::ZERO, theme.bg_panel(), &theme.ground, "dots.svg");
                });
            });
        })
    };
    pass();
    let on = laid(&flat(&pass())).into_iter().map(|(_, on, _)| on).collect::<Vec<_>>();
    assert_eq!(on.len(), 2, "the panel's and the tile's own: {on:?}");
    assert_eq!(on[1], CARD);
}

/// A PICTURE COVERS THE WINDOW, whatever its shape, one piece over all the panels, and the tint lies on it.
#[test]
fn a_picture_covers_the_window_and_the_tint_lies_on_it() {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = themed(|t| (t.ground.file, t.ground.strength, t.ground.tint) = ("galaxy.jpg".to_string(), 0.5, (1.0, 0.0, 0.0, 0.25)));
    let all = flat(&frame(&ctx, &theme));
    let pieces = laid(&all);
    assert_eq!(pieces.len(), 2);
    let whole = pieces[0].2.union(pieces[1].2);
    assert!(whole.min.x >= -1e-4 && whole.min.y >= -1e-4 && whole.max.x <= 1.0001 && whole.max.y <= 1.0001, "never past the picture's edge: {whole:?}");
    assert!(whole.width() > 0.999 || whole.height() > 0.999, "and as much of it as the window holds: {whole:?}");
    for (at, on, _) in pieces {
        let Shape::Rect(tint) = &all[at + 1] else { panic!("the tint follows the picture") };
        assert_eq!((tint.rect, tint.fill), (on, Color32::RED.gamma_multiply(0.25)));
    }
}

/// WORDS HARD TO READ ARE SAID, a missing file is known as one and draws nothing, and every pattern and
/// picture the app comes with can be read and is weak enough as it is offered.
#[test]
fn what_cannot_be_read_is_said() {
    let ctx = crate::gui::headless::context();
    let mut theme = Theme::as_shipped().clone();
    theme.ground = GroundLook::default();
    assert!(!hard_to_read(&ctx, &theme), "plain");
    let files = all();
    assert!(files.len() >= 8, "the app comes with some: {files:?}");
    assert!(files.windows(2).all(|two| GroundLook::is_pattern(&two[0].0) >= GroundLook::is_pattern(&two[1].0)), "the patterns first");
    for (file, name) in files.iter() {
        assert!(!name.is_empty() && name != file, "{file} has a name");
        assert!(matches!(read(&ctx, file, 1.0), Read::There(_)), "{file} can be read");
        theme.ground.file.clone_from(file);
        theme.ground.strength = if GroundLook::is_pattern(file) { GroundLook::default().strength } else { 0.5 };
        assert!(!hard_to_read(&ctx, &theme), "{file}: words read over it as it is offered");
    }
    (theme.ground.file, theme.ground.strength) = ("stripes.svg".to_string(), 1.0);
    assert!(hard_to_read(&ctx, &theme), "white words over solid white stripes");
    theme.ground.color = (0.0, 0.0, 0.0, 1.0);
    assert!(!hard_to_read(&ctx, &theme), "black ones are no trouble");
    (theme.ground.file, theme.ground.tint) = (String::new(), (0.9, 0.9, 0.9, 1.0));
    assert!(hard_to_read(&ctx, &theme), "white words over a white tint");
    assert!(matches!(read(&ctx, "not there.png", 1.0), Read::Missing));
}

/// A PERSON'S OWN PICTURE IS COPIED UNDER A NUMBER, never over another and never by its own name; the same
/// one twice is there once; and a file that is no picture is refused.
#[test]
fn a_picture_of_ones_own_is_copied_under_a_number() {
    let there = std::env::temp_dir().join(format!("hos-ground-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&there);
    let folder = there.join("backgrounds");
    std::fs::create_dir_all(&there).expect("a folder to work in");
    let picture = |name: &str, grey: u8| {
        let file = there.join(name);
        image::RgbImage::from_pixel(40, 30, image::Rgb([grey; 3])).save(&file).expect("written");
        file
    };
    let (beach, cat) = (picture("Me on the beach.png", 90), picture("cat.png", 200));
    assert_eq!(add_to(&folder, &beach).as_deref(), Ok("mine-1.png"));
    assert_eq!(add_to(&folder, &cat).as_deref(), Ok("mine-2.png"));
    assert_eq!(add_to(&folder, &beach).as_deref(), Ok("mine-1.png"), "the same one again");
    assert_eq!(std::fs::read(folder.join("mine-2.png")).ok(), std::fs::read(&cat).ok(), "whole");
    let pattern = there.join("lines.SVG");
    std::fs::write(&pattern, r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M0 0h10v2H0z"/></svg>"#).expect("written");
    assert_eq!(add_to(&folder, &pattern).as_deref(), Ok("mine-3.svg"));
    let words = there.join("words.png");
    std::fs::write(&words, "no picture").expect("written");
    assert_eq!(add_to(&folder, &words).as_deref(), Err(&"theme_page.panels.no_picture"));
    assert_eq!(add_to(&folder, &there.join("gone.png")).as_deref(), Err(&"theme_page.themes.unreadable"));
    assert_eq!(std::fs::read_dir(&folder).expect("the folder").count(), 3, "nothing half done is left");
    let _ = std::fs::remove_dir_all(&there);
}

/// ONLY A FILE OF THE FOLDER: a theme from someone else cannot reach for another file of the computer.
#[test]
fn a_file_is_a_name_and_no_way_out_of_the_folder() {
    let sane = |file: &str| GroundLook { file: file.to_string(), ..Default::default() }.sane().file;
    for bad in ["../theme.ron", "..\\x.png", "/etc/passwd", "C:\\secret.png", "C:secret.png", ".hidden.png", "\\\\server\\share.png", "a\nb.png"] {
        assert_eq!(sane(bad), "", "{bad:?}");
    }
    assert_eq!(sane(" My photo (2).png "), "My photo (2).png");
}
