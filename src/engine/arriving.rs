//! COMING ABOARD A SHARED WORLD: a plain picture until there is something to see (BUG-847, 2026-12-28).
//!
//! WHAT HAPPENED. Somebody new to a server stood in the town square and saw almost nothing for its first seconds: the great
//! map glowing in the dark. Nothing was wrong with the light. The server had said where they arrive, and the game stood them
//! there at once, while the houses round the square, the gardens and the light in the halls were still being made beside
//! the frame (engine/surroundings.rs, plant_pass.rs, renderer/room_probes.rs). Before that, for as long as the server took
//! to answer, they stood in a home that was then taken from under them, with a frame of two seconds while it was put away.
//!
//! WHAT IS DRAWN INSTEAD: the page's own colour over the world, the ship's name, one line that says what is going on and a
//! bar. The world is drawn beneath it all along, so the picture is taken away from a place that stands, with its light
//! gathered and the eyes used to it. The chat, the notices and a question (the privacy level) are drawn over it as ever.
//!
//! Since 2027-01-02 also over a world of one's own, for somebody new who is stood on its square (engine/newcomer.rs).
//!
//! WHEN: from the first frame in a world whose server has yet to say where you live, unless this save knows its plot there
//! (then the home that stands is the one you stay in); and from a welcome that moves you, if the picture was not up. Never
//! again on that server while you stay, so a lost connection hides nothing.
//!
//! NEVER FOR LONG: a server gets `ANSWER_WITHIN` to answer and the town `TOWN_WITHIN` to stand, then the world is shown as it
//! is. Together they are shorter than a rig's picture waits (`ipc::CAPTURE_SETTLE_LONGEST`).

use std::time::{Duration, Instant};

use crate::engine::state::EngineState;

/// How long a server's answer is waited for before the world is shown as it is.
pub(crate) const ANSWER_WITHIN: Duration = Duration::from_secs(8);
/// How long the town round you is waited for, from the welcome on.
pub(crate) const TOWN_WITHIN: Duration = Duration::from_secs(10);
/// Frames the light in the halls gets to gather once the town stands: the bounced light starts from a first guess
/// (renderer/room_probes.rs) and most of it is there after this many.
const LIGHT_FRAMES: u32 = 30;

/// What is being waited for, in the order it comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// The server has yet to say where you arrive.
    Answer,
    /// The homes round you and their gardens are being made.
    Town,
    /// The light gathers in the halls and the eyes get used to it.
    Light,
}

impl Step {
    pub(crate) const ALL: [Step; 3] = [Step::Answer, Step::Town, Step::Light];

    /// The key of the line that says it.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Step::Answer => "arriving.answer",
            Step::Town => "arriving.town",
            Step::Light => "arriving.light",
        }
    }

    /// How far along the bar is while it is waited for.
    pub(crate) fn share(self) -> f32 {
        self as usize as f32 / Self::ALL.len() as f32
    }
}

/// What the picture is decided by, one frame.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Signs {
    /// In a world, no page over it and the picker shut (`GuiState::in_a_world`).
    pub in_world: bool,
    /// There is a server to ask where the person lives, and it has not refused them.
    pub asked: bool,
    /// Somebody new in a world of their own, just stood on its square (engine/newcomer.rs): no server is asked.
    pub new_here: bool,
    /// This server has welcomed the person aboard since they came to it (`home_plot::is_arrival` is over).
    pub arrived: bool,
    /// The save knows its plot on this server, so the home that stands is the one they stay in.
    pub plot_known: bool,
    /// The last welcome left them standing where they stood.
    pub stayed: bool,
    /// The homes round them stand, and their plants, a garden beside them if only as it looks from afar.
    pub town: bool,
    /// The eyes have found the view.
    pub eyes: bool,
}

/// The picture while you come aboard (`EngineState::arriving`).
#[derive(Debug, Default)]
pub(crate) struct Arriving {
    /// Since when it is up; None while it is not.
    since: Option<Instant>,
    /// Since when the person has been aboard, while it is up.
    aboard: Option<Instant>,
    /// Frames since the town stood; None until it does.
    gathering: Option<u32>,
    /// Whether the person had been welcomed on the frame before.
    was_arrived: bool,
    /// The server was given its time and said nothing: not again until it answers, or every page shut would wait for it anew.
    unanswered: bool,
    /// They stood in a world at the last step.
    inside: bool,
    /// Somebody new stands in a world of their own and has yet to see it (`somebody_new`).
    new_here: bool,
}

/// What the frame has to do for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Do {
    Nothing,
    /// The view the eyes were used to is gone: they look afresh (`Eyes::cut`).
    CutEyes,
}

impl Arriving {
    /// One frame further.
    pub(crate) fn step(&mut self, s: &Signs, now: Instant) -> Do {
        let just_arrived = s.arrived && !self.was_arrived;
        self.was_arrived = s.arrived;
        if !s.in_world {
            *self = Self { was_arrived: s.arrived, unanswered: self.unanswered, new_here: self.new_here, ..Self::default() };
            return Do::Nothing;
        }
        self.inside = true;
        if just_arrived {
            self.unanswered = false;
        }
        if self.since.is_none() {
            let waits = s.asked && !s.arrived && !s.plot_known && !self.unanswered;
            if !waits && !(just_arrived && !s.stayed) && !s.new_here {
                return Do::Nothing;
            }
            self.since = Some(now);
        }
        if !s.arrived && !s.new_here {
            // Refused, alone after all, or no answer in time: the world as it is.
            let late = self.since.is_some_and(|t| now.duration_since(t) >= ANSWER_WITHIN);
            if late || !s.asked {
                self.unanswered = late;
                self.since = None;
            }
            return Do::Nothing;
        }
        let aboard = *self.aboard.get_or_insert(now);
        let late = now.duration_since(aboard) >= TOWN_WITHIN;
        self.gathering = match self.gathering {
            None => s.town.then_some(0),
            Some(n) => Some(n.saturating_add(1)),
        };
        let act = if self.gathering == Some(LIGHT_FRAMES) { Do::CutEyes } else { Do::Nothing };
        // The frame that cuts the eyes still reads them as they were.
        if late || (s.eyes && self.gathering.is_some_and(|n| n > LIGHT_FRAMES)) {
            log::info!("[Arriving] the world is shown {:.1} s after the welcome{}", now.duration_since(aboard).as_secs_f32(), if late { ", as it is: the town took too long" } else { "" });
            (self.since, self.aboard, self.gathering, self.new_here) = (None, None, None, false);
        }
        act
    }

    /// Somebody new was stood on the square of a world of their own: the picture is up until the town round them stands, as it is
    /// for whoever comes aboard a shared one.
    pub(crate) fn somebody_new(&mut self) {
        self.new_here = true;
    }

    /// Whether they are in a world, `in_world`, and no step has seen it yet: nothing knows then whether the picture belongs over it.
    fn has_yet_to_look(&self, in_world: bool) -> bool {
        in_world && !self.inside
    }

    /// What is waited for while the picture is up; None once the world shows.
    pub(crate) fn waits_for(&self) -> Option<Step> {
        self.since?;
        Some(match (self.aboard, self.gathering) {
            (None, _) => Step::Answer,
            (Some(_), None) => Step::Town,
            (Some(_), Some(_)) => Step::Light,
        })
    }
}

/// Before the frame is drawn (engine/frame_ui_run.rs): a step of its own for the first frame of a world. The world loads after the
/// frame's own step, and the next frame takes seconds, the town being moved round a guest: until then the screen showed open space.
pub(crate) fn before_the_first_look(state: &mut EngineState) {
    if state.arriving.has_yet_to_look(in_world(state)) {
        step(state);
    }
}

/// Once a frame, after the homes round you and their plants had their turn (engine/hot_reload_gates.rs).
pub(crate) fn step(state: &mut EngineState) {
    let signs = signs(state);
    if state.arriving.step(&signs, Instant::now()) == Do::CutEyes {
        if let Some(g) = state.gpu.as_mut() {
            g.renderer.eyes.cut();
        }
    }
}

fn in_world(state: &EngineState) -> bool {
    state.gui_state.in_a_world(state.world_loaded) && (!state.gui_state.world_people.copresence_solo || new_here(state))
}

/// Somebody new has yet to see the world of their own they were stood in, and they still are in it.
fn new_here(state: &EngineState) -> bool {
    state.arriving.new_here && matches!(state.gui_state.player.save_slot, humanity_systems::persistence::SaveSlot::Offline)
}

fn signs(state: &EngineState) -> Signs {
    let new_here = new_here(state);
    let gui = &state.gui_state;
    // An arrival outlasts a lost connection and a page over the world, so the picture never comes back for one.
    let arrived = !crate::engine::home_plot::is_arrival(state.home_arrived_on.as_deref(), &gui.active_server_key());
    let in_world = in_world(state);
    if !in_world || arrived && state.arriving.was_arrived && state.arriving.since.is_none() && !new_here {
        return Signs { in_world, arrived, ..Signs::default() }; // no picture up and none can come: most frames of a session
    }
    Signs {
        in_world,
        new_here,
        asked: gui.chat.ws_client.is_some() && gui.world_people.copresence_refused_note.is_none(),
        arrived,
        plot_known: gui.build.ship_structure.as_ref().is_some_and(|s| !s.home_is_away()) && humanity_systems::persistence::live_save::active_home().ship_place.is_some(),
        stayed: state.last_welcome == Some("stay"),
        town: crate::engine::surroundings::stand_here(state) && state.garden_draw.plants.all_stand(),
        eyes: state.gpu.as_ref().map_or(true, |g| g.renderer.eyes.settled()),
    }
}

/// The picture: the page's colour, the ship's name, what is going on, a bar.
pub(crate) fn draw(ctx: &egui::Context, theme: &crate::gui::theme::Theme, ship: &str, step: Step) {
    use crate::gui::layers::{painter, Layer};
    use humanity_core::i18n::{t_dyn, tf};
    let all = ctx.content_rect();
    let p = painter(ctx, egui::Id::unique("arriving"), Layer::Page);
    p.rect_filled(all, 0.0, theme.bg_primary());
    let (mid, gap) = (all.center(), theme.spacing_md);
    let line = |y: f32, words: String, size: f32, colour: egui::Color32| {
        p.text(egui::pos2(mid.x, y), egui::Align2::CENTER_CENTER, words, egui::FontId::proportional(size), colour);
    };
    // Each line's middle: half of both sizes and a gap from the next.
    let (title, body) = (theme.font_size_title * 0.5, theme.font_size_body * 0.5);
    line(mid.y - title - gap - body, tf("arriving.title", &[("ship", &ship)]), theme.font_size_title, theme.text_primary());
    line(mid.y, t_dyn(step.words()).to_string(), theme.font_size_body, theme.text_secondary());
    let half = egui::vec2((gap * 12.0).min(all.width() * 0.4), theme.spacing_xs * 0.5);
    let bar = egui::Rect::from_center_size(egui::pos2(mid.x, mid.y + body + gap), half * 2.0);
    p.rect_filled(bar, half.y, theme.bg_tertiary());
    let to = egui::pos2(bar.left() + bar.width() * (step.share() + 1.0 / Step::ALL.len() as f32), bar.bottom());
    p.rect_filled(egui::Rect::from_min_max(bar.min, to), half.y, theme.accent());
}

#[cfg(test)]
#[path = "arriving_tests.rs"]
mod tests;
