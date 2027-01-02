//! A knock at a home, as the two people see it (docs/design/who-may-come-in.md, section 3): what the crosshair says at a
//! gate, what whoever knocked reads, and the card "Bo is at your door". Where a gate is, the E press and
//! the messages are engine/home_door.rs.
//!
//! The server never answers a knock, so this clock is the only thing that says "Nobody answers", after the same half
//! minute whether the person is away, busy, or pressed "Not now".

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::RichText;
use humanity_core::i18n::{t, tf, tn};
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_core::person::Person;
use humanity_ship::indoors::Indoors;
use humanity_ship::starts::{ANSWER_KNOCK_S, KNOCK_AGAIN_S};

use super::theme::Theme;
use super::widgets::window_fit::Fitted as _;
use super::widgets::Button;
use super::GuiState;

/// How long whoever knocked waits before "Nobody answers".
pub const WAIT: Duration = Duration::from_secs(30);
/// The card goes this long before the server would no longer open after that knock, seconds.
const EARLY_S: f64 = 5.0;
/// After "Not now", no knock of that person is heard for so long.
const QUIET: Duration = Duration::from_secs(600);
/// The most people the card counts.
const MOST: usize = 20;

/// Somebody at my door.
#[derive(Debug, Clone, PartialEq)]
pub struct AtDoor {
    pub who: Person,
    until: Instant,
}

/// A knock of mine.
#[derive(Debug, Clone, PartialEq)]
struct Knocked {
    plot: String,
    at: Instant,
    /// Neither let in nor told that nobody answers.
    waiting: bool,
}

#[derive(Debug, Default)]
pub struct HomeDoor {
    /// The home I stand before, whose door is not open to me: its plot.
    pub gate: Option<String>,
    /// What the crosshair says there.
    pub prompt: String,
    /// When the home before me was last looked for (engine/home_door.rs).
    pub looked: Option<Instant>,
    knocked: Option<Knocked>,
    /// Who is at my door, the first to knock first.
    at_mine: Vec<AtDoor>,
    /// Who heard "Not now", and until when no knock of theirs is heard.
    quiet: Vec<(String, Instant)>,
    /// What I said on the card: about whom, and whether they may come in.
    pub said: Option<(AtDoor, bool)>,
    /// Who is in my home now, as the server last said (the Household card asks).
    pub inside: Vec<Person>,
    /// Whom I showed out since I came into the world.
    pub shown_out: Vec<Person>,
    /// Whom I saw in my home since I came into the world, for the count on the Household card. It is told to nobody and written nowhere.
    pub visited: std::collections::BTreeSet<String>,
    /// When who is in my home was last looked for.
    pub home_looked: Option<Instant>,
    /// Where my house stands on my plot (humanity_ship::indoors), and of which build of the ship (`BuildUi::ship_rev`) that is so.
    pub house: Option<(u64, Arc<Indoors>)>,
    /// The same, as the server was told.
    pub house_told: Option<(String, Arc<Indoors>)>,
}

impl HomeDoor {
    /// One knock a minute, at whichever door: the server hears no more.
    pub fn may_knock(&self, now: Instant) -> bool {
        self.knocked.as_ref().is_none_or(|k| now.duration_since(k.at).as_secs_f64() >= KNOCK_AGAIN_S)
    }

    pub fn knock(&mut self, plot: String, now: Instant) {
        self.knocked = Some(Knocked { plot, at: now, waiting: true });
    }

    /// The door I knocked at opens. False when I did not knock there: then nothing was asked, and nothing is said.
    pub fn opens(&mut self, plot: &str) -> bool {
        let mine = self.knocked.as_mut().filter(|k| k.plot == plot);
        mine.map(|k| k.waiting = false).is_some()
    }

    /// Whether it is time to say that nobody answers; once for each knock.
    pub fn nobody_answers(&mut self, now: Instant) -> bool {
        let late = self.knocked.as_mut().filter(|k| k.waiting && now.duration_since(k.at) >= WAIT);
        late.map(|k| k.waiting = false).is_some()
    }

    /// Somebody knocks at my door. True when it is to be heard: they are not there already, and I have not just said
    /// "Not now" to them.
    pub fn heard(&mut self, who: Person, now: Instant) -> bool {
        self.tidy(now);
        if self.quiet.iter().any(|(k, _)| *k == who.who) {
            return false;
        }
        let until = now + Duration::from_secs_f64(ANSWER_KNOCK_S - EARLY_S);
        if let Some(there) = self.at_mine.iter_mut().find(|a| a.who.who == who.who) {
            there.until = until;
            return false;
        }
        if self.at_mine.len() < MOST {
            self.at_mine.push(AtDoor { who, until });
        }
        true
    }

    /// Who the card is about, and how many more are at my door.
    pub fn at_mine(&self) -> Option<(&AtDoor, usize)> {
        self.at_mine.first().map(|a| (a, self.at_mine.len() - 1))
    }

    fn say(&mut self, may: bool, now: Instant) {
        if self.at_mine.is_empty() {
            return;
        }
        let who = self.at_mine.remove(0);
        if !may {
            self.quiet.push((who.who.who.clone(), now + QUIET));
        }
        self.said = Some((who, may));
    }

    pub fn tidy(&mut self, now: Instant) {
        self.at_mine.retain(|a| a.until > now);
        self.quiet.retain(|(_, until)| *until > now);
    }

    /// Out of the shared world: nobody stands at any door. Who heard "Not now" stays unheard when I come back.
    pub fn left(&mut self) {
        *self = HomeDoor { quiet: std::mem::take(&mut self.quiet), ..Default::default() };
    }
}

/// The card: who is at my door, "Let them in" and "Not now". In the urgent band, as a call's card is, and it takes neither
/// the mouse nor the keys from whoever is playing: it says which key frees the mouse. While a call rings it waits.
pub fn draw_card(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some((who, more)) = state.homes.door.at_mine() else { return };
    if state.calls.call_incoming.is_some() {
        return;
    }
    let (name, now) = (who.who.called().to_string(), Instant::now());
    let in_world = state.shell.active_page == super::GuiPage::None;
    let free = pretty_key_name(state.prefs.keybinds.pair(GameAction::FreeCursor).0);
    let top = super::layers::urgent_top(ctx, theme, state.shell.active_page) + if state.calls.call_active.is_some() { 64.0 } else { 0.0 };
    let mut said = None;
    super::layers::window(ctx, egui::Id::unique("home_door"), t("home_door.title"), super::layers::Layer::Urgent)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, top])
        .fixed_size(egui::Vec2::new(340.0, 0.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            super::widgets::emoji::label(ui, RichText::new(tf("home_door.knocks", &[("name", &name)])).size(theme.font_size_body).color(theme.text_primary()));
            if more > 0 {
                ui.label(RichText::new(tn("home_door.more", more as i64, &[])).size(theme.font_size_small).color(theme.text_secondary()));
            }
            ui.add_space(theme.spacing_sm);
            ui.horizontal(|ui| {
                if Button::primary(t("home_door.let_in")).hint("home_door.let_in_hint").show(ui, theme) {
                    said = Some(true);
                }
                if Button::secondary(t("home_door.not_now")).hint("home_door.not_now_hint").show(ui, theme) {
                    said = Some(false);
                }
            });
            if in_world {
                ui.label(RichText::new(tf("home_door.free_mouse", &[("key", &free)])).size(theme.font_size_small).color(theme.text_muted()));
            }
        });
    if let Some(may) = said {
        state.homes.door.say(may, now);
    }
    // It goes by itself after a while.
    ctx.request_repaint_after(Duration::from_secs(1));
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn s(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    /// WHOEVER KNOCKS READS THE SAME after the same half minute whatever happened inside, once; one knock a minute; and a door
    /// that opens where I did not knock says nothing.
    #[test]
    fn nobody_answers_after_half_a_minute_and_once() {
        let (mut d, now) = (HomeDoor::default(), Instant::now());
        assert!(d.may_knock(now) && !d.nobody_answers(now));
        d.knock("r0-30-0".into(), now);
        assert!(!d.may_knock(now + s(59)) && d.may_knock(now + s(60)));
        assert!(!d.nobody_answers(now + s(29)));
        assert!(d.nobody_answers(now + s(30)));
        assert!(!d.nobody_answers(now + s(31)), "said once");
        assert!(d.opens("r0-30-0"), "later than that, it may still open");

        d.knock("r0-30-0".into(), now + s(60));
        assert!(!d.opens("r0-28-0"));
        assert!(d.opens("r0-30-0"));
        assert!(!d.nobody_answers(now + s(200)), "somebody did");
    }

    /// AT MY DOOR: one card, the first to knock first; a second knock of theirs is not heard again; "Not now" keeps that
    /// person quiet for ten minutes, also when I leave the world and come back; and a card goes by itself while the server
    /// would still open.
    #[test]
    fn the_first_to_knock_is_asked_about_first_and_not_now_is_quiet() {
        let (mut d, now) = (HomeDoor::default(), Instant::now());
        let [bo, cy] = [("bo", "Bo"), ("cy", "Cy")].map(|(who, name)| Person { who: who.into(), name: Some(name.into()), ..Default::default() });
        assert!(d.heard(bo.clone(), now) && d.heard(cy.clone(), now) && !d.heard(bo.clone(), now + s(1)));
        assert_eq!(d.at_mine().map(|(a, more)| (a.who.clone(), more)), Some((bo.clone(), 1)));
        d.say(false, now + s(2));
        assert_eq!(d.said.take().map(|(a, may)| (a.who, may)), Some((bo.clone(), false)));
        d.say(true, now + s(2));
        assert_eq!(d.said.take().map(|(a, may)| (a.who, may)), Some((cy.clone(), true)));
        d.say(true, now + s(2));
        assert!(d.said.is_none() && d.at_mine().is_none(), "nobody is left");

        assert!(d.heard(cy, now + s(60)), "she may knock again");
        d.left();
        assert!(d.at_mine().is_none());
        assert!(!d.heard(bo.clone(), now + s(600)) && d.at_mine().is_none(), "he heard Not now");
        assert!(d.heard(bo, now + s(602)), "ten minutes ago");
        let last = now + s(602) + Duration::from_secs_f64(ANSWER_KNOCK_S);
        d.tidy(last - s(6));
        assert!(d.at_mine().is_some());
        d.tidy(last - s(4));
        assert!(d.at_mine().is_none(), "gone before the server stops opening");
        for n in 0..2 * MOST {
            d.heard(Person { who: format!("k{n}"), ..Default::default() }, now + s(2000));
        }
        assert_eq!(d.at_mine().map(|(_, more)| more), Some(MOST - 1));
    }
}
