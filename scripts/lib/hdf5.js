/**
 * hdf5.js: a small reader of HDF5 files, which is what NetCDF-4 files are inside. Enough for the grids that weather services publish: numbers
 * in whole or in packed (deflate, shuffled) blocks, in the file's top folder. It reads no text, no groups and no names of the axes.
 * Written from the published format ("HDF5 File Format Specification Version 3.0", The HDF Group), with no other code.
 *
 *   const file = require('./lib/hdf5').open(path);   file.air.dims   file.air.data()   // a Float64Array, the last axis fastest
 */
const fs = require('fs');
const zlib = require('zlib');

const [SPACE, LINK_INFO, TYPE, LINK, LAYOUT, FILTERS, MORE, SYMBOLS] = [1, 2, 3, 6, 8, 11, 16, 17];

exports.open = file => {
  const b = fs.readFileSync(file);
  if (b.toString('latin1', 1, 4) !== 'HDF') throw new Error(`${file} is no HDF5 file`);
  const u = (o, n) => (n === 8 ? Number(b.readBigUInt64LE(o)) : b.readUIntLE(o, n));
  const tag = o => b.toString('latin1', o, o + 4);

  /** What an object's header says: [kind, where, how long] of each message. */
  const messages = at => {
    const out = [];
    if (tag(at) === 'OHDR') {
      const flags = b[at + 5];
      let o = at + 6 + (flags & 32 ? 16 : 0) + (flags & 16 ? 4 : 0);
      const wide = 1 << (flags & 3);
      const run = (from, end) => {
        while (from + 4 <= end) {
          const [kind, long] = [b[from], u(from + 1, 2)];
          from += 4 + (flags & 4 ? 2 : 0);
          if (kind === MORE) run(u(from, 8) + 4, u(from, 8) + u(from + 8, 8) - 4);
          else out.push([kind, from, long]);
          from += long;
        }
      };
      run(o + wide, o + wide + u(o, wide));
    } else {
      let left = u(at + 2, 2);
      const run = (from, end) => {
        while (from + 8 <= end && left-- > 0) {
          const [kind, long] = [u(from, 2), u(from + 2, 2)];
          from += 8;
          if (kind === MORE) run(u(from, 8), u(from, 8) + u(from + 8, 8));
          else out.push([kind, from, long]);
          from += long;
        }
      };
      run(at + 16, at + 16 + u(at + 8, 4));
    }
    return out;
  };

  /** Where each named thing in the top folder is. */
  const links = {};
  const link = at => {
    const flags = b[at + 1];
    const hard = !(flags & 8) || b[at + 2] === 0;
    let o = at + 2 + (flags & 8 ? 1 : 0) + (flags & 4 ? 8 : 0) + (flags & 16 ? 1 : 0);
    const wide = 1 << (flags & 3);
    const long = u(o, wide);
    o += wide;
    if (hard) links[b.toString('utf8', o, o + long)] = u(o + long, 8);
  };
  /** Many links lie in a heap of growing blocks, found by a tree of their places in it. */
  const manyLinks = (heap, tree) => {
    const o = heap + 110;
    const [across, first, bits, root, rows] = [u(o, 2), u(o + 2, 8), u(o + 18, 2), u(o + 22, 8), u(o + 30, 2)];
    const wide = Math.ceil(bits / 8);
    const place = a => {
      if (rows === 0) return root + a;
      let [base, p] = [0, root + 13 + wide];
      for (let r = 0; r < rows; r++) {
        const size = first * (r < 2 ? 1 : 2 ** (r - 1));
        for (let c = 0; c < across; c++, p += 8, base += size) if (a >= base && a < base + size) return u(p, 8) + a - base;
      }
      throw new Error('a link lies outside its heap');
    };
    const long = u(tree + 10, 2);
    const leaf = (at, many) => {
      for (let i = 0; i < many; i++) link(place(u(at + 6 + i * long + 5, wide)));
    };
    const [depth, top, many] = [u(tree + 12, 2), u(tree + 16, 8), u(tree + 24, 2)];
    leaf(top, many);
    for (let i = 0, p = top + 6 + many * long; depth === 1 && i <= many; i++, p += 9) leaf(u(p, 8), b[p + 8]);
    if (depth > 1) throw new Error('too many things in one folder for this small reader');
  };
  /** The older kind: a tree of name lists. */
  const nameTree = (at, names) => {
    const many = u(at + 6, 2);
    if (tag(at) === 'TREE') {
      for (let i = 0; i < many; i++) nameTree(u(at + 32 + i * 16, 8), names);
      return;
    }
    for (let e = at + 8; e < at + 8 + many * 40; e += 40) {
      const name = names + u(e, 8);
      links[b.toString('utf8', name, b.indexOf(0, name))] = u(e + 8, 8);
    }
  };

  const old = b[8] < 2;
  for (const [kind, at] of messages(old ? u(24 + (b[8] === 1 ? 4 : 0) + 40, 8) : u(36, 8))) {
    if (kind === LINK) link(at);
    if (kind === SYMBOLS) nameTree(u(at, 8), u(u(at + 8, 8) + 24, 8));
    if (kind === LINK_INFO) {
      const o = at + 2 + (b[at + 1] & 1 ? 8 : 0);
      if (u(o, 8) < b.length) manyLinks(u(o, 8), u(o + 8, 8));
    }
  }

  const number = (buf, o, t) => {
    if (t.float) return t.size === 4 ? (t.big ? buf.readFloatBE(o) : buf.readFloatLE(o)) : t.big ? buf.readDoubleBE(o) : buf.readDoubleLE(o);
    if (t.signed) return t.big ? buf.readIntBE(o, t.size) : buf.readIntLE(o, t.size);
    return t.big ? buf.readUIntBE(o, t.size) : buf.readUIntLE(o, t.size);
  };
  const unshuffled = (buf, size) => {
    const many = Math.floor(buf.length / size);
    const out = Buffer.alloc(buf.length);
    for (let i = 0; i < many; i++) for (let k = 0; k < size; k++) out[i * size + k] = buf[k * many + i];
    return out;
  };

  const all = {};
  for (const [name, where] of Object.entries(links)) {
    let [dims, type, layout, filters] = [[], null, null, []];
    for (const [kind, at] of messages(where)) {
      if (kind === SPACE) dims = Array.from({ length: b[at + 1] }, (_, i) => u(at + (b[at] === 1 ? 8 : 4) + i * 8, 8));
      if (kind === TYPE) type = { float: (b[at] & 15) === 1, big: b[at + 1] & 1, signed: b[at + 1] & 8, size: u(at + 4, 4) };
      if (kind === LAYOUT && b[at] === 3) {
        const how = b[at + 1];
        if (how === 0) layout = { whole: at + 4 };
        if (how === 1) layout = { whole: u(at + 2, 8) };
        if (how === 2) layout = { tree: u(at + 3, 8), block: Array.from({ length: b[at + 2] - 1 }, (_, i) => u(at + 11 + i * 4, 4)) };
      }
      if (kind === FILTERS) {
        let o = at + (b[at] === 1 ? 8 : 2);
        for (let i = 0; i < b[at + 1]; i++) {
          const id = u(o, 2);
          const named = b[at] === 1 || id >= 256;
          const long = named ? u(o + 2, 2) : 0;
          o += named ? 4 : 2;
          const many = u(o + 2, 2);
          o += 4 + (b[at] === 1 ? Math.ceil(long / 8) * 8 : long) + many * 4 + (b[at] === 1 && many & 1 ? 4 : 0);
          filters.push(id);
        }
      }
    }
    const data = () => {
      if (!layout) throw new Error(`${name} is laid out in a way this small reader does not know`);
      const out = new Float64Array(dims.reduce((a, c) => a * c, 1));
      // An axis nobody wrote numbers for has no place in the file.
      if (layout.whole >= b.length) return out;
      if (layout.whole !== undefined) return out.map((_, i) => number(b, layout.whole + i * type.size, type));
      const [axes, block] = [dims.length, layout.block];
      const inBlock = block.reduce((a, c) => a * c, 1);
      const unpack = (at, packed, corner) => {
        let buf = b.subarray(at, at + packed);
        for (const id of [...filters].reverse()) {
          if (id === 1) buf = zlib.inflateSync(buf);
          else if (id === 2) buf = unshuffled(buf, type.size);
          else if (id !== 3) throw new Error(`${name} is packed in a way this small reader does not know (${id})`);
        }
        for (let i = 0; i < inBlock; i++) {
          let [rest, to, step, inside] = [i, 0, 1, true];
          for (let k = axes - 1; k >= 0; k--) {
            const p = corner[k] + (rest % block[k]);
            rest = Math.floor(rest / block[k]);
            inside = inside && p < dims[k];
            to += p * step;
            step *= dims[k];
          }
          if (inside) out[to] = number(buf, i * type.size, type);
        }
      };
      const walk = at => {
        const long = 8 + 8 * (axes + 1);
        for (let i = 0, o = at + 24; i < u(at + 6, 2); i++, o += long + 8) {
          const child = u(o + long, 8);
          if (b[at + 5] > 0) walk(child);
          else unpack(child, u(o, 4), dims.map((_, k) => u(o + 8 + k * 8, 8)));
        }
      };
      walk(layout.tree);
      return out;
    };
    all[name] = { dims, data };
  }
  return all;
};
