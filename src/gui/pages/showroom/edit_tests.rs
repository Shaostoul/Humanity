//! Tests of Edit look in four corners (edit.rs), drawn headlessly as the app draws it and read back from what was drawn, with
//! the picker's helpers (showroom_tests.rs).

use super::*;
use crate::gui::pages::showroom::tests::{click_at_size, operator_picker, picker_at, texts, visit};
use crate::gui::pages::showroom::{drawn, shift_for};

/// Press the corner whose word is `word`: the corners are drawn last, so the last of that word is theirs.
pub(in crate::gui::pages::showroom) fn press_corner(ctx: &Context, theme: &Theme, state: &mut GuiState, w: f32, h: f32, word: &str) {
    let out = picker_at(ctx, theme, state, w, h, Vec::new());
    let drawn = texts(&out).iter().filter(|x| x.as_str() == word).count();
    click_at_size(ctx, theme, state, w, h, word, drawn.saturating_sub(1));
}

fn editor(w: f32, h: f32) -> (Context, Theme, GuiState) {
    let (ctx, theme, mut state) = operator_picker(w, h);
    state.build.showroom_mode = 1;
    state.build.showroom_return_to_picker = true;
    picker_at(&ctx, &theme, &mut state, w, h, Vec::new());
    (ctx, theme, state)
}

/// Where `word` is drawn last.
fn at(out: &egui::FullOutput, word: &str) -> Rect {
    let mut found = None;
    for cs in &out.shapes {
        visit(&cs.shape, &mut |x| {
            if x.galley.text() == word {
                found = Some(Rect::from_min_size(x.pos, x.galley.size()));
            }
        });
    }
    found.unwrap_or_else(|| panic!("{word:?} is not drawn: {:?}", texts(out)))
}

/// THE FILE: four corners, each in its own place with an icon and words there are, every part once, and every group of sliders
/// the game ships named by one of them (a new group still shows, under `other_details`).
#[test]
fn every_part_of_a_look_has_its_corner() {
    let plan: Plan = ron::from_str(&std::fs::read_to_string(format!("data/{FILE}")).unwrap()).unwrap();
    let words: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("data/i18n/en.json").unwrap()).unwrap();
    let mut places: Vec<Corner> = plan.corners.iter().map(|c| c.corner).collect();
    places.dedup();
    assert!(Corner::ALL.iter().all(|c| places.contains(c)) && places.len() == 4, "one in each corner: {places:?}");
    for c in &plan.corners {
        assert!(std::path::Path::new(&format!("data/gui/icons/{}.svg", c.icon)).exists(), "{}: no icon {}", c.id, c.icon);
        assert!(realm_shades_of(&c.colour).is_some(), "{}: no color {}", c.id, c.colour);
        for key in [format!("corner_{}", c.id), format!("corner_{}_hint", c.id)] {
            assert!(words["characters"][&key].is_string(), "characters.{key} is not in en.json");
        }
    }
    let parts: Vec<&Part> = plan.corners.iter().flat_map(|c| &c.parts).collect();
    for want in [Part::Faces, Part::Color(Tint::Skin), Part::Color(Tint::Hair), Part::Color(Tint::Eyes), Part::Color(Tint::Swim), Part::BodyType, Part::Height, Part::Shape, Part::OtherDetails, Part::Wardrobe] {
        assert_eq!(parts.iter().filter(|p| ***p == want).count(), 1, "{want:?} stands once");
    }
    let named: Vec<&String> = parts.iter().filter_map(|p| if let Part::Details(of) = p { Some(of) } else { None }).flatten().collect();
    let shipped = std::fs::read_to_string("data/characters/details.ron").unwrap();
    let mut groups: std::collections::BTreeSet<&str> = shipped.split("group: \"").skip(1).filter_map(|s| s.split('"').next()).collect();
    groups.extend(["muscles", "suit", humanity_core::player_look::HAIR]);
    // (The figures have buttons, under Body: figures.rs.)
    assert!(groups.remove(humanity_core::player_look::FIGURE), "the figures are gone");
    for g in groups {
        assert_eq!(named.iter().filter(|n| n.as_str() == g).count(), 1, "the group {g:?} is named once");
    }
}

/// NOTHING COVERS THE FIGURE: at every size the panels stand between the two rows of corners, leave the figure its room in the
/// middle, and the camera looks at the middle of what they leave; the name, Undo and Done stand clear of the corners.
#[test]
fn the_figure_keeps_the_middle_at_every_size() {
    for (w, h, two) in [(1024.0, 576.0, false), (1240.0, 1030.0, true), (2048.0, 1152.0, true), (2560.0, 1440.0, true), (700.0, 900.0, false)] {
        let (ctx, theme, mut gs) = editor(w, h);
        let bar = corners::row_height(&ctx, &theme);
        for word in ["Face", "Body", "Hair", "Clothes", "Face", "Body"] {
            press_corner(&ctx, &theme, &mut gs, w, h, word);
            picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            let d = drawn();
            let open = [d.left, d.right].map(|r| r.is_positive());
            assert!(two || open != [true, true], "{w} x {h}, {word}: one panel at a time");
            let (left, right) = (if open[0] { d.left.right() } else { 0.0 }, if open[1] { d.right.left() } else { w });
            assert!(right - left >= (w * (1.0 - PANEL_MOST)).min(STAGE_MIN) - 1.0, "{w} x {h}, {word}: the figure has {left} to {right}");
            assert!((shift_for(&d) - ((left + right) / w - 1.0)).abs() < 1.0e-3, "{w} x {h}, {word}: the lens is moved by {}", shift_for(&d));
            for r in [d.left, d.right].into_iter().filter(|r| r.is_positive()) {
                assert!(r.top() >= bar - 1.0 && r.bottom() <= h - bar + 1.0, "{w} x {h}, {word}: a panel under a corner: {r:?}");
            }
            let (undo, done) = (at(&out, t("characters.undo")), at(&out, t("characters.done")));
            let (hair, clothes) = (at(&out, "Hair"), at(&out, "Clothes"));
            let beside = undo.left() > hair.right() && done.right() < clothes.left();
            assert!((beside || undo.bottom() < hair.top()) && done.bottom() <= h && undo.left() > 0.0 && done.right() < w, "{w} x {h}: Undo {undo:?}, Done {done:?}, Hair {hair:?}, Clothes {clothes:?}");
        }
    }
}

/// A CORNER'S PANEL opens in place of the one on its side and shuts at a second press; at a wardrobe (mode 2) the page opens on
/// the clothes, and opened again after it was away, it starts anew.
#[test]
fn a_corner_opens_and_shuts_its_panel() {
    let (w, h) = (2048.0, 1152.0);
    let (ctx, theme, mut gs) = editor(w, h);
    let open = |gs: &GuiState| gs.build.edit_look.open.clone().map(|o| o.unwrap_or_default());
    assert_eq!(open(&gs), ["face", ""], "it opens on the first corner");
    press_corner(&ctx, &theme, &mut gs, w, h, "Body");
    assert_eq!(open(&gs), ["face", "body"], "one on each side");
    press_corner(&ctx, &theme, &mut gs, w, h, "Hair");
    assert_eq!(open(&gs), ["hair", "body"], "in place of the one on its side");
    press_corner(&ctx, &theme, &mut gs, w, h, "Hair");
    assert_eq!(open(&gs), ["", "body"], "a second press shuts it");
    gs.build.showroom_mode = 2;
    picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
    assert_eq!(open(&gs), ["", "clothes"], "a wardrobe opens the clothes");
}

/// THE NAME'S BOX IS AS WIDE AS IT IS MEANT TO BE (its first picture, 2026-12-31, had room for two letters), and stands in the
/// middle at the top.
#[test]
fn the_name_has_its_box() {
    // Longer than the box: what egui clips a name that fits to is the name, never the box.
    const NAME: &str = "Wanderer of the ring and the long road home";
    for (w, h) in [(1024.0, 576.0), (2048.0, 1152.0)] {
        let (ctx, theme, mut gs) = editor(w, h);
        gs.player.character_name = NAME.into();
        picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
        let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
        let (word, name) = (at(&out, t("characters.name")), at(&out, NAME));
        assert!(name.left() > word.right() && (word.left() + name.left() + NAME_WIDTH - w).abs() < 24.0, "{w} x {h}: {word:?}, {name:?}");
        let clip = out.shapes.iter().filter(|s| matches!(&s.shape, egui::Shape::Text(x) if x.galley.text() == NAME)).map(|s| s.clip_rect.width()).fold(0.0, f32::max);
        assert!(clip >= 0.8 * NAME_WIDTH, "{w} x {h}: the box shows {clip} points of it");
    }
}

/// THE WORDS ON TURNING THE FIGURE ARE NEVER A THIN COLUMN OVER IT (BUG-NEW-20): with a panel open in a
/// small window they are left out, and with it shut they are there, clear of both sides.
///
/// Seen red 2027-01-01 with the words as before: "412 x 915, a panel open: true: 17 lines, 47 points wide".
#[test]
fn the_words_on_turning_have_room_or_wait() {
    for (w, h) in [(412.0, 915.0), (700.0, 900.0), (1024.0, 576.0), (2048.0, 1152.0)] {
        let (ctx, theme, mut gs) = editor(w, h);
        for open in [true, false] {
            if !open {
                press_corner(&ctx, &theme, &mut gs, w, h, "Face");
            }
            picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            let out = picker_at(&ctx, &theme, &mut gs, w, h, Vec::new());
            let mut words = None;
            for cs in &out.shapes {
                visit(&cs.shape, &mut |x| {
                    if x.galley.text() == t("characters.orbit_line") {
                        words = Some((x.galley.rows.len(), x.galley.size().x));
                    }
                });
            }
            if let Some((rows, width)) = words {
                assert!(rows <= 6 && width >= 150.0, "{w} x {h}, a panel open: {open}: {rows} lines, {width:.0} points wide");
            }
            assert!(words.is_some() || (open && w < 1024.0), "{w} x {h}, a panel open: {open}: the words are there");
        }
    }
}

/// UNDO takes back one change at a time, and a slider's whole pull is one.
#[test]
fn undo_takes_back_a_whole_pull() {
    let look = |height: f32| (Appearance { height_scale: height, ..Default::default() }, Outfit::default());
    let mut e = EditLook::default();
    e.keep(look(1.0), false);
    for (height, busy) in [(1.02, true), (1.05, true), (1.1, true), (1.1, false), (1.1, false), (1.15, false)] {
        e.keep(look(height), busy);
    }
    assert_eq!(e.undo().map(|l| l.0.height_scale), Some(1.1), "the last change");
    e.keep(look(1.1), false);
    assert_eq!(e.undo().map(|l| l.0.height_scale), Some(1.0), "then the whole pull");
    e.keep(look(1.0), false);
    assert_eq!(e.undo(), None, "and there is nothing more");
}

/// NOTHING JUMPS WHILE ONE FLIPS, AND NO NAME IS CUT: the row of bodies takes the same height with each of the three, in panels from a wide one
/// down to a phone's with words at 200 %, where the names go on on a second line whole.
#[test]
fn the_row_of_bodies_keeps_its_height_and_its_names() {
    use humanity_core::player_look::{DetailBlock, DetailSliderView, FIGURE};
    let (ctx, theme, mut state) = editor(1240.0, 900.0);
    let slider = |id: &str| DetailSliderView { id: id.into(), low: "none".into(), high: "full".into(), single: true, paired: false };
    let block = DetailBlock { group: FIGURE.into(), sliders: vec![slider("figure_makehuman"), slider("figure_blender")] };
    state.player.characters.detail_sliders = [("female".to_string(), vec![block])].into();
    state.player.appearance.body_type = "female".into();
    let names = ["characters.figure_now", "characters.detail_figure_makehuman", "characters.detail_figure_blender"].map(|k| t_dyn(k).to_string());
    for wide in [380.0_f32, 260.0, 170.0] {
        let mut tall = Vec::new();
        for name in &names {
            let row = |state: &mut GuiState, press: Option<egui::Pos2>| {
                let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(wide + 40.0, 600.0))), ..Default::default() };
                if let Some(pos) = press {
                    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
                    input.events = vec![egui::Event::PointerMoved(pos), button(true), button(false)];
                }
                let mut used = 0.0;
                let out = ctx.run_ui(input, |ui| {
                    egui::Area::new(Id::unique("figures")).fixed_pos((10.0, 10.0)).show(ui.ctx(), |ui| {
                        ui.set_width(wide);
                        let top = ui.cursor().top();
                        crate::gui::pages::showroom::figures::draw(ui, &theme, state);
                        used = ui.cursor().top() - top;
                    });
                });
                (out, used)
            };
            row(&mut state, None);
            let (out, _) = row(&mut state, None);
            for n in &names {
                let r = at(&out, n);
                assert!(r.left() >= 9.0 && r.right() <= wide + 11.0, "{wide}: {n:?} is cut, {r:?}");
            }
            let press = at(&out, name).center();
            row(&mut state, Some(press));
            tall.push(row(&mut state, None).1);
        }
        assert!(tall.iter().all(|h| *h > 20.0 && (h - tall[0]).abs() < 0.5), "{wide}: the row is {tall:?} high with {names:?}");
    }
}

/// THREE BODIES TO COMPARE (operator, 2027-01-01): a press shows another maker's and changes nothing of the look, N goes back and forth
/// between the last two, "Keep this body" makes it one's own, and nobody who looks younger than an adult has the row.
#[test]
fn a_press_looks_at_another_body_and_keeps_nothing() {
    use humanity_core::player_look::{figure_of, DetailBlock, DetailSliderView, FIGURE};
    let (w, h) = (1240.0, 900.0);
    let (ctx, theme, mut state) = editor(w, h);
    let slider = |id: &str| DetailSliderView { id: id.into(), low: "none".into(), high: "full".into(), single: true, paired: false };
    let block = DetailBlock { group: FIGURE.into(), sliders: vec![slider("figure_makehuman"), slider("figure_blender")] };
    state.player.characters.body_choices = vec!["female".into(), "male".into()];
    state.player.characters.detail_sliders = [("female".to_string(), vec![block])].into();
    state.player.appearance.body_type = "female".into();
    press_corner(&ctx, &theme, &mut state, w, h, t("characters.corner_body"));
    let n = || vec![egui::Event::Key { key: egui::Key::N, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
    let own = state.player.appearance.detail.clone();
    let keep = t("characters.figure_keep");
    assert!(!texts(&picker_at(&ctx, &theme, &mut state, w, h, Vec::new())).iter().any(|x| x == keep), "nothing to keep before a press");
    click_at_size(&ctx, &theme, &mut state, w, h, t("characters.detail_figure_blender"), 0);
    assert_eq!((state.build.edit_look.figure(), &state.player.appearance.detail), (Some("figure_blender"), &own), "looked at, not kept");
    picker_at(&ctx, &theme, &mut state, w, h, n());
    assert_eq!(state.build.edit_look.figure(), Some(""), "back to the one people have");
    picker_at(&ctx, &theme, &mut state, w, h, n());
    assert_eq!(state.build.edit_look.figure(), Some("figure_blender"), "and forth");
    click_at_size(&ctx, &theme, &mut state, w, h, keep, 0);
    assert_eq!(figure_of(&state.player.appearance.detail), "figure_blender");
    assert!(!texts(&picker_at(&ctx, &theme, &mut state, w, h, Vec::new())).iter().any(|x| x == keep), "it is kept");
    state.player.appearance.height_scale = 0.6;
    assert!(!texts(&picker_at(&ctx, &theme, &mut state, w, h, Vec::new())).iter().any(|x| x == t("characters.figure")), "not for a child's height");
}

/// REAL COLORS TO CLICK (2027-01-01): the operator's face was paler and greyer than any skin there is, picked freely. A click on one of the
/// swatches the file has puts it on, as it is there.
#[test]
fn a_real_color_is_a_click_away() {
    let (w, h) = (1240.0, 900.0);
    let (ctx, theme, mut state) = editor(w, h);
    let real = [[0.581_f32, 0.405, 0.328], [0.254, 0.130, 0.077]];
    state.player.characters.real_colors = [("skin".to_string(), real.to_vec())].into();
    press_corner(&ctx, &theme, &mut state, w, h, t("characters.corner_body"));
    let fill = egui::Color32::from(egui::Rgba::from_rgb(real[1][0], real[1][1], real[1][2]));
    fn square(shape: &egui::Shape, fill: egui::Color32) -> Option<Rect> {
        match shape {
            egui::Shape::Rect(r) if r.fill == fill => Some(r.rect),
            egui::Shape::Vec(all) => all.iter().find_map(|s| square(s, fill)),
            _ => None,
        }
    }
    picker_at(&ctx, &theme, &mut state, w, h, Vec::new());
    let out = picker_at(&ctx, &theme, &mut state, w, h, Vec::new());
    let at = out.shapes.iter().find_map(|cs| square(&cs.shape, fill)).expect("the tone is drawn").center();
    let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    picker_at(&ctx, &theme, &mut state, w, h, vec![egui::Event::PointerMoved(at)]);
    picker_at(&ctx, &theme, &mut state, w, h, vec![button(true)]);
    picker_at(&ctx, &theme, &mut state, w, h, vec![button(false)]);
    assert_eq!(state.player.appearance.skin_tone, real[1]);
    // Whoever hears the page is told which one each is, and which is worn.
    ctx.enable_accesskit();
    let out = picker_at(&ctx, &theme, &mut state, w, h, Vec::new());
    let heard = out.platform_output.accesskit_update.expect("the page for a screen reader");
    let worn = |n: &str| heard.nodes.iter().find(|(_, x)| x.label() == Some(n)).unwrap_or_else(|| panic!("{n:?} is not told")).1.toggled();
    let name = |n: &str| humanity_core::i18n::tf("characters.real_skin_name", &[("n", &n), ("all", &2)]);
    assert_eq!([worn(&name("1")), worn(&name("2"))], [Some(egui::accesskit::Toggled::False), Some(egui::accesskit::Toggled::True)]);
}
