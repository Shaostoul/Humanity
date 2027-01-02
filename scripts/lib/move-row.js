// Everybody's movement, as the relay passes it on, in bytes: the same format as crates/humanity-core/src/move_row.rs,
// which says why and what each byte is. For the scripted players (second-player.js, load-test.js); both languages are
// held to tests/fixtures/move_rows.json (scripts/tests/move-row.test.js and move_row_tests.rs).
"use strict";

const KIND = 2;
const ACROSS = 512;
const UP = 256;
const ROUND_ACROSS = 1 << 19;
const ROUND_UP = 1 << 18;
const TICKS = 5000;
const PACE_STEPS = 50;
/** Stands for a pace before the numbers of those who were crowded out. */
const CROWDED_OUT = 255;
const TAU = 2 * Math.PI;

/** What the 19 bits hold, metres. */
const COMES_ROUND_M = 1024;
/** Steps a metre round a ring of `round` metres (0: no ring): its places come round a whole number of times on the way. */
const along = (round) => (round >= 100 && round < 1e7 ? (ROUND_ACROSS * Math.max(1, Math.floor(round / COMES_ROUND_M))) / round : ACROSS);
/** The message's first byte, and how far right round the ring, before its rows. */
const HEAD = 5;

const mod = (v, n) => ((v % n) + n) % n;
/** `raw`, the low part of a number of steps that comes round at `round`, as the metres nearest to `near`. */
function nearest(raw, perMetre, round, near) {
  const here = Math.round(near * perMetre);
  const off = mod(raw - here, round);
  return (here + (off >= round / 2 ? off - round : off)) / perMetre;
}

/** Is this message (its first byte) one of these? */
const isMoves = (buf, start = 0) => buf[start] === KIND;

/** Call `fn(at, everyS)` for each row of the message in `buf` from `start` to `end`, `at` where the row starts; returns
 *  how many there were. Reads nothing of a row but its length, so a crowd can count a hundred thousand a second. */
function eachRow(buf, start, end, fn) {
  let n = 0;
  let at = start + HEAD;
  while (at + 3 <= end) {
    const every = buf[at] / PACE_STEPS;
    const stop = Math.min(end, at + 3 + buf.readUInt16LE(at + 1));
    if (buf[at] === CROWDED_OUT) {
      at = stop;
      continue;
    }
    at += 3;
    while (at < stop) {
      const row = at;
      at += 2;
      const flags = buf[at] & 7;
      while (buf[at++] & 0x80);
      at += 9 + (flags & 1 ? 2 : 0) + (flags & 2 ? 1 : 0);
      if (flags & 4) at += 1 + buf[at];
      if (at > stop) return n;
      fn && fn(row, every);
      n++;
    }
  }
  return n;
}

/** Who the message says was crowded out: still near, but so many are nearer that no more rows about them come for now. Who they
 *  are is not said again when they do. */
function crowdedOut(buf, start = 0, end = buf.length) {
  const out = [];
  for (let at = start + HEAD; at + 3 <= end; ) {
    const ids = buf[at] === CROWDED_OUT;
    const stop = Math.min(end, at + 3 + buf.readUInt16LE(at + 1));
    for (at += 3; ids && at < stop; ) {
      let id = 0;
      for (let by = 1; at < stop; by *= 128) {
        id += (buf[at] & 0x7f) * by;
        if (!(buf[at++] & 0x80)) {
          out.push(id);
          break;
        }
      }
    }
    at = stop;
  }
  return out;
}

/** The sender's clock in a row, seconds, and how often it comes round. */
const clockAt = (buf, row) => buf.readUInt16LE(row) / TICKS;
const CLOCK_ROUND_S = 65536 / TICKS;

/** Every row of a message to somebody at `me`: `{player_id, position, rotation, velocity, timestamp, every_s, stance?,
 *  pitch?, act?}`. `timestamp` comes round every CLOCK_ROUND_S; `pitch` in degrees, up positive. */
function read(buf, me, start = 0, end = buf.length) {
  const out = [];
  if (end - start < HEAD) return out;
  const round = along(buf.readFloatLE(start + 1));
  eachRow(buf, start, end, (row, every_s) => {
    let at = row + 2;
    let head = 0;
    for (let by = 1; ; by *= 128) {
      head += (buf[at] & 0x7f) * by;
      if (!(buf[at++] & 0x80)) break;
    }
    const low = buf.readUInt32LE(at);
    const high = buf.readUIntLE(at + 4, 3);
    const look = buf.readUInt16LE(at + 7);
    at += 9;
    const yaw = ((look & 0x1ff) / 512) * TAU;
    const velocity = [0, 0, 0];
    if (head & 1) {
      const speed = buf[at] / 10;
      const way = (buf[at + 1] / 256) * TAU;
      velocity[0] = speed * Math.sin(way);
      velocity[2] = speed * Math.cos(way);
      at += 2;
    }
    if (head & 2) velocity[1] = buf.readInt8(at++) / 10;
    out.push({
      player_id: Math.floor(head / 8),
      position: [
        nearest(low & 0x7ffff, ACROSS, ROUND_ACROSS, me[0]),
        nearest(high >>> 6, UP, ROUND_UP, me[1]),
        nearest((low >>> 19) | ((high & 0x3f) << 13), round, ROUND_ACROSS, me[2]),
      ],
      rotation: [0, Math.sin(yaw / 2), 0, Math.cos(yaw / 2)],
      velocity,
      timestamp: clockAt(buf, row),
      every_s,
      pitch: ((look >>> 9) - 64) * 1.5,
      ...(head & 4 ? JSON.parse(buf.toString("utf8", at + 1, at + 1 + buf[at])) : {}),
    });
  });
  return out;
}

/** Reads one connection's messages: `read` with each person's clock counted on past where it comes round, as the app's
 *  reader does (its first stamp is 100). */
class Reader {
  constructor() {
    this.clocks = new Map(); // by number: [the clock as it came last, what it stands for]
  }
  read(buf, me) {
    const rows = read(buf, me);
    for (const r of rows) {
      const [was, at] = this.clocks.get(r.player_id) || [r.timestamp, 100];
      const on = mod(r.timestamp - was + CLOCK_ROUND_S / 2, CLOCK_ROUND_S) - CLOCK_ROUND_S / 2;
      this.clocks.set(r.player_id, [r.timestamp, at + on]);
      r.timestamp = at + on;
    }
    return rows;
  }
}

/** One row, as the relay writes it on a ring of `round` metres (for the tests of whatever reads them). */
function pack({ player_id, position: [x, y, z], rotation = [0, 0, 0, 1], velocity: [vx, vy, vz] = [0, 0, 0], timestamp = 0, pitch = 0, ...more }, round = 0) {
  const speed = Math.min(255, Math.round(Math.hypot(vx, vz) * 10));
  const climb = Math.max(-127, Math.min(127, Math.round(vy * 10)));
  const text = Object.keys(more).length ? Buffer.from(JSON.stringify(more)) : Buffer.alloc(0);
  const out = [];
  const u16 = (v) => out.push(v & 0xff, (v >>> 8) & 0xff);
  u16(mod(Math.round(timestamp * TICKS), 65536));
  let head = player_id * 8 + (speed > 0 ? 1 : 0) + (climb !== 0 ? 2 : 0) + (text.length ? 4 : 0);
  for (; head >= 128; head = Math.floor(head / 128)) out.push((head % 128) | 0x80);
  out.push(head);
  const across = (v, perMetre) => mod(Math.round(v * perMetre), ROUND_ACROSS);
  const [sx, sz, sy] = [across(x, ACROSS), across(z, along(round)), mod(Math.round(y * UP), ROUND_UP)];
  const low = (sx | ((sz & 0x1fff) << 19)) >>> 0;
  const high = (sz >>> 13) | (sy << 6);
  out.push(low & 0xff, (low >>> 8) & 0xff, (low >>> 16) & 0xff, low >>> 24, high & 0xff, (high >>> 8) & 0xff, (high >>> 16) & 0xff);
  const facing = mod(Math.round(((2 * Math.atan2(rotation[1], rotation[3])) / TAU) * 512), 512);
  u16(facing | (Math.max(0, Math.min(127, Math.round(pitch / 1.5 + 64))) << 9));
  if (speed) out.push(speed, mod(Math.round((Math.atan2(vx, vz) / TAU) * 256), 256));
  if (climb) out.push(climb & 0xff);
  if (text.length) out.push(text.length);
  return Buffer.concat([Buffer.from(out), text]);
}

/** One message: `paces` is a list of [seconds until the next row at the longest, packed rows], `out` whoever was crowded out. */
function message(paces, round = 0, out = []) {
  const head = Buffer.alloc(HEAD, KIND);
  head.writeFloatLE(round, 1);
  const parts = [head];
  for (const [everyS, rows] of paces) {
    const all = Buffer.concat(rows);
    parts.push(Buffer.from([Math.round(everyS * PACE_STEPS), all.length & 0xff, all.length >>> 8]), all);
  }
  const ids = [];
  for (let id of out) {
    for (; id >= 128; id = Math.floor(id / 128)) ids.push((id % 128) | 0x80);
    ids.push(id);
  }
  if (out.length) parts.push(Buffer.from([CROWDED_OUT, ids.length & 0xff, ids.length >>> 8, ...ids]));
  return Buffer.concat(parts);
}

module.exports = { KIND, CLOCK_ROUND_S, isMoves, eachRow, crowdedOut, clockAt, read, Reader, pack, message };
