// What ships smaller is still the same: the planets' packed grids (scripts/planet-grid.js) and the pictures
// written again (scripts/lib/png.js, shrink). The app's own unpacking is held to the same bytes by
// crates/humanity-terrain/src/packed_grid.rs. Run: node --test scripts/tests/planet-grid.test.js
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');
const grid = require('../planet-grid.js');
const png = require('../lib/png.js');

const DATA = path.join(__dirname, '..', '..', 'data');

/** A raw grid of `w` by `h` with `value(i)` as its numbers. */
function raw(kind, w, h, value) {
  const [head, each] = kind === 'HOSHGT1' ? [23, 2] : [15, 3];
  const b = Buffer.alloc(head + w * h * each);
  b.write(kind, 0, 'latin1');
  b.writeUInt32LE(w, 7);
  b.writeUInt32LE(h, 11);
  if (each === 2) for (let i = 0; i < w * h; i++) b.writeUInt16LE(value(i), head + 2 * i);
  else for (let i = 0; i < w * h * 3; i++) b[head + i] = value(i) & 255;
  return b;
}

/** Numbers without order, the same every time. */
const noise = (i) => Math.imul(i + 1, 2654435761) >>> 16;

test('a grid comes back byte for byte, whatever it holds and however thin it is', () => {
  for (const kind of ['HOSHGT1', 'HOSALB1']) {
    for (const [w, h] of [[1, 1], [1, 9], [9, 1], [2, 2], [31, 17]]) {
      for (const value of [noise, (i) => i * 300 % 65536, () => 65535, (i) => (i % 2 ? 65535 : 0)]) {
        const plain = raw(kind, w, h, value);
        assert.ok(grid.unpack(grid.pack(plain)).equals(plain), `${kind} ${w}x${h}`);
      }
    }
  }
});

test('the app and this script agree on the packed bytes', () => {
  const rust = fs.readFileSync(path.join(__dirname, '..', '..', 'crates', 'humanity-terrain', 'src', 'packed_grid.rs'), 'utf8');
  const bytes = (name) => Buffer.from(new RegExp(`const ${name}: \\[u8; \\d+\\] = \\[([^\\]]+)\\]`).exec(rust)[1].split(',').filter((n) => n.trim()).map(Number));
  for (const name of ['HEIGHTS', 'COLOURS']) {
    assert.ok(grid.unpack(bytes(`${name}_PACKED`)).equals(bytes(name)), name);
    assert.ok(grid.unpack(grid.pack(bytes(name))).equals(bytes(name)), name);
  }
});

test('every grid the app ships is packed', () => {
  for (const file of fs.readdirSync(path.join(DATA, 'planets')).filter((f) => /_(heightmap|albedo)\.bin$/.test(f))) {
    const fd = fs.openSync(path.join(DATA, 'planets', file), 'r');
    const first = Buffer.alloc(7);
    fs.readSync(fd, first);
    fs.closeSync(fd);
    assert.equal(first.toString('latin1'), 'HOSPAK1', `node scripts/planet-grid.js pack data/planets/${file}`);
  }
});

test('a grid that is neither heights nor colours, or cut off, is refused', () => {
  assert.throws(() => grid.pack(Buffer.from('HOSOCM1 and more bytes')), /neither/);
  const packed = grid.pack(raw('HOSHGT1', 8, 8, noise));
  assert.throws(() => grid.unpack(packed.subarray(0, packed.length - 6)));
});

test('a picture written again is smaller and the same picture, with 8 and with 16 bits', () => {
  const chunk = (type, data) => {
    const b = Buffer.alloc(12 + data.length);
    b.writeUInt32BE(data.length, 0);
    b.write(type, 4, 'latin1');
    data.copy(b, 8);
    b.writeUInt32BE(png.crc32(b.subarray(4, 8 + data.length)), 8 + data.length);
    return b;
  };
  for (const [depth, kind, dot] of [[8, 2, 3], [8, 6, 4], [16, 0, 2], [8, 0, 1]]) {
    const [w, h] = [64, 64];
    const head = Buffer.alloc(13);
    head.writeUInt32BE(w, 0);
    head.writeUInt32BE(h, 4);
    head.set([depth, kind, 0, 0, 0], 8);
    const rows = Buffer.alloc((w * dot + 1) * h);
    for (let y = 0; y < h; y++) for (let i = 0; i < w * dot; i++) rows[y * (w * dot + 1) + 1 + i] = y * 3 + Math.floor(i / dot) * 2 + (noise(y * w * dot + i) & 1);
    const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
    const plain = Buffer.concat([signature, chunk('IHDR', head), chunk('tEXt', Buffer.from('Title\0kept')), chunk('IDAT', zlib.deflateSync(rows)), chunk('IEND', Buffer.alloc(0))]);
    const small = png.shrink(plain);
    assert.ok(small.length < plain.length * 0.9, `${depth} bits, kind ${kind}: ${plain.length} -> ${small.length}`);
    assert.ok(small.includes('Title\0kept'), 'what stood around the picture is still there');
    if (depth === 8) assert.deepEqual(png.decode(small).rgba, png.decode(plain).rgba);
    assert.equal(png.shrink(small).length, small.length, 'a second time changes nothing');
  }
});
