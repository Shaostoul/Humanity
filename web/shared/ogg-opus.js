// ── ogg-opus.js ───────────────────────────────────────────────────────────
// Voice messages' one format on the website (2026-12-08, docs/design/voice-messages.md; the format
// scan is docs/reference/research/2026-12-08-voice-message-encoding/). The twin of the desktop
// app's src/net/ogg_opus.rs: the same Ogg Opus pages written, the same strict reader. The shared
// fixtures in scripts/tests/fixtures/ (voice-note-desktop.opus, voice-note-web.opus,
// voice-note-chrome.webm) hold the two to the same files: scripts/tests/ogg-opus-web.test.js here,
// src/net/ogg_opus_tests.rs and src/net/voice_note_tests.rs there.
//
// Three parts, no DOM, so Node runs all of it:
//
// 1. A READER FOR THE BROWSER'S RECORDING. MediaRecorder records `audio/webm;codecs=opus` in every
//    engine that records Opus at all, and only Firefox records Ogg. So the website records WebM
//    (Matroska) and takes the Opus packets out of it as they are: the EBML header, the Segment (its
//    size may be unknown: a recording is written as it goes), the Opus track's TrackEntry (CodecID
//    A_OPUS, CodecPrivate holding the OpusHead, CodecDelay), then every Cluster (unknown sizes too)
//    with its SimpleBlocks, and BlockGroups whose Block may carry a DiscardPadding (the padding of
//    the last frame), in any lacing.
// 2. THE WRITER, page for page what ogg_opus.rs `Writer` writes: one stream; page 0 holds only the
//    identification header ("OpusHead"), marked as the stream's start, at position 0; the comment
//    header ("OpusTags", vendor "HumanityOS", no comments) starts page 1; audio starts on a fresh
//    page, at most PAGE_PACKETS (50) packets a page; each page's position is every 48 kHz sample
//    decoded by the end of it, the pre-skip's among them; the last page is marked as the end and its
//    position is the pre-skip plus the real length, which trims the last frame's padding (RFC 7845
//    4.4). The checksum is CRC-32 with the polynomial 0x04c11db7, MSB first, nothing reflected.
// 3. THE STRICT READER, ogg_opus.rs `read` rule for rule: one serial number, pages numbered from 0
//    with none missing, every checksum, the headers in place, positions that only grow (and -1 on a
//    page where no packet ends), an end-of-stream page and nothing after it, an end position past
//    the pre-skip and within what the packets hold. A file that breaks one is refused whole, never
//    half played. How long it is: (end position - pre-skip) / 48 ms.
//
// The rewrap (webmToOgg) never re-encodes: the bytes of every Opus packet the browser's encoder made
// are the bytes in the Ogg file. No WebAssembly, nothing downloaded.
//
// A classic script in the browser (HosOggOpus lands on window), a CommonJS module under Node.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** Opus always runs at 48 kHz inside Ogg: every position counts 48 kHz samples (RFC 7845 4). */
  const SAMPLE_RATE = 48000;
  /** The longest one Opus packet can be: 120 ms (RFC 6716 3.2.5). */
  const MAX_PACKET_SAMPLES = 5760;
  /** The biggest packet either reader takes: bounds a hostile file (one page's 255 x 255 lacing, rounded). */
  const MAX_PACKET_BYTES = 61440;
  /** Packets the writer puts on one page: one second of 20 ms packets (RFC 7845 6). */
  const PAGE_PACKETS = 50;
  /** The vendor string the writer puts in the comment header. */
  const VENDOR = 'HumanityOS';

  const PAGE_HEADER = 27;
  const FLAG_CONTINUED = 0x01;
  const FLAG_FIRST = 0x02;
  const FLAG_LAST = 0x04;

  // ── The Ogg page checksum ──

  const CRC_TABLE = (() => {
    const t = new Uint32Array(256);
    for (let i = 0; i < 256; i++) {
      let r = (i << 24) >>> 0;
      for (let bit = 0; bit < 8; bit++) r = (r & 0x80000000) ? (((r << 1) ^ 0x04c11db7) >>> 0) : ((r << 1) >>> 0);
      t[i] = r;
    }
    return t;
  })();

  /** The Ogg page checksum of `bytes` (start at zero, no reflection, nothing XORed at the end). */
  function crc32(bytes) {
    let crc = 0;
    for (let i = 0; i < bytes.length; i++) crc = ((crc << 8) ^ CRC_TABLE[((crc >>> 24) ^ bytes[i]) & 0xff]) >>> 0;
    return crc >>> 0;
  }

  /**
   * The 48 kHz samples one Opus packet holds, from its first byte, the TOC (RFC 6716 3.1), and for a
   * code 3 packet the frame count after it. null for anything that is not a packet: empty, a code 3
   * packet with no count or no frames, or one longer than 120 ms. As ogg_opus.rs `packet_samples`.
   */
  function packetSamples(packet) {
    if (!packet || packet.length < 1) return null;
    const toc = packet[0];
    const config = toc >> 3;
    let perFrame;
    if (config <= 11) perFrame = [480, 960, 1920, 2880][config % 4]; // SILK: 10, 20, 40, 60 ms
    else if (config <= 15) perFrame = [480, 960][config % 2]; // hybrid: 10, 20 ms
    else perFrame = [120, 240, 480, 960][config % 4]; // CELT: 2.5, 5, 10, 20 ms
    let frames;
    switch (toc & 3) {
      case 0: frames = 1; break;
      case 1: case 2: frames = 2; break;
      default: {
        if (packet.length < 2) return null;
        frames = packet[1] & 0x3f;
        if (frames === 0) return null;
      }
    }
    const samples = perFrame * frames;
    return samples <= MAX_PACKET_SAMPLES ? samples : null;
  }

  // ── The two header packets ──

  const asciiBytes = (s) => Uint8Array.from(s, (c) => c.charCodeAt(0));
  const OPUS_HEAD = asciiBytes('OpusHead');
  const OPUS_TAGS = asciiBytes('OpusTags');
  const startsWith = (b, magic) => b.length >= magic.length && magic.every((c, i) => b[i] === c);

  /** The identification header: 19 bytes, version 1, channel mapping family 0. */
  function headBytes(head) {
    const h = new Uint8Array(19);
    const dv = new DataView(h.buffer);
    h.set(OPUS_HEAD, 0);
    h[8] = 1; // version 1
    h[9] = head.channels;
    dv.setUint16(10, head.preSkip, true);
    dv.setUint32(12, head.inputRate >>> 0, true);
    dv.setInt16(16, head.outputGainQ8, true);
    h[18] = 0; // mapping family 0: mono or stereo, no table
    return h;
  }

  /**
   * Read an identification header. `strict` (an Ogg file's, ogg_opus.rs `Head::parse`): exactly the
   * 19 bytes family 0 has. Not strict (a WebM's CodecPrivate): extra bytes after them are let be.
   */
  function parseHead(p, strict) {
    if (!p || p.length < 19 || !startsWith(p, OPUS_HEAD)) throw new Error('its first packet is not an Opus identification header');
    if (p[8] >> 4 !== 0) throw new Error(`its Opus header version ${p[8]} is newer than this app reads`);
    const channels = p[9];
    if (channels < 1 || channels > 2) throw new Error(`it has ${channels} channels; a voice message has one or two`);
    if (p[18] !== 0) throw new Error(`it uses channel mapping family ${p[18]}; a voice message uses 0`);
    if (strict && p.length !== 19) throw new Error('its identification header has extra bytes a family 0 header never has');
    const dv = new DataView(p.buffer, p.byteOffset, p.byteLength);
    return { channels, preSkip: dv.getUint16(10, true), inputRate: dv.getUint32(12, true), outputGainQ8: dv.getInt16(16, true) };
  }

  /** The comment header: the vendor and no comments. */
  function tagsBytes() {
    const vendor = asciiBytes(VENDOR);
    const t = new Uint8Array(8 + 4 + vendor.length + 4);
    const dv = new DataView(t.buffer);
    t.set(OPUS_TAGS, 0);
    dv.setUint32(8, vendor.length, true);
    t.set(vendor, 12);
    dv.setUint32(12 + vendor.length, 0, true);
    return t;
  }

  /** A comment header's shape: the magic, then a vendor and comments whose lengths all fit. */
  function checkTags(p) {
    const bad = () => new Error('its comment header is damaged');
    if (p.length < 16 || !startsWith(p, OPUS_TAGS)) throw new Error('its second packet is not an Opus comment header');
    const dv = new DataView(p.buffer, p.byteOffset, p.byteLength);
    const len = (at) => { if (at + 4 > p.length) throw bad(); return dv.getUint32(at, true); };
    let at = 12 + len(8);
    const count = len(at);
    at += 4;
    for (let i = 0; i < count; i++) {
      at = at + 4 + len(at);
      if (at > p.length) throw bad();
    }
    if (at > p.length) throw bad();
  }

  /** Lacing values for one packet: as many 255s as fit, then the rest (0 when it divides evenly). */
  function lacing(len) {
    const out = new Array(Math.floor(len / 255)).fill(255);
    out.push(len % 255);
    return out;
  }

  // ── The writer ──

  /**
   * Writes one Ogg Opus file, a packet at a time: ogg_opus.rs `Writer`, page for page. `opts`:
   * `inputRate` (default 48000) and `outputGainQ8` (default 0), which a rewrap copies from the
   * recording's own header so it sounds as recorded.
   */
  class Writer {
    constructor(serial, channels, preSkip, opts) {
      this.parts = [];
      this.size = 0;
      this.serial = serial >>> 0;
      this.seq = 0;
      this.preSkip = preSkip;
      this.samples = 0; // every packet pushed, the waiting ones included
      this.flushed = 0; // the packets already written out on pages
      this.pending = [];
      const o = opts || {};
      const head = { channels, preSkip, inputRate: o.inputRate == null ? SAMPLE_RATE : o.inputRate, outputGainQ8: o.outputGainQ8 || 0 };
      this.page(FLAG_FIRST, 0, [headBytes(head)]);
      this.page(0, 0, [tagsBytes()]);
    }

    /** Add one Opus packet. Refused when it is not one (by its first byte) or is too big. */
    push(packet) {
      const n = packetSamples(packet);
      if (n === null) throw new Error('not an Opus packet');
      if (packet.length > MAX_PACKET_BYTES) throw new Error(`an Opus packet of ${packet.length} bytes is too big`);
      const lacingNow = this.pending.reduce((s, p) => s + Math.floor(p.length / 255) + 1, 0);
      if (this.pending.length && (this.pending.length >= PAGE_PACKETS || lacingNow + Math.floor(packet.length / 255) + 1 > 255)) this.flush(0, null);
      this.pending.push(Uint8Array.from(packet));
      this.samples += n;
    }

    /** The file's size so far, the packets not yet on a page counted with their page's header. */
    len() {
      const waiting = this.pending.reduce((s, p) => s + p.length + Math.floor(p.length / 255) + 1, 0);
      return this.size + (this.pending.length ? PAGE_HEADER + waiting : 0);
    }

    /** Is the file still only its two headers? */
    isEmpty() {
      return this.samples === 0;
    }

    /** The samples pushed so far less the pre-skip: how long the sound is if it stopped now. */
    soundSamples() {
      return Math.max(0, this.samples - this.preSkip);
    }

    /**
     * End the file. `samples` is how long the real sound is (after the pre-skip), so the encoder's
     * padding after it is trimmed. Refused when there is no sound, or when `samples` claims more
     * than the packets hold or would end before the last page starts.
     */
    finish(samples) {
      if (!this.pending.length || !(samples > 0)) throw new Error('there is no sound to write');
      const end = this.preSkip + samples;
      if (end > this.samples) throw new Error(`${samples} samples were asked for, and the packets hold ${this.soundSamples()}`);
      if (end <= this.flushed) throw new Error(`${samples} samples would end before the last page starts`);
      this.flush(FLAG_LAST, end);
      const out = new Uint8Array(this.size);
      let at = 0;
      for (const p of this.parts) { out.set(p, at); at += p.length; }
      this.parts = null;
      return out;
    }

    /** Write the waiting packets as one page, its position every sample decoded by its end (or `end`). */
    flush(flags, end) {
      const packets = this.pending;
      this.pending = [];
      for (const p of packets) this.flushed += packetSamples(p) || 0;
      this.page(flags, end == null ? this.flushed : end, packets);
    }

    /** One page holding whole `packets`, with `flags` and position `granule`. */
    page(flags, granule, packets) {
      const lace = [];
      for (const p of packets) for (const l of lacing(p.length)) lace.push(l);
      const body = packets.reduce((s, p) => s + p.length, 0);
      const page = new Uint8Array(PAGE_HEADER + lace.length + body);
      const dv = new DataView(page.buffer);
      page.set(asciiBytes('OggS'), 0);
      page[4] = 0; // version
      page[5] = flags;
      // The position as a little-endian 64-bit number (whole and below 2^53 here).
      dv.setUint32(6, granule % 4294967296, true);
      dv.setUint32(10, Math.floor(granule / 4294967296), true);
      dv.setUint32(14, this.serial, true);
      dv.setUint32(18, this.seq, true);
      // The checksum (bytes 22-25) stays zero until it is computed below.
      page[26] = lace.length;
      page.set(lace, PAGE_HEADER);
      let at = PAGE_HEADER + lace.length;
      for (const p of packets) { page.set(p, at); at += p.length; }
      dv.setUint32(22, crc32(page), true);
      this.parts.push(page);
      this.size += page.length;
      this.seq += 1;
    }
  }

  /** A whole file from its packets at once: {serial, channels, preSkip, inputRate, outputGainQ8, packets, samples}. */
  function writeOggOpus(o) {
    const w = new Writer(o.serial == null ? 1 : o.serial, o.channels || 1, o.preSkip || 0, o);
    for (const p of o.packets) w.push(p);
    return w.finish(o.samples == null ? w.soundSamples() : o.samples);
  }

  // ── The strict reader ──

  /**
   * Read a whole Ogg Opus file, refusing anything bigger than `maxBytes` and anything not in the
   * shape at the top of this file (an Error saying why). Nothing is decoded here. Returns
   * {head: {channels, preSkip, inputRate, outputGainQ8}, packets, endGranule, samples, ms}.
   */
  function readOggOpus(input, maxBytes) {
    const bytes = input instanceof Uint8Array ? input : new Uint8Array(input);
    if (maxBytes != null && bytes.length > maxBytes) throw new Error(`it is ${bytes.length} bytes, more than the ${maxBytes} a voice message may be`);
    const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    let pos = 0;
    let seq = 0;
    let serial = null;
    let partial = null; // the packet being put together, as a list of pieces
    let partialLen = 0;
    let partialStart = 0;
    const packets = []; // [bytes, first page, last page]
    let lastGranule = 0;
    let ended = false;
    let packetsOnPage0 = 0;
    while (pos < bytes.length) {
      if (ended) throw new Error('it carries data after the page marked as its end');
      if (bytes.length - pos < PAGE_HEADER) throw new Error('it ends in the middle of a page');
      if (bytes[pos] !== 0x4f || bytes[pos + 1] !== 0x67 || bytes[pos + 2] !== 0x67 || bytes[pos + 3] !== 0x53) throw new Error(`no Ogg page where one should start (byte ${pos})`);
      if (bytes[pos + 4] !== 0) throw new Error(`its Ogg version ${bytes[pos + 4]} is not 0`);
      const flags = bytes[pos + 5];
      if (flags & ~(FLAG_CONTINUED | FLAG_FIRST | FLAG_LAST)) throw new Error('a page carries flags Ogg does not define');
      const lo = dv.getUint32(pos + 6, true);
      const hi = dv.getInt32(pos + 10, true);
      const granule = (hi === -1 && lo === 0xffffffff) ? -1 : hi * 4294967296 + lo;
      const pageSerial = dv.getUint32(pos + 14, true);
      const pageSeq = dv.getUint32(pos + 18, true);
      const crcStored = dv.getUint32(pos + 22, true);
      const nseg = bytes[pos + 26];
      if (bytes.length - pos < PAGE_HEADER + nseg) throw new Error('it ends in the middle of a page');
      const lace = bytes.subarray(pos + PAGE_HEADER, pos + PAGE_HEADER + nseg);
      let bodyLen = 0;
      for (const l of lace) bodyLen += l;
      const pageLen = PAGE_HEADER + nseg + bodyLen;
      if (bytes.length - pos < pageLen) throw new Error('it ends in the middle of a page');
      // A copy to zero the checksum field in: never the caller's bytes. (A Node Buffer's slice is
      // a view, not a copy, so `bytes.slice` here once wrote zeros into the file being read.)
      const check = new Uint8Array(bytes.subarray(pos, pos + pageLen));
      check[22] = 0; check[23] = 0; check[24] = 0; check[25] = 0;
      if (crc32(check) !== crcStored) throw new Error(`page ${pageSeq} is damaged (its checksum does not match)`);
      if (serial === null) serial = pageSerial;
      else if (serial !== pageSerial) throw new Error('it holds more than one stream');
      if (pageSeq !== seq) throw new Error(`page ${seq} is missing (page ${pageSeq} came instead)`);
      if (((flags & FLAG_FIRST) !== 0) !== (seq === 0)) throw new Error("only the first page may be marked as the stream's start");
      if (((flags & FLAG_CONTINUED) !== 0) !== (partial !== null)) throw new Error(`page ${seq} does not continue the packet before it as it should`);
      // Take the packets apart by their lacing values.
      let at = pos + PAGE_HEADER + nseg;
      let endedHere = 0;
      for (const l of lace) {
        const piece = bytes.subarray(at, at + l);
        at += l;
        if (partial === null) { partial = []; partialLen = 0; partialStart = seq; }
        partial.push(piece);
        partialLen += l;
        if (partialLen > MAX_PACKET_BYTES) throw new Error(`a packet bigger than ${MAX_PACKET_BYTES} bytes`);
        if (l < 255) {
          const whole = new Uint8Array(partialLen);
          let w = 0;
          for (const pc of partial) { whole.set(pc, w); w += pc.length; }
          packets.push([whole, partialStart, seq]);
          partial = null;
          endedHere += 1;
        }
      }
      if (seq === 0) packetsOnPage0 = endedHere;
      if (endedHere > 0) {
        if (granule < lastGranule) throw new Error(`page ${seq}'s position goes backwards`);
        lastGranule = granule;
      } else if (granule !== -1) {
        throw new Error(`page ${seq} ends no packet, so its position must be -1`);
      }
      if (flags & FLAG_LAST) ended = true;
      pos += pageLen;
      seq += 1;
      if (seq > 0xffffffff) throw new Error('too many pages');
    }
    if (partial !== null) throw new Error('its last packet is cut off');
    if (!ended) throw new Error('it is cut off (no page is marked as its end)');
    if (packets.length < 3) throw new Error('it holds no sound');
    const [headPacket, headStart, headEnd] = packets[0];
    if (headStart !== 0 || headEnd !== 0 || packetsOnPage0 !== 1) throw new Error('its identification header is not alone on the first page');
    const head = parseHead(headPacket, true);
    const [tags, tagsStart, tagsEnd] = packets[1];
    if (tagsStart !== 1) throw new Error('its comment header does not start the second page');
    checkTags(tags);
    const audio = [];
    let total = 0;
    for (const [p, start] of packets.slice(2)) {
      if (start <= tagsEnd) throw new Error('its sound does not start on a fresh page after the comment header');
      const n = packetSamples(p);
      if (n === null) throw new Error('it holds a packet that is not Opus');
      total += n;
      audio.push(p);
    }
    if (lastGranule < 0) throw new Error('its last position is negative');
    const end = lastGranule;
    if (end <= head.preSkip) throw new Error('it holds no sound after its pre-skip');
    // Positions count every decoded sample, the pre-skip's included, so the end is at most all of them.
    if (end > total) throw new Error('its last position claims more sound than its packets hold');
    const samples = end - head.preSkip;
    return { head, packets: audio, endGranule: end, samples, ms: Math.floor(samples * 1000 / SAMPLE_RATE) };
  }

  // ── The browser's WebM (Matroska) recording ──

  const ID = {
    EBML: 0x1a45dfa3, DOC_TYPE: 0x4282,
    SEGMENT: 0x18538067, SEEK_HEAD: 0x114d9b74, INFO: 0x1549a966, TRACKS: 0x1654ae6b, CUES: 0x1c53bb6b,
    TAGS: 0x1254c367, CHAPTERS: 0x1043a770, ATTACHMENTS: 0x1941a469, CLUSTER: 0x1f43b675,
    TRACK_ENTRY: 0xae, TRACK_NUMBER: 0xd7, TRACK_TYPE: 0x83, CODEC_ID: 0x86, CODEC_PRIVATE: 0x63a2,
    CODEC_DELAY: 0x56aa, AUDIO: 0xe1, CHANNELS: 0x9f, SAMPLING_FREQUENCY: 0xb5,
    TIMECODE: 0xe7, SIMPLE_BLOCK: 0xa3, BLOCK_GROUP: 0xa0, BLOCK: 0xa1, DISCARD_PADDING: 0x75a2,
  };
  /** Elements that end a Cluster of unknown size: the next thing at the Segment's level. */
  const SEGMENT_LEVEL = new Set([ID.CLUSTER, ID.CUES, ID.TAGS, ID.CHAPTERS, ID.ATTACHMENTS, ID.INFO, ID.TRACKS, ID.SEEK_HEAD, ID.EBML, ID.SEGMENT]);

  /** An element ID at `pos`: {id, len} (the marker bit kept, as the Matroska tables write IDs). */
  function readId(b, pos) {
    if (pos >= b.length) throw new Error('it ends in the middle of an element');
    const first = b[pos];
    let len = 1;
    while (len <= 4 && !(first & (0x80 >> (len - 1)))) len++;
    if (len > 4) throw new Error(`a damaged element ID at byte ${pos}`);
    if (pos + len > b.length) throw new Error('it ends in the middle of an element');
    let id = 0;
    for (let i = 0; i < len; i++) id = id * 256 + b[pos + i];
    return { id, len };
  }

  /** A variable-size number at `pos`: {value, len, unknown} (all value bits set: an unknown size). */
  function readVint(b, pos) {
    if (pos >= b.length) throw new Error('it ends in the middle of an element');
    const first = b[pos];
    let len = 1;
    while (len <= 8 && !(first & (0x80 >> (len - 1)))) len++;
    if (len > 8) throw new Error(`a damaged size at byte ${pos}`);
    if (pos + len > b.length) throw new Error('it ends in the middle of an element');
    let value = first & (0xff >> len);
    let allOnes = value === (0xff >> len);
    for (let i = 1; i < len; i++) {
      value = value * 256 + b[pos + i];
      if (b[pos + i] !== 0xff) allOnes = false;
    }
    return { value, len, unknown: allOnes };
  }

  const uintOf = (b, s, e) => { let v = 0; for (let i = s; i < e; i++) v = v * 256 + b[i]; return v; };
  const intOf = (b, s, e) => {
    if (e <= s) return 0;
    let v = uintOf(b, s, e);
    if (b[s] & 0x80) v -= Math.pow(2, 8 * (e - s));
    return v;
  };
  const textOf = (b, s, e) => { let t = ''; for (let i = s; i < e && b[i] !== 0; i++) t += String.fromCharCode(b[i]); return t; };

  /** The children of the element whose body is b[start, end): calls `fn(id, bodyStart, bodyEnd)`. */
  function eachChild(b, start, end, fn) {
    let pos = start;
    while (pos < end) {
      const { id, len } = readId(b, pos);
      const size = readVint(b, pos + len);
      const body = pos + len + size.len;
      if (size.unknown) throw new Error('an element of unknown size where only a Segment or a Cluster may have one');
      const bodyEnd = body + size.value;
      if (bodyEnd > end) throw new Error('an element runs past the one holding it');
      fn(id, body, bodyEnd);
      pos = bodyEnd;
    }
  }

  /** The frames one Block or SimpleBlock body holds: {track, frames: [Uint8Array]}. */
  function blockFrames(b, start, end) {
    const track = readVint(b, start);
    let pos = start + track.len + 2; // the track, then a 16-bit time relative to the Cluster's
    if (pos >= end) throw new Error('a damaged block');
    const flags = b[pos++];
    const lacingKind = (flags >> 1) & 3;
    if (lacingKind === 0) return { track: track.value, frames: [b.subarray(pos, end)] };
    if (pos >= end) throw new Error('a damaged block');
    const count = b[pos++] + 1;
    const sizes = [];
    if (lacingKind === 1) {
      // Xiph lacing: each size but the last as a run of 255s and the rest.
      for (let i = 0; i < count - 1; i++) {
        let size = 0;
        let v;
        do {
          if (pos >= end) throw new Error('a damaged block');
          v = b[pos++];
          size += v;
        } while (v === 255);
        sizes.push(size);
      }
    } else if (lacingKind === 3) {
      // EBML lacing: the first size, then each next as a signed difference from the one before.
      const first = readVint(b, pos);
      pos += first.len;
      let size = first.value;
      sizes.push(size);
      for (let i = 1; i < count - 1; i++) {
        const d = readVint(b, pos);
        pos += d.len;
        size += d.value - (Math.pow(2, 7 * d.len - 1) - 1);
        if (size < 0) throw new Error('a damaged block');
        sizes.push(size);
      }
    } else {
      // Fixed-size lacing: every frame the same size.
      if ((end - pos) % count) throw new Error('a damaged block');
      for (let i = 0; i < count - 1; i++) sizes.push((end - pos) / count);
    }
    const used = sizes.reduce((s, n) => s + n, 0);
    if (pos + used > end) throw new Error('a damaged block');
    sizes.push(end - pos - used);
    const frames = [];
    for (const n of sizes) { frames.push(b.subarray(pos, pos + n)); pos += n; }
    return { track: track.value, frames };
  }

  /**
   * Take the Opus packets out of an audio-only WebM recording, as they are. Returns {channels,
   * preSkip, inputRate, outputGainQ8, packets, discardSamples} (`discardSamples`: the padding the
   * last block says to drop from its end), or an Error saying why it cannot.
   */
  function readWebmOpus(input, maxBytes) {
    const b = input instanceof Uint8Array ? input : new Uint8Array(input);
    if (maxBytes != null && b.length > maxBytes) throw new Error(`the recording is ${b.length} bytes, more than ${maxBytes}`);
    // The EBML header: a WebM or Matroska file.
    const h = readId(b, 0);
    if (h.id !== ID.EBML) throw new Error('it is not a WebM file');
    const hs = readVint(b, h.len);
    const hBody = h.len + hs.len;
    if (hs.unknown || hBody + hs.value > b.length) throw new Error('its EBML header is damaged');
    let docType = '';
    eachChild(b, hBody, hBody + hs.value, (id, s, e) => { if (id === ID.DOC_TYPE) docType = textOf(b, s, e); });
    if (docType !== 'webm' && docType !== 'matroska') throw new Error(`it is a ${docType || 'nameless'} file, not WebM`);
    // The Segment, whose size a recording written as it goes may not know.
    let pos = hBody + hs.value;
    const seg = readId(b, pos);
    if (seg.id !== ID.SEGMENT) throw new Error('it has no Segment after its header');
    const ss = readVint(b, pos + seg.len);
    pos += seg.len + ss.len;
    const segEnd = ss.unknown ? b.length : Math.min(b.length, pos + ss.value);
    const tracks = [];
    const blocks = []; // {track, frames, discardNs}
    while (pos < segEnd) {
      const { id, len } = readId(b, pos);
      const size = readVint(b, pos + len);
      const body = pos + len + size.len;
      if (id === ID.CLUSTER) {
        // A Cluster of unknown size ends where the next Segment-level element starts.
        const limit = size.unknown ? segEnd : body + size.value;
        if (limit > segEnd) throw new Error('a Cluster runs past the Segment');
        let at = body;
        while (at < limit) {
          const c = readId(b, at);
          if (size.unknown && SEGMENT_LEVEL.has(c.id)) break;
          const cs = readVint(b, at + c.len);
          if (cs.unknown) throw new Error('an element of unknown size inside a Cluster');
          const cBody = at + c.len + cs.len;
          const cEnd = cBody + cs.value;
          if (cEnd > limit) throw new Error('an element runs past its Cluster');
          if (c.id === ID.SIMPLE_BLOCK) {
            blocks.push(Object.assign(blockFrames(b, cBody, cEnd), { discardNs: 0 }));
          } else if (c.id === ID.BLOCK_GROUP) {
            let block = null;
            let discardNs = 0;
            eachChild(b, cBody, cEnd, (gid, gs, ge) => {
              if (gid === ID.BLOCK) block = blockFrames(b, gs, ge);
              else if (gid === ID.DISCARD_PADDING) discardNs = intOf(b, gs, ge);
            });
            if (block) blocks.push(Object.assign(block, { discardNs }));
          }
          at = cEnd;
        }
        pos = at;
        continue;
      }
      if (size.unknown) throw new Error('an element of unknown size where only a Segment or a Cluster may have one');
      const end = body + size.value;
      if (end > segEnd) throw new Error('an element runs past the Segment');
      if (id === ID.TRACKS) {
        eachChild(b, body, end, (tid, ts, te) => {
          if (tid !== ID.TRACK_ENTRY) return;
          const t = { number: 0, type: 0, codec: '', priv: null, delayNs: 0, channels: 0 };
          eachChild(b, ts, te, (eid, es, ee) => {
            if (eid === ID.TRACK_NUMBER) t.number = uintOf(b, es, ee);
            else if (eid === ID.TRACK_TYPE) t.type = uintOf(b, es, ee);
            else if (eid === ID.CODEC_ID) t.codec = textOf(b, es, ee);
            else if (eid === ID.CODEC_PRIVATE) t.priv = b.subarray(es, ee); // read only: a view is enough
            else if (eid === ID.CODEC_DELAY) t.delayNs = uintOf(b, es, ee);
            else if (eid === ID.AUDIO) eachChild(b, es, ee, (aid, as, ae) => { if (aid === ID.CHANNELS) t.channels = uintOf(b, as, ae); });
          });
          tracks.push(t);
        });
      }
      pos = end;
    }
    const opus = tracks.find((t) => t.codec === 'A_OPUS' && (t.type === 2 || t.type === 0));
    if (!opus) throw new Error('it holds no Opus sound track');
    // The header from CodecPrivate (the OpusHead the encoder wrote); without one, from the track.
    let head;
    if (opus.priv && opus.priv.length) {
      head = parseHead(opus.priv, false);
    } else {
      const channels = opus.channels || 1;
      if (channels < 1 || channels > 2) throw new Error(`it has ${channels} channels; a voice message has one or two`);
      head = { channels, preSkip: Math.round(opus.delayNs * SAMPLE_RATE / 1e9), inputRate: SAMPLE_RATE, outputGainQ8: 0 };
    }
    const packets = [];
    let lastDiscardNs = 0;
    for (const blk of blocks) {
      if (blk.track !== opus.number) continue;
      for (const f of blk.frames) {
        if (packetSamples(f) === null) throw new Error('it holds a frame that is not an Opus packet');
        if (f.length > MAX_PACKET_BYTES) throw new Error('it holds a frame too big to be an Opus packet');
        packets.push(f);
      }
      // Only the last block's padding can be said in Ogg (its end position); one in the middle of
      // a recording does not happen in practice and is let be.
      lastDiscardNs = blk.discardNs > 0 ? blk.discardNs : 0;
    }
    if (!packets.length) throw new Error('it holds no sound');
    return Object.assign(head, { packets, discardSamples: Math.round(lastDiscardNs * SAMPLE_RATE / 1e9) });
  }

  /** A random stream serial number (only has to differ between streams in one file). */
  function randomSerial() {
    const c = root.crypto;
    if (c && typeof c.getRandomValues === 'function') return c.getRandomValues(new Uint32Array(1))[0];
    return Math.floor(Math.random() * 4294967296) >>> 0;
  }

  /**
   * Rewrap a WebM Opus recording into Ogg Opus, the packets untouched. `opts`: {maxBytes (of the
   * recording), serial}. Returns {bytes, samples, ms}, the file read back by the strict reader, or
   * an Error saying why it cannot.
   */
  function webmToOgg(input, opts) {
    const o = opts || {};
    const rec = readWebmOpus(input, o.maxBytes);
    const w = new Writer(o.serial == null ? randomSerial() : o.serial, rec.channels, rec.preSkip, rec);
    for (const p of rec.packets) w.push(p);
    // The last block's padding trims the end, never back past the page before it: the last packet
    // keeps at least one sample, which also keeps the end after the last page's start.
    const last = packetSamples(rec.packets[rec.packets.length - 1]);
    const discard = Math.min(rec.discardSamples, last - 1);
    const samples = w.soundSamples() - discard;
    if (!(samples > 0)) throw new Error('it holds no sound after its pre-skip');
    const bytes = w.finish(samples);
    const read = readOggOpus(bytes);
    return { bytes, samples: read.samples, ms: read.ms };
  }

  const api = {
    SAMPLE_RATE, MAX_PACKET_SAMPLES, MAX_PACKET_BYTES, PAGE_PACKETS, VENDOR,
    crc32, packetSamples, parseHead, Writer, writeOggOpus, readOggOpus, readWebmOpus, webmToOgg,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosOggOpus = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
