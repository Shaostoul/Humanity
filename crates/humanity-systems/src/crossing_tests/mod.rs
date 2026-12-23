//! TESTS OF THE SHIP AND TERRAIN, TOGETHER WITH THE SIMULATION (the crate split, 2026-10-31,
//! docs/design/crate-split.md, "Not counted, and needed before each crate is cut").
//!
//! Each of these was written beside the code it tests, in the ship or terrain crate under the
//! simulation, but reaches into the simulation to do it: the shipped homes and starts against the
//! recipes, quests and items; a frame's placements against the build rules; a door's halves against
//! how a door moves; the station's sky against the home's clock; the plant models against the
//! plants. Once the crates are cut a crate's tests cannot reach a crate above it, so each moved up
//! WHOLE to the lowest crate that may use everything it reaches, which for these is the simulation.
//! Nothing in a test changed but the paths it names things by. One file per file they came from,
//! named for it; the comment at the top of each says where. `node scripts/check-crate-layers.js`
//! (in `just lints`) holds test code to the plan the way it holds code, so a test cannot reach up
//! again.

mod build_frames;
mod door_panels;
mod machines;
mod plant_mesh;
mod starts;
mod station_orbit;
mod drawn_surface_pack;

/// The ship's data as a person has edited it: a copy of data/ship in a folder of its own, with `was` in one
/// file become `now`. Every other file is the copy built in. Gone when dropped.
pub(crate) struct EditedShip(pub(crate) std::path::PathBuf);

impl EditedShip {
    pub(crate) fn new(rel: &str, was: &str, now: &str) -> Self {
        static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("hos_edited_ship_{}_{n}", std::process::id()));
        fn copy(from: &std::path::Path, to: &std::path::Path) {
            std::fs::create_dir_all(to).unwrap();
            for e in std::fs::read_dir(from).unwrap().flatten() {
                let at = to.join(e.file_name());
                if e.path().is_dir() {
                    copy(&e.path(), &at);
                } else {
                    std::fs::copy(e.path(), at).unwrap();
                }
            }
        }
        copy(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/ship"), &dir.join("ship"));
        let text = std::fs::read_to_string(dir.join(rel)).unwrap();
        assert!(text.contains(was), "{rel} has no '{was}'");
        std::fs::write(dir.join(rel), text.replacen(was, now, 1)).unwrap();
        Self(dir)
    }
}

impl Drop for EditedShip {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
