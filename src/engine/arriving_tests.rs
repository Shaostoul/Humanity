//! The picture of coming aboard (engine/arriving.rs): when it comes, when it goes, and that it never stays.

use super::*;

/// Frames at 30 a second from `at` on, each with `s`, until the picture's step is not `while_`; how many there were.
fn frames(a: &mut Arriving, at: &mut Instant, s: Signs, while_: Option<Step>) -> u32 {
    for n in 1..2000 {
        *at += Duration::from_millis(33);
        a.step(&s, *at);
        if a.waits_for() != while_ {
            return n;
        }
    }
    panic!("it waits for {while_:?} for ever, with {s:?}");
}

const ASKED: Signs = Signs { in_world: true, asked: true, new_here: false, arrived: false, plot_known: false, stayed: false, town: true, eyes: true };
const GUEST: Signs = Signs { arrived: true, town: false, eyes: false, ..ASKED };

#[test]
fn a_newcomer_sees_no_world_before_the_town_stands_in_its_light() {
    let (mut a, mut at) = (Arriving::default(), Instant::now());
    // The world loads after the frame's own step: it is not shown before one that saw it (`before_the_first_look`).
    a.step(&Signs { in_world: false, ..ASKED }, at);
    assert!(a.has_yet_to_look(true) && !a.has_yet_to_look(false));
    a.step(&ASKED, at);
    assert!(!a.has_yet_to_look(true), "one look a world");
    assert_eq!(a.waits_for(), Some(Step::Answer), "from the first frame in the world");
    a.step(&GUEST, at);
    assert_eq!(a.waits_for(), Some(Step::Town), "welcomed, and the homes round them are still being made");
    for _ in 0..60 {
        at += Duration::from_millis(33);
        assert_eq!(a.step(&GUEST, at), Do::Nothing);
    }
    assert_eq!(a.waits_for(), Some(Step::Town));
    // The town stands. The eyes had found the dark before it: they look afresh once the light has gathered.
    let stands = Signs { town: true, eyes: true, ..GUEST };
    let mut cuts = 0;
    for n in 0..=LIGHT_FRAMES {
        at += Duration::from_millis(33);
        cuts += (a.step(&stands, at) == Do::CutEyes) as u32;
        assert_eq!(a.waits_for(), Some(Step::Light), "frame {n} after the town stood");
    }
    assert_eq!(cuts, 1);
    a.step(&Signs { eyes: false, ..stands }, at);
    assert_eq!(a.waits_for(), Some(Step::Light), "the eyes have yet to find the view");
    a.step(&stands, at);
    assert_eq!(a.waits_for(), None, "the square, lit");
}

/// Somebody new in a world of their own, with no server asked: the picture until the square round them stands in its light, once.
#[test]
fn somebody_new_alone_sees_the_square_only_once_it_stands() {
    let (mut a, mut at) = (Arriving::default(), Instant::now());
    a.somebody_new();
    let alone = Signs { asked: false, new_here: true, town: false, eyes: false, ..ASKED };
    // The world loads after the frame's own step, and what is new about them lasts until then.
    a.step(&Signs { in_world: false, ..alone }, at);
    assert!(a.new_here && a.has_yet_to_look(true));
    a.step(&alone, at);
    assert_eq!(a.waits_for(), Some(Step::Town), "nobody is asked: the homes round them are being made");
    let stands = Signs { town: true, eyes: true, ..alone };
    frames(&mut a, &mut at, stands, Some(Step::Town));
    frames(&mut a, &mut at, stands, Some(Step::Light));
    assert!(a.waits_for().is_none() && !a.new_here, "the square, lit, and they are new no more");
    a.step(&Signs { new_here: a.new_here, ..stands }, at);
    assert_eq!(a.waits_for(), None, "it does not come back");
}

/// The plants of the homes round you change for ever after, a page opens, the connection drops: none of it brings the
/// picture back.
#[test]
fn it_comes_once_on_a_server() {
    let (mut a, mut at) = (Arriving::default(), Instant::now());
    a.step(&ASKED, at);
    let here = Signs { town: true, eyes: true, ..GUEST };
    a.step(&here, at);
    frames(&mut a, &mut at, here, Some(Step::Light));
    assert_eq!(a.waits_for(), None);
    for s in [GUEST, Signs { in_world: false, ..here }, here, Signs { asked: false, ..here }, GUEST] {
        a.step(&s, at);
        assert_eq!(a.waits_for(), None, "{s:?}");
    }
    // Another server is another arrival.
    a.step(&ASKED, at);
    assert_eq!(a.waits_for(), Some(Step::Answer));
}

#[test]
fn it_never_stays() {
    let (mut a, mut at) = (Arriving::default(), Instant::now());
    let start = at;
    a.step(&ASKED, at);
    frames(&mut a, &mut at, ASKED, Some(Step::Answer));
    assert!(a.waits_for().is_none() && at - start < ANSWER_WITHIN + Duration::from_millis(50), "a server that never answers");
    // Not again for a page opened and shut, while nothing answers.
    a.step(&Signs { in_world: false, ..ASKED }, at);
    a.step(&ASKED, at);
    assert_eq!(a.waits_for(), None);
    // The answer comes late and moves them: the picture, while the town is made.
    a.step(&GUEST, at);
    assert_eq!(a.waits_for(), Some(Step::Town));
    let from = at;
    frames(&mut a, &mut at, GUEST, Some(Step::Town));
    assert!(a.waits_for().is_none() && at - from < TOWN_WITHIN + Duration::from_millis(50), "a town that never stands");
    // Shorter together than a rig's picture waits.
    assert!(ANSWER_WITHIN + TOWN_WITHIN < crate::engine::ipc::CAPTURE_SETTLE_LONGEST);
}

#[test]
fn nobody_who_stays_where_they_are_sees_it() {
    let mut a = Arriving::default();
    let at = Instant::now();
    // Their home stands on the plot this server gave them.
    let home = Signs { plot_known: true, ..ASKED };
    a.step(&home, at);
    assert_eq!(a.waits_for(), None);
    a.step(&Signs { arrived: true, stayed: true, ..home }, at);
    assert_eq!(a.waits_for(), None);
    // No server, or one that refused them.
    let mut a = Arriving::default();
    a.step(&Signs { asked: false, ..ASKED }, at);
    assert_eq!(a.waits_for(), None);
    // Refused while it was up.
    a.step(&ASKED, at);
    a.step(&Signs { asked: false, ..ASKED }, at);
    assert_eq!(a.waits_for(), None);
}

/// It covers the whole window and says the ship's name and what goes on, each step in its own words.
#[test]
fn the_picture_covers_the_world_and_says_what_goes_on() {
    let theme = crate::gui::theme::load_theme();
    let mut said = Vec::new();
    for step in Step::ALL {
        let ctx = crate::gui::headless::context();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0));
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| draw(ctx, &theme, "Test Ship", step));
        let covers = out.shapes.iter().any(|c| matches!(&c.shape, egui::Shape::Rect(r) if r.rect.contains_rect(screen) && r.fill == theme.bg_primary() && r.fill.is_opaque()));
        assert!(covers, "the world shows through at {step:?}");
        let words: Vec<String> = out.shapes.iter().filter_map(|c| if let egui::Shape::Text(t) = &c.shape { Some(t.galley.text().to_string()) } else { None }).collect();
        assert!(words.iter().any(|w| w.contains("Test Ship")), "{words:?}");
        assert!(!words.iter().any(|w| w.contains("arriving.")), "a key and no words: {words:?}");
        said.push(words);
    }
    assert!(said[0] != said[1] && said[1] != said[2]);
}
