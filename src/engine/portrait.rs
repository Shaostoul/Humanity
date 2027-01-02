//! THE PICTURE OF YOU ON AVATAR (2027-01-02, docs/design/first-hour-2027-01.md row 39: the page about you showed no picture of
//! you, only lists). While the page asks and a world is loaded, the Characters screen's stage is lent to the drawing for some
//! frames: your figure alone, as you look and with what you wear, behind the page. Once it has settled, its middle is kept as
//! a picture, and the stage, the camera and the scene are your own again before the page is drawn over them. The numbers are
//! data/showroom/portrait.ron's.
//!
//! A new one is drawn when you look another way (your look, or what you wear), never while you go on changing it. The world
//! goes on meanwhile: nothing of it is asked where the camera is (`begin` comes after its step, `after_world` gives everything
//! back in the same frame).
//!
//! The picture is also written beside the character's save, under the save's own name with `.png`, so that Avatar has it
//! before a world is loaded (pages/avatar/picture.rs). It stays on this computer.
//!
//! Cost: for the half second it takes, what the Characters screen costs in a frame; nothing after that. Nothing is networked.

use std::path::PathBuf;
use std::time::Instant;

use humanity_core::ecs::components::{Appearance, Outfit};
use humanity_core::showroom::Stage;

use super::setting_preview::{drop_pictures, keep_piece, Kept};
use crate::engine::animation::{body_rotation, own_body_made, FigureKey};
use crate::engine::frame_prelude::*;
use crate::gui::pages::avatar::picture::Shown;
use crate::renderer::camera::OwnView;

/// Its file under the data folder.
const FILE: &str = "showroom/portrait.ron";
/// With the reuse switch off the picture is drawn anew this often, in seconds.
const ANEW_S: f32 = 5.0;

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct How {
    lens_deg: f32,
    round_deg: f32,
    shows: f32,
    wide: f32,
    across: u32,
    frames: u32,
    seconds: f32,
    at_most_s: f32,
    still_s: f32,
}

impl How {
    fn read() -> Option<Self> {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, humanity_core::data_parse::parse_ron::<How>)
            .map_err(|e| log::warn!("[Portrait] {FILE}: {e}"))
            .ok()
    }

    fn lens(&self) -> f32 {
        self.lens_deg.clamp(5.0, 90.0)
    }

    /// How far from somebody `tall` metres high the camera stands to show `shows` times that, and how high over their soles it
    /// looks, so that as much is over their head as under their feet.
    fn stands(&self, tall: f32) -> (f32, f32) {
        let seen = tall * self.shows.clamp(1.0, 4.0);
        (seen * 0.5 / (self.lens().to_radians() * 0.5).tan(), tall * 0.5)
    }
}

/// What the picture shows, so that it is known when it is out of date.
#[derive(Debug, Clone, PartialEq)]
struct Look {
    who: Appearance,
    wears: Outfit,
    /// Whose eyes they are: each account's have a pattern of their own.
    key: String,
}

impl Look {
    fn of(gui: &crate::gui::GuiState) -> Self {
        Self { who: gui.player.appearance.clone(), wears: gui.player.outfit.clone(), key: gui.profile.profile_public_key.clone() }
    }
}

/// A picture being taken.
struct Shoot {
    look: Look,
    how: How,
    stage: Stage,
    began: Instant,
    /// Frames since everything you wear was made, and since when that is.
    frames: u32,
    since: Instant,
}

/// What is the person's own, while the stage has it.
struct Lent {
    view: OwnView,
    stage: Option<Stage>,
    return_pos: Vec3,
    mode: u8,
}

/// The engine's side (`EngineState::portrait`).
#[derive(Default)]
pub(crate) struct Portrait {
    /// The picture the page has, what it shows, and when it was taken.
    // reuse: site: kept until your look or your clothes change; with the switch off it is drawn anew every [`ANEW_S`].
    kept: Option<(Kept, Look, Instant)>,
    /// How you look, and since when.
    now: Option<(Look, Instant)>,
    shoot: Option<Shoot>,
    lent: Option<Lent>,
    /// The picture's file being written.
    writing: Option<(std::thread::JoinHandle<()>, PathBuf)>,
    /// Edit look was opened from Avatar, which is where you are again when it closes.
    back: bool,
}

/// Is your figure alone drawn behind the page in this frame?
pub(crate) fn shoots(state: &EngineState) -> bool {
    state.portrait.lent.is_some()
}

/// Edit look was pressed on Avatar: it opens on your figure.
pub(crate) fn edit_look(state: &mut EngineState) {
    if state.world_loaded && std::mem::take(&mut state.gui_state.player.portrait.edit_look) {
        state.gui_state.enter_world();
        crate::native_app::open_showroom(state, 1);
        state.portrait.back = true;
    }
}

/// Before the frame is listed: whether a picture is due, and if so the stage and the camera are lent to it.
pub(crate) fn begin(state: &mut EngineState) {
    if state.portrait.writing.as_ref().is_some_and(|(w, _)| w.is_finished()) {
        // What Avatar read from the file before is not what stands there now.
        if let Some((_, path)) = state.portrait.writing.take() {
            crate::gui::widgets::thumbnails::forget(&path);
        }
    }
    if state.portrait.back && !state.gui_state.build.showroom_active {
        state.portrait.back = false;
        if state.gui_state.shell.active_page == GuiPage::None {
            state.gui_state.leave_world(); // to the page it was opened from
        }
    }
    state.gui_state.player.portrait.in_world = state.world_loaded;
    let asked = std::mem::take(&mut state.gui_state.player.portrait.asked);
    let g = &state.gui_state;
    let free = g.shell.active_page != GuiPage::None && !g.build.showroom_active && !g.build.construction_active && state.photo.is_none() && state.movie.is_none();
    let can = asked && free && state.world_loaded && crate::engine::world_prep::drawn(state) && !super::setting_preview::shoots(state);
    if !can || !gpu!(state).renderer.supports_frame_capture() {
        state.portrait.shoot = None;
        return;
    }
    let look = Look::of(&state.gui_state);
    let own = &mut state.portrait;
    if own.now.as_ref().is_none_or(|(l, _)| *l != look) {
        own.now = Some((look.clone(), Instant::now()));
    }
    if due(own.kept.as_ref().map(|(_, l, at)| (l, at.elapsed().as_secs_f32())), &look, humanity_core::reuse::enabled()) {
        own.shoot = own.shoot.take().filter(|s| s.look == look);
        let still = own.now.as_ref().map_or(0.0, |(_, at)| at.elapsed().as_secs_f32());
        if own.shoot.is_none() {
            if let Some(how) = How::read().filter(|h| still >= h.still_s) {
                let now = Instant::now();
                own.shoot = Some(Shoot { look, how, stage: Stage::read(&state.data_dir), began: now, frames: 0, since: now });
            }
        }
    } else {
        own.shoot = None;
    }
    lend(state);
}

/// Is a new picture due? `kept`: what the one there is shows, and how old it is in seconds.
fn due(kept: Option<(&Look, f32)>, look: &Look, reuse: bool) -> bool {
    kept.is_none_or(|(shown, old)| shown != look || !reuse && old >= ANEW_S)
}

/// The stage is the picture's for this frame: your figure on it, and the camera in front of you.
fn lend(state: &mut EngineState) {
    let Some(s) = state.portrait.shoot.as_ref() else { return };
    let (how, stage) = (s.how.clone(), s.stage.clone());
    let tall = state.gui_state.player.characters.my_height_m.unwrap_or(1.7 * state.gui_state.player.appearance.height_scale);
    let (away, at) = how.stands(tall);
    let (feet, up) = crate::engine::showroom_stage::stand(state);
    let front = body_rotation(up, how.round_deg.to_radians()) * Vec3::Z;
    state.portrait.lent = Some(Lent {
        return_pos: std::mem::replace(&mut state.showroom_return_pos, state.camera.position),
        view: state.camera.lend(feet + up * at, front, away, how.lens()),
        stage: state.showroom_stage.replace(stage),
        mode: std::mem::take(&mut state.gui_state.build.showroom_mode),
    });
    state.gui_state.build.showroom_active = true;
}

/// After the world's passes, before the interface: the picture is kept once it has settled, and everything lent is your own
/// again. The frame is cleared to the page's ground.
pub(crate) fn after_world(state: &mut EngineState, frame: Option<&(wgpu::SurfaceTexture, wgpu::TextureView)>) {
    let Some(lent) = state.portrait.lent.take() else { return };
    state.gui_state.build.showroom_active = false;
    state.gui_state.build.showroom_mode = lent.mode;
    state.showroom_stage = lent.stage;
    state.showroom_return_pos = lent.return_pos;
    state.camera.take_back(lent.view);
    let Some((image, view)) = frame else { return };
    shot(state, image);
    let r = &gpu!(state).renderer;
    crate::renderer::pages_gpu::clear(&r.device, &r.queue, view, crate::engine::frame_world_passes::PAGE_GROUND, None);
}

/// One more frame of it: the picture is kept once all you wear is made and the light has settled.
fn shot(state: &mut EngineState, image: &wgpu::SurfaceTexture) {
    let made = own_body_made(state, FigureKey::Showroom);
    let Some(s) = state.portrait.shoot.as_mut() else { return };
    if !made && s.began.elapsed().as_secs_f32() < s.how.at_most_s {
        (s.frames, s.since) = (0, Instant::now());
        return;
    }
    s.frames += 1;
    if s.frames < s.how.frames.max(1) || s.since.elapsed().as_secs_f32() < s.how.seconds {
        return;
    }
    let Some(s) = state.portrait.shoot.take() else { return };
    let whole = gpu!(state).renderer.picture_of(image);
    let kept = keep_piece(state, image, middle(whole.width(), whole.height(), s.how.wide), s.how.across, false);
    let size = egui::vec2(kept.texture.width() as f32, kept.texture.height() as f32);
    let file = humanity_systems::persistence::picture_path(&humanity_systems::persistence::saves_dir(), &state.gui_state.player.save_slot);
    state.gui_state.player.portrait.shown = Some(Shown { picture: kept.id, size, file: file.clone() });
    if let Some(file) = file {
        write(state, &kept, file);
    }
    let old = state.portrait.kept.replace((kept, s.look, Instant::now()));
    drop_pictures(state, old.map(|(k, _, _)| k));
}

/// The picture's corner and size in a `w` by `h` frame: its middle, as high as the frame and `wide` times that across.
fn middle(w: u32, h: u32, wide: f32) -> [u32; 4] {
    let pw = ((h as f32 * wide.clamp(0.2, 2.0)) as u32).min(w).max(2) & !1;
    [(w - pw) / 2, 0, pw, h.max(2) & !1]
}

/// The picture's file, written by a worker: reading it back from the card takes this frame, packing it does not.
fn write(state: &mut EngineState, kept: &Kept, file: PathBuf) {
    let (w, h) = (kept.texture.width(), kept.texture.height());
    let read = gpu!(state).renderer.read_texture_rgba(&kept.texture, w, h);
    let job = move || {
        let packed = read.and_then(|dots| packed(dots, w, h));
        if let Err(e) = packed.and_then(|png| humanity_core::atomic_write::write_atomic(&file, &png)) {
            log::warn!("[Portrait] your picture could not be written: {e}");
        }
    };
    let path = state.gui_state.player.portrait.shown.as_ref().and_then(|s| s.file.clone()).unwrap_or_default();
    match std::thread::Builder::new().name("portrait".into()).spawn(job) {
        Ok(writing) => state.portrait.writing = Some((writing, path)),
        Err(e) => log::warn!("[Portrait] your picture could not be written: {e}"),
    }
}

/// The dots as a PNG with nothing seen through: what the frame holds there is no measure of that.
fn packed(mut dots: Vec<u8>, w: u32, h: u32) -> Result<Vec<u8>, String> {
    dots.chunks_exact_mut(4).for_each(|d| d[3] = 255);
    let image = image::RgbaImage::from_raw(w, h, dots).ok_or("its dots do not fill it")?;
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(png.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::camera::{Camera, CameraMode};

    fn how() -> How {
        humanity_core::data_parse::parse_ron::<How>(&std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/showroom/portrait.ron")).unwrap()).expect("portrait.ron reads")
    }

    /// Where a point `up` metres over the soles is in the picture: -1 its lower edge, 1 its upper.
    fn shown_at(camera: &Camera, feet: Vec3, up: f32) -> Vec3 {
        camera.view_projection_matrix().project_point3(feet + Vec3::Y * up)
    }

    /// THE WHOLE OF YOU IS IN THE PICTURE, the shortest and the tallest alike, as much over the head as under the feet, and in
    /// the strip that is kept of it.
    #[test]
    fn the_whole_of_you_is_in_the_picture() {
        let (how, feet) = (how(), Vec3::new(812.0, -40.0, 2300.0));
        for tall in [1.35_f32, 1.7, 2.1] {
            let mut camera = Camera::new();
            camera.aspect = 2560.0 / 1440.0;
            let (away, at) = how.stands(tall);
            camera.lend(feet + Vec3::Y * at, body_rotation(Vec3::Y, how.round_deg.to_radians()) * Vec3::Z, away, how.lens());
            let (soles, crown) = (shown_at(&camera, feet, 0.0), shown_at(&camera, feet, tall));
            assert!(soles.y > -1.0 && crown.y < 1.0, "{tall} m tall: from {} to {}", soles.y, crown.y);
            assert!(crown.y - soles.y > 1.6, "{tall} m tall fills too little of it: {}", crown.y - soles.y);
            assert!((soles.y + crown.y).abs() < 0.05, "{tall} m tall: as much over as under, {} and {}", soles.y, crown.y);
            assert!(soles.x.abs() < 0.01, "{tall} m tall stands in the middle, not at {}", soles.x);
            // The arms: a hand's reach to each side, half a metre, is inside the strip.
            let [_, _, pw, ph] = middle(2560, 1440, how.wide);
            let half_m = tall * how.shows * 0.5 * pw as f32 / ph as f32;
            assert!(half_m > 0.28 * tall, "{tall} m tall: {half_m} m to each side");
        }
    }

    /// THE CAMERA STANDS IN FRONT OF YOU, and your own view is as it was once it is given back, also in the middle of a change
    /// of view and on a planet's side.
    #[test]
    fn your_own_view_comes_back() {
        for up in [Vec3::Y, Vec3::new(0.6, 0.2, -0.77).normalize()] {
            let mut camera = Camera::new();
            camera.position = Vec3::new(30.0, 4.0, -12.0);
            if up != Vec3::Y {
                camera.set_surface_up(up);
            }
            (camera.yaw, camera.pitch, camera.fov_degrees) = (1.1, -0.3, 82.0);
            camera.switch_mode(CameraMode::ThirdPerson);
            camera.update_transition(0.1);
            let before = camera.view_projection_matrix();
            let front = body_rotation(up, 0.3) * Vec3::Z;
            let own = camera.lend(camera.position, front, 4.0, 24.0);
            let eye = camera.effective_position() - camera.position;
            assert!((eye.normalize() - front).length() < 1e-3, "in front of you, not at {eye}");
            assert!((eye.length() - 4.0).abs() < 1e-3);
            camera.take_back(own);
            assert!(camera.mode == CameraMode::ThirdPerson && camera.view_projection_matrix().abs_diff_eq(before, 1e-5));
        }
    }

    /// A NEW PICTURE ONLY WHEN YOU LOOK ANOTHER WAY; with all reuse off, every few seconds.
    #[test]
    fn a_new_picture_when_you_look_another_way() {
        let look = Look { who: Appearance::default(), wears: Outfit::default(), key: "k".into() };
        let mut hat = look.clone();
        hat.wears.equipped.insert("head".into(), "straw_hat".into());
        let mut tanned = look.clone();
        tanned.who.skin_tone[0] *= 0.5;
        assert!(due(None, &look, true), "there is none yet");
        assert!(!due(Some((&look, 9999.0)), &look, true), "the same look is not drawn again");
        for other in [&hat, &tanned] {
            assert!(due(Some((&look, 0.1)), other, true), "another look is");
        }
        assert!(!due(Some((&look, ANEW_S - 1.0)), &look, false) && due(Some((&look, ANEW_S + 1.0)), &look, false));
    }

    /// The strip kept is inside the frame, whatever its shape.
    #[test]
    fn the_strip_is_inside_the_frame() {
        for (w, h) in [(2560, 1440), (1280, 720), (801, 1399), (300, 1200), (3, 3)] {
            let [x, y, pw, ph] = middle(w, h, 0.5);
            assert!(x + pw <= w && y + ph <= h && pw > 0 && ph > 0, "{w} by {h}: {x} {y} {pw} {ph}");
        }
    }

    /// The file is a PNG of the same dots that nothing shines through.
    #[test]
    fn the_file_is_a_picture_of_the_same_dots() {
        let dots: Vec<u8> = (0..4 * 6 * 4).map(|n| n as u8).collect();
        let read = image::load_from_memory(&packed(dots.clone(), 4, 6).unwrap()).unwrap().to_rgba8();
        assert_eq!(read.dimensions(), (4, 6));
        for (was, is) in dots.chunks_exact(4).zip(read.pixels()) {
            assert_eq!([was[0], was[1], was[2], 255], is.0);
        }
        assert!(packed(vec![0; 5], 4, 6).is_err());
    }
}
