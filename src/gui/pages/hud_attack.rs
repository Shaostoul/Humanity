//! THE HUD'S ATTACK CARD (alien invasions rung 2, 2026-12-22): while an attack is on, what is known of
//! it in plain words at the top of the screen, how long is left, and how much the door still stands;
//! and that nobody has to go. The alarm is always in words, light and sound together, so nobody needs
//! to hear it or to see its colour (docs/design/alien-invasions.md, section 6).
//!
//! It says what the world's own state says (`GuiState.world.attack`, engine/attacks.rs `settle`).

use egui::{CornerRadius, FontId, Painter, Pos2, Rect, Stroke, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_systems::attacks::Stage;

use crate::gui::areas::world::{AttackView, ControlsAre, ControlsView, FireView, GrowthView, JobView, ScareIs};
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
/// At a gun's controls they stand low, over the hotbar and the line above it: what comes is under the crosshair.
const JOB_UP: f32 = 100.0;
const JOB_W: f32 = 380.0;

/// The card's lines: its title, what is happening, what is known of them, and what a person may do about it. A line with
/// nothing to say is empty.
pub(crate) fn lines(a: &AttackView) -> [String; 4] {
    if let Some(c) = &a.controls {
        return controls_lines(a, c);
    }
    if let Some(g) = &a.growth {
        return growth_lines(a, g);
    }
    if let Some(f) = &a.fire {
        return fire_lines(a, f);
    }
    let who = |key: &'static str| tf(key, &[("who", &a.who), ("n", &a.about), ("place", &a.place), ("wants", &a.wants), ("percent", &((a.door * 100.0).ceil() as u32))]);
    let mut what = match a.stage {
        Stage::Warning if a.drill => tf("attack.card_drill_warning", &[("time", &time_left(a.left_s))]),
        Stage::Warning => tf("attack.card_warning", &[("sign", &a.sign), ("time", &time_left(a.left_s))]),
        Stage::Approach => who("attack.card_approach"),
        Stage::Breach => who(if a.eats { "attack.card_eaten" } else { "attack.card_breach" }),
        Stage::Inside => who("attack.card_inside"),
        Stage::Held => tf("attack.card_held", &[("who", &a.who), ("n", &a.about), ("place", &a.place), ("time", &time_left(a.left_s))]),
        Stage::Retreat => who("attack.card_retreat"),
    };
    if a.braces > 0 {
        humanity_core::words::add_sentence(&mut what, &tf("attack.braces", &[("n", &a.braces)]));
    }
    if let Some(c) = &a.opened {
        let says = match c.is {
            ControlsAre::In if a.braces > 0 => "attack.controls.braced",
            ControlsAre::In => "attack.controls.opens",
            _ => "attack.controls.opens_no_more",
        };
        humanity_core::words::add_sentence(&mut what, t(says));
    }
    if let Some((stand, of)) = a.watch {
        let says = if stand > 0 { tf("attack.watch", &[("n", &stand), ("of", &of)]) } else { t("attack.watch_none").to_string() };
        humanity_core::words::add_sentence(&mut what, &says);
    }
    use humanity_systems::attack_guns::GunIs;
    if let Some(g) = &a.gun {
        if let Some(says) = g.is.says() {
            humanity_core::words::add_sentence(&mut what, &tf(says, &[("gun", &g.name)]));
        }
        if let (Some(n), GunIs::On | GunIs::Hot) = (g.rounds, g.is) {
            humanity_core::words::add_sentence(&mut what, &tf("attack.gun_rounds", &[("n", &n)]));
        }
    }
    if let Some(s) = &a.scare {
        let says = match s.is {
            ScareIs::Free => None,
            ScareIs::Runs => Some("attack.scare_runs"),
            ScareIs::Drives => Some("attack.scare_drives"),
            ScareIs::Draws => Some("attack.scare_draws"),
            ScareIs::Nothing => Some("attack.scare_nothing"),
            ScareIs::NoPower => Some("attack.scare_no_power"),
        };
        if let Some(says) = says {
            humanity_core::words::add_sentence(&mut what, &tf(says, &[("name", &s.name), ("time", &time_left(s.left_s))]));
        }
    }
    if let Some(g) = a.gift.as_ref().filter(|g| g.out > 0) {
        let says = match g.draws {
            None => "attack.gift_out",
            Some(true) => "attack.gift_draws",
            Some(false) => "attack.gift_nothing",
        };
        humanity_core::words::add_sentence(&mut what, &tf(says, &[("n", &g.out)]));
    }
    if let Some(n) = a.cells {
        humanity_core::words::add_sentence(&mut what, &tf("attack.cells", &[("n", &n)]));
    }
    let mut choice = String::new();
    if a.out_s > 0.0 {
        let key = if a.drill { "attack.card_out" } else { "attack.card_rest" };
        humanity_core::words::add_sentence(&mut choice, &tf(key, &[("time", &time_left(a.out_s))]));
    } else if a.taken > 0.0 {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_taken", &[("percent", &((a.taken * 100.0).ceil() as u32))]));
    }
    // The long of it while there is time to read; once they are out, the short.
    let early = a.stage == Stage::Warning;
    if a.peaceful && !a.drill {
        humanity_core::words::add_sentence(&mut choice, t("attack.card_peaceful"));
    }
    humanity_core::words::add_sentence(&mut choice, t(match (a.drill, early) {
        (true, true) => "attack.card_drill",
        (true, false) => "attack.card_drill_short",
        (false, true) => "attack.card_choice",
        (false, false) => "attack.card_stay",
    }));
    if matches!(a.stage, Stage::Warning | Stage::Approach | Stage::Breach) {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_help", &[("key", &a.key)]));
    }
    if let Some(c) = a.opened.as_ref().filter(|c| c.is == ControlsAre::In) {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.controls.pull", &[("cabinet", &c.cabinet), ("key", &a.key)]));
    }
    if let Some(g) = a.gun.as_ref().filter(|g| g.is == GunIs::Off) {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.gun_off", &[("gun", &g.name), ("key", &a.key)]));
    }
    if let Some(s) = a.scare.as_ref().filter(|s| s.is == ScareIs::Free) {
        humanity_core::words::add_sentence(&mut choice, &tf(if a.stage == Stage::Held { "attack.scare_free_held" } else { "attack.scare_free" }, &[("names", &s.name), ("key", &a.key)]));
    }
    // While there is still time to go out and come back.
    if let Some(g) = a.gift.as_ref().filter(|_| a.stage == Stage::Warning) {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.gift_free", &[("names", &g.names)]));
    }
    if let Some(place) = &a.hurt_place {
        humanity_core::words::add_sentence(&mut choice, &tf("attack.card_hurt", &[("place", place), ("key", &a.key)]));
    }
    let title = if a.drill {
        "attack.title_drill"
    } else if a.stage == Stage::Warning {
        "attack.title_warning"
    } else if a.stage == Stage::Held {
        "attack.title_held"
    } else {
        "attack.title"
    };
    [tf(title, &[("place", &a.place)]), what, notes_line(a), choice]
}

/// What is known of their kind.
fn notes_line(a: &AttackView) -> String {
    let mut known = String::new();
    if let Some(n) = &a.notes {
        if n.again {
            humanity_core::words::add_sentence(&mut known, &tf("attack.notes_again", &[("who", &a.who)]));
        }
        if let Some(name) = &n.called {
            humanity_core::words::add_sentence(&mut known, &tf("attack.notes_called", &[("name", name)]));
        }
        if !n.known.is_empty() {
            humanity_core::words::add_sentence(&mut known, t("attack.notes_known"));
        }
        n.known.iter().for_each(|says| humanity_core::words::add_sentence(&mut known, says));
        if n.unknown > 0 {
            humanity_core::words::add_sentence(&mut known, &tf("attack.notes_unknown", &[("n", &n.unknown)]));
        }
    }
    known
}

/// The same of something that grows: how much there is of it, whether the air is damp enough for it, and what ends it.
fn growth_lines(a: &AttackView, g: &GrowthView) -> [String; 4] {
    use humanity_core::words::add_sentence;
    let time = time_left(a.left_s);
    let crew = a.stage == Stage::Retreat;
    let mut what = match a.stage {
        Stage::Warning if a.drill => tf("attack.growth.card_warning_drill", &[("time", &time)]),
        Stage::Warning => tf("attack.growth.card_warning", &[("sign", &a.sign), ("time", &time)]),
        _ => String::new(),
    };
    if crew {
        add_sentence(&mut what, &tf("attack.growth.card_crew", &[("n", &g.patches)]));
    } else {
        add_sentence(&mut what, &tf(if g.grows { "attack.growth.card_grows" } else { "attack.growth.card_shrinks" }, &[("n", &g.patches), ("damp", &g.damp)]));
    }
    if let Some(place) = &g.got_in {
        add_sentence(&mut what, &tf("attack.growth.card_in", &[("place", place)]));
    }
    match g.drier {
        Some((left_s, true)) => add_sentence(&mut what, &tf("attack.growth.card_drier_on", &[("time", &time_left(left_s))])),
        Some((_, false)) => add_sentence(&mut what, &tf("attack.scare_no_power", &[("name", &t("attack.scare.drier"))])),
        None => {}
    }
    if g.sprayed {
        add_sentence(&mut what, t("attack.growth.card_spray"));
    }
    let mut choice = String::new();
    if !crew {
        if let Some(least) = g.water {
            add_sentence(&mut choice, &tf("attack.growth.card_water", &[("least", &least), ("key", &a.key)]));
        }
        if g.drier.is_none() {
            add_sentence(&mut choice, t("attack.growth.card_drier"));
        }
        add_sentence(&mut choice, &tf("attack.growth.card_wipe", &[("key", &a.key)]));
        if a.stage == Stage::Inside {
            add_sentence(&mut choice, &tf(if a.drill { "attack.growth.card_ends_drill" } else { "attack.growth.card_ends" }, &[("time", &time)]));
        }
    }
    add_sentence(&mut choice, t(if a.drill { "attack.growth.card_safe_drill" } else { "attack.growth.card_safe" }));
    [tf(if a.drill { "attack.growth.title_drill" } else { "attack.growth.title" }, &[("place", &a.place)]), what, notes_line(a), choice]
}

/// The same of a fire drill: what is pretended, where the person has to go, and what they can do about it besides.
fn fire_lines(a: &AttackView, f: &FireView) -> [String; 4] {
    use humanity_core::words::add_sentence;
    use humanity_systems::drill_fire::Leaving;
    let title = tf("drill.fire.title", &[("place", &f.place)]);
    if a.stage == Stage::Warning {
        return [title, tf("drill.fire.card_warning", &[("time", &time_left(a.left_s))]), String::new(), t("drill.fire.card_safe").to_string()];
    }
    let mut what = String::new();
    add_sentence(&mut what, &if f.out { t("drill.fire.card_doused").to_string() } else { tf("drill.fire.card_burns", &[("smoke", &f.smoke)]) });
    match f.mine.leaving {
        Leaving::No => {}
        Leaving::Inside => add_sentence(&mut what, &tf("drill.fire.card_inside", &[("meet", &f.meet)])),
        Leaving::Out => add_sentence(&mut what, &tf("drill.fire.card_outside", &[("meet", &f.meet)])),
        Leaving::Counted => add_sentence(&mut what, t("drill.fire.card_counted")),
    }
    if f.inside > 1 {
        add_sentence(&mut what, &tf("drill.fire.card_count", &[("n", &f.counted), ("of", &f.inside)]));
    }
    let mut choice = String::new();
    if !f.out {
        add_sentence(&mut choice, &match (f.small, f.mine.bottle) {
            (true, true) => tf("drill.fire.card_bottle", &[("key", &a.key)]),
            (true, false) => tf("drill.fire.card_small", &[("key", &a.key)]),
            (false, _) => t("drill.fire.card_big").to_string(),
        });
    }
    add_sentence(&mut choice, t("drill.fire.card_safe"));
    [title, what, String::new(), choice]
}

/// The same of an attack that has nobody in it: how the cabinet stands, and the three things to do at it.
fn controls_lines(a: &AttackView, c: &ControlsView) -> [String; 4] {
    let time = time_left(a.left_s);
    let what = match c.is {
        ControlsAre::In if a.stage == Stage::Warning && a.drill => tf("attack.controls.card_warning_drill", &[("time", &time)]),
        ControlsAre::In if a.stage == Stage::Warning => tf("attack.controls.card_warning", &[("sign", &a.sign), ("time", &time)]),
        ControlsAre::In => tf(if a.drill { "attack.controls.card_inside_drill" } else { "attack.controls.card_inside" }, &[("time", &time)]),
        ControlsAre::Out => tf(if a.drill { "attack.controls.card_out_drill" } else { "attack.controls.card_out" }, &[("time", &time)]),
        ControlsAre::Starting(s) => tf("attack.controls.card_starting", &[("time", &time_left(s))]),
        ControlsAre::Clean => t("attack.controls.card_clean").to_string(),
    };
    let mut choice = tf("attack.controls.card_steps", &[("cabinet", &c.cabinet), ("key", &a.key)]);
    humanity_core::words::add_sentence(&mut choice, t(if a.drill { "attack.controls.card_safe_drill" } else { "attack.controls.card_safe" }));
    [tf(if a.drill { "attack.controls.title_drill" } else { "attack.controls.title" }, &[("place", &a.place)]), what, String::new(), choice]
}

/// What the person can do where they stand, or how far they are with it, and why it is done like that.
pub(crate) fn job_lines(j: &JobView) -> [String; 2] {
    let what = match j.done {
        Some(_) => tf("attack.job_going", &[("what", &j.what), ("time", &time_left(j.left_s)), ("key", &j.key)]),
        // Nothing to press: it only says how things are.
        None if j.key.is_empty() => j.what.clone(),
        None => tf("attack.job_prompt", &[("what", &j.what), ("key", &j.key)]),
    };
    [what, j.why.clone()]
}

/// Paint it under the crosshair, or low while one aims: the words on a card of their own, because the wall
/// behind them can be any colour, and a bar while the work goes on.
pub(crate) fn paint_job(painter: &Painter, theme: &Theme, screen: Rect, j: &JobView) {
    let center = screen.center();
    let inner = JOB_W - PAD * 2.0;
    let [what, why] = job_lines(j);
    let what = painter.layout(what, FontId::proportional(theme.font_size_body), theme.accent(), inner);
    let why = painter.layout(why, FontId::proportional(theme.font_size_small), theme.text_primary(), inner);
    let bar = if j.done.is_some() { BAR_H + 6.0 } else { 0.0 };
    let (what_h, why_h) = (what.size().y, why.size().y);
    let height = what_h + why_h + bar + 2.0 + PAD * 2.0;
    let top = if j.aiming { screen.bottom() - JOB_UP - height } else { center.y + JOB_DOWN };
    let card = Rect::from_min_size(Pos2::new(center.x - JOB_W * 0.5, top), Vec2::new(JOB_W, height));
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
    let edge = if a.stage == Stage::Warning || a.drill || a.nobody() { theme.warning() } else { theme.danger() };
    let width = WIDTH.min(screen.width() - 32.0).max(120.0);
    let inner = width - PAD * 2.0;
    let [title, what, known, choice] = lines(a);
    let mut galleys = vec![
        (painter.layout(title, FontId::proportional(theme.font_size_body), edge, inner), edge),
        (painter.layout(what, FontId::proportional(theme.font_size_small), theme.text_primary(), inner), theme.text_primary()),
        (painter.layout(choice, FontId::proportional(theme.font_size_small), theme.text_secondary(), inner), theme.text_secondary()),
    ];
    if !known.is_empty() {
        galleys.insert(2, (painter.layout(known, FontId::proportional(theme.font_size_small), theme.accent(), inner), theme.accent()));
    }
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
pub(crate) mod tests {
    use super::*;
    use crate::gui::areas::world::{GiftView, GunView, NotesView, ScareView};

    pub(crate) fn view(stage: Stage, left_s: f32) -> AttackView {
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
            peaceful: false,
            taken: 0.0,
            out_s: 0.0,
            hurt_place: None,
            watch: None,
            gun: None,
            scare: None,
            gift: None,
            eats: false,
            cells: None,
            notes: None,
            controls: None,
            opened: None,
            growth: None,
            fire: None,
            key: "E".into(),
        }
    }

    /// THE CARD SAYS HOW THE GUN IS: how to switch it on while it is off, and that it has no power when it
    /// has none. Where there is no gun it says nothing of one.
    /// RED 2026-12-23 with a gun that has no power shown as on: the card said that it was on.
    #[test]
    fn the_card_says_how_the_gun_is() {
        use humanity_systems::attack_guns::GunIs;
        let said = |gun: Option<GunIs>| lines(&AttackView { gun: gun.map(|is| GunView { name: "Yard gun".into(), is, rounds: Some(42) }), ..view(Stage::Breach, 10.0) }).join(" | ");
        assert!(!said(None).contains("gun"));
        assert!(said(Some(GunIs::Off)).contains("Yard gun is off") && said(Some(GunIs::Off)).contains("press E at its cabinet"), "{}", said(Some(GunIs::Off)));
        assert!(said(Some(GunIs::On)).contains("Yard gun is on: its lamp is green. Rounds left in it: 42."), "{}", said(Some(GunIs::On)));
        for (is, words) in [(GunIs::Hot, "too hot"), (GunIs::Empty, "Load it"), (GunIs::Jammed, "Clear it")] {
            assert!(said(Some(is)).contains(words), "{}", said(Some(is)));
        }
        assert!(said(Some(GunIs::NoPower)).contains("no power"), "{}", said(Some(GunIs::NoPower)));
    }

    /// THE CARD SAYS WHAT THEY MAKE OF THE HORN: where its switch is while none is on, then whether it drives them off or
    /// they take no notice, and that it has no power when it has none. With nothing over the door it says none of it.
    ///
    /// RED 2026-12-23 with the card says they take no notice.
    #[test]
    fn the_card_says_what_they_make_of_the_horn() {
        let said = |is: Option<ScareIs>| lines(&AttackView { scare: is.map(|is| ScareView { name: "The horn".into(), is, left_s: 21.4 }), ..view(Stage::Breach, 10.0) }).join(" | ");
        assert!(!said(None).contains("horn") && !said(None).contains("switch"));
        assert!(said(Some(ScareIs::Free)).contains("The horn") && said(Some(ScareIs::Free)).contains("press E"), "{}", said(Some(ScareIs::Free)));
        assert!(!said(Some(ScareIs::Runs)).contains("press E to switch"), "one runs at a time: {}", said(Some(ScareIs::Runs)));
        for (is, words) in [(ScareIs::Runs, "22 s"), (ScareIs::Drives, "drives them off"), (ScareIs::Draws, "lie in its light"), (ScareIs::Nothing, "no notice"), (ScareIs::NoPower, "no power")] {
            let s = said(Some(is));
            assert!(s.contains(words) && s.contains("The horn") && !s.contains('{') && !s.contains("attack."), "{s}");
        }
    }

    /// THE CARD SAYS THEY EAT THE DOOR where they do, for nobody hears that.
    ///
    /// RED 2026-12-23 with the card says they strike.
    #[test]
    fn the_card_says_they_eat_the_door() {
        let said = |eats: bool| lines(&AttackView { eats, ..view(Stage::Breach, 10.0) }).join(" | ");
        assert!(said(true).contains("eating through") && !said(false).contains("eating"), "{} / {}", said(true), said(false));
    }

    /// THE CARD SAYS WHAT IS KNOWN OF THEIR KIND, that they were here before when they were, and that there is more to learn.
    #[test]
    fn the_card_says_what_is_known_of_them() {
        let said = |notes: Option<NotesView>| lines(&AttackView { notes, ..view(Stage::Warning, 10.0) })[2].clone();
        assert_eq!((said(None), said(Some(NotesView::default()))), (String::new(), String::new()));
        let known = vec!["Keep behind it.".into(), "The horn drives it off.".into()];
        let s = said(Some(NotesView { known, unknown: 2, again: true, called: Some("Grorum".into()) }));
        assert!(s.contains("Hive Drone") && s.contains("Grorum") && s.contains("Keep behind it. The horn drives it off.") && s.contains('2') && !s.contains('{') && !s.contains("attack."), "{s}");
    }

    /// THE CARD SAYS THAT THE DOOR IS OPENED FOR THEM, and both things that stop that: a brace on it, and the cable at the cabinet. Once the
    /// cable is out it says that, and asks nobody to pull it.
    ///
    /// RED 2026-12-23 with each of: the card forgets the brace; the card asks for a cable that is out.
    #[test]
    fn the_card_says_who_opens_the_door() {
        let said = |is: Option<ControlsAre>, braces: u32| lines(&AttackView { opened: is.map(|is| ControlsView { is, cabinet: "the network cabinet".into() }), braces, ..view(Stage::Approach, 10.0) }).join(" | ");
        assert!(!said(None, 0).contains("cable"));
        let open = said(Some(ControlsAre::In), 0);
        assert!(open.contains("holds the door open") && open.contains("the network cabinet") && open.contains("press E") && open.contains("brace") && !open.contains('{'), "{open}");
        let braced = said(Some(ControlsAre::In), 2);
        assert!(!braced.contains("holds the door open") && braced.contains("as soon as the braces give") && braced.contains("the network cabinet"), "{braced}");
        for is in [ControlsAre::Out, ControlsAre::Starting(3.0), ControlsAre::Clean] {
            let shut = said(Some(is), 0);
            assert!(shut.contains("The cable is out") && !shut.contains("the network cabinet"), "{shut}");
        }
    }

    /// THE CARD SAYS HOW MANY OF A MACHINE'S CELLS STILL GLOW, for whoever cannot see them from where they are; of anything else it says
    /// nothing about cells.
    ///
    /// RED 2026-12-23 with the card says nothing of cells.
    #[test]
    fn the_card_says_how_much_a_machine_has_left() {
        let said = |cells: Option<u32>| lines(&AttackView { cells, ..view(Stage::Breach, 10.0) })[1].clone();
        assert!(!said(None).contains("cells"));
        assert!(said(Some(3)).contains("3 of the 4 cells") && !said(Some(3)).contains('{'), "{}", said(Some(3)));
    }

    /// THE CARD SAYS WHAT CAN BE PUT OUT FOR THEM while there is time for it, and once something is, what they make of it.
    #[test]
    fn the_card_says_what_can_be_put_out() {
        let said = |stage: Stage, out: u32, draws: Option<bool>| lines(&AttackView { gift: Some(GiftView { names: "Food, Water".into(), out, draws }), ..view(stage, 10.0) }).join(" | ");
        assert!(said(Stage::Warning, 0, None).contains("Food, Water"));
        assert!(!said(Stage::Breach, 0, Some(false)).contains("Food, Water"), "too late to go out");
        for (stage, draws, words) in [(Stage::Warning, None, "Put out for them: 3"), (Stage::Breach, Some(true), "draws them off"), (Stage::Breach, Some(false), "not what they came for")] {
            let s = said(stage, 3, draws);
            assert!(s.contains(words) && !s.contains('{') && !s.contains("attack."), "{s}");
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
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Held, Stage::Retreat] {
            let s = said(stage, 10.0);
            assert!(s.contains("goods door"), "{s}");
            assert!(!s.contains('{') && !s.contains("attack."), "a word or a slot is missing: {s}");
            assert_eq!(s.contains("Hive Drone"), stage != Stage::Warning, "who they are is known once they are out: {s}");
        }
    }

    /// WHOEVER FIGHTS CAN READ IT AT A GLANCE: with everything there is to say of a door that is being broken down, and nothing known yet
    /// of who breaks it, the card stays under a sixth of the screen's height and what can be done takes five lines at most. Where the
    /// settings are is said while there is time for it. Seen in the game 2026-12-23: thirteen lines of it over the door they came through.
    ///
    /// RED 2026-12-23 with the long of it while they fight.
    #[test]
    fn it_is_short_once_they_are_out() {
        use humanity_systems::attack_guns::GunIs;
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let full = |stage| AttackView {
            peaceful: true,
            braces: 1,
            watch: Some((4, 4)),
            gun: Some(GunView { name: "The yard gun".into(), is: GunIs::Off, rounds: None }),
            scare: Some(ScareView { name: "Horn, Floodlight, Water spray".into(), is: ScareIs::Free, left_s: 0.0 }),
            notes: Some(NotesView { unknown: 4, ..Default::default() }),
            ..view(stage, 10.0)
        };
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0));
        let mut height = 0.0;
        let _ = ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
            let [_, _, _, choice] = lines(&full(Stage::Breach));
            let rows = ctx.debug_painter().layout(choice.clone(), FontId::proportional(theme.font_size_small), theme.text_secondary(), WIDTH - PAD * 2.0).rows.len();
            assert!(rows <= 5, "{rows} lines: {choice}");
            height = paint(&ctx.debug_painter(), &theme, screen, &full(Stage::Breach), false).height();
        });
        assert!(height < 1080.0 / 6.0, "{height:.0} points high");
        let settings = |stage| lines(&full(stage))[3].contains("Settings > Gameplay");
        assert!(settings(Stage::Warning) && !settings(Stage::Breach));
    }

    /// A DRILL IS NEVER TAKEN FOR A REAL ONE: at every step its title and its words say it is practice,
    /// and a real one's never do. Whoever is marked out is told for how long.
    ///
    /// RED 2026-12-22 with the attack's own title over a drill: "Attack: the mall's goods door".
    #[test]
    fn a_drill_says_that_it_is_one() {
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Held, Stage::Retreat] {
            let real = lines(&view(stage, 10.0));
            let drill = lines(&AttackView { drill: true, who: "Raider".into(), ..view(stage, 10.0) });
            assert!(drill[0].contains("Drill") && drill[3].contains("practice"), "{drill:?}");
            assert!(!real.iter().any(|l| l.contains("Drill") || l.contains("practice")), "{real:?}");
            assert!(!drill.iter().any(|l| l.contains('{') || l.contains("attack.") || l.contains("Something is moving")), "{drill:?}");
            let out = lines(&AttackView { drill: true, out_s: 42.3, ..view(stage, 10.0) });
            assert!(out[3].contains("43 s") && !drill[3].contains("marked out for another"), "{out:?}");
        }
    }

    /// IN PEACEFUL THE CARD SAYS THAT NOBODY IS HURT, how much more you can take, and while you rest, for how long;
    /// in Combat it says none of it.
    ///
    /// RED 2026-12-23 with the card says nothing of peaceful.
    #[test]
    fn the_card_says_that_nobody_is_hurt() {
        let said = |peaceful, taken, out_s| lines(&AttackView { peaceful, taken, out_s, ..view(Stage::Approach, 10.0) }).join(" | ");
        assert!(!said(false, 0.0, 0.0).contains("cannot be hurt") && said(true, 0.0, 0.0).contains("cannot be hurt"));
        assert!(!said(true, 0.0, 0.0).contains('%') && said(true, 0.402, 0.0).contains("41%"), "{}", said(true, 0.402, 0.0));
        let rests = said(true, 0.0, 12.3);
        assert!(rests.contains("rest for another 13 s") && !rests.contains("marked out"), "{rests}");
    }

    /// WHO CAN BE HURT IS ON THE SCREEN on a server in Combat, beside any mode of play; not on a Peaceful one, nor in
    /// your own world, where you chose it yourself.
    ///
    /// RED 2026-12-23 with no word on the screen in combat.
    #[test]
    fn a_server_in_combat_is_marked_on_the_screen() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut gs = crate::gui::GuiState::default();
        let mut marked = |rules: Option<&str>, mode| {
            gs.prefs.settings.play_mode = mode;
            gs.prefs.settings.server_rules = rules.map(|l| crate::relay::storage::GameplayRules { levels: [("harm".to_string(), l.to_string())].into(), ..Default::default() });
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| crate::gui::pages::hud::draw(ctx, &theme, &mut gs, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO));
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, "COMBAT").map(|p| p.text)
        };
        use crate::config::PlayMode;
        assert_eq!(marked(None, PlayMode::Normal), None);
        assert_eq!(marked(Some("peaceful"), PlayMode::Normal), None);
        assert!(marked(Some("combat"), PlayMode::Normal).is_some());
        assert!(marked(Some("combat"), PlayMode::Creative).is_some_and(|t| t.contains("CREATIVE")));
    }

    /// SOMETHING IN THE CONTROLS HAS A CARD OF ITS OWN: how the cabinet stands, the three things to do at it with the person's own key,
    /// and that nobody can be hurt or shut in. It speaks of no attackers and of nothing to fight them with.
    ///
    /// RED 2026-12-23 with the card says a fight.
    #[test]
    fn something_in_the_controls_has_a_card_of_its_own() {
        let said = |is: ControlsAre, stage: Stage, drill: bool| {
            let controls = Some(ControlsView { is, cabinet: "the cabinet on the arcade".into() });
            lines(&AttackView { controls, drill, place: "the market".into(), scare: Some(ScareView { name: "The horn".into(), is: ScareIs::Free, left_s: 0.0 }), ..view(stage, 312.0) })
        };
        let all = [
            (ControlsAre::In, Stage::Warning, "5 min"),
            (ControlsAre::In, Stage::Inside, "5 min"),
            (ControlsAre::Out, Stage::Retreat, "The cable is out"),
            (ControlsAre::Starting(21.4), Stage::Retreat, "22 s"),
            (ControlsAre::Clean, Stage::Retreat, "can go back in"),
        ];
        for (is, stage, words) in all {
            for drill in [false, true] {
                let l = said(is, stage, drill);
                assert!(l[0].contains("the market") && l[1].contains(words), "{l:?}");
                assert!(l[3].contains("the cabinet on the arcade") && l[3].contains("press E") && l[3].contains("no door can hold you"), "{l:?}");
                assert_eq!((l[0].contains("Drill"), l[3].contains("practice")), (drill, drill), "{l:?}");
                assert!(!l.iter().any(|l| ["{", "attack.", "Hive Drone", "horn's", "switch", "Settings"].iter().any(|w| l.contains(w))), "{l:?}");
            }
        }
        assert!(said(ControlsAre::In, Stage::Warning, false)[1].contains("Something is moving."), "what somebody noticed");
        assert!(!said(ControlsAre::In, Stage::Warning, true)[1].contains("Something is moving."), "in a drill nobody noticed anything");
    }

    /// SOMETHING THAT GROWS HAS A CARD OF ITS OWN TOO: how much there is of it, how damp it is and whether it grows; what ends it, the
    /// water first where that has to be stopped; that it is in the market as well; and that it hurts nobody. The drier's switch is spoken of
    /// until it runs, and what the crew do once they are at it.
    ///
    /// RED 2026-12-23 with each of: the card says it grows on; the water last.
    #[test]
    fn something_that_grows_has_a_card_of_its_own() {
        let g = GrowthView { place: "the yard".into(), patches: 7, damp: 85, grows: true, got_in: None, water: None, sprayed: false, drier: None };
        let said = |g: &GrowthView, stage: Stage, drill: bool| {
            let l = lines(&AttackView { growth: Some(g.clone()), place: "the yard".into(), drill, scare: Some(ScareView { name: "The drier".into(), is: ScareIs::Free, left_s: 0.0 }), ..view(stage, 312.0) });
            assert!(l[0].contains("the yard") && l[3].contains("hurts nobody"), "{l:?}");
            assert_eq!((l[0].contains("Drill"), l[3].contains("practice")), (drill, drill), "{l:?}");
            assert!(!l.iter().any(|l| ["{", "attack.", "Hive Drone", "the horn", "Settings"].iter().any(|w| l.contains(w))), "{l:?}");
            l
        };
        for drill in [false, true] {
            let l = said(&g, Stage::Inside, drill);
            assert!(l[1].contains("Patches of it: 7. The air is 85% damp, and it grows.") && l[3].contains("The drier's switch") && l[3].contains("press E") && l[3].contains("5 min"), "{l:?}");
            assert!(!l[3].contains("Water still runs"), "{l:?}");
        }
        assert!(said(&g, Stage::Warning, false)[1].contains("Something is moving.") && !said(&g, Stage::Warning, true)[1].contains("Something is moving."));
        let l = said(&GrowthView { grows: false, damp: 45, drier: Some((61.0, true)), got_in: Some("the market".into()), ..g.clone() }, Stage::Inside, false);
        assert!(l[1].contains("it shrinks") && l[1].contains("The drier runs for another") && l[1].contains("in the market too") && !l[3].contains("The drier's switch"), "{l:?}");
        assert!(said(&GrowthView { drier: Some((61.0, false)), ..g.clone() }, Stage::Inside, false)[1].contains("no power"));
        assert!(said(&GrowthView { sprayed: true, ..g.clone() }, Stage::Inside, false)[1].contains("water spray"));
        let l = said(&GrowthView { water: Some(65), ..g.clone() }, Stage::Inside, false);
        assert!(l[3].starts_with("Water still runs") && l[3].contains("65%"), "the water comes first: {l:?}");
        let l = said(&g, Stage::Retreat, false);
        assert!(l[1].contains("The crew have dried the air") && !l[3].contains("press"), "{l:?}");
    }

    /// A FIRE DRILL HAS A CARD OF ITS OWN: when it begins; which door the smoke has shut and where to go next, each thing when it is its turn; how
    /// many are counted, where there is more than one; what to do with the extinguisher while it is small and that it is the crew's after that; and
    /// always that nothing burns and nobody has to take part.
    #[test]
    fn a_fire_drill_has_a_card_of_its_own() {
        use humanity_systems::drill_fire::{Leaving, Mine};
        let f = FireView { place: "the shop".into(), smoke: "the back door".into(), meet: "the square".into(), small: true, out: false, inside: 1, counted: 0, mine: Mine { leaving: Leaving::Inside, bottle: false } };
        let said = |f: FireView, stage: Stage| {
            let l = lines(&AttackView { fire: Some(f), place: "the shop".into(), drill: true, ..view(stage, 40.0) });
            assert!(l[0].contains("Fire drill") && l[0].contains("the shop") && l[3].contains("nothing burns") && l[3].contains("do not have to take part"), "{l:?}");
            assert!(!l.iter().any(|l| ["{", "attack.", "drill.", "Hive Drone", "Settings"].iter().any(|w| l.contains(w))), "{l:?}");
            l
        };
        let l = said(f.clone(), Stage::Warning);
        assert!(l[1].contains("begins in about") && !l[1].contains("the back door"), "{l:?}");
        let l = said(f.clone(), Stage::Inside);
        assert!(l[1].contains("smoke at the back door") && l[1].contains("Go out another way, then to the square") && !l[1].contains("Counted so far"), "{l:?}");
        assert!(l[3].contains("It is still small") && l[3].contains("press E"), "{l:?}");
        let of = |leaving, bottle| Mine { leaving, bottle };
        let l = said(FireView { mine: of(Leaving::Out, true), inside: 3, counted: 1, ..f.clone() }, Stage::Inside);
        assert!(l[1].contains("You are out. Go to the square") && l[1].contains("1 of 3") && l[3].contains("You have the extinguisher"), "{l:?}");
        let l = said(FireView { mine: of(Leaving::Counted, true), small: false, ..f.clone() }, Stage::Inside);
        assert!(l[1].contains("You have been counted") && l[3].contains("leave it to the crew") && !l[3].contains("press E"), "{l:?}");
        let l = said(FireView { mine: of(Leaving::No, false), small: false, out: true, ..f }, Stage::Inside);
        assert!(l[1].contains("The pretended fire is out") && !l[1].contains("Go ") && !l[3].contains("crew"), "{l:?}");
    }

    /// WHAT CAN BE DONE WITHOUT FIGHTING IS SAID while there is time for it, with the person's own key,
    /// and so is every brace that holds the door. At the door itself the words say what to press, then
    /// how long is left and how to stop, and always why it is done like that.
    ///
    /// RED 2026-12-22 with the help told of only in the warning: not a word of it while they came.
    #[test]
    fn the_jobs_are_said() {
        for stage in [Stage::Warning, Stage::Approach, Stage::Breach, Stage::Inside, Stage::Held, Stage::Retreat] {
            let hurt = AttackView { hurt_place: Some("the food hall".into()), ..view(stage, 10.0) };
            assert!(lines(&hurt)[3].contains("The hurt are in the food hall") && !lines(&view(stage, 10.0))[3].contains("hurt are"));
            let a = AttackView { braces: 2, key: "Q".into(), ..view(stage, 10.0) };
            let s = lines(&a).join(" | ");
            assert_eq!(s.contains("press Q"), matches!(stage, Stage::Warning | Stage::Approach | Stage::Breach), "{s}");
            assert!(s.contains("Braces holding it: 2."), "{s}");
        }
        let job = JobView { at: humanity_systems::attack_jobs::Target::Door("w".into()), what: "Brace the door".into(), why: "Because.".into(), key: "Q".into(), left_s: 6.2, done: None, sparks: false, aiming: false };
        assert_eq!(job_lines(&job), ["[Q] Brace the door", "Because."]);
        assert_eq!(job_lines(&JobView { done: Some(0.4), ..job })[0], "Brace the door: 7 s left. Press Q or step away to stop.");
    }

    /// AT A GUN'S CONTROLS NOTHING STANDS IN THE LINE OF SIGHT: what comes at the door runs up the picture
    /// from the crosshair down, so the words are low then, over the hotbar; at a door or a cabinet they
    /// are under the crosshair as before.
    /// RED 2026-12-23 as it was in the game: "[E] Let the gun guard by itself again" across the yard.
    #[test]
    fn at_a_guns_controls_the_words_stand_low() {
        let theme = crate::gui::theme::load_theme();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0));
        let at = |aiming| {
            let ctx = crate::gui::headless::context();
            crate::gui::fonts::install_font_fallbacks(&ctx);
            let j = JobView { at: humanity_systems::attack_jobs::Target::Gun("yard".into()), what: "Let it guard".into(), why: "Look around to turn it.".into(), key: "E".into(), left_s: 0.0, done: None, sparks: false, aiming };
            let out = ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| paint_job(&ctx.debug_painter(), &theme, screen, &j));
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, "[E] Let it guard").expect("it is said").rect
        };
        assert!(at(false).top() < screen.center().y + 100.0, "{:?}", at(false));
        assert!(at(true).top() > screen.bottom() * 0.78 && at(true).bottom() < screen.bottom() - 82.0, "{:?}", at(true));
    }

    /// ONE KEY, ONE PROMPT: beside somebody hurt the chair they sit on is within reach too, and so may be
    /// other things. E treats them, so nothing else says what E would do; a vehicle still does, which
    /// takes the key first. With nothing to do about an attack, all of them are said as before.
    ///
    /// RED 2026-12-23 with the prompts as they were: "[E] open Chair" over "[E] Dr. Kel: Wash the bite".
    /// Red again 2026-12-23 with it is said while e does something else.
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
        gs.world.giving.prompt = "[E] Pick up Rope".into();
        let others = ["[E] Pick up Rope", "[E] open Chair", "[E] open door", "[E] open Chest", "[E] Take back your pack", "[E] collect Egg"];
        let said = |gs: &mut crate::gui::GuiState, text: &str| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| crate::gui::pages::hud::draw(ctx, &theme, gs, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO));
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, text).is_some()
        };
        said(&mut gs, "");
        for o in others {
            assert!(said(&mut gs, o), "{o} is said when there is no attack");
        }
        gs.world.attack_job = Some(JobView { at: humanity_systems::attack_jobs::Target::Hurt("Dr. Kel".into()), what: "Dr. Kel: Wash the bite".into(), why: "Because.".into(), key: "E".into(), left_s: 6.2, done: None, sparks: false, aiming: false });
        assert!(said(&mut gs, "[E] Dr. Kel: Wash the bite") && said(&mut gs, "[E] drive Rover"));
        for o in others {
            assert!(!said(&mut gs, o), "{o} is not what E does here");
        }
        gs.world.attack_job = None;
        gs.world_people.npc_prompt = "[E] Talk to Vex".into();
        assert!(said(&mut gs, "[E] Talk to Vex"));
        gs.world.attack_job = Some(JobView { at: humanity_systems::attack_jobs::Target::Hurt("Dr. Kel".into()), what: "w".into(), why: "w".into(), key: "E".into(), left_s: 6.2, done: None, sparks: false, aiming: false });
        assert!(!said(&mut gs, "[E] Talk to Vex"));
    }
}
