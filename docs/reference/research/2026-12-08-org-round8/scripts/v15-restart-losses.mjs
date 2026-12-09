// v15-restart-losses.mjs: a device that restarts from a turn, holding a removal row whose loss was undone BEFORE the
// turn: can it match the row's tag and delete it? (design v15, V5 `losses`, D5 *Across volumes*, law LV11; the v14
// delivery review, finding 3, trace D)
//
// Day resolution. Real tags and serials as D1 and D5 define them: the tag key is BLAKE3::derive_key("hum/org-pass-
// tag/v1", seed) (noble's derive mode, as web/shared/held-seal.js:87 calls it), and a tag is the first 16 bytes, as
// hex, of BLAKE3 keyed with it over lp(keeping entry id) and lp(grantee key hex), lp() a 4-byte big-endian length
// then the bytes. A device matches a row by computing the tag of every entry it holds, and of every entry its
// summaries list (D5 *Across volumes*: "a device counts an entry its summaries list as one it holds").
// Trace D: member M removed on day 100 (the person's website, open days 100 to 101, writes the removal row, its
// org_until day 287); M re-admitted on day 110; the turn on day 115; the website's storage is cleared and it
// restarts from the turn on day 140, reads cert_list, and reconciles. M's notes are refused at this person on every
// day the row stands while M is a member again.
//   whole history (control): the website kept its copy, so it holds the removal;
//   v14 Sigma (red): `losses` lists only keys lost in the state at the turn;
//   v15 Sigma: keys lost at any point in the summarised volume or listed in the previous Sigma, each with its
//   keeping entries, whether still in force or since undone.
// Variants: the undo after the turn; two turns (with the previous-Sigma clause, and a red without it); more than
// LOSSES_MAX newer losses (stated: the row stands to its org_until).
// Deterministic. Run from the round-eight folder: node scripts/v15-restart-losses.mjs
import { blake3 } from '../../../../../web/shared/vendor/noble-pq.bundle.js';

const enc = new TextEncoder();
const hex = (u) => Buffer.from(u).toString('hex');
const lp = (s) => { const b = enc.encode(s); const out = new Uint8Array(4 + b.length); new DataView(out.buffer).setUint32(0, b.length); out.set(b, 4); return out; };
const cat = (...a) => { const out = new Uint8Array(a.reduce((n, x) => n + x.length, 0)); let o = 0; for (const x of a) { out.set(x, o); o += x.length; } return out; };
const deriveKey = (ctx, material) => blake3.create({ context: enc.encode(ctx), dkLen: 32 }).update(material).digest();
const seed = new Uint8Array(64).fill(0x5e);
const tagKey = deriveKey('hum/org-pass-tag/v1', seed), serialKey = deriveKey('hum/org-pass-serial/v1', seed);
const tagOf = (entryId, granteeHex) => hex(blake3(cat(lp(entryId), lp(granteeHex)), { key: tagKey })).slice(0, 32);
const ORG = hex(blake3(enc.encode('the founding')));
const M = hex(blake3(enc.encode('member M key'))).repeat(2); // stands in for M's key as lowercase hex
const serialOf = (granteeHex) => hex(blake3(cat(lp(ORG), lp(granteeHex)), { key: serialKey })).slice(0, 32);
const idOf = (s) => hex(blake3(enc.encode(s)));
const LOSSES_MAX = 4096, ORG_UNTIL_DAYS = 187;

// a history: entries with their day and volume; a turn at a day closes a volume
function scenario({ removeDay = 100, undoDay = 110, turnDays = [115], restartDay = 140, newerLosses = 0, newerLossesDay = 112 }) {
  const E = [];
  const removal = { id: idOf('removal of M'), day: removeDay, kind: 'remove', who: M };
  const undo = { id: idOf('M re-admitted'), day: undoDay, kind: 'join', who: M };
  E.push(removal, undo);
  for (let i = 0; i < newerLosses; i++) E.push({ id: idOf('another loss ' + i), day: newerLossesDay + i / 1e4, kind: 'remove', who: idOf('key ' + i) });
  E.sort((a, b) => a.day - b.day);
  const row = { serial: serialOf(M), tag: tagOf(removal.id, M), orgUntil: removeDay + ORG_UNTIL_DAYS };
  return { E, removal, undo, row, turnDays, restartDay };
}
const volumeOf = (day, turnDays) => turnDays.filter((t) => t <= day).length; // 0 = the first volume
function sigmaLosses(E, turnDays, k, rule, prevListed) { // the losses Sigma k lists: Map key -> [keeping entry ids]
  const start = k === 0 ? -Infinity : turnDays[k - 1], end = turnDays[k];
  const inVol = E.filter((e) => e.day >= start && e.day < end), upTo = E.filter((e) => e.day < end);
  const lostAt = new Map(); // key -> keeping entries, the state at the turn
  for (const e of upTo) { if (e.kind === 'remove') lostAt.set(e.who, [e.id]); else lostAt.delete(e.who); }
  let listed = new Map();
  if (rule === 'v14') listed = lostAt;
  else {
    for (const e of inVol) if (e.kind === 'remove') listed.set(e.who, [...(listed.get(e.who) || []), e.id]);
    if (rule === 'v15') for (const [key, ids] of prevListed) if (!listed.has(key)) listed.set(key, ids);
  }
  // keep the newest LOSSES_MAX keys, ranked by their newest keeping entry
  const day = new Map(E.map((e) => [e.id, e.day]));
  const ranked = [...listed.entries()].sort((a, b) => Math.max(...b[1].map((i) => day.get(i))) - Math.max(...a[1].map((i) => day.get(i))));
  return new Map(ranked.slice(0, LOSSES_MAX));
}
function refusedDays(s, mode) {
  const { E, undo, row, turnDays, restartDay } = s;
  // what the restarted website holds: the whole history, or the volume since the newest turn plus the summaries' lists
  const lastTurn = turnDays[turnDays.length - 1];
  let held = new Set();
  if (mode === 'whole') held = new Set(E.filter((e) => e.day < restartDay).map((e) => e.id));
  else {
    for (const e of E) if (e.day >= lastTurn && e.day < restartDay) held.add(e.id);
    let prev = new Map(); const rule = mode;
    for (let k = 0; k < turnDays.length; k++) prev = sigmaLosses(E, turnDays, k, rule, prev);
    for (const ids of prev.values()) for (const i of ids) held.add(i); // the newest summary's list counts as held
  }
  const matches = [...held].some((i) => tagOf(i, M) === row.tag);
  const deletedOn = matches ? restartDay : row.orgUntil + 1; // Reconciling at the restart's first read; else the relay drops it after org_until
  let n = 0; for (let d = undo.day; d < deletedOn; d++) n++;
  return { n, matches, deletedOn };
}
function show(label, s, modes = ['whole', 'v14', 'v15']) {
  console.log(`\n${label}`);
  console.log(`  removal row: serial ${s.row.serial.slice(0, 12)}, tag ${s.row.tag.slice(0, 12)}, org_until day ${s.row.orgUntil}; M a member again from day ${s.undo.day}; turns on day ${s.turnDays.join(' and ')}; restart day ${s.restartDay}`);
  for (const m of modes) {
    const r = refusedDays(s, m);
    const name = { whole: 'whole history (control)', v14: 'red, v14 Sigma (keys lost at the turn)', v15: 'v15 Sigma (lost at any point, or listed before)', v15nocarry: 'red, v15 without "listed in the previous Sigma"' }[m];
    console.log(`  ${name.padEnd(52)} tag matched: ${String(r.matches).padEnd(5)} row deleted day ${r.deletedOn}; M refused ${r.n} days`);
  }
}
console.log(`Tag key and serial key derived from a fixed seed; M's serial ${serialOf(M).slice(0, 16)}; tag of the removal ${tagOf(idOf('removal of M'), M).slice(0, 16)}`);
show('Trace D: removal day 100, undone day 110, turn day 115, restart from the turn day 140', scenario({}));
show('The undo after the turn (removal day 100, turn day 105, undone day 120)', scenario({ turnDays: [105], undoDay: 120 }));
show('Two turns: removal day 100, undone day 110, turns days 115 and 130, restart from the second', scenario({ turnDays: [115, 130] }), ['whole', 'v14', 'v15', 'v15nocarry']);
show(`Stated: more than LOSSES_MAX (${LOSSES_MAX}) newer losses in the volume push M out of the list`, scenario({ newerLosses: LOSSES_MAX }));
