//! THE HUD'S ATTACK CARD (alien invasions rung 2, 2026-12-22): while an attack is on, what is known of
//! it in plain words at the top of the screen, how long is left, and how much the door still stands;
//! and that nobody has to go. The alarm is always in words, light and sound together, so nobody needs
//! to hear it or to see its colour (docs/design/alien-invasions.md, section 6).
//!
//! It says what the world's own state says (`GuiState.world.attack`, engine/attacks.rs `settle`).

use egui::{CornerRadius, FontId, Painter, Pos2, Rect, Stroke, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_systems::attacks::Stage;

use crate::gui::areas::world::{AttackView, JobView};
use crate::gui::theme::Theme;

const WIDTH: f32 = 460.0;
/// Under the compass and the movement line, and under a notice's banner while one is up.
const TOP: f32 = 64.0;
pub(crate) const UNDER_A_BANNER: f32 = 140.0;
const PAD: f32 = 10.0;
/// The door's bar.
const BAR_H: f32 = 6.0;

/// Under the crosshair, below the prompts of other things.
const JOB_DOWN: f32 = 58.0;
const JOB_W: f32 = 380.0;

/// The card's lines: its title, what is happening, and what a person may do about it.
pub(crate) fn lines(a: &AttackView) -> [String; 3] {
    let who = |key: &'static str| tf(key, &[("who", &a.who), ("n", &a.about), ("place", &a.place), ("wants", &a.wants), ("percent", &((a.door * 100.0).ceil() as u32))]);
    let mut what = match a.stage {
        Stage::Warning if a.drill => tf("attack.card_drill_warning", &[("time", &time_left(a.left_s))]),
        Stage::Warning => tf("attack.card_warning", &[("sign", &a.sign), ("time", &time_left(a.left_s))]),
        Stage::Approach => who("attack.card_approach"),
        Stage::Breach => who("attack.card_breach"),
        Stage::Inside => who("attack.card_inside"),
        Stage::Retreat => who("attack.card_retreat"),
    };
    if a.braces > 0 {
        humanity_core::words::add_sentence(&mut what, &tf("attack.braces", &[("n", &a.braces)]));
    }
    let mut choice = String::new();
    if a.out_s > 0.0 {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_out", &[("time", &time_left(a.out_s))]));
    }
    humanity_core::words::add_sentence(&mut choice, t(if a.drill { "attack.card_drill" } else { "attack.card_choice" }));
    if matches!(a.stage, Stage::Warning | Stage::Approach | Stage::Breach) {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_help", &[("key", &a.key)]));
    }
    if let Some(place) = &a.hurt_place {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_hurt", &[("place", place), ("key", &a.key)]));
    }
    let title = if a.drill {
        "attack.title_drill"
    } else if a.stage == Stage::Warning {
        "attack.title_warning"
    } else {
        "attack.title"
    };
    [tf(title, &[("place", &a.place)]), what, choice]
}

/// What the person can do where they stand, or how far they are with it, and why it is done like that.
pub(crate) fn job_lines(j: &JobView) -> [String; 2] {
    let what = match j.done {
        Some(_) => tf("attack.job_going", &[("what", &j.what), ("time", &time_left(j.left_s)), ("key", &j.key)]),
        None => tf("attack.job_prompt", &[("what", &j.what), ("key", &j.key)]),
    };
    [what, j.why.clone()]
}

/// Paint it under the crosshair at `center`: the words on a card of their own, because the wall behind
/// them can be any colour, and a bar while the work goes on.
pub(crate) fn paint_job(painter: &Painter, theme: &Theme, center: Pos2, j: &JobView) {
    let inner = JOB_W - PAD * 2.0;
    let [what, why] = job_lines(j);
    let what = painter.layout(what, FontId::proportional(theme.font_size_body), theme.accent(), inner);
    let why = painter.layout(why, FontId::proportional(theme.font_size_small), theme.text_primary(), inner);
    let bar = if j.done.is_some() { BAR_H + 6.0 } else { 0.0 };
    let (what_h, why_h) = (what.size().y, why.size().y);
    let card = Rect::from_min_size(Pos2::new(center.x - JOB_W * 0.5, center.y + JOB_DOWN), Vec2::new(JOB_W, what_h + why_h + bar + 2.0 + PAD * 2.0));
    painter.rect(card, CornerRadius::same(theme.border_radius as u8), theme.bg_card(), Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    let at = card.min + Vec2::splat(PAD);
    painter.galley(at, what, theme.accent());
    if let Some(done) = j.done {
        let whole = Rect::from_min_size(at + Vec2::new(0.0, what_h + 2.0), Vec2::new(inner, BAR_H));
        painter.rect_filled(whole, CornerRadius::same(3), theme.bg_primary());
        painter.rect_filled(Rect::from_min_size(whole.min, Vec2::new(inner * done, BAR_H)), CornerRadius::same(3), theme.accent());
    }
    painter.galley(at + Vec2::new(0.0, what_h + bar + 2.0), why, theme.text_primary());
}

/// Minutes while there is more than one, then seconds.
pub(crate) fn time_left(s: f32) -> String {
    if s > 90.0 {
        tf("attack.minutes", &[("n", &((s / 60.0).round() as u32))])
    } else {
        tf("attack.seconds", &[("n", &(s.max(0.0).ceil() as u32))])
    }
}

/// Paint it, centred at the top, and say where it is, so that nothing else is drawn over it. `banner` says
/// a notice's banner is up above it.
pub(crate) fn paint(painter: &Painter, theme: &Theme, screen: Rect, a: &AttackView, banner: bool) -> Rect {
    let edge = if a.stage == Stage::Warning || a.drill { theme.warning() } else { theme.danger() };
    let width = WIDTH.min(screen.width() - 32.0).max(120.0);
    let inner = width - PAD * 2.0;
    let [title, what, choice] = lines(a);
    let galleys = [
        (painter.layout(title, FontId::proportional(theme.font_size_body), edge, inner), edge),
        (painter.layout(what, FontId::proportional(theme.font_size_small), theme.text_primary(), inner), theme.text_primary()),
        (painter.layout(choice, FontId::proportional(theme.font_size_small), theme.text_secondary(), inner), theme.text_secondary()),
    ];
    let bar = a.stage == Stage::Breach;
    let text_h: f32 = galleys.iter().map(|(g, _)| g.size().y + 2.0).sum();
    let height = text_h + PAD * 2.0 + if bar { BAR_H + 6.0 } else { 0.0 };
    let top = screen.top() + if banner { UNDER_A_BANNER } else { TOP };
    let card = Rect::from_min_size(Pos2::new(screen.center().x - width * 0.5, top), Vec2::new(width, height));
    painter.rect(card, CornerRadius::same(theme.border_radius as u8), theme.bg_card(), Stroke::new(1.5_f32, edge), egui::StrokeKind::Inside);
    let (x, mut y) = (card.left() + PAD, card.top() + PAD);
    for (i, (g, color)) in galleys.into_iter().enumerate() {
        let h = g.size().y + 2.0;
        painter.galley(Pos2::new(x, y), g, color);
        y += h;
        if bar && i == 1 {
            let whole = Rect::from_min_size(Pos2::new(x, y + 2.0), Vec2::new(inner, BAR_H));
            painter.rect_filled(whole, CornerRadius::same(3), theme.bg_primary());
            painter.rect_filled(Rect::from_min_size(whole.min, Vec2::new(inner * a.door, BAR_H)), CornerRadius::same(3), edge);
            y += BAR_H + 6.0;
        }
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(stage: Stage, left_s: f32) -> AttackView {
        AttackView {
            stage,
            left_s,
            place: "the mall's goods door".into(),
            sign: "Something is moving.".into(),
            wants: "after food".into(),
            who: "Hive Drone".into(),
            about: 3,
            door: 0.415,
            braces: 0,
            drill: false,
            out_s: 0.0,
            hurt_place: None,
            key: "E".into(),
        }
    }

    /// THE CARD SAYS WHAT IS KNOWN, at every step: where, how long or how many, how the door stands,
    /// and that nobody has to go. No key is left unsaid and no slot unfilled.
    ///
    /// RED 2026-12-22 with `percent` left out of what fills the words: "still stands at {{percent}}%".
    #[test]
    fn the_card_says_what_is_known_at_every_step() {
        let said = |stage, left| lines(&view(stage, left)).join(" | ");
        assert!(said(Stage::Warning, 312.0).contains("5 min"), "{}", said(Stage::Warning, 312.0));
        assert!(said(Stage::Warning, 41.2).contains("42 s"), "{}", said(Stage::Warning, 41.2));
        assert!(said(Stage::Breach, 10.0).contains("42%"), "{}", said(Stage::Breach, 10.0));
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Retreat] {
            let s = said(stage, 10.0);
            assert!(s.contains("goods door"), "{s}");
            assert!(!s.contains('{') && !s.contains("attack."), "a word or a slot is missing: {s}");
            assert_eq!(s.contains("Hive Drone"), stage != Stage::Warning, "who they are is known once they are out: {s}");
        }
    }

    /// A DRILL IS NEVER TAKEN FOR A REAL ONE: at every step its title and its words say it is practice,
    /// and a real one's never do. Whoever is marked out is told for how long.
    ///
    /// RED 2026-12-22 with the attack's own title over a drill: "Attack: the mall's goods door".
    #[test]
    fn a_drill_says_that_it_is_one() {
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Retreat] {
            let real = lines(&view(stage, 10.0));
            let drill = lines(&AttackView { drill: true, who: "Raider".into(), ..view(stage, 10.0) });
            assert!(drill[0].contains("Drill") && drill[2].contains("practice"), "{drill:?}");
            assert!(!real.iter().any(|l| l.contains("Drill") || l.contains("practice")), "{real:?}");
            assert!(!drill.iter().any(|l| l.contains('{') || l.contains("attack.") || l.contains("Something is moving")), "{drill:?}");
            let out = lines(&AttackView { drill: true, out_s: 42.3, ..view(stage, 10.0) });
            assert!(out[2].contains("43 s") && !drill[2].contains("marked out for another"), "{out:?}");
        }
    }

    /// WHAT CAN BE DONE WITHOUT FIGHTING IS SAID while there is time for it, with the person's own key,
    /// and so is every brace that holds the door. At the door itself the words say what to press, then
    /// how long is left and how to stop, and always why it is done like that.
    ///
    /// RED 2026-12-22 with the help told of only in the warning: not a word of it while they came.
    #[test]
    fn the_jobs_are_said() {
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Retreat] {
            let hurt = AttackView { hurt_place: Some("the food hall".into()), ..view(stage, 10.0) };
            assert!(lines(&hurt)[2].contains("The hurt are in the food hall") && !lines(&view(stage, 10.0))[2].contains("hurt are"));
            let a = AttackView { braces: 2, key: "Q".into(), ..view(stage, 10.0) };
            let s = lines(&a).join(" | ");
            assert_eq!(s.contains("press Q"), matches!(stage, Stage::Warning | Stage::Approach | Stage::Breach), "{s}");
            assert!(s.contains("Braces holding it: 2."), "{s}");
        }
        let job = JobView { at: humanity_systems::attack_jobs::Target::Door("w".into()), what: "Brace the door".into(), why: "Because.".into(), key: "Q".into(), left_s: 6.2, done: None, sparks: false };
        assert_eq!(job_lines(&job), ["[Q] Brace the door", "Because."]);
        assert_eq!(job_lines(&JobView { done: Some(0.4), ..job })[0], "Brace the door: 7 s left. Press Q or step away to stop.");
    }

    /// ONE KEY, ONE PROMPT: beside somebody hurt the chair they sit on is within reach too, and so may be
    /// other things. E treats them, so nothing else says what E would do; a vehicle still does, which
    /// takes the key first. With nothing to do about an attack, all of them are said as before.
    ///
    /// RED 2026-12-23 with the prompts as they were: "[E] open Chair" over "[E] Dr. Kel: Wash the bite".
    #[test]
    fn only_the_job_says_what_e_does() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut gs = crate::gui::GuiState::default();
        gs.build.machine_labels = vec![crate::gui::MachineLabel { pos: glam::Vec3::Z * 50.0, foot_y: 0.0, name: "Chair".into(), stats: Vec::new(), room: String::new(), machine_id: "chair".into(), on_use: None }];
        gs.homes.targeted_machine = Some(0);
        gs.homes.control_panel_prompt = "[E] open door".into();
        gs.homes.vehicle_prompt = "[E] drive Rover".into();
        gs.build.structure_prompt = "[E] open Chest".into();
        gs.world.death_pack.prompt = "[E] Take back your pack".into();
        gs.world_people.livestock_prompt = "[E] collect Egg".into();
        let others = ["[E] open Chair", "[E] open door", "[E] open Chest", "[E] Take back your pack", "[E] collect Egg"];
        let said = |gs: &mut crate::gui::GuiState, text: &str| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| crate::gui::pages::hud::draw(ctx, &theme, gs, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO));
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).is_some()
        };
        said(&mut gs, "");
        for o in others {
            assert!(said(&mut gs, o), "{o} is said when there is no attack");
        }
        gs.world.attack_job = Some(JobView { at: humanity_systems::attack_jobs::Target::Hurt("Dr. Kel".into()), what: "Dr. Kel: Wash the bite".into(), why: "Because.".into(), key: "E".into(), left_s: 6.2, done: None, sparks: false });
        assert!(said(&mut gs, "[E] Dr. Kel: Wash the bite") && said(&mut gs, "[E] drive Rover"));
        for o in others {
            assert!(!said(&mut gs, o), "{o} is not what E does here");
        }
        gs.world.attack_job = None;
        gs.world_people.npc_prompt = "[E] Talk to Vex".into();
        assert!(said(&mut gs, "[E] Talk to Vex"));
        gs.world.attack_job = Some(JobView { at: humanity_systems::attack_jobs::Target::Hurt("Dr. Kel".into()), what: "w".into(), why: "w".into(), key: "E".into(), left_s: 6.2, done: None, sparks: false });
        assert!(!said(&mut gs, "[E] Talk to Vex"));
    }
}
