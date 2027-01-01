// A dense surface as points with normals, and the nearest point that also faces the same way.
'use strict';
class Surface {
  constructor(P, N, cell = 0.008) {
    this.P = P;
    this.N = N;
    this.c = cell;
    const m = this.m = new Map();
    for (let i = 0; i < P.length / 3; i++) {
      const k = this.key(Math.floor(P[i * 3] / cell), Math.floor(P[i * 3 + 1] / cell), Math.floor(P[i * 3 + 2] / cell));
      const l = m.get(k);
      if (l) l.push(i); else m.set(k, [i]);
    }
  }
  key(x, y, z) { return (x + 512) * 1048576 + (y + 512) * 1024 + (z + 512); }
  near(p, n, r, turn = 0.02) { // turn: metres that a right angle between the normals counts for
    const c = this.c, X = Math.floor(p[0] / c), Y = Math.floor(p[1] / c), Z = Math.floor(p[2] / c), R = Math.ceil(r / c);
    let best = -1, bd = r * r + 1e-12;
    const P = this.P, N = this.N, t2 = turn * turn;
    for (let s = 0; s <= R; s++) {
      if (best >= 0 && (s - 1) * c > Math.sqrt(bd)) break;
      for (let x = -s; x <= s; x++)
        for (let y = -s; y <= s; y++)
          for (let z = -s; z <= s; z++) {
            if (Math.max(Math.abs(x), Math.abs(y), Math.abs(z)) !== s) continue;
            const l = this.m.get(this.key(X + x, Y + y, Z + z));
            if (!l) continue;
            for (const i of l) {
              const nn = N[i * 3] * n[0] + N[i * 3 + 1] * n[1] + N[i * 3 + 2] * n[2];
              if (nn < 0.3) continue;
              const d = (P[i * 3] - p[0]) ** 2 + (P[i * 3 + 1] - p[1]) ** 2 + (P[i * 3 + 2] - p[2]) ** 2 + t2 * (1 - nn);
              if (d < bd) { bd = d; best = i; }
            }
          }
    }
    return best;
  }
}
module.exports = { Surface };
