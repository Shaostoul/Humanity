// v17-pack-linear.mjs: how long does one pump step spend packing passes? (design v17, D6; the v16 delivery review,
// finding 6, whose orgdel16-pack-time.mjs timed the shipped packer.) Two packers over the same passes (4,513-character
// pass, 3,904-character key, about 8.5 KB carried each; a note carries at most 53,000 bytes):
// v16 (as built): first fit, re-serialising the whole note for every pass it tries, over the whole waiting list, every
//   step (and twice: passesWithin, then packNotes).
// v17: "Packing is linear in the passes waiting; a step packs only the notes it can send": each pass's carried size is
//   reckoned once, notes are filled with a running total, and the step stops after the notes it may send (6 here).
// Both must produce the same first notes (the control). Timings are this machine's. Run: node scripts/v17-pack-linear.mjs
const NOTE_MAX = 53000, MAX_NOTES = 6;
const pass = (i) => ({ pass: '{"v":1,"aud":"united-humanity.us","serial":"' + String(i).padStart(32, '0') + '","until":20980,"sig":"' + 'S'.repeat(4412) + '"}', from: 'k'.repeat(3904) });
const bare = (passes) => JSON.stringify({ v: 1, org: 'a'.repeat(64), objects: [], passes });
function packV16(ps) {
  const notes = [];
  for (const p of ps) { let placed = false; for (const n of notes) { if (bare([...n, p]).length <= NOTE_MAX) { n.push(p); placed = true; break; } } if (!placed) notes.push([p]); }
  return notes;
}
function packV17(ps) {
  const base = bare([]).length; const notes = []; let cur = [], used = base;
  for (const p of ps) {
    const size = JSON.stringify(p).length + 1;                 // reckoned once
    if (cur.length && used + size > NOTE_MAX) { notes.push(cur); if (notes.length === MAX_NOTES) return notes; cur = []; used = base; }
    cur.push(p); used += size;
  }
  if (cur.length) notes.push(cur);
  return notes;
}
const time = (f) => { const t0 = performance.now(); const r = f(); return [performance.now() - t0, r]; };
let control = false, red = false, green = true;
for (const n of [1, 6, 62, 200, 1000]) {
  const ps = Array.from({ length: n }, (_, i) => pass(i));
  const [t16, a] = time(() => { packV16(ps); return packV16(ps); });    // twice a step, as the build calls it
  const [t17, b] = time(() => packV17(ps));
  const same = b.every((note, i) => note.length === a[i].length && note.every((p, j) => p === a[i][j]));
  console.log(`${String(n).padStart(4)} waiting passes: v16 ${t16.toFixed(1)} ms a step (${a.length} notes packed, ${a[0].length} a note); v17 ${t17.toFixed(2)} ms (${b.length} notes, the ones it may send); first notes the same: ${same ? 'yes' : 'NO'}`);
  if (n === 1) control = same; if (n === 1000 && t16 > 1000) red = true; if (!same || t17 > 50) green = false;
}
console.log(`\nSummary: the control packs the same note under both (${control ? 'yes' : 'NO'}); v16 spends more than a second a step at 1,000 passes: ${red ? 'yes (red)' : 'no'}; v17 stays under 50 ms with the same first notes at every size: ${green ? 'yes (green)' : 'NO'}.`);
