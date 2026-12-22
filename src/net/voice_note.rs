//! Voice messages (2026-12-08, docs/design/voice-messages.md; the village pilot's gap C4 in
//! docs/design/mobile-pilot.md): the rules from data/chat/voice_messages.json, a recording made
//! into one Ogg Opus file and back into sound, and the recorder that runs the microphone.
//!
//! No second audio stack: the microphone is opened, resampled and cleaned exactly as a call's is
//! (`net::voice`: `find_device`, `build_input`, `Resampler`, `InputProcessor`; on Android cpal's
//! input stream already asks for the voice-communication source, vendor/ndk), Opus is the same
//! libopus, and the file is `net::ogg_opus`. The GUI is src/gui/pages/chat/voice_note.rs; the
//! website's twin is web/chat/chat-voice-notes.js. No speech-to-text and no model of any kind: a
//! voice message is the sound and nothing else (CLAUDE.md, "AI is optional").

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use humanity_core::i18n::{t, tf};
use serde::Deserialize;

use super::ogg_opus;
use super::voice::{self, FRAME, MESSAGE_PACKET_MAX, SR};

/// The rules file, relative to the data folder.
pub const RULES_FILE: &str = "chat/voice_messages.json";

/// What an Ogg page costs per second of a voice message beyond the Opus packets themselves: one
/// page a second (27 bytes of header and 50 lacing values). Used for the size a level is said to
/// cost a minute, so the words match what is sent.
pub const OGG_BYTES_PER_SECOND: u32 = 80;

/// How much longer than `max_seconds` a received voice message may be and still play: a browser's
/// recorder stops a frame or two after it was told to.
pub const PLAY_SLACK_MS: u64 = 2_000;

/// One bitrate a person can choose in Settings > Files in messages.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Level {
    pub id: String,
    pub bitrate_bps: u32,
    /// Words in data/i18n/en.json: the choice's name, and its hint.
    pub label_key: String,
    pub hint_key: String,
}

impl Level {
    /// About how many kilobytes a minute at this level costs, the file's pages counted.
    pub fn kb_per_minute(&self) -> u64 {
        ((self.bitrate_bps / 8 + OGG_BYTES_PER_SECOND) as u64 * 60 + 500) / 1000
    }
}

/// data/chat/voice_messages.json: every number a voice message goes by (its `about` says what each
/// one is for).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Rules {
    pub max_seconds: u32,
    pub max_bytes_per_second: u32,
    pub min_ms: u32,
    pub tap_ms: u32,
    pub slide_cancel_points: f32,
    pub default_level: String,
    pub levels: Vec<Level>,
}

impl Rules {
    /// The longest a voice message may be, in milliseconds.
    pub fn max_ms(&self) -> u64 {
        self.max_seconds as u64 * 1000
    }

    /// The biggest a voice message file may be: `max_seconds` at `max_bytes_per_second`. Both apps
    /// refuse to send a bigger one and refuse to fetch one.
    pub fn max_bytes(&self) -> usize {
        self.max_seconds as usize * self.max_bytes_per_second as usize
    }

    /// The level named `id`, or the file's default for an empty or unknown id.
    pub fn level(&self, id: &str) -> &Level {
        self.levels
            .iter()
            .find(|l| l.id == id)
            .or_else(|| self.levels.iter().find(|l| l.id == self.default_level))
            .unwrap_or(&self.levels[0])
    }
}

/// Read a rules file: refused when it is not one, or when its numbers could not work together (a
/// level the size cap would refuse, a default it does not list, a shortest message longer than the
/// longest).
pub fn parse_rules(text: &str) -> Result<Rules, String> {
    let r: Rules = serde_json::from_str(text).map_err(|e| format!("not a voice-message rules file: {e}"))?;
    if r.levels.is_empty() {
        return Err("it lists no levels".into());
    }
    for (i, l) in r.levels.iter().enumerate() {
        if l.id.trim().is_empty() || l.label_key.trim().is_empty() || l.hint_key.trim().is_empty() {
            return Err(format!("level {i} has no id, no label_key or no hint_key"));
        }
        if r.levels[..i].iter().any(|o| o.id == l.id) {
            return Err(format!("the level {:?} is listed twice", l.id));
        }
        // Opus speech runs from 6 kbit/s; past 32 it is no longer a voice message's size.
        if !(6_000..=32_000).contains(&l.bitrate_bps) {
            return Err(format!("the level {:?} asks for {} bit/s; a voice message is 6000 to 32000", l.id, l.bitrate_bps));
        }
        if l.bitrate_bps / 8 + OGG_BYTES_PER_SECOND > r.max_bytes_per_second {
            return Err(format!("the level {:?} would make files bigger than max_bytes_per_second allows", l.id));
        }
    }
    if !r.levels.iter().any(|l| l.id == r.default_level) {
        return Err(format!("default_level {:?} is not one of the levels", r.default_level));
    }
    if !(1..=3600).contains(&r.max_seconds) {
        return Err("max_seconds must be 1 to 3600".into());
    }
    if r.min_ms as u64 >= r.max_ms() {
        return Err("min_ms must be shorter than max_seconds".into());
    }
    if !(1..=2000).contains(&r.tap_ms) {
        return Err("tap_ms must be 1 to 2000".into());
    }
    if !(r.slide_cancel_points > 0.0 && r.slide_cancel_points.is_finite()) {
        return Err("slide_cancel_points must be more than 0".into());
    }
    Ok(r)
}

/// The rules, read once: the data folder's copy, else the built-in one (logged).
pub fn rules() -> &'static Rules {
    static RULES: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    RULES.get_or_init(|| {
        let path = humanity_core::storage::data_dir().join(RULES_FILE);
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse_rules(&t)) {
            Ok(r) => r,
            Err(why) => {
                humanity_core::embedded_data::note_builtin_copy("chat/voice_messages.json", format!("{} could not be used ({why})", path.display()));
                const BUILT_IN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chat/voice_messages.json"));
                parse_rules(BUILT_IN).expect("the built-in data/chat/voice_messages.json is held valid by voice_note_tests")
            }
        }
    })
}

/// A finished recording: the Ogg Opus file and how long its sound is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    pub bytes: Vec<u8>,
    pub ms: u64,
}

/// Turns 48 kHz mono sound into a voice-message file, a 20 ms frame at a time, so the file is
/// ready the moment recording stops.
pub struct MessageEncoder {
    enc: voice::Encoder,
    writer: ogg_opus::Writer,
    /// Sound given but not yet a whole frame.
    pending: Vec<f32>,
    /// Samples of real sound given so far.
    input: u64,
    pcm: [i16; FRAME],
    packet: Vec<u8>,
}

impl MessageEncoder {
    /// A file at `bitrate_bps`, its stream numbered `serial`.
    pub fn new(bitrate_bps: u32, serial: u32) -> Result<Self, String> {
        let (enc, lookahead) = voice::Encoder::for_messages(bitrate_bps as i32)?;
        Ok(MessageEncoder {
            enc,
            writer: ogg_opus::Writer::new(serial, 1, lookahead),
            pending: Vec::with_capacity(FRAME * 2),
            input: 0,
            pcm: [0; FRAME],
            packet: vec![0; 1500],
        })
    }

    /// Add sound (48 kHz mono, -1 to 1).
    pub fn push(&mut self, pcm: &[f32]) -> Result<(), String> {
        self.input += pcm.len() as u64;
        self.pending.extend_from_slice(pcm);
        while self.pending.len() >= FRAME {
            let frame: Vec<f32> = self.pending.drain(..FRAME).collect();
            self.encode_frame(&frame)?;
        }
        Ok(())
    }

    /// How long the sound given so far is, in milliseconds.
    pub fn input_ms(&self) -> u64 {
        self.input * 1000 / SR as u64
    }

    /// How big the file is so far.
    pub fn bytes(&self) -> usize {
        self.writer.len()
    }

    /// End the file: the last part frame and the encoder's look-ahead are filled out with silence
    /// so the last real sound comes out of the encoder, and the file's end is set to the sound's
    /// real length so the padding is never played.
    pub fn finish(mut self) -> Result<Recording, String> {
        while self.writer.sound_samples() < self.input {
            let mut frame = std::mem::take(&mut self.pending);
            frame.resize(FRAME, 0.0);
            self.encode_frame(&frame)?;
        }
        let ms = self.input_ms();
        Ok(Recording { bytes: self.writer.finish(self.input)?, ms })
    }

    fn encode_frame(&mut self, frame: &[f32]) -> Result<(), String> {
        for (s, &v) in self.pcm.iter_mut().zip(frame) {
            *s = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
        let n = self.enc.encode(&self.pcm, &mut self.packet).ok_or("the Opus encoder failed")?;
        self.writer.push(&self.packet[..n])
    }
}

/// Make a whole voice-message file from 48 kHz mono sound at once.
pub fn encode_pcm(pcm: &[f32], bitrate_bps: u32, serial: u32) -> Result<Recording, String> {
    let mut e = MessageEncoder::new(bitrate_bps, serial)?;
    e.push(pcm)?;
    e.finish()
}

/// A voice message's sound: 48 kHz mono, -1 to 1, and its length.
#[derive(Debug, Clone)]
pub struct Decoded {
    pub pcm: Vec<f32>,
    pub ms: u64,
}

/// Read and decode a voice-message file into its sound. Refused when it is bigger than `max_bytes`,
/// longer than `max_ms` (plus `PLAY_SLACK_MS`), or not an Ogg Opus file in the shape both apps
/// write (`ogg_opus::read`). Two channels are mixed to one, the header's output gain is applied, the
/// pre-skip is dropped and the trimmed end is cut.
pub fn decode(bytes: &[u8], max_bytes: usize, max_ms: u64) -> Result<Decoded, String> {
    let s = ogg_opus::read(bytes, max_bytes)?;
    if s.duration_ms() > max_ms + PLAY_SLACK_MS {
        return Err(tf("voice_note.why.too_long", &[("seconds", &(s.duration_ms() / 1000))]));
    }
    let channels = s.head.channels as usize;
    let mut dec = voice::Decoder::with_channels(s.head.channels)?;
    let mut buf = vec![0i16; MESSAGE_PACKET_MAX * channels];
    let pre_skip = s.head.pre_skip as usize;
    let want = pre_skip + s.samples() as usize;
    let gain = s.head.gain_factor();
    let mut pcm = Vec::with_capacity(want);
    for p in &s.packets {
        if pcm.len() >= want {
            break;
        }
        let n = dec.decode_message(p, &mut buf).ok_or_else(|| t("voice_note.why.packet"))?;
        for i in 0..n {
            let v = if channels == 2 { (buf[2 * i] as f32 + buf[2 * i + 1] as f32) * 0.5 } else { buf[i] as f32 };
            pcm.push((v / 32768.0 * gain).clamp(-1.0, 1.0));
        }
    }
    if pcm.len() < want {
        return Err(t("voice_note.why.short").into());
    }
    pcm.truncate(want);
    pcm.drain(..pre_skip);
    Ok(Decoded { pcm, ms: s.duration_ms() })
}

/// Why a recording could not start or did not finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordError {
    /// A call, a voice room or the microphone test has the microphone.
    InUse,
    /// No microphone could be opened; the reason, as the system gave it.
    NoMicrophone(String),
    /// Something else went wrong while recording.
    Failed(String),
}

const RUN: u8 = 0;
const FINISH: u8 = 1;
const DISCARD: u8 = 2;

/// What the recorder's thread and the screen share.
struct Shared {
    stop: AtomicU8,
    /// Sound has arrived from the microphone (until then the screen says it is starting).
    hearing: AtomicBool,
    elapsed_ms: AtomicU64,
    /// The last frame's loudest sample (f32 bits), for the meter.
    level: AtomicU32,
    /// The thread stopped by itself at the longest a message may be (or the size cap).
    reached_max: AtomicBool,
}

/// One recording in progress: its thread holds the microphone until stopped.
pub struct Recorder {
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<Result<Option<Recording>, RecordError>>>,
}

impl Recorder {
    /// Start recording from `input_device` (empty: the system's default) at `bitrate_bps`, for at
    /// most `max_ms` and `max_bytes`. Refused at once while a call or a voice room holds the
    /// microphone.
    pub fn start(input_device: &str, bitrate_bps: u32, max_ms: u64, max_bytes: usize) -> Result<Recorder, RecordError> {
        // In a test, the test that keeps voice sessions live finishes first (BUG-562, voice.rs
        // `TEST_SESSION_TURN`): a session it holds is not a call the person is in.
        #[cfg(test)]
        let _turn = voice::TEST_SESSION_TURN.lock().unwrap_or_else(|held| held.into_inner());
        if voice::voice_session_running() || voice::mic_test_running() {
            return Err(RecordError::InUse);
        }
        // A test build never opens a microphone: it hears what the test set (`set_stand_in`), or
        // finds none.
        #[cfg(not(test))]
        let source = Source::Microphone(input_device.to_string());
        #[cfg(test)]
        let source = {
            let _ = input_device;
            match STAND_IN.with(|c| c.borrow().clone()) {
                Some(StandIn::Sound(pcm)) => Source::Sound(pcm),
                Some(StandIn::Missing(reason)) => Source::Missing(reason),
                None => Source::Missing("a test never opens a real microphone".into()),
            }
        };
        let shared = Arc::new(Shared {
            stop: AtomicU8::new(RUN),
            hearing: AtomicBool::new(false),
            elapsed_ms: AtomicU64::new(0),
            level: AtomicU32::new(0),
            reached_max: AtomicBool::new(false),
        });
        let s = shared.clone();
        let thread = std::thread::Builder::new()
            .name("voice-message".into())
            .spawn(move || record(&s, source, bitrate_bps, max_ms, max_bytes))
            .map_err(|e| RecordError::Failed(e.to_string()))?;
        Ok(Recorder { shared, thread: Some(thread) })
    }

    /// Has sound arrived from the microphone yet?
    pub fn hearing(&self) -> bool {
        self.shared.hearing.load(Ordering::Relaxed)
    }

    /// How long the recording is so far, in milliseconds.
    pub fn elapsed_ms(&self) -> u64 {
        self.shared.elapsed_ms.load(Ordering::Relaxed)
    }

    /// How loud the microphone is now (0 to 1).
    pub fn level(&self) -> f32 {
        f32::from_bits(self.shared.level.load(Ordering::Relaxed))
    }

    /// Did it stop by itself, at the longest a message may be?
    pub fn reached_max(&self) -> bool {
        self.shared.reached_max.load(Ordering::Relaxed)
    }

    /// Has the thread ended (stopped by itself, at the longest, or because it failed)?
    pub fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }

    /// Ask it to stop and keep what was recorded.
    pub fn stop(&self) {
        let _ = self.shared.stop.compare_exchange(RUN, FINISH, Ordering::SeqCst, Ordering::SeqCst);
    }

    /// Ask it to stop and throw away what was recorded.
    pub fn discard(&self) {
        self.shared.stop.store(DISCARD, Ordering::SeqCst);
    }

    /// Once ended: the recording (None when thrown away), or why there is none.
    pub fn take(&mut self) -> Option<Result<Option<Recording>, RecordError>> {
        if !self.ended() {
            return None;
        }
        let t = self.thread.take()?;
        Some(t.join().unwrap_or_else(|_| Err(RecordError::Failed(humanity_core::i18n::t("voice_note.why.recorder_stopped").into()))))
    }
}

impl Drop for Recorder {
    /// A recorder dropped while running (its conversation closed, the app quitting) throws its
    /// sound away and lets go of the microphone.
    fn drop(&mut self) {
        self.discard();
    }
}

/// A stream number for one file: it only has to differ between streams in one file, and a voice
/// message holds one, so the clock is plenty.
fn serial_now() -> u32 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    (nanos as u32) ^ ((nanos >> 32) as u32)
}

/// Where a recording's sound comes from.
enum Source {
    /// The microphone named (empty: the system's default), opened the way a call opens it.
    #[cfg_attr(test, allow(dead_code))]
    Microphone(String),
    /// A test's sound, 48 kHz mono, handed over as fast as the loop takes it.
    #[cfg(test)]
    Sound(Vec<f32>),
    /// A test's missing microphone, with the reason the system would give.
    #[cfg(test)]
    Missing(String),
}

/// What a test's recordings hear instead of a microphone (a test build never opens one).
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) enum StandIn {
    /// This sound, 48 kHz mono; once it runs out the recording hears nothing more until stopped (so a
    /// test knows its length to the sample).
    Sound(Vec<f32>),
    /// No microphone, for this reason.
    Missing(String),
}

#[cfg(test)]
thread_local! {
    static STAND_IN: std::cell::RefCell<Option<StandIn>> = const { std::cell::RefCell::new(None) };
}

/// Set what recordings started on this thread hear (None: no microphone).
#[cfg(test)]
pub(crate) fn set_stand_in(s: Option<StandIn>) {
    STAND_IN.with(|c| *c.borrow_mut() = s);
}

/// The recorder's thread: the sound from `source`, cleaned and encoded 20 ms at a time until told
/// to stop, at `max_ms`, or before the file would pass `max_bytes`.
fn record(shared: &Shared, source: Source, bitrate_bps: u32, max_ms: u64, max_bytes: usize) -> Result<Option<Recording>, RecordError> {
    match source {
        Source::Microphone(device) => from_microphone(shared, &device, bitrate_bps, max_ms, max_bytes),
        #[cfg(test)]
        Source::Sound(pcm) => {
            // Four frames a turn, as fast as the loop takes them.
            let mut rest = pcm.into_iter();
            encode_loop(shared, bitrate_bps, max_ms, max_bytes, |out| out.extend(rest.by_ref().take(FRAME * 4)))
        }
        #[cfg(test)]
        Source::Missing(reason) => Err(RecordError::NoMicrophone(reason)),
    }
}

/// Open the microphone the way a call does (`net::voice`), holding the app's audio devices, and run
/// [`encode_loop`] on what it hears, resampled to 48 kHz.
fn from_microphone(shared: &Shared, device: &str, bitrate_bps: u32, max_ms: u64, max_bytes: usize) -> Result<Option<Recording>, RecordError> {
    use cpal::traits::{DeviceTrait, StreamTrait};
    let _devices = voice::try_hold_devices().ok_or(RecordError::InUse)?;
    let no_mic = |e: String| RecordError::NoMicrophone(e);
    let input = voice::find_device(device, true).ok_or_else(|| no_mic("no microphone was found".into()))?;
    let def = input.default_input_config().map_err(|e| no_mic(e.to_string()))?;
    let rate: u32 = def.sample_rate();
    let cfg = def.config();
    let channels = cfg.channels as usize;
    let (tx, mut rx) = rtrb::RingBuffer::<f32>::new(SR as usize);
    let stream = match def.sample_format() {
        cpal::SampleFormat::F32 => voice::build_input::<f32>(&input, &cfg, channels, tx),
        cpal::SampleFormat::I16 => voice::build_input::<i16>(&input, &cfg, channels, tx),
        cpal::SampleFormat::U16 => voice::build_input::<u16>(&input, &cfg, channels, tx),
        other => Err(format!("the microphone's sample format {other:?} is not supported")),
    }
    .map_err(no_mic)?;
    stream.play().map_err(|e| no_mic(e.to_string()))?;
    let mut up = voice::Resampler::new(rate, SR);
    let mut drained: Vec<f32> = Vec::with_capacity(4096);
    let made = encode_loop(shared, bitrate_bps, max_ms, max_bytes, |out| {
        drained.clear();
        while let Ok(s) = rx.pop() {
            drained.push(s);
        }
        if !drained.is_empty() {
            up.process(&drained, out);
        }
    });
    drop(stream);
    made
}

/// The recording itself, whatever the sound's source: `pull` appends what has arrived (48 kHz
/// mono); each whole 20 ms gets the call's own cleaning (the person's filter and gain, without echo
/// cancelling: nothing plays while a message records) and is encoded. Ends when told (FINISH keeps
/// it, DISCARD throws it away), or by itself at `max_ms` or before the file would pass `max_bytes`,
/// checked after every frame so it never runs past either.
fn encode_loop(shared: &Shared, bitrate_bps: u32, max_ms: u64, max_bytes: usize, mut pull: impl FnMut(&mut Vec<f32>)) -> Result<Option<Recording>, RecordError> {
    let mut clean = voice::InputProcessor::new();
    let mut enc = MessageEncoder::new(bitrate_bps, serial_now()).map_err(RecordError::Failed)?;
    let mut buf48: Vec<f32> = Vec::with_capacity(SR as usize);
    let mut frame = [0f32; FRAME];
    // Room left for the last page and the padding frames, so the finished file stays under the cap.
    let margin = 2_048usize;
    let mut full = false;
    loop {
        let stop = shared.stop.load(Ordering::SeqCst);
        let had = buf48.len();
        pull(&mut buf48);
        if buf48.len() > had {
            shared.hearing.store(true, Ordering::Relaxed);
        }
        let (gain, filter) = voice::input_params();
        while buf48.len() >= FRAME && !full {
            frame.copy_from_slice(&buf48[..FRAME]);
            buf48.drain(..FRAME);
            clean.process(&mut frame, gain, filter, None);
            let peak = frame.iter().fold(0f32, |m, s| m.max(s.abs()));
            shared.level.store(peak.min(1.0).to_bits(), Ordering::Relaxed);
            enc.push(&frame).map_err(RecordError::Failed)?;
            full = enc.input_ms() >= max_ms || enc.bytes() + margin >= max_bytes;
        }
        shared.elapsed_ms.store(enc.input_ms(), Ordering::Relaxed);
        if stop == DISCARD {
            return Ok(None);
        }
        if stop == FINISH {
            break;
        }
        if full {
            shared.reached_max.store(true, Ordering::Relaxed);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shared.level.store(0, Ordering::Relaxed);
    enc.finish().map(Some).map_err(RecordError::Failed)
}

#[cfg(test)]
#[path = "voice_note_tests.rs"]
mod tests;
