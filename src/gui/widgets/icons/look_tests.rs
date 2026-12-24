// Child of gui/widgets/icons/look.rs (#[path]): what an icon's look draws, pixel by pixel. The operator's
// two examples (2026-12-22) are the first test.

use super::*;

/// A square line drawing: a cross of 6-unit lines on the grid, its lines on whole pixels at 48.
const CROSS: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 48 48\" fill=\"none\" stroke=\"white\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n  <line x1=\"24\" y1=\"8\" x2=\"24\" y2=\"40\"/>\n</svg>";
const BLACK: (f32, f32, f32, f32) = (0.0, 0.0, 0.0, 1.0);

/// The alpha across the line at half its height, from its middle to the right: element 0 is the line's
/// own last pixel.
fn beside(look: &IconLook) -> Vec<u8> {
    let (image, reach) = under(CROSS, 48, look, 1.0).expect("it draws").expect("there is something under it");
    assert_eq!(image.resolution(), [48 + 2 * reach as usize; 2]);
    // A line 4 wide round x = 24 covers the pixels 22 to 25.
    let row = reach as usize + 24;
    (25..48 + reach as usize).map(|x| image[(x + reach as usize, row)].a()).collect()
}

/// HIS TWO EXAMPLES: "a hard black 3px border" is three whole pixels and then nothing; "a 9px border that
/// smoothly fades in transparency to nothingness" starts solid, only ever falls, by no great step, and is
/// gone at nine.
#[test]
fn a_border_is_hard_at_three_pixels_or_fades_to_nothing_at_nine() {
    let four = IconLook { line: 4.0, border_color: BLACK, ..Default::default() };
    let hard = beside(&IconLook { border: 3.0, ..four.clone() });
    assert_eq!(hard[..6], [255, 255, 255, 255, 0, 0], "the line, three pixels, nothing");

    let soft = beside(&IconLook { border: 9.0, border_fade: 1.0, ..four.clone() });
    assert!(soft[1] > 245, "it starts solid: {soft:?}");
    assert!(soft.windows(2).all(|w| w[0] >= w[1] && w[0] - w[1] < 50), "it falls smoothly: {soft:?}");
    assert!(soft[5] > 100 && soft[5] < 155, "half gone half way out: {soft:?}");
    assert!(soft[9] <= 3 && soft[10] == 0, "nothing from nine pixels on: {soft:?}");

    // Half the width solid, the rest fading.
    let half = beside(&IconLook { border: 8.0, border_fade: 0.5, ..four });
    assert!(half[1..=4].iter().all(|a| *a > 250) && half[6] < 200 && half[9] == 0, "{half:?}");
}

/// THE SAME WIDTH ON EVERY SCREEN: a point is two pixels where the screen has two to a point.
#[test]
fn a_border_is_as_wide_in_points_on_a_sharper_screen() {
    let look = IconLook { line: 4.0, border: 3.0, border_color: BLACK, ..Default::default() };
    let (image, reach) = under(CROSS, 96, &look, 2.0).expect("it draws").expect("a border");
    let row = reach as usize + 48;
    let inked = (0..image.width()).filter(|x| image[(*x, row)].a() > 128).count();
    assert_eq!(inked, 8 + 2 * 6, "the line's 8 pixels and 6 on each side");
}

/// THE GLOW STARTS WHERE THE BORDER ENDS, AND THE SHADOW LIES WHERE IT IS SENT.
#[test]
fn a_glow_goes_past_the_border_and_a_shadow_to_its_side() {
    let red = (1.0, 0.0, 0.0, 1.0);
    let look = IconLook { line: 4.0, border: 2.0, border_color: BLACK, glow: 6.0, glow_color: red, ..Default::default() };
    let (image, reach) = under(CROSS, 48, &look, 1.0).expect("it draws").expect("both");
    let at = |x: usize| image[(x + reach as usize, reach as usize + 24)];
    assert_eq!((at(26).r(), at(26).a()), (0, 255), "the border is over the glow");
    assert!(at(28).r() > 200 && at(33).r() < 60 && at(34).a() == 0, "then the glow, to nothing: {:?} {:?}", at(28), at(33));

    let shadow = IconLook { line: 4.0, shadow_x: 5.0, shadow_y: 0.0, shadow_color: BLACK, ..Default::default() };
    let (image, reach) = under(CROSS, 48, &shadow, 1.0).expect("it draws").expect("a shadow");
    let row: Vec<usize> = (0..image.width()).filter(|x| image[(*x, reach as usize + 24)].a() > 128).map(|x| x - reach as usize).collect();
    assert_eq!(row, vec![27, 28, 29, 30], "the line again, five pixels to the right, nothing on the left");
    assert!(under(CROSS, 48, &IconLook::default(), 1.0).expect("it draws").is_none(), "the plain look has nothing under it");
}

/// SHARP MEANS SQUARE ENDS AND CORNERS, FILLED MEANS THE CLOSED SHAPES: a round shape stays round, an open
/// line is never filled, a fill the file asks for stays, and the plain look leaves the file as it is.
#[test]
fn a_drawing_is_sharpened_and_filled_only_where_it_should_be() {
    let file = |inner: &str| format!("<!-- <rect rx=\"2\" --><svg stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{inner}</svg>");
    let drawn = |inner: &str, look: &IconLook| styled(&file(inner), look, 48, true).split("round\">").last().unwrap_or("").replace("</svg>", "");
    let plain = file("<rect x=\"1\" rx=\"3.5\"/><path d=\"M1 1h4\"/>");
    assert_eq!(styled(&plain, &IconLook::default(), 48, true), plain);

    let sharp = styled(&file("<rect x=\"1\" rx=\"3.5\"/><rect rx=\"9\"/>"), &IconLook { sharp: true, ..Default::default() }, 48, true);
    assert!(sharp.contains("stroke-linecap=\"square\" stroke-linejoin=\"miter\"") && sharp.contains("<rect x=\"1\"/><rect rx=\"9\"/>"), "{sharp}");

    let half = IconLook { fill: 0.5, ..Default::default() };
    for (inner, filled) in [
        ("<circle r=\"4\"/>", "<circle fill=\"white\" fill-opacity=\"0.5\" r=\"4\"/>"),
        ("<path d=\"M1 1h4v4Z\" fill=\"none\"/>", "<path fill=\"white\" fill-opacity=\"0.5\" d=\"M1 1h4v4Z\"/>"),
        ("<path d=\"M1 1h4v4\"/>", "<path d=\"M1 1h4v4\"/>"),
        ("<line x1=\"4\"/>", "<line x1=\"4\"/>"),
        ("<circle r=\"2\" fill=\"currentColor\" stroke=\"none\"/>", "<circle r=\"2\" fill=\"currentColor\" stroke=\"none\"/>"),
    ] {
        assert_eq!(drawn(inner, &half), filled);
    }
    assert_eq!(styled(&file("<circle r=\"4\"/>"), &half, 48, false), file("<circle r=\"4\"/>"), "the lines alone");
}

/// ONE COLOUR IS ONE COLOUR, AS SOLID AS IT WAS ASKED FOR, and otherwise each place's own.
#[test]
fn one_color_takes_every_icons_place() {
    let asked = Color32::from_rgb(200, 40, 40); // theme-exempt: a test's ink, never on screen
    let rest = State::default();
    assert_eq!(ink(&IconLook::default(), asked, rest), asked);
    let white = IconLook { one_color: true, ..Default::default() };
    assert_eq!(ink(&white, asked, rest), Color32::WHITE); // theme-exempt: the look's own white
    assert_eq!(ink(&white, asked.gamma_multiply(0.5), rest).a(), 128, "an icon of a button that is off stays fainter");
}

/// AN ICON POINTED AT OR CHOSEN TAKES A COLOUR OF ITS OWN ONLY WHERE ITS LOOK SAYS SO, and the chosen one keeps
/// its own under the pointer: it says which page is open.
#[test]
fn a_pointed_at_and_a_chosen_icon_take_their_own_color() {
    let (red, blue) = ((1.0, 0.0, 0.0, 1.0), (0.0, 0.0, 1.0, 1.0));
    let (pointed, chosen) = (State { pointed: true, chosen: false }, State { pointed: true, chosen: true });
    let named = IconLook { hover_color: red, chosen_color: blue, ..Default::default() };
    assert_eq!((ink(&named, Color32::WHITE, pointed), ink(&named, Color32::WHITE, chosen)), (Color32::WHITE, Color32::WHITE), "a colour alone is not turned on");
    let on = IconLook { hover_colored: true, chosen_colored: true, one_color: true, ..named };
    let inks = [State::default(), pointed, chosen].map(|state| ink(&on, Color32::GREEN, state));
    assert_eq!(inks, [Color32::WHITE, Color32::RED, Color32::BLUE]);
}

/// AN ICON WITH A LOOK OF ITS OWN KEEPS IT; the rest take every icon's; and handing the same looks over
/// again is no change, so nothing is drawn again.
#[test]
fn a_look_is_every_icons_or_one_icons_own() {
    let ctx = egui::Context::default();
    let all = IconLook { border: 2.0, ..Default::default() };
    let own = BTreeMap::from([("home".to_string(), IconLook { glow: 4.0, ..Default::default() })]);
    set(&ctx, &all, &own);
    let first = looks(&ctx);
    assert_eq!((first.of("chat").border, first.of("home").border, first.of("home").glow), (2.0, 0.0, 4.0));
    set(&ctx, &all, &own);
    assert_eq!(looks(&ctx).version, first.version, "the same again changes nothing");
    set(&ctx, &all, &BTreeMap::new());
    assert_ne!(looks(&ctx).version, first.version, "a change is a new version");
    assert_eq!(looks(&ctx).of("home").border, 2.0, "back with the rest");
}
