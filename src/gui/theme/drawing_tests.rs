//! The theme's words and lines as a frame hands them to the painter.

use super::*;
use egui::{pos2, vec2, FullOutput, RichText};

fn context(change: impl Fn(&mut Theme)) -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme = Theme::as_shipped().clone();
    change(&mut theme);
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

fn frame(ctx: &egui::Context, mut draw: impl FnMut(&mut egui::Ui)) -> FullOutput {
    let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), ..Default::default() };
    let _ = ctx.run_pass(input(), |ctx| ctx.root_ui(|root| draw(root))); // a font or a spacing just set is there from the second on
    ctx.run_pass(input(), |ctx| ctx.root_ui(|root| draw(root)))
}

/// Every shape drawn, one by one.
fn flat(out: &FullOutput) -> Vec<Shape> {
    fn into(shape: &Shape, all: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| into(s, all)),
            Shape::Noop => {}
            other => all.push(other.clone()),
        }
    }
    let mut all = Vec::new();
    out.shapes.iter().for_each(|s| into(&s.shape, &mut all));
    all
}

fn texts(out: &FullOutput) -> Vec<TextShape> {
    flat(out).into_iter().filter_map(|s| if let Shape::Text(t) = s { Some(t) } else { None }).collect()
}

fn meshes(out: &FullOutput) -> Vec<Mesh> {
    let all: Vec<Mesh> = flat(out).into_iter().filter_map(|s| if let Shape::Mesh(m) = s { Some((*m).clone()) } else { None }).collect();
    for mesh in &all {
        assert!(mesh.is_valid() && mesh.vertices.iter().all(|v| v.pos.is_finite()), "a mesh the painter can draw");
    }
    all
}

/// How much of the ground a mesh covers, in square points: each triangle by its area and how solid it is,
/// next to its colour's own.
fn covered(mesh: &Mesh, full: u8) -> f32 {
    mesh.indices
        .chunks(3)
        .map(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]);
            let area = ((b.pos - a.pos).x * (c.pos - a.pos).y - (b.pos - a.pos).y * (c.pos - a.pos).x).abs() / 2.0;
            area * (f32::from(a.color.a()) + f32::from(b.color.a()) + f32::from(c.color.a())) / 3.0 / f32::from(full)
        })
        .sum()
}

fn boxed(ui: &mut egui::Ui, theme: &Theme, kind: StrokeKind) {
    ui.painter().rect(BOX, 8.0, theme.bg_card(), Stroke::new(super::super::LINE, theme.border()), kind);
}

const BOX: Rect = Rect::from_min_max(pos2(100.0, 100.0), pos2(300.0, 200.0));

/// THE PLAIN LOOK DRAWS NOTHING OF ITS OWN: the same shapes, one for one, as when nothing was ever chosen,
/// also after a look was chosen and dropped again.
#[test]
fn the_plain_look_changes_nothing() {
    let draw = |theme: &Theme| {
        let theme = theme.clone();
        move |ui: &mut egui::Ui| {
            boxed(ui, &theme, StrokeKind::Inside);
            ui.label("Words");
            ui.separator();
        }
    };
    let (plain, theme) = context(|_| {});
    let at_first = flat(&frame(&plain, draw(&theme)));
    let (changed, mut theme) = context(|t| {
        t.text.border = 2.0;
        t.lines.width = 3.0;
    });
    assert_ne!(at_first, flat(&frame(&changed, draw(&theme))), "a look shows");
    (theme.text, theme.lines) = Default::default();
    theme.apply_to_egui(&changed);
    assert_eq!(at_first, flat(&frame(&changed, draw(&theme))), "and is gone again");
}

/// A BORDER AND A SHADOW LIE UNDER THE LETTERS THEY ARE FOR, the shadow lowest, as faint as the words are;
/// what is behind the letters is not drawn again, and words nobody sees get none.
#[test]
fn a_border_and_a_shadow_lie_under_the_letters() {
    let (ctx, _) = context(|t| {
        (t.text.border, t.text.border_color) = (1.0, (1.0, 0.0, 0.0, 1.0));
        (t.text.shadow_y, t.text.shadow_color) = (3.0, (0.0, 0.0, 1.0, 1.0));
    });
    let words = |out: &FullOutput, said: &str| texts(out).into_iter().filter(|t| t.galley.text() == said).collect::<Vec<_>>();
    let out = frame(&ctx, |ui| {
        ui.label(RichText::new("Solid").color(Color32::WHITE));
        ui.label(RichText::new("Faint").color(Color32::WHITE.gamma_multiply(0.5)));
        ui.label(RichText::new("Unseen").color(Color32::TRANSPARENT));
        ui.label(RichText::new("Marked").color(Color32::WHITE).background_color(Color32::GREEN));
    });
    let solid = words(&out, "Solid");
    let (own, under) = solid.split_last().expect("the words are drawn");
    assert_eq!(under.len(), 1 + 4, "one hard shadow, and a pixel to each side for the border");
    assert_eq!((under[0].pos - own.pos, under[0].override_text_color), (vec2(0.0, 3.0), Some(Color32::BLUE)), "the shadow lowest");
    for copy in &under[1..] {
        assert_eq!((copy.pos - own.pos).length(), 1.0, "one pixel off");
        assert_eq!(copy.override_text_color, Some(Color32::RED));
    }
    assert_eq!(own.override_text_color, None, "the words keep their colour");
    let faint = words(&out, "Faint");
    let alpha = faint[1].override_text_color.expect("a border").a();
    assert!((120..=135).contains(&alpha), "half as solid as the words are: {alpha}");
    assert_eq!(words(&out, "Unseen").len(), 1);
    // Seen 2026-12-23: the black words on the orange buttons were lost in a black border.
    let own_colour = frame(&ctx, |ui| drop(ui.label(RichText::new("Alike").color(Color32::RED.lerp_to_gamma(Color32::BLACK, 0.1)))));
    assert_eq!(words(&own_colour, "Alike").len(), 2, "no border of the words' own colour; the shadow stays");
    let marked = words(&out, "Marked");
    let seen = |t: &TextShape| t.galley.rows.iter().map(|r| r.visuals.mesh.vertices.iter().filter(|v| v.color.g() == 255 && v.color.r() == 0).count()).sum::<usize>();
    assert!(seen(&marked[marked.len() - 1]) > 0, "the mark is behind the words themselves");
    assert!(marked[..marked.len() - 1].iter().all(|t| seen(t) == 0), "and is not drawn again for the border");
}

/// THE COPIES' PLACES: whole pixels, none twice, all round alike, and never further than asked for.
#[test]
fn the_copies_go_all_round_and_no_further() {
    for radius in [0.5_f32, 1.0, 1.5, 2.0, 3.0, 6.0] {
        let at = disk(radius);
        assert!(at.iter().all(|p| p.x.fract() == 0.0 && p.y.fract() == 0.0 && p.length() <= radius.max(0.75) + 0.36), "{radius}");
        assert!(at.iter().enumerate().all(|(i, p)| !at[..i].contains(p) && at.contains(&-*p) && at.contains(&p.rot90())), "{radius}: the same on every side");
        assert!(at.iter().any(|p| p.length() >= radius - 0.5), "{radius}: as wide as asked");
    }
    for radius in [0.0_f32, 2.0, 8.0] {
        let (at, shares): (Vec<Vec2>, Vec<f32>) = blur(radius).into_iter().unzip();
        assert!(at.contains(&Vec2::ZERO) && at.iter().all(|p| p.length() <= radius + 0.75), "{radius}");
        assert!(at.iter().enumerate().all(|(i, p)| !at[..i].contains(p)), "{radius}: none twice");
        // A soft shadow is the hard one spread out: seen 2026-12-23 as solid as one, and small words were lost in it.
        assert!((shares.iter().sum::<f32>() - 1.0).abs() < 0.001, "{radius}: one whole shadow, however soft");
    }
    let most = blur(5.0).into_iter().map(|(_, s)| s).fold(0.0, f32::max);
    assert!(most < 0.1, "none of a soft shadow's copies stands out: {most}");
}

/// A LINE IS AS THICK AS CHOSEN, WHERE IT WAS DRAWN: inside the box, round it or half and half; in dashes and
/// dots only part of it; with a glow, beyond it. The box's own filling stays.
#[test]
fn a_boxs_line_is_drawn_by_the_look() {
    let at = |change: fn(&mut LineLook), kind: StrokeKind| {
        let (ctx, theme) = context(|t| change(&mut t.lines));
        let out = frame(&ctx, |ui| boxed(ui, &theme, kind));
        let filled = flat(&out).iter().any(|s| matches!(s, Shape::Rect(r) if r.rect == BOX && r.fill == theme.bg_card() && r.stroke == Stroke::NONE));
        assert!(filled, "the box is filled as before, without its line");
        let mut all = meshes(&out);
        assert_eq!(all.len(), 1, "one line");
        (all.remove(0), theme.border().a())
    };
    // About the length of the line down its middle, round a corner as round as 8 points.
    let length = |out: f32| 2.0 * (200.0 + 100.0) + 8.0 * out - (8.0 - 2.0 * std::f32::consts::PI) * (8.0 + out);
    for (kind, outer) in [(StrokeKind::Inside, 0.0), (StrokeKind::Middle, 2.0), (StrokeKind::Outside, 4.0)] {
        let (mesh, full) = at(|l| l.width = 4.0, kind);
        let edge = BOX.expand(outer);
        let bounds = mesh.calc_bounds();
        assert!(edge.expand(0.6).contains_rect(bounds) && bounds.contains_rect(edge.expand(0.4)), "{kind:?}: {bounds:?}");
        let (area, wanted) = (covered(&mesh, full), 4.0 * length(outer - 2.0));
        assert!((area / wanted - 1.0).abs() < 0.02, "{kind:?}: {area} square points, not {wanted}");
    }
    let solid = 2.0 * length(-1.0);
    for (pattern, share) in [(Pattern::Dashed, 0.6), (Pattern::Dotted, 0.5)] {
        let (mesh, full) = match pattern {
            Pattern::Dashed => at(|l| (l.width, l.pattern) = (2.0, Pattern::Dashed), StrokeKind::Inside),
            _ => at(|l| (l.width, l.pattern) = (2.0, Pattern::Dotted), StrokeKind::Inside),
        };
        let part = covered(&mesh, full) / solid;
        assert!((part - share).abs() < 0.04, "{pattern:?} draws {part} of the line");
    }
    let (faded, full) = at(|l| (l.width, l.fade) = (6.0, 1.0), StrokeKind::Inside);
    let part = covered(&faded, full) / (6.0 * length(-3.0));
    assert!((0.45..0.6).contains(&part), "faded away over its whole width, half is left: {part}");
    let (glowing, _) = at(|l| l.glow = 8.0, StrokeKind::Inside);
    let bounds = glowing.calc_bounds();
    assert!((bounds.left() - (BOX.left() - 8.0)).abs() < 0.1 && (bounds.bottom() - (BOX.bottom() + 8.0)).abs() < 0.1, "{bounds:?}");
}

/// WHAT IS NOT A LINE STAYS AS IT IS: a colour of no edge, a stroke as wide as a picture's. A thickness of 0
/// takes the lines away and leaves the edges of controls; a line between two things follows the look too.
#[test]
fn only_lines_are_drawn_again_and_a_control_keeps_its_edge() {
    let (ctx, theme) = context(|t| t.lines.width = 0.0);
    let out = frame(&ctx, |ui| {
        let p = ui.painter();
        p.rect_stroke(BOX, 0.0, Stroke::new(1.0_f32, theme.border()), StrokeKind::Inside);
        p.rect_stroke(BOX, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(1, 200, 3)), StrokeKind::Inside); // theme-exempt: a test's colour that is no edge's
        p.rect_stroke(BOX, 0.0, Stroke::new(5.0_f32, theme.border()), StrokeKind::Inside);
        p.rect_stroke(BOX, 0.0, Stroke::new(1.5_f32, theme.text_muted()), StrokeKind::Inside);
    });
    let strokes = flat(&out).iter().filter(|s| matches!(s, Shape::Rect(r) if r.stroke != Stroke::NONE)).count();
    assert_eq!(strokes, 2, "the green one and the wide one are as they were");
    let drawn: Vec<Mesh> = meshes(&out).into_iter().filter(|m| !m.is_empty()).collect();
    assert_eq!(drawn.len(), 1, "the box's line is gone and the control's is there");
    let wide = covered(&drawn[0], theme.text_muted().a()) / 600.0;
    assert!((1.4..1.55).contains(&wide), "as wide as it was: {wide}");

    let (ctx, theme) = context(|t| t.lines.width = 3.0);
    let out = frame(&ctx, |ui| {
        ui.painter().hline(100.0..=300.0, 50.5, Stroke::new(1.0_f32, theme.border()));
        ui.painter().line_segment([pos2(0.0, 0.0), pos2(90.0, 40.0)], Stroke::new(1.0_f32, theme.border()));
    });
    let drawn = meshes(&out);
    assert_eq!(drawn.len(), 1, "a slanting line is a drawing's");
    assert!((covered(&drawn[0], theme.border().a()) / 600.0 - 1.0).abs() < 0.02, "200 long and 3 thick");
}

/// BACK TO THE START IS DRAWN AS THE APP COMES, whatever the look: nothing under its words and its edge as it
/// was, while the button beside it follows the look.
#[test]
fn a_button_drawn_as_shipped_is_left_plain() {
    let (ctx, theme) = context(|t| {
        t.text.border = 1.0;
        t.lines.width = 4.0;
    });
    let out = frame(&ctx, |ui| {
        ui.horizontal(|ui| {
            crate::gui::widgets::Button::secondary("Way back").as_shipped().show(ui, &theme);
            crate::gui::widgets::Button::secondary("Another").show(ui, &theme);
        });
    });
    let drawn = |said: &str| texts(&out).iter().filter(|t| t.galley.text() == said).count();
    assert_eq!((drawn("Way back"), drawn("Another")), (1, 5));
    assert_eq!(meshes(&out).len(), 1, "one of the two edges is drawn by the look");
}

/// WHAT A BORDER COSTS, in letters drawn again: a border of one pixel five times over, the widest and
/// softest of everything under sixty times. Printed, so a change to `disk` or `blur` is seen here first.
#[test]
fn what_a_border_costs() {
    let most = |look: TextLook| {
        let drawn = Drawn { text: look.sane(), lines: LineLook::default(), lines_in: Vec::new(), controls_in: Vec::new() };
        let work = Work::new(&drawn, 1.0, Vec::new());
        1 + work.border.len() + work.shadow.len()
    };
    let one = most(TextLook { border: 1.0, ..Default::default() });
    let widest = most(TextLook { border: 3.0, shadow_blur: 8.0, ..Default::default() });
    println!("letters are drawn {one} times with a border of 1, {widest} times with the widest border and the softest shadow");
    assert_eq!(one, 5);
    assert!(widest <= 60, "{widest}");
}
