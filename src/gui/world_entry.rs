//! Whether the person is in a world, and the world held still and quiet until they are (BUG-253,
//! 2026-11-06).
//!
//! The operator, 2026-11-05, with a screenshot of the Who / Where picker and four garden toasts
//! over it ("The sunflower plants in oilbed 8 are flowering, and indoors nothing carries their
//! pollen..."): "I hadn't entered the world yet. I clicked to view characters. Then the game seems
//! to have launched as per the bottom middle popups."
//!
//! WHAT HAPPENED. The home's save is put on the world at startup (lib.rs, so the pages can show
//! the character's things), Play loads the 3D world behind the picker (its stage), and the picker
//! loads the character it preselects onto that world (engine/save_slot.rs `apply_pending_load`)
//! with the offline catch-up. The world's systems ticked every frame from startup, and what they
//! said went straight to toasts: the farm's first step told the flowering beds that nothing
//! pollinates them, over the picker, before the person had chosen to enter anything.
//!
//! THE RULE: nothing of a world runs or speaks before the person enters it.
//! - The world RUNS once the person has stood in it this session (`world_entered`), and not while
//!   the character picker is open, where they choose which world to enter (`note_world_frame`).
//!   Held, its systems still take what a page asks of them (a transfer on the Avatar page) but
//!   no time passes for them: nothing grows, ages, flies, wears or is eaten (engine/world_hold.rs).
//! - What the world SAYS while held waits (`world_notice`, `held_world_notices`) and is shown on
//!   the frame the person enters. A system's REPLY to what the person did on a page (a craft
//!   refused at an unpowered station, a Plant press with no seed) is not the world speaking: it is
//!   shown at once (`reply_notice`, BUG-258), the system marking it a reply by writing it on the
//!   replies channel (humanity_systems::notices), never by its words. A save loaded onto the world while it is held drops what the
//!   world before it said (`drop_held_world_notices`: that world is gone), and the farm tells the
//!   loaded world's beds again (farming's resume).
//! - No time is lost: a save written while the world is held is stamped with the moment the world
//!   is current to, so the next load's catch-up counts the held time as time away (save_load.rs
//!   `WorldHold`).

use crate::gui::{GuiPage, GuiState};

/// The home's lines wait at most this long for a server's answer, seconds: a person in the line for a full world, or on
/// a server that never answers, stands in their own home meanwhile.
const HOME_ANSWER_WITHIN_S: u64 = 30;

/// A line held back for later, and whether it is about the person's own home (`home_notice`).
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub line: String,
    pub home: bool,
}

impl std::ops::Deref for Held {
    type Target = str;
    fn deref(&self) -> &str {
        &self.line
    }
}

impl GuiState {
    /// Whether the character picker is open: Play's Who / Where (showroom mode 0), or its Edit
    /// look (whose Done goes back to the picker). The wardrobe and the mirror in the home are not.
    pub fn picker_open(&self) -> bool {
        self.build.showroom_active && (self.build.showroom_mode == 0 || self.build.showroom_return_to_picker)
    }

    /// Whether the person stands in a world now: loaded, no page over it, the picker closed.
    pub fn in_a_world(&self, world_loaded: bool) -> bool {
        world_loaded && self.shell.active_page == GuiPage::None && !self.picker_open()
    }

    /// Once a frame, before the world's systems tick: whether the world runs this frame. The first
    /// frame the person stands in a world marks it entered; from then on it runs, except while the
    /// picker is open (a page over the world after entering does not stop it, as it never has). On
    /// a frame it runs, what it said while it was held is shown.
    pub fn note_world_frame(&mut self, world_loaded: bool) -> bool {
        if self.in_a_world(world_loaded) {
            self.world.world_entered = true;
        }
        self.world.world_running = self.world.world_entered && !self.picker_open();
        let answered = self.world_people.copresence_solo
            || self.homes.household.welcomed
            || self.world_people.copresence_refused_note.is_some()
            || self.chat.ws_client.is_none();
        self.world.home_asked_since = (self.world.world_running && !answered).then(|| self.world.home_asked_since.unwrap_or_else(std::time::Instant::now));
        // Not while a popup asks for a decision (BUG-316): the question first.
        if self.world.world_running && !self.shell.decision_open && !self.chat.held_world_notices.is_empty() {
            for held in std::mem::take(&mut self.chat.held_world_notices) {
                if held.home {
                    self.home_notice(held.line);
                } else {
                    self.shell.pending_notices.push(held.line);
                }
            }
        }
        self.world.world_running
    }

    /// Whether the person's home is put away: they are a guest in a shared world, and no home of theirs stands
    /// aboard (engine/home_plot.rs `WelcomeHome::Guest`).
    pub fn home_put_away(&self) -> bool {
        self.build.ship_structure.as_ref().is_some_and(|s| s.home_is_away())
    }

    /// A reply to something the person just did on a page (a craft refused at an unpowered station,
    /// a Plant press with no seed): shown now, in a world or not. Not the world speaking on its own,
    /// so the hold above does not apply (BUG-258; the system that says it marks it a reply,
    /// humanity_systems::notices).
    pub fn reply_notice(&mut self, msg: String) {
        self.shell.pending_notices.push(msg);
    }

    /// A notice from the world: shown now while the world runs, held for the person's entry while
    /// it does not (the same line twice is held once).
    ///
    /// AND HELD WHILE A POPUP ASKS FOR A DECISION (BUG-316, 2026-11-15): a brand-new identity is
    /// asked its privacy level as it connects, and entering the world let out the garden's held
    /// notices on the same frame, eight four-line toasts stacked up the middle of the screen over
    /// the question and its "Use this privacy level" button. The world's words wait for the answer
    /// (`decision_open`, set from gui/layers.rs `deciding`) and are shown on the frame after it.
    /// Replies and the app's own notices (`reply_notice`, the guest's arrival) are not held.
    ///
    /// A COPY OF A HOME looked round says nothing (2026-12-25): "15 of your beds and towers are
    /// flowering" was said of somebody else's garden, of which nothing is kept.
    pub fn world_notice(&mut self, msg: String) {
        self.say_or_hold(msg, false);
    }

    /// A notice from the person's own HOME (a bed flowering, the feeder run dry, a drone back, "while you were
    /// away"): as the world's, and said only to somebody whose home stands in the world they are in (operator,
    /// 2026-12-27: newcomers on a server whose homes are closed were told "7 of your beds and towers are
    /// flowering"). On the way into a shared world nobody knows yet whether it does, so it waits for the server's
    /// answer (`HOME_ANSWER_WITHIN_S` at most), and to a guest it is not said at all.
    pub fn home_notice(&mut self, msg: String) {
        if self.home_put_away() {
            return;
        }
        self.say_or_hold(msg, true);
    }

    fn say_or_hold(&mut self, line: String, home: bool) {
        if self.homes.look.now.is_some() {
            return;
        }
        let asked = home && self.world.home_asked_since.is_some_and(|t| t.elapsed().as_secs() < HOME_ANSWER_WITHIN_S);
        let held = Held { line, home };
        if self.world.world_running && !self.shell.decision_open && !asked {
            self.shell.pending_notices.push(held.line);
        } else if !self.chat.held_world_notices.contains(&held) {
            self.chat.held_world_notices.push(held);
        }
    }

    /// A save was put on the world: what the world before it said while held was about a world
    /// that is gone.
    pub fn drop_held_world_notices(&mut self) {
        self.chat.held_world_notices.clear();
    }
}
