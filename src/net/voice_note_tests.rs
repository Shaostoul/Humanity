//! Tests of voice messages' rules, encoding and decoding (src/net/voice_note.rs), with synthetic
//! sound: no microphone and no speaker, so they run anywhere. The recorder's own loop runs on a
//! stand-in (`set_stand_in`: a test build never opens a microphone); opening a real one is proven on
//! a real device (docs/design/voice-messages.md, "What only a device proves").

use super::*;
use std::f32::consts::TAU;

const BUILT_IN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/chat/voice_messages.json"));

fn built_in() -> Rules {
    parse_rules(BUILT_IN).expect("data/chat/voice_messages.json reads")
}

/// `ms` of a `hz` tone at `amp`, after `lead_ms` of silence.
fn tone(lead_ms: u64, ms: u64, hz: f32, amp: f32) -> Vec<f32> {
    let lead = (lead_ms * 48) as usize;
    let n = (ms * 48) as usize;
    let mut v = vec![0.0; lead];
    v.extend((0..n).map(|i| amp * (TAU * hz * i as f32 / 48_000.0).sin()));
    v
}

/// Something shaped like speech: a voice of eight harmonics around 180 Hz whose loudness rises and
/// falls four times a second, like syllables, with silence between.
fn speechy(ms: u64) -> Vec<f32> {
    (0..(ms * 48) as usize)
        .map(|i| {
            let t = i as f32 / 48_000.0;
            let syllable = (t * 4.0 * TAU).sin().max(0.0);
            let f0 = 180.0 + 25.0 * (t * 1.3 * TAU).sin();
            let voice: f32 = (1..=8).map(|h| (TAU * f0 * h as f32 * t).sin() / h as f32).sum();
            0.25 * syllable * voice
        })
        .collect()
}

/// The power of `pcm` at `hz` (the Goertzel filter).
fn power_at(pcm: &[f32], hz: f32) -> f32 {
    let k = 2.0 * (TAU * hz / 48_000.0).cos();
    let (mut s1, mut s2) = (0f32, 0f32);
    for &x in pcm {
        let s = x + k * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    s1 * s1 + s2 * s2 - k * s1 * s2
}

fn rms(pcm: &[f32]) -> f32 {
    (pcm.iter().map(|v| v * v).sum::<f32>() / pcm.len().max(1) as f32).sqrt()
}

/// The first sample louder than `threshold`.
fn onset(pcm: &[f32], threshold: f32) -> usize {
    pcm.iter().position(|v| v.abs() > threshold).unwrap_or(pcm.len())
}

/// The smallest limit any server may set for one private file is 1 MB (relay/storage/roles.rs,
/// `with_limits_in_range` clamps `max_private_file_mb` to at least 1, and the app reads it as MiB),
/// and the sealed upload adds AES-GCM's 16-byte tag. The longest voice message at the most bytes a
/// second either app sends must fit under it, so a voice message never fails for its size on any
/// server. (The relay's side, that its floor is still 1 MiB, is its own test:
/// relay/storage/roles.rs `the_longest_voice_message_fits_the_smallest_private_file_limit`, since
/// an app module may not reach into the relay's code.)
#[test]
fn the_rules_file_is_valid_and_the_longest_message_fits_the_smallest_private_limit() {
    let r = built_in();
    const SMALLEST_PRIVATE_LIMIT: usize = 1024 * 1024;
    const GCM_TAG: usize = 16;
    assert!(r.max_bytes() + GCM_TAG <= SMALLEST_PRIVATE_LIMIT, "{} bytes do not fit 1 MiB", r.max_bytes());
    assert!(r.levels.iter().any(|l| l.id == r.default_level));
}

/// A rules file whose numbers could not work together is refused, not half-used.
#[test]
fn a_rules_file_that_could_not_work_is_refused() {
    let good: serde_json::Value = serde_json::from_str(BUILT_IN).unwrap();
    let with = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut v = good.clone();
        edit(&mut v);
        parse_rules(&v.to_string())
    };
    assert!(with(&|_| {}).is_ok());
    assert!(with(&|v| v["levels"] = serde_json::json!([])).is_err(), "no levels");
    assert!(with(&|v| v["default_level"] = "loudest".into()).is_err(), "a default it does not list");
    assert!(with(&|v| v["levels"][0]["bitrate_bps"] = 64_000.into()).is_err(), "past a voice message's bitrate");
    assert!(with(&|v| v["max_bytes_per_second"] = 1_000.into()).is_err(), "a level the size cap would refuse");
    assert!(with(&|v| v["min_ms"] = 400_000.into()).is_err(), "a shortest message longer than the longest");
    assert!(with(&|v| v["levels"][1]["id"] = v["levels"][0]["id"].clone()).is_err(), "a level listed twice");
    assert!(with(&|v| v["slide_cancel_points"] = 0.into()).is_err(), "no slide distance");
}

/// An unknown or empty level is the default; each level says what a minute costs, pages counted.
#[test]
fn a_level_falls_back_to_the_default_and_says_its_size() {
    let r = built_in();
    assert_eq!(r.level("").id, r.default_level);
    assert_eq!(r.level("no-such-level").id, r.default_level);
    for l in &r.levels {
        assert_eq!(r.level(&l.id), l);
        let want = ((l.bitrate_bps / 8 + OGG_BYTES_PER_SECOND) as u64 * 60 + 500) / 1000;
        assert_eq!(l.kb_per_minute(), want);
    }
    let twelve = Level { id: "a".into(), bitrate_bps: 12_000, label_key: "k".into(), hint_key: "h".into() };
    assert_eq!(twelve.kb_per_minute(), 95, "12 kbit/s is about 95 KB a minute");
}

/// A recording comes back as the same sound: exactly as long (the pre-skip dropped and the padding
/// trimmed), starting where it started, at the same pitch, about as loud; at every level, and the
/// file says the same length before it is decoded.
#[test]
fn a_recording_round_trips_at_every_level() {
    let r = built_in();
    let input = tone(200, 1_500, 440.0, 0.4);
    for level in &r.levels {
        let rec = encode_pcm(&input, level.bitrate_bps, 7).unwrap();
        assert_eq!(rec.ms, 1_700, "{}", level.id);
        let read = ogg_opus::read(&rec.bytes, r.max_bytes()).unwrap();
        assert_eq!(read.samples(), input.len() as u64, "{}: the file's own length", level.id);
        let out = decode(&rec.bytes, r.max_bytes(), r.max_ms()).unwrap();
        assert_eq!(out.pcm.len(), input.len(), "{}: exactly as long", level.id);
        assert_eq!(out.ms, 1_700);
        let start = onset(&out.pcm, 0.05);
        let want = 200 * 48;
        assert!(start.abs_diff(want) <= 144, "{}: starts at sample {start}, the sound at {want} (3 ms either way)", level.id);
        let body = &out.pcm[want + 4_800..want + 60_000];
        assert!(power_at(body, 440.0) > 50.0 * power_at(body, 1_000.0), "{}: still a 440 Hz tone", level.id);
        let (a, b) = (rms(&input[want + 4_800..want + 60_000]), rms(body));
        assert!((b / a - 1.0).abs() < 0.35, "{}: as loud (in {a}, out {b})", level.id);
    }
}

/// Speech-shaped sound stays under the size cap at every level: what a second costs, times the
/// longest message, fits the largest file either app sends.
#[test]
fn speech_stays_under_the_size_cap_at_every_level() {
    let r = built_in();
    let input = speechy(10_000);
    for level in &r.levels {
        let rec = encode_pcm(&input, level.bitrate_bps, 11).unwrap();
        let per_second = rec.bytes.len() / 10;
        assert!(per_second as u32 <= r.max_bytes_per_second, "{}: {per_second} bytes a second", level.id);
        assert!(per_second * r.max_seconds as usize <= r.max_bytes(), "{}", level.id);
        // And the level's own words are honest to within a fifth.
        let said = level.kb_per_minute() as f64 * 1000.0 / 60.0;
        assert!((per_second as f64 - said).abs() < said * 0.2, "{}: {per_second} B/s, said {said:.0}", level.id);
    }
}

/// A file claiming to be longer than a voice message may be is refused before any of it is decoded.
#[test]
fn a_file_longer_than_a_message_may_be_is_not_decoded() {
    let r = built_in();
    let mut w = ogg_opus::Writer::new(3, 1, 312);
    let frames = (r.max_ms() + PLAY_SLACK_MS + 1_000) / 20;
    for _ in 0..frames {
        w.push(&[1 << 3, 0, 0]).unwrap();
    }
    let bytes = w.finish(frames * 960 - 312).unwrap();
    let err = decode(&bytes, usize::MAX, r.max_ms()).unwrap_err();
    assert!(err.contains("long"), "{err}");
    assert!(decode(&bytes, 1_000, r.max_ms()).is_err(), "and too big for the cap");
}

/// A stereo file (a browser may record two channels) plays as mono: the two channels mixed.
#[test]
fn a_two_channel_file_plays_as_one() {
    let input = tone(0, 600, 300.0, 0.3);
    let mono = encode_pcm(&input, 16_000, 5).unwrap();
    let read = ogg_opus::read(&mono.bytes, usize::MAX).unwrap();
    let mut w = ogg_opus::Writer::new(5, 2, read.head.pre_skip);
    for p in &read.packets {
        w.push(p).unwrap();
    }
    let stereo = w.finish(read.samples()).unwrap();
    let a = decode(&mono.bytes, usize::MAX, 10_000).unwrap();
    let b = decode(&stereo, usize::MAX, 10_000).unwrap();
    assert_eq!(a.pcm.len(), b.pcm.len());
    let diff = rms(&a.pcm.iter().zip(&b.pcm).map(|(x, y)| x - y).collect::<Vec<_>>());
    assert!(diff < 0.05 * rms(&a.pcm), "the mix of a mono packet's two channels is the mono sound ({diff})");
}

/// The desktop's fixture (scripts/tests/fixtures/voice-note-desktop.opus, which the website's tests
/// also read) plays here: 200 ms of silence, then 1.5 s of 440 Hz, as `write_the_desktop_fixture`
/// made it. Seen red 2026-12-08 while the fixture was still empty: "it is cut off (no page is marked
/// as its end)"; green once written.
#[test]
fn the_desktop_fixture_plays() {
    let bytes = include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/voice-note-desktop.opus"));
    let r = built_in();
    let out = decode(bytes, r.max_bytes(), r.max_ms()).unwrap();
    assert_eq!(out.ms, 1_700);
    assert_eq!(out.pcm.len(), 1_700 * 48);
    let body = &out.pcm[9_600 + 4_800..9_600 + 60_000];
    assert!(power_at(body, 440.0) > 50.0 * power_at(body, 1_000.0));
}

/// The website's fixture (scripts/tests/fixtures/voice-note-web.opus) plays here. It is a real
/// browser recording: Chrome 156's MediaRecorder (`audio/webm;codecs=opus`, 12 kbit/s) recorded 1.5 s
/// of a 440 Hz OscillatorNode on 2026-12-08 (scripts/tests/fixtures/voice-note-chrome.webm), and
/// web/shared/ogg-opus.js `webmToOgg` rewrapped its Opus packets into Ogg without re-encoding them
/// (scripts/tests/ogg-opus-web.test.js holds the two files together). Chrome writes 60 ms packets
/// and a pre-skip of 0, which the reader and the decoder take as they are.
/// Seen red 2026-12-08 under `just test-lib` with one byte of the fixture's last page changed (its
/// checksum left as it was): "page 2 is damaged (its checksum does not match)"; green with the real
/// file.
#[test]
fn the_web_fixture_plays() {
    let bytes = include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/voice-note-web.opus"));
    let r = built_in();
    let out = decode(bytes, r.max_bytes(), r.max_ms()).unwrap();
    const RECORDED_MS: u64 = 1_500;
    assert!(out.ms.abs_diff(RECORDED_MS) <= 40, "{} ms long, and {RECORDED_MS} ms were recorded", out.ms);
    assert!((out.pcm.len() as u64).abs_diff(out.ms * 48) < 48, "the sound is as long as the file says");
    // The tone, a tenth of a second in from each end.
    let body = &out.pcm[4_800..out.pcm.len() - 4_800];
    assert!(power_at(body, 440.0) > 50.0 * power_at(body, 1_000.0), "440 Hz is what was recorded");
    assert!(rms(body) > 0.05, "and it is not silence ({})", rms(body));
}

/// Writes scripts/tests/fixtures/voice-note-desktop.opus (run by hand when the format changes:
/// `just test-lib write_the_desktop_fixture -- --ignored`). Stream number 1, the default level.
#[test]
#[ignore]
fn write_the_desktop_fixture() {
    let r = built_in();
    let rec = encode_pcm(&tone(200, 1_500, 440.0, 0.4), r.level("").bitrate_bps, 1).unwrap();
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/voice-note-desktop.opus");
    std::fs::write(&path, &rec.bytes).unwrap();
}

/// Wait (at most ten seconds) for `done`, looking every 5 ms.
fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let start = std::time::Instant::now();
    while !done() {
        assert!(start.elapsed() < std::time::Duration::from_secs(10), "waited ten seconds for {what}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The recorder's own loop, fed by a stand-in instead of a microphone (a test build never opens
/// one): what it heard is kept to the sample when stopped, and thrown away when discarded; it
/// stops by itself at the longest a message may be, exactly there, and before the file would pass
/// the size it was given; a missing microphone comes back as the reason, and a test that set no
/// stand-in finds no microphone rather than opening the real one.
/// Seen red 2026-12-08 with `discard` storing FINISH: "a discarded recording keeps nothing"; and with
/// the limit checked once a turn instead of after each frame: "stopped at the longest, not past it"
/// (1,040 ms).
#[test]
fn the_recorder_keeps_what_it_heard_and_stops_at_its_limits() {
    let r = built_in();
    let bitrate = r.level("").bitrate_bps;
    set_stand_in(Some(StandIn::Sound(tone(0, 1_500, 440.0, 0.4))));
    let mut rec = Recorder::start("", bitrate, r.max_ms(), r.max_bytes()).unwrap();
    wait_for("1.5 s heard", || rec.elapsed_ms() == 1_500);
    assert!(rec.hearing());
    assert!(!rec.ended(), "a recording runs until it is stopped");
    rec.stop();
    wait_for("the file", || rec.ended());
    let got = rec.take().unwrap().unwrap().expect("a stopped recording keeps what it heard");
    assert_eq!(got.ms, 1_500);
    assert!(!rec.reached_max());
    assert_eq!(decode(&got.bytes, r.max_bytes(), r.max_ms()).unwrap().pcm.len(), 1_500 * 48);

    let mut rec = Recorder::start("", bitrate, r.max_ms(), r.max_bytes()).unwrap();
    wait_for("1.5 s heard", || rec.elapsed_ms() == 1_500);
    rec.discard();
    wait_for("the end", || rec.ended());
    assert!(rec.take().unwrap().unwrap().is_none(), "a discarded recording keeps nothing");

    set_stand_in(Some(StandIn::Sound(tone(0, 3_000, 440.0, 0.4))));
    let mut rec = Recorder::start("", bitrate, 1_000, r.max_bytes()).unwrap();
    wait_for("the longest", || rec.ended());
    assert!(rec.reached_max());
    let got = rec.take().unwrap().unwrap().unwrap();
    assert_eq!(got.ms, 1_000, "stopped at the longest, not past it");

    set_stand_in(Some(StandIn::Sound(speechy(10_000))));
    let mut rec = Recorder::start("", bitrate, r.max_ms(), 6_000).unwrap();
    wait_for("the size cap", || rec.ended());
    assert!(rec.reached_max());
    let got = rec.take().unwrap().unwrap().unwrap();
    assert!(got.bytes.len() <= 6_000, "the file stays under the size it was given: {}", got.bytes.len());
    assert!(got.ms < 10_000);
    decode(&got.bytes, r.max_bytes(), r.max_ms()).expect("and it is whole");

    set_stand_in(Some(StandIn::Missing("no microphone was found".into())));
    let mut rec = Recorder::start("", bitrate, r.max_ms(), r.max_bytes()).unwrap();
    wait_for("the end", || rec.ended());
    assert!(matches!(rec.take(), Some(Err(RecordError::NoMicrophone(ref why))) if why == "no microphone was found"));

    set_stand_in(None);
    let mut rec = Recorder::start("", bitrate, r.max_ms(), r.max_bytes()).unwrap();
    wait_for("the end", || rec.ended());
    assert!(matches!(rec.take(), Some(Err(RecordError::NoMicrophone(_)))), "a test never opens a real microphone");
}
