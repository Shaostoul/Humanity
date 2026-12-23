//! Purpose-built media player core (in-world screens ladder, rung 5).
//!
//! What this is: open a WebM/Matroska file, decode its AV1 video to RGBA
//! frames and its Opus audio to PCM, with a playback clock, play / pause and
//! seek-to-start. Decoding runs on a background thread; the caller (a later
//! rung: the in-world screen surface) polls for the frame that is due.
//!
//! What this is NOT: there is no window, no UI and no texture upload here.
//! The surface that draws the frames is built separately and connected later.
//!
//! Why purpose-built instead of embedding VLC: libvlc is LGPL with a C
//! runtime, brings its own window and render path, and would have to ship as
//! DLLs next to the exe. We need decoded pixels in OUR texture on an in-game
//! monitor, so a decoder core we own is the shorter road. Full reasoning,
//! licence audit and measurements: `docs/design/media-player.md`.
//!
//! Codecs: AV1 (rav1d, pure-Rust build) and Opus (unsafe-libopus). Both are
//! royalty-free. Anything else is refused at `open()` with an error naming
//! the codec, and is played either by the computer's own decoders
//! (`system.rs`) or by the person's own ffmpeg as it plays (`stream.rs`,
//! `VideoPlayer::open_stream`), never decoded by code in this exe.
//!
//! ## Thread and clock model
//!
//! ```text
//! decode thread (ours)                        caller thread
//! --------------------                        -------------
//! demux -> rav1d -> RGBA -> bounded queue     poll(): newest frame with
//!          (waits while the queue is full)     pts <= clock; older due
//!                                              frames are dropped
//!
//! kira decode thread (kira's own)             kira audio thread
//! ------------------------------              -----------------
//! demux -> Opus -> Frame chunks               mixes, advances position()
//! ```
//!
//! The clock is monotonic. With audio attached and playing it is AUDIO-LED:
//! `poll()` re-bases the clock on kira's reported playback position, so the
//! picture follows the sound card rather than the other way round (an ear
//! notices a 20 ms audio glitch; an eye forgives a repeated frame). Without
//! audio, or once the sound has ended, a wall clock continues from the last
//! known position. The value handed out never decreases: a tiny audio/wall
//! disagreement holds the clock still for a few milliseconds instead of
//! stepping it back.

pub mod audio;
/// Video discs: choosing a disc's main title and handing it to ffmpeg as one film (2026-09-18).
pub mod dvd;
/// The person's own ffmpeg: finding it, and which road a file takes (`begin_ingest`).
pub mod ffmpeg;
/// No film flashes more than the screen may (2026-12-23): what `VideoPlayer::poll` and `LiveViewer::take_latest` show.
pub mod flash_limit;
/// What a file is, in a person's words, when nothing here plays it (BUG-228, 2026-11-03).
pub mod kind;
/// The MP4 container, so AV1 in an MP4 reaches our own decoder (BUG-228, 2026-11-03).
pub mod mp4;
/// Every other file through the computer's own decoders (Windows Media Foundation, 2026-10-18):
/// an ordinary MP4 above all.
/// A film through the person's ffmpeg as it plays: nothing converted ahead or kept (2026-11-13).
pub mod stream;
#[cfg(windows)]
pub mod system;
pub mod video;

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::collections::VecDeque;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use kira::sound::streaming::StreamingSoundHandle;
use kira::sound::PlaybackState;
use kira::Tween;
use matroska_demuxer::{Frame as MkvPacket, MatroskaFile, TrackType};

/// Codec id Matroska uses for AV1 video, the only video codec this rung decodes.
pub const CODEC_AV1: &str = "V_AV1";
/// Codec id Matroska uses for Opus audio, the only audio codec this rung decodes.
pub const CODEC_OPUS: &str = "A_OPUS";

/// How many decoded frames may sit between the decode thread and the caller.
/// Four frames is 133 ms of lookahead at 30 fps and, at 1080p RGBA (8.3 MB a
/// frame), about 33 MB of memory. Enough to ride out a slow caller frame,
/// small enough that a seek does not have a long stale backlog to throw away.
pub const QUEUE_CAPACITY: usize = 4;

/// How far BEFORE a seek target the decoder rewinds before it starts
/// looking for a keyframe, in seconds.
///
/// AV1 can only begin decoding at a keyframe, and a seek lands wherever the
/// person pointed, which is almost never one. So the demuxer is positioned
/// this far back, packets are skipped until a keyframe appears, and the
/// frames decoded on the way to the target are thrown away instead of drawn.
/// Twelve seconds is chosen to cover a long-GOP source we did not encode.
/// Our own conversions are far tighter than that: `ffprobe` on
/// `data/media/demo_colour_bar.webm` shows keyframes about a second apart,
/// because ffmpeg hands libsvtav1 its own default GOP length and we do not
/// override it. So the usual seek scans a fraction of the window, and the
/// full twelve seconds is only paid on somebody else's file.
pub const SEEK_PREROLL_S: f64 = 12.0;

/// How far kira's reported audio position may disagree with the wall-clock
/// estimate before it is treated as stale rather than authoritative. kira
/// applies seek / pause / resume commands asynchronously, so for a few
/// milliseconds after `seek_to_start()` its position still reads the OLD
/// place in the file; a reading that far off the wall estimate is ignored
/// and the wall clock carries on until the two agree again.
pub const AUDIO_TRUST_WINDOW_S: f64 = 0.5;

/// Everything that can go wrong opening or decoding a file. Each variant
/// reads as a sentence a user could act on (which codec, which stage).
#[derive(Debug)]
pub enum MediaError {
    /// The file could not be read at all.
    Io(std::io::Error),
    /// The container is not a Matroska/WebM file we can parse.
    Demux(String),
    /// The file has no video track (this rung is a video player; audio-only
    /// files are not its job).
    NoVideoTrack,
    /// A track uses a codec this player does not decode. `kind` is "video"
    /// or "audio"; `codec_id` is the Matroska id (for example `V_VP8`).
    UnsupportedCodec { kind: &'static str, codec_id: String },
    /// The AV1 decoder refused something (a corrupt packet, an allocation).
    Decoder(String),
    /// The Opus track or its playback hookup failed.
    Audio(String),
    /// The computer's own decoders (`system.rs`) could not play it, in a sentence a person reads
    /// as it is ("This copy of Windows has no video decoders. ...").
    System(String),
    /// Nothing here plays the file: what `probe` says when every reader has refused it (BUG-228).
    /// `kind` is what the file is, in plain names ("an MP4 file with H.265 video"); `reason` a
    /// sentence about this computer when one applies (no H.265 extension, no decoders at all).
    Unplayable { kind: kind::FileKind, reason: Option<String> },
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MediaError::Io(e) => write!(f, "{}", humanity_core::i18n::tf("video.media_not_read", &[("error", e)])),
            // A reader's own message ("Expected: Ebml Found: Unknown") is for the log, never a person
            // (BUG-228): `{:?}` keeps it.
            MediaError::Demux(_) => write!(f, "{}", humanity_core::i18n::t("video.damaged")),
            MediaError::NoVideoTrack => write!(f, "{}", humanity_core::i18n::t("video.no_picture")),
            MediaError::Unplayable { kind, reason } => {
                write!(f, "{}", humanity_core::i18n::tf("video.this_file", &[("why", &kind.why())]))?;
                match reason {
                    Some(r) => write!(f, " {r}"),
                    None => Ok(()),
                }
            }
            MediaError::UnsupportedCodec { kind, codec_id } => f.write_str(&humanity_core::i18n::tf(
                "video.codec_unsupported",
                &[("kind", &codec_kind(kind)), ("codec", codec_id), ("av1", &CODEC_AV1), ("opus", &CODEC_OPUS)],
            )),
            MediaError::Decoder(e) => write!(f, "{}", humanity_core::i18n::tf("video.av1_failed", &[("error", e)])),
            MediaError::Audio(e) => write!(f, "{}", humanity_core::i18n::tf("video.audio_failed", &[("error", e)])),
            MediaError::System(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for MediaError {}

/// The word for an `UnsupportedCodec` kind ("video" or "audio"), in the person's language.
fn codec_kind(kind: &str) -> &'static str {
    humanity_core::i18n::t(if kind == "audio" { "video.codec_audio" } else { "video.codec_video" })
}

impl From<std::io::Error> for MediaError {
    fn from(e: std::io::Error) -> Self {
        MediaError::Io(e)
    }
}

impl From<matroska_demuxer::DemuxError> for MediaError {
    fn from(e: matroska_demuxer::DemuxError) -> Self {
        MediaError::Demux(e.to_string())
    }
}

/// One decoded picture, ready to become a texture: tightly packed RGBA8,
/// top-left origin, `width * height * 4` bytes.
pub struct VideoFrame {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Presentation time in seconds from the start of the file.
    pub pts_s: f64,
}

/// How to hand the sound to kira (`VideoPlayer::attach_audio_with`).
///
/// `volume` and `panning` are the mix the sound STARTS at, absolute (see
/// `AudioManager::play_stream`): `volume` is the final amplitude, 1.0 = as
/// decoded, 0.0 = silent, master and bus already multiplied in by the
/// caller; `panning` runs 0 (hard left) .. 0.5 (centre) .. 1 (hard
/// right), turned into kira's -1..1 by `humanity_core::audio::panning`. The default is a one-shot, as decoded, centred, which is what
/// a caller with no placement to apply wants (`attach_audio` fills in the
/// master volume on top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioAttach {
    /// Loop the sound on kira's side (a stream that runs off its end
    /// leaves the mixer for good; see `attach_audio_with`).
    pub looping: bool,
    pub volume: f64,
    pub panning: f64,
}

impl Default for AudioAttach {
    fn default() -> Self {
        Self { looping: false, volume: 1.0, panning: 0.5 }
    }
}

// How a long-lived placed sound (a film on an in-world screen, a chat video on a wall screen) is
// mixed and when a new mix is sent. Moved here from engine/screens/video.rs on 2026-11-06 (BUG-258)
// so the chat's video widget, in the gui crate of the split, uses the same rules as the screens.
/// Volume and pan changes smaller than this are not sent to the audio
/// thread, so a listener standing still does not restart a tween every frame.
pub const MIX_EPSILON: f64 = 0.004;
/// Tween for volume and pan updates: long enough that walking past a screen
/// glides instead of stepping, short enough that turning the head feels
/// immediate.
pub const MIX_TWEEN_MS: u64 = 60;

/// The amplitude a screen's sound plays at: the master slider, the sfx bus
/// slider (a film on the wall is a world sound, on the same bus as
/// footsteps and machines, so the Settings sliders govern it), the sound's
/// own volume (a clip's strip bar, starting at Settings > Audio's start volume,
/// 2026-11-06; a wall screen's chat video row's volume bar, BUG-258) and the
/// distance falloff from `engine::screens::video::audio_placement`, multiplied.
/// All four are 0..1. Pure, so the composition is a unit test and not an ear
/// test: a bus forgotten here (the sfx slider silently not governing films)
/// fails the test instead of going unnoticed until someone turns the slider
/// down.
pub fn compose_mix(master: f64, sfx: f64, own: f64, falloff: f64) -> f64 {
    master * sfx * own * falloff
}

/// The change gate: whether `next` differs from the last mix `sent` by more
/// than `MIX_EPSILON` on EITHER channel. Nothing sent yet always counts as
/// moved. This is what keeps a listener standing still from restarting a
/// 60 ms tween every frame: kira would hold the value at its target anyway,
/// but every restart is a message to the audio thread. Going to silence, or
/// out of it, always counts, however small the step: a Mute from a quiet
/// mix (0.0012 at a low master) sat inside the gate and was never sent.
pub fn mix_moved(sent: Option<(f64, f64)>, next: (f64, f64)) -> bool {
    match sent {
        None => true,
        Some((v, p)) => {
            (v == 0.0) != (next.0 == 0.0) || (v - next.0).abs() > MIX_EPSILON || (p - next.1).abs() > MIX_EPSILON
        }
    }
}

/// What `probe()` learns about a file before any decoding happens.
#[derive(Clone, Debug)]
pub struct MediaInfo {
    pub width: u32,
    pub height: u32,
    /// Container duration in seconds, 0.0 when the file does not declare one
    /// (a live-captured WebM with no Duration element). Every fixture and
    /// every ffmpeg-muxed file declares it.
    pub duration_s: f64,
    /// Matroska codec id of the video track (`V_AV1`).
    pub video_codec: String,
    /// Matroska codec id of the audio track, if there is one (`A_OPUS`).
    pub audio_codec: Option<String>,
    /// Audio sample rate in Hz (Opus always decodes at 48000), 0 without audio.
    pub sample_rate: u32,
    /// Audio channel count, 0 without audio.
    pub channels: u16,
    /// Opus samples to drop at the start of the stream (the encoder's
    /// look-ahead), from the OpusHead in CodecPrivate.
    pub pre_skip: u32,
    /// Total tracks in the container, of any type.
    pub track_count: usize,
    /// Matroska track numbers, used to route packets while demuxing.
    pub video_track: u64,
    pub audio_track: Option<u64>,
    /// Nanoseconds per timestamp tick (1_000_000 for the usual millisecond scale).
    pub timestamp_scale_ns: u64,
    /// Decoded by the computer's own decoders (`system.rs`), not ours. Its tracks have no Matroska
    /// numbers then (`video_track` 0, `audio_track` Some(0) when it has sound).
    pub system: bool,
    /// Our own decoders, reading an MP4 (`mp4.rs`, BUG-228): AV1 video, Opus sound. The track
    /// numbers are the MP4's track ids; `timestamp_scale_ns` is unused (each track has its own
    /// timescale).
    pub mp4: bool,
    /// The picture is ours and the sound the computer's own (AAC in an MP4 holding AV1, on
    /// Windows): `attach_audio_with` hands the sound to `system::SystemAudio`.
    pub system_sound: bool,
    /// The file has sound the computer's own decoders cannot play (that codec's name, "Opus" for
    /// instance): the picture plays silent unless ffmpeg plays it (ffmpeg.rs `begin_ingest`).
    pub sound_lost: Option<String>,
    /// Decoded by the person's own ffmpeg as it plays (`stream.rs`): its tracks have no numbers
    /// (`video_track` 0, `audio_track` Some(0) when it has sound), its sound comes at 48 kHz stereo.
    pub stream: bool,
}

/// Open the container with a buffered reader. Both the video thread and the
/// Opus track hold their OWN handle to the file so neither has to wait on
/// the other; the file is small next to the decoded frames anyway.
pub(crate) fn open_demuxer(path: &Path) -> Result<MatroskaFile<BufReader<File>>, MediaError> {
    let file = File::open(path)?;
    Ok(MatroskaFile::open(BufReader::new(file))?)
}

/// Read the track table and refuse anything this player cannot decode. This
/// is the ONLY place codec ids are checked, so the error a user sees always
/// names what stopped them.
///
/// The readers are asked in turn: our own WebM/Matroska reader (AV1 and Opus), our own MP4 reader
/// (AV1, with Opus or the computer's own sound decoder: BUG-228), then the computer's own decoders
/// for the whole file (an ordinary MP4 on Windows). When none plays it, the refusal says what the
/// file IS, in plain names (`MediaError::Unplayable`), never a reader's own message: a person was
/// once shown "Expected: Ebml Found: Unknown" for an MP4. The readers' own refusals go to the log.
pub fn probe(path: &Path) -> Result<MediaInfo, MediaError> {
    let refused = match probe_matroska(path) {
        Ok(info) => return Ok(info),
        Err(MediaError::Io(e)) => return Err(MediaError::Io(e)),
        Err(e) => e,
    };
    // What the file is, for the words should nothing play it.
    let mut kind = kind::FileKind::default();
    if matches!(refused, MediaError::Demux(_)) {
        // Not WebM or Matroska: an MP4, or a QuickTime file?
        match mp4::open(path) {
            Ok(movie) => {
                kind = movie.kind();
                if let Some(info) = probe_mp4(path, &movie) {
                    return Ok(info);
                }
            }
            Err(e) if mp4::not_mp4(&e) => {}
            Err(MediaError::Io(e)) => return Err(MediaError::Io(e)),
            Err(e) => {
                log::info!("media: {} is an MP4 our reader refused: {e:?}", path.display());
                kind.container = Some(kind::Container::Mp4);
            }
        }
    } else {
        kind = describe_matroska(path);
    }
    // Not ours to decode: ask the computer's own decoders. Their refusal is logged, except a sentence
    // about this computer itself (no decoders at all, no H.265 extension), which goes with the words.
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut reason = None;
    #[cfg(windows)]
    if system_decoders_on() {
        match system::probe(path) {
            Ok(info) => return Ok(info),
            Err(MediaError::System(s)) if s == system::no_decoders() || s == system::no_hevc() => reason = Some(s),
            Err(e) => log::info!("media: Windows cannot play {} either: {e}", path.display()),
        }
    }
    log::info!("media: nothing here plays {}: {refused:?}", path.display());
    // A file of sound alone is not a video at all; converting it would not give it a picture.
    if kind.container.is_some() && kind.video.is_none() && kind.sound.is_some() {
        return Err(MediaError::NoVideoTrack);
    }
    if matches!(refused, MediaError::NoVideoTrack) {
        return Err(MediaError::NoVideoTrack);
    }
    Err(MediaError::Unplayable { kind, reason })
}

#[cfg(test)]
thread_local! {
    /// Tests of our own decoder's refusals and of the ffmpeg road turn the computer's own
    /// decoders off on their thread (`system_decoders_off_on_this_thread`), so a file Windows
    /// plays still goes the way those tests are about.
    static SYSTEM_DECODERS_OFF: Cell<bool> = const { Cell::new(false) };
}

/// Tests only: from here on, `probe` on this thread leaves the computer's own decoders out.
#[cfg(test)]
pub(crate) fn system_decoders_off_on_this_thread() {
    SYSTEM_DECODERS_OFF.with(|off| off.set(true));
}

/// Whether `probe` may ask the computer's own decoders (always, outside tests).
#[cfg(windows)]
fn system_decoders_on() -> bool {
    #[cfg(test)]
    return !SYSTEM_DECODERS_OFF.with(|off| off.get());
    #[cfg(not(test))]
    true
}

/// `probe` for the files our own decoders play: WebM/Matroska with AV1 video and Opus sound.
fn probe_matroska(path: &Path) -> Result<MediaInfo, MediaError> {
    let mkv = open_demuxer(path)?;
    let scale = mkv.info().timestamp_scale().get();
    // Matroska Duration is a float in timestamp-scale ticks.
    let duration_s = mkv
        .info()
        .duration()
        .map(|ticks| ticks * scale as f64 / 1e9)
        .unwrap_or(0.0);

    let mut video: Option<(u64, u32, u32, String)> = None;
    let mut audio: Option<(u64, u32, u16, u32, String)> = None;
    for track in mkv.tracks() {
        match track.track_type() {
            TrackType::Video if video.is_none() => {
                let codec = track.codec_id().to_string();
                if codec != CODEC_AV1 {
                    return Err(MediaError::UnsupportedCodec { kind: "video", codec_id: codec });
                }
                let v = track
                    .video()
                    .ok_or_else(|| MediaError::Demux("video track without a Video element".into()))?;
                video = Some((
                    track.track_number().get(),
                    v.pixel_width().get() as u32,
                    v.pixel_height().get() as u32,
                    codec,
                ));
            }
            TrackType::Audio if audio.is_none() => {
                let codec = track.codec_id().to_string();
                if codec != CODEC_OPUS {
                    return Err(MediaError::UnsupportedCodec { kind: "audio", codec_id: codec });
                }
                let head = audio::parse_opus_head(track.codec_private().unwrap_or(&[]))?;
                if head.channels == 0 || head.channels > 2 {
                    return Err(MediaError::Audio(format!(
                        "Opus with {} channels needs the multistream decoder, which is not wired; \
                         mono and stereo only",
                        head.channels
                    )));
                }
                audio = Some((
                    track.track_number().get(),
                    audio::OPUS_RATE,
                    head.channels,
                    head.pre_skip as u32,
                    codec,
                ));
            }
            _ => {}
        }
    }

    let (video_track, width, height, video_codec) = video.ok_or(MediaError::NoVideoTrack)?;
    let (audio_track, sample_rate, channels, pre_skip, audio_codec) = match audio {
        Some((t, sr, ch, ps, codec)) => (Some(t), sr, ch, ps, Some(codec)),
        None => (None, 0, 0, 0, None),
    };
    Ok(MediaInfo {
        width,
        height,
        duration_s,
        video_codec,
        audio_codec,
        sample_rate,
        channels,
        pre_skip,
        track_count: mkv.tracks().len(),
        video_track,
        audio_track,
        timestamp_scale_ns: scale,
        system: false,
        mp4: false,
        system_sound: false,
        sound_lost: None,
        stream: false,
    })
}

/// What a WebM/Matroska file holds, in plain names, for the words when we cannot play it.
fn describe_matroska(path: &Path) -> kind::FileKind {
    let Ok(mkv) = open_demuxer(path) else { return kind::FileKind::default() };
    let container = if mkv.ebml_header().doc_type() == "webm" { kind::Container::WebM } else { kind::Container::Matroska };
    let first = |wanted: TrackType| {
        mkv.tracks().iter().find(|t| t.track_type() == wanted).map(|t| kind::matroska_codec_name(t.codec_id()))
    };
    kind::FileKind { container: Some(container), video: first(TrackType::Video), sound: first(TrackType::Audio) }
}

/// `probe` for an MP4 holding AV1 video, which our own decoder plays (BUG-228): `None` when its
/// picture is something else (the computer's own decoders are asked then). Opus sound is ours too;
/// any other sound (AAC above all) goes to the computer's own decoders, the way an ordinary MP4's
/// does, and where they cannot play it the picture plays silent (`sound_lost`) unless ffmpeg plays it.
fn probe_mp4(path: &Path, movie: &mp4::Movie) -> Option<MediaInfo> {
    let video = movie.video.as_ref()?;
    if !matches!(video.codec, mp4::TrackCodec::Av1 { .. }) {
        return None;
    }
    let mut info = MediaInfo {
        width: video.width,
        height: video.height,
        duration_s: movie.duration_s,
        video_codec: "AV1".to_string(),
        audio_codec: None,
        sample_rate: 0,
        channels: 0,
        pre_skip: 0,
        track_count: movie.track_count,
        video_track: video.id as u64,
        audio_track: None,
        timestamp_scale_ns: 0,
        system: false,
        mp4: true,
        stream: false,
        system_sound: false,
        sound_lost: None,
    };
    let Some(sound) = movie.audio.as_ref() else { return Some(info) };
    match &sound.codec {
        mp4::TrackCodec::Opus { channels, pre_skip, multistream } if !multistream && (1..=2).contains(channels) => {
            info.audio_codec = Some("Opus".to_string());
            info.audio_track = Some(sound.id as u64);
            info.sample_rate = audio::OPUS_RATE;
            info.channels = *channels as u16;
            // The priming samples to drop: where the edit list starts the sound (its timescale is
            // normally 48 kHz already), else the OpusSpecificBox's PreSkip (mp4.rs, "Time").
            info.pre_skip = if sound.edited {
                (sound.start_ticks.max(0) as f64 * audio::OPUS_RATE as f64 / sound.timescale as f64).round() as u32
            } else {
                *pre_skip as u32
            };
        }
        other => {
            let name = match other {
                mp4::TrackCodec::Opus { channels, .. } => format!("Opus ({channels} channels)"),
                other => other.name(),
            };
            #[cfg(windows)]
            if system_decoders_on() {
                match system::probe_sound(path) {
                    Ok(Some((rate, channels))) => {
                        info.audio_codec = Some(name.clone());
                        info.audio_track = Some(sound.id as u64);
                        info.sample_rate = rate;
                        info.channels = channels;
                        info.system_sound = true;
                    }
                    Ok(None) => {}
                    Err(e) => log::info!("media: Windows cannot decode the sound of {}: {e}", path.display()),
                }
            }
            #[cfg(not(windows))]
            let _ = path;
            if !info.system_sound {
                info.sound_lost = Some(name);
            }
        }
    }
    Some(info)
}

// ---------------------------------------------------------------------------
// The playback clock
// ---------------------------------------------------------------------------

/// A monotonic playback position in seconds. `base` is where the clock was
/// at `anchor`; while playing, elapsed wall time is added on top. `reported`
/// remembers the largest value ever handed out so a re-base to a slightly
/// earlier audio position never makes the clock run backwards.
struct Clock {
    playing: bool,
    /// Playing, but standing still: a film through ffmpeg waiting for its first picture after a
    /// start or a seek (`VideoPlayer::hold_for_first_picture`). `raw` adds no time while it holds.
    held: bool,
    anchor: Instant,
    base: f64,
    /// 0.0 means unknown (no clamping at the end).
    duration: f64,
    reported: Cell<f64>,
    /// Tests only (BUG-152): a clock the test moves by hand, read instead of
    /// the wall. A test that judged a seek against the wall clock was judging
    /// how fast the machine decoded: under load the clock ran on while the
    /// decoder worked, and the test failed with nothing wrong in the player.
    /// Never present in the product, which reads `Instant::now()`.
    #[cfg(test)]
    manual: Option<Arc<humanity_core::test_clock::ManualClock>>,
}

impl Clock {
    fn new(duration: f64) -> Self {
        Self {
            playing: false,
            held: false,
            anchor: Instant::now(),
            base: 0.0,
            duration,
            reported: Cell::new(0.0),
            #[cfg(test)]
            manual: None,
        }
    }

    /// The time now: the wall clock, or a test's manual clock.
    fn now(&self) -> Instant {
        #[cfg(test)]
        if let Some(m) = &self.manual {
            return m.now();
        }
        Instant::now()
    }

    /// Time since `anchor`: wall time, or a test's manual clock.
    fn elapsed(&self) -> Duration {
        #[cfg(test)]
        if let Some(m) = &self.manual {
            return m.now().duration_since(self.anchor);
        }
        self.anchor.elapsed()
    }

    /// The raw estimate, before the monotonic guard.
    fn raw(&self) -> f64 {
        let p = if self.playing && !self.held { self.base + self.elapsed().as_secs_f64() } else { self.base };
        if self.duration > 0.0 {
            p.min(self.duration)
        } else {
            p
        }
    }

    /// The position handed to callers: never smaller than the last one.
    fn position(&self) -> f64 {
        let p = self.raw().max(self.reported.get());
        self.reported.set(p);
        p
    }

    fn play(&mut self) {
        if !self.playing {
            self.anchor = self.now();
            self.playing = true;
        }
    }

    fn pause(&mut self) {
        self.base = self.raw();
        self.playing = false;
    }

    /// Stand still where the clock is, still playing (a film waiting for its first picture).
    fn hold(&mut self) {
        if !self.held {
            self.base = self.raw();
            self.held = true;
        }
    }

    /// Run on from where the hold stood, counting time from now.
    fn release(&mut self) {
        if self.held {
            self.held = false;
            self.anchor = self.now();
        }
    }

    /// Move the clock to `pos` without touching the playing flag (audio sync).
    fn rebase(&mut self, pos: f64) {
        self.base = pos;
        self.anchor = self.now();
    }

    /// Move to an absolute position. A seek is the ONE time the clock may go
    /// backwards, so the monotonic guard is re-armed at the new position
    /// rather than continuing to hold the old high-water mark.
    fn seek(&mut self, pos: f64) {
        self.base = pos;
        self.anchor = self.now();
        self.reported.set(pos);
    }

}

// ---------------------------------------------------------------------------
// The decode thread and its bounded queue
// ---------------------------------------------------------------------------

/// Frames waiting for the caller, plus the flags the two threads agree on.
struct DecodeQueue {
    /// In presentation order; the decoder emits display order and pushes in
    /// sequence, so the front is always the oldest.
    frames: VecDeque<VideoFrame>,
    /// Which playback generation the queued frames belong to (see `Shared`).
    generation: u64,
    /// The decode thread delivered the last frame of this generation.
    eof: bool,
    /// A decode error waiting to be reported to the caller.
    error: Option<String>,
}

/// What the decode thread and the player share.
struct Shared {
    queue: Mutex<DecodeQueue>,
    /// Signalled whenever the queue gains space or a command arrives; the
    /// decode thread waits on it instead of spinning.
    wake: Condvar,
    /// Set by Drop. The decode thread exits at its next check.
    stop: AtomicBool,
    /// Bumped by `seek_to()`. The decode thread compares it with the
    /// generation it is decoding for and restarts when they differ; frames
    /// from an old generation are never queued.
    generation: AtomicU64,
    /// Where the pass for the current generation must START, in nanoseconds.
    /// Zero is the top of the file. Written BEFORE the generation is bumped,
    /// so a decode thread that has just seen a new generation can never read
    /// the previous one's target.
    seek_target_ns: AtomicU64,
    /// How far a seek rewinds before hunting for a keyframe, in nanoseconds.
    /// `SEEK_PREROLL_S` by default; `set_seek_preroll_s` moves it.
    seek_preroll_ns: AtomicU64,
    /// How many passes gave up on their fast start and decoded from the top
    /// (see `PassEnd::RetryFromStart`). Read through
    /// `VideoPlayer::seek_fallbacks`: a file whose seeks always fall back is
    /// one whose keyframes the preroll window keeps missing, and it is the
    /// only outward difference between a seek that repositioned the demuxer
    /// and one that quietly re-read the whole clip.
    seek_fallbacks: AtomicU64,
    /// False once the decode thread has exited (cleared by a guard on its
    /// stack). Its own Arc so a test can hold it across `drop(player)` and
    /// prove that Drop joined the thread rather than leaking it.
    alive: Arc<AtomicBool>,
    /// Tests only (BUG-152): every picture the decoder has produced, kept or
    /// thrown away on the way to a seek target. A test waits on this rising
    /// instead of on a wall-clock budget: a decoder still producing pictures
    /// is working, however slowly a busy machine runs it.
    #[cfg(test)]
    pictures_decoded: AtomicU64,
    /// Tests only: a fault a test switches on (`inject_restart_instead_of_queueing`)
    /// to prove that its waits FAIL on a decoder going round a loop instead of
    /// hanging the test run (the 2026-10-05 review of BUG-152). While it is set,
    /// a pass that is about to queue a frame restarts itself instead, with no new
    /// seek, so the decoder produces pictures for ever and the frame never comes.
    #[cfg(test)]
    restart_instead_of_queueing: AtomicBool,
}

/// Cleared on the way out of the decode thread, however it exits.
struct AliveGuard(Arc<AtomicBool>);

impl Drop for AliveGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Why a decode pass over the file ended.
enum PassEnd {
    /// The whole file was decoded and delivered.
    Eof,
    /// `seek_to()` asked for a fresh pass.
    Restart,
    /// The fast start could not be made: either the file has no seek index
    /// or no keyframe was found after rewinding. Decode from the top instead
    /// and let the pts filter drop everything before the target. Slow, but it
    /// always arrives, and it is the only path that does not need an index.
    RetryFromStart,
    /// Drop asked the thread to leave.
    Stop,
}

/// Outcome of trying to queue one frame.
enum Push {
    Pushed,
    Restart,
    Stop,
}

/// Queue one frame, waiting while the queue is full. Returns early when a
/// stop or a restart arrives so the thread never blocks on a caller that has
/// moved on.
fn push_frame(shared: &Shared, generation: u64, frame: VideoFrame) -> Push {
    let mut q = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if shared.stop.load(Ordering::SeqCst) {
            return Push::Stop;
        }
        if shared.generation.load(Ordering::SeqCst) != generation {
            return Push::Restart;
        }
        if q.frames.len() < QUEUE_CAPACITY {
            q.generation = generation;
            q.frames.push_back(frame);
            return Push::Pushed;
        }
        // Full: sleep until poll() takes a frame (or up to 20 ms, so a stop
        // that raced the notify is still seen promptly).
        q = shared
            .wake
            .wait_timeout(q, Duration::from_millis(20))
            .unwrap_or_else(|e| e.into_inner())
            .0;
    }
}

/// One pass over the file from `start_s`: open, reposition, decode every
/// video packet, drain, mark EOF.
///
/// `start_s` is where the CALLER wants the picture to resume. Decoding has to
/// begin earlier than that, at a keyframe, so the pass rewinds by
/// `SEEK_PREROLL_S`, skips packets until a keyframe turns up, and then
/// decodes normally while refusing to QUEUE anything older than the target.
/// The frames in between are real decoding work that is thrown away; that is
/// what it costs to start an inter-frame codec in the middle.
///
/// `from_top` is the fallback after a fast start failed (`RetryFromStart`):
/// no reposition, decode from the first packet, but still queue nothing older
/// than `start_s`. (It used to be done by passing `start_s = 0.0`, which also
/// switched off that filter, so a fallback seek showed the clip from its first
/// frame on its way to the target: BUG-158.)
/// Where the AV1 packets come from: a WebM/Matroska track, or an MP4 track (BUG-228,
/// 2026-11-03: `mp4.rs`). One packet at a time, on a file handle of its own.
pub(crate) enum VideoPackets {
    Mkv { mkv: MatroskaFile<BufReader<File>>, track: u64, scale_ns: u64, packet: MkvPacket },
    Mp4 { reader: mp4::SampleReader, data: Vec<u8> },
}

/// One packet for the AV1 decoder: its bytes, its presentation time and, where the container says,
/// whether it is a keyframe.
pub(crate) struct VideoPacket<'a> {
    pub data: &'a [u8],
    pub pts_ns: i64,
    pub keyframe: Option<bool>,
}

impl VideoPackets {
    pub(crate) fn open(path: &Path, info: &MediaInfo) -> Result<Self, MediaError> {
        Ok(if info.mp4 {
            VideoPackets::Mp4 { reader: mp4::SampleReader::open(path, true)?, data: Vec::new() }
        } else {
            VideoPackets::Mkv { mkv: open_demuxer(path)?, track: info.video_track, scale_ns: info.timestamp_scale_ns, packet: MkvPacket::default() }
        })
    }

    /// The config OBUs an MP4's `av1C` carries, to hand the decoder before the first packet
    /// (mp4.rs, "Samples as the AV1 decoder takes them"); empty for WebM, whose blocks are complete.
    pub(crate) fn config_obus(&self) -> &[u8] {
        match self {
            VideoPackets::Mp4 { reader, .. } => match &reader.track.codec {
                mp4::TrackCodec::Av1 { config_obus } => config_obus,
                _ => &[],
            },
            VideoPackets::Mkv { .. } => &[],
        }
    }

    /// Whether `seek` lands exactly on the keyframe to start from (an MP4 lists them), so no preroll
    /// rewind is needed.
    fn seeks_to_keyframe(&self) -> bool {
        matches!(self, VideoPackets::Mp4 { .. })
    }

    /// Reposition before `seconds`. `MatroskaFile::seek` takes a timestamp in the file's own
    /// timescale units and uses its Cues, falling back to a linear scan; it lands on the first frame
    /// AFTER the time asked for, which is why `decode_pass` rewinds and scans for a keyframe. An MP4
    /// lands on the last keyframe at or before it.
    fn seek(&mut self, seconds: f64) -> Result<(), String> {
        match self {
            VideoPackets::Mkv { mkv, scale_ns, .. } => mkv.seek((seconds * 1.0e9 / *scale_ns as f64) as u64).map_err(|e| e.to_string()),
            VideoPackets::Mp4 { reader, .. } => {
                reader.seek_to_sync(seconds);
                Ok(())
            }
        }
    }

    /// The next video packet, or `None` at the end of the track.
    pub(crate) fn next(&mut self) -> Result<Option<VideoPacket<'_>>, MediaError> {
        match self {
            VideoPackets::Mkv { mkv, track, scale_ns, packet } => loop {
                if !mkv.next_frame(packet)? {
                    return Ok(None);
                }
                if packet.track == *track {
                    let pts_ns = packet.timestamp.saturating_mul(*scale_ns) as i64;
                    return Ok(Some(VideoPacket { data: &packet.data, pts_ns, keyframe: packet.is_keyframe }));
                }
            },
            VideoPackets::Mp4 { reader, data } => Ok(reader
                .next(data)?
                .map(|(pts_s, sync)| VideoPacket { data: &data[..], pts_ns: (pts_s * 1.0e9).round() as i64, keyframe: Some(sync) })),
        }
    }
}

fn decode_pass(
    path: &Path,
    info: &MediaInfo,
    shared: &Shared,
    generation: u64,
    threads: i32,
    start_s: f64,
    from_top: bool,
) -> Result<PassEnd, MediaError> {
    let mut packets = VideoPackets::open(path, info)?;
    let mut decoder = video::Av1Decoder::new(threads)?;

    // Reposition for a seek: to a little before the target in a WebM (see `VideoPackets::seek`), to
    // the keyframe at or before it in an MP4.
    let mut need_keyframe = false;
    if start_s > 0.0 && !from_top {
        let preroll_s = if packets.seeks_to_keyframe() { 0.0 } else { shared.seek_preroll_ns.load(Ordering::SeqCst) as f64 / 1.0e9 };
        let pre_s = (start_s - preroll_s).max(0.0);
        if pre_s > 0.0 {
            if let Err(e) = packets.seek(pre_s) {
                log::warn!("media: seek to {pre_s:.1} s failed ({e}); decoding from the start");
                return Ok(PassEnd::RetryFromStart);
            }
            need_keyframe = true;
        }
    }

    // The closure the decoder calls for each finished picture. It returns
    // false to make the decoder stop early and records why in `early`
    // (a Cell so the closure and the loop below can both touch it).
    let early: Cell<Option<PassEnd>> = Cell::new(None);
    let mut deliver = |frame: VideoFrame| -> bool {
        #[cfg(test)]
        shared.pictures_decoded.fetch_add(1, Ordering::SeqCst);
        // Decoded only to get the codec to the target; never drawn. A hair of
        // tolerance so a frame sitting exactly on the target is not lost to
        // floating point.
        if frame.pts_s + 1.0e-6 < start_s {
            return true;
        }
        #[cfg(test)]
        if shared.restart_instead_of_queueing.load(Ordering::SeqCst) {
            early.set(Some(PassEnd::Restart));
            return false;
        }
        match push_frame(shared, generation, frame) {
            Push::Pushed => true,
            Push::Restart => {
                early.set(Some(PassEnd::Restart));
                false
            }
            Push::Stop => {
                early.set(Some(PassEnd::Stop));
                false
            }
        }
    };

    // An MP4's config OBUs (its sequence header) first: harmless where the keyframes repeat them,
    // needed where they do not. A pass has no picture from it.
    let config = packets.config_obus().to_vec();
    if !config.is_empty() && !decoder.decode_packet(&config, 0, &mut deliver)? {
        return Ok(early.take().unwrap_or(PassEnd::Stop));
    }

    loop {
        if shared.stop.load(Ordering::SeqCst) {
            return Ok(PassEnd::Stop);
        }
        if shared.generation.load(Ordering::SeqCst) != generation {
            return Ok(PassEnd::Restart);
        }
        let Some(packet) = packets.next()? else { break };
        if need_keyframe {
            // rav1d cannot be handed a mid-GOP packet: it has no reference
            // frames to decode it against and returns an error that would end
            // the whole pass. Wait for the keyframe.
            if packet.keyframe != Some(true) {
                continue;
            }
            need_keyframe = false;
        }
        if !decoder.decode_packet(packet.data, packet.pts_ns, &mut deliver)? {
            return Ok(early.take().unwrap_or(PassEnd::Stop));
        }
    }
    if need_keyframe {
        // Scanned to the end of the file and never saw a keyframe flag, so
        // this container does not carry them where we look. Decode from the
        // top instead of showing nothing.
        log::warn!("media: no keyframe found after seeking to {start_s:.1} s; decoding from the start");
        return Ok(PassEnd::RetryFromStart);
    }
    // No more packets: pull the pictures the decoder is still holding
    // (frame threads keep a few in flight).
    if !decoder.drain(&mut deliver)? {
        return Ok(early.take().unwrap_or(PassEnd::Stop));
    }
    // Mark the end, but only if no seek arrived meanwhile: a seek bumps the
    // generation before clearing the queue, so a stale pass must not mark
    // the NEW generation finished.
    let mut q = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
    if shared.generation.load(Ordering::SeqCst) == generation {
        q.eof = true;
    }
    Ok(PassEnd::Eof)
}

/// The decode thread body: decode the file from wherever the current
/// generation starts, then wait for a restart or a stop.
fn decode_thread(path: PathBuf, info: MediaInfo, shared: Arc<Shared>, threads: i32) {
    drive(&shared, |generation, start_s, from_top| decode_pass(&path, &info, &shared, generation, threads, start_s, from_top));
}

/// Run decode passes (`pass(generation, start_s, from_top)`) for each generation the player asks
/// for, idling between them, until told to stop: the loop both decoders share (ours,
/// `decode_thread`; the computer's own, `system::decode_thread`).
fn drive(shared: &Shared, mut pass: impl FnMut(u64, f64, bool) -> Result<PassEnd, MediaError>) {
    let _guard = AliveGuard(shared.alive.clone());
    // Set when a pass could not make its fast start; the next attempt at the
    // SAME generation decodes from the top. Cleared whenever the generation
    // moves, so one awkward seek never slows down the next.
    let mut from_start_generation: Option<u64> = None;
    loop {
        // Generation first, then its target: a target written after this read
        // belongs to a newer generation, and the pass will be told to restart
        // anyway. Reading them the other way round could pair a new generation
        // with an old target, which would seek to the wrong place.
        let generation = shared.generation.load(Ordering::SeqCst);
        let start_s = shared.seek_target_ns.load(Ordering::SeqCst) as f64 / 1.0e9;
        let from_top = from_start_generation == Some(generation);
        match pass(generation, start_s, from_top) {
            Ok(PassEnd::Stop) => return,
            Ok(PassEnd::Restart) => continue,
            Ok(PassEnd::RetryFromStart) => {
                shared.seek_fallbacks.fetch_add(1, Ordering::SeqCst);
                from_start_generation = Some(generation);
                continue;
            }
            Ok(PassEnd::Eof) => {}
            Err(e) => {
                // The person reads `e`'s plain words; the log keeps what the reader said.
                log::warn!("media: decoding stopped: {e:?}");
                let mut q = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
                q.error = Some(e.to_string());
                if shared.generation.load(Ordering::SeqCst) == generation {
                    q.eof = true;
                }
            }
        }
        // Finished (or failed) this generation: idle until told otherwise.
        let mut q = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if shared.stop.load(Ordering::SeqCst) {
                return;
            }
            if shared.generation.load(Ordering::SeqCst) != generation {
                break;
            }
            q = shared
                .wake
                .wait_timeout(q, Duration::from_millis(50))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
}

/// Pick the frame that is due: the NEWEST queued frame whose pts is at or
/// before `clock`. Older due frames are dropped (the caller wants the
/// present, not a backlog) and nothing ahead of the clock is ever returned.
/// Pure so it can be tested with synthetic frames.
pub(crate) fn take_due_frame(frames: &mut VecDeque<VideoFrame>, clock: f64) -> Option<VideoFrame> {
    let mut chosen = None;
    while frames.front().map_or(false, |f| f.pts_s <= clock) {
        chosen = frames.pop_front();
    }
    chosen
}

// ---------------------------------------------------------------------------
// The player
// ---------------------------------------------------------------------------

/// A video player with no screen: decodes on a background thread, keeps a
/// clock, and hands out the frame that is due when asked. Dropping it stops
/// and JOINS the decode thread (never leaked) and stops the audio.
pub struct VideoPlayer {
    path: PathBuf,
    info: MediaInfo,
    /// A film the person's ffmpeg decodes as it plays (`open_stream`): what it reads, and the
    /// switch that stops its running picture ffmpeg when the player goes.
    stream: Option<(Arc<stream::StreamSource>, stream::KillSwitch)>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    clock: Clock,
    /// The kira sound playing the Opus track, once `attach_audio` ran.
    audio: Option<StreamingSoundHandle<MediaError>>,
    /// pts of the last frame handed out this generation, so poll() can
    /// guarantee frames leave in order even across an audio re-base.
    last_delivered_pts: f64,
    /// A seek just happened: hand out the first frame that arrives even if
    /// the clock has not reached it. Without this, seeking while PAUSED
    /// leaves the previous picture on screen, because a paused clock never
    /// advances to meet the new frames. The decoder queues nothing older than
    /// the target, so whenever the target falls between two frames the first
    /// frame queued is AHEAD of the clock, and only this hands it out
    /// (`seeking_while_paused_shows_the_frame_it_landed_on` seeks to 1.21 s,
    /// between two frames of its fixture, for that reason).
    show_next_frame: bool,
    last_error: Option<String>,
    /// What `poll` hands out has passed it: nothing on the screen flashes too often.
    limit: flash_limit::FlashLimit,
}

impl VideoPlayer {
    /// Probe the file, refuse unsupported codecs, start the decode thread.
    /// The player starts PAUSED at position 0; call `play()`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MediaError> {
        Self::open_with_threads(path, 0)
    }

    /// Like `open`, with an explicit rav1d thread count (0 = one per logical
    /// processor, rav1d's default). Tests and the benchmark use 1 to measure
    /// single-core cost.
    pub fn open_with_threads(path: impl AsRef<Path>, threads: i32) -> Result<Self, MediaError> {
        let path = path.as_ref().to_path_buf();
        let info = probe(&path)?;
        Self::start(path, info, None, threads)
    }

    /// Play a film through the person's own ffmpeg as it plays (`stream.rs`): the answer of the
    /// short look `ffmpeg::begin_ingest` started. Starts PAUSED at 0, like `open`; nothing is
    /// converted ahead and nothing is written.
    pub fn open_stream(source: stream::StreamSource) -> Result<Self, MediaError> {
        let info = source.info();
        let path = source.input.clone();
        Self::start(path, info, Some((Arc::new(source), stream::KillSwitch::default())), 0)
    }

    /// Start the decode thread for a probed file or a stream.
    fn start(path: PathBuf, info: MediaInfo, stream: Option<(Arc<stream::StreamSource>, stream::KillSwitch)>, threads: i32) -> Result<Self, MediaError> {
        let shared = Arc::new(Shared {
            queue: Mutex::new(DecodeQueue {
                frames: VecDeque::with_capacity(QUEUE_CAPACITY),
                generation: 0,
                eof: false,
                error: None,
            }),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            seek_target_ns: AtomicU64::new(0),
            seek_preroll_ns: AtomicU64::new((SEEK_PREROLL_S * 1.0e9) as u64),
            seek_fallbacks: AtomicU64::new(0),
            alive: Arc::new(AtomicBool::new(true)),
            #[cfg(test)]
            pictures_decoded: AtomicU64::new(0),
            #[cfg(test)]
            restart_instead_of_queueing: AtomicBool::new(false),
        });
        let thread = {
            let (path, info, shared, stream) = (path.clone(), info.clone(), shared.clone(), stream.clone());
            std::thread::Builder::new()
                .name("media-decode".into())
                .spawn(move || {
                    // A film the person's ffmpeg decodes, as it plays.
                    if let Some((source, kill)) = stream {
                        return stream::decode_thread(source, kill, shared);
                    }
                    // A file the computer's own decoders play (an MP4) goes through them.
                    #[cfg(windows)]
                    if info.system {
                        return system::decode_thread(path, shared);
                    }
                    decode_thread(path, info, shared, threads)
                })
                .map_err(MediaError::Io)?
        };
        Ok(Self {
            clock: Clock::new(info.duration_s),
            path,
            info,
            stream,
            shared,
            thread: Some(thread),
            audio: None,
            last_delivered_pts: -1.0,
            // A new player shows its first picture at once, paused or not, as after a seek: an
            // MP4's first picture is often timed a hair after zero (Windows reports when its
            // decoder places it), and a paused clock at 0 would never reach it (2026-10-18).
            show_next_frame: true,
            last_error: None,
            limit: Default::default(),
        })
    }

    pub fn info(&self) -> &MediaInfo {
        &self.info
    }

    /// Hand the Opus track to kira so it plays through the app's mixer, as a
    /// one-shot at the manager's current master volume, centred. The sound
    /// starts in the player's current state (paused unless `play()` already
    /// ran). A file with no audio track attaches nothing and plays silent on
    /// the wall clock. Call once; a second call replaces the sound.
    pub fn attach_audio(&mut self, manager: &mut humanity_core::audio::AudioManager) -> Result<(), MediaError> {
        let volume = manager.master_volume();
        self.attach_audio_with(manager, AudioAttach { volume, ..AudioAttach::default() })
    }

    /// `attach_audio` with every choice spelled out: whether the sound LOOPS
    /// on kira's side, and the mix it starts at.
    ///
    /// Why a caller that loops the clip needs `looping`: a kira stream that
    /// runs off its end enters kira's "finished" state and is removed from
    /// the mixer, after which every `resume` and `seek_to` on its handle is
    /// a message to nobody. So for a clip meant to repeat (a screen playing
    /// a film on loop) the stream gets a loop region over its whole length
    /// and never finishes. The picture side still restarts through
    /// `seek_to_start` + `play` when the clock reaches the declared end; by
    /// then kira has already wrapped the sound to its start a few
    /// milliseconds earlier (the stream ends at the Opus sample count, the
    /// clock at the container duration), and the `seek_to(0.0)` inside
    /// `seek_to_start` re-aligns those few milliseconds. Non-looping is the
    /// one-shot case: the sound ends with the clip, and `play()` after the
    /// end is a no-op anyway.
    ///
    /// Why the mix is an argument and not a `set_audio_mix` call right
    /// after: the values in `AudioAttach` are baked into the sound data, so
    /// the very first sample plays at them. A stream attached at some
    /// default level and then tweened to its real level plays its first
    /// tween's worth at the wrong volume; with the sfx slider at 10 percent
    /// that is the first 60 ms at up to 33 times the intended level, which
    /// is audible as a click every time a screen enters range.
    pub fn attach_audio_with(
        &mut self,
        manager: &mut humanity_core::audio::AudioManager,
        opts: AudioAttach,
    ) -> Result<(), MediaError> {
        if self.info.audio_track.is_none() {
            return Ok(());
        }
        if let Some(mut old) = self.audio.take() {
            old.stop(zero_tween());
        }
        // The person's ffmpeg plays the sound of a film it decodes; the computer's own decoders play
        // the sound of a file they play whole, and the sound of an MP4 whose AV1 picture is ours
        // (`system_sound`, AAC above all).
        #[cfg(windows)]
        let mut data = if let Some((source, _)) = &self.stream {
            kira::sound::streaming::StreamingSoundData::from_decoder(stream::PipeAudio::new(source.clone()))
        } else if self.info.system || self.info.system_sound {
            kira::sound::streaming::StreamingSoundData::from_decoder(system::SystemAudio::open(&self.path, &self.info)?)
        } else {
            kira::sound::streaming::StreamingSoundData::from_decoder(audio::OpusTrack::open(&self.path, &self.info)?)
        };
        #[cfg(not(windows))]
        let mut data = if let Some((source, _)) = &self.stream {
            kira::sound::streaming::StreamingSoundData::from_decoder(stream::PipeAudio::new(source.clone()))
        } else {
            kira::sound::streaming::StreamingSoundData::from_decoder(audio::OpusTrack::open(&self.path, &self.info)?)
        };
        if opts.looping {
            data = data.loop_region(..);
        }
        let mut handle = manager.play_stream(data, opts.volume, opts.panning).map_err(MediaError::Audio)?;
        if self.clock.playing {
            handle.seek_to(self.clock.position());
            // Held for a first picture, the sound waits with the clock (`hold_for_first_picture`).
            if self.clock.held {
                handle.pause(zero_tween());
            }
        } else {
            // kira applies the play and the pause command in the same audio
            // thread pass, so no sound leaks out before the first play().
            handle.pause(zero_tween());
        }
        self.audio = Some(handle);
        Ok(())
    }

    /// Whether a kira sound is attached (false for silent files and tests).
    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }

    /// kira's OWN playback position of the attached sound, in seconds, or
    /// `None` without one. This is the raw reading the audio-led clock
    /// follows (`sync_clock_to_audio`), not the clock itself: unlike
    /// `position_s()` it is not monotonic, so a looping stream shows its
    /// wrap here as the value dropping back toward zero. Read-only; tests
    /// use it to prove the loop region really wraps.
    pub fn audio_position_s(&self) -> Option<f64> {
        self.audio.as_ref().map(|h| h.position())
    }

    /// kira's state for the attached sound (`Playing`, `Paused`, `Stopped`,
    /// or a fade in progress), or `None` without one. A non-looping stream
    /// reads `Stopped` once it has run off its end; a looping one never
    /// does, which is the whole point of `AudioAttach::looping`.
    pub fn audio_state(&self) -> Option<PlaybackState> {
        self.audio.as_ref().map(|h| h.state())
    }

    /// Mix the attached sound: `volume` is an amplitude factor (1.0 = as
    /// decoded, 0.0 = silent) and `panning` runs 0..1 (0 = hard left, 0.5 =
    /// centre, 1 = hard right; `humanity_core::audio::panning` turns it into
    /// kira 0.12's -1..1). Both are reached over
    /// `tween_ms` milliseconds so a listener walking past a screen hears a
    /// glide, not steps. This is how a caller PLACES the sound in the world:
    /// the in-world screen provider computes both from the distance and
    /// bearing of its screen every frame. A no-op without audio attached.
    pub fn set_audio_mix(&mut self, volume: f64, panning: f64, tween_ms: u64) {
        let Some(h) = &mut self.audio else { return };
        let tween = Tween { duration: Duration::from_millis(tween_ms), ..Default::default() };
        h.set_volume(humanity_core::audio::decibels(volume.max(0.0)), tween);
        h.set_panning(humanity_core::audio::panning(panning), tween);
    }

    pub fn play(&mut self) {
        if self.at_end() {
            return;
        }
        self.clock.play();
        // Held for a first picture, the sound waits with the clock (`hold_for_first_picture`).
        if self.clock.held {
            return;
        }
        if let Some(h) = &mut self.audio {
            h.resume(zero_tween());
        }
    }

    pub fn pause(&mut self) {
        self.clock.pause();
        if let Some(h) = &mut self.audio {
            h.pause(zero_tween());
        }
    }

    /// Move playback to `seconds`, clamped into the clip. Keeps the play /
    /// pause state, and shows the picture there even while paused: the first
    /// frame at or after `seconds`, which is the NEXT frame when `seconds`
    /// falls between two (the decoder keeps nothing older than the target).
    /// A target after the clip's last frame has no frame to show, so the
    /// screen keeps the picture it had. The fallback that decodes from the
    /// top of the file lands the same way as the fast start (since BUG-158).
    ///
    /// The decode thread is told where to start by writing the target and then
    /// bumping the generation, in that order: anything it had queued for the
    /// old position is discarded, and it can never pair the new generation
    /// with the old target. Audio is handed the same position and kira does
    /// its own seek, so the two arrive independently and the audio-led clock
    /// pulls them together within a few frames.
    pub fn seek_to(&mut self, seconds: f64) {
        let target = if self.info.duration_s > 0.0 {
            seconds.clamp(0.0, self.info.duration_s)
        } else {
            seconds.max(0.0)
        };
        self.shared.seek_target_ns.store((target * 1.0e9) as u64, Ordering::SeqCst);
        let generation = self.shared.generation.fetch_add(1, Ordering::SeqCst) + 1;
        {
            let mut q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
            q.frames.clear();
            q.generation = generation;
            q.eof = false;
        }
        self.shared.wake.notify_all();
        self.clock.seek(target);
        self.last_delivered_pts = -1.0;
        self.show_next_frame = true;
        self.limit.forget_the_wait();
        if let Some(h) = &mut self.audio {
            h.seek_to(target);
        }
    }

    /// Rewind to the first frame.
    pub fn seek_to_start(&mut self) {
        self.seek_to(0.0);
    }

    /// How far a seek rewinds before it starts looking for a keyframe.
    /// Defaults to [`SEEK_PREROLL_S`].
    ///
    /// Raise it for a file encoded with a very long keyframe interval, where
    /// the default window contains no keyframe and every seek falls back to
    /// decoding from the top. The tests lower it, because the fixture is two
    /// seconds long and the default window would swallow the whole clip and
    /// never exercise the repositioning at all.
    pub fn set_seek_preroll_s(&mut self, seconds: f64) {
        let ns = (seconds.max(0.0) * 1.0e9) as u64;
        self.shared.seek_preroll_ns.store(ns, Ordering::SeqCst);
    }

    /// How many seeks had to give up on repositioning and decode from the
    /// top of the file instead. Zero is the healthy case.
    pub fn seek_fallbacks(&self) -> u64 {
        self.shared.seek_fallbacks.load(Ordering::SeqCst)
    }

    /// The next picture to show, or None while nothing new is due. Call once per drawn frame, playing or not. It may be darker
    /// than the film's own, where that would flash (`flash_limit.rs`); the same picture then comes once more, as it is,
    /// when it may.
    pub fn poll(&mut self) -> Option<VideoFrame> {
        if let Some(mut frame) = self.poll_unseen() {
            frame.rgba = self.limit.show(frame.rgba, frame.width, frame.height);
            return Some(frame);
        }
        let (rgba, width, height) = self.limit.show_again()?;
        Some(VideoFrame { rgba, width, height, pts_s: self.last_delivered_pts })
    }

    /// Is the picture on show darker than the film's, and still to come up? Then `poll` is to be called though the film stands.
    pub fn waits_to_come_up(&self) -> bool {
        self.limit.waits()
    }

    /// The newest decoded frame whose pts is at or before the clock, as it was decoded. For a picture nobody sees as it plays
    /// (a poster); what a screen shows comes from `poll`.
    pub fn poll_unseen(&mut self) -> Option<VideoFrame> {
        self.hold_for_first_picture();
        self.sync_clock_to_audio();
        let clock = self.clock.position();
        let (frame, ended) = {
            let mut q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(e) = q.error.take() {
                self.last_error = Some(e);
            }
            let frame = match take_due_frame(&mut q.frames, clock) {
                Some(f) => Some(f),
                // Nothing due. Straight after a seek that means the decoder
                // has arrived slightly AHEAD of the clock, and a paused clock
                // will never catch up, so take the oldest frame it produced.
                None if self.show_next_frame => q.frames.pop_front(),
                None => None,
            };
            (frame, q.eof && q.frames.is_empty())
        };
        if frame.is_some() {
            // Space opened up: the decode thread may be waiting for it.
            self.shared.wake.notify_all();
        }
        // The clip is over when the decoder is done, nothing is queued and the
        // clock has reached the declared end. Stop the clock there so
        // `is_playing()` turns false and the surface can show "ended".
        if ended && self.clock.playing && self.info.duration_s > 0.0 && clock >= self.info.duration_s {
            self.clock.pause();
        }
        let frame = frame.filter(|f| f.pts_s >= self.last_delivered_pts);
        if let Some(f) = &frame {
            self.last_delivered_pts = f.pts_s;
            self.show_next_frame = false;
        }
        // The first picture is here (or none will come: the pass ended, or failed): run on.
        if frame.is_some() || ended || self.last_error.is_some() {
            self.release_hold();
        }
        frame
    }

    /// A FILM THROUGH FFMPEG WAITS FOR ITS FIRST PICTURE (2026-11-15, BUG-312). A stream starts an ffmpeg
    /// process at its start and at every seek (`stream.rs`), and on a busy machine that process took
    /// seconds to hand over its first picture (2.4 to 5.7 s measured in full test runs on
    /// 2026-11-14) while the clock ran on from the moment play was asked for. A long film skipped
    /// those seconds; a clip shorter than that never showed a picture at all: its clock reached the
    /// end, the screen wrapped it to the start, the wrap's seek started ffmpeg again, and that one
    /// was late too, round after round (`open_path_plays_an_mp4_through_ffmpeg_as_it_goes` failed
    /// with "pictures from ffmpeg: 0" four times that day). So, as a player buffers before it
    /// plays, the clock stands still (and the sound with it) from a start or a seek until the first
    /// picture after it is decoded, then runs on from there. Only for a stream: the decoders inside
    /// the app hand over their first picture within a frame or two and start no process.
    /// `a_slow_ffmpeg_start_skips_no_picture` (stream_tests.rs) pins it.
    fn hold_for_first_picture(&mut self) {
        if self.stream.is_none() || !self.show_next_frame || !self.clock.playing || self.clock.held {
            return;
        }
        let waiting = {
            let q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
            q.frames.is_empty() && !q.eof && q.error.is_none()
        };
        if waiting {
            self.clock.hold();
            if let Some(h) = &mut self.audio {
                h.pause(zero_tween());
            }
        }
    }

    /// End a hold (`hold_for_first_picture`): the clock runs on from where it stood, and the sound
    /// with it if the player is playing.
    fn release_hold(&mut self) {
        if !self.clock.held {
            return;
        }
        self.clock.release();
        if self.clock.playing {
            if let Some(h) = &mut self.audio {
                h.resume(zero_tween());
            }
        }
    }

    /// Container duration in seconds (0.0 if the file does not declare one).
    pub fn duration_s(&self) -> f64 {
        self.info.duration_s
    }

    /// The playback clock in seconds: audio-led while sound plays, wall
    /// clock otherwise, never decreasing between seeks.
    pub fn position_s(&self) -> f64 {
        self.clock.position()
    }

    pub fn is_playing(&self) -> bool {
        self.clock.playing
    }

    /// True once playback has reached the declared end of the clip.
    pub fn at_end(&self) -> bool {
        self.info.duration_s > 0.0 && self.clock.position() >= self.info.duration_s
    }

    /// A decode error the background thread hit, reported once.
    pub fn take_error(&mut self) -> Option<String> {
        self.last_error.take()
    }

    /// The decode thread's liveness flag (true while it runs, cleared on its
    /// way out). Public so a test can hold it across `drop(player)` and prove
    /// that Drop joined the thread instead of leaking it.
    pub fn decode_thread_alive_flag(&self) -> Arc<AtomicBool> {
        self.shared.alive.clone()
    }

    /// Whether the decoder has got past the clock: it has queued a frame
    /// ahead of the clock's position, or it has delivered the clip's last
    /// frame. Frames already due and still queued do not count against it,
    /// because the next `poll` takes them. On a PAUSED clock this means no
    /// new frame can become due any more, which a test needs to know: the
    /// decode thread runs on its own and, on a loaded machine, can still be
    /// behind a clock that was paused a moment ago, so frames at or before
    /// the paused position keep arriving after the pause.
    #[cfg(test)]
    pub(crate) fn decoder_past_clock(&self) -> bool {
        let clock = self.clock.position();
        let q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        q.eof || q.frames.back().map_or(false, |f| f.pts_s > clock)
    }

    /// Tests only (BUG-152): drive this player's clock by hand. From here on
    /// its time passes only when the test calls `ManualClock::advance`, so a
    /// seek is judged against a clock that stood still while the decoder
    /// worked, not one that ran on for as long as a busy machine took. The
    /// position does not move at the switch.
    #[cfg(test)]
    pub(crate) fn use_manual_clock(&mut self, time: &Arc<humanity_core::test_clock::ManualClock>) {
        let position = self.clock.raw();
        self.clock.manual = Some(time.clone());
        self.clock.base = position;
        self.clock.anchor = self.clock.now();
    }

    /// Tests only (BUG-152): how many pictures the decode thread has produced
    /// so far, kept or thrown away on the way to a seek target. A waiting test
    /// treats a rising count as "still working".
    #[cfg(test)]
    pub(crate) fn pictures_decoded(&self) -> u64 {
        self.shared.pictures_decoded.load(Ordering::SeqCst)
    }

    /// Tests only: break this player's decoder on purpose. From here on every
    /// pass that is about to queue a frame restarts itself instead, with no new
    /// seek: the decoder goes round a loop, producing pictures for ever and
    /// never the frame a test waits for. A test switches it on to prove its
    /// waits fail on such a decoder instead of hanging the run.
    #[cfg(test)]
    pub(crate) fn inject_restart_instead_of_queueing(&self) {
        self.shared.restart_instead_of_queueing.store(true, Ordering::SeqCst);
    }

    /// Tests only (BUG-152): the decoder has delivered the last frame of the
    /// current position's pass and nothing is left queued, so no frame will
    /// arrive until the next seek.
    #[cfg(test)]
    pub(crate) fn decoder_finished(&self) -> bool {
        let q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        q.eof && q.frames.is_empty()
    }

    /// Audio-led clock: while the kira sound is playing, adopt its reported
    /// position, provided it is within the trust window of the wall estimate
    /// (a reading far off is a stale pre-seek value or a stalled device; the
    /// wall clock carries on until the two agree).
    fn sync_clock_to_audio(&mut self) {
        let Some(h) = &self.audio else { return };
        if !self.clock.playing || self.clock.held || h.state() != PlaybackState::Playing {
            return;
        }
        let audio_pos = h.position();
        let wall_pos = self.clock.raw();
        if (audio_pos - wall_pos).abs() < AUDIO_TRUST_WINDOW_S {
            self.clock.rebase(audio_pos);
        }
    }
}

/// A zero-length tween: apply the command now, no fade.
fn zero_tween() -> Tween {
    Tween { duration: Duration::ZERO, ..Default::default() }
}

impl Drop for VideoPlayer {
    fn drop(&mut self) {
        // Tell the decode thread to leave, wake it if it is waiting on a
        // full queue, and JOIN it. A player dropped mid-decode waits at most
        // one picture (tens of milliseconds at 1080p single-thread).
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.wake.notify_all();
        // A film through ffmpeg: stop its picture ffmpeg, so a read waiting on a slow drive ends
        // now and the join below never waits on it.
        if let Some((_, kill)) = &self.stream {
            kill.kill();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        if let Some(mut h) = self.audio.take() {
            h.stop(zero_tween());
        }
    }
}
