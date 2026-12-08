// Voice messages' one format on the website (2026-12-08, docs/design/voice-messages.md):
// web/shared/ogg-opus.js, the twin of the desktop app's src/net/ogg_opus.rs.
//
// Run: node --test scripts/tests/ogg-opus-web.test.js
//
// What it proves:
//  1. The desktop's own file (scripts/tests/fixtures/voice-note-desktop.opus, written by
//     src/net/voice_note_tests.rs `write_the_desktop_fixture`: 200 ms of silence, then 1.5 s of
//     440 Hz) reads with the strict reader as 1,700 ms, and the web's writer, given its packets,
//     writes the very same bytes: the two writers lay out pages alike to the byte.
//  2. The strict reader never changes the bytes it reads, and refuses a damaged file, as
//     ogg_opus.rs does: a changed byte (its checksum),
//     no end-of-stream page, the headers out of place (the identification header sharing its page,
//     sound on the comment header's page), a missing page, data after the end, an end position
//     claiming more than the packets hold or not past the pre-skip, a position on a page that ends
//     no packet, two streams, a cut-off file, one over the size it was given.
//  3. The writer: page 0 is the identification header alone at position 0, the comment header
//     ("HumanityOS") starts page 1, sound starts page 2, at most 50 packets a page, each page's
//     position every sample decoded by its end (the pre-skip's included), the last one's the
//     pre-skip plus the length asked for; what it writes reads back as the same packets. It refuses
//     what ogg_opus.rs `Writer` refuses.
//  4. The WebM reader reads a REAL browser recording (scripts/tests/fixtures/voice-note-chrome.webm:
//     Chrome 156's MediaRecorder, audio/webm;codecs=opus at 12 kbit/s, 1.5 s of a 440 Hz
//     OscillatorNode, recorded 2026-12-08 in the desktop app's browser pane), and the rewrap of it
//     is scripts/tests/fixtures/voice-note-web.opus byte for byte (src/net/voice_note_tests.rs
//     `the_web_fixture_plays` decodes that file and hears 440 Hz). The same recording with its
//     Segment and Cluster sizes unknown (how a recording written as it goes may be), and recordings
//     built here with every lacing (none, Xiph, fixed, EBML), a BlockGroup with DiscardPadding, and
//     no CodecPrivate, give the same packets untouched, and so does one with two Clusters of unknown
//     size (the first ends where the second starts). Anything else is refused.
//
// HOS_WEB_DIR points it at another copy of web/ (used to see each test red).
//
// Seen red 2026-12-08, each break in ogg-opus.js in a copy of web/ named by HOS_WEB_DIR:
//  - PAGE_PACKETS 51: "the writer lays out pages" failed ("sound from page 2, at most 50 packets a
//    page").
//  - the reader not checking for an end-of-stream page: "the strict reader refuses damaged files"
//    failed ("the web's file, no end-of-stream page: refused saying "no page is marked as its end"
//    (said: null)").
//  - the CRC table built with the reflected polynomial 0xedb88320: "the strict reader refuses
//    damaged files" ("the web's file reads"), "a real Chrome recording reads" ("...is this rewrap")
//    and "unknown sizes" failed.
//  - Xiph lacing reading each size one byte short: "recordings built with every lacing" failed ("it
//    holds a frame that is not an Opus packet").
//  - an unknown-size Cluster not ended at the next Segment-level element: "unknown sizes" failed
//    ("an element of unknown size inside a Cluster", the two-Cluster recording).
//  - the page checked through `bytes.slice`, which in Node is a view of a Buffer, not a copy (the
//    reader's own bug, found by this test the same day): "the web's file: reading it never changes
//    the bytes it reads" failed.

"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, "..", "..", "web");
const O = require(path.join(WEB, "shared", "ogg-opus.js"));
const FIX = path.join(__dirname, "fixtures");
const DESKTOP = fs.readFileSync(path.join(FIX, "voice-note-desktop.opus"));
const CHROME = fs.readFileSync(path.join(FIX, "voice-note-chrome.webm"));
const WEB_OGG = fs.readFileSync(path.join(FIX, "voice-note-web.opus"));
const RULES = JSON.parse(fs.readFileSync(path.join(__dirname, "..", "..", "data", "chat", "voice_messages.json"), "utf8"));
const MAX_BYTES = RULES.max_seconds * RULES.max_bytes_per_second;

const same = (a, b) => Buffer.from(a).equals(Buffer.from(b));

/** The pages of an Ogg file: {at, len, flags, granule, serial, seq, lacing, body}. */
function pages(bytes) {
  const b = Buffer.from(bytes);
  const out = [];
  let at = 0;
  while (at < b.length) {
    const nseg = b[at + 26];
    const lacing = [...b.subarray(at + 27, at + 27 + nseg)];
    const bodyLen = lacing.reduce((s, l) => s + l, 0);
    const len = 27 + nseg + bodyLen;
    out.push({
      at, len, flags: b[at + 5], granule: Number(b.readBigInt64LE(at + 6)), serial: b.readUInt32LE(at + 14),
      seq: b.readUInt32LE(at + 18), lacing, body: b.subarray(at + 27 + nseg, at + len),
    });
    at += len;
  }
  return out;
}

/** The packets each page ends ([pageIndex] -> count). */
const packetsEnded = (p) => p.lacing.filter((l) => l < 255).length;

/** One page from its parts, checksum computed. */
function page(flags, granule, serial, seq, packets) {
  const lacing = [];
  for (const p of packets) {
    for (let n = p.length; n >= 255; n -= 255) lacing.push(255);
    lacing.push(p.length % 255);
  }
  return rawPage(flags, granule, serial, seq, lacing, packets);
}

/** One page from its lacing values and body pieces as given (a packet may run on), checksum computed. */
function rawPage(flags, granule, serial, seq, lacing, pieces) {
  const packets = pieces;
  const head = Buffer.alloc(27);
  head.write("OggS", 0, "latin1");
  head[5] = flags;
  head.writeBigInt64LE(BigInt(granule), 6);
  head.writeUInt32LE(serial, 14);
  head.writeUInt32LE(seq, 18);
  head[26] = lacing.length;
  const out = Buffer.concat([head, Buffer.from(lacing), ...packets.map((p) => Buffer.from(p))]);
  out.writeUInt32LE(O.crc32(out), 22);
  return out;
}

/** A copy of `bytes` with page `i`'s header changed by `edit(buf, at)`, its checksum made good again. */
function withPage(bytes, i, edit) {
  const b = Buffer.from(bytes);
  const p = pages(b)[i];
  edit(b, p.at);
  b.writeUInt32LE(0, p.at + 22);
  b.writeUInt32LE(O.crc32(b.subarray(p.at, p.at + p.len)), p.at + 22);
  return b;
}

const refused = (bytes, max) => {
  try {
    O.readOggOpus(bytes, max);
    return null;
  } catch (e) {
    return e.message;
  }
};

// The two header packets as the writers put them.
function headPacket(preSkip, channels = 1) {
  const h = Buffer.alloc(19);
  h.write("OpusHead", 0, "latin1");
  h[8] = 1;
  h[9] = channels;
  h.writeUInt16LE(preSkip, 10);
  h.writeUInt32LE(48000, 12);
  return h;
}
function tagsPacket() {
  const v = Buffer.from("HumanityOS", "latin1");
  const t = Buffer.alloc(8 + 4 + v.length + 4);
  t.write("OpusTags", 0, "latin1");
  t.writeUInt32LE(v.length, 8);
  v.copy(t, 12);
  return t;
}

/** A 20 ms CELT packet (config 31, code 0) of `n` bytes. */
const celt20 = (n, fill = 0x55) => Buffer.concat([Buffer.from([31 << 3]), Buffer.alloc(n - 1, fill)]);

// ── 1. The desktop's own file ───────────────────────────────────────────────

const desktopEmpty = DESKTOP.length === 0;
const WAIT = "scripts/tests/fixtures/voice-note-desktop.opus is still empty: the desktop writes it (`write_the_desktop_fixture`)";

test("the desktop's file reads as 1,700 ms, and the web's writer writes its very bytes", { skip: desktopEmpty ? WAIT : false }, () => {
  const s = O.readOggOpus(DESKTOP, MAX_BYTES);
  assert.equal(s.ms, 1700, "200 ms of silence then 1.5 s of 440 Hz");
  assert.equal(s.samples, 1700 * 48);
  assert.equal(s.head.channels, 1);
  assert.ok(s.head.preSkip > 0, "the encoder's look-ahead is in the header");
  const serial = pages(DESKTOP)[0].serial;
  const again = O.writeOggOpus({ serial, channels: 1, preSkip: s.head.preSkip, packets: s.packets, samples: s.samples });
  assert.ok(same(again, DESKTOP), "the web's writer, given the desktop's packets, writes the desktop's file byte for byte");
});

// ── 2. Damaged files ────────────────────────────────────────────────────────

test("the strict reader refuses damaged files, as the desktop's does", () => {
  for (const [name, good] of [["the web's file", WEB_OGG], ...(desktopEmpty ? [] : [["the desktop's file", DESKTOP]])]) {
    const before = Buffer.from(good);
    assert.equal(refused(good, MAX_BYTES), null, `${name} reads`);
    assert.ok(same(before, good), `${name}: reading it never changes the bytes it reads`);
    const ps = pages(good);
    const last = ps.length - 1;
    const said = (bytes, want, what) => {
      const why = refused(bytes);
      assert.ok(why && why.includes(want), `${name}, ${what}: refused saying "${want}" (said: ${why})`);
    };

    // One byte of sound changed: its page's checksum no longer matches.
    const changed = Buffer.from(good);
    changed[good.length - 3] ^= 0x40;
    said(changed, `page ${last} is damaged`, "a changed byte");
    // The checksum itself changed.
    said(Buffer.from(good).fill(0, ps[0].at + 22, ps[0].at + 23), "page 0 is damaged", "a changed checksum");

    // No page marked as the end.
    said(withPage(good, last, (b, at) => { b[at + 5] &= ~0x04; }), "no page is marked as its end", "no end-of-stream page");
    // Data after the end: the whole last page again.
    said(Buffer.concat([good, good.subarray(ps[last].at)]), "after the page marked as its end", "data after the end");
    // Cut off: the end page missing, or half of it.
    said(good.subarray(0, ps[last].at), "no page is marked as its end", "the last page missing");
    said(good.subarray(0, good.length - 5), "in the middle of a page", "half a page");
    // A missing page in the middle (page 1's number skipped).
    said(withPage(good, 1, (b, at) => b.writeUInt32LE(5, at + 18)), "page 1 is missing", "a missing page");
    // Two streams.
    said(withPage(good, 1, (b, at) => b.writeUInt32LE(ps[0].serial ^ 1, at + 14)), "more than one stream", "two streams");
    // The start flag on a later page.
    said(withPage(good, 1, (b, at) => { b[at + 5] |= 0x02; }), "only the first page", "two starts");
    // The end position claiming more than the packets hold, and one not past the pre-skip.
    const s = O.readOggOpus(good);
    said(withPage(good, last, (b, at) => b.writeBigInt64LE(BigInt(s.endGranule + 960 * 60), at + 6)), "claims more sound", "an end past the packets");
    // With more than one page of sound (the desktop's 1.7 s), an end at the pre-skip is also behind
    // the page before it, and both readers check each page as they come to it, before the end.
    const atPreSkip = last === 2 ? "no sound after its pre-skip" : `page ${last}'s position goes backwards`;
    said(withPage(good, last, (b, at) => b.writeBigInt64LE(BigInt(s.head.preSkip), at + 6)), atPreSkip, "an end at the pre-skip");
    // Over the size it was given.
    assert.ok((refused(good, good.length - 1) || "").includes("more than the"), `${name}: over the size it was given`);

    // The headers out of place, every page checksummed correctly, so only the layout is wrong.
    const head = ps[0].body;
    const tags = ps[1].body;
    const audio = s.packets;
    const serial = ps[0].serial;
    const end = s.endGranule;
    // The identification header sharing page 0 with the comment header.
    said(Buffer.concat([page(0x02, 0, serial, 0, [head, tags]), page(0x04, end, serial, 1, audio)]), "not alone on the first page", "headers on one page");
    // Sound on the comment header's page.
    said(Buffer.concat([page(0x02, 0, serial, 0, [head]), page(0x04, end, serial, 1, [tags, ...audio])]), "does not start on a fresh page", "sound on the comment page");
    // The comment header not starting page 1.
    said(Buffer.concat([page(0x02, 0, serial, 0, [head]), page(0, -1, serial, 1, []), page(0, 0, serial, 2, [tags]), page(0x04, end, serial, 3, audio)]),
      "does not start the second page", "the comment header on page 2");
    // A position on a page that ends no packet: must be -1. Page 2 holds the first 255 bytes of a
    // 300-byte packet (one lacing value of 255: it runs on) under position 0; page 3 ends it.
    const big = Buffer.alloc(300, 1);
    big[0] = 31 << 3;
    const runsOn = (granule) => Buffer.concat([page(0x02, 0, serial, 0, [head]), page(0, 0, serial, 1, [tags]),
      rawPage(0, granule, serial, 2, [255], [big.subarray(0, 255)]),
      rawPage(0x01 | 0x04, 960, serial, 3, [45], [big.subarray(255)])]);
    said(runsOn(0), "page 2 ends no packet, so its position must be -1", "a position on a page that ends no packet");
    assert.ok(!(refused(runsOn(-1)) || "").includes("ends no packet"), `${name}: the same page under position -1 is not refused for its position`);
    // The same layout built right reads (so the checks above are about the layout, not the helper).
    assert.equal(refused(Buffer.concat([page(0x02, 0, serial, 0, [head]), page(0, 0, serial, 1, [tags]), page(0x04, end, serial, 2, audio)])), null,
      `${name}: rebuilt right, it reads`);
  }
  // Not a voice message's header: three channels, mapping family 1.
  const three = Buffer.from(headPacket(312));
  three[9] = 3;
  const sound = [celt20(40), celt20(40)];
  const build = (h) => Buffer.concat([page(0x02, 0, 7, 0, [h]), page(0, 0, 7, 1, [tagsPacket()]), page(0x04, 1920, 7, 2, sound)]);
  assert.match(refused(build(three)), /3 channels/);
  const fam = Buffer.from(headPacket(312));
  fam[18] = 1;
  assert.match(refused(build(fam)), /mapping family 1/);
  assert.equal(refused(build(headPacket(312))), null, "and with a mono family 0 header it reads");
  // A page carrying a position where it ends no packet.
  const cont = Buffer.alloc(300, 2);
  cont[0] = 31 << 3;
  const twoPages = Buffer.concat([
    page(0x02, 0, 7, 0, [headPacket(0)]), page(0, 0, 7, 1, [tagsPacket()]),
    // A packet of 300 bytes over two pages: the first ends none, so its position must be -1.
    (() => {
      const h = Buffer.alloc(27);
      h.write("OggS", 0, "latin1");
      h.writeBigInt64LE(0n, 6);
      h.writeUInt32LE(7, 14);
      h.writeUInt32LE(2, 18);
      h[26] = 1;
      const p = Buffer.concat([h, Buffer.from([255]), cont.subarray(0, 255)]);
      p.writeUInt32LE(O.crc32(p), 22);
      return p;
    })(),
    (() => {
      const h = Buffer.alloc(27);
      h.write("OggS", 0, "latin1");
      h[5] = 0x05;
      h.writeBigInt64LE(960n, 6);
      h.writeUInt32LE(7, 14);
      h.writeUInt32LE(3, 18);
      h[26] = 1;
      const p = Buffer.concat([h, Buffer.from([45]), cont.subarray(255)]);
      p.writeUInt32LE(O.crc32(p), 22);
      return p;
    })(),
  ]);
  assert.match(refused(twoPages), /page 2 ends no packet, so its position must be -1/);
  assert.equal(refused(withPage(twoPages, 2, (b, at) => b.writeBigInt64LE(-1n, at + 6))), null, "with -1 there it reads, the packet put together across pages");
  assert.equal(O.readOggOpus(withPage(twoPages, 2, (b, at) => b.writeBigInt64LE(-1n, at + 6))).packets[0].length, 300);
});

// ── 3. The writer ───────────────────────────────────────────────────────────

test("the writer lays out pages as ogg_opus.rs does, and what it writes reads back the same", () => {
  // 120 packets of 20 ms (2.4 s), three of them big enough to need two lacing values each.
  const packets = Array.from({ length: 120 }, (_, i) => celt20(i % 40 === 7 ? 300 : 30 + (i % 9), i & 0xff));
  const preSkip = 312;
  const samples = 120 * 960 - preSkip - 500; // the last frame's padding trimmed
  const bytes = O.writeOggOpus({ serial: 0xdeadbeef, channels: 1, preSkip, packets, samples });
  const ps = pages(bytes);
  assert.equal(ps[0].flags, 0x02, "page 0: the start");
  assert.equal(ps[0].granule, 0);
  assert.equal(packetsEnded(ps[0]), 1, "holding the identification header alone");
  assert.ok(same(ps[0].body, headPacket(preSkip)), "19 bytes: version 1, mono, the pre-skip, 48 kHz, no gain, family 0");
  assert.equal(ps[1].flags, 0, "page 1");
  assert.equal(ps[1].granule, 0);
  assert.ok(same(ps[1].body, tagsPacket()), "the comment header alone, vendor HumanityOS, no comments");
  assert.deepEqual(ps.slice(2).map(packetsEnded), [50, 50, 20], "sound from page 2, at most 50 packets a page");
  assert.deepEqual(ps.slice(2).map((p) => p.granule), [50 * 960, 100 * 960, preSkip + samples], "positions count every decoded sample; the last trims the padding");
  assert.deepEqual(ps.map((p) => p.flags), [0x02, 0, 0, 0, 0x04], "only the last marked as the end");
  assert.deepEqual(ps.map((p) => p.seq), [0, 1, 2, 3, 4]);
  assert.ok(ps.every((p) => p.serial === 0xdeadbeef));

  const s = O.readOggOpus(bytes);
  assert.equal(s.packets.length, 120);
  assert.ok(s.packets.every((p, i) => same(p, packets[i])), "the same packets, byte for byte");
  assert.equal(s.samples, samples);
  assert.equal(s.ms, Math.floor(samples * 1000 / 48000));

  // A page holds at most 255 lacing values: big packets start a new page before that.
  const fat = Array.from({ length: 10 }, (_, i) => celt20(255 * 40 + i));
  const fps = pages(O.writeOggOpus({ serial: 2, channels: 1, preSkip: 0, packets: fat }));
  assert.ok(fps.every((p) => p.lacing.length <= 255));
  assert.deepEqual(fps.slice(2).map(packetsEnded), [6, 4], "41 lacing values each: six fit a page");

  // The writer's size so far counts the waiting page.
  const w = new O.Writer(3, 1, 0);
  assert.equal(w.isEmpty(), true);
  w.push(celt20(30));
  w.push(celt20(31));
  assert.equal(w.len(), w.finish(1920).length, "len() is the finished size");

  // What ogg_opus.rs `Writer` refuses.
  const r = new O.Writer(4, 1, 312);
  assert.throws(() => r.push(new Uint8Array(0)), /not an Opus packet/);
  assert.throws(() => r.push(Uint8Array.from([0x03, 0x00])), /not an Opus packet/, "a code 3 packet with no frames");
  assert.throws(() => r.push(Uint8Array.from([0x03, 0x31])), /not an Opus packet/, "49 frames: longer than 120 ms");
  assert.throws(() => r.finish(10), /no sound/);
  r.push(celt20(30));
  assert.throws(() => r.finish(0), /no sound/);
  assert.throws(() => r.finish(960), /the packets hold 648/, "more than the packets hold");
  const lone = new O.Writer(5, 1, 0);
  for (let i = 0; i < 51; i++) lone.push(celt20(20));
  assert.throws(() => lone.finish(50 * 960), /before the last page starts/, "the end may not reach back past the page before");
  assert.ok(new O.Writer(5, 1, 0).len() > 0);

  // The packet lengths each TOC says (RFC 6716 3.1).
  assert.equal(O.packetSamples(Uint8Array.from([0 << 3])), 480, "SILK 10 ms");
  assert.equal(O.packetSamples(Uint8Array.from([(3 << 3) | 1])), 5760, "SILK 60 ms, two frames");
  assert.equal(O.packetSamples(Uint8Array.from([(13 << 3) | 3, 0x83])), 2880, "hybrid 20 ms, three frames (Chrome's)");
  assert.equal(O.packetSamples(Uint8Array.from([16 << 3])), 120, "CELT 2.5 ms");
  assert.equal(O.packetSamples(Uint8Array.from([(31 << 3) | 3, 7])), null, "CELT 20 ms x 7: too long");
});

// ── 4. The browser's WebM ───────────────────────────────────────────────────

test("a real Chrome recording reads, and its rewrap is the web's fixture byte for byte", () => {
  const rec = O.readWebmOpus(CHROME);
  assert.equal(rec.channels, 1, "mono, as recorded");
  assert.equal(rec.packets.length, 25, "25 packets");
  assert.ok(rec.packets.every((p) => O.packetSamples(p) === 2880), "of 60 ms each (Chrome's frame size)");
  const out = O.webmToOgg(CHROME, { serial: 1 });
  assert.equal(out.ms, 1500, "1.5 s, as recorded");
  assert.ok(same(out.bytes, WEB_OGG), "scripts/tests/fixtures/voice-note-web.opus is this rewrap");
  const s = O.readOggOpus(WEB_OGG, MAX_BYTES);
  assert.equal(s.ms, 1500);
  assert.ok(s.packets.every((p, i) => same(p, rec.packets[i])), "never re-encoded: the browser's packets, byte for byte");
  // The packets are where the WebM had them (a SimpleBlock's frame is the bytes after its 4-byte head).
  const at = CHROME.indexOf(Buffer.from(rec.packets[0]));
  assert.ok(at > 0 && CHROME[at - 4] === 0x81, "the first packet is the first SimpleBlock's frame, track 1");
});

/** The Chrome file with its Segment's and its Cluster's 8-byte sizes made unknown. */
function unknownSizes(webm) {
  const b = Buffer.from(webm);
  // The IDs followed by an 8-byte size (0x01 ...): the SeekHead also names the Cluster's ID, with no size after it.
  for (const id of [[0x18, 0x53, 0x80, 0x67, 0x01], [0x1f, 0x43, 0xb6, 0x75, 0x01]]) {
    const at = b.indexOf(Buffer.from(id));
    assert.ok(at > 0, "an 8-byte size after the ID");
    b.fill(0xff, at + 5, at + 12);
  }
  return b;
}

test("unknown sizes: the same recording with its Segment and Cluster sizes unknown gives the same packets", () => {
  const u = unknownSizes(CHROME);
  assert.ok(!same(u, CHROME));
  const a = O.readWebmOpus(CHROME);
  const b = O.readWebmOpus(u);
  assert.equal(b.packets.length, a.packets.length, "the Cluster ends at the Cues after it");
  assert.ok(b.packets.every((p, i) => same(p, a.packets[i])));
  assert.ok(same(O.webmToOgg(u, { serial: 1 }).bytes, WEB_OGG));
  // Two Clusters of unknown size: the first ends where the second starts (a Segment-level element),
  // so the second's blocks are read as its own, never taken for something inside the first.
  const frames = a.packets.map((p) => Buffer.from(p));
  const two = O.readWebmOpus(webm(frames.map((fr) => el(0xa3, blockBody([fr], 0))), { split: 10 }));
  assert.equal(two.packets.length, frames.length, "two Clusters of unknown size: every packet");
  assert.ok(two.packets.every((p, i) => same(p, frames[i])), "two Clusters of unknown size: byte for byte, in order");
});

// A small EBML writer, to build recordings with every lacing.
function vsize(n) {
  if (n < 0x7f) return Buffer.from([0x80 | n]);
  if (n < 0x3fff) return Buffer.from([0x40 | (n >> 8), n & 0xff]);
  return Buffer.from([0x10 | ((n >> 24) & 0x0f), (n >> 16) & 0xff, (n >> 8) & 0xff, n & 0xff]);
}
function idBytes(id) {
  const out = [];
  for (let v = id; v > 0; v = Math.floor(v / 256)) out.unshift(v & 0xff);
  return Buffer.from(out);
}
const el = (id, ...body) => { const b = Buffer.concat(body.map((x) => Buffer.isBuffer(x) ? x : Buffer.from(x))); return Buffer.concat([idBytes(id), vsize(b.length), b]); };
const unknownEl = (id, ...body) => Buffer.concat([idBytes(id), Buffer.from([0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]), ...body]);
const uint = (n, len = 1) => { const b = Buffer.alloc(len); for (let i = len - 1; i >= 0; i--) { b[i] = n & 0xff; n = Math.floor(n / 256); } return b; };
const int16 = (n) => { const b = Buffer.alloc(2); b.writeInt16BE(n); return b; };

/** Xiph lacing sizes for all frames but the last. */
const xiph = (sizes) => Buffer.concat(sizes.map((n) => Buffer.concat([Buffer.alloc(Math.floor(n / 255), 255), Buffer.from([n % 255])])));
/** EBML lacing sizes for all frames but the last: the first as a size, the rest as signed differences. */
function ebmlLace(sizes) {
  const parts = [vsize(sizes[0])];
  for (let i = 1; i < sizes.length; i++) {
    const d = sizes[i] - sizes[i - 1];
    parts.push(Math.abs(d) < 63 ? Buffer.from([0x80 | (d + 63)]) : Buffer.from([0x40 | ((d + 8191) >> 8), (d + 8191) & 0xff]));
  }
  return Buffer.concat(parts);
}

/** A block body for track 1 holding `frames` with `lacing` (0 none, 1 Xiph, 2 fixed, 3 EBML). */
function blockBody(frames, lacingKind, keyframe = 0x80) {
  const head = Buffer.concat([Buffer.from([0x81]), int16(0), Buffer.from([keyframe | (lacingKind << 1)])]);
  if (lacingKind === 0) return Buffer.concat([head, frames[0]]);
  const sizes = frames.slice(0, -1).map((f) => f.length);
  const lace = lacingKind === 1 ? xiph(sizes) : lacingKind === 3 ? ebmlLace(sizes) : Buffer.alloc(0);
  return Buffer.concat([head, Buffer.from([frames.length - 1]), lace, ...frames]);
}

/**
 * A WebM like a browser's: header, Segment (unknown size), Tracks, one Cluster (unknown) of `blocks`,
 * or (`split`) two Clusters of unknown size, the second from block `split` on, the way a recording
 * written as it goes is laid out.
 */
function webm(blocks, { priv = headPacket(312), delayNs = 6500000, channels = 1, codec = "A_OPUS", docType = "webm", split = 0 } = {}) {
  const ebml = el(0x1a45dfa3, el(0x4286, uint(1)), el(0x42f7, uint(1)), el(0x4282, docType), el(0x4287, uint(4)), el(0x4285, uint(2)));
  const entry = el(0xae, el(0xd7, uint(1)), el(0x73c5, uint(1234, 2)), el(0x83, uint(2)), el(0x86, codec),
    ...(priv ? [el(0x63a2, priv)] : []), el(0x56aa, uint(delayNs, 4)), el(0xe1, el(0xb5, Buffer.from([0x47, 0x3b, 0x80, 0x00])), el(0x9f, uint(channels))));
  const info = el(0x1549a966, el(0x2ad7b1, uint(1000000, 3)), el(0x4d80, "test"));
  const parts = split ? [blocks.slice(0, split), blocks.slice(split)] : [blocks];
  const clusters = parts.map((bs, i) => unknownEl(0x1f43b675, el(0xe7, uint(i * 1000, 2)), ...bs));
  return Buffer.concat([ebml, unknownEl(0x18538067, info, el(0x1654ae6b, entry), ...clusters, el(0x1c53bb6b, el(0xbb, el(0xb3, uint(0)))))]);
}

test("recordings built with every lacing, a DiscardPadding and no CodecPrivate give the same packets", () => {
  const packets = O.readWebmOpus(CHROME).packets.map((p) => Buffer.from(p));
  // A frame longer than 255 bytes, so Xiph lacing needs a run of 255s, and EBML a two-byte difference.
  const long = Buffer.concat([Buffer.from([(31 << 3)]), Buffer.alloc(600, 9)]);
  const frames = [...packets.slice(0, 6), long, ...packets.slice(6)];
  const simple = (f, kind) => el(0xa3, blockBody(f, kind));
  const want = (rec) => {
    assert.equal(rec.packets.length, frames.length);
    assert.ok(rec.packets.every((p, i) => same(p, frames[i])), "every frame, byte for byte, in order");
  };
  // No lacing: one frame a block.
  want(O.readWebmOpus(webm(frames.map((f) => simple([f], 0)))));
  // Xiph lacing, EBML lacing: several frames a block.
  for (const kind of [1, 3]) {
    want(O.readWebmOpus(webm([simple(frames.slice(0, 5), kind), simple(frames.slice(5, 9), kind), simple(frames.slice(9), kind)])));
  }
  // Fixed-size lacing: frames of one size.
  const even = Array.from({ length: 6 }, (_, i) => celt20(40, i));
  const fixed = O.readWebmOpus(webm([simple(even.slice(0, 4), 2), simple(even.slice(4), 2)]));
  assert.ok(fixed.packets.length === 6 && fixed.packets.every((p, i) => same(p, even[i])), "fixed-size lacing");
  // A BlockGroup with a Block and a DiscardPadding of 10 ms on the last: trimmed from the end.
  const group = el(0xa0, el(0xa1, blockBody([frames[frames.length - 1]], 0, 0)), el(0x75a2, uint(10000000, 4)));
  const withPad = webm([...frames.slice(0, -1).map((f) => simple([f], 0)), group]);
  const r = O.readWebmOpus(withPad);
  want(r);
  assert.equal(r.preSkip, 312, "the pre-skip from CodecPrivate");
  assert.equal(r.discardSamples, 480, "10 ms of padding");
  const total = frames.reduce((s, f) => s + O.packetSamples(f), 0);
  const ogg = O.webmToOgg(withPad, { serial: 9 });
  assert.equal(ogg.samples, total - 312 - 480, "the Ogg's end position trims the pre-skip and the padding");
  // No CodecPrivate: the header from CodecDelay (6.5 ms is 312 samples) and the track's channels.
  const bare = O.readWebmOpus(webm(frames.map((f) => simple([f], 0)), { priv: null }));
  want(bare);
  assert.equal(bare.preSkip, 312);
  assert.equal(bare.channels, 1);
  // Unknown sizes are the builder's own: a Segment and a Cluster of unknown size, ended by the Cues.
  assert.ok(withPad.includes(Buffer.from([0x1f, 0x43, 0xb6, 0x75, 0x01, 0xff])));
});

test("anything not an audio-only Opus WebM is refused", () => {
  const ok = webm([el(0xa3, blockBody([celt20(30)], 0))]);
  assert.doesNotThrow(() => O.readWebmOpus(ok));
  assert.throws(() => O.readWebmOpus(WEB_OGG), /not a WebM file/, "an Ogg file");
  assert.throws(() => O.readWebmOpus(webm([el(0xa3, blockBody([celt20(30)], 0))], { docType: "mkvx" })), /not WebM/);
  assert.throws(() => O.readWebmOpus(webm([el(0xa3, blockBody([celt20(30)], 0))], { codec: "A_VORBIS" })), /no Opus sound track/);
  assert.throws(() => O.readWebmOpus(webm([])), /holds no sound/);
  assert.throws(() => O.readWebmOpus(webm([el(0xa3, blockBody([Buffer.alloc(0)], 0))])), /not an Opus packet/);
  assert.throws(() => O.readWebmOpus(webm([el(0xa3, blockBody([celt20(30)], 0))], { priv: headPacket(312, 3) })), /3 channels/);
  assert.throws(() => O.readWebmOpus(CHROME.subarray(0, CHROME.length - 40)), /./, "cut off in the middle of an element");
  assert.throws(() => O.readWebmOpus(CHROME, 100), /more than 100/, "over the size it was given");
  // A Xiph-laced block whose sizes run past its end.
  const bad = Buffer.concat([Buffer.from([0x81]), int16(0), Buffer.from([0x82, 1, 250]), celt20(20)]);
  assert.throws(() => O.readWebmOpus(webm([el(0xa3, bad)])), /damaged block/);
});
