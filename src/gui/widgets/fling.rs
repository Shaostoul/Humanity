//! A FLICK KEEPS A LIST SCROLLING (2026-12-01). The operator, on his Android phone: the full-screen
//! Menu "scrolls 1:1 with the finger and stops dead on release", slow for a long list.
//!
//! WHY NOT EGUI'S OWN. egui 0.31's ScrollArea has kinetic scrolling (containers/scroll_area.rs: the
//! pointer's velocity at the drag's release, then a friction of 1,000 points a second squared). The
//! velocity it hands over is egui's pointer velocity, which needs three positions inside the last
//! 0.1 s (input_state, `pos_history`, `History::new(2..1000, 0.1)`), one per frame drawn. A phone
//! draws only when something changes (engine/redraw.rs), and one drawing fewer than about 30 frames
//! a second while the finger moves has two, so the velocity is zero: the likeliest cause of the stop
//! dead he saw (read from egui's source; only his phone can show its frame rate while he drags).
//! Measured headless at 20 frames a second (pages/menu/menu_tests.rs
//! `a_flick_keeps_the_menu_scrolling_then_it_slows_to_a_stop`), egui's own list also followed the
//! finger only 180 of 240 points: its drag began a frame after the finger moved.
//!
//! WHAT. [`vertical`] draws a vertical ScrollArea whose finger dragging it does itself (egui's
//! `drag_to_scroll` off for that area; the wheel, the scroll bar and the keyboard stay egui's): the
//! list follows the finger 1:1, and on release it keeps the finger's speed ([`release_speed`],
//! measured over the finger's last [`WINDOW`] seconds from as few as two positions, the release's
//! own included) and slows to a stop ([`fling_step`]: the speed falls by a factor of e every
//! [`TAU`] seconds, so a second later about a twentieth is left, and it stops under
//! [`STOP_SPEED`]). A new touch stops it, and so does an end of the list. With Reduce motion on
//! (Settings, Gameplay) there is no fling: the list stops where the finger let go. Where one list stands inside
//! another (the Workshop's recipes, in a page that scrolls on a low window), the finger moves the one it is on.
//!
//! What one drag and one fling need (the finger's last positions, the speed) is kept in egui's
//! memory for the run and rebuilt from the input every frame: nothing is reused that could go stale.

use egui::{LayerId, Pos2, Rect, Ui};

/// How fast a fling slows: its speed falls by a factor of e every `TAU` seconds. 0.35 s leaves about
/// a twentieth of the speed after one second (the "slows to a stop over about a second" asked for),
/// and carries the list `speed x TAU` points in all: about 420 points for a brisk 1,200 points a
/// second, half a phone's screen.
pub const TAU: f32 = 0.35;
/// Below this speed, in points a second, a fling stops (a creep nobody reads as motion).
pub const STOP_SPEED: f32 = 20.0;
/// The finger's last stretch its release speed is measured over, in seconds (egui's own window).
pub const WINDOW: f64 = 0.1;

/// The lists that can scroll, each with what is seen of it and the pass it was drawn in (in egui's memory): the last
/// pass's say whether a finger is on a list inside this one. A list not drawn since is forgotten.
type Lists = Vec<(egui::Id, Rect, u64)>;

fn lists_id() -> egui::Id {
    egui::Id::unique("fling_lists")
}

/// Is `at` on a list that can scroll and stands inside the list `key`, seen at `mine`?
fn on_an_inner_list(ui: &Ui, key: egui::Id, mine: Rect, at: Pos2) -> bool {
    let lists: Lists = ui.ctx().data(|d| d.get_temp(lists_id())).unwrap_or_default();
    lists.iter().any(|(k, r, _)| *k != key && r.contains(at) && mine.expand(0.5).contains_rect(*r) && r.area() < mine.area())
}

/// Remember what is seen of the list `key`, or None when all it holds is in view.
fn note_list(ui: &Ui, key: egui::Id, seen: Option<Rect>) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| {
        let lists: &mut Lists = d.get_temp_mut_or_default(lists_id());
        lists.retain(|(k, _, at)| *k != key && at + 1 >= pass);
        lists.extend(seen.map(|r| (key, r, pass)));
    });
}

/// One step of a fling: how far it carries the list in `dt` seconds at `speed` points a second, and
/// its speed after (0 once it falls under [`STOP_SPEED`]). The exact solution of the decay, so the
/// motion is the same at any frame rate.
pub fn fling_step(speed: f32, dt: f32) -> (f32, f32) {
    if speed.abs() < STOP_SPEED {
        return (0.0, 0.0);
    }
    let keep = (-dt.max(0.0) / TAU).exp();
    let after = speed * keep;
    (speed * TAU * (1.0 - keep), if after.abs() < STOP_SPEED { 0.0 } else { after })
}

/// The finger's speed as it lifted, in points a second (negative when it moved up): from the first
/// to the last of its positions `(time, y)` (oldest first) inside the last [`WINDOW`] seconds before
/// `now`. Zero when fewer than two are that recent: the finger had stopped before it lifted.
pub fn release_speed(samples: &[(f64, f32)], now: f64) -> f32 {
    // A hair over the window, so a position exactly WINDOW old (0.40 - 0.30 in floating point) counts.
    let mut recent = samples.iter().filter(|(t, _)| now - t <= WINDOW + 1e-6);
    let (Some(first), Some(last)) = (recent.next(), recent.last()) else { return 0.0 };
    let dt = (last.0 - first.0) as f32;
    if dt < 0.005 {
        return 0.0;
    }
    (last.1 - first.1) / dt
}

/// What one list remembers between frames (in egui's memory, per list).
#[derive(Clone, Default)]
struct Touch {
    /// The list's visible rectangle and its scroll offset as last drawn.
    rect: Option<Rect>,
    offset: f32,
    /// A finger pressed inside the list and has not lifted.
    held: bool,
    /// It has moved far enough to be a drag, not a tap (egui's `is_decidedly_dragging`).
    dragging: bool,
    /// The finger's height already applied to the list.
    applied_y: f32,
    /// The finger's last positions, `(time, y)`, oldest first.
    samples: Vec<(f64, f32)>,
    /// The fling's speed: points a second the offset grows by (0: none).
    speed: f32,
}

/// The input one frame of [`vertical`] reads.
struct Finger {
    time: f64,
    dt: f32,
    pressed: bool,
    down: bool,
    decided: bool,
    pos: Option<Pos2>,
    origin: Option<Pos2>,
    /// Where the primary button was released this frame (the finger's last place: on a touch
    /// screen egui forgets the pointer's position the same frame).
    released_at: Option<Pos2>,
}

/// A vertical ScrollArea that a finger drags and flings (the module docs). `area` is the ScrollArea
/// as the caller builds it; its id salt is set here to `salt`. `reduce_motion`: no fling.
pub fn vertical<R>(
    ui: &mut Ui,
    salt: &str,
    reduce_motion: bool,
    area: egui::ScrollArea,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    let key = ui.make_persistent_id((salt, "fling"));
    let mut st: Touch = ui.ctx().data(|d| d.get_temp(key)).unwrap_or_default();
    let f = ui.input(|i| Finger {
        time: i.time,
        dt: i.stable_dt.min(0.1),
        pressed: i.pointer.primary_pressed(),
        down: i.pointer.primary_down(),
        decided: i.pointer.is_decidedly_dragging(),
        pos: i.pointer.latest_pos(),
        origin: i.pointer.press_origin(),
        released_at: i.events.iter().rev().find_map(|e| match e {
            egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, .. } => Some(*pos),
            _ => None,
        }),
    });
    let mut change = 0.0;
    if f.pressed {
        // A new touch stops a fling; it is the list's when it began on the list, nothing above it
        // (egui names only windows and popups there; a page's panels are the background).
        st.speed = 0.0;
        st.samples.clear();
        st.dragging = false;
        st.held = match (f.origin, st.rect) {
            (Some(o), Some(r)) => {
                r.contains(o) && ui.ctx().layer_id_at(o).unwrap_or(LayerId::background()) == ui.layer_id() && !on_an_inner_list(ui, key, r, o)
            }
            _ => false,
        };
        if let Some(o) = f.origin {
            st.applied_y = o.y;
        }
    }
    if st.held {
        let at = if f.down { f.pos } else { f.released_at.or(f.pos) };
        if let Some(p) = at {
            st.samples.push((f.time, p.y));
            // A control that takes drags itself (a slider, the scroll bar) keeps its drag.
            if !st.dragging && f.decided && ui.ctx().dragged_id().is_none() {
                st.dragging = true;
            }
            if st.dragging {
                change -= p.y - st.applied_y;
                st.applied_y = p.y;
            }
        }
        if !f.down {
            if st.dragging && !reduce_motion {
                st.speed = -release_speed(&st.samples, f.time);
            }
            st.held = false;
            st.dragging = false;
            st.samples.clear();
        }
        st.samples.retain(|(t, _)| f.time - t <= 2.0 * WINDOW);
    }
    if st.speed != 0.0 && !st.held {
        if reduce_motion {
            st.speed = 0.0;
        } else {
            let (moved, after) = fling_step(st.speed, f.dt);
            change += moved;
            st.speed = after;
            ui.ctx().request_repaint();
        }
    }
    let mut area = area.id_salt(salt).scroll_source(egui::scroll_area::ScrollSource { drag: egui::scroll_area::DragScroll::Never, ..egui::scroll_area::ScrollSource::ALL });
    let asked = (st.offset + change).max(0.0);
    if change != 0.0 {
        // Not held to its end while the finger or a fling moves it (egui puts a list that sticks to
        // its bottom, the chat's messages, back at the end every frame it was there, which would undo
        // a drag up from the newest message); once it stops, egui sticks it again if it is at the end.
        area = area.vertical_scroll_offset(asked).stick_to_bottom(false);
    }
    let out = area.show(ui, add);
    // An end of the list stops the fling (egui held the offset short of what was asked).
    // (The offset in range: egui 0.37 lets a trackpad pull a list past its end, rubber-banding back.)
    if change != 0.0 && (out.state.clamped_offset().y - asked).abs() > 0.5 {
        st.speed = 0.0;
    }
    st.offset = out.state.clamped_offset().y;
    st.rect = Some(out.inner_rect);
    note_list(ui, key, (out.content_size.y > out.inner_rect.height() + 0.5).then(|| out.inner_rect.intersect(ui.clip_rect())));
    ui.ctx().data_mut(|d| d.insert_temp(key, st));
    out
}

#[cfg(test)]
#[path = "fling_lists_tests.rs"]
mod lists_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// A RELEASE SPEED BECOMES A FLING THAT SLOWS AND STOPS: a 1,200 point-a-second flick stepped at
    /// 60 frames a second moves the list every step, each step less than the one before, keeps under a
    /// tenth of its speed a second later, stops within two seconds, and carries the list about
    /// `speed x TAU` in all; stepped at 20 frames a second it goes as far (the motion does not depend
    /// on the frame rate). The release speed is the finger's last 0.1 s, from as few as two
    /// positions; a finger that stopped before it lifted has none.
    ///
    /// Seen red 2026-12-01 with both functions answering nothing (the list stopping dead, as it did):
    /// "a fling moves the list every step: 0 at step 0".
    #[test]
    fn a_release_speed_becomes_a_fling_that_slows_and_stops() {
        let run = |fps: f32| {
            let dt = 1.0 / fps;
            let (mut speed, mut travelled, mut t, mut last) = (1200.0_f32, 0.0_f32, 0.0_f32, f32::MAX);
            let mut after_one_second = None;
            let mut step = 0;
            while speed != 0.0 && t < 5.0 {
                let (moved, after) = fling_step(speed, dt);
                assert!(moved > 0.0, "a fling moves the list every step: {moved} at step {step}");
                assert!(moved <= last, "each step moves less than the one before: {moved} after {last}");
                last = moved;
                travelled += moved;
                speed = after;
                t += dt;
                step += 1;
                if after_one_second.is_none() && t >= 1.0 - 1e-4 {
                    after_one_second = Some(speed);
                }
            }
            assert_eq!(speed, 0.0, "it stops");
            assert!(t < 2.0, "it stops within two seconds: {t}");
            assert!(after_one_second.unwrap_or(0.0) < 120.0, "a second later under a tenth of the speed is left: {after_one_second:?}");
            travelled
        };
        let at_60 = run(60.0);
        assert!((at_60 - 1200.0 * TAU).abs() < 0.03 * 1200.0 * TAU, "it carries the list about speed x TAU: {at_60}");
        let at_20 = run(20.0);
        assert!((at_20 - at_60).abs() < 1.0, "as far at 20 frames a second as at 60: {at_20} against {at_60}");
        assert_eq!(fling_step(-1200.0, 0.1).0.signum(), -1.0, "a fling the other way moves the other way");

        let flick = [(0.25, 580.0), (0.30, 520.0), (0.35, 460.0), (0.40, 400.0)];
        assert!((release_speed(&flick, 0.40) + 1200.0).abs() < 1.0, "the finger's last 0.1 s: {}", release_speed(&flick, 0.40));
        assert!((release_speed(&flick[2..], 0.40) + 1200.0).abs() < 1.0, "two positions are enough");
        assert_eq!(release_speed(&[(0.0, 500.0), (0.05, 450.0)], 0.40), 0.0, "a finger that stopped before it lifted");
    }
}
