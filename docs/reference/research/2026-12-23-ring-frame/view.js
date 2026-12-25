// view.js (2026-12-23): what share of the view gets through the two roofs of README.md, with their gutters and columns as thick as they are.
// It reruns the band roof research's open-view.js (2026-12-18-band-roof-forms), which took a gutter as a line with no depth, with 2.85 m of
// depth, and with the columns in the way. Run: node view.js
const fs = require('fs'), path = require('path');
let src = fs.readFileSync(path.join(__dirname, '..', '2026-12-18-band-roof-forms', 'open-view.js'), 'utf8').replace(/\r\n/g, '\n');
const swap = (a, b) => { if (src.split(a).length !== 2) throw new Error('open-view.js has changed: ' + a); src = src.replace(a, b); };
swap('const h = rise / span * P,', 'const h = P === 74 ? 18.5 : 36,');                                        // the rises the frame is sized for
swap('const nowInside = z < roofZ(((x % P) + P) % P);', `const nowInside = z < roofZ(((x % P) + P) % P), q = ((x % P) + P) % P;
      if (nowInside && z < gutterH && z > gutterH - 2.85 && (q < 1 || q > P - 1)) { T = 0; break; }          // a gutter 2 m wide and 2.85 m deep
      if (nowInside && z < gutterH - 2.85 && Math.floor(x / P) !== Math.floor((x - c * step) / P)) T *= 1 - (P === 74 ? 1.6 : 2) / 28.5; // a row of columns`);
swap('function roundRing(e, kind, glass) {', 'function roundRing(e, kind, glass, which) {');
swap('const t = turned[0], x0', 'const t = turned[which], x0');
src = src.slice(0, src.indexOf("console.log('\\n=== 2.")) + src.slice(src.indexOf('// ---- 3. Round the ring'), src.indexOf('// Below about 14 degrees a line round the ring'));
new Function('console', src + `
const gf = glassKinds['coated 2 um, laminated (4 surfaces)'], show = (x) => (x === null ? 'the floor, through the air' : pct(x));
console.log('toward the open end, share that passes: a vault over each street / over every third');
for (const e of E) console.log(e + ' deg: ' + turned.map((t) => pct(trace(e, t.P, t.roofZ, t.normalAt, t.opaqueAt, gf, t.dBar, false))).join(' / '));
console.log('round the ring, to its far side:');
for (const e of [20, 30, 45, 60, 89]) console.log(e + ' deg: ' + [0, 1].map((w) => show(roundRing(e, 'turned', gf, w))).join(' / '));
`)({ log: (...a) => { if (/^toward|^round|deg: /.test(a[0]) && !/up:/.test(a[0])) console.log(...a); } });
