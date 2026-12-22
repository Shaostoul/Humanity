//! Native voice audio (v0.485). Phase A: real-time mic capture, Opus codec, and
//! speaker playback, proven with a local loopback (you hear yourself, no
//! network). Pure Rust: cpal (WASAPI on Windows) + unsafe-libopus (libopus
//! transpiled to Rust, no C toolchain). Later phases add the WebRTC media
//! transport (str0m), the voice mesh join, and the per-peer controls. This
//! subsystem is separate from crates/humanity-core/src/audio (kira game SFX); WASAPI shared mode
//! mixes the two output streams for us.
#![cfg(feature = "native")]

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use humanity_core::i18n;
// dasp's `Sample` trait (re-exported by cpal) provides the `f32::from_sample(s)`
// / `T::from_sample(f)` convenience conversions; the `FromSample` bound on those
// generic fns is what the method requires. Importing `Sample` brings the method
// into scope so the `Type::method` call path resolves.
use cpal::Sample as _;

/// Opus runs at 48 kHz; a 20 ms mono frame is 960 samples.
pub const SR: u32 = 48_000;
pub const FRAME: usize = 960;
/// The longest Opus packet, 120 ms, in 48 kHz samples per channel: what a voice message's decoder
/// must have room for (RFC 6716 3.2.5).
pub const MESSAGE_PACKET_MAX: usize = 5_760;
const OPUS_APPLICATION_VOIP: i32 = 2048; // OPUS_APPLICATION_VOIP

/// The share of packets the encoder is told to expect lost (call audio rung 2, 2026-12-03). With
/// in-band FEC on, every Opus packet also carries a smaller copy of the frame BEFORE it, so a
/// listener who loses one packet rebuilds it from the next. libopus only spends bits on that copy
/// when this figure says loss is likely, and it sizes the copy by it. 10 % because: at 0 no copy
/// is sent at all; at a few percent libopus keeps the copy coarse or leaves it out; 10 % is a home
/// Wi-Fi or mobile link on a bad minute, which is exactly the call this repair is for; and well
/// above it the copy takes so many bits from the main voice that every call sounds worse to
/// protect the few bad ones. It is fixed for now: following the loss the other side actually
/// reports (RTCP) is a later rung's job.
pub const EXPECTED_LOSS_PERCENT: i32 = 10;

// ---- Safe Opus wrappers (the only unsafe in the voice path) ----

/// A mono 48 kHz Opus encoder. One instance per sender; not shared across
/// threads without moving ownership.
pub struct Encoder {
    st: *mut unsafe_libopus::OpusEncoder,
}
// The encoder state is a self-contained heap allocation owned solely by this
// struct; moving it between threads is sound (libopus has no thread-locals).
unsafe impl Send for Encoder {}
impl Encoder {
    pub fn new() -> Result<Self, String> {
        let mut err = 0i32;
        let st = unsafe { unsafe_libopus::opus_encoder_create(SR as i32, 1, OPUS_APPLICATION_VOIP, &mut err) };
        if err != 0 || st.is_null() {
            return Err(format!("opus_encoder_create failed (err {err})"));
        }
        let enc = Self { st };
        // Loss repair (rung 2): in-band FEC and the expected loss. DTX stays off (a later rung).
        let fec = unsafe { unsafe_libopus::opus_encoder_ctl!(enc.st, unsafe_libopus::OPUS_SET_INBAND_FEC_REQUEST, 1) };
        let loss = unsafe {
            unsafe_libopus::opus_encoder_ctl!(enc.st, unsafe_libopus::OPUS_SET_PACKET_LOSS_PERC_REQUEST, EXPECTED_LOSS_PERCENT)
        };
        if fec != 0 || loss != 0 {
            return Err(format!("opus encoder refused loss repair (FEC {fec}, loss {loss})"));
        }
        Ok(enc)
    }
    /// A mono encoder for voice messages (2026-12-08, net::voice_note): `bitrate_bps` (a level from
    /// data/chat/voice_messages.json), tuned for speech, and none of the call's loss repair, since a
    /// message travels as a whole file and loses nothing on the way. Also gives the encoder's
    /// look-ahead in 48 kHz samples, which the file records as its pre-skip (RFC 7845 4.2).
    pub fn for_messages(bitrate_bps: i32) -> Result<(Self, u16), String> {
        let mut err = 0i32;
        let st = unsafe { unsafe_libopus::opus_encoder_create(SR as i32, 1, OPUS_APPLICATION_VOIP, &mut err) };
        if err != 0 || st.is_null() {
            return Err(format!("opus_encoder_create failed (err {err})"));
        }
        let enc = Self { st };
        let rate = unsafe { unsafe_libopus::opus_encoder_ctl!(enc.st, unsafe_libopus::OPUS_SET_BITRATE_REQUEST, bitrate_bps) };
        let signal = unsafe {
            unsafe_libopus::opus_encoder_ctl!(enc.st, unsafe_libopus::OPUS_SET_SIGNAL_REQUEST, unsafe_libopus::OPUS_SIGNAL_VOICE)
        };
        let mut lookahead = 0i32;
        let got = unsafe { unsafe_libopus::opus_encoder_ctl!(enc.st, unsafe_libopus::OPUS_GET_LOOKAHEAD_REQUEST, &mut lookahead) };
        if rate != 0 || signal != 0 || got != 0 {
            return Err(format!("opus encoder refused the voice-message settings (bitrate {rate}, signal {signal}, look-ahead {got})"));
        }
        let lookahead = u16::try_from(lookahead).map_err(|_| format!("opus gave a look-ahead of {lookahead}"))?;
        Ok((enc, lookahead))
    }
    /// Encode exactly one 960-sample mono frame into `out`; returns the byte len.
    pub fn encode(&mut self, pcm: &[i16], out: &mut [u8]) -> Option<usize> {
        if pcm.len() < FRAME {
            return None;
        }
        let n = unsafe {
            unsafe_libopus::opus_encode(self.st, pcm.as_ptr(), FRAME as i32, out.as_mut_ptr(), out.len() as i32)
        };
        if n < 0 { None } else { Some(n as usize) }
    }
}
impl Drop for Encoder {
    fn drop(&mut self) {
        unsafe { unsafe_libopus::opus_encoder_destroy(self.st) };
    }
}

/// A mono 48 kHz Opus decoder. One instance per remote sender.
pub struct Decoder {
    st: *mut unsafe_libopus::OpusDecoder,
    /// 1, or 2 for a stereo voice message (a browser may record two channels).
    channels: usize,
}
unsafe impl Send for Decoder {}
impl Decoder {
    pub fn new() -> Result<Self, String> {
        Self::with_channels(1)
    }
    /// A 48 kHz decoder for `channels` (1 or 2) channels: a voice message's file says which.
    pub fn with_channels(channels: u8) -> Result<Self, String> {
        if !(1..=2).contains(&channels) {
            return Err(format!("{channels} channels: a decoder here takes one or two"));
        }
        let mut err = 0i32;
        let st = unsafe { unsafe_libopus::opus_decoder_create(SR as i32, channels as i32, &mut err) };
        if err != 0 || st.is_null() {
            return Err(format!("opus_decoder_create failed (err {err})"));
        }
        Ok(Self { st, channels: channels as usize })
    }
    /// Decode one voice-message packet of any length up to 120 ms (a browser's recorder may use
    /// longer frames than the call's 20 ms) into `out`, interleaved when stereo. `out` must hold
    /// `MESSAGE_PACKET_MAX` samples per channel. Returns the samples per channel.
    pub fn decode_message(&mut self, data: &[u8], out: &mut [i16]) -> Option<usize> {
        if data.is_empty() || out.len() < MESSAGE_PACKET_MAX * self.channels {
            return None;
        }
        let frame = (out.len() / self.channels) as i32;
        let n = unsafe { unsafe_libopus::opus_decode(self.st, data.as_ptr(), data.len() as i32, out.as_mut_ptr(), frame, 0) };
        if n < 0 { None } else { Some(n as usize) }
    }
    /// Decode one Opus packet into up to `FRAME` mono samples; returns count.
    pub fn decode(&mut self, data: &[u8], out: &mut [i16]) -> Option<usize> {
        self.run(data, out, false)
    }
    /// Rebuild the frame BEFORE `next_packet` from the smaller copy of it that packet carries
    /// (Opus in-band FEC), for when that earlier packet never arrived. Call it first, then
    /// [`Decoder::decode`] on the same packet. When the packet carries no copy, libopus conceals
    /// instead, so one 20 ms frame comes out either way.
    pub fn decode_fec(&mut self, next_packet: &[u8], out: &mut [i16]) -> Option<usize> {
        self.run(next_packet, out, true)
    }
    /// Packet-loss concealment: one 20 ms frame that carries on from the sound so far (and fades
    /// when called many times in a row), for a frame nothing can rebuild.
    pub fn conceal(&mut self, out: &mut [i16]) -> Option<usize> {
        self.run(&[], out, false)
    }
    /// `opus_decode`: no data means "this frame was lost"; `fec` asks for the copy of the previous
    /// frame instead of the packet's own. For both, libopus wants the frame size to be exactly the
    /// missing time, which is our 960 samples.
    fn run(&mut self, data: &[u8], out: &mut [i16], fec: bool) -> Option<usize> {
        if out.len() < FRAME {
            return None;
        }
        let (ptr, len) = if data.is_empty() { (std::ptr::null(), 0) } else { (data.as_ptr(), data.len() as i32) };
        let n = unsafe {
            unsafe_libopus::opus_decode(self.st, ptr, len, out.as_mut_ptr(), FRAME as i32, fec as i32)
        };
        if n < 0 { None } else { Some(n as usize) }
    }
}
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { unsafe_libopus::opus_decoder_destroy(self.st) };
    }
}

// ---- Loss repair (call audio rung 2, 2026-12-03) ----

/// The most 20 ms frames in a row that are made up for one hole (about 100 ms). Opus concealment
/// repeats and fades the last sound; past this it is a drone or nothing, so a longer hole stays
/// silent and the decoder starts clean on the next packet.
pub(crate) const MAX_CONCEAL_FRAMES: u16 = 5;
/// How far behind the expected sequence number a packet may be and still be "late" (one second).
/// Further behind than that, it is a new stream from the same person (they left and came back,
/// and sequence numbers start anywhere), not an old packet.
const LATE_WINDOW: i16 = 50;

/// What one peer's receiver did about loss, counted for the session's line in the log.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RepairCounts {
    /// Frames rebuilt from the next packet's FEC copy.
    pub rebuilt: u32,
    /// Frames made up by concealment (a hole of several packets, or nothing arriving in time).
    pub concealed: u32,
    /// Packets dropped because they came late or twice: their time had already been played.
    pub late: u32,
    /// Holes too long to patch, and streams that started over.
    pub restarts: u32,
}

/// One remote person's voice: their Opus decoder and where their packet numbering stands, so a
/// lost packet becomes a short patch instead of a hole. Packets are RTP: each carries a 16-bit
/// sequence number that goes up by one per packet and wraps from 65535 to 0, and a 32-bit media
/// time. All arithmetic on them is wrapping. (Rung 3's adaptive buffer takes these calls over.)
pub(crate) struct PeerReceiver {
    dec: Decoder,
    /// The sequence number the next packet should carry; None before the first packet.
    next_seq: Option<u16>,
    /// The RTP media time of the newest packet played.
    last_time: u32,
    /// Frames concealed because nothing arrived in time, since the last packet that did. They
    /// filled time already, so a hole found afterwards is filled that much less.
    starved: u16,
    pcm: [i16; FRAME],
    pub(crate) counts: RepairCounts,
}
impl PeerReceiver {
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self { dec: Decoder::new()?, next_seq: None, last_time: 0, starved: 0, pcm: [0; FRAME], counts: RepairCounts::default() })
    }

    /// One packet arrived: append what should be heard to `out`. In order: just its frame. After
    /// a hole: the missing frames first (the last of them rebuilt from this packet's FEC copy, any
    /// before it concealed), then its frame. Late or twice: nothing.
    pub(crate) fn packet(&mut self, seq: u16, rtp_time: u32, opus: &[u8], out: &mut VecDeque<f32>) {
        if let Some(next) = self.next_seq {
            // How many packets ahead of the expected one this is. The wrapping subtraction read as
            // signed makes 65535 -> 0 a step of one, and anything "behind" negative.
            let ahead = seq.wrapping_sub(next) as i16;
            if ahead < 0 {
                let newer_time = (rtp_time.wrapping_sub(self.last_time) as i32) > 0;
                if ahead > -LATE_WINDOW && !newer_time {
                    // Already played (or patched): playing it now would repeat or reorder sound.
                    self.counts.late += 1;
                    return;
                }
                self.restart();
            } else if ahead as u16 > MAX_CONCEAL_FRAMES {
                self.restart();
            } else if ahead > 0 {
                let fill = (ahead as u16).saturating_sub(self.starved);
                for i in 0..fill {
                    let last = i + 1 == fill;
                    let n = if last { self.dec.decode_fec(opus, &mut self.pcm) } else { self.dec.conceal(&mut self.pcm) };
                    if let Some(n) = n {
                        if last { self.counts.rebuilt += 1 } else { self.counts.concealed += 1 }
                        out.extend(self.pcm[..n].iter().map(|&s| s as f32 / 32768.0));
                    }
                }
            }
        }
        if let Some(n) = self.dec.decode(opus, &mut self.pcm) {
            out.extend(self.pcm[..n].iter().map(|&s| s as f32 / 32768.0));
        }
        self.next_seq = Some(seq.wrapping_add(1));
        self.last_time = rtp_time;
        self.starved = 0;
    }

    /// The speaker is about to run out and this person's next packet has not come: append one
    /// concealed frame, so a late packet costs a soft patch instead of a hole and a restart. At
    /// most [`MAX_CONCEAL_FRAMES`] between two real packets (which is also what ends it when they
    /// simply stopped talking). Returns whether a frame was added.
    pub(crate) fn starve(&mut self, out: &mut VecDeque<f32>) -> bool {
        if self.next_seq.is_none() || self.starved >= MAX_CONCEAL_FRAMES {
            return false;
        }
        self.starved += 1;
        match self.dec.conceal(&mut self.pcm) {
            Some(n) => {
                self.counts.concealed += 1;
                out.extend(self.pcm[..n].iter().map(|&s| s as f32 / 32768.0));
                true
            }
            None => false,
        }
    }

    /// A hole too long to patch, or the stream started over: nothing is made up, and the decoder
    /// forgets the old sound so the next packet does not start from a stale state.
    fn restart(&mut self) {
        self.counts.restarts += 1;
        self.starved = 0;
        if let Ok(d) = Decoder::new() {
            self.dec = d;
        }
    }
}

// ---- Phase A: local mic loopback (toggle: runs until stopped) ----

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

// The two modes the Settings page offers and config.json stores (they were `config`'s until the
// crate split's rung 0; the code that runs them is here).
/// How the microphone signal is cleaned up before it is encoded + transmitted
/// (v0.488; the no-AI default and the AI label 2026-12-02, call audio rung 1). The chain is always:
/// echo cancelling (its own setting), then this filter, then the person's gain, then the
/// transmit-mode gate, then Opus. "Off" sends the raw mic; the others remove progressively more
/// non-speech noise (rumble, hiss, fans, keyboard clicks, coughs).
///
/// **Exactly one choice is AI** (`Rnnoise`, a neural network whose weights are compiled in, kept
/// as a stated exception to "no model ships inside the app": operator, 2026-12-02). Everything else,
/// the default included, is classical signal processing. [`VoiceFilterMode::uses_ai`] is what the
/// Settings page's "No AI" / "AI" words follow.
///
/// The names are what config.json stores. `NoiseSuppression` used to mean RNNoise; since 2026-12-02
/// it is the WebRTC suppressor and RNNoise has its own name, changed outright (no migration: a
/// config that says `NoiseSuppression` now gets the no-AI default, which is the point).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceFilterMode {
    /// No processing: the raw mic goes straight to Opus. No AI.
    Off,
    /// Always-safe light clean-up: an ~85 Hz high-pass (kills rumble / desk
    /// thumps / AC hum fundamentals) plus a gentle noise gate. Very low CPU,
    /// never distorts speech. No AI. The default on Android, where the phone has
    /// already suppressed noise (the VOICE_COMMUNICATION preset) and a second
    /// suppressor in a row thins the voice.
    Light,
    /// WebRTC noise suppression (sonora): a Wiener filter with a voice-activity estimate, plus
    /// WebRTC's high-pass. Removes steady noise (fans, hum, hiss) while you speak. No AI. The
    /// default on the desktop.
    NoiseSuppression,
    /// RNNoise (nnnoiseless), a recurrent neural network: also removes keyboard clicks and coughs.
    /// **AI**, built in, never the default.
    Rnnoise,
}
impl Default for VoiceFilterMode {
    fn default() -> Self {
        if cfg!(target_os = "android") {
            VoiceFilterMode::Light
        } else {
            VoiceFilterMode::NoiseSuppression
        }
    }
}
impl VoiceFilterMode {
    pub const ALL: [VoiceFilterMode; 4] = [
        VoiceFilterMode::Off,
        VoiceFilterMode::Light,
        VoiceFilterMode::NoiseSuppression,
        VoiceFilterMode::Rnnoise,
    ];
    /// Does this choice run a neural network? Only RNNoise does.
    pub fn uses_ai(self) -> bool {
        matches!(self, VoiceFilterMode::Rnnoise)
    }
    /// The words on the choice's button (a key in data/i18n/en.json); they say "No AI" or "AI".
    pub fn label_key(self) -> &'static str {
        match self {
            VoiceFilterMode::Off => "settings.voice_filter.off",
            VoiceFilterMode::Light => "settings.voice_filter.light",
            VoiceFilterMode::NoiseSuppression => "settings.voice_filter.standard",
            VoiceFilterMode::Rnnoise => "settings.voice_filter.rnnoise",
        }
    }
    /// The plain-language hint for the choice (a key in data/i18n/en.json).
    pub fn hint_key(self) -> &'static str {
        match self {
            VoiceFilterMode::Off => "settings.voice_filter.off_hint",
            VoiceFilterMode::Light => "settings.voice_filter.light_hint",
            VoiceFilterMode::NoiseSuppression => "settings.voice_filter.standard_hint",
            VoiceFilterMode::Rnnoise => "settings.voice_filter.rnnoise_hint",
        }
    }
}

/// Can our own echo canceller run on this platform? Not on Android: the phone already cancels echo
/// (the VOICE_COMMUNICATION preset in vendor/ndk, v0.1586.0), and two cancellers in a row fight.
pub const OWN_ECHO_CANCELLER: bool = !cfg!(target_os = "android");

/// When the microphone is actually transmitted (v0.488). The filter runs first;
/// this decides whether the cleaned audio is sent at all this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VoiceTransmitMode {
    /// Always transmit (classic open mic).
    OpenMic,
    /// Transmit only while the push-to-talk key is held. The default (operator
    /// choice, v0.490), with CapsLock as the default push key.
    #[default]
    PushToTalk,
    /// Transmit only when your voice rises above the activation threshold.
    VoiceActivated,
    /// Transmit always, EXCEPT while the push-to-mute key is held.
    PushToMute,
}
impl VoiceTransmitMode {
    pub const ALL: [VoiceTransmitMode; 4] = [
        VoiceTransmitMode::OpenMic,
        VoiceTransmitMode::PushToTalk,
        VoiceTransmitMode::VoiceActivated,
        VoiceTransmitMode::PushToMute,
    ];
    /// The words on the choice's button in Settings > Calls (a key in data/i18n/en.json).
    pub fn label_key(self) -> &'static str {
        match self {
            VoiceTransmitMode::OpenMic => "settings.audio.transmit_open_mic",
            VoiceTransmitMode::PushToTalk => "settings.audio.transmit_push_to_talk",
            VoiceTransmitMode::VoiceActivated => "settings.audio.transmit_voice_activated",
            VoiceTransmitMode::PushToMute => "settings.audio.transmit_push_to_mute",
        }
    }
    /// The plain-language hint for the choice, also the line under the row for the chosen one (a
    /// key in data/i18n/en.json).
    pub fn hint_key(self) -> &'static str {
        match self {
            VoiceTransmitMode::OpenMic => "settings.audio.transmit_open_mic_hint",
            VoiceTransmitMode::PushToTalk => "settings.audio.transmit_push_to_talk_hint",
            VoiceTransmitMode::VoiceActivated => "settings.audio.transmit_voice_activated_hint",
            VoiceTransmitMode::PushToMute => "settings.audio.transmit_push_to_mute_hint",
        }
    }
    /// True if this mode needs the push key bound (PTT / push-to-mute).
    pub fn uses_key(self) -> bool {
        matches!(self, VoiceTransmitMode::PushToTalk | VoiceTransmitMode::PushToMute)
    }
}

/// True while the mic loopback test is running. The worker thread loops on this.
static MIC_RUNNING: AtomicBool = AtomicBool::new(false);
/// Most recent mic input peak (0.0 to 1.0) as f32 bits, for the level meter.
static MIC_PEAK_BITS: AtomicU32 = AtomicU32::new(0);
/// A human status line shown under the test button.
static MIC_STATUS: Mutex<String> = Mutex::new(String::new());

// ── Live input params (v0.488) ──────────────────────────────────────────
// The UI thread (lib.rs) writes these every frame so the running worker picks
// up gain / filter / transmit-mode / threshold / push-key changes WITHOUT
// restarting the audio streams. The worker reads them per 20 ms frame.
static VOICE_GAIN_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0_f32
// 0=Off 1=Light 2=NoiseSuppression (WebRTC, the desktop's default) 3=Rnnoise (AI)
static VOICE_FILTER_MODE: AtomicU8 = AtomicU8::new(if cfg!(target_os = "android") { FILTER_LIGHT } else { FILTER_STANDARD });
const FILTER_OFF: u8 = 0;
const FILTER_LIGHT: u8 = 1;
const FILTER_STANDARD: u8 = 2;
const FILTER_RNNOISE: u8 = 3;
/// The person's echo-cancelling setting (on unless they turn it off). Only read where
/// OWN_ECHO_CANCELLER is true.
static VOICE_ECHO_CANCEL: AtomicBool = AtomicBool::new(true);
/// How old the microphone's samples are when cpal hands them over, and how long until samples
/// handed to the speaker are heard, in microseconds, from cpal's stream timestamps (0 until a
/// callback has run, and on a host that reports none). Two of the terms in the echo canceller's
/// delay (`InputProcessor::process`).
static MIC_LATENCY_US: AtomicU32 = AtomicU32::new(0);
static SPEAKER_LATENCY_US: AtomicU32 = AtomicU32::new(0);
static VOICE_TRANSMIT_MODE: AtomicU8 = AtomicU8::new(1); // 0=OpenMic 1=PTT(default) 2=VAD 3=PushToMute
static VOICE_VAD_THRESH_BITS: AtomicU32 = AtomicU32::new(0x3d4c_cccd); // 0.05_f32
static VOICE_PTT_HELD: AtomicBool = AtomicBool::new(false);
/// Worker -> UI: is cleaned audio actually being transmitted right now (i.e. the
/// transmit gate is open)? Lets the UI show a live "transmitting" indicator.
static VOICE_TRANSMITTING: AtomicBool = AtomicBool::new(false);

fn filter_to_u8(m: VoiceFilterMode) -> u8 {
    match m {
        VoiceFilterMode::Off => FILTER_OFF,
        VoiceFilterMode::Light => FILTER_LIGHT,
        VoiceFilterMode::NoiseSuppression => FILTER_STANDARD,
        VoiceFilterMode::Rnnoise => FILTER_RNNOISE,
    }
}
fn transmit_to_u8(m: VoiceTransmitMode) -> u8 {
    match m {
        VoiceTransmitMode::OpenMic => 0,
        VoiceTransmitMode::PushToTalk => 1,
        VoiceTransmitMode::VoiceActivated => 2,
        VoiceTransmitMode::PushToMute => 3,
    }
}

/// Push the current input params to the worker. Called every frame from lib.rs.
pub fn set_input_params(
    gain: f32,
    filter: VoiceFilterMode,
    transmit: VoiceTransmitMode,
    vad_threshold: f32,
    ptt_held: bool,
    echo_cancel: bool,
) {
    VOICE_ECHO_CANCEL.store(echo_cancel, Ordering::Relaxed);
    VOICE_GAIN_BITS.store(gain.to_bits(), Ordering::Relaxed);
    VOICE_FILTER_MODE.store(filter_to_u8(filter), Ordering::Relaxed);
    VOICE_TRANSMIT_MODE.store(transmit_to_u8(transmit), Ordering::Relaxed);
    VOICE_VAD_THRESH_BITS.store(vad_threshold.to_bits(), Ordering::Relaxed);
    VOICE_PTT_HELD.store(ptt_held, Ordering::Relaxed);
}
/// The person's microphone gain and filter as the UI last pushed them (`set_input_params`), for a
/// voice message's recorder, which cleans the microphone the way calls do.
pub(crate) fn input_params() -> (f32, u8) {
    (f32::from_bits(VOICE_GAIN_BITS.load(Ordering::Relaxed)), VOICE_FILTER_MODE.load(Ordering::Relaxed))
}

/// Is the transmit gate currently open (audio passing)? For a UI indicator.
pub fn is_transmitting() -> bool {
    VOICE_TRANSMITTING.load(Ordering::Relaxed)
}

fn set_status(s: &str) {
    if let Ok(mut g) = MIC_STATUS.lock() {
        *g = s.to_string();
    }
}

/// Is the mic loopback test currently running?
pub fn mic_test_running() -> bool {
    MIC_RUNNING.load(Ordering::Relaxed)
}
/// The most recent mic input level (0.0 to 1.0), for a meter. Decays to 0 when stopped.
pub fn mic_level() -> f32 {
    f32::from_bits(MIC_PEAK_BITS.load(Ordering::Relaxed))
}
/// Whether the last mic test could not run (its status line then says why). Said by a flag and not
/// read from the line, which is in the person's own language.
pub fn mic_test_failed() -> bool {
    MIC_FAILED.load(Ordering::Relaxed)
}
static MIC_FAILED: AtomicBool = AtomicBool::new(false);
/// The current status line ("Listening...", "Failed: ...", etc.).
pub fn mic_status() -> String {
    MIC_STATUS.lock().map(|s| s.clone()).unwrap_or_default()
}

/// Names of the available input (mic) devices.
pub fn list_input_devices() -> Vec<String> {
    device_names(true)
}
/// Names of the available output (speaker) devices.
pub fn list_output_devices() -> Vec<String> {
    device_names(false)
}
fn device_names(input: bool) -> Vec<String> {
    let host = cpal::default_host();
    let iter = if input { host.input_devices() } else { host.output_devices() };
    iter.map(|ds| ds.filter_map(|d| d.description().ok().map(|desc| desc.name().to_string())).collect())
        .unwrap_or_default()
}

/// Find a device by name; empty name or no match falls back to the system default.
pub(crate) fn find_device(name: &str, input: bool) -> Option<cpal::Device> {
    let host = cpal::default_host();
    if !name.is_empty() {
        let iter = if input { host.input_devices() } else { host.output_devices() };
        if let Ok(devs) = iter {
            for d in devs {
                if d.description().map(|desc| desc.name() == name).unwrap_or(false) {
                    return Some(d);
                }
            }
        }
    }
    if input { host.default_input_device() } else { host.default_output_device() }
}

/// Start the mic -> Opus -> speaker loopback on the chosen devices. Runs until
/// stop_mic_test(). Use headphones to avoid feedback. Best-effort: sets a Failed
/// status if a device or the 48 kHz format is unavailable.
pub fn start_mic_test(input_name: String, output_name: String) {
    if MIC_RUNNING.swap(true, Ordering::SeqCst) {
        return; // already running
    }
    MIC_FAILED.store(false, Ordering::Relaxed);
    set_status(i18n::t("settings.audio.mic_starting"));
    std::thread::spawn(move || {
        if let Err(e) = run_loopback(&input_name, &output_name) {
            log::warn!("Mic test failed: {e}");
            set_status(&i18n::tf("settings.audio.mic_failed", &[("why", &e)]));
            MIC_FAILED.store(true, Ordering::Relaxed);
            humanity_core::debug::push_debug(format!("Mic test failed: {e}"));
        }
        MIC_RUNNING.store(false, Ordering::SeqCst);
        MIC_PEAK_BITS.store(0, Ordering::Relaxed);
    });
}

/// Stop the running mic loopback (the worker exits and drops its streams).
pub fn stop_mic_test() {
    if MIC_RUNNING.load(Ordering::Relaxed) {
        set_status(i18n::t("settings.audio.mic_stopped"));
    }
    MIC_RUNNING.store(false, Ordering::SeqCst);
}

/// Minimal streaming linear resampler (mono f32). Opus needs exactly 48 kHz, but
/// a mic/speaker in WASAPI shared mode is whatever the user picked in Windows
/// Sound settings (commonly 44.1 or 48 kHz, i16 or f32). This converts the device
/// rate to/from 48 kHz so any device works. Linear interpolation is plenty for
/// speech; a higher-quality (sinc) resampler can drop in later without changing
/// callers. When in_rate == out_rate it is an exact passthrough.
pub(crate) struct Resampler {
    /// Input samples consumed per output sample (in_rate / out_rate).
    step: f64,
    /// Fractional read position into `pending`.
    pos: f64,
    /// Unconsumed input, with one sample of lookahead kept for interpolation.
    pending: Vec<f32>,
}
impl Resampler {
    pub(crate) fn new(in_rate: u32, out_rate: u32) -> Self {
        Self {
            step: in_rate as f64 / out_rate.max(1) as f64,
            pos: 0.0,
            pending: Vec::new(),
        }
    }
    /// Feed input samples; append the resampled result to `out`.
    pub(crate) fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.pending.extend_from_slice(input);
        // Need x[i] and x[i+1] to interpolate, so stop one short of the end.
        while (self.pos as usize) + 1 < self.pending.len() {
            let i = self.pos as usize;
            let f = (self.pos - i as f64) as f32;
            out.push(self.pending[i] * (1.0 - f) + self.pending[i + 1] * f);
            self.pos += self.step;
        }
        // Drop fully-consumed input; keep the fractional remainder + lookahead.
        let drop = self.pos as usize;
        if drop > 0 {
            self.pending.drain(0..drop);
            self.pos -= drop as f64;
        }
    }
}

/// Build a mic input stream for sample type `T`, downmixing to mono f32, pushing
/// to `mic_tx`, and publishing this buffer's peak to the level meter. Works for
/// i16 / u16 / f32 mics (cpal converts each sample via `f32::from_sample`).
pub(crate) fn build_input<T>(
    device: &cpal::Device,
    cfg: &cpal::StreamConfig,
    in_ch: usize,
    mut mic_tx: rtrb::Producer<f32>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + Send + 'static,
    f32: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            cfg.clone(), // cpal 0.18 takes the config by value
            move |data: &[T], info: &cpal::InputCallbackInfo| {
                // How long ago this buffer's first sample was captured (for the echo delay).
                let ts = info.timestamp();
                let age = ts.callback.duration_since(ts.capture);
                MIC_LATENCY_US.store(age.as_micros().min(500_000) as u32, Ordering::Relaxed);
                let mut peak = 0.0f32;
                let mut i = 0;
                while i + in_ch <= data.len() {
                    let mut s = 0.0f32;
                    for c in 0..in_ch {
                        s += f32::from_sample(data[i + c]);
                    }
                    let mono = s / in_ch as f32;
                    peak = peak.max(mono.abs());
                    let _ = mic_tx.push(mono);
                    i += in_ch;
                }
                MIC_PEAK_BITS.store(peak.min(1.0).to_bits(), Ordering::Relaxed);
            },
            |e| log::warn!("mic stream error: {e}"),
            None,
        )
        .map_err(|e| i18n::tf("calls.why.open_mic", &[("error", &e)]))
}

/// Build a speaker output stream for sample type `T`, popping mono f32 from
/// `spk_rx` and duplicating it across channels. Silence on underrun.
fn build_output<T>(
    device: &cpal::Device,
    cfg: &cpal::StreamConfig,
    out_ch: usize,
    mut spk_rx: rtrb::Consumer<f32>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + Send + 'static + cpal::FromSample<f32>,
{
    device
        .build_output_stream(
            cfg.clone(), // cpal 0.18 takes the config by value
            move |out: &mut [T], info: &cpal::OutputCallbackInfo| {
                // How long until this buffer's first sample is heard (for the echo delay).
                let ts = info.timestamp();
                let ahead = ts.playback.duration_since(ts.callback);
                SPEAKER_LATENCY_US.store(ahead.as_micros().min(500_000) as u32, Ordering::Relaxed);
                let mut i = 0;
                while i + out_ch <= out.len() {
                    let v = T::from_sample(spk_rx.pop().unwrap_or(0.0));
                    for c in 0..out_ch {
                        out[i + c] = v;
                    }
                    i += out_ch;
                }
            },
            |e| log::warn!("speaker stream error: {e}"),
            None,
        )
        .map_err(|e| i18n::tf("calls.why.open_speaker", &[("error", &e)]))
}

// ── DSP: the mic input chain (v0.488) ───────────────────────────────────
// Order: echo cancelling -> noise filter -> user gain -> (transmit gate) -> Opus.
// All mono f32 at 48 kHz, pure Rust. Echo cancelling and the default noise filter are sonora's
// (WebRTC's audio processing, no AI); Light is our own high-pass and gate; RNNoise is the one AI
// choice. The gain comes LAST since 2026-12-02: an echo canceller models the path from speaker to
// microphone as a linear filter, and a gain that clips before it breaks that model.

/// A Direct-Form-I biquad. We use it as a high-pass to remove DC offset, desk
/// rumble, and AC-hum fundamentals below speech (RBJ cookbook coefficients).
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}
impl Biquad {
    fn highpass(sr: f32, fc: f32, q: f32) -> Self {
        let w0 = 2.0 * std::f32::consts::PI * fc / sr;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos) / 2.0) / a0,
            b1: (-(1.0 + cos)) / a0,
            b2: ((1.0 + cos) / 2.0) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// A simple envelope-following noise gate: when the frame energy sits below the
/// threshold the gain ramps smoothly to zero (killing between-word hiss + faint
/// background), and ramps back up fast when you speak. Attack is fast so word
/// onsets are not chopped; release is slow so tails decay naturally.
struct NoiseGate {
    thresh: f32,
    gain: f32,
    attack: f32,
    release: f32,
}
impl NoiseGate {
    fn new(thresh: f32) -> Self {
        Self { thresh, gain: 0.0, attack: 0.02, release: 0.0008 }
    }
    fn process(&mut self, frame: &mut [f32], rms: f32) {
        let target = if rms > self.thresh { 1.0 } else { 0.0 };
        for s in frame.iter_mut() {
            let coeff = if target > self.gain { self.attack } else { self.release };
            self.gain += (target - self.gain) * coeff;
            *s *= self.gain;
        }
    }
}

fn frame_rms(frame: &[f32]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    let sum: f32 = frame.iter().map(|s| s * s).sum();
    (sum / frame.len() as f32).sqrt()
}

/// RNNoise (nnnoiseless) wrapper for the NoiseSuppression mode. RNNoise is
/// hard-wired to 48 kHz and processes exactly 480-sample (10 ms) frames, and it
/// expects samples in i16 amplitude range (~[-32768, 32767]) NOT [-1, 1] — so we
/// scale up going in and back down coming out. Stateful (holds the recurrent +
/// overlap-add memory), so one instance per stream, reused across frames.
struct Denoiser {
    st: Box<nnnoiseless::DenoiseState<'static>>,
    sin: [f32; 480],
    sout: [f32; 480],
}
impl Denoiser {
    fn new() -> Self {
        Self { st: nnnoiseless::DenoiseState::new(), sin: [0.0; 480], sout: [0.0; 480] }
    }
    /// Denoise a buffer whose length is a multiple of 480, in place. Our caller
    /// passes exactly FRAME (960 = 2 RNNoise frames), so there is no remainder.
    fn process(&mut self, buf: &mut [f32]) {
        let mut off = 0;
        while off + 480 <= buf.len() {
            for i in 0..480 {
                self.sin[i] = buf[off + i] * 32768.0;
            }
            let _vad = self.st.process_frame(&mut self.sout, &self.sin);
            for i in 0..480 {
                buf[off + i] = (self.sout[i] / 32768.0).clamp(-1.0, 1.0);
            }
            off += 480;
        }
    }
}

/// WebRTC's audio processing works on 10 ms of sound at a time: 480 samples at 48 kHz, so our
/// 20 ms FRAME is two of them.
const CHUNK: usize = 480;
/// The far-end reference never holds more than this (one second): a stalled microphone cannot
/// grow it without bound.
const FAR_END_MAX: usize = SR as usize;

/// sonora's configuration for what is switched on. The echo canceller is AEC3; the noise
/// suppressor is WebRTC's Wiener filter at the level Chromium uses for calls (High, about 18 dB),
/// with WebRTC's high-pass beside it; nothing here is a neural network, and the gain controller
/// (the one part of sonora with a neural voice detector) is never constructed. Processing runs
/// full-band (48 kHz) so the voice keeps its top octave.
fn cleaner_config(echo: bool, suppress: bool) -> sonora::Config {
    use sonora::config::{
        EchoCanceller, HighPassFilter, MaxProcessingRate, NoiseSuppression, NoiseSuppressionLevel, Pipeline,
    };
    sonora::Config {
        pipeline: Pipeline { maximum_internal_processing_rate: MaxProcessingRate::Rate48kHz, ..Default::default() },
        high_pass_filter: suppress.then(HighPassFilter::default),
        echo_canceller: echo.then(EchoCanceller::default),
        noise_suppression: suppress
            .then(|| NoiseSuppression { level: NoiseSuppressionLevel::High, ..Default::default() }),
        ..Default::default()
    }
}

/// sonora (WebRTC's audio processing in Rust) for one microphone: the echo canceller and the
/// default noise filter, each on or off, and the far-end reference the canceller needs.
///
/// **The far-end reference** is a copy of every sample we hand the speaker, at 48 kHz, queued here
/// and fed to the canceller ONE 10 ms CHUNK PER MICROPHONE CHUNK (silence when the queue is empty).
/// WebRTC's canceller expects exactly that pairing, the two streams advancing together; handing it
/// the playback in the bursts the network delivers (60 ms at once, then nothing) makes it lose its
/// alignment at every burst. The queue mirrors the speaker's own ring: both get the same samples at
/// the same moment and both drain at one second per second, so the distance between "fed to the
/// canceller" and "heard" stays steady, and `run` measures it for every chunk.
struct Cleaner {
    apm: sonora::AudioProcessing,
    echo: bool,
    suppress: bool,
    far: VecDeque<f32>,
    /// The delay last told to the canceller, in ms (for the once-a-session log line).
    delay_ms: i32,
    /// Microphone chunks processed while the far end was audible (how long the canceller has had
    /// something to learn from).
    far_chunks: u32,
    /// Chunks in a row whose measured delay was below zero (the drift guard in `run`).
    behind: u32,
    render: [f32; CHUNK],
    scratch: [f32; CHUNK],
}
impl Cleaner {
    fn new() -> Self {
        let stream = sonora::StreamConfig::new(SR, 1);
        Self {
            apm: sonora::AudioProcessing::builder()
                .config(cleaner_config(false, false))
                .capture_config(stream)
                .render_config(stream)
                .build(),
            echo: false,
            suppress: false,
            far: VecDeque::with_capacity(FAR_END_MAX),
            delay_ms: 0,
            far_chunks: 0,
            behind: 0,
            render: [0.0; CHUNK],
            scratch: [0.0; CHUNK],
        }
    }
    /// Switch the parts on or off (a no-op when nothing changed; a change re-initialises sonora's
    /// parts, so it is only done when the person changes a setting).
    fn configure(&mut self, echo: bool, suppress: bool) {
        if echo == self.echo && suppress == self.suppress {
            return;
        }
        self.echo = echo;
        self.suppress = suppress;
        if !echo {
            self.far.clear();
            self.far_chunks = 0;
        }
        self.apm.apply_config(cleaner_config(echo, suppress));
    }
    /// Clean one FRAME in place. `lead` (echo cancelling only) is how far, in 48 kHz samples, the
    /// speaker's playback runs AHEAD of this frame's microphone samples before the far-end queue is
    /// counted: the speaker ring's fill, plus the microphone samples still waiting to be processed
    /// (this frame included), plus the sound card's two latencies. Subtracting the queue's length
    /// gives the delay between a reference sample reaching the canceller and its echo reaching it.
    fn run(&mut self, frame: &mut [f32], lead: i64) {
        for chunk in frame.chunks_exact_mut(CHUNK) {
            if self.echo {
                let mut delay = lead - self.far.len() as i64;
                // Below zero for half a second running (not one jittery chunk): the reference has
                // fallen BEHIND the sound it describes (the microphone's clock runs slower than
                // the speaker's, or the microphone stalled), and a canceller cannot subtract an
                // echo it has not been shown yet. Drop the oldest reference until it leads again
                // by one chunk. Dropping only ever shows the canceller the sound EARLIER, which it
                // copes with (it searches for the delay); the half second keeps it rare.
                self.behind = if delay < 0 { self.behind + 1 } else { 0 };
                if self.behind >= 50 {
                    self.behind = 0;
                    let drop_n = ((-delay) as usize + CHUNK).min(self.far.len());
                    self.far.drain(0..drop_n);
                    delay = lead - self.far.len() as i64;
                }
                let mut heard = false;
                for slot in self.render.iter_mut() {
                    *slot = self.far.pop_front().unwrap_or(0.0);
                    heard |= slot.abs() > 1e-4;
                }
                if heard {
                    self.far_chunks = self.far_chunks.saturating_add(1);
                }
                let _ = self.apm.process_render_f32(&[&self.render[..]], &mut [&mut self.scratch[..]]);
                self.delay_ms = (delay * 1000 / SR as i64).clamp(0, 500) as i32;
                let _ = self.apm.set_stream_delay_ms(self.delay_ms);
            }
            if self.apm.process_capture_f32(&[&chunk[..]], &mut [&mut self.scratch[..]]).is_ok() {
                chunk.copy_from_slice(&self.scratch);
            }
        }
    }
}

/// The full input chain. Holds the per-stream filter state (sonora, biquad memory, gate
/// envelope, RNNoise model) so it is allocated once per session and reused per
/// frame.
pub(crate) struct InputProcessor {
    cleaner: Cleaner,
    hp: Biquad,
    gate: NoiseGate,
    denoiser: Denoiser,
    /// Has this session's echo delay been logged yet?
    delay_logged: bool,
}
impl InputProcessor {
    pub(crate) fn new() -> Self {
        Self {
            cleaner: Cleaner::new(),
            // ~85 Hz high-pass at Q 0.707 (Butterworth) — transparent for voice.
            hp: Biquad::highpass(SR as f32, 85.0, 0.707),
            // Light: a gentle gate (low threshold) just to kill silence hiss.
            gate: NoiseGate::new(0.012),
            denoiser: Denoiser::new(),
            delay_logged: false,
        }
    }
    /// Give the echo canceller its reference: `mix` is what is about to be heard from the speaker,
    /// at 48 kHz, BEFORE it is resampled for the sound card. Call it at the moment the same samples
    /// go into the speaker's ring. Ignored while echo cancelling is off.
    fn push_far_end(&mut self, mix: &[f32]) {
        if !self.cleaner.echo {
            return;
        }
        let far = &mut self.cleaner.far;
        far.extend(mix.iter().copied());
        if far.len() > FAR_END_MAX {
            let extra = far.len() - FAR_END_MAX;
            far.drain(0..extra);
        }
    }
    /// Clean one 48 kHz mono FRAME in place: echo cancelling (when `echo_lead` is given and this
    /// platform runs our own canceller; see [`Cleaner::run`] for the number), then the chosen
    /// filter, then the person's gain.
    pub(crate) fn process(&mut self, frame: &mut [f32], gain: f32, mode: u8, echo_lead: Option<i64>) {
        let echo = echo_lead.is_some() && OWN_ECHO_CANCELLER;
        let suppress = mode == FILTER_STANDARD;
        self.cleaner.configure(echo, suppress);
        if echo || suppress {
            self.cleaner.run(frame, echo_lead.unwrap_or(0));
        }
        match mode {
            FILTER_OFF => {}
            // WebRTC noise suppression and its high-pass: done inside sonora, above.
            FILTER_STANDARD => {}
            FILTER_RNNOISE => {
                // High-pass, then RNNoise (AI) — which removes keyboard clicks, coughs, fans, and
                // background noise even while you speak (a gate only helps between words). No
                // separate gate here: double-suppression sounds pumpy.
                for s in frame.iter_mut() {
                    *s = self.hp.process(*s);
                }
                self.denoiser.process(frame);
            }
            _ => {
                // Light: high-pass + a gentle gate.
                for s in frame.iter_mut() {
                    *s = self.hp.process(*s);
                }
                let rms = frame_rms(frame);
                self.gate.process(frame, rms);
            }
        }
        // The person's gain, last (after the canceller: see the note above this chain).
        if (gain - 1.0).abs() > f32::EPSILON {
            for s in frame.iter_mut() {
                *s = (*s * gain).clamp(-1.0, 1.0);
            }
        }
    }
    /// Once per session, after the canceller has heard five seconds of the far end: the delay we
    /// told it and the delay it found by itself (AEC3 searches around the hint). Some((ours, its)).
    fn settled_echo_delay(&mut self) -> Option<(i32, Option<i32>)> {
        if self.delay_logged || !self.cleaner.echo || self.cleaner.far_chunks < 500 {
            return None;
        }
        self.delay_logged = true;
        Some((self.cleaner.delay_ms, self.cleaner.apm.statistics().delay_ms))
    }
}

/// Decide whether the cleaned frame should be transmitted this moment, given the
/// transmit mode, the (post-filter) level, the activation threshold, the push
/// key state, and a mutable VAD hangover counter (in frames). VAD keeps the gate
/// open for a short tail after the level drops, so word endings are not clipped.
/// The playback jitter buffer (2026-12-02, the chirp heard on the phone during calls). Packets
/// arrive unevenly; played the moment they arrive, the speaker's ring ran dry between them and
/// played hard zeros, a click at every gap. So once the ring is empty, decoded audio waits until
/// this much is queued (60 ms), and plays anyway after PLAY_MAX_WAIT so a short last word is not held.
pub(crate) const PLAY_PREBUFFER: usize = SR as usize * 60 / 1000;
pub(crate) const PLAY_MAX_WAIT: Duration = Duration::from_millis(120);
/// A restart after the ring ran dry fades in over this many output samples (~2 ms), never a step.
const PLAY_FADE: usize = 96;

/// Release the `avail` decoded samples to the speaker now? Yes while the ring still holds audio
/// (`fill` > 0), and after it ran dry only once PLAY_PREBUFFER is queued or PLAY_MAX_WAIT passed.
pub(crate) fn release_playback(fill: usize, avail: usize, waited: Duration) -> bool {
    fill > 0 || avail >= PLAY_PREBUFFER || waited >= PLAY_MAX_WAIT
}

/// Fade the start of a restart in (a linear ramp over PLAY_FADE samples).
fn fade_in(samples: &mut [f32]) {
    let n = samples.len().min(PLAY_FADE);
    for (i, s) in samples.iter_mut().take(n).enumerate() {
        *s *= i as f32 / PLAY_FADE as f32;
    }
}

fn transmit_decision(mode: u8, rms: f32, vad_thresh: f32, ptt_held: bool, vad_hold: &mut u32) -> bool {
    const VAD_HANGOVER_FRAMES: u32 = 25; // ~500 ms at 20 ms/frame
    match mode {
        1 => ptt_held,           // PushToTalk
        3 => !ptt_held,          // PushToMute
        2 => {
            // VoiceActivated
            if rms > vad_thresh {
                *vad_hold = VAD_HANGOVER_FRAMES;
                true
            } else if *vad_hold > 0 {
                *vad_hold -= 1;
                true
            } else {
                false
            }
        }
        _ => true, // OpenMic
    }
}

fn run_loopback(input_name: &str, output_name: &str) -> Result<(), String> {
    let input = find_device(input_name, true).ok_or_else(|| i18n::t("calls.why.no_mic"))?;
    let output = find_device(output_name, false).ok_or_else(|| i18n::t("calls.why.no_speaker"))?;

    // Use each device's actual shared-mode format (rate + sample format + channel
    // count) rather than demanding a specific one. On WASAPI this is whatever the
    // user set in Windows Sound settings, so building this config is the reliable
    // path; we adapt to it (any format, any rate) instead of failing.
    let in_def = input
        .default_input_config()
        .map_err(|e| i18n::tf("calls.why.mic_no_format", &[("error", &e)]))?;
    let out_def = output
        .default_output_config()
        .map_err(|e| i18n::tf("calls.why.speaker_no_format", &[("error", &e)]))?;
    let in_rate: u32 = in_def.sample_rate();
    let out_rate: u32 = out_def.sample_rate();
    let in_fmt = in_def.sample_format();
    let out_fmt = out_def.sample_format();
    let in_cfg = in_def.config();
    let out_cfg = out_def.config();
    let in_ch = in_cfg.channels as usize;
    let out_ch = out_cfg.channels as usize;

    // Mic callback pushes mono f32 (at in_rate) here; the worker drains it.
    let (mic_tx, mut mic_rx) = rtrb::RingBuffer::<f32>::new(SR as usize);
    // The worker pushes decoded mono f32 (at out_rate) here; output callback pops.
    let (mut spk_tx, spk_rx) = rtrb::RingBuffer::<f32>::new(SR as usize);

    let in_stream = match in_fmt {
        cpal::SampleFormat::F32 => build_input::<f32>(&input, &in_cfg, in_ch, mic_tx),
        cpal::SampleFormat::I16 => build_input::<i16>(&input, &in_cfg, in_ch, mic_tx),
        cpal::SampleFormat::U16 => build_input::<u16>(&input, &in_cfg, in_ch, mic_tx),
        other => return Err(i18n::tf("calls.why.mic_sample", &[("format", &format!("{other:?}"))])),
    }?;
    let out_stream = match out_fmt {
        cpal::SampleFormat::F32 => build_output::<f32>(&output, &out_cfg, out_ch, spk_rx),
        cpal::SampleFormat::I16 => build_output::<i16>(&output, &out_cfg, out_ch, spk_rx),
        cpal::SampleFormat::U16 => build_output::<u16>(&output, &out_cfg, out_ch, spk_rx),
        other => return Err(i18n::tf("calls.why.speaker_sample", &[("format", &format!("{other:?}"))])),
    }?;

    in_stream.play().map_err(|e| e.to_string())?;
    out_stream.play().map_err(|e| e.to_string())?;
    set_status(i18n::t("settings.audio.mic_listening"));

    // Worker: mic (in_rate) -> resample to 48 kHz -> gain + filter (DSP) ->
    // transmit gate -> Opus encode -> Opus decode -> resample to out_rate ->
    // speaker. Proves the full input chain + codec round-trip, for any device
    // rate. The DSP params are read live each frame from the UI. Runs until stopped.
    let mut up = Resampler::new(in_rate, SR);
    let mut down = Resampler::new(SR, out_rate);
    let mut proc = InputProcessor::new();
    let mut vad_hold: u32 = 0;
    let mut enc = Encoder::new()?;
    let mut dec = Decoder::new()?;
    let mut frame_f32 = [0f32; FRAME];
    let mut frame_i16 = [0i16; FRAME];
    let mut pkt = [0u8; 4000];
    let mut out_i16 = [0i16; FRAME];
    let mut drained: Vec<f32> = Vec::with_capacity(2048);
    let mut buf48: Vec<f32> = Vec::with_capacity(SR as usize);
    let mut dec_f32: Vec<f32> = Vec::with_capacity(FRAME);
    let mut resampled: Vec<f32> = Vec::with_capacity(FRAME * 2);
    while MIC_RUNNING.load(Ordering::Relaxed) {
        // Drain everything the mic callback has produced and resample to 48 kHz.
        drained.clear();
        while let Ok(s) = mic_rx.pop() {
            drained.push(s);
        }
        let idle = drained.is_empty();
        if !idle {
            up.process(&drained, &mut buf48);
        }
        // Read the live input params once per drain.
        let gain = f32::from_bits(VOICE_GAIN_BITS.load(Ordering::Relaxed));
        let filter_mode = VOICE_FILTER_MODE.load(Ordering::Relaxed);
        let transmit_mode = VOICE_TRANSMIT_MODE.load(Ordering::Relaxed);
        let vad_thresh = f32::from_bits(VOICE_VAD_THRESH_BITS.load(Ordering::Relaxed));
        let ptt_held = VOICE_PTT_HELD.load(Ordering::Relaxed);
        // Process every full 48 kHz frame, gate it, then codec + resample to speaker.
        while buf48.len() >= FRAME {
            frame_f32.copy_from_slice(&buf48[..FRAME]);
            buf48.drain(0..FRAME);
            // Filter + gain (always run so the filter state stays warm), then the
            // transmit decision on the cleaned level. No echo cancelling in this test: what
            // comes out of the speaker IS your own voice, and cancelling it would mute the test.
            proc.process(&mut frame_f32, gain, filter_mode, None);
            let rms = frame_rms(&frame_f32);
            let transmit = transmit_decision(transmit_mode, rms, vad_thresh, ptt_held, &mut vad_hold);
            VOICE_TRANSMITTING.store(transmit, Ordering::Relaxed);
            if !transmit {
                // Gate closed: emit nothing; the output callback plays silence.
                continue;
            }
            for (s, &v) in frame_i16.iter_mut().zip(frame_f32.iter()) {
                *s = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            if let Some(n) = enc.encode(&frame_i16, &mut pkt) {
                if let Some(m) = dec.decode(&pkt[..n], &mut out_i16) {
                    dec_f32.clear();
                    for &v in out_i16.iter().take(m) {
                        dec_f32.push(v as f32 / 32768.0);
                    }
                    resampled.clear();
                    down.process(&dec_f32, &mut resampled);
                    for &v in &resampled {
                        let _ = spk_tx.push(v);
                    }
                }
            }
        }
        if idle {
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    VOICE_TRANSMITTING.store(false, Ordering::Relaxed);
    // Streams stop when dropped here.
    drop(in_stream);
    drop(out_stream);
    Ok(())
}

// ── Phase D: live voice session (real call audio) ───────────────────────────
// Unlike the loopback test, this captures the mic, encodes Opus, and queues it
// for the network (lib.rs drains VOICE_SEND and calls webrtc.send_voice to each
// connected peer), AND decodes + mixes + plays inbound Opus from peers (lib.rs
// pushes each WebrtcEvent::VoiceFrame into VOICE_REMOTE). Same gain / filter /
// transmit-mode DSP as the loopback (shared atomics). native-only.

/// The number of the voice session that is wanted now, 0 while none is. Every start takes a new
/// number ([`VOICE_SESSION_SEQ`]) and its thread runs only while the number is still its own
/// ([`SessionLive`]). It was one true/false flag until 2026-12-03 (BUG-458), which every session's
/// thread read and wrote: a thread still closing the last call's microphone wrote "stopped" when
/// it finished, over the next call's session, which then stopped too (a call with no sound either
/// way), and a thread that died without writing it left "running" for good, so no later call's
/// session started until the app was closed.
static VOICE_SESSION: AtomicU64 = AtomicU64::new(0);
/// The last session number given out.
static VOICE_SESSION_SEQ: AtomicU64 = AtomicU64::new(0);
/// The lib tests' turn at the live voice session (BUG-562, 2026-12-19). The session is one per
/// app (the statics above), and the test of it (voice_session_tests.rs) keeps sessions live for
/// about a second while the test program runs every other test beside it. A voice message's
/// recorder started in that second was told a call had the microphone and started nothing ("Enter
/// starts one without holding", the flaky-test log, 2026-12-15). A test that makes a session live
/// holds this turn until none is; a recorder in a test takes it before it asks whether one is
/// (voice_note.rs `Recorder::start`), so it waits that second out instead.
#[cfg(test)]
pub(crate) static TEST_SESSION_TURN: Mutex<()> = Mutex::new(());
/// Held by a session's thread for as long as it has the microphone and the speaker open, so the
/// next session opens them only once the last one has closed them (a phone gives the call's
/// microphone to one stream at a time).
static VOICE_DEVICES: Mutex<()> = Mutex::new(());

/// One voice session's hold on being the live one: its thread keeps this for as long as it runs.
/// Dropping it, however the thread ends (stopped, failed, or a panic unwinding it), frees the
/// session for the next call, and only if the session in hand is still this one.
pub(crate) struct SessionLive(u64);

impl SessionLive {
    /// Is this session still the one wanted? Its loop runs while it is.
    pub(crate) fn wanted(&self) -> bool {
        VOICE_SESSION.load(Ordering::SeqCst) == self.0
    }
}

impl Drop for SessionLive {
    fn drop(&mut self) {
        if VOICE_SESSION.compare_exchange(self.0, 0, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            VOICE_TRANSMITTING.store(false, Ordering::Relaxed);
            if std::thread::panicking() {
                set_voice_status(&format!("Voice failed: {}", i18n::t("calls.why.thread_stopped")));
            }
        }
    }
}
static VOICE_SESSION_STATUS: Mutex<String> = Mutex::new(String::new());
/// Encoded mic Opus frames waiting to be sent to peers (drained by lib.rs).
static VOICE_SEND: Mutex<VecDeque<Vec<u8>>> = Mutex::new(VecDeque::new());
/// One inbound voice packet: who sent it, its RTP sequence number and media time (what loss repair
/// goes by), and the Opus payload.
struct RemotePacket {
    peer: String,
    seq: u16,
    rtp_time: u32,
    opus: Vec<u8>,
}
/// Inbound Opus packets waiting to be decoded + played.
static VOICE_REMOTE: Mutex<VecDeque<RemotePacket>> = Mutex::new(VecDeque::new());

fn set_voice_status(s: &str) {
    if let Ok(mut g) = VOICE_SESSION_STATUS.lock() {
        *g = s.to_string();
    }
}
/// Take the microphone and speaker for a voice message's recorder, the way a call's session holds
/// them, so a call started while a message records waits for it to end (a phone gives the
/// microphone to one stream at a time). None while a call, a voice room or the microphone test has
/// them: the recorder then says the microphone is in use instead of fighting for it.
pub(crate) fn try_hold_devices() -> Option<std::sync::MutexGuard<'static, ()>> {
    if voice_session_running() || mic_test_running() {
        return None;
    }
    VOICE_DEVICES.try_lock().ok()
}

/// Is a live voice session running?
pub fn voice_session_running() -> bool {
    VOICE_SESSION.load(Ordering::SeqCst) != 0
}
/// How the voice session is ("In voice" / "Voice failed: ..."), read by the code and never shown:
/// the call bar takes the reason after "Voice failed: ", which is in the person's own language.
pub fn voice_session_status() -> String {
    VOICE_SESSION_STATUS.lock().map(|s| s.clone()).unwrap_or_default()
}
/// Take all encoded mic frames queued for transmission. lib.rs sends each to
/// every connected voice peer.
pub fn drain_voice_send() -> Vec<Vec<u8>> {
    VOICE_SEND.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default()
}

/// Is the person's call muted? The UI writes it every frame (engine/frame_hud_voice.rs); the voice
/// thread reads it per 20 ms frame and, while it is set, neither encodes nor queues the microphone
/// (BUG-457: muting only stopped the SENDING, the thread kept queueing up to 256 frames, about 5 s,
/// and unmuting sent what was said while muted).
static VOICE_MUTED: AtomicBool = AtomicBool::new(false);

/// Tell the voice thread whether the call is muted. The moment of muting also empties the send
/// queue, so nothing waiting there goes out after the mute.
pub fn set_voice_muted(muted: bool) {
    let was = VOICE_MUTED.swap(muted, Ordering::SeqCst);
    if muted && !was {
        if let Ok(mut q) = VOICE_SEND.lock() {
            q.clear();
        }
    }
}

/// Queue one encoded mic frame for the network, never while muted. The mute is read under the
/// queue's lock, so a frame encoded just before a mute cannot land after the mute emptied the queue.
fn queue_mic_frame(opus: &[u8]) {
    if let Ok(mut q) = VOICE_SEND.lock() {
        if !VOICE_MUTED.load(Ordering::SeqCst) && q.len() < 256 {
            q.push_back(opus.to_vec());
        }
    }
}

/// The speaker holding less than this (ms) while it plays means the next packet is late or lost:
/// a peer with nothing queued gets a concealed frame. 30 ms is one 20 ms packet plus the loop's
/// worst sleep (5 ms asked, up to about 15 ms on Windows), so the frame lands before the ring is dry.
const STARVE_MS: usize = 30;

/// Queue one inbound Opus packet from `peer` for decode + playback, with the RTP sequence number
/// and media time it arrived under.
pub fn push_remote_opus(peer: String, seq: u16, rtp_time: u32, opus: Vec<u8>) {
    if let Ok(mut q) = VOICE_REMOTE.lock() {
        // Bound the queue so a stalled playback thread can't grow it unbounded.
        if q.len() < 512 {
            q.push_back(RemotePacket { peer, seq, rtp_time, opus });
        }
    }
}

/// Start the live voice session on the chosen devices. Idempotent.
pub fn start_voice_session(input_name: String, output_name: String) {
    let Some(number) = begin_voice_session() else { return };
    if let Ok(mut q) = VOICE_SEND.lock() {
        q.clear();
    }
    if let Ok(mut q) = VOICE_REMOTE.lock() {
        q.clear();
    }
    set_voice_status("Starting voice...");
    spawn_voice_session(number, move |live| run_voice_session(&input_name, &output_name, live));
}

/// Take the next session number and make it the live one. `None` when a session is live already.
fn begin_voice_session() -> Option<u64> {
    let number = VOICE_SESSION_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
    VOICE_SESSION.compare_exchange(0, number, Ordering::SeqCst, Ordering::SeqCst).ok().map(|_| number)
}

/// Run session `number`'s `body` on its own thread (the real one is [`run_voice_session`]; a test
/// gives its own). The thread waits for the last session's to let go of the microphone and the
/// speaker, runs the body while the session is wanted, and frees the session when it ends.
fn spawn_voice_session(number: u64, body: impl FnOnce(&SessionLive) -> Result<(), String> + Send + 'static) {
    std::thread::spawn(move || {
        let live = SessionLive(number);
        // Dropped before `live`: the devices are let go, then the session is freed.
        let _devices = VOICE_DEVICES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !live.wanted() {
            return; // stopped while it waited for the last session's devices
        }
        if let Err(e) = body(&live) {
            log::warn!("Voice session failed: {e}");
            if live.wanted() {
                set_voice_status(&format!("Voice failed: {e}"));
            }
            humanity_core::debug::push_debug(format!("Voice session failed: {e}"));
        }
    });
}

/// Stop the live voice session.
pub fn stop_voice_session() {
    if VOICE_SESSION.swap(0, Ordering::SeqCst) != 0 {
        set_voice_status("");
        VOICE_TRANSMITTING.store(false, Ordering::Relaxed);
    }
}

fn run_voice_session(input_name: &str, output_name: &str, live: &SessionLive) -> Result<(), String> {
    let input = find_device(input_name, true).ok_or_else(|| i18n::t("calls.why.no_mic"))?;
    let output = find_device(output_name, false).ok_or_else(|| i18n::t("calls.why.no_speaker"))?;
    let in_def = input.default_input_config().map_err(|e| i18n::tf("calls.why.mic_format", &[("error", &e)]))?;
    let out_def = output.default_output_config().map_err(|e| i18n::tf("calls.why.speaker_format", &[("error", &e)]))?;
    let in_rate: u32 = in_def.sample_rate();
    let out_rate: u32 = out_def.sample_rate();
    let in_fmt = in_def.sample_format();
    let out_fmt = out_def.sample_format();
    let in_cfg = in_def.config();
    let out_cfg = out_def.config();
    let in_ch = in_cfg.channels as usize;
    let out_ch = out_cfg.channels as usize;

    let (mic_tx, mut mic_rx) = rtrb::RingBuffer::<f32>::new(SR as usize);
    let (mut spk_tx, spk_rx) = rtrb::RingBuffer::<f32>::new(SR as usize);

    let in_stream = match in_fmt {
        cpal::SampleFormat::F32 => build_input::<f32>(&input, &in_cfg, in_ch, mic_tx),
        cpal::SampleFormat::I16 => build_input::<i16>(&input, &in_cfg, in_ch, mic_tx),
        cpal::SampleFormat::U16 => build_input::<u16>(&input, &in_cfg, in_ch, mic_tx),
        other => return Err(i18n::tf("calls.why.mic_sample", &[("format", &format!("{other:?}"))])),
    }?;
    let out_stream = match out_fmt {
        cpal::SampleFormat::F32 => build_output::<f32>(&output, &out_cfg, out_ch, spk_rx),
        cpal::SampleFormat::I16 => build_output::<i16>(&output, &out_cfg, out_ch, spk_rx),
        cpal::SampleFormat::U16 => build_output::<u16>(&output, &out_cfg, out_ch, spk_rx),
        other => return Err(i18n::tf("calls.why.speaker_sample", &[("format", &format!("{other:?}"))])),
    }?;
    in_stream.play().map_err(|e| e.to_string())?;
    out_stream.play().map_err(|e| e.to_string())?;
    set_voice_status("In voice");

    // Capture chain (mic -> 48 kHz -> DSP -> transmit gate -> Opus).
    let mut up = Resampler::new(in_rate, SR);
    let mut proc = InputProcessor::new();
    let mut vad_hold: u32 = 0;
    let mut enc = Encoder::new()?;
    let mut frame_f32 = [0f32; FRAME];
    let mut frame_i16 = [0i16; FRAME];
    let mut pkt = [0u8; 4000];
    let mut drained: Vec<f32> = Vec::with_capacity(2048);
    let mut buf48: Vec<f32> = Vec::with_capacity(SR as usize);

    // Playback chain (per-peer Opus decode -> per-peer sample queue -> mix across
    // peers at 48 kHz -> out rate -> speaker). The per-peer QUEUE is the key fix:
    // consecutive frames from one peer must play in sequence, never be summed.
    let mut receivers: HashMap<String, PeerReceiver> = HashMap::new();
    let mut pcmq: HashMap<String, VecDeque<f32>> = HashMap::new();
    let mut down = Resampler::new(SR, out_rate);
    let mut resampled: Vec<f32> = Vec::with_capacity(FRAME * 2);
    // The playback jitter buffer: since when the speaker's ring has been empty (None while it plays).
    let mut dry_since: Option<std::time::Instant> = None;

    while live.wanted() {
        // ── Capture + encode + queue for the network ──
        drained.clear();
        while let Ok(s) = mic_rx.pop() {
            drained.push(s);
        }
        if !drained.is_empty() {
            up.process(&drained, &mut buf48);
        }
        let gain = f32::from_bits(VOICE_GAIN_BITS.load(Ordering::Relaxed));
        let filter_mode = VOICE_FILTER_MODE.load(Ordering::Relaxed);
        let transmit_mode = VOICE_TRANSMIT_MODE.load(Ordering::Relaxed);
        let vad_thresh = f32::from_bits(VOICE_VAD_THRESH_BITS.load(Ordering::Relaxed));
        let ptt_held = VOICE_PTT_HELD.load(Ordering::Relaxed);
        let echo_cancel = VOICE_ECHO_CANCEL.load(Ordering::Relaxed);
        while buf48.len() >= FRAME {
            // Echo cancelling: how far the speaker runs ahead of this frame's microphone samples,
            // in 48 kHz samples (Cleaner::run subtracts the reference still queued): what the
            // speaker's ring holds, the microphone samples not yet processed, and the sound card's
            // own latency each way, from cpal's stream timestamps.
            let echo_lead = echo_cancel.then(|| {
                let ring = (SR as usize).saturating_sub(spk_tx.slots()) as i64 * SR as i64 / out_rate.max(1) as i64;
                let card_us = MIC_LATENCY_US.load(Ordering::Relaxed) as i64
                    + SPEAKER_LATENCY_US.load(Ordering::Relaxed) as i64;
                ring + buf48.len() as i64 + card_us * SR as i64 / 1_000_000
            });
            frame_f32.copy_from_slice(&buf48[..FRAME]);
            buf48.drain(0..FRAME);
            proc.process(&mut frame_f32, gain, filter_mode, echo_lead);
            if let Some((ours, its)) = proc.settled_echo_delay() {
                let its = its.map_or("not reported".to_string(), |ms| format!("{ms} ms"));
                let line = format!(
                    "Voice: echo cancelling settled. Delay from speaker to microphone: {ours} ms by our \
                     measure (speaker buffer + sound card), {its} by the canceller's own search."
                );
                log::info!("{line}");
                humanity_core::debug::push_debug(line);
            }
            let rms = frame_rms(&frame_f32);
            // Muted (BUG-457): the gate stays shut, so nothing is encoded or queued.
            let transmit = transmit_decision(transmit_mode, rms, vad_thresh, ptt_held, &mut vad_hold)
                && !VOICE_MUTED.load(Ordering::Relaxed);
            VOICE_TRANSMITTING.store(transmit, Ordering::Relaxed);
            if !transmit {
                continue;
            }
            for (s, &v) in frame_i16.iter_mut().zip(frame_f32.iter()) {
                *s = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
            }
            if let Some(n) = enc.encode(&frame_i16, &mut pkt) {
                queue_mic_frame(&pkt[..n]);
            }
        }

        // ── Receive + decode + queue + mix + play ──
        // Decode each arriving packet and APPEND it to that peer's sample queue,
        // so consecutive frames play in SEQUENCE. (Summing them, as before, both
        // garbled the audio and dropped time, which produced the periodic static.)
        // Loss repair (rung 2): each peer's receiver follows the packets' sequence numbers and
        // patches a hole (the next packet's FEC copy, or concealment) before the packet's own frame.
        let remote: Vec<RemotePacket> =
            VOICE_REMOTE.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default();
        for RemotePacket { peer, seq, rtp_time, opus } in remote {
            if !receivers.contains_key(&peer) {
                match PeerReceiver::new() {
                    Ok(r) => {
                        receivers.insert(peer.clone(), r);
                    }
                    Err(_) => continue,
                }
            }
            if let Some(rx) = receivers.get_mut(&peer) {
                let q = pcmq.entry(peer).or_default();
                // Bound latency: if a peer backs up past ~0.5 s (clock drift /
                // a stall), drop the oldest audio back to ~0.25 s.
                if q.len() > SR as usize / 2 {
                    let drop_n = q.len() - SR as usize / 4;
                    q.drain(0..drop_n);
                }
                rx.packet(seq, rtp_time, &opus, q);
            }
        }
        // Nothing in time: the speaker is playing but holds less than STARVE_MS and a peer has
        // nothing queued, so their next packet is late or lost. One concealed frame each (capped
        // per peer) keeps the sound going; a ring already dry is the jitter buffer's case below.
        let ring_fill = (SR as usize).saturating_sub(spk_tx.slots());
        if ring_fill > 0 && ring_fill < out_rate as usize * STARVE_MS / 1000 {
            for (peer, rx) in receivers.iter_mut() {
                let q = pcmq.entry(peer.clone()).or_default();
                if q.is_empty() {
                    rx.starve(q);
                }
            }
        }
        // Mix the queued audio across peers (sum where they overlap) and emit, through the jitter
        // buffer: once the speaker's ring has run dry, wait for PLAY_PREBUFFER of audio before
        // playing again, and fade the restart in.
        let avail = pcmq.values().map(|q| q.len()).max().unwrap_or(0);
        let fill = (SR as usize).saturating_sub(spk_tx.slots());
        let now = std::time::Instant::now();
        if fill == 0 && dry_since.is_none() {
            dry_since = Some(now);
        }
        let waited = dry_since.map_or(Duration::ZERO, |t| now.duration_since(t));
        if avail > 0 && release_playback(fill, avail, waited) {
            let restarting = fill == 0;
            dry_since = None;
            let mut mix = vec![0.0f32; avail];
            for q in pcmq.values_mut() {
                let take = q.len().min(avail);
                for slot in mix.iter_mut().take(take) {
                    if let Some(s) = q.pop_front() {
                        *slot += s;
                    }
                }
            }
            for s in mix.iter_mut() {
                *s = s.clamp(-1.0, 1.0);
            }
            // The echo canceller's reference: exactly what is about to be heard, at 48 kHz.
            proc.push_far_end(&mix);
            resampled.clear();
            down.process(&mix, &mut resampled);
            if restarting {
                fade_in(&mut resampled);
            }
            for &v in &resampled {
                let _ = spk_tx.push(v);
            }
        }

        // Pace the loop (~5 ms, well under a 20 ms frame so it keeps up) instead
        // of busy-spinning a core, which could starve the cpal audio callbacks.
        std::thread::sleep(Duration::from_millis(5));
    }
    // Stopped (`stop_voice_session` cleared the status line and the transmit light): close the
    // microphone and the speaker. Nothing is written here that a newer session may own by now.
    drop(in_stream);
    drop(out_stream);
    // One line for the session: what loss repair did (read it after a call that sounded rough).
    let total = receivers.values().fold(RepairCounts::default(), |mut t, r| {
        t.rebuilt += r.counts.rebuilt;
        t.concealed += r.counts.concealed;
        t.late += r.counts.late;
        t.restarts += r.counts.restarts;
        t
    });
    if total != RepairCounts::default() {
        let line = format!(
            "Voice: loss repair this session: {} frames rebuilt from the next packet (FEC), {} concealed, \
             {} late or repeated packets dropped, {} long gaps or restarts.",
            total.rebuilt, total.concealed, total.late, total.restarts
        );
        log::info!("{line}");
        humanity_core::debug::push_debug(line);
    }
    Ok(())
}

/// The voice session's lifecycle across calls (BUG-458).
#[cfg(test)]
#[path = "voice_session_tests.rs"]
mod session_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_waits_for_the_jitter_buffer_after_running_dry() {
        // Still playing: every packet goes straight on.
        assert!(release_playback(500, 10, Duration::ZERO));
        // Dry: one 20 ms packet waits; three (60 ms) play; a lone tail plays after the wait.
        assert!(!release_playback(0, SR as usize / 50, Duration::from_millis(20)));
        assert!(release_playback(0, PLAY_PREBUFFER, Duration::ZERO));
        assert!(release_playback(0, SR as usize / 50, PLAY_MAX_WAIT));
        let mut s = vec![1.0f32; 200];
        fade_in(&mut s);
        assert_eq!(s[0], 0.0, "a restart starts from silence, never a step");
        assert!(s[PLAY_FADE / 2] > 0.4 && s[PLAY_FADE / 2] < 0.6);
        assert_eq!(s[199], 1.0);
    }

    #[test]
    fn resampler_identity_passthrough() {
        // 48k -> 48k is an exact passthrough (one sample of lookahead latency).
        let mut r = Resampler::new(48_000, 48_000);
        let input: Vec<f32> = (0..480).map(|i| (i as f32 * 0.01).sin()).collect();
        let mut out = Vec::new();
        r.process(&input, &mut out);
        // All but the last (held for lookahead) samples come out unchanged.
        assert!(out.len() >= input.len() - 1);
        for (a, b) in input.iter().zip(out.iter()) {
            assert!((a - b).abs() < 1e-6, "passthrough altered a sample");
        }
    }

    #[test]
    fn resampler_halves_on_downsample() {
        // 48k -> 24k yields ~half the samples.
        let mut r = Resampler::new(48_000, 24_000);
        let input = vec![0.0f32; 4800];
        let mut out = Vec::new();
        r.process(&input, &mut out);
        let ratio = out.len() as f32 / input.len() as f32;
        assert!((ratio - 0.5).abs() < 0.02, "expected ~half, got {ratio}");
    }

    #[test]
    fn gain_stays_in_range() {
        // Boosting a hot signal must not exceed [-1, 1] (clip protection).
        let mut proc = InputProcessor::new();
        let mut frame = vec![0.9f32; FRAME];
        proc.process(&mut frame, 2.0, FILTER_OFF, None); // gain 200%, filter Off
        assert!(frame.iter().all(|s| s.abs() <= 1.0), "gain clipped out of range");
    }

    #[test]
    fn highpass_removes_dc_offset() {
        // A constant (DC) input must decay toward zero through the high-pass.
        let mut hp = Biquad::highpass(SR as f32, 85.0, 0.707);
        let mut last = 0.0;
        for _ in 0..4000 {
            last = hp.process(1.0);
        }
        assert!(last.abs() < 0.05, "DC not removed: {last}");
    }

    #[test]
    fn denoiser_runs_and_stays_finite() {
        // RNNoise must accept a 960-sample (2x480) frame and return finite audio.
        let mut d = Denoiser::new();
        let mut frame: Vec<f32> = (0..FRAME).map(|i| (i as f32 * 0.05).sin() * 0.3).collect();
        d.process(&mut frame);
        assert_eq!(frame.len(), FRAME);
        assert!(frame.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    /// NOTHING SAID WHILE MUTED IS EVER SENT (BUG-457): a frame queued just before muting is
    /// dropped at the mute, frames the microphone captures while muted never reach the send queue,
    /// and after unmuting only what is said from then on is sent. The frames carry unique markers,
    /// and the positive control retries, because the tray's leave-all-voice tests may empty the same
    /// queue at any moment (that can only remove frames, never add the muted ones back). RED first
    /// (2026-12-02) with `set_voice_muted` only storing the flag and `queue_mic_frame` not reading
    /// it, as the old thread queued: "a frame captured while muted was sent after unmuting".
    #[test]
    fn frames_captured_while_muted_are_never_sent_after_unmuting() {
        let sent = |marker: &[u8]| -> bool { drain_voice_send().iter().any(|f| f.as_slice() == marker) };
        set_voice_muted(false);
        queue_mic_frame(b"mute-test:before");
        set_voice_muted(true);
        for _ in 0..3 {
            queue_mic_frame(b"mute-test:while-muted");
        }
        set_voice_muted(false);
        let after_unmute = drain_voice_send();
        assert!(
            !after_unmute.iter().any(|f| f.as_slice() == b"mute-test:while-muted"),
            "a frame captured while muted was sent after unmuting"
        );
        assert!(
            !after_unmute.iter().any(|f| f.as_slice() == b"mute-test:before"),
            "a frame still queued when the call was muted was sent after unmuting"
        );
        // Positive control: unmuted, the microphone is sent.
        let mut reached = false;
        for _ in 0..100 {
            queue_mic_frame(b"mute-test:after");
            if sent(b"mute-test:after") {
                reached = true;
                break;
            }
        }
        assert!(reached, "an unmuted frame never reached the send queue");
    }

    /// Deterministic speech-like sound: a voiced buzz (a wandering 120 Hz pitch and its harmonics)
    /// plus breath noise, in four syllables a second with silence between them, peaking near 0.4.
    fn speech_like(samples: usize) -> Vec<f32> {
        let mut seed: u32 = 0x1234_5678;
        let mut breath = 0.0f32;
        let mut phase = 0.0f32;
        (0..samples)
            .map(|i| {
                let t = i as f32 / SR as f32;
                let syllable = (std::f32::consts::TAU * 4.0 * t).sin().max(0.0).powi(2);
                let pitch = 120.0 + 20.0 * (std::f32::consts::TAU * 0.7 * t).sin();
                phase += std::f32::consts::TAU * pitch / SR as f32;
                let buzz: f32 = (1..=10).map(|k| (phase * k as f32).sin() / k as f32).sum();
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let white = (seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0;
                breath = 0.7 * breath + 0.3 * white;
                syllable * (0.2 * buzz + 0.15 * breath)
            })
            .collect()
    }

    // ── Loss repair (call audio rung 2) ──

    /// One second of the speech-like sound as 50 Opus packets from our encoder (FEC on, as sent).
    fn one_second_of_packets() -> Vec<Vec<u8>> {
        packets_of(&speech_like(SR as usize))
    }
    /// One second of a held vowel (the speech-like sound's buzz and breath, with no gaps between
    /// syllables), as packets: what concealment has to carry on from in the middle of a word.
    fn one_second_of_held_vowel() -> Vec<Vec<u8>> {
        let mut seed: u32 = 0x9E37_79B9;
        let mut breath = 0.0f32;
        let pcm: Vec<f32> = (0..SR as usize)
            .map(|i| {
                let phase = std::f32::consts::TAU * 120.0 * i as f32 / SR as f32;
                let buzz: f32 = (1..=10).map(|k| (phase * k as f32).sin() / k as f32).sum();
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let white = (seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0;
                breath = 0.7 * breath + 0.3 * white;
                0.6 * (0.2 * buzz + 0.15 * breath)
            })
            .collect();
        packets_of(&pcm)
    }
    fn packets_of(pcm: &[f32]) -> Vec<Vec<u8>> {
        let mut enc = Encoder::new().unwrap();
        let mut pkt = [0u8; 4000];
        pcm.chunks(FRAME)
            .map(|c| {
                let frame: Vec<i16> = c.iter().map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
                let n = enc.encode(&frame, &mut pkt).unwrap();
                pkt[..n].to_vec()
            })
            .collect()
    }

    /// Play `packets` through a fresh receiver, numbered from `first_seq`, leaving out the indices
    /// in `lost`. Returns what would be heard and what the receiver counted.
    fn play(packets: &[Vec<u8>], first_seq: u16, lost: &[usize]) -> (Vec<f32>, RepairCounts) {
        let mut rx = PeerReceiver::new().unwrap();
        let mut out = VecDeque::new();
        for (i, p) in packets.iter().enumerate() {
            if !lost.contains(&i) {
                rx.packet(first_seq.wrapping_add(i as u16), (i * FRAME) as u32, p, &mut out);
            }
        }
        (out.into_iter().collect(), rx.counts)
    }

    fn energy(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum()
    }
    /// How wrong `got` is against `want`: the energy of the difference over the energy of `want`.
    /// 0 is identical; 1 is what silence scores.
    fn error_ratio(want: &[f32], got: &[f32]) -> f32 {
        let diff: f32 = want.iter().zip(got).map(|(a, b)| (a - b) * (a - b)).sum();
        diff / energy(want).max(1e-12)
    }

    /// The frame the tests lose: 560 to 580 ms, the loudest part of the third syllable.
    const LOST: usize = 28;

    #[test]
    fn one_lost_packet_is_rebuilt_from_the_next_packets_copy() {
        let packets = one_second_of_packets();
        // The reference is what the listener hears with nothing lost (the codec's own output, so
        // the comparison measures the repair and not Opus).
        let (clean, none) = play(&packets, 1000, &[]);
        assert_eq!(clean.len(), 50 * FRAME);
        assert_eq!(none, RepairCounts::default(), "nothing lost, nothing repaired");

        let (repaired, counts) = play(&packets, 1000, &[LOST]);
        assert_eq!(repaired.len(), 50 * FRAME, "the lost frame's 20 ms is filled, so later sound is not early");
        assert_eq!(counts.rebuilt, 1);
        assert_eq!(counts.concealed, 0);

        let at = LOST * FRAME..(LOST + 1) * FRAME;
        let fec = error_ratio(&clean[at.clone()], &repaired[at.clone()]);
        // What the old receiver's hole amounts to, placed where it belongs: 20 ms of zeros.
        let mut zeroed = clean.clone();
        zeroed[at.clone()].fill(0.0);
        let hole = error_ratio(&clean[at.clone()], &zeroed[at.clone()]);
        // Concealment alone (guessing from the past), for comparison: the copy must beat a guess.
        let mut guess = PeerReceiver::new().unwrap();
        let mut guessed = VecDeque::new();
        for (i, p) in packets.iter().enumerate().take(LOST) {
            guess.packet(i as u16, (i * FRAME) as u32, p, &mut guessed);
        }
        let before = guessed.len();
        guess.dec.conceal(&mut guess.pcm).unwrap();
        let plc: Vec<f32> = guess.pcm.iter().map(|&s| s as f32 / 32768.0).collect();
        assert_eq!(before, LOST * FRAME);
        let plc = error_ratio(&clean[at.clone()], &plc);
        // The frames after the repair settle back onto the clean sound.
        let after = (LOST + 3) * FRAME..50 * FRAME;
        let tail = error_ratio(&clean[after.clone()], &repaired[after]);
        println!("loss repair: rebuilt-frame error {fec:.3} (FEC copy), {plc:.3} (concealment alone), {hole:.3} (silence); later frames {tail:.4}");
        assert!(hole > 0.99, "silence is as wrong as it gets: {hole}");
        assert!(fec < 0.35, "the rebuilt frame is close to the lost one: error {fec} (silence is {hole})");
        assert!(fec < plc, "the sender's copy beats a guess: {fec} vs {plc}");
        assert!(plc < 4.0, "a guess is still at the voice's level, never a blast: {plc}");
        assert!(tail < 0.05, "the sound after the repair is the clean sound again: {tail}");
    }

    #[test]
    fn three_lost_packets_are_concealed_not_silent() {
        let packets = one_second_of_held_vowel();
        let (clean, _) = play(&packets, 7, &[]);
        let lost = [LOST - 1, LOST, LOST + 1];
        let (repaired, counts) = play(&packets, 7, &lost);
        assert_eq!(repaired.len(), 50 * FRAME, "all three frames' time is filled");
        assert_eq!((counts.concealed, counts.rebuilt), (2, 1), "two concealed, the last rebuilt from the next packet");
        for f in lost {
            let at = f * FRAME..(f + 1) * FRAME;
            let share = energy(&repaired[at.clone()]) / energy(&clean[at.clone()]);
            let peak = repaired[at].iter().fold(0.0f32, |m, v| m.max(v.abs()));
            println!("loss repair: frame {f} of a 3-packet hole carries {share:.2} of the clean frame's energy, peak {peak:.2}");
            // Sound, and at the voice's own level: not a hole, and not a blast either (the Opus
            // crate as published concealed SILK frames at full scale; vendor/README.md).
            assert!(share > 0.25, "frame {f} is sound, not a hole: {share} of the clean energy");
            assert!(share < 2.5, "frame {f} is concealed at the voice's level, not louder: {share}");
        }
        // Past the cap nothing is made up: a 6-packet hole stays a hole and the decoder restarts.
        let long: Vec<usize> = (20..26).collect();
        let (gapped, counts) = play(&packets, 7, &long);
        assert_eq!(gapped.len(), 44 * FRAME);
        assert_eq!((counts.concealed, counts.rebuilt, counts.restarts), (0, 0, 1));
    }

    #[test]
    fn the_sequence_number_wrapping_to_zero_is_not_a_gap() {
        let packets = one_second_of_packets();
        // Packet 10 carries 65535 and packet 11 carries 0.
        let (wrapped, counts) = play(&packets, 65_525, &[]);
        let (plain, _) = play(&packets, 100, &[]);
        assert_eq!(counts, RepairCounts::default(), "65535 -> 0 is the next packet: {counts:?}");
        assert_eq!(wrapped, plain, "the same sound as with no wrap");
        // And a real loss right at the wrap (the packet numbered 0) is still repaired.
        let (repaired, counts) = play(&packets, 65_525, &[11]);
        assert_eq!(repaired.len(), 50 * FRAME);
        assert_eq!(counts.rebuilt, 1);
    }

    #[test]
    fn a_late_or_repeated_packet_is_not_played_twice() {
        let packets = one_second_of_packets();
        let mut rx = PeerReceiver::new().unwrap();
        let mut out = VecDeque::new();
        let feed = |rx: &mut PeerReceiver, i: usize, out: &mut VecDeque<f32>| {
            rx.packet(65_530u16.wrapping_add(i as u16), (i * FRAME) as u32, &packets[i], out)
        };
        for i in 0..5 {
            feed(&mut rx, i, &mut out);
        }
        feed(&mut rx, 4, &mut out); // the same packet again
        assert_eq!(out.len(), 5 * FRAME, "a repeated packet adds no sound");
        // 5 is lost, 6 arrives (5 is rebuilt), then 5 turns up late: its time is already played.
        feed(&mut rx, 6, &mut out);
        assert_eq!(out.len(), 7 * FRAME);
        feed(&mut rx, 5, &mut out);
        assert_eq!(out.len(), 7 * FRAME, "a late packet already patched adds no sound");
        // Swapped on the way (8 before 7, across the wrap to 0 and 1): 7 is patched, then dropped.
        feed(&mut rx, 8, &mut out);
        feed(&mut rx, 7, &mut out);
        feed(&mut rx, 9, &mut out);
        assert_eq!(out.len(), 10 * FRAME, "ten packets' time, each heard once");
        assert_eq!(rx.counts.late, 3);
        assert_eq!(rx.counts.rebuilt, 2);
        // Far behind (40000 against an expected 4) is not "late": the person left and came back with new numbering. It plays.
        rx.packet(40_000, 5_000_000, &packets[10], &mut out);
        assert_eq!(out.len(), 11 * FRAME, "a new stream is heard, not dropped as old");
        assert_eq!(rx.counts.restarts, 1);
    }

    #[test]
    fn nothing_arriving_in_time_is_concealed_up_to_the_cap() {
        let packets = one_second_of_packets();
        let mut rx = PeerReceiver::new().unwrap();
        let mut out = VecDeque::new();
        assert!(!rx.starve(&mut out), "nobody has spoken yet: nothing to carry on from");
        for i in 0..=LOST {
            rx.packet(i as u16, (i * FRAME) as u32, &packets[i], &mut out);
        }
        let before = out.len();
        let mut made = 0;
        while rx.starve(&mut out) {
            made += 1;
            assert!(made <= 10);
        }
        assert_eq!(made, MAX_CONCEAL_FRAMES as usize, "capped: about 100 ms, then silence");
        let first: Vec<f32> = out.iter().skip(before).take(FRAME).copied().collect();
        assert!(energy(&first) > 0.0, "the first concealed frame is sound");
        // The next packet in order plays (they had only paused, or it was late): never dropped.
        let n = out.len();
        rx.packet((LOST + 1) as u16, ((LOST + 1) * FRAME) as u32, &packets[LOST + 1], &mut out);
        assert_eq!(out.len(), n + FRAME);
        // A packet lost AND noticed late: one frame was concealed on the timeout, so the hole found
        // when the following packet arrives is not filled a second time.
        assert!(rx.starve(&mut out));
        let n = out.len();
        rx.packet((LOST + 3) as u16, ((LOST + 3) * FRAME) as u32, &packets[LOST + 3], &mut out);
        assert_eq!(out.len(), n + FRAME, "the hole was already filled once");
    }

    /// The echo the far end would hear, with and without the canceller. Twelve seconds of far-end
    /// speech come out of the "speaker"; the "microphone" hears only that, `ECHO_DELAY` later and
    /// at half the level (a room: a main path and a weaker reflection), with nobody talking at the
    /// near end. Returns how far below the microphone's echo the cleaned signal is over the last
    /// four seconds, in dB, and the average time one 20 ms frame took to clean.
    /// `hint_error` is how wrong (in samples) the delay we tell the canceller is.
    fn echo_reduction_db(cancel: bool, mode: u8, hint_error: i64) -> (f32, Duration) {
        const ECHO_DELAY: usize = SR as usize * 40 / 1000; // 40 ms, speaker to microphone
        let total = SR as usize * 12;
        let far = speech_like(total);
        let mic: Vec<f32> = (0..total)
            .map(|i| {
                let main = if i >= ECHO_DELAY { 0.5 * far[i - ECHO_DELAY] } else { 0.0 };
                let bounce = if i >= ECHO_DELAY + 331 { 0.12 * far[i - ECHO_DELAY - 331] } else { 0.0 };
                main + bounce
            })
            .collect();
        let mut proc = InputProcessor::new();
        let (mut heard, mut sent) = (0.0f64, 0.0f64);
        let mut spent = Duration::ZERO;
        let mut frames = 0u32;
        for (n, (far_frame, mic_frame)) in far.chunks_exact(FRAME).zip(mic.chunks_exact(FRAME)).enumerate() {
            let mut frame = [0.0f32; FRAME];
            frame.copy_from_slice(mic_frame);
            // The session's order: the reference goes in as the speaker gets it, then the
            // microphone frame. The queue then holds this frame's 960 samples, so the lead that
            // makes the delay come out at ECHO_DELAY is 960 more.
            let lead = cancel.then_some((FRAME + ECHO_DELAY) as i64 + hint_error);
            let started = std::time::Instant::now();
            proc.push_far_end(far_frame);
            proc.process(&mut frame, 1.0, mode, lead);
            spent += started.elapsed();
            frames += 1;
            if n * FRAME >= SR as usize * 8 {
                heard += mic_frame.iter().map(|s| (*s as f64).powi(2)).sum::<f64>();
                sent += frame.iter().map(|s| (*s as f64).powi(2)).sum::<f64>();
            }
        }
        ((10.0 * (heard / sent.max(1e-20)).log10()) as f32, spent / frames)
    }

    /// THE FAR END STOPS HEARING THEMSELVES (call audio rung 1, 2026-12-02). With echo cancelling
    /// on, the echo of the far end's speech that reaches the microphone is sent back at least
    /// 25 dB quieter once the canceller has had eight seconds to learn the room.
    ///
    /// Why 25 dB: an echo is plainly heard down to about 20 dB under the voice that made it (ITU-T
    /// G.131's talker-echo curves want far more loss than that at call delays), and WebRTC's own
    /// canceller is built to remove the linear part and then suppress the rest, so a working one
    /// lands well past 25 while a broken or misaligned one stays in single figures. The control is
    /// in the test itself, permanently: the same sound through the same chain with the canceller
    /// off comes back untouched (under 1 dB), so the number above is the canceller's doing and not
    /// the test's. A delay hint that is wrong (60 ms too long, 30 ms too short) must still work,
    /// because on a real sound card ours is only an estimate and AEC3 searches around it.
    #[test]
    fn echo_of_the_far_end_is_cancelled_and_survives_with_cancelling_off() {
        if !OWN_ECHO_CANCELLER {
            return;
        }
        let (on, cost) = echo_reduction_db(true, FILTER_OFF, 0);
        let (off, _) = echo_reduction_db(false, FILTER_OFF, 0);
        let long_hint = echo_reduction_db(true, FILTER_OFF, SR as i64 * 60 / 1000).0;
        let short_hint = echo_reduction_db(true, FILTER_OFF, -(SR as i64) * 30 / 1000).0;
        let wrong_hint = long_hint.min(short_hint);
        let (whole_chain, chain_cost) = echo_reduction_db(true, FILTER_STANDARD, 0);
        println!(
            "echo reduction: {on:.1} dB cancelling on, {off:.1} dB off, {long_hint:.1} dB and {short_hint:.1} dB with the \
             delay hint 60 ms too long and 30 ms too short, {whole_chain:.1} dB with noise suppression too; one 20 ms frame \
             took {cost:?} (echo cancelling) and {chain_cost:?} (echo cancelling + noise suppression)"
        );
        assert!(on >= 25.0, "the echo came back only {on:.1} dB quieter with echo cancelling on");
        assert!(off.abs() < 1.0, "with echo cancelling off the echo must pass untouched, got {off:.1} dB");
        assert!(wrong_hint >= 25.0, "a wrong delay hint left the echo only {wrong_hint:.1} dB quieter");
        assert!(whole_chain >= 25.0, "with the default filter the echo came back only {whole_chain:.1} dB quieter");
    }

    /// The default noise filter is the WebRTC one and runs no neural network (the AI rule,
    /// 2026-12-02): RNNoise is the only AI choice and is never what a fresh install gets. A
    /// config.json written before the change says "NoiseSuppression", which now names the no-AI
    /// filter.
    #[test]
    fn the_default_noise_filter_is_the_no_ai_one() {
        let default = VoiceFilterMode::default();
        assert!(!default.uses_ai(), "the default noise filter runs a neural network");
        if cfg!(target_os = "android") {
            assert_eq!(default, VoiceFilterMode::Light);
        } else {
            assert_eq!(default, VoiceFilterMode::NoiseSuppression);
            assert_eq!(filter_to_u8(default), FILTER_STANDARD);
        }
        assert_eq!(VOICE_FILTER_MODE.load(Ordering::Relaxed), filter_to_u8(default), "the voice thread starts on another filter");
        let ai: Vec<_> = VoiceFilterMode::ALL.into_iter().filter(|m| m.uses_ai()).collect();
        assert_eq!(ai, [VoiceFilterMode::Rnnoise]);
        let saved: VoiceFilterMode = serde_json::from_str("\"NoiseSuppression\"").unwrap();
        assert!(!saved.uses_ai());
        // Every choice has its words, and the words say which kind it is.
        for m in VoiceFilterMode::ALL {
            let label = humanity_core::i18n::t(m.label_key());
            let tag = if m.uses_ai() { "(AI)" } else { "(No AI)" };
            assert!(label.ends_with(tag), "{m:?} is labelled {label:?}, which does not end with {tag}");
            assert_ne!(humanity_core::i18n::t(m.hint_key()), m.hint_key(), "{m:?} has no hint in en.json");
        }
    }

    /// The default filter does remove steady noise: five seconds of hiss come out at least 10 dB
    /// quieter over the last two (WebRTC's High level aims at about 18 dB), and with the filter off
    /// they come out as they went in.
    #[test]
    fn the_default_filter_removes_steady_noise() {
        let run = |mode: u8| -> f32 {
            let mut seed: u32 = 99;
            let mut proc = InputProcessor::new();
            let (mut before, mut after) = (0.0f64, 0.0f64);
            for n in 0..250 {
                let mut frame = [0.0f32; FRAME];
                for s in frame.iter_mut() {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    *s = 0.03 * ((seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0);
                }
                let raw: f64 = frame.iter().map(|s| (*s as f64).powi(2)).sum();
                proc.process(&mut frame, 1.0, mode, None);
                if n >= 150 {
                    before += raw;
                    after += frame.iter().map(|s| (*s as f64).powi(2)).sum::<f64>();
                }
            }
            (10.0 * (before / after.max(1e-20)).log10()) as f32
        };
        let (standard, off) = (run(FILTER_STANDARD), run(FILTER_OFF));
        println!("steady noise: {standard:.1} dB quieter through the default filter, {off:.1} dB with no filter");
        assert!(standard >= 10.0, "the default filter left steady noise only {standard:.1} dB quieter");
        assert!(off.abs() < 0.01, "no filter must leave the microphone untouched, got {off:.1} dB");
    }

    #[test]
    fn transmit_modes_gate_correctly() {
        let mut hold = 0u32;
        // Open mic (0): always on.
        assert!(transmit_decision(0, 0.0, 0.05, false, &mut hold));
        // Push-to-talk (1): on only while held.
        assert!(transmit_decision(1, 0.5, 0.05, true, &mut hold));
        assert!(!transmit_decision(1, 0.5, 0.05, false, &mut hold));
        // Push-to-mute (3): off only while held.
        assert!(!transmit_decision(3, 0.5, 0.05, true, &mut hold));
        assert!(transmit_decision(3, 0.5, 0.05, false, &mut hold));
        // Voice-activated (2): opens above threshold, holds briefly, then closes.
        hold = 0;
        assert!(transmit_decision(2, 0.10, 0.05, false, &mut hold)); // above -> on
        assert!(transmit_decision(2, 0.0, 0.05, false, &mut hold)); // hangover keeps it on
        for _ in 0..30 {
            transmit_decision(2, 0.0, 0.05, false, &mut hold);
        }
        assert!(!transmit_decision(2, 0.0, 0.05, false, &mut hold)); // hangover expired -> off
    }
}
