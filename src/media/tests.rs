//! Tests for the media player core. They use two committed fixtures made by
//! `scripts/make-media-fixtures.sh` from SYNTHETIC lavfi sources (nothing
//! recorded, nothing downloaded): a 2 s AV1 + Opus clip in which a 40 px red
//! bar slides right at 140 px/s over dark grey with a 440 Hz tone, and a
//! 0.2 s VP8 + Vorbis clip the player must refuse.
//!
//! Every assertion here is about the DECODED RESULT (pixels, samples, pts,
//! thread state), never about the setup that produced it.
//!
//! How the tests that play keep time (BUG-152). The seek tests drive the
//! player's clock BY HAND (`VideoPlayer::use_manual_clock`) and wait on the
//! DECODER (`wait_for_frame_at`), never on a wall-clock budget for the work,
//! so their result does not depend on how busy the machine is: under a
//! 96-thread CPU load the old versions, which gave the decoder 3 to 5 s of
//! wall time while the clock ran on, failed in 20 of 20 runs with nothing
//! wrong in the player. A decoder that stops, or goes round a loop, still
//! fails a wait rather than hanging the run (`wait_for_frame_at` says how).
//! The live playback test is the one that runs against the wall clock on
//! purpose, because the wall clock is the thing it checks; it runs until the
//! clip ends rather than for a fixed window, so a loaded machine makes it
//! slower, not red (see `real_time_floor` for what a count can and cannot
//! prove under load).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kira::sound::streaming::Decoder as _;
use kira::sound::PlaybackState;

use super::audio::OpusTrack;
use super::video::decode_video;
use super::{probe, take_due_frame, AudioAttach, MediaError, VideoFrame, VideoPlayer};
use humanity_core::test_clock::ManualClock;

const BAR: &str = "colour-bar-av1-opus.webm";
const UNSUPPORTED: &str = "unsupported-vp8-vorbis.webm";
/// The fixture's declared duration: ffmpeg pads the Opus stream to 2.008 s.
const BAR_DURATION_S: f64 = 2.008;
/// Frames in the fixture: 2 s at 30 fps.
const BAR_FRAMES: usize = 60;
/// One frame period of the fixture.
const FRAME_S: f64 = 1.0 / 30.0;
/// The bar's speed in the recipe (`overlay=x='mod(t*140,320)'`).
const BAR_SPEED_PX_PER_S: f64 = 140.0;
/// libopus look-ahead, as written in the fixture's OpusHead.
const PRE_SKIP: usize = 312;

/// The floor on how many of `frames_due` a real-time polling loop must
/// receive: half of them. Why half and not all: `poll()` hands out the
/// NEWEST due frame and drops the older due ones (the caller wants the
/// present, not a backlog), so every time the test thread is off the CPU
/// for longer than one frame period (33 ms, ten times its 3 ms sleep) a
/// frame is skipped BY DESIGN. Under machine load that is common: a run on
/// a busy desktop delivered 37 of 59 against a fixed threshold of 40 and
/// failed three times in a row while the same code passed alone. Half rate
/// means the loop was away no more than one frame in two on average, which
/// a loaded desktop still manages, while every defect this count exists to
/// catch delivers a handful at most: a decode thread that never wakes once
/// the four-frame queue fills (at most 4), frames dropped as a stale
/// generation (0 after the drop), a decoder that stalls on the caller. The
/// real-time proof is carried by the OTHER assertions in each live test
/// (the last frame reached the caller, the clock stopped at the declared
/// end, or the clip wrapped): this floor only has to tell "frames flow"
/// from "frames stopped", and half is far from both.
fn real_time_floor(frames_due: usize) -> usize {
    frames_due / 2
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT"))
        .join("tests")
        .join("fixtures")
        .join("media")
        .join(name)
}

#[test]
fn probe_reports_tracks_codecs_and_duration() {
    let info = probe(&fixture(BAR)).expect("probe");
    assert_eq!(info.track_count, 2);
    assert_eq!(info.video_codec, "V_AV1");
    assert_eq!(info.audio_codec.as_deref(), Some("A_OPUS"));
    assert_eq!((info.width, info.height), (320, 180));
    assert_eq!(info.sample_rate, 48_000);
    assert_eq!(info.channels, 2);
    assert_eq!(info.pre_skip as usize, PRE_SKIP);
    assert!(
        (info.duration_s - BAR_DURATION_S).abs() < 0.01,
        "duration {} s, expected {BAR_DURATION_S}",
        info.duration_s
    );
}

#[test]
fn refuses_unsupported_codec_naming_it() {
    // Our own decoder's refusal. On Windows the computer's own decoders may play a VP8 WebM (the
    // Web Media Extensions do), which is system_tests' business, not this test's.
    super::system_decoders_off_on_this_thread();
    let err = match VideoPlayer::open(fixture(UNSUPPORTED)) {
        Ok(_) => panic!("a VP8 file must be refused"),
        Err(e) => e,
    };
    // Since BUG-228 the refusal names the file in plain words (what it is), not the Matroska id:
    // the person reads "VP8 video", the log keeps `V_VP8`.
    match &err {
        MediaError::Unplayable { kind, .. } => {
            assert_eq!(kind.video.as_deref(), Some("VP8"));
            assert_eq!(kind.sound.as_deref(), Some("Vorbis"));
        }
        other => panic!("wrong error kind: {other:?}"),
    }
    let text = err.to_string();
    assert!(text.contains("WebM file with VP8 video"), "the message names the file and its codec: {text}");
}

/// Left edge of the red bar on the middle row, in pixels, or None.
fn bar_left_edge(f: &VideoFrame) -> Option<usize> {
    let row = (f.height / 2) as usize * f.width as usize * 4;
    (0..f.width as usize).find(|&x| {
        let p = &f.rgba[row + x * 4..row + x * 4 + 4];
        p[0] > 150 && p[1] < 90 && p[2] < 90
    })
}

/// rav1d's threads change how the work is split, never the picture: the
/// fixture decoded with rav1d's automatic thread count (the product's
/// setting) is byte-for-byte the frames one thread gives. A race in the
/// threaded path that touched a pixel would show here as a difference; the
/// printed hash (with --nocapture) also shows a change to vendor/rav1d left
/// the decoded pictures exactly as they were (BUG-093).
#[test]
fn threaded_decode_is_bit_identical_to_single_threaded() {
    let decode = |threads: i32| {
        let mut frames: Vec<Vec<u8>> = Vec::new();
        decode_video(&fixture(BAR), threads, |f| frames.push(f.rgba)).expect("decode");
        frames
    };
    let single = decode(1);
    let threaded = decode(0);
    assert_eq!(single.len(), BAR_FRAMES);
    assert_eq!(threaded.len(), single.len(), "the same frame count");
    for (i, (a, b)) in single.iter().zip(&threaded).enumerate() {
        assert!(a == b, "frame {i} differs between one thread and rav1d's automatic threads");
    }
    // FNV-1a over every frame, for comparing builds by eye.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in single.iter().flatten() {
        h = (h ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    println!("fixture decode hash: {h:016x}");
}
/// Stress for rav1d's threaded decode (BUG-093): six decoders at once, each
/// with rav1d's automatic thread count (the product's setting), decoding the
/// fixture 40 times over. rav1d 1.1.0 as published borrowed two columns more
/// than it reads at the frame's left edge in CDEF, which overlapped another
/// postfilter thread's line-buffer write; the debug build's DisjointMut check
/// then panicked a rav1d worker inside a non-unwinding function and ABORTED
/// the whole test process (STATUS_STACK_BUFFER_OVERRUN). A run of this test
/// that finishes at all is the pass. Ignored because it is a stress run, not a
/// unit check: run it in a debug build (the check is compiled out of release)
/// after any rav1d upgrade or a change to vendor/rav1d:
///   cargo test --features native --lib media::tests::rav1d_threaded_decode_stress -- --ignored
/// Rounds per decoder: HUMANITY_RAV1D_STRESS_ROUNDS (default 40).
#[test]
#[ignore = "stress run for rav1d threading (BUG-093); see its doc comment"]
fn rav1d_threaded_decode_stress() {
    let rounds: usize = std::env::var("HUMANITY_RAV1D_STRESS_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let decoders: Vec<_> = (0..6)
        .map(|_| {
            std::thread::spawn(move || {
                for _ in 0..rounds {
                    let n = decode_video(&fixture(BAR), 0, |_| {}).expect("decode");
                    assert_eq!(n, BAR_FRAMES, "every frame decoded");
                }
            })
        })
        .collect();
    for d in decoders {
        d.join().expect("a decoder thread panicked");
    }
}
#[test]
fn decodes_every_frame_in_order_at_the_right_size_with_the_bar_moving() {
    let mut frames = Vec::new();
    let n = decode_video(&fixture(BAR), 1, |f| frames.push(f)).expect("decode");
    assert_eq!(n, 60, "2 s at 30 fps");
    assert_eq!(frames.len(), 60);
    let mut last = -1.0;
    for (i, f) in frames.iter().enumerate() {
        assert_eq!((f.width, f.height), (320, 180));
        assert_eq!(f.rgba.len(), 320 * 180 * 4);
        assert!(f.pts_s > last, "pts must strictly increase: frame {i} pts {} after {last}", f.pts_s);
        last = f.pts_s;

        // The picture itself: the bar's left edge sits where the recipe put
        // it for this pts. A decoder that returned garbage, the wrong frame,
        // or a wrong colour matrix would fail here, not just a size check.
        let expected = (f.pts_s * BAR_SPEED_PX_PER_S).round() as i64;
        let left = bar_left_edge(f).unwrap_or_else(|| panic!("frame {i}: no red bar found")) as i64;
        assert!(
            (left - expected).abs() <= 3,
            "frame {i} at {} s: bar left edge {left}, expected {expected}",
            f.pts_s
        );
        // The field is neutral dark grey (0x202020): a wrong range or matrix
        // would tint it or lift it.
        let mid_row = (f.height / 2) as usize * f.width as usize * 4;
        let bg_x = (left as usize + 200) % 320;
        let bg = &f.rgba[mid_row + bg_x * 4..mid_row + bg_x * 4 + 4];
        assert!(
            bg[0] < 64 && bg[1] < 64 && bg[2] < 64 && (bg[0] as i32 - bg[2] as i32).abs() < 12,
            "frame {i}: background {bg:?} is not neutral dark grey"
        );
        assert_eq!(bg[3], 255, "opaque alpha");
        // Inside the bar it is red, not merely reddish.
        let in_bar = (left as usize + 20).min(319);
        let px = &f.rgba[mid_row + in_bar * 4..mid_row + in_bar * 4 + 4];
        assert!(px[0] > 200 && px[1] < 60 && px[2] < 60, "frame {i}: bar pixel {px:?} is not red");
    }
    assert!(frames[0].pts_s.abs() < 1e-9, "first frame at 0, got {}", frames[0].pts_s);
    assert!((last - 59.0 / 30.0).abs() < 0.01, "last frame at 1.967 s, got {last}");
}

#[test]
fn opus_sample_count_matches_duration_within_5_percent() {
    let info = probe(&fixture(BAR)).unwrap();
    let (pcm, channels, rate) = OpusTrack::decode_all_pcm(&fixture(BAR), &info).expect("opus");
    assert_eq!((channels, rate), (2, 48_000));
    let expected = info.duration_s * rate as f64 * channels as f64;
    let ratio = pcm.len() as f64 / expected;
    assert!(
        (ratio - 1.0).abs() < 0.05,
        "{} interleaved samples vs {expected:.0} expected (ratio {ratio:.3})",
        pcm.len()
    );
    // A 440 Hz tone, not silence and not clipping.
    let rms = (pcm.iter().map(|s| (*s as f64) * (*s as f64)).sum::<f64>() / pcm.len() as f64).sqrt();
    assert!(rms > 0.02 && rms < 0.9, "rms {rms:.3}");
    // `-ac 2` duplicated a mono source, so left and right must match.
    let diff = pcm.chunks_exact(2).map(|p| (p[0] - p[1]).abs() as f64).sum::<f64>() / (pcm.len() / 2) as f64;
    assert!(diff < 1e-3, "channels should carry the same signal, mean |L-R| {diff}");
}

#[test]
fn opus_track_feeds_kira_in_order_and_rewinds_sample_exactly() {
    let info = probe(&fixture(BAR)).unwrap();
    let mut track = OpusTrack::open(&fixture(BAR), &info).unwrap();
    assert_eq!(track.sample_rate(), 48_000);
    let expected_frames = (info.duration_s * 48_000.0).floor() as usize - PRE_SKIP;
    assert_eq!(track.num_frames(), expected_frames);

    let first = track.decode().unwrap();
    assert_eq!(first.len(), 960 - PRE_SKIP, "first 20 ms packet minus the pre-skip");
    let mut total = first.len();
    let mut chunks = 1;
    while total < track.num_frames() {
        let chunk = track.decode().unwrap();
        assert!(!chunk.is_empty(), "kira's scheduler must always get frames back");
        total += chunk.len();
        chunks += 1;
    }
    assert!(chunks >= 100, "one chunk per 20 ms packet, got {chunks}");

    // Rewind: index 0 reached exactly, and the samples after it are the
    // same as the first pass (a fresh decoder state, not a mid-stream one).
    assert_eq!(track.seek(0).unwrap(), 0);
    let again = track.decode().unwrap();
    assert_eq!(again.len(), first.len());
    assert!(
        again.iter().zip(&first).all(|(a, b)| a.left == b.left && a.right == b.right),
        "a rewind must reproduce the first chunk sample for sample"
    );

    // Seeking into the stream lands on a packet boundary at or before the
    // target and keeps the straddling packet for the next decode().
    let reached = track.seek(10_000).unwrap();
    assert_eq!(reached, (960 - PRE_SKIP) + 960 * 9, "packet-aligned index at or before 10000");
    let next = track.decode().unwrap();
    assert_eq!(next.len(), 960);
}

#[test]
fn take_due_frame_never_hands_out_a_frame_ahead_of_the_clock() {
    let frame = |pts: f64| VideoFrame { rgba: Vec::new(), width: 0, height: 0, pts_s: pts };
    let mut q: VecDeque<VideoFrame> = [0.0, 0.1, 0.2, 0.3].into_iter().map(frame).collect();
    assert!(take_due_frame(&mut q, -0.01).is_none(), "nothing is due before the first pts");
    assert_eq!(q.len(), 4);
    // At 0.25 the newest at-or-before frame is 0.2; 0.0 and 0.1 are dropped
    // as stale; 0.3 stays because it is ahead of the clock.
    assert_eq!(take_due_frame(&mut q, 0.25).map(|f| f.pts_s), Some(0.2));
    assert_eq!(q.len(), 1);
    assert!(take_due_frame(&mut q, 0.25).is_none(), "already delivered");
    assert!(take_due_frame(&mut q, 0.2999).is_none(), "0.3 is ahead of the clock");
    assert_eq!(take_due_frame(&mut q, 0.3).map(|f| f.pts_s), Some(0.3));
    assert!(q.is_empty());
}

/// How long the decoder may go without producing a single picture before a
/// waiting test calls it stopped (BUG-152). A guard against a hang, NOT a
/// budget for the work: how long decoding takes is the machine's business. A
/// busy machine decodes slowly but steadily (a picture every few tens of
/// milliseconds even under a 96-thread CPU load); only a decoder that has
/// stopped goes this long without one.
const DECODER_STALL: Duration = Duration::from_secs(30);

/// The most pictures one wait watches the decoder produce before it calls the
/// decoder stuck in a loop: twice the fixture's 60 frames. No correct route to
/// a frame of the fixture decodes more than the clip once from its first frame
/// (a fast start that finds no keyframe decodes nothing: it only scans packets
/// before falling back to the top), plus a picture or so the pass a seek
/// replaced finishes before it notices. Measured 2026-10-05: the longest wait
/// in these tests, the fallback seek to 1.5 s, watched 46 pictures, the seek to
/// 1.4 s 44, the paused seek 38, every other wait 13 or fewer.
///
/// Why a cap at all (the 2026-10-05 review of BUG-152): the stall check above
/// counts ANY picture as work, so a decoder going round a loop (a pass that
/// restarts itself with no new seek, decoding up to the awaited frame and never
/// queueing it) reset it for ever, and with no other limit the wait hung the
/// whole test run. Reproduced with a restart injected at the moment the frame
/// would be queued: the seek test ran on until something outside stopped it.
/// With the cap, the same fault (every pass of a seek past 0 restarting there)
/// failed `a_seek_lands_where_it_was_asked_and_the_picture_agrees` in 3.7 s,
/// after 121 pictures, and each other seek test in 5 to 8 s (2026-10-05).
const WAIT_PICTURE_CAP: u64 = 2 * BAR_FRAMES as u64;

/// The absolute backstop: one wait never runs longer than this, whatever the
/// decoder does. The stall check and the picture cap catch a decoder that has
/// stopped and one going round a loop; this catches whatever slips past both
/// (a decoder crawling at one picture every 29 s would pass the stall check
/// for an hour before reaching the cap). Two minutes is about five times the
/// 24 s the whole set of seek tests took per run under a 96-thread CPU load
/// with two test processes at once (BUG-152), so it is no budget for the work.
const WAIT_BACKSTOP: Duration = Duration::from_secs(120);

/// Poll until the player hands out a frame at or after `at_least`, and return
/// it. Earlier frames are skipped.
///
/// This waits on the DECODER, never on a wall-clock budget for the work
/// (BUG-152). These waits used to give the decoder a fixed 3 or 5 s; with
/// other builds running it needed longer to decode its way to a seek target,
/// and the seek tests failed with nothing wrong in the player. Now the wait
/// ends one of six ways, and only the first passes: the frame arrives; the
/// decoder finishes its pass without it; the decode thread exits; the decoder
/// produces no picture for `DECODER_STALL` (stopped); it produces more than
/// `WAIT_PICTURE_CAP` pictures during the wait without the frame (a loop); or
/// the wait passes `WAIT_BACKSTOP`. Every way but the first fails the test
/// with a message saying which, so no decoder fault can hang the run.
fn wait_for_frame_at(player: &mut VideoPlayer, at_least: f64) -> VideoFrame {
    let awaited = if at_least == f64::NEG_INFINITY {
        "the next frame".to_string()
    } else {
        format!("a frame at or after {at_least} s")
    };
    let alive = player.decode_thread_alive_flag();
    let started = Instant::now();
    let pictures_before = player.pictures_decoded();
    let mut pictures = pictures_before;
    let mut last_progress = started;
    loop {
        if let Some(f) = player.poll() {
            if f.pts_s >= at_least {
                return f;
            }
        }
        if player.decoder_finished() {
            panic!(
                "the decoder finished its pass without handing out {awaited} (decode error: {:?})",
                player.take_error()
            );
        }
        assert!(alive.load(Ordering::SeqCst), "the decode thread exited before {awaited} arrived");
        let now = player.pictures_decoded();
        if now != pictures {
            pictures = now;
            last_progress = Instant::now();
        }
        let watched = pictures - pictures_before;
        assert!(
            watched <= WAIT_PICTURE_CAP,
            "the decoder produced {watched} pictures in {:.1} s of this wait, more than twice the fixture's {BAR_FRAMES} \
             frames, without handing out {awaited}: it is going round a loop (no correct route to a frame decodes the \
             clip more than once; seeks that fell back to the top so far: {})",
            started.elapsed().as_secs_f64(),
            player.seek_fallbacks()
        );
        assert!(
            last_progress.elapsed() < DECODER_STALL,
            "no picture decoded for {} s while {awaited} was awaited ({watched} during this wait; decoder ahead of the \
             clock: {}): the decoder has stopped, or it is waiting on a clock the test never moved",
            DECODER_STALL.as_secs(),
            player.decoder_past_clock()
        );
        assert!(
            started.elapsed() < WAIT_BACKSTOP,
            "{awaited} was awaited for {} s, the absolute backstop, with the decoder neither stopped nor past the picture \
             cap ({watched} pictures during this wait)",
            WAIT_BACKSTOP.as_secs()
        );
        std::thread::sleep(Duration::from_millis(3));
    }
}

/// The next frame the player hands out, whatever its time (see
/// `wait_for_frame_at`: no wall-clock budget).
fn wait_for_frame(player: &mut VideoPlayer) -> VideoFrame {
    wait_for_frame_at(player, f64::NEG_INFINITY)
}

/// A player on the colour-bar fixture whose clock moves only when `time` is
/// advanced (BUG-152). Paused at 0, like any newly opened player.
fn player_on_manual_clock(time: &std::sync::Arc<ManualClock>) -> VideoPlayer {
    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    player.use_manual_clock(time);
    player
}

/// Where a seek landed, judged exactly: the first frame the player hands out
/// after a seek is `frame_s`, the first frame at or after the target. For most
/// targets here that is the target itself, a frame time of the fixture (1.4 s
/// is frame 42); a target between two frames lands on the next one (1.21 s on
/// frame 37, 1.2333 s), because the decoder keeps nothing older than the
/// target. The clock stands still at the target while the decoder works (a
/// manual clock, or a paused one), so any other first frame is a real defect.
/// The bound this replaced, "within 0.35 s after the target", was slack for a
/// wall clock that ran on while the decoder worked (BUG-152).
fn assert_landed_on(f: &VideoFrame, frame_s: f64, what: &str) {
    assert!(
        (f.pts_s - frame_s).abs() < FRAME_S / 2.0,
        "{what}: the first frame handed out after the seek is at {} s, not the frame at {frame_s:.4} s",
        f.pts_s
    );
}

/// WHAT THE PLAYER HANDS OUT HAS PASSED THE FLASH LIMIT: while two flashes count on the screen already, a film's bright first
/// picture comes darker; and as it is once it may, though the film is paused and no other picture follows.
/// Seen red 2026-12-23 with the player passing it by: "[255, 255, 255, 255]".
#[test]
fn a_picture_that_would_flash_waits_in_the_player() {
    use crate::renderer::flash_guard::may_flash;
    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    let started = Instant::now();
    // The clip begins dark: its first picture is made white where it waits.
    let own = loop {
        if let Some(f) = player.shared.queue.lock().unwrap().frames.front_mut() {
            f.rgba.fill(255);
            break f.rgba.clone();
        }
        assert!(started.elapsed() < WAIT_BACKSTOP, "no picture came");
        std::thread::sleep(Duration::from_millis(3));
    };
    let next = |player: &mut VideoPlayer, others: bool| loop {
        while others && may_flash(false) {}
        if let Some(f) = player.poll() {
            break f;
        }
        assert!(started.elapsed() < WAIT_BACKSTOP, "no picture came");
        std::thread::sleep(Duration::from_millis(3));
    };
    let first = next(&mut player, true);
    assert!(player.waits_to_come_up() && first.rgba[0] < 100, "{:?}", &first.rgba[..4]);
    let again = next(&mut player, false);
    assert!(again.rgba == own && !player.waits_to_come_up(), "{:?}", &again.rgba[..4]);
    assert_eq!((first.pts_s, again.pts_s), (0.0, 0.0));
}

#[test]
fn live_playback_delivers_frames_in_order_and_never_ahead_of_the_clock() {
    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    assert!(!player.is_playing());
    assert_eq!(player.position_s(), 0.0);
    assert!((player.duration_s() - BAR_DURATION_S).abs() < 0.01);

    // Paused at 0: exactly one frame (pts 0) is ever due, however long we wait.
    let first = wait_for_frame(&mut player);
    assert_eq!(first.pts_s, 0.0, "frame 0 is due at position 0");
    std::thread::sleep(Duration::from_millis(100));
    assert!(player.poll().is_none(), "paused clock: nothing new is due");

    // `start` is taken BEFORE play() so the wall reading below can never
    // be behind the clock's own anchor.
    let start = Instant::now();
    player.play();
    let mut last_pts = first.pts_s;
    let mut delivered = 0;
    // The loop's own cadence, so a failure message can say whether the
    // machine or the player was late: the longest gap between two polls.
    let mut polls = 0u32;
    let mut last_poll = Instant::now();
    let mut longest_gap = Duration::ZERO;
    // Run until the clock STOPS at the declared end, which the player only
    // does once the decoder has delivered its last frame, with a deadline
    // far beyond real time so a loaded machine finishes late instead of
    // failing early. A fixed 2.6 s window used to sit here; with the rest
    // of the suite sharing the machine a debug-build decoder ran at about
    // 15 fps and the window closed with the last frame at 1.233 s, which is
    // no defect of the player (the clock is the master, frames follow it,
    // and a slower decoder means dropped frames, not a wrong result).
    let deadline = start + Duration::from_secs(15);
    while player.is_playing() {
        assert!(
            Instant::now() < deadline,
            "the clip did not finish within 15 s: {delivered} frames delivered, last pts {last_pts}"
        );
        let now = Instant::now();
        longest_gap = longest_gap.max(now - last_poll);
        last_poll = now;
        polls += 1;
        if let Some(f) = player.poll() {
            let clock = player.position_s();
            // The two properties that hold on EVERY delivered frame whatever
            // the machine is doing: never ahead of the clock, never out of
            // order. These are the gate; the count below is only a floor.
            assert!(f.pts_s <= clock + 1e-9, "frame at {} s handed out when the clock read {clock} s", f.pts_s);
            assert!(f.pts_s > last_pts, "out of order: {} after {last_pts}", f.pts_s);
            last_pts = f.pts_s;
            delivered += 1;
        }
        // The REAL-TIME proof, on the clock and not on the decoder: the
        // position tracks the wall whatever the machine is doing. The
        // position is read FIRST and the wall second, so a preemption
        // between the two reads can only make the wall larger; the clock
        // may therefore never read ahead of the wall, and it may lag it by
        // no more than a preemption's worth (0.3 s is generous; a clock
        // running at half speed would be a second behind by the end).
        let pos = player.position_s();
        let wall = start.elapsed().as_secs_f64().min(player.duration_s());
        assert!(pos <= wall + 1e-3, "the clock ran ahead of the wall: {pos} s at {wall} s");
        assert!(wall - pos < 0.3, "the clock fell behind the wall: {pos} s at {wall} s");
        std::thread::sleep(Duration::from_millis(3));
    }
    let elapsed = start.elapsed().as_secs_f64();
    assert!(
        elapsed >= BAR_DURATION_S - 0.05,
        "a wall-driven clock cannot reach the end early: finished after {elapsed:.3} s"
    );
    let floor = real_time_floor(BAR_FRAMES - 1);
    assert!(
        delivered >= floor,
        "frames stopped flowing: {delivered} of {} delivered (floor {floor}; the loop polled {polls} times over \
         {elapsed:.2} s, longest gap between polls {:.1} ms)",
        BAR_FRAMES - 1,
        longest_gap.as_secs_f64() * 1e3
    );
    println!("live playback: {delivered} of 59 frames, finished after {elapsed:.3} s, longest poll gap {:.1} ms", longest_gap.as_secs_f64() * 1e3);
    // WebM stores pts in millisecond ticks, so frame 59 sits at 1.967 s, not 59/30.
    assert!((last_pts - 59.0 / 30.0).abs() < 0.002, "the last frame reached the caller, last pts {last_pts}");
    assert!(player.at_end(), "position {} of {}", player.position_s(), player.duration_s());
    assert!(!player.is_playing(), "the clock stops at the declared end");
    assert!((player.position_s() - BAR_DURATION_S).abs() < 0.01);
    assert!(player.take_error().is_none());
}

#[test]
fn seek_to_start_rewinds_and_replays() {
    // The clock moves only when told (BUG-152): the old version gave the
    // decoder 3 s of wall time to play past 0.4 s, which a busy machine
    // could not always do.
    let time = ManualClock::new();
    let mut player = player_on_manual_clock(&time);
    player.play();
    // Play past 0.4 s: move the clock there, then let the decoder catch up.
    time.advance(Duration::from_millis(450));
    let reached = wait_for_frame_at(&mut player, 0.4);
    assert!(reached.pts_s <= player.position_s(), "got past 0.4 s without running ahead of the clock: {} at {}", reached.pts_s, player.position_s());

    player.seek_to_start();
    assert!(player.is_playing(), "a seek keeps the play state");
    assert_eq!(player.position_s(), 0.0, "the clock is back at zero");
    let after = wait_for_frame(&mut player);
    assert_landed_on(&after, 0.0, "a rewind");
    assert!(player.take_error().is_none());
}

#[test]
fn drop_joins_the_decode_thread() {
    let player = VideoPlayer::open_with_threads(fixture(BAR), 1).unwrap();
    let alive = player.decode_thread_alive_flag();
    std::thread::sleep(Duration::from_millis(100));
    assert!(alive.load(Ordering::SeqCst), "the decode thread runs (parked on a full queue) while the player lives");
    drop(player);
    assert!(
        !alive.load(Ordering::SeqCst),
        "Drop must join the decode thread; a leaked thread would still be alive here"
    );
}

/// The kira hookup end to end, on a machine with an audio device: attach the
/// Opus track, play muted, and check that the AUDIO-LED clock advances in
/// real time, frames still never run ahead of it, pause holds it, and a
/// rewind restarts both. Ignored because CI has no audio device; run it by
/// hand after touching attach_audio / sync_clock_to_audio / play_stream.
#[test]
#[ignore = "needs an audio output device; run: cargo test --features native --lib media::tests::audio_led -- --ignored --nocapture"]
fn audio_led_clock_follows_kira_when_a_device_exists() {
    let mut audio = match humanity_core::audio::AudioManager::try_new() {
        Ok(a) => a,
        Err(e) => {
            println!("skipped: no audio device ({e})");
            return;
        }
    };
    // Muted: this is about timing, not the speakers. kira's transport still
    // advances position() at zero amplitude.
    audio.set_master_volume(0.0);

    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    player.attach_audio(&mut audio).expect("attach the Opus track to kira");
    assert!(player.has_audio());

    // Attached while paused: the clock must not move.
    std::thread::sleep(Duration::from_millis(200));
    assert!(player.position_s() < 0.01, "paused with audio attached, position {}", player.position_s());

    player.play();
    let start = Instant::now();
    let mut delivered = 0;
    let mut last_pts = -1.0;
    while start.elapsed() < Duration::from_millis(1500) {
        if let Some(f) = player.poll() {
            let clock = player.position_s();
            assert!(f.pts_s <= clock + 1e-9, "frame at {} s ahead of the audio-led clock {clock}", f.pts_s);
            assert!(f.pts_s > last_pts, "out of order: {} after {last_pts}", f.pts_s);
            last_pts = f.pts_s;
            delivered += 1;
        }
        std::thread::sleep(Duration::from_millis(3));
    }
    let pos = player.position_s();
    assert!((pos - 1.5).abs() < 0.25, "the audio-led clock should sit near 1.5 s after 1.5 s of play, got {pos}");
    assert!(delivered >= 30, "frames should keep flowing under the audio clock, got {delivered}");

    player.pause();
    let held = player.position_s();
    std::thread::sleep(Duration::from_millis(200));
    assert!((player.position_s() - held).abs() < 1e-9, "a paused clock holds still");

    player.seek_to_start();
    assert!(player.position_s() < 0.05, "rewound, got {}", player.position_s());
    player.play();
    let f = wait_for_frame(&mut player);
    assert!(f.pts_s < 0.3, "first frame after rewind at {}", f.pts_s);
    std::thread::sleep(Duration::from_millis(300));
    let after = player.position_s();
    assert!(after > 0.2 && after < 0.8, "the clock runs again after the rewind, got {after}");
    println!("audio-led: {delivered} frames in 1.5 s, clock {pos:.3} s, after rewind {after:.3} s");
}

/// The LOOPING attach (`AudioAttach { looping: true }`, the `loop_region`
/// branch), on a machine with an audio device. This is the path every
/// in-world video screen takes, and until this test nothing executed it:
/// the device test above goes through the one-shot attach.
///
/// Phase A lets the stream run off its end with NO help from the caller and
/// proves what the loop region is for: kira's own position wraps back toward
/// zero and the sound is still `Playing` afterwards. Phase B then drives the
/// clip the way the screen provider does (rewind the picture when the clock
/// reaches the declared end) through a second full pass, so the run goes
/// past `duration_s` at least twice, and the sound is still `Playing` at the
/// end with no error raised. Phase C is the control that proves the test
/// can tell the difference: the same clip attached WITHOUT looping reads a
/// state other than `Playing` once it has run off its end.
///
/// Runs in a debug or a release build. (It used to say release only: rav1d's
/// debug-only `DisjointMut` check could abort a debug run with several
/// decoders going. That was a real over-wide borrow in rav1d's CDEF, fixed in
/// vendor/rav1d, BUG-093.)
#[test]
#[ignore = "needs an audio output device; run: cargo test --features native --lib -- --ignored --nocapture media::tests::looping_audio"]
fn looping_audio_keeps_playing_past_the_end_when_a_device_exists() {
    let mut audio = match humanity_core::audio::AudioManager::try_new() {
        Ok(a) => a,
        Err(e) => {
            println!("skipped: no audio device ({e})");
            return;
        }
    };
    // Muted at the master AND at the attach: this is about the transport,
    // not the speakers.
    audio.set_master_volume(0.0);

    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    player
        .attach_audio_with(&mut audio, AudioAttach { looping: true, volume: 0.0, panning: 0.5 })
        .expect("attach the Opus track looping");
    assert!(player.has_audio());
    // kira applies the pause on its audio thread; give it a moment, then
    // the sound must be paused (nothing leaks out before the first play).
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(player.audio_state(), Some(PlaybackState::Paused), "attached while the player is paused");
    let dur = player.duration_s();

    // Phase A: run past the end on the stream's own; watch kira's position.
    player.play();
    let start = Instant::now();
    let mut prev_audio = 0.0;
    let mut audio_wraps = 0;
    let mut max_audio = 0.0f64;
    let mut frames_a = 0;
    while start.elapsed().as_secs_f64() < dur + 0.4 {
        if player.poll().is_some() {
            frames_a += 1;
        }
        let ap = player.audio_position_s().expect("a sound is attached");
        // A drop of more than half a second is a wrap, not jitter (kira
        // applies commands asynchronously, so tiny backward steps happen).
        if ap < prev_audio - 0.5 {
            audio_wraps += 1;
        }
        prev_audio = ap;
        max_audio = max_audio.max(ap);
        std::thread::sleep(Duration::from_millis(3));
    }
    let state_a = player.audio_state();
    assert!(player.at_end(), "the picture clock reached the declared end, position {}", player.position_s());
    assert!(
        audio_wraps >= 1,
        "kira's position never dropped back: the loop region did not wrap (max position {max_audio:.3} s of {dur} s)"
    );
    assert_eq!(state_a, Some(PlaybackState::Playing), "a looping stream must never finish; it read {state_a:?}");
    assert!(frames_a >= real_time_floor(BAR_FRAMES), "frames flowed during the first pass, got {frames_a}");
    assert!(player.take_error().is_none());

    // Phase B: the provider's loop rule, a second full pass.
    let mut picture_loops = 0;
    let mut frames_b = 0;
    let mut last_pts = -1.0;
    let mut second_pass_frames = 0;
    let start_b = Instant::now();
    while start_b.elapsed().as_secs_f64() < dur + 0.4 {
        if player.at_end() {
            player.seek_to_start();
            player.play();
            picture_loops += 1;
            last_pts = -1.0;
        }
        if let Some(f) = player.poll() {
            assert!(f.pts_s <= player.position_s() + 1e-9, "frame {} ahead of the clock", f.pts_s);
            assert!(f.pts_s > last_pts, "out of order after a wrap: {} after {last_pts}", f.pts_s);
            last_pts = f.pts_s;
            frames_b += 1;
            if picture_loops >= 1 {
                second_pass_frames += 1;
            }
        }
        assert_eq!(player.audio_state(), Some(PlaybackState::Playing), "the sound must stay attached and playing through a rewind");
        std::thread::sleep(Duration::from_millis(3));
    }
    assert!(picture_loops >= 1, "the picture wrapped at least once in phase B");
    assert!(
        second_pass_frames >= real_time_floor(BAR_FRAMES),
        "frames must keep flowing after the wrap, got {second_pass_frames}"
    );
    assert_eq!(player.audio_state(), Some(PlaybackState::Playing));
    assert!(player.take_error().is_none(), "no decode or audio error across two passes");
    let total_s = start.elapsed().as_secs_f64();
    assert!(total_s > 2.0 * dur, "the run must go past the duration twice, ran {total_s:.2} s");

    // Phase C: the control. Without the loop region the same stream is done
    // once it runs off its end, and the test would say so.
    let mut oneshot = VideoPlayer::open_with_threads(fixture(BAR), 1).expect("open");
    oneshot
        .attach_audio_with(&mut audio, AudioAttach { looping: false, volume: 0.0, panning: 0.5 })
        .expect("attach one-shot");
    oneshot.play();
    let start_c = Instant::now();
    while start_c.elapsed().as_secs_f64() < dur + 0.4 {
        let _ = oneshot.poll();
        std::thread::sleep(Duration::from_millis(3));
    }
    let state_c = oneshot.audio_state();
    assert_ne!(state_c, Some(PlaybackState::Playing), "a one-shot stream past its end is no longer playing (control)");

    println!(
        "looping audio: phase A {frames_a} frames, {audio_wraps} audio wrap(s), max kira position {max_audio:.3} s of {dur} s, state {state_a:?}; \
         phase B {frames_b} frames, {picture_loops} picture loop(s), {second_pass_frames} after the wrap; \
         total {total_s:.2} s; control one-shot state after its end {state_c:?}"
    );
}

/// Measured, not guessed: frames per second of the full pipeline (demux,
/// AV1 decode, RGBA conversion) on this machine. Set
/// HUMANITY_MEDIA_BENCH_FILE to a larger AV1 WebM (a 1080p one, say) to
/// measure that instead of the 320x180 fixture. Numbers and method are
/// recorded in docs/design/media-player.md.
#[test]
#[ignore = "release-mode benchmark; run: cargo test --release --features native --lib media::tests::bench -- --ignored --nocapture"]
fn bench_decode_fps() {
    let path = std::env::var_os("HUMANITY_MEDIA_BENCH_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| fixture(BAR));
    let info = probe(&path).expect("probe");
    println!(
        "bench file: {} ({}x{}, {:.2} s, {} logical processors)",
        path.display(),
        info.width,
        info.height,
        info.duration_s,
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0)
    );
    for threads in [1, 0] {
        let t0 = Instant::now();
        let mut pixels = 0u64;
        let n = decode_video(&path, threads, |f| pixels += (f.width * f.height) as u64).expect("decode");
        let s = t0.elapsed().as_secs_f64();
        let label = if threads == 0 { "auto threads".to_string() } else { format!("{threads} thread") };
        println!(
            "{label}: {n} frames in {s:.3} s = {:.1} fps ({:.1} Mpx/s), RGBA conversion included",
            n as f64 / s,
            pixels as f64 / s / 1e6
        );
    }
}

/// The picture agrees with the time it claims: the bar's left edge is where
/// the fixture's recipe puts it at that pts. This is the assertion that makes
/// a seek test mean something, because a player that reported a new clock
/// while still showing the old picture would pass a pts-only check.
fn assert_picture_matches_pts(f: &VideoFrame, what: &str) {
    let expected = (f.pts_s * BAR_SPEED_PX_PER_S).round() as i64;
    let left = bar_left_edge(f).unwrap_or_else(|| panic!("{what}: no red bar in the frame")) as i64;
    assert!(
        (left - expected).abs() <= 3,
        "{what}: at {} s the bar's left edge is {left}, but the recipe puts it at {expected}",
        f.pts_s
    );
}

#[test]
fn a_seek_lands_where_it_was_asked_and_the_picture_agrees() {
    // On a clock the test moves by hand (BUG-152): it stands at the target
    // while the decoder works its way there, however long that takes.
    let time = ManualClock::new();
    let mut player = player_on_manual_clock(&time);
    player.play();
    assert_eq!(wait_for_frame(&mut player).pts_s, 0.0, "playback starts at the first frame");

    player.seek_to(1.4);
    assert!(player.is_playing(), "a seek keeps the play state");
    assert_eq!(player.position_s(), 1.4, "the clock is at the target");

    let f = wait_for_frame(&mut player);
    assert_landed_on(&f, 1.4, "a seek to 1.4 s");
    assert_picture_matches_pts(&f, "after seeking to 1.4 s");
    assert!(player.take_error().is_none());
}

#[test]
fn seeking_while_paused_shows_the_frame_it_landed_on() {
    // A paused clock never advances, so a frame AHEAD of it never becomes
    // "due": straight after a seek the player has to hand out the first frame
    // of the new position anyway (`show_next_frame`), or the screen keeps the
    // old picture and the seek looks broken.
    //
    // So the target falls BETWEEN two frames: 1.21 s, after frame 36 (1.2 s)
    // and before frame 37 (1.2333 s). The decoder keeps nothing older than the
    // target, so the first frame it queues is 1.2333 s, ahead of the paused
    // clock, and only `show_next_frame` can hand it out. (This test used to
    // seek to 1.2 s, a frame time, which made that frame due at once: it then
    // passed with `show_next_frame` taken out, the 2026-10-05 review.) Seen
    // red 2026-10-05 with that arm of `poll` disabled: the player handed out
    // nothing and the wait failed after 30 s with "no picture decoded for 30 s
    // while the next frame was awaited (...; decoder ahead of the clock:
    // true)". A seek between two frames lands on the next one, here 1.2333 s,
    // not 1.2 s (the frame a player would show at 1.21 s is thrown away).
    //
    // This one keeps the WALL clock on purpose: a paused clock must stand still
    // against real time, and only the wall clock can show it does. What used to
    // make it fail on a busy machine was the 5 s it gave the decoder to get
    // there (BUG-152); `wait_for_frame` waits on the decoder instead.
    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).unwrap();
    player.seek_to(1.21);
    assert!(!player.is_playing(), "still paused");

    let f = wait_for_frame(&mut player);
    assert_landed_on(&f, 37.0 * FRAME_S, "a paused seek to 1.21 s, between two frames");
    assert_picture_matches_pts(&f, "paused at 1.21 s");
    assert_eq!(player.position_s(), 1.21, "a paused clock stood still while the decoder worked");
}

#[test]
fn a_short_preroll_repositions_the_demuxer_and_starts_at_the_keyframe() {
    // The fixture carries keyframes at 0.0 s and 1.0 s. With the preroll cut to
    // 0.3 s a seek to 1.1 rewinds to 0.8, which is PAST the last keyframe, so
    // this is the path where the demuxer really moves and the pass then skips
    // packets until the 1.0 s keyframe. With the default 12 s preroll the
    // rewind would clamp to zero and this path would never run at all.
    // On a clock the test moves by hand (BUG-152), as above.
    let time = ManualClock::new();
    let mut player = player_on_manual_clock(&time);
    player.set_seek_preroll_s(0.3);
    player.play();
    player.seek_to(1.1);
    assert_eq!(player.position_s(), 1.1, "the clock moved to the target");

    let f = wait_for_frame(&mut player);
    assert_landed_on(&f, 1.1, "a fast seek to 1.1 s");
    assert_picture_matches_pts(&f, "fast seek to 1.1 s");
    assert!(player.take_error().is_none(), "the decoder was not handed a mid-GOP packet");
    // The distinguishing assertion: this really repositioned. Without it the
    // test would pass just as happily on a player that ignored the seek and
    // re-read the clip from the top, because a two-second fixture reaches 1.1 s
    // either way.
    assert_eq!(player.seek_fallbacks(), 0, "the demuxer reposition worked; no pass fell back");
}

#[test]
fn a_seek_with_no_keyframe_in_the_window_still_arrives() {
    // Same short preroll, but a target with NO keyframe between the rewind
    // point and the end of the clip: 1.5 rewinds to 1.2, and the last keyframe
    // is at 1.0. The pass must notice, give up on the fast start and decode
    // from the top rather than showing nothing or erroring.
    // On a clock the test moves by hand (BUG-152), as above.
    let time = ManualClock::new();
    let mut player = player_on_manual_clock(&time);
    player.set_seek_preroll_s(0.3);
    player.play();
    player.seek_to(1.5);
    assert_eq!(player.position_s(), 1.5, "the clock moved to the target");

    // The retry from the top still starts SHOWING at the target. Seen red
    // 2026-10-05 before BUG-158 was fixed, when the retry queued every frame
    // from the clip's first: "a fallback seek to 1.5 s: the first frame handed
    // out after the seek is at 0 s, not the frame at 1.5 s" (3 of 3 runs).
    let f = wait_for_frame(&mut player);
    assert_landed_on(&f, 1.5, "a fallback seek to 1.5 s");
    assert_picture_matches_pts(&f, "fallback seek to 1.5 s");
    assert!(player.take_error().is_none());
    assert!(player.seek_fallbacks() >= 1, "this is the fallback path, and it must be the one that ran");
}

/// A decoder going round a loop FAILS the wait instead of hanging the test run
/// (the 2026-10-05 review of BUG-152). The decoder is broken on purpose: every
/// pass that is about to queue a frame restarts itself with no new seek, so it
/// decodes its way to 1.4 s, throws the frame away and starts again, for ever.
/// Before `WAIT_PICTURE_CAP` that kept the wait's stall check happy (pictures
/// kept coming) and the run hung; the wait must now stop it, and say why.
/// Without the cap this fails too, at `WAIT_BACKSTOP` (two minutes, 3,635
/// pictures in), with the backstop's message instead of this one: seen
/// 2026-10-05.
#[test]
#[should_panic(expected = "it is going round a loop")]
fn a_decoder_going_round_a_loop_fails_the_wait_instead_of_hanging_the_run() {
    let time = ManualClock::new();
    let mut player = player_on_manual_clock(&time);
    player.play();
    assert_eq!(wait_for_frame(&mut player).pts_s, 0.0, "playback starts at the first frame");
    player.inject_restart_instead_of_queueing();
    player.seek_to(1.4);
    let f = wait_for_frame(&mut player);
    panic!("a decoder that never queues a frame handed one out, at {} s", f.pts_s);
}

#[test]
fn a_seek_outside_the_clip_is_clamped_to_it() {
    let mut player = VideoPlayer::open_with_threads(fixture(BAR), 1).unwrap();
    player.seek_to(-5.0);
    assert_eq!(player.position_s(), 0.0, "before the start is the start");

    player.seek_to(9999.0);
    assert!(
        (player.position_s() - BAR_DURATION_S).abs() < 0.01,
        "past the end is the end, got {}",
        player.position_s()
    );
    assert!(player.at_end(), "and the clip reads as finished there");
}

// ---------------------------------------------------------------------------
// AV1 in an MP4 (BUG-228, 2026-11-03): the fixtures are described in mp4_tests.rs
// ---------------------------------------------------------------------------

const AV1_OPUS: &str = "sliding-bar-av1-opus.mp4";
const AV1_AAC: &str = "sliding-bar-av1-aac.mp4";

/// The MP4 fixtures' bar: 20 px wide, sliding right at 100 px/s (`overlay=x='mod(t*100,160)'`).
const MP4_BAR_SPEED_PX_PER_S: f64 = 100.0;

/// AN AV1 MP4 PLAYS THROUGH OUR OWN DECODER, the operator's file in miniature: `probe` takes it as
/// ours (no Windows, no ffmpeg), and every one of its 30 pictures decodes, in order, at its size,
/// with the bar where the recipe put it for that picture's time. Seen red 2026-11-03 with the probe
/// before the fix planted back: "probe: Demux(\"unexpected element found. Expected: Ebml Found:
/// Unknown\")", the Matroska reader's words the operator was shown (the seek test below failed the
/// same way at "open").
#[test]
fn an_av1_mp4_plays_through_our_own_decoder() {
    super::system_decoders_off_on_this_thread(); // ours, not Windows's
    let info = probe(&fixture(AV1_OPUS)).expect("probe");
    assert!(info.mp4 && !info.system, "our own decoder, from the MP4: {info:?}");
    assert_eq!((info.video_codec.as_str(), info.audio_codec.as_deref()), ("AV1", Some("Opus")));
    assert_eq!((info.width, info.height, info.channels, info.sample_rate), (160, 90, 2, 48_000));
    assert_eq!(info.pre_skip, 312, "the priming the edit list cuts");
    let mut frames = Vec::new();
    let n = decode_video(&fixture(AV1_OPUS), 1, |f| frames.push(f)).expect("decode");
    assert_eq!(n, 30, "1 s at 30 fps");
    let mut last = -1.0;
    for (i, f) in frames.iter().enumerate() {
        assert_eq!((f.width, f.height), (160, 90));
        assert!(f.pts_s > last, "frame {i} at {} s after {last}", f.pts_s);
        last = f.pts_s;
        assert!((f.pts_s - i as f64 / 30.0).abs() < 1.0e-6, "frame {i} at {} s", f.pts_s);
        let expected = (f.pts_s * MP4_BAR_SPEED_PX_PER_S).round() as i64;
        let left = bar_left_edge(f).unwrap_or_else(|| panic!("frame {i}: no red bar")) as i64;
        assert!((left - expected).abs() <= 3, "frame {i} at {} s: the bar at {left}, not {expected}", f.pts_s);
    }
}

/// THE OPUS IN AN MP4 SOUNDS FOR AS LONG AS THE FILE SAYS, and it is the 440 Hz tone: one second of
/// stereo at 48 kHz after the priming is cut (within 5%). Seen red 2026-11-03 with the MP4 reader's
/// sample-to-chunk runs ignored: "58896 samples against 96000 (ratio 0.614)".
#[test]
fn the_opus_in_an_mp4_sounds_for_as_long_as_the_file_says() {
    super::system_decoders_off_on_this_thread();
    let info = probe(&fixture(AV1_OPUS)).unwrap();
    let (pcm, channels, rate) = OpusTrack::decode_all_pcm(&fixture(AV1_OPUS), &info).expect("opus");
    assert_eq!((channels, rate), (2, 48_000));
    let expected = info.duration_s * rate as f64 * channels as f64;
    let ratio = pcm.len() as f64 / expected;
    assert!((ratio - 1.0).abs() < 0.05, "{} samples against {expected:.0} (ratio {ratio:.3})", pcm.len());
    let left: Vec<f32> = pcm.chunks_exact(2).map(|p| p[0]).collect();
    let crossings = left.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    assert!((crossings as f64 - 440.0).abs() < 25.0, "a 440 Hz tone rises through zero 440 times a second, not {crossings}");
    // And kira's seek lands where it is asked, as for WebM.
    let mut track = OpusTrack::open(&fixture(AV1_OPUS), &info).unwrap();
    assert!(track.seek(24_000).unwrap() <= 24_000);
    assert!(!track.decode().unwrap().is_empty());
}

/// A SEEK IN AN AV1 MP4 LANDS WHERE IT WAS ASKED: 0.6 s, after the second keyframe at 0.5 s, and
/// the picture agrees; an MP4 lists its keyframes, so no seek falls back to the top. Seen red
/// 2026-11-03 with the probe before the fix planted back: "open: Demux(\"unexpected element found.
/// Expected: Ebml Found: Unknown\")".
#[test]
fn a_seek_in_an_av1_mp4_lands_where_it_was_asked() {
    super::system_decoders_off_on_this_thread();
    let time = ManualClock::new();
    let mut player = VideoPlayer::open_with_threads(fixture(AV1_OPUS), 1).expect("open");
    player.use_manual_clock(&time);
    player.seek_to(0.6);
    let f = wait_for_frame_at(&mut player, 0.6 - 1.0e-6);
    assert!((f.pts_s - 0.6).abs() < FRAME_S / 2.0, "the first picture after the seek is at {} s", f.pts_s);
    let left = bar_left_edge(&f).expect("the bar") as i64;
    assert!((left - 60).abs() <= 3, "at 0.6 s the bar is at 60 px, not {left}");
    assert_eq!(player.seek_fallbacks(), 0, "an MP4 knows its keyframes: no decoding from the top");
}

/// AN AV1 MP4 WITH AAC SOUND PLAYS ITS SOUND THROUGH THE COMPUTER'S OWN DECODER, the way an
/// ordinary MP4's sound plays: the picture is ours, the sound Windows's (48 kHz stereo), and it is
/// the tone, not silence. Without Windows's decoders it plays silent and says which sound it lost.
/// Seen red 2026-11-03 with `system_sound` never set: "Windows plays the AAC: MediaInfo { ...
/// system_sound: false, sound_lost: Some(\"AAC\") }"; and with the probe before the fix planted
/// back, "probe: Demux(\"unexpected element found. Expected: Ebml Found: Unknown\")" (Windows has
/// no AV1 decoder on this PC, so the old road had nothing for this file at all).
#[cfg(windows)]
#[test]
fn an_av1_mp4_with_aac_sound_plays_its_sound_through_windows() {
    if !super::system::available() {
        println!("skipped: this copy of Windows has no Media Foundation");
        return;
    }
    let info = probe(&fixture(AV1_AAC)).expect("probe");
    assert!(info.mp4 && !info.system, "the picture is ours: {info:?}");
    assert!(info.system_sound, "Windows plays the AAC: {info:?}");
    assert_eq!((info.audio_codec.as_deref(), info.sample_rate, info.channels), (Some("AAC"), 48_000, 2));
    let mut sound = super::system::SystemAudio::open(&fixture(AV1_AAC), &info).expect("the sound opens");
    let mut frames = Vec::new();
    while frames.len() < 24_000 {
        let chunk = kira::sound::streaming::Decoder::decode(&mut sound).expect("decodes");
        assert!(!chunk.is_empty());
        frames.extend(chunk);
    }
    let rms = (frames.iter().map(|f| (f.left as f64).powi(2)).sum::<f64>() / frames.len() as f64).sqrt();
    assert!(rms > 0.02, "the tone, not silence (rms {rms:.4})");

    super::system_decoders_off_on_this_thread();
    let silent = probe(&fixture(AV1_AAC)).expect("probe without Windows");
    assert!(!silent.system_sound && silent.sound_lost.as_deref() == Some("AAC"), "{silent:?}");
}

/// A FILE NOTHING HERE PLAYS IS NAMED IN PLAIN WORDS (BUG-228's first defect): what the file is,
/// its container and codecs, never a reader's own message. Seen red 2026-11-03 with the probe
/// before the fix planted back: "moving-box-h264-aac.mp4: Err(Demux(\"unexpected element found.
/// Expected: Ebml Found: Unknown\"))".
#[test]
fn a_file_nothing_here_plays_is_named_in_plain_words() {
    super::system_decoders_off_on_this_thread(); // so nothing plays these
    let words = |name: &str| match probe(&fixture(name)) {
        Err(e @ MediaError::Unplayable { .. }) => e.to_string(),
        other => panic!("{name}: {other:?}"),
    };
    let mp4 = words("moving-box-h264-aac.mp4");
    assert_eq!(mp4, "This file is an MP4 file with H.264 video and AAC sound, which this app cannot play as it is.");
    let webm = words(UNSUPPORTED);
    assert_eq!(webm, "This file is a WebM file with VP8 video and Vorbis sound, which this app cannot play as it is.");
    let dir = humanity_core::test_temp::dir("plain_words");
    std::fs::create_dir_all(&dir).unwrap();
    let text = dir.join("holiday.mp4");
    std::fs::write(&text, b"not a video at all").unwrap();
    let unknown = match probe(&text) {
        Err(e) => e.to_string(),
        Ok(i) => panic!("{i:?}"),
    };
    assert_eq!(unknown, "This file is a kind of file this app does not read itself.");
    for w in [&mp4, &webm, &unknown] {
        assert!(!w.contains("Ebml") && !w.contains("V_") && !w.contains("Expected"), "no reader's words: {w}");
    }
}
