//! MEASURE HERE, THE ENGINE'S PART (2027-01-01, gui/choice_measure.rs, docs/design/settings-page.md, section 7): the world the
//! person stands in is drawn behind the Graphics page with each of the three choices for a few seconds. Once what the choice
//! builds is there (data/gui/setting_previews.ron, `choice_settle_s`), the frames are counted over `choice_read_s`, and a
//! picture is kept for its card.
//!
//! * The world is drawn and cleared as for a preview (setting_preview.rs), and holds still meanwhile.
//! * The frame limit is off, so the number is what this computer can do, not what the screen shows of it.
//! * Cost: while it runs, all the computer has, some twenty seconds; otherwise nothing. The pictures go with the page.

use std::time::Instant;

use crate::engine::frame_prelude::*;
use crate::engine::setting_preview::{drop_pictures, keep, Kept, Tuning};
use crate::gui::choice_measure::{Reading, Round};

/// The choices being tried.
pub(super) struct Running {
    round: Round,
    at: usize,
    since: Instant,
    /// Frames counted since `counting` began.
    frames: u32,
    counting: Option<Instant>,
    across: u32,
    settle_s: f32,
    read_s: f32,
}

/// Before anything is drawn: what the page asked for. True while choices are being tried.
pub(super) fn begin(state: &mut EngineState, can: bool) -> bool {
    let page = &mut state.gui_state.prefs.settings.preview.measure;
    let (start, stop, seen) = (page.start.take(), std::mem::take(&mut page.stop), std::mem::take(&mut page.seen));
    if state.setting_preview.trying.is_some() && (stop || !seen || !can) {
        log::info!("[ChoiceMeasure] stopped before the end");
        end(state);
    }
    if !seen && !state.setting_preview.choice_pictures.is_empty() {
        for r in state.gui_state.prefs.settings.preview.measure.read.iter_mut() {
            r.picture = None;
        }
        let gone = std::mem::take(&mut state.setting_preview.choice_pictures);
        drop_pictures(state, gone);
    }
    if let Some(across) = start.filter(|_| can && seen && state.setting_preview.trying.is_none()) {
        if let Some((round, tuning)) = Round::new(&state.gui_state).zip(Tuning::read()) {
            state.gui_state.prefs.settings.preview.measure.read.clear();
            let gone = std::mem::take(&mut state.setting_preview.choice_pictures);
            drop_pictures(state, gone);
            state.setting_preview.trying =
                Some(Running { round, at: 0, since: Instant::now(), frames: 0, counting: None, across, settle_s: tuning.choice_settle_s, read_s: tuning.choice_read_s });
            lay(state);
        }
    }
    state.setting_preview.trying.is_some()
}

/// Set the choice whose turn it is.
fn lay(state: &mut EngineState) {
    let Some(t) = state.setting_preview.trying.as_mut() else { return };
    (t.since, t.frames, t.counting) = (Instant::now(), 0, None);
    t.round.lay(&mut state.gui_state, t.at);
    state.gui_state.prefs.settings.preview.measure.at = Some(t.at);
}

fn end(state: &mut EngineState) {
    if let Some(t) = state.setting_preview.trying.take() {
        t.round.back(&mut state.gui_state);
    }
    state.gui_state.prefs.settings.preview.measure.at = None;
}

/// A frame of it is drawn: counted once the choice has settled, and at the end of its time the picture is kept and the next one
/// has its turn.
pub(super) fn after_world(state: &mut EngineState, image: &wgpu::SurfaceTexture) {
    let Some(t) = state.setting_preview.trying.as_mut() else { return };
    let Some(counting) = t.counting else {
        if t.since.elapsed().as_secs_f32() >= t.settle_s {
            t.counting = Some(Instant::now());
        }
        return;
    };
    t.frames += 1;
    let took = counting.elapsed().as_secs_f32();
    if took < t.read_s {
        return;
    }
    let id = t.round.ways.get(t.at).map(|(id, _)| id.clone()).unwrap_or_default();
    let (frames_a_second, across) = ((t.frames as f32 / took).round() as u32, t.across);
    t.at += 1;
    let more = t.at < t.round.ways.len();
    let kept: Kept = keep(state, image, across, None);
    log::info!("[ChoiceMeasure] {id}: {frames_a_second} frames a second here");
    let picture = Some((kept.id, egui::vec2(kept.texture.width() as f32, kept.texture.height() as f32)));
    state.setting_preview.choice_pictures.push(kept);
    state.gui_state.prefs.settings.preview.measure.read.push(Reading { id, frames_a_second, picture });
    if more {
        lay(state);
    } else {
        end(state);
    }
}
