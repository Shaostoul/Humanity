// A small reader for a .blend: its blocks, its DNA (struct layouts), and fields by name. Data only, nothing in it is run.
'use strict';
const { unpacked } = require('./source-files.js');
class Blend {
  constructor(file) {
    const b = this.b = unpacked(file);
    const head = b.toString('latin1', 0, 17);
    let p;
    if (head[7] === '-' || head[7] === '_') { this.large = false; p = 12; } else { this.large = true; p = 17; }
    this.head = head;
    this.blocks = [];
    this.byAddr = new Map();
    while (p < b.length) {
      const code = b.toString('latin1', p, p + 4).replace(/\0/g, '');
      let sdna, old, len, nr, h;
      if (this.large) {
        sdna = b.readInt32LE(p + 4);
        old = b.readBigUInt64LE(p + 8);
        len = Number(b.readBigInt64LE(p + 16));
        nr = Number(b.readBigInt64LE(p + 24));
        h = 32;
      }
      else {
        len = b.readInt32LE(p + 4);
        old = b.readBigUInt64LE(p + 8);
        sdna = b.readInt32LE(p + 16);
        nr = b.readInt32LE(p + 20);
        h = 24;
      }
      const k = { code, sdna, old, len, nr, at: p + h };
      this.blocks.push(k);
      if (old) this.byAddr.set(old, k);
      p += h + len;
      if (code === 'ENDB') break;
      if (code === 'DNA1') this.dna(k);
    }
  }
  dna(k) {
    const b = this.b;
    let p = k.at + 4;
    const s = (n) => {
      const a = [];
      for (let i = 0; i < n; i++) {
        const e = b.indexOf(0, p);
        a.push(b.toString('latin1', p, e));
        p = e + 1;
      }
      while ((p - k.at) % 4) p++;
      return a;
    };
    p += 4;
    let n = b.readInt32LE(p);
    p += 4;
    this.names = s(n);
    p += 4;
    n = b.readInt32LE(p);
    p += 4;
    this.types = s(n);
    p += 4;
    this.size = this.types.map((_, i) => b.readUInt16LE(p + i * 2));
    p += n * 2;
    while ((p - k.at) % 4) p++;
    p += 4;
    n = b.readInt32LE(p);
    p += 4;
    this.structs = [];
    this.byType = {};
    for (let i = 0; i < n; i++) {
      const t = b.readInt16LE(p), m = b.readInt16LE(p + 2);
      p += 4;
      const f = {};
      let o = 0;
      for (let j = 0; j < m; j++, p += 4) {
        const ft = b.readInt16LE(p), nm = this.names[b.readInt16LE(p + 2)];
        const ptr = nm[0] === '*' || nm[0] === '(';
        const dims = [...nm.matchAll(/\[(\d+)\]/g)].reduce((a, x) => a * +x[1], 1);
        const key = nm.replace(/^[*(]+/, '').replace(/[[)].*$/, '');
        f[key] = { o, type: this.types[ft], ptr, n: dims };
        o += (ptr ? 8 : this.size[ft]) * dims;
      }
      const S = { name: this.types[t], f, size: this.size[t] };
      this.structs.push(S);
      this.byType[S.name] = S;
    }
  }
  get(type, at, key) {
    const S = this.byType[type], f = S.f[key];
    if (!f) throw new Error(`${type} has no ${key}: ${Object.keys(S.f).join(' ')}`);
    const b = this.b, q = at + f.o;
    if (f.ptr) return b.readBigUInt64LE(q);
    switch (f.type) { case 'char': return f.n > 1 ? b.toString('latin1', q, b.indexOf(0, q)) : b.readInt8(q); case 'int': return b.readInt32LE(q); case 'float': return f.n > 1 ? Array.from({ length: f.n }, (_, i) => b.readFloatLE(q + i * 4)) : b.readFloatLE(q); case 'short': return b.readInt16LE(q); case 'int8_t': case 'uchar': return b.readInt8(q); case 'int64_t': return Number(b.readBigInt64LE(q)); default: return q; }
  }
  ptr(a) { return this.byAddr.get(a); }
}
module.exports = { Blend };
