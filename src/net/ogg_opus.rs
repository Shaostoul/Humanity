//! Ogg Opus files (RFC 7845, inside the Ogg container of RFC 3533): the one format a voice message
//! is, which the desktop and phone app and the website both write and both play (2026-12-08,
//! docs/design/voice-messages.md; the format scan is
//! docs/reference/research/2026-12-08-voice-message-encoding/).
//!
//! Only the container lives here: pages, their checksum, the two header packets, and how long the
//! sound is. The codec is libopus through `net::voice` (`net::voice_note` puts the two together).
//! No crate is used for this because the part of Ogg a voice message needs is small and fixed (one
//! stream, one or two channels, no seeking) and a reader we wrote can be strict: a file one of our
//! two apps did not make in this exact shape is refused whole rather than half-read. The website's
//! twin is web/shared/ogg-opus.js; the shared fixtures in scripts/tests/fixtures/ hold the two to
//! the same files.
//!
//! The rules the writer keeps, and the reader insists on:
//! - one logical stream (one serial number), its pages numbered from 0 with none missing;
//! - page 0 holds only the identification header ("OpusHead"), marked as the stream's start, at
//!   position 0; the comment header ("OpusTags") starts page 1, and audio starts on a fresh page;
//! - one or two channels, channel mapping family 0;
//! - each page's position (granule) is the 48 kHz samples decoded by the end of that page, the
//!   pre-skip's among them (RFC 7845 4), and -1 on a page where no packet ends;
//! - the last page is marked as the stream's end, and its position says exactly how long the sound
//!   is (the encoder's padding after the last word is trimmed by it: RFC 7845 4.4);
//! - every audio packet is a real Opus packet by its first byte (RFC 6716 3.1), at most 120 ms.

/// Opus always runs at 48 kHz inside Ogg: every position counts 48 kHz samples (RFC 7845 4).
pub const SAMPLE_RATE: u32 = 48_000;
/// The longest one Opus packet can be: 120 ms (RFC 6716 3.2.5).
pub const MAX_PACKET_SAMPLES: u32 = 5_760;
/// The biggest packet the reader takes. A real Opus packet is far smaller (1275 bytes a frame);
/// this only bounds a hostile file, and fits one Ogg page (255 lacing values of 255 bytes).
pub const MAX_PACKET_BYTES: usize = 61_440;
/// Packets the writer puts on one page: one second of 20 ms packets, as RFC 7845 6 suggests
/// ("no more than one second"), so a damaged page loses at most a second.
pub const PAGE_PACKETS: usize = 50;
/// The vendor string the writer puts in the comment header.
pub const VENDOR: &str = "HumanityOS";

const PAGE_HEADER: usize = 27;
const FLAG_CONTINUED: u8 = 0x01;
const FLAG_FIRST: u8 = 0x02;
const FLAG_LAST: u8 = 0x04;

/// The Ogg page checksum's table: CRC-32 with the generator polynomial 0x04c11db7, computed MSB
/// first (RFC 3533 6, "CRC checksum").
const CRC_TABLE: [u32; 256] = crc_table();

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = (i as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            r = if r & 0x8000_0000 != 0 { (r << 1) ^ 0x04c1_1db7 } else { r << 1 };
            bit += 1;
        }
        table[i] = r;
        i += 1;
    }
    table
}

/// The Ogg page checksum of `data` (start at zero, no reflection, nothing XORed at the end), taken
/// over a whole page with its own checksum field set to zero.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &b in data {
        crc = (crc << 8) ^ CRC_TABLE[((crc >> 24) as u8 ^ b) as usize];
    }
    crc
}

/// The 48 kHz samples one Opus packet holds, read from its first byte, the TOC (RFC 6716 3.1),
/// and for a code 3 packet the frame count after it. None for anything that is not a packet: empty,
/// a code 3 packet with no count or no frames, or one longer than 120 ms.
pub fn packet_samples(packet: &[u8]) -> Option<u32> {
    let toc = *packet.first()?;
    let config = toc >> 3;
    let per_frame: u32 = match config {
        // SILK only: 10, 20, 40, 60 ms.
        0..=11 => [480, 960, 1920, 2880][(config % 4) as usize],
        // Hybrid: 10, 20 ms.
        12..=15 => [480, 960][(config % 2) as usize],
        // CELT only: 2.5, 5, 10, 20 ms.
        _ => [120, 240, 480, 960][(config % 4) as usize],
    };
    let frames: u32 = match toc & 3 {
        0 => 1,
        1 | 2 => 2,
        _ => {
            let count = (*packet.get(1)? & 0x3f) as u32;
            if count == 0 {
                return None;
            }
            count
        }
    };
    let samples = per_frame * frames;
    (samples <= MAX_PACKET_SAMPLES).then_some(samples)
}

/// The identification header ("OpusHead", RFC 7845 5.1), the fields a mono or stereo file uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Head {
    /// 1 or 2.
    pub channels: u8,
    /// Samples (at 48 kHz) to drop from the start of the decoded sound: the encoder's look-ahead.
    pub pre_skip: u16,
    /// The rate the sound was recorded at, for information only (playback is always 48 kHz).
    pub input_rate: u32,
    /// A gain to apply on playback, in 1/256 dB (Q7.8). A decoder must apply it (RFC 7845 5.1).
    pub output_gain_q8: i16,
}

impl Head {
    /// The output gain as a factor to multiply the decoded samples by.
    pub fn gain_factor(&self) -> f32 {
        10f32.powf(self.output_gain_q8 as f32 / (20.0 * 256.0))
    }

    fn to_bytes(self) -> Vec<u8> {
        let mut h = Vec::with_capacity(19);
        h.extend_from_slice(b"OpusHead");
        h.push(1); // version 1
        h.push(self.channels);
        h.extend_from_slice(&self.pre_skip.to_le_bytes());
        h.extend_from_slice(&self.input_rate.to_le_bytes());
        h.extend_from_slice(&self.output_gain_q8.to_le_bytes());
        h.push(0); // channel mapping family 0: mono or stereo, no table
        h
    }

    fn parse(p: &[u8]) -> Result<Head, String> {
        if p.len() < 19 || &p[..8] != b"OpusHead" {
            return Err("its first packet is not an Opus identification header".into());
        }
        // Version: the major part (upper four bits) must be 0; 1 is what RFC 7845 defines.
        if p[8] >> 4 != 0 {
            return Err(format!("its Opus header version {} is newer than this app reads", p[8]));
        }
        let channels = p[9];
        if !(1..=2).contains(&channels) {
            return Err(format!("it has {channels} channels; a voice message has one or two"));
        }
        if p[18] != 0 {
            return Err(format!("it uses channel mapping family {}; a voice message uses 0", p[18]));
        }
        if p.len() != 19 {
            return Err("its identification header has extra bytes a family 0 header never has".into());
        }
        Ok(Head {
            channels,
            pre_skip: u16::from_le_bytes([p[10], p[11]]),
            input_rate: u32::from_le_bytes([p[12], p[13], p[14], p[15]]),
            output_gain_q8: i16::from_le_bytes([p[16], p[17]]),
        })
    }
}

/// The comment header ("OpusTags", RFC 7845 5.2): the vendor and no comments.
fn tags_bytes() -> Vec<u8> {
    let mut t = Vec::with_capacity(8 + 4 + VENDOR.len() + 4);
    t.extend_from_slice(b"OpusTags");
    t.extend_from_slice(&(VENDOR.len() as u32).to_le_bytes());
    t.extend_from_slice(VENDOR.as_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t
}

/// Check a comment header's shape: the magic, then a vendor string and a list of comments whose
/// lengths all fit inside the packet. Nothing in it is used.
fn check_tags(p: &[u8]) -> Result<(), String> {
    let bad = || "its comment header is damaged".to_string();
    if p.len() < 16 || &p[..8] != b"OpusTags" {
        return Err("its second packet is not an Opus comment header".into());
    }
    let read_len = |at: usize| -> Option<usize> { p.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize) };
    let vendor = read_len(8).ok_or_else(bad)?;
    let mut at = 12usize.checked_add(vendor).ok_or_else(bad)?;
    let count = read_len(at).ok_or_else(bad)?;
    at += 4;
    for _ in 0..count {
        let len = read_len(at).ok_or_else(bad)?;
        at = at.checked_add(4).and_then(|a| a.checked_add(len)).ok_or_else(bad)?;
        if at > p.len() {
            return Err(bad());
        }
    }
    if at > p.len() {
        return Err(bad());
    }
    Ok(())
}

/// Lacing values for one packet: as many 255s as fit, then the rest (0 when it divides evenly).
fn lacing(len: usize) -> impl Iterator<Item = u8> {
    std::iter::repeat_n(255u8, len / 255).chain(std::iter::once((len % 255) as u8))
}

/// Writes one Ogg Opus file into memory, a packet at a time, so a recording is a file the moment it
/// stops. The first two pages (the headers) are written at once; audio pages as they fill.
pub struct Writer {
    out: Vec<u8>,
    serial: u32,
    seq: u32,
    pre_skip: u16,
    /// Samples in every packet pushed so far, the ones still waiting included.
    samples: u64,
    /// Samples in the packets already written out on pages.
    flushed: u64,
    pending: Vec<Vec<u8>>,
}

impl Writer {
    /// A file with stream serial number `serial`, `channels` (1 or 2) and the encoder's look-ahead
    /// as `pre_skip`. The serial number only has to differ between streams in one file; the
    /// caller picks it.
    pub fn new(serial: u32, channels: u8, pre_skip: u16) -> Self {
        let mut w = Writer { out: Vec::with_capacity(4096), serial, seq: 0, pre_skip, samples: 0, flushed: 0, pending: Vec::new() };
        let head = Head { channels, pre_skip, input_rate: SAMPLE_RATE, output_gain_q8: 0 };
        w.page(FLAG_FIRST, 0, &[head.to_bytes()]);
        w.page(0, 0, &[tags_bytes()]);
        w
    }

    /// Add one Opus packet. Refused when it is not one (by its first byte) or is too big.
    pub fn push(&mut self, packet: &[u8]) -> Result<(), String> {
        let n = packet_samples(packet).ok_or("not an Opus packet")?;
        if packet.len() > MAX_PACKET_BYTES {
            return Err(format!("an Opus packet of {} bytes is too big", packet.len()));
        }
        let lacing_now: usize = self.pending.iter().map(|p| p.len() / 255 + 1).sum();
        if !self.pending.is_empty() && (self.pending.len() >= PAGE_PACKETS || lacing_now + packet.len() / 255 + 1 > 255) {
            self.flush(0, None);
        }
        self.pending.push(packet.to_vec());
        self.samples += n as u64;
        Ok(())
    }

    /// The file's size so far, the packets not yet on a page counted with their page's header.
    pub fn len(&self) -> usize {
        let waiting: usize = self.pending.iter().map(|p| p.len() + p.len() / 255 + 1).sum();
        self.out.len() + if self.pending.is_empty() { 0 } else { PAGE_HEADER + waiting }
    }

    /// Is the file still only its two headers?
    pub fn is_empty(&self) -> bool {
        self.samples == 0
    }

    /// The samples pushed so far less the pre-skip: how long the sound is if it stopped now.
    pub fn sound_samples(&self) -> u64 {
        self.samples.saturating_sub(self.pre_skip as u64)
    }

    /// End the file. `samples` is how long the real sound is (after the pre-skip), so the encoder's
    /// padding after it is trimmed (RFC 7845 4.4). Refused when there is no sound, or when `samples`
    /// claims more than the packets hold.
    pub fn finish(mut self, samples: u64) -> Result<Vec<u8>, String> {
        if self.pending.is_empty() || samples == 0 {
            return Err("there is no sound to write".into());
        }
        let end = self.pre_skip as u64 + samples;
        if end > self.samples {
            return Err(format!("{samples} samples were asked for, and the packets hold {}", self.sound_samples()));
        }
        // The end may trim the last page's packets, never reach back past the page before it.
        if end <= self.flushed {
            return Err(format!("{samples} samples would end before the last page starts"));
        }
        self.flush(FLAG_LAST, Some(end));
        Ok(self.out)
    }

    /// Write the waiting packets as one page. Its position is every sample decoded by the end of it,
    /// which counts the pre-skip among them (the decoder drops that many from the front; RFC 7845
    /// 4); the last page's is `end` instead, which trims the encoder's padding.
    fn flush(&mut self, flags: u8, end: Option<u64>) {
        let packets = std::mem::take(&mut self.pending);
        self.flushed += packets.iter().filter_map(|p| packet_samples(p)).map(u64::from).sum::<u64>();
        let granule = end.unwrap_or(self.flushed);
        self.page(flags, granule as i64, &packets);
    }

    /// Write one page holding whole `packets`, with `flags` and position `granule`.
    fn page(&mut self, flags: u8, granule: i64, packets: &[Vec<u8>]) {
        let lacing: Vec<u8> = packets.iter().flat_map(|p| lacing(p.len())).collect();
        debug_assert!(lacing.len() <= 255, "the writer never puts more than 255 lacing values on a page");
        let start = self.out.len();
        self.out.extend_from_slice(b"OggS");
        self.out.push(0); // version
        self.out.push(flags);
        self.out.extend_from_slice(&granule.to_le_bytes());
        self.out.extend_from_slice(&self.serial.to_le_bytes());
        self.out.extend_from_slice(&self.seq.to_le_bytes());
        self.out.extend_from_slice(&[0; 4]); // the checksum, filled in below
        self.out.push(lacing.len() as u8);
        self.out.extend_from_slice(&lacing);
        for p in packets {
            self.out.extend_from_slice(p);
        }
        let crc = crc32(&self.out[start..]);
        self.out[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
        self.seq += 1;
    }
}

/// One Ogg Opus file as read: its header, its audio packets in order, and the last page's position.
#[derive(Debug, Clone)]
pub struct Stream {
    pub head: Head,
    pub packets: Vec<Vec<u8>>,
    /// The last page's position: the pre-skip plus the length of the sound, in 48 kHz samples.
    pub end_granule: u64,
}

impl Stream {
    /// How long the sound is, in 48 kHz samples (the pre-skip and the trimmed end taken off).
    pub fn samples(&self) -> u64 {
        self.end_granule.saturating_sub(self.head.pre_skip as u64)
    }

    /// How long the sound is, in milliseconds.
    pub fn duration_ms(&self) -> u64 {
        self.samples() * 1000 / SAMPLE_RATE as u64
    }
}

/// Read a whole Ogg Opus file, refusing anything bigger than `max_bytes` and anything not in the
/// shape described at the top of this file. Nothing is decoded here.
pub fn read(bytes: &[u8], max_bytes: usize) -> Result<Stream, String> {
    if bytes.len() > max_bytes {
        return Err(format!("it is {} bytes, more than the {max_bytes} a voice message may be", bytes.len()));
    }
    let mut pos = 0usize;
    let mut seq = 0u32;
    let mut serial = None;
    let mut partial: Option<Vec<u8>> = None;
    // Each finished packet with the numbers of the pages it started and ended on.
    let mut packets: Vec<(Vec<u8>, u32, u32)> = Vec::new();
    let mut partial_start = 0u32;
    let mut last_granule: i64 = 0;
    let mut ended = false;
    let mut packets_on_page0 = 0usize;
    while pos < bytes.len() {
        if ended {
            return Err("it carries data after the page marked as its end".into());
        }
        let page = bytes.get(pos..).filter(|b| b.len() >= PAGE_HEADER).ok_or("it ends in the middle of a page")?;
        if &page[..4] != b"OggS" {
            return Err(format!("no Ogg page where one should start (byte {pos})"));
        }
        if page[4] != 0 {
            return Err(format!("its Ogg version {} is not 0", page[4]));
        }
        let flags = page[5];
        if flags & !(FLAG_CONTINUED | FLAG_FIRST | FLAG_LAST) != 0 {
            return Err("a page carries flags Ogg does not define".into());
        }
        let granule = i64::from_le_bytes(page[6..14].try_into().unwrap_or([0; 8]));
        let page_serial = u32::from_le_bytes(page[14..18].try_into().unwrap_or([0; 4]));
        let page_seq = u32::from_le_bytes(page[18..22].try_into().unwrap_or([0; 4]));
        let crc_stored = u32::from_le_bytes(page[22..26].try_into().unwrap_or([0; 4]));
        let nseg = page[26] as usize;
        let lacing = page.get(PAGE_HEADER..PAGE_HEADER + nseg).ok_or("it ends in the middle of a page")?;
        let body_len: usize = lacing.iter().map(|&l| l as usize).sum();
        let page_len = PAGE_HEADER + nseg + body_len;
        let page = page.get(..page_len).ok_or("it ends in the middle of a page")?;
        let mut check = page.to_vec();
        check[22..26].copy_from_slice(&[0; 4]);
        if crc32(&check) != crc_stored {
            return Err(format!("page {page_seq} is damaged (its checksum does not match)"));
        }
        match serial {
            None => serial = Some(page_serial),
            Some(s) if s != page_serial => return Err("it holds more than one stream".into()),
            Some(_) => {}
        }
        if page_seq != seq {
            return Err(format!("page {seq} is missing (page {page_seq} came instead)"));
        }
        if (flags & FLAG_FIRST != 0) != (seq == 0) {
            return Err("only the first page may be marked as the stream's start".into());
        }
        if (flags & FLAG_CONTINUED != 0) != partial.is_some() {
            return Err(format!("page {seq} does not continue the packet before it as it should"));
        }
        // Take the packets apart by their lacing values.
        let mut body = &page[PAGE_HEADER + nseg..];
        let mut ended_here = 0usize;
        for &l in lacing {
            let (piece, rest) = body.split_at(l as usize);
            body = rest;
            let buf = partial.get_or_insert_with(|| {
                partial_start = seq;
                Vec::new()
            });
            buf.extend_from_slice(piece);
            if buf.len() > MAX_PACKET_BYTES {
                return Err(format!("a packet bigger than {MAX_PACKET_BYTES} bytes"));
            }
            if l < 255 {
                if let Some(p) = partial.take() {
                    packets.push((p, partial_start, seq));
                }
                ended_here += 1;
            }
        }
        if seq == 0 {
            packets_on_page0 = ended_here;
        }
        if ended_here > 0 {
            if granule < last_granule {
                return Err(format!("page {seq}'s position goes backwards"));
            }
            last_granule = granule;
        } else if granule != -1 {
            return Err(format!("page {seq} ends no packet, so its position must be -1"));
        }
        if flags & FLAG_LAST != 0 {
            ended = true;
        }
        pos += page_len;
        seq = seq.checked_add(1).ok_or("too many pages")?;
    }
    if partial.is_some() {
        return Err("its last packet is cut off".into());
    }
    if !ended {
        return Err("it is cut off (no page is marked as its end)".into());
    }
    if packets.len() < 3 {
        return Err("it holds no sound".into());
    }
    let (head_packet, head_start, head_end) = &packets[0];
    if *head_start != 0 || *head_end != 0 || packets_on_page0 != 1 {
        return Err("its identification header is not alone on the first page".into());
    }
    let head = Head::parse(head_packet)?;
    let (tags, tags_start, tags_end) = &packets[1];
    if *tags_start != 1 {
        return Err("its comment header does not start the second page".into());
    }
    check_tags(tags)?;
    let tags_end = *tags_end;
    let mut audio = Vec::with_capacity(packets.len() - 2);
    let mut total: u64 = 0;
    for (p, start, _) in packets.into_iter().skip(2) {
        if start <= tags_end {
            return Err("its sound does not start on a fresh page after the comment header".into());
        }
        let n = packet_samples(&p).ok_or("it holds a packet that is not Opus")?;
        total += n as u64;
        audio.push(p);
    }
    let end = u64::try_from(last_granule).map_err(|_| "its last position is negative")?;
    let pre_skip = head.pre_skip as u64;
    if end <= pre_skip {
        return Err("it holds no sound after its pre-skip".into());
    }
    // Positions count every decoded sample, the pre-skip's included, so the end can be at most all
    // of them.
    if end > total {
        return Err("its last position claims more sound than its packets hold".into());
    }
    Ok(Stream { head, packets: audio, end_granule: end })
}

#[cfg(test)]
#[path = "ogg_opus_tests.rs"]
mod tests;
