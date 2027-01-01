// One mesh object of the .blend: its points (metres, Y up, facing +Z, as our bodies), its quads, and its multires grids.
'use strict';
const { Blend } = require('./blend-dna.js'), L = require('./source-files.js');
const B = new Blend(L.BLEND);
const LAYER = { 42: 'CD_MDISPS?' };
function layers(at, key) {
  const o = B.get('Mesh', at, key), S = 'CustomData';
  const list = B.ptr(B.get(S, o, 'layers'));
  const n = B.get(S, o, 'totlayer');
  const out = [];
  const sz = B.byType.CustomDataLayer.size;
  for (let i = 0; i < n; i++) {
    const q = list.at + i * sz;
    const d = B.get('CustomDataLayer', q, 'data');
    out.push({ type: B.get('CustomDataLayer', q, 'type'), name: B.get('CustomDataLayer', q, 'name'), block: d ? B.ptr(d) : null });
  }
  return out;
}
function read(name) {
  const ob = B.blocks.find((k) => k.code === 'OB' && B.get('ID', k.at, 'name').slice(2) === name),
    me = B.ptr(B.get('Object', ob.at, 'data'));
  const nv = B.get('Mesh', me.at, 'totvert'), np = B.get('Mesh', me.at, 'totpoly'), nl = B.get('Mesh', me.at, 'totloop');
  const v = layers(me.at, 'vdata'), l = layers(me.at, 'ldata'), pd = layers(me.at, 'pdata');
  const pos = v.find((x) => x.name === 'position'), cv = l.find((x) => x.name === '.corner_vert');
  const off = B.ptr(B.get('Mesh', me.at, 'poly_offset_indices'));
  const loc = B.get('Object', ob.at, 'loc'), size = B.get('Object', ob.at, 'size'), rot = B.get('Object', ob.at, 'rot');
  const P = new Float64Array(nv * 3);
  for (let i = 0; i < nv; i++) {
    const q = pos.block.at + i * 12, x = B.b.readFloatLE(q), y = B.b.readFloatLE(q + 4), z = B.b.readFloatLE(q + 8);
    P[i * 3] = x * size[0];
    P[i * 3 + 1] = z * size[2];
    P[i * 3 + 2] = -y * size[1];
  }
  const C = new Int32Array(nl);
  for (let i = 0; i < nl; i++) C[i] = B.b.readInt32LE(cv.block.at + i * 4);
  const F = [];
  for (let i = 0; i < np; i++) {
    const a = B.b.readInt32LE(off.at + i * 4), e = B.b.readInt32LE(off.at + i * 4 + 4);
    F.push([...C.subarray(a, e)]);
  }
  const mods = [];
  let m = B.get('Object', ob.at, 'modifiers');
  let mk = B.ptr(B.b.readBigUInt64LE(m));
  while (mk) {
    const S = B.structs[mk.sdna];
    mods.push(S.name);
    const first = Object.keys(S.f)[0];
    if (S.name === 'MultiresModifierData')
      mods.push(['lvl', 'sculptlvl', 'renderlvl', 'totlvl', 'uv_smooth', 'quality', 'flags'].map((k) => k + '=' + (S.f[k] ? B.get(S.name, mk.at, k) : '?')).join(' '));
    mk = B.ptr(B.b.readBigUInt64LE(mk.at));
  }
  const md = l.find((x) => x.block && B.structs[x.block.sdna] && B.structs[x.block.sdna].name === 'MDisps');
  let disps = null;
  if (md) {
    const sz = B.byType.MDisps.size;
    disps = (c) => {
      const q = md.block.at + c * sz;
      const t = B.get('MDisps', q, 'totdisp'), d = B.ptr(B.get('MDisps', q, 'disps'));
      return { t, level: B.get('MDisps', q, 'level'), at: d ? d.at : 0 };
    };
  }
  return {
    name,
    P,
    F,
    C,
    loc,
    size,
    rot,
    mods,
    disps,
    buf: B.b,
    layers: { v: v.map((x) => x.name + ':' + x.type), l: l.map((x) => x.name + ':' + x.type), p: pd.map((x) => x.name + ':' + x.type) } };
}
module.exports = { read };
if (require.main === module)
  for (const s of ['female', 'male']) {
    const m = read(`GEO-body_${s}_realistic`);
    const lo = [9, 9, 9], hi = [-9, -9, -9];
    for (let i = 0; i < m.P.length; i++) { lo[i % 3] = Math.min(lo[i % 3], m.P[i]); hi[i % 3] = Math.max(hi[i % 3], m.P[i]); }
    const sides = {};
    m.F.forEach((f) => (sides[f.length] = (sides[f.length] || 0) + 1));
    console.log(s, 'box', lo.map((x) => x.toFixed(3)).join(' '), '..', hi.map((x) => x.toFixed(3)).join(' '), 'loc', m.loc, 'size', m.size, 'rot', m.rot, sides, m.mods, JSON.stringify(m.layers));
    if (m.disps) {
      const h = {};
      for (let c = 0; c < m.C.length; c++) { const d = m.disps(c); h[d.t + '/' + d.level] = (h[d.t + '/' + d.level] || 0) + 1; }
      console.log('grids', h);
    }
  }
