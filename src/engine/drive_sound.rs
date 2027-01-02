//! What moves under the homes, heard (2027-01-01, docs/design/ship-network.md): the freight carts, the cargo hall's crane and lifter and the trams each
//! hum as softly as `data/ways/sounds.ron` says, from the side they are on, higher the faster they go. On the ambience bus with the
//! ship's own hum. One voice for each kind, however many of them are near.

use std::collections::BTreeMap;
use std::time::Duration;

use glam::Vec3;
use humanity_core::audio::electric_drive::{self, Sound};
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::Tween;

use crate::engine::state::EngineState;

/// What is so much over or under you is behind a deck, metres.
const SAME_FLOOR_M: f32 = 8.0;

/// Something that runs: its kind (a row of sounds.ron), where it is, ship metres, and how fast it goes.
pub(crate) type Runs = (String, Vec3, f32);

/// The engine's own: a voice for each kind.
#[derive(Default)]
pub(crate) struct DriveSound {
    voices: BTreeMap<String, Voice>,
}

#[derive(Default)]
struct Voice {
    /// The round, and what it was made of; while it is being made, the thread that makes it.
    made: Option<(Sound, StaticSoundData)>,
    making: Option<std::thread::JoinHandle<(Sound, Vec<f32>)>>,
    plays: Option<StaticSoundHandle>,
}

/// What of one kind is heard at `eye` with `right` to the right: how loud, from which side, and how fast its round is played.
fn heard<'a>(sound: &Sound, runs: impl Iterator<Item = &'a Runs>, eye: Vec3, right: Vec3) -> (f32, f32, f32) {
    let (mut power, mut side, mut rate) = (0.0_f32, 0.0_f32, (0.0_f32, 0.5_f32));
    for (_, at, speed) in runs.filter(|r| (r.1.y - eye.y).abs() < SAME_FLOOR_M) {
        let to = *at - eye;
        let loud = sound.at(to.length(), *speed);
        power += loud * loud;
        side += loud * loud * to.dot(right) / to.length().max(sound.loudest_m);
        // The loudest of them gives the tone.
        if loud > rate.0 {
            rate = (loud, sound.rate(*speed));
        }
    }
    (power.sqrt().min(sound.loud), if power > 0.0 { 0.7 * side / power } else { 0.0 }, rate.1)
}

/// Once a frame.
pub(crate) fn frame(state: &mut EngineState) {
    let world = crate::engine::music::world_heard(state);
    let settings = &state.gui_state.prefs.settings;
    let bus = settings.master_volume.clamp(0.0, 1.0) * settings.music.ambience_volume.clamp(0.0, 1.0) * world;
    let (eye, right) = (state.camera.effective_position(), state.camera.view_matrix().row(0).truncate());
    let Some(moving) = state.zone_view.moving().filter(|_| bus > 0.0 && state.aboard_station) else {
        return state.drive_sound.voices.values_mut().for_each(Voice::hush);
    };
    let mut runs = crate::engine::carts::runs(state);
    runs.extend(crate::engine::trams::runs(state));
    runs.extend(crate::engine::goods::runs(state));
    for (id, sound) in &moving.sounds {
        let (loud, side, rate) = heard(sound, runs.iter().filter(|r| r.0 == *id), eye, right);
        let v = state.drive_sound.voices.entry(id.clone()).or_default();
        if loud <= 1.0e-4 {
            v.hush();
            continue;
        }
        if v.making.as_ref().is_some_and(|m| m.is_finished()) {
            v.made = v.making.take().and_then(|m| m.join().ok()).map(|(of, round)| {
                let frames = round.into_iter().map(|s| kira::Frame { left: s, right: s }).collect();
                (of, StaticSoundData { sample_rate: electric_drive::RATE, frames, settings: StaticSoundSettings::new().loop_region(..), slice: None })
            });
        }
        if v.made.as_ref().is_none_or(|m| m.0 != *sound) {
            v.hush();
            let of = *sound;
            v.making.get_or_insert_with(|| std::thread::spawn(move || (of, electric_drive::round(&of, 7))));
            continue;
        }
        let (volume, panning, rate) = (humanity_core::audio::decibels(f64::from(loud * bus)), kira::Panning(side), kira::PlaybackRate(f64::from(rate)));
        if let Some(p) = &mut v.plays {
            let soon = Tween { duration: Duration::from_millis(120), ..Default::default() };
            p.set_volume(volume, soon);
            p.set_panning(panning, soon);
            p.set_playback_rate(rate, soon);
        } else if let (Some(audio), Some((_, round))) = (state.audio.as_mut(), &v.made) {
            let from_nothing = Tween { duration: Duration::from_millis(600), ..Default::default() };
            v.plays = audio.play_data(round.volume(volume).panning(panning).playback_rate(rate).fade_in_tween(from_nothing)).map_err(|e| log::warn!("[Audio] a {id}: {e}")).ok();
        }
    }
}

impl Voice {
    fn hush(&mut self) {
        if let Some(mut p) = self.plays.take() {
            p.stop(Tween { duration: Duration::from_millis(600), ..Default::default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cart_is_heard_from_its_side_and_not_through_the_deck() {
        let sound = Sound { loud: 0.1, loudest_m: 1.5, heard_m: 22.0, tone_hz: 118.0, rolls: 1.4, fastest_m_s: 2.5 };
        let eye = Vec3::new(0.0, -16.3, 0.0);
        let cart = |x: f32, y: f32, speed: f32| ("cart".to_string(), Vec3::new(x, y, 0.0), speed);
        let ears = |r: &[Runs]| heard(&sound, r.iter(), eye, Vec3::X);
        let (near, side, _) = ears(&[cart(4.0, -18.0, 1.0)]);
        assert!(near > 0.005 && near < 0.1 && side > 0.5, "{near} from {side}");
        assert!(ears(&[cart(-4.0, -18.0, 1.0)]).1 < -0.5);
        assert_eq!(ears(&[cart(4.0, -18.0, 0.0)]).0, 0.0, "it stands");
        assert_eq!(ears(&[cart(1.0, 0.0, 2.0)]).0, 0.0, "the deck is between");
        let both = ears(&[cart(4.0, -18.0, 1.0), cart(12.0, -18.0, 2.5)]);
        assert!(both.0 > near && (both.2 - sound.rate(1.0)).abs() < 1.0e-6, "the near one gives the tone");
    }
}
