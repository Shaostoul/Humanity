//! "Who asks for memory?", answered by the running game: drop `debug/memory_request.json` = `{"pictures": 20}` while it runs. For that
//! many pictures every request of the main thread is noted by the calls it came from (humanity_core::heap_sites says how and why), then
//! `debug/memory_done.json` tells `{"ok": true, "pictures", "file", "counts"}` and the named file holds the notes; `counts` is how
//! much there is of everything then (`counts`), to lay beside an earlier one: what grew with the places and never went. While it notes, a picture takes
//! several times as long; what it counts stays the same. scripts/who-asks-for-memory.js asks, names the places and makes the list.

use crate::engine::frame_prelude::*;
use crate::engine::ipc::{take_request_text, write_done_atomically};
use humanity_core::heap_sites;

/// How many pictures the request's text asks for: 20 where it says nothing, never more than 300.
fn pictures(text: &str) -> u32 {
    let asked = serde_json::from_str::<serde_json::Value>(text).ok().and_then(|v| v["pictures"].as_u64());
    asked.unwrap_or(20).clamp(1, 300) as u32
}

/// How much there is of everything now: things in the world, the renderer's own lists, and what wgpu holds for us
/// on the card (each pass's own list of what it uses is as long as all of a kind together).
fn counts(state: &EngineState) -> serde_json::Value {
    let mut all = serde_json::Map::new();
    let mut tell = |what: &str, n: usize| {
        all.insert(what.into(), n.into());
    };
    tell("things", state.game_world.world.len() as usize);
    let renderer = &gpu_ref!(state).renderer;
    if renderer.world_built() {
        tell("meshes", renderer.meshes.len());
        tell("materials", renderer.materials.len());
    }
    if let Some(report) = crate::renderer::surface::kept_instance().and_then(|i| i.generate_report()) {
        let hub = report.hub_report();
        for (what, r) in [
            ("buffers", &hub.buffers),
            ("textures", &hub.textures),
            ("texture_views", &hub.texture_views),
            ("bind_groups", &hub.bind_groups),
            ("samplers", &hub.samplers),
            ("render_pipelines", &hub.render_pipelines),
            ("compute_pipelines", &hub.compute_pipelines),
        ] {
            tell(what, r.num_kept_from_user);
        }
    }
    serde_json::Value::Object(all)
}

/// Called once a picture, beside the other requests (engine/frame_dev_ipc.rs).
pub(crate) fn poll(state: &EngineState) {
    const NOTES: &str = "debug/memory_asked.txt";
    if let Some(notes) = heap_sites::picture() {
        let n = notes.split(' ').nth(1).and_then(|n| n.parse::<u32>().ok());
        let ok = std::fs::write(NOTES, notes).is_ok();
        write_done_atomically("debug/memory_done.json", &serde_json::json!({"ok": ok, "pictures": n, "file": NOTES, "counts": counts(state)}));
    }
    if let Some(text) = take_request_text(std::path::Path::new("debug/memory_request.json")) {
        heap_sites::begin(pictures(&text));
    }
}

#[cfg(test)]
mod tests {
    /// An empty file asks for twenty pictures, a wild number for as many as one sitting may take.
    #[test]
    fn a_request_says_how_many_pictures() {
        assert_eq!([super::pictures(""), super::pictures("{\"pictures\": 5}"), super::pictures("{\"pictures\": 9000}"), super::pictures("{\"pictures\": 0}")], [20, 5, 300, 1]);
    }
}
