//! HOW LOUD WHAT THE APP PLAYS IS, RIGHT NOW (2027-01-01, docs/design/loudness.md, "What you hear now"): the last stop of
//! the mixer, after every volume, so Settings > Sound can show a level that moves with what comes out. It changes no
//! sound. Voices of a call and a film's own sound go to the sound card by ways of their own and are not in it.

use std::sync::atomic::{AtomicU32, Ordering};

/// The loudest sample since somebody last asked, as the bits of an f32 that is never below 0 (so a bigger number has
/// bigger bits, and the larger of two is found without a lock).
static LOUDEST: AtomicU32 = AtomicU32::new(0);

/// The loudest sample played since the last call, 0 to 1 and over where it would be cut off.
pub fn heard() -> f32 {
    take(&LOUDEST)
}

fn take(loudest: &AtomicU32) -> f32 {
    f32::from_bits(loudest.swap(0, Ordering::Relaxed))
}

/// It listens in on everything a mixer sends out, and keeps the loudest here.
struct Listener(&'static AtomicU32);

impl kira::effect::EffectBuilder for Listener {
    type Handle = ();
    fn build(self) -> (Box<dyn kira::effect::Effect>, ()) {
        (Box::new(self), ())
    }
}

impl kira::effect::Effect for Listener {
    fn process(&mut self, input: &mut [kira::Frame], _dt: f64, _info: &kira::info::Info) {
        let loudest = input.iter().fold(0.0f32, |most, f| most.max(f.left.abs()).max(f.right.abs()));
        // f32::max passes over what is no number.
        self.0.fetch_max(loudest.to_bits(), Ordering::Relaxed);
    }
}

/// The app's mixer's settings, with the listener at its end.
pub(super) fn settings<B: kira::backend::Backend>() -> kira::AudioManagerSettings<B>
where
    B::Settings: Default,
{
    listened(&LOUDEST)
}

fn listened<B: kira::backend::Backend>(to: &'static AtomicU32) -> kira::AudioManagerSettings<B>
where
    B::Settings: Default,
{
    kira::AudioManagerSettings { main_track_builder: kira::track::MainTrackBuilder::new().with_effect(Listener(to)), ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the mixer plays is heard at the loudness it is played at, and once.
    ///
    /// Seen red 2027-01-01 with the loudest kept after it was asked for: "asked again, nothing was played in
    /// between" (0.4).
    #[test]
    fn it_hears_what_is_played() {
        // A place of its own: other tests play sounds beside this one.
        static HERE: AtomicU32 = AtomicU32::new(0);
        let manager = kira::AudioManager::<kira::backend::mock::MockBackend>::new(listened(&HERE)).unwrap();
        let mut audio = crate::audio::AudioManager::with_manager(manager);
        audio.set_mixer_buffer_seconds(0.01);
        audio.set_master_volume(0.5);
        audio.play_made(vec![[0.5, -0.8]; 48_000], 48_000, "made", 1.0, "sfx").unwrap();
        audio.run_mixer_once();
        audio.run_mixer_once();
        let loud = take(&HERE);
        assert!((loud - 0.4).abs() < 0.02, "0.8 at half the volume, and it says {loud}");
        assert_eq!(take(&HERE), 0.0, "asked again, nothing was played in between");
    }
}
