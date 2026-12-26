//! PICTURES A PERSON TAKES (2026-12-24, docs/design/camera-blur.md section 5): the screenshot key, photo mode's button
//! and the Testing page's all name their file here, so every picture has the date, the time and the place in its name,
//! goes to the one folder the person chose (Settings > Graphics > Image), and never replaces another.
//!
//! The picture is read from the graphics card in its own frame; making the file of it takes a tenth of a second or
//! more, so a thread of its own does that and the game never stops for it. The rigs' own pictures
//! (`debug/screenshot_N.png`, engine/ipc.rs) are not these.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};

use humanity_core::i18n::{t, tf};

use crate::engine::frame_prelude::*;
use crate::gui::pages::settings::pictures::folder;

/// The most characters of a place's name a file name takes.
const PLACE_LONGEST: usize = 60;

/// A picture on its way to the disk: where it goes, and how it went.
type Written = (PathBuf, Result<(), String>);

/// The pictures being written (`EngineState::pictures`).
pub(crate) struct Pictures {
    done: Sender<Written>,
    said: Receiver<Written>,
}

impl Default for Pictures {
    fn default() -> Self {
        let (done, said) = std::sync::mpsc::channel();
        Self { done, said }
    }
}

/// This moment on this computer's clock, as a file name can hold it: 2026-12-23 14-05-33.
pub(crate) fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let day = (secs + crate::gui::pages::chat::local_offset_secs(secs)).rem_euclid(86_400);
    let (y, m, d) = crate::gui::pages::calendar::today();
    format!("{y:04}-{m:02}-{d:02} {:02}-{:02}-{:02}", day / 3600, day / 60 % 60, day % 60)
}

/// A place's name with only what every computer takes in a file name: letters of any alphabet, digits, spaces and
/// dashes.
pub(crate) fn in_a_file_name(place: &str) -> String {
    let kept: String = place.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { ' ' }).collect();
    let words = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    words.chars().take(PLACE_LONGEST).collect::<String>().trim().to_string()
}

/// A new, empty file in `folder` named by the moment and the place, `2026-12-24 18-05-33 Kitchen.png`, with a number
/// after it when that second has one already. The file is made here, so two pictures never take one name.
fn new_file(folder: &Path, now: &str, place: &str, ending: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let name = format!("{now} {}", in_a_file_name(place));
    for n in 1.. {
        let path = folder.join(if n == 1 { format!("{}.{ending}", name.trim()) } else { format!("{} ({n}).{ending}", name.trim()) });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    unreachable!("a free number is always found")
}

/// Where the person is, in a few words: the page open, else the room, the ship, or the body they stand on.
fn place(state: &EngineState) -> String {
    let g = &state.gui_state;
    if g.shell.active_page != GuiPage::None {
        return crate::gui::pages::screen_settings::page_name(g.shell.active_page);
    }
    let room = hud::room_card_at(&g.world.room_bounds, g.build.ship_zones(), &g.prefs.keybinds, state.camera.position);
    // A room with no name of its own is named by its id, "room_7".
    let named = room.map(|r| r.display_name.trim().to_string()).filter(|n| !n.is_empty() && !n.contains('_'));
    match (named, &state.frame_lock_body) {
        (Some(room), _) => room,
        (None, Some(body)) if !state.aboard_station => crate::engine::death_pack::body_name(body),
        (None, None) if !state.aboard_station => t("pictures.place_space").to_string(),
        _ => t("pictures.place_ship").to_string(),
    }
}

/// The file of a picture taken now (a new one, still empty).
pub(crate) fn new_picture(state: &EngineState) -> Result<PathBuf, String> {
    new_file(&folder(&state.gui_state.prefs.settings.picture_folder), &stamp(), &place(state), "png")
}

/// The file of a film made now, beside the pictures (a new one, still empty).
pub(crate) fn new_film(state: &EngineState, name: &str) -> Result<PathBuf, String> {
    new_file(&folder(&state.gui_state.prefs.settings.picture_folder), &stamp(), name, "mp4")
}

/// The screenshot key. In photo mode it is that mode's own button.
pub(crate) fn asked(gui: &mut GuiState) {
    if gui.world.photo.open {
        gui.world.photo.take = true;
    } else {
        gui.world.picture_asked = true;
    }
}

/// Takes `image` home, in a new file named by the moment and the place.
fn take(state: &mut EngineState, image: &wgpu::Texture) {
    match new_picture(state) {
        Ok(path) => write(state, image, path),
        Err(why) => drop(state.pictures.done.send((PathBuf::new(), Err(why)))),
    }
}

/// `image` into `path`: the pixels now, the file from a thread of its own (`finished` says how it went).
fn write(state: &mut EngineState, image: &wgpu::Texture, path: PathBuf) {
    let done = state.pictures.done.clone();
    let failed = path.clone();
    let pixels = gpu!(state).renderer.capture_current_frame_rgba(image);
    let ctx = state.egui_ctx.clone();
    let write = move || {
        let how = pixels.and_then(|(rgba, w, h)| crate::renderer::capture::write_png(rgba, w, h, &path));
        if how.is_err() {
            let _ = std::fs::remove_file(&path); // the empty file its name was kept with
        }
        let _ = done.send((path, how));
        ctx.request_repaint(); // a page draws only when something changed
    };
    if let Err(e) = std::thread::Builder::new().name("picture".into()).spawn(write) {
        let _ = state.pictures.done.send((failed, Err(e.to_string())));
    }
}

/// The world just drawn, before the interface is painted over it: photo mode's picture, and the key's where the person
/// leaves the interface out. A page is the picture itself, so it is never left out.
pub(crate) fn before_interface(state: &mut EngineState, frame: &wgpu::SurfaceTexture) {
    let g = &mut state.gui_state;
    let clean = g.shell.active_page == GuiPage::None && g.prefs.settings.picture_without_interface;
    if std::mem::take(&mut g.world.photo.take) || (clean && std::mem::take(&mut g.world.picture_asked)) {
        let image = gpu!(state).renderer.picture_of(frame);
        take(state, &image);
    }
    // The picture on the card of a home about to be shown to others.
    let look = &mut state.gui_state.homes.look;
    if let Some(path) = (state.gui_state.shell.active_page == GuiPage::None).then(|| crate::engine::home_look::picture_due(look)).flatten() {
        let image = gpu!(state).renderer.picture_of(frame);
        write(state, &image, path);
    }
}

/// The finished frame, as the screen shows it; then what became of the pictures taken before.
pub(crate) fn finished(state: &mut EngineState, image: &wgpu::Texture) {
    if std::mem::take(&mut state.gui_state.world.picture_asked) {
        take(state, image);
    }
    let now = state.egui_ctx.input(|i| i.time);
    while let Ok((path, how)) = state.pictures.said.try_recv() {
        if !crate::engine::home_look::pictured(&mut state.gui_state, &path, &how) {
            tell(&mut state.gui_state, path, how, now);
        }
    }
}

/// Says where a picture went, or why it did not: on photo mode's panel while it is open, else in a notice.
fn tell(gui: &mut GuiState, path: PathBuf, how: Result<(), String>, now: f64) {
    if let Err(why) = &how {
        log::warn!("The picture was not saved: {why}");
    }
    if gui.world.photo.open {
        gui.world.photo.said = Some(how.map(|()| path));
        return;
    }
    match how {
        Ok(()) => gui.toast(tf("photo.saved", &[("path", &path.display())]), crate::gui::ToastKind::Success, now),
        Err(why) => gui.toast(tf("photo.not_saved", &[("why", &why)]), crate::gui::ToastKind::Error, now),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(p: &Path) -> &str {
        p.file_name().and_then(|n| n.to_str()).expect("a name")
    }

    #[test]
    fn a_picture_is_named_by_its_moment_and_its_place_and_never_replaces_another() {
        let dir = humanity_core::test_temp::dir("pictures").join("not made yet");
        let first = new_file(&dir, "2026-12-24 18-05-33", "Kitchen", "png").expect("made");
        assert_eq!(name(&first), "2026-12-24 18-05-33 Kitchen.png");
        // The file is there before its picture is, so the next one in the same second cannot take its name.
        let second = new_file(&dir, "2026-12-24 18-05-33", "Kitchen", "png").expect("made");
        assert_eq!(name(&second), "2026-12-24 18-05-33 Kitchen (2).png");
        assert!(first.is_file() && second.is_file());
    }

    #[test]
    fn a_place_never_leads_out_of_the_folder() {
        let dir = humanity_core::test_temp::dir("pictures_place");
        for (place, file) in [
            ("../../Desktop/x", "2026-12-24 18-05-33 Desktop x.png"),
            ("C:\\Windows", "2026-12-24 18-05-33 C Windows.png"),
            ("Lift: \"up\" <1>?", "2026-12-24 18-05-33 Lift up 1.png"),
            ("厨房", "2026-12-24 18-05-33 厨房.png"),
            ("...", "2026-12-24 18-05-33.png"),
        ] {
            let made = new_file(&dir, "2026-12-24 18-05-33", place, "png").expect("made");
            assert_eq!((made.parent(), name(&made)), (Some(&*dir), file), "{place}");
        }
        assert_eq!(in_a_file_name(&"long ".repeat(40)).chars().count(), PLACE_LONGEST - 1);
    }

    #[test]
    fn a_folder_that_cannot_be_made_says_why() {
        let dir = humanity_core::test_temp::dir("pictures_blocked");
        std::fs::write(dir.join("a file"), b"x").expect("written");
        assert!(!new_file(&dir.join("a file"), "2026-12-24 18-05-33", "Kitchen", "png").expect_err("a file is no folder").is_empty());
    }

    #[test]
    fn the_key_is_photo_modes_own_button_while_it_is_open() {
        let mut gui = GuiState::default();
        asked(&mut gui);
        assert!(gui.world.picture_asked && !gui.world.photo.take);
        (gui.world.picture_asked, gui.world.photo.open) = (false, true);
        asked(&mut gui);
        assert!(gui.world.photo.take && !gui.world.picture_asked);
        // And its panel says where it went, where a notice says it otherwise.
        tell(&mut gui, PathBuf::from("a.png"), Ok(()), 0.0);
        assert_eq!((gui.world.photo.said.take(), gui.shell.toasts.len()), (Some(Ok(PathBuf::from("a.png"))), 0));
        gui.world.photo.open = false;
        tell(&mut gui, PathBuf::from("a.png"), Ok(()), 0.0);
        tell(&mut gui, PathBuf::new(), Err("the disk is full".into()), 0.0);
        assert_eq!((gui.world.photo.said, gui.shell.toasts.len()), (None, 2));
    }
}
