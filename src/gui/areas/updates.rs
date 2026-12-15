//! Updates and notices: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.updates.<field>`. The area's fields, as the design's sort names them: Updates, downloads and notices.

#[allow(unused_imports)]
use crate::gui::*;

pub struct UpdatesArea {
    pub updater: crate::updater::Updater,
    /// Set true when an update notification toast should show.
    pub update_toast_visible: bool,
    /// The notification system's run-only state: each conversation's last notice (the burst
    /// guard) and what Settings asked for this frame (`crate::notifications::Runtime`).
    pub notify: crate::notifications::Runtime,
}

impl Default for UpdatesArea {
    fn default() -> Self {
        Self {
            updater: crate::updater::Updater::new(VERSION),
            update_toast_visible: false,
            notify: crate::notifications::Runtime::default(),
        }
    }
}
