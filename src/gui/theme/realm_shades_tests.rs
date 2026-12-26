// Child of gui/theme/realm_shades.rs (#[path]): the corners' three shades keep their order and what is
// written on them reads, in the theme that ships, in the defaults, and in whatever a person picks
// (docs/design/navigation-redesign.md 13.26, 2026-12-22). Each was seen red once; what it saw is at the
// test.

use super::*;
use crate::gui::theme::{default_theme, load_theme, C};

/// Every corner's shades in `theme`, with its name.
fn corners(theme: &Theme) -> [(&'static str, RealmShades); 4] {
    [("Life", theme.realm_life()), ("System", theme.realm_system()), ("Play", theme.realm_play()), ("Society", theme.realm_society())]
}

/// Darker at every step, each step plain to see, and everything written on each shade readable: words
/// at 4.5 to 1 (WCAG's), at rest and under the pointer, and the mark on the page that is open.
fn holds(whose: &str, theme: &Theme) {
    for (corner, s) in corners(theme) {
        let who = format!("{whose}: {corner} {s:?}");
        for (a, b, what) in [(s.bright, s.middle, "the corner over the piece beside it"), (s.middle, s.deep, "the piece beside it over the word")] {
            assert!(Theme::luminance(a) > Theme::luminance(b), "{who}: {what} is the brighter");
            let r = Theme::contrast(a, b);
            assert!(r >= RealmShades::STEP, "{who}: {what} is {r:.2} to 1");
        }
        let (under, column) = (s.under(), s.column());
        assert!(Theme::luminance(column) < Theme::luminance(s.deep) || s.deep == Color32::BLACK, "{who}: the column of icons is darker than the word");
        for (ink, ground, what) in [
            (theme.realm_ink_on(s.bright), s.bright, "the main icon"),
            (theme.realm_ink_on(s.middle), s.middle, "the piece beside it, and the open page's button"),
            (theme.realm_ink_on(s.deep), s.deep, "the word"),
            (theme.realm_quiet_on(s.deep), s.deep, "the word at rest"),
            (theme.realm_quiet_on(column), column, "an icon at rest"),
            (theme.realm_ink_on(under), under, "the button under the pointer"),
        ] {
            let r = Theme::contrast(ink, ground);
            assert!(r >= 4.5, "{who}: {what} is {r:.2} to 1");
        }
        // The open page's button is marked by its fill and by the bright bar at the window's side.
        let r = Theme::contrast(s.bright, column);
        assert!(r >= 3.0, "{who}: the open page's bar is {r:.2} to 1 on the column");
    }
}

/// THE THREE SHADES THAT SHIP (the operator, 2026-12-22: "The corner triangle with the main icon is the
/// brightest, then the date area is darker, then the vertical area is darker. That way it's not just
/// black?"): they hold, they are what the file says (nothing had to be moved), and the darkest is still
/// its corner's own colour, not black. Seen red 2026-12-23 with Life's darkest shade black: "Life's
/// darkest shade is 1.00 to 1 from black".
#[test]
fn the_shades_that_ship_step_down_and_read() {
    let of = Theme::c32;
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", default_theme())] {
        holds(whose, &theme);
        for ((corner, s), (b, m, d)) in corners(&theme).into_iter().zip([
            (&theme.realm_life_bright, &theme.realm_life, &theme.realm_life_deep),
            (&theme.realm_system_bright, &theme.realm_system, &theme.realm_system_deep),
            (&theme.realm_play_bright, &theme.realm_play, &theme.realm_play_deep),
            (&theme.realm_society_bright, &theme.realm_society, &theme.realm_society_deep),
        ]) {
            assert_eq!((s.bright, s.middle, s.deep), (of(b), of(m), of(d)), "{whose}: {corner}'s shades are the file's own");
            // Under the pointer: plainly lit (the hover's own 1.5 to 1), and still below the open page's.
            for (a, b, what) in [(s.under(), s.deep, "the word under the pointer over the one at rest"), (s.under(), s.column(), "a button under the pointer over the column"), (s.middle, s.under(), "the open page's button over one under the pointer")] {
                let r = Theme::contrast(a, b);
                assert!(r >= 1.5 && Theme::luminance(a) > Theme::luminance(b), "{whose}: {corner}: {what} is {r:.2} to 1");
            }
            let r = Theme::contrast(s.deep, Color32::BLACK);
            assert!(r >= 1.5, "{whose}: {corner}'s darkest shade is {r:.2} to 1 from black");
        }
        let (l, p, s) = (theme.realm_life().deep, theme.realm_play().deep, theme.realm_society().deep);
        assert!(l.r() > l.g() + 30 && l.r() > l.b() + 30, "{whose}: Life's darkest shade is red: {l:?}");
        assert!(p.g() > p.r() + 30 && p.g() > p.b() + 30, "{whose}: Play's darkest shade is green: {p:?}");
        assert!(s.b() > s.r() + 30 && s.b() > s.g() + 20, "{whose}: Society's darkest shade is blue: {s:?}");
    }
}

/// THE COLUMN OF ICONS IS PLAINLY NOT ITS CORNER'S WORD (13.30, 2026-12-23, the operator: "I feel like the
/// vertical section should be darker than the life button red", then "The vertical steps don't have to be
/// darker necessarily. Just different from the life button."): a step off the word, as plain as Back's off
/// Forward's, and as far off the black page, so it is still a piece of its corner.
#[test]
fn the_column_of_icons_stands_off_its_corners_word() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", default_theme())] {
        for (corner, s) in corners(&theme) {
            for (a, b, what) in [(s.deep, s.column(), "the word over the column"), (s.column(), Color32::BLACK, "the column over a black page")] {
                let r = Theme::contrast(a, b);
                assert!(r >= 1.3 && Theme::luminance(a) > Theme::luminance(b), "{whose}: {corner}: {what} is {r:.2} to 1");
            }
        }
    }
}

/// The run along the top bar for a page of `tabs`' realm with `n` tabs: the clock's, Back's and Forward's
/// grounds in `arrows`' shades, then each tab's.
fn run(arrows: RealmShades, tabs: RealmShades, n: usize) -> Vec<Color32> {
    let mut out = vec![arrows.middle, arrows.faded(RealmShades::BACK), arrows.faded(RealmShades::FORWARD)];
    out.extend((0..n).map(|k| tabs.faded(RealmShades::tab(k, n))));
    out
}

/// Every step along the bar darker than the one before, and everything written there readable: each arrow
/// in the ink of its own band, the tabs' names in the two that Forward's band gives (the open page's, and
/// the others').
fn fades(whose: &str, theme: &Theme) {
    for (corner, s) in corners(theme) {
        for n in 1..=8 {
            let grounds = run(s, s, n);
            for (k, pair) in grounds.windows(2).enumerate() {
                assert!(Theme::luminance(pair[0]) > Theme::luminance(pair[1]), "{whose}: {corner}, {n} tabs: step {k} is darker: {grounds:?}");
            }
            for ground in &grounds[1..3] {
                let r = Theme::contrast(theme.realm_ink_on(*ground), *ground);
                assert!(r >= 4.5, "{whose}: {corner}: an arrow is {r:.2} to 1 on {ground:?}");
            }
            for ground in &grounds[3..] {
                for (ink, what) in [(theme.realm_ink_on(grounds[2]), "the open page's name"), (theme.realm_quiet_on(grounds[2]), "a name at rest")] {
                    let r = Theme::contrast(ink, *ground);
                    assert!(r >= 4.5, "{whose}: {corner}, {n} tabs: {what} is {r:.2} to 1 on {ground:?}");
                }
            }
        }
    }
}

/// THE TOP LEFT FADES TO THE RIGHT (13.29, the operator, 2026-12-23: "We should have this fade with red like
/// the yellow of the top right corner."): from the clock to the last tab, Life's arrows before any realm's
/// tabs, each step seen where there are as few as he has on most pages, the last still short of black, and a
/// tab under the pointer lit over every one of them.
#[test]
fn the_top_bar_fades_to_the_right_and_reads() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", default_theme())] {
        fades(whose, &theme);
        for (corner, s) in corners(&theme) {
            for n in 1..=8 {
                let grounds = run(theme.realm_life(), s, n);
                // The arrows and up to three tabs a quarter or so apart; seven of Dev's still a step each.
                for (k, pair) in grounds.windows(2).enumerate() {
                    let (r, least) = (Theme::contrast(pair[0], pair[1]), if k < 2 || n < 3 { 1.25 } else if n < 4 { 1.15 } else { 1.05 });
                    assert!(r >= least && Theme::luminance(pair[0]) > Theme::luminance(pair[1]), "{whose}: {corner}, {n} tabs: step {k} is {r:.2} to 1: {grounds:?}");
                }
                let last = *grounds.last().expect("the clock at least");
                let r = Theme::contrast(last, Color32::BLACK);
                assert!(r >= 1.1, "{whose}: {corner}, {n} tabs: the last is {r:.2} to 1 from black: {last:?}");
                for ground in &grounds[3..] {
                    let r = Theme::contrast(s.under(), *ground);
                    assert!(r >= 1.3 && Theme::luminance(s.under()) > Theme::luminance(*ground), "{whose}: {corner}, {n} tabs: under the pointer {r:.2} to 1 over {ground:?}");
                    let r = Theme::contrast(s.bright, *ground);
                    assert!(r >= 3.0, "{whose}: {corner}, {n} tabs: the open page's bright foot is {r:.2} to 1 on {ground:?}");
                }
            }
        }
    }
}

/// THE OUTLINE UNDER THE POINTER AND THE KEYBOARD'S RING STAND OUT WHEREVER THEY ARE DRAWN: 3 to 1 (WCAG
/// 1.4.11) on each corner's shades and on a button under the pointer. Seen red 2026-12-23 with the
/// ring always the focus colour: "Life: the keyboard's ring is 1.41 to 1 on the triangle".
#[test]
fn the_outline_and_the_ring_stand_out_on_every_shade() {
    for (whose, theme) in [("the shipped theme", load_theme()), ("the defaults", default_theme())] {
        for (corner, s) in corners(&theme) {
            for (ground, at) in [(s.bright, "the triangle"), (s.middle, "the piece beside it"), (s.deep, "the word's ground"), (s.column(), "the column"), (s.under(), "a button under the pointer")] {
                for (edge, what) in [(theme.hover_stroke_on(ground), "the hover outline"), (theme.focus_stroke_on(ground), "the keyboard's ring")] {
                    let r = Theme::contrast(edge.color, ground);
                    assert!(r >= 3.0, "{whose}: {corner}: {what} is {r:.2} to 1 on {at}");
                }
            }
        }
    }
}

/// WHATEVER A PERSON PICKS, THE ORDER HOLDS AND THE WORDS READ: the three all one colour, upside down,
/// all black, all white, an ink that is no colour to read by, and a light theme round them. Seen red
/// 2026-12-23 with the shades drawn as they are chosen: "all one red, a dark theme: Life: the corner over
/// the piece beside it is the brighter".
#[test]
fn a_persons_own_colours_keep_the_order() {
    const RED: C = (0.733, 0.333, 0.4, 1.0);
    const BLACK: C = (0.0, 0.0, 0.0, 1.0);
    const WHITE: C = (1.0, 1.0, 1.0, 1.0);
    let picks: [(&str, C, C, C, C); 6] = [
        ("all one red", RED, RED, RED, WHITE),
        ("upside down", (0.2, 0.05, 0.1, 1.0), RED, (1.0, 0.667, 0.733, 1.0), WHITE),
        ("all black", BLACK, BLACK, BLACK, WHITE),
        ("all white", WHITE, WHITE, WHITE, WHITE),
        ("a grey ink", (1.0, 0.667, 0.733, 1.0), RED, (0.367, 0.167, 0.2, 1.0), (0.5, 0.5, 0.5, 1.0)),
        ("a black ink", (1.0, 0.667, 0.733, 1.0), RED, (0.367, 0.167, 0.2, 1.0), BLACK),
    ];
    for (whose, bright, middle, deep, ink) in picks {
        for light in [false, true] {
            let mut t = load_theme();
            (t.realm_life_bright, t.realm_life, t.realm_life_deep) = (bright, middle, deep);
            (t.realm_play_bright, t.realm_play, t.realm_play_deep) = (bright, middle, deep);
            t.realm_ink = ink;
            if light {
                t.text_strong = BLACK;
                t.bg_card = (0.96, 0.96, 0.96, 1.0);
                t.hover_fill = (0.0, 0.0, 0.0, 0.08);
                t.hover_outline = BLACK;
            }
            let whose = format!("{whose}, a {} theme", if light { "light" } else { "dark" });
            holds(&whose, &t);
            fades(&whose, &t);
        }
    }
}

/// THE YELLOWS BESIDE SYSTEM STEP DOWN FROM THE BADGE (13.28, the operator, 2026-12-23: "a darker
/// yellow background ... an even dark yellow background"; 13.32, a gold between the badge's and the
/// language's for the size): whatever warning colour a theme has, each is plainly darker than the one before,
/// black or white reads on each, and the bell's two numbers read on its yellow and on the bar's black.
/// Seen red 2026-12-25 with the size's gold as light as the badge.
#[test]
fn the_darker_yellows_step_down_from_the_badges() {
    let mut themes = vec![("the shipped theme", load_theme()), ("the defaults", default_theme())];
    for (name, c) in [("a pale one", (1.0, 0.95, 0.7, 1.0)), ("a dark one", (0.55, 0.42, 0.0, 1.0))] {
        let mut theme = load_theme();
        theme.warning = c;
        themes.push((name, theme));
    }
    for (whose, theme) in &themes {
        let y = theme.warning_steps();
        // Darkened a twentieth at a time, the first half step may go a little past its half and leave less for
        // the second: over every colour a badge could have, never less than this.
        let half = RealmShades::STEP.sqrt();
        for (a, b, least, what) in [
            (theme.warning(), y.gold, half, "the badge's over the size's"),
            (y.gold, y.dark, 1.2, "the size's over the language's"),
            (theme.warning(), y.dark, RealmShades::STEP, "the badge's over the language's"),
            (y.dark, y.deep, RealmShades::STEP, "the language's over the line round the bell"),
            (y.deep, y.low, 1.05, "that line over the bell's ground"),
        ] {
            let r = Theme::contrast(a, b);
            assert!(r >= least && Theme::luminance(a) > Theme::luminance(b), "{whose}: {what} is {r:.2} to 1");
        }
        for fill in [y.gold, y.dark, y.low] {
            let r = Theme::contrast(Theme::ink_on(fill), fill);
            assert!(r >= 4.5, "{whose}: the word on {fill:?} is {r:.2} to 1");
        }
        for realm in ["realm_life", "realm_play"] {
            let shades = crate::gui::navigation::realm_shades_of(realm).expect("a corner's colour")(theme);
            for ground in [y.low, theme.bg_primary()] {
                let r = Theme::contrast(theme.number_on(shades.middle, ground), ground);
                assert!(r >= 4.5, "{whose}: {realm}'s number on {ground:?} is {r:.2} to 1");
            }
        }
    }
}
