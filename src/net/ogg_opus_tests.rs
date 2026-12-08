//! Tests of the Ogg Opus container (src/net/ogg_opus.rs). Pure std, no codec: the packets here are
//! hand-made Opus TOC bytes, so these run without libopus (voice_note_tests.rs covers real audio).
//! Seen red 2026-12-08 against a stub whose every function refused, before the real code existed.

use super::*;

/// A one-frame 20 ms SILK packet (config 1: SILK narrowband 20 ms, code 0) with `len` bytes.
fn silk20(len: usize) -> Vec<u8> {
    let mut p = vec![0u8; len.max(1)];
    p[0] = 1 << 3;
    p
}

/// Write a whole file of `n` 20 ms packets, `samples` long after the pre-skip.
fn file_of(n: usize, pre_skip: u16, samples: u64) -> Vec<u8> {
    let mut w = Writer::new(0x1234_5678, 1, pre_skip);
    for i in 0..n {
        w.push(&silk20(20 + i % 7)).unwrap();
    }
    w.finish(samples).unwrap()
}

/// The page checksum is the Ogg CRC (polynomial 0x04c11db7, no reflection, starting at zero, nothing
/// XORed at the end). Its check value for "123456789" is the complement of the POSIX cksum
/// catalogue's 0x765E7680, which differs from it only in that final XOR.
#[test]
fn the_page_checksum_is_the_ogg_crc() {
    assert_eq!(crc32(b"123456789"), !0x765E_7680u32);
    assert_eq!(crc32(b""), 0);
}

/// The samples in a packet, from its first byte (RFC 6716 section 3.1): every frame size of every
/// mode, each frame-count code, and the packets that cannot be (empty, a code 3 with no count byte,
/// more than 120 ms).
#[test]
fn a_packets_length_comes_from_its_first_byte() {
    // SILK 10, 20, 40, 60 ms; hybrid 10, 20 ms; CELT 2.5, 5, 10, 20 ms.
    let cases: [(u8, u32); 10] = [(0, 480), (1, 960), (2, 1920), (3, 2880), (12, 480), (13, 960), (16, 120), (17, 240), (18, 480), (19, 960)];
    for (config, want) in cases {
        assert_eq!(packet_samples(&[config << 3]), Some(want), "config {config}, one frame");
        assert_eq!(packet_samples(&[(config << 3) | 1, 0, 0]), Some(want * 2), "config {config}, two equal frames");
        assert_eq!(packet_samples(&[(config << 3) | 2, 0, 0]), Some(want * 2), "config {config}, two frames");
    }
    assert_eq!(packet_samples(&[(19 << 3) | 3, 6]), Some(960 * 6), "code 3: six 20 ms frames is 120 ms");
    assert_eq!(packet_samples(&[(19 << 3) | 3, 7]), None, "seven 20 ms frames is past 120 ms");
    assert_eq!(packet_samples(&[(19 << 3) | 3, 0]), None, "code 3 with no frames");
    assert_eq!(packet_samples(&[(19 << 3) | 3]), None, "code 3 with no count byte");
    assert_eq!(packet_samples(&[]), None, "no packet at all");
}

/// What the writer makes, the reader gives back: the header, every packet in order, and the length
/// (the last page's position less the pre-skip), across many pages.
#[test]
fn a_written_file_reads_back_whole() {
    let pre_skip = 312;
    let n = 173; // more than three pages of PAGE_PACKETS
    let samples = n as u64 * 960 - 500; // the encoder's padding trimmed off the end
    let bytes = file_of(n, pre_skip, samples);
    let s = read(&bytes, bytes.len()).unwrap();
    assert_eq!(s.head.channels, 1);
    assert_eq!(s.head.pre_skip, pre_skip);
    assert_eq!(s.head.input_rate, SAMPLE_RATE);
    assert_eq!(s.packets.len(), n);
    for (i, p) in s.packets.iter().enumerate() {
        assert_eq!(p, &silk20(20 + i % 7), "packet {i}");
    }
    assert_eq!(s.samples(), samples);
    assert_eq!(s.duration_ms(), samples * 1000 / 48_000);
}

/// The writer's own layout follows RFC 7845 section 3: the header alone on the first page (marked
/// as the start), the comment header starting the second, audio on fresh pages after it, the last
/// page marked as the end, and every page's position the samples decoded by it, the pre-skip's
/// among them (RFC 7845 4), the last one's the real end.
#[test]
fn the_writer_lays_out_pages_as_the_rfc_says() {
    let bytes = file_of(120, 312, 120 * 960 - 312 - 100);
    let pages = split_pages(&bytes);
    assert!(pages.len() >= 5, "{} pages", pages.len());
    assert_eq!(pages[0].flags, 0x02, "the first page starts the stream");
    assert_eq!(pages[0].granule, 0);
    assert_eq!(pages[0].packets, 1, "the header alone on the first page");
    assert_eq!(pages[1].flags, 0, "the comment header on a page of its own");
    assert_eq!(pages[1].granule, 0);
    let last = pages.last().unwrap();
    assert_eq!(last.flags, 0x04, "the last page ends the stream");
    assert_eq!(last.granule, 120 * 960 - 100, "the end trims the encoder's padding");
    let mut done = 0i64;
    for p in &pages[2..pages.len() - 1] {
        done += p.packets as i64 * 960;
        assert_eq!(p.granule, done, "page {} position", p.seq);
    }
}

/// Every damaged or foreign file is refused, never half-read: a flipped byte (the checksum), a cut
/// tail, data after the end, a second stream, a missing page, a header that is not Opus, three
/// channels, a surround mapping, a packet that cannot be Opus, and a position claiming more sound
/// than the packets hold.
#[test]
fn a_damaged_or_foreign_file_is_refused() {
    let good = file_of(60, 312, 60 * 960 - 312);
    assert!(read(&good, good.len()).is_ok());

    let mut flipped = good.clone();
    let mid = flipped.len() / 2;
    flipped[mid] ^= 0x40;
    assert!(read(&flipped, flipped.len()).is_err(), "a flipped byte");

    assert!(read(&good[..good.len() - 3], good.len()).is_err(), "a cut tail");

    let mut after = good.clone();
    after.extend_from_slice(&file_of(3, 312, 3 * 960 - 312));
    assert!(read(&after, after.len()).is_err(), "a second stream after the end");

    let pages = split_pages(&good);
    let mut missing = good[..pages[2].start].to_vec();
    missing.extend_from_slice(&good[pages[3].start..]);
    assert!(read(&missing, missing.len()).is_err(), "a page missing");

    assert!(read(&good, good.len() - 1).is_err(), "bigger than the caller allows");

    for (what, head) in [
        ("not Opus", rebuilt_head(|h| h[..8].copy_from_slice(b"OpusHeaX"))),
        ("three channels", rebuilt_head(|h| h[9] = 3)),
        ("no channels", rebuilt_head(|h| h[9] = 0)),
        ("a surround mapping", rebuilt_head(|h| h[18] = 1)),
        ("a version from the future", rebuilt_head(|h| h[8] = 0x10)),
    ] {
        assert!(read(&head, head.len()).is_err(), "{what}");
    }

    let mut w = Writer::new(1, 1, 312);
    assert!(w.push(&[(19 << 3) | 3, 9]).is_err(), "the writer refuses a packet that cannot be Opus");
    assert!(w.push(&[]).is_err(), "the writer refuses an empty packet");

    let mut w = Writer::new(1, 1, 312);
    w.push(&silk20(30)).unwrap();
    assert!(w.finish(960 - 312 + 1).is_err(), "more sound than the packets hold");

    let mut w = Writer::new(1, 1, 312);
    for _ in 0..(PAGE_PACKETS + 2) {
        w.push(&silk20(30)).unwrap();
    }
    assert!(w.finish(100).is_err(), "an end reaching back past the last page");

    // A hand-made position past the packets' sound, its page checksum made right: refused.
    let mut long = file_of(5, 312, 5 * 960 - 312);
    let last = split_pages(&long).pop().unwrap().start;
    long[last + 6..last + 14].copy_from_slice(&(5i64 * 960 + 1).to_le_bytes());
    long[last + 22..last + 26].copy_from_slice(&[0; 4]);
    let crc = crc32(&long[last..]);
    long[last + 22..last + 26].copy_from_slice(&crc.to_le_bytes());
    assert!(read(&long, long.len()).is_err(), "a last position claiming more sound than the packets hold");
}

/// A trimmed end can never claim less than nothing: a file shorter than its own pre-skip is refused.
#[test]
fn a_file_shorter_than_its_pre_skip_is_refused() {
    let mut w = Writer::new(9, 1, 312);
    w.push(&silk20(30)).unwrap();
    assert!(w.finish(0).is_err(), "no sound at all is not a voice message");
}

/// A stereo file (a browser may record two channels) reads, with its channel count.
#[test]
fn a_two_channel_file_reads() {
    let mut w = Writer::new(5, 2, 312);
    for _ in 0..10 {
        w.push(&silk20(40)).unwrap();
    }
    let bytes = w.finish(10 * 960 - 312).unwrap();
    let s = read(&bytes, bytes.len()).unwrap();
    assert_eq!(s.head.channels, 2);
    assert_eq!(s.packets.len(), 10);
}

/// The output gain in the header (Q7.8 dB) is read, as a decoder must apply it (RFC 7845 5.1).
#[test]
fn the_output_gain_is_read() {
    let bytes = rebuilt_head(|h| h[16..18].copy_from_slice(&(-256i16).to_le_bytes()));
    let s = read(&bytes, bytes.len()).unwrap();
    assert_eq!(s.head.output_gain_q8, -256);
    assert!((s.head.gain_factor() - 10f32.powf(-1.0 / 20.0)).abs() < 1e-6);
}

/// One page as the tests see it.
struct PageInfo {
    start: usize,
    flags: u8,
    granule: i64,
    seq: u32,
    packets: usize,
}

/// Split a file into its pages (trusting it: these are the writer's own files).
fn split_pages(b: &[u8]) -> Vec<PageInfo> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < b.len() {
        let nseg = b[pos + 26] as usize;
        let lacing = &b[pos + 27..pos + 27 + nseg];
        let body: usize = lacing.iter().map(|&l| l as usize).sum();
        out.push(PageInfo {
            start: pos,
            flags: b[pos + 5],
            granule: i64::from_le_bytes(b[pos + 6..pos + 14].try_into().unwrap()),
            seq: u32::from_le_bytes(b[pos + 18..pos + 22].try_into().unwrap()),
            packets: lacing.iter().filter(|&&l| l < 255).count(),
        });
        pos += 27 + nseg + body;
    }
    out
}

/// A short good file whose header packet is changed by `edit`, with the first page's checksum made
/// right again, so only the header itself is wrong.
fn rebuilt_head(edit: impl Fn(&mut [u8])) -> Vec<u8> {
    let mut b = file_of(5, 312, 5 * 960 - 312);
    let nseg = b[26] as usize;
    let head_at = 27 + nseg;
    edit(&mut b[head_at..head_at + 19]);
    let page_len = head_at + 19;
    b[22..26].copy_from_slice(&[0; 4]);
    let crc = crc32(&b[..page_len]);
    b[22..26].copy_from_slice(&crc.to_le_bytes());
    b
}
