//! What a fountain sounds like where you stand (2026-12-24, docs/design/water-effects.md): the round that
//! `humanity_core::audio::falling_water` makes, played on for as long as one runs within hearing, louder the nearer it is
//! and from the side it is on. On the ambience bus, as the ship's hum is, and silent when the hum is.

use std::time::Duration;

use glam::Vec3;
use humanity_core::audio::falling_water::{self, Sound};
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::Tween;

use crate::engine::state::EngineState;

/// The engine's own.
#[derive(Default)]
pub(crate) struct WaterSound {
    /// The round, and what it was made of; while it is being made, the thread that makes it.
    made: Option<(Sound, StaticSoundData)>,
    making: Option<std::thread::JoinHandle<(Sound, Vec<[f32; 2]>)>>,
    voice: Option<StaticSoundHandle>,
}

/// How loud the fountains `at` are together to ears at `eye` whose right is `right`, and from which side: -1 to 1. Each
/// with how strong it is beside the town square's: a tap that runs is no fountain.
fn heard(sound: &Sound, at: impl Iterator<Item = (Vec3, f32)>, eye: Vec3, right: Vec3) -> (f32, f32) {
    let (mut power, mut side) = (0.0, 0.0);
    for (p, strong) in at {
        let to = p - eye;
        let loud = sound.at(to.length()).powi(2) * strong.min(1.0);
        power += loud;
        // Beside it, it is all round you.
        side += loud * to.dot(right) / to.length().max(sound.loudest_m);
    }
    (sound.loud * power.sqrt().min(1.0), if power > 0.0 { 0.7 * side / power } else { 0.0 })
}

/// Once a frame.
pub(crate) fn frame(state: &mut EngineState) {
    let world = crate::engine::music::world_heard(state);
    let settings = &state.gui_state.prefs.settings;
    let bus = settings.master_volume.clamp(0.0, 1.0) * settings.music.ambience_volume.clamp(0.0, 1.0) * world;
    let (eye, right) = (state.camera.seen_from(), state.camera.view_matrix().row(0).truncate());
    let w = &mut state.water_sound;
    let Some((sound, (loud, side))) = state.gpu.as_ref().filter(|_| bus > 0.0).map(|g| {
        let water = &g.renderer.moving_water;
        (*water.sound(), heard(water.sound(), water.running(), eye, right))
    }) else {
        return w.hush();
    };
    if loud <= 0.0 {
        return w.hush();
    }
    if w.making.as_ref().is_some_and(|m| m.is_finished()) {
        w.made = w.making.take().and_then(|m| m.join().ok()).map(|(sound, frames)| {
            let frames = frames.into_iter().map(|[left, right]| kira::Frame { left, right }).collect();
            (sound, StaticSoundData { sample_rate: falling_water::RATE, frames, settings: StaticSoundSettings::new().loop_region(..), slice: None })
        });
    }
    if w.made.as_ref().is_none_or(|m| m.0 != sound) {
        w.hush();
        w.making.get_or_insert_with(|| std::thread::spawn(move || (sound, falling_water::round(&sound, 11))));
        return;
    }
    let (volume, panning) = (humanity_core::audio::decibels(f64::from(loud * bus)), kira::Panning(side));
    if let Some(v) = &mut w.voice {
        let soon = Tween { duration: Duration::from_millis(80), ..Default::default() };
        v.set_volume(volume, soon);
        v.set_panning(panning, soon);
    } else if let (Some(audio), Some((_, round))) = (state.audio.as_mut(), &w.made) {
        let from_nothing = Tween { duration: Duration::from_millis(400), ..Default::default() };
        w.voice = audio.play_data(round.volume(volume).panning(panning).fade_in_tween(from_nothing)).map_err(|e| log::warn!("[Audio] a fountain: {e}")).ok();
    }
}

impl WaterSound {
    fn hush(&mut self) {
        if let Some(mut v) = self.voice.take() {
            v.stop(Tween { duration: Duration::from_millis(400), ..Default::default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fountain_is_heard_from_its_side_and_not_from_afar() {
        let sound = Sound { loud: 0.5, loudest_m: 2.0, heard_m: 30.0, bubbles: 100.0, small_mm: 1.0, large_mm: 8.0, hiss: 0.2 };
        let ears = |at: &[Vec3]| heard(&sound, at.iter().map(|p| (*p, 1.0)), Vec3::new(1.0, 1.7, 0.0), Vec3::X);
        let (near, side) = ears(&[Vec3::new(6.0, 1.7, 0.0)]);
        assert!((0.1..0.25).contains(&near) && side > 0.6, "it comes from {side}");
        assert!(ears(&[Vec3::new(-6.0, 1.7, 0.0)]).1 < -0.6);
        assert_eq!(ears(&[Vec3::new(40.0, 0.0, 0.0)]).0, 0.0);
        assert_eq!(ears(&[]), (0.0, 0.0));
        let (two, middle) = ears(&[Vec3::new(6.0, 1.7, 0.0), Vec3::new(-4.0, 1.7, 0.0)]);
        assert!(two > near && middle.abs() < 1.0e-4, "two of them, one on each side: {two} from {middle}");
        let tap = heard(&sound, [(Vec3::new(6.0, 1.7, 0.0), 0.01)].into_iter(), Vec3::new(1.0, 1.7, 0.0), Vec3::X).0;
        assert!((tap / near - 0.1).abs() < 1.0e-3, "a hundredth as strong, a tenth as loud: {tap}");
    }
}
