// v14-volume-summary.mjs: is the volume summary a function of the volume page's past, the same on two
// honest devices, and is the volume page itself the same object byte for byte? (design v14, 5.10 V3-V5)
//
// A model of the summary's SCOPE and ENCODING, not of the rules: the fold below is a small stand-in that,
// like the real one, depends only on the set it folds (a topological order, ties by id). What it checks:
//   1. Sigma read off H(after) (the volume page's after and its past), canonically encoded, hashes the same on
//      two devices whatever order entries arrived in and whatever else each one stores (green).
//   2. Red: the same state written with a naive encoder (JSON of maps built in arrival order) differs.
//   3. Red: Sigma read off "everything this device stores" differs between two honest devices.
//   4. The volume page: built from one after on two devices of one keeper with FIPS 204's deterministic
//      ML-DSA-65 (the website's noble call with extraEntropy: false; Rust already signs this way,
//      crates/humanity-protocol/src/pq_crypto.rs:102-107; byte-equality of the two libraries is asserted by
//      scripts/tests/pq-cross.test.js:82 and crates/humanity-protocol/src/pq_cross_tests.rs:189, and both run the
//      ACVP ML-DSA-65 deterministic vectors, test group 3; corrected in v15, which cited :104, noble against itself)
//      is ONE object id. Reds: hedged signing (noble's default, which
//      web/chat/pq.js:100 uses today), and a created_at from each device's clock.
// Deterministic: seeded PRNG (splitmix32, checked below for distinct seeds), fixed key seed.
// Run from the round-eight folder: node scripts/v14-volume-summary.mjs
import { blake3, ml_dsa65 } from '../../../../../web/shared/vendor/noble-pq.bundle.js';
import { cborText, cborBytes, cborMap, cborUint, cborArray } from '../../../../../web/shared/canonical-cbor.js';
import { buildSignedObject } from '../../../../../web/shared/pq-object.js';

const hex = (u) => Buffer.from(u).toString('hex');
const h16 = (u) => hex(blake3(u)).slice(0, 16);
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const firsts = [1, 2, 3].map((s) => splitmix32(s)().toFixed(6));
console.log('PRNG check (first draw of seeds 1, 2, 3, must differ):', firsts.join(' '), new Set(firsts).size === 3 ? 'ok' : 'SAME');

// ---- a history: members, pages, invitations, removals, role grants, a question and votes ----
function history(rnd) {
  const E = []; let n = 0; const id = () => 'e' + String(n++).padStart(4, '0') + Math.floor(rnd() * 1e6).toString(36);
  const fp = (i) => 'k' + String(i).padStart(2, '0');
  const found = { id: id(), kind: 'found', by: fp(0), prev: [], at: 0 }; E.push(found);
  let heads = [found.id], members = [fp(0)], next = 1, t = 0, pages = [], seq = 0, lastPage = found.id;
  for (let step = 0; step < 120; step++) {
    t += 1 + Math.floor(rnd() * 5);
    const r = rnd(); const by = members[Math.floor(rnd() * members.length)];
    const win = heads.slice(-10), prev = [...new Set([win[Math.floor(rnd() * win.length)], win[Math.floor(rnd() * win.length)]])]; let e; // concurrent: two random heads of the last ten
    if (r < 0.15 || members.length < 3) { const inv = { id: id(), kind: 'invite', by: fp(0), who: fp(next), prev, at: t }; E.push(inv); e = { id: id(), kind: 'accept', by: fp(next), inv: inv.id, prev: [inv.id], at: t + 1 }; members.push(fp(next++)); E.push(e); heads.push(inv.id); }
    else if (r < 0.22 && members.length > 3) { const who = members[1 + Math.floor(rnd() * (members.length - 1))]; e = { id: id(), kind: 'remove', by: fp(0), who, prev, at: t }; members = members.filter((m) => m !== who); E.push(e); }
    else if (r < 0.30) { e = { id: id(), kind: 'assign', by: fp(0), who: by, role: rnd() < 0.5 ? 'admin' : 'member', prev, at: t }; E.push(e); }
    else if (r < 0.34) { e = { id: id(), kind: 'question', by, q: 'q' + step, closes: t + 50, prev, at: t }; E.push(e); }
    else { const qs = E.filter((x) => x.kind === 'question'); if (!qs.length) continue; const q = qs[Math.floor(rnd() * qs.length)]; e = { id: id(), kind: 'vote', by, q: q.q, choice: Math.floor(rnd() * 3), prev: [...prev, q.id], at: t }; E.push(e); }
    heads.push(e.id);
    if (step % 8 === 7) { const p = { id: id(), kind: 'page', by: fp(0), seq: ++seq, after: lastPage, prev: [...new Set([lastPage, ...heads.slice(-12)])], at: t }; E.push(p); pages.push(p); lastPage = p.id; heads = [p.id]; }
  }
  return { E, pages };
}
const byId = (E) => new Map(E.map((e) => [e.id, e]));
function pastOf(map, root) { const seen = new Set(), st = [root]; while (st.length) { const x = st.pop(); if (seen.has(x) || !map.has(x)) continue; seen.add(x); for (const p of map.get(x).prev) st.push(p); } return seen; }
function topo(entries) { // Kahn's algorithm over the set, ties by id: a function of the set only
  const ids = new Set(entries.map((e) => e.id)), indeg = new Map(), kids = new Map();
  for (const e of entries) { indeg.set(e.id, e.prev.filter((p) => ids.has(p)).length); for (const p of e.prev) if (ids.has(p)) (kids.get(p) || kids.set(p, []).get(p)).push(e.id); }
  const m = byId(entries), ready = [...entries.filter((e) => indeg.get(e.id) === 0).map((e) => e.id)].sort(), out = [];
  while (ready.length) { ready.sort(); const x = ready.shift(); out.push(m.get(x)); for (const k of kids.get(x) || []) { indeg.set(k, indeg.get(k) - 1); if (indeg.get(k) === 0) ready.push(k); } }
  return out;
}
function fold(ordered) { // stand-in fold: membership, roles, losses with their keeping entry, open questions, votes
  const st = { members: new Map(), losses: new Map(), questions: new Map(), invites: new Map() };
  for (const e of ordered) {
    if (e.kind === 'found') st.members.set(e.by, 'owner');
    else if (e.kind === 'invite') st.invites.set(e.id, e.who);
    else if (e.kind === 'accept') { st.invites.delete(e.inv); st.members.set(e.by, 'member'); st.losses.delete(e.by); }
    else if (e.kind === 'remove') { st.members.delete(e.who); st.losses.set(e.who, [e.id]); }
    else if (e.kind === 'assign' && st.members.has(e.who) && st.members.get(e.who) !== 'owner') st.members.set(e.who, e.role);
    else if (e.kind === 'question') st.questions.set(e.q, { closes: e.closes, votes: new Map() });
    else if (e.kind === 'vote' && st.questions.has(e.q) && st.members.has(e.by)) st.questions.get(e.q).votes.set(e.by, { c: e.choice, at: e.at, id: e.id });
  }
  return st;
}
const enc = new TextEncoder();
function canonical(st) { // sorted lists, canonical CBOR (house encoder): bytes depend on the state only
  const sorted = (m) => [...m.entries()].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  return cborMap([
    [cborText('members'), cborArray(sorted(st.members).map(([k, r]) => cborMap([[cborText('fp'), cborText(k)], [cborText('role'), cborText(r)]])))],
    [cborText('losses'), cborArray(sorted(st.losses).map(([k, ids]) => cborMap([[cborText('fp'), cborText(k)], [cborText('keeping'), cborArray(ids.slice().sort().map(cborText))]])))],
    [cborText('invitations'), cborArray(sorted(st.invites).map(([k, w]) => cborMap([[cborText('id'), cborText(k)], [cborText('invitee'), cborText(w)]])))],
    [cborText('questions'), cborArray(sorted(st.questions).map(([q, v]) => cborMap([[cborText('id'), cborText(q)], [cborText('closes_at'), cborUint(v.closes)],
      [cborText('votes'), cborArray(sorted(v.votes).map(([k, x]) => cborMap([[cborText('fp'), cborText(k)], [cborText('choice'), cborUint(x.c)], [cborText('at'), cborUint(x.at)], [cborText('id'), cborText(x.id)]])))]])))],
  ]);
}
function naive(arrival, scope) { // the same fold, but maps built in ARRIVAL order and written as JSON
  const st = fold(arrival.filter((e) => scope.has(e.id)));
  return enc.encode(JSON.stringify({ m: [...st.members], l: [...st.losses], i: [...st.invites], q: [...st.questions].map(([k, v]) => [k, v.closes, [...v.votes]]) }));
}
function shuffle(a, rnd) { const b = a.slice(); for (let i = b.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [b[i], b[j]] = [b[j], b[i]]; } return b; }
function arrivalOrder(E, rnd) { // a causal arrival order (an entry after its past), different per device
  const m = byId(E), done = new Set(), out = []; let pool = shuffle(E.map((e) => e.id), rnd);
  while (pool.length) { const rest = []; for (const x of pool) { if (m.get(x).prev.every((p) => done.has(p) || !m.has(p))) { done.add(x); out.push(m.get(x)); } else rest.push(x); } pool = shuffle(rest, rnd); }
  return out;
}

const RUNS = 1000; let canonSame = 0, naiveDiff = 0, currentDiff = 0, extrasDiffered = 0;
for (let s = 1; s <= RUNS; s++) {
  const rnd = splitmix32(s * 7919), { E, pages } = history(rnd);
  const after = pages[pages.length - 2] || pages[pages.length - 1]; // the crossing page P(c-1)
  const map = byId(E), scope = pastOf(map, after.id);
  // Device A holds everything; device B holds H(after) plus a random part of what came later.
  const later = E.filter((e) => !scope.has(e.id));
  const bHolds = new Set([...scope, ...later.filter(() => rnd() < 0.5).map((e) => e.id)]);
  const closeB = (ids) => { let ok = true; const keep = new Set(); for (const x of topo(E.filter((e) => ids.has(e.id)))) if (x.prev.every((p) => keep.has(p) || !map.has(p))) keep.add(x.id); return keep; };
  const B = closeB(bHolds), A = new Set(E.map((e) => e.id));
  if ([...A].some((x) => !B.has(x))) extrasDiffered++;
  const arrA = arrivalOrder(E, splitmix32(s * 31 + 1)), arrB = arrivalOrder(E.filter((e) => B.has(e.id)), splitmix32(s * 31 + 2));
  const sigA = h16(canonical(fold(topo(arrA.filter((e) => scope.has(e.id)))))), sigB = h16(canonical(fold(topo(arrB.filter((e) => scope.has(e.id))))));
  if (sigA === sigB) canonSame++;
  if (h16(naive(arrA, scope)) !== h16(naive(arrB, scope))) naiveDiff++;
  const curA = h16(canonical(fold(topo(arrA)))), curB = h16(canonical(fold(topo(arrB))));
  if (curA !== curB) currentDiff++;
}
console.log(`\n1. Sigma = canonical(fold(H(after))): identical on devices A and B in ${canonSame} of ${RUNS} histories (A holds everything, B a causally closed part; different arrival orders)`);
console.log(`2. red, naive encoding of the same state (JSON of maps in arrival order): differs in ${naiveDiff} of ${RUNS}`);
console.log(`3. red, Sigma read off everything each device stores: differs in ${currentDiff} of ${RUNS} (B held less than A in ${extrasDiffered})`);

// ---- 4. the volume page, one object on two devices ----
const kp = ml_dsa65.keygen(new Uint8Array(32).fill(0x0e));
const signDet = async (b) => ml_dsa65.sign(b, kp.secretKey, { extraEntropy: false });
const signHedged = async (b) => ml_dsa65.sign(b, kp.secretKey);
const pagePayload = (o) => cborMap(Object.entries(o).map(([k, v]) => [cborText(k), typeof v === 'number' ? cborUint(v) : typeof v === 'boolean' ? cborUint(v ? 1 : 0) : cborText(v)]));
const org = 'a'.repeat(64), root0 = org, after = await buildSignedObject({ objectType: 'org_entry_v1', payload: pagePayload({ kind: 'minute', org, vol: root0, seq: 41, after: 'b'.repeat(64) }), authorPublicKey: kp.publicKey, sign: signDet, blake3, createdAt: 1765300000000, references: ['b'.repeat(64)] });
const sigmaHash = hex(blake3(enc.encode('the summary bytes of world(after)')));
async function volumePage(sign, createdAt) {
  return (await buildSignedObject({ objectType: 'org_entry_v1', payload: pagePayload({ kind: 'minute', org, vol: root0, seq: 42, after: after.objectId, turn: true, summary: sigmaHash }),
    authorPublicKey: kp.publicKey, sign, blake3, createdAt, references: [after.objectId] })).objectId;
}
const at = after.submission.created_at;
const dA = await volumePage(signDet, at), dB = await volumePage(signDet, at);
const hA = await volumePage(signHedged, at), hB = await volumePage(signHedged, at);
const cA = await volumePage(signDet, at + 1234), cB = await volumePage(signDet, at + 5678);
console.log(`\n4. volume page from one after on two devices of one keeper (object ids, first 16 hex):`);
console.log(`   deterministic signing, created_at = the after's: ${dA.slice(0, 16)} / ${dB.slice(0, 16)}  ${dA === dB ? 'ONE object' : 'TWO objects'}`);
console.log(`   red, hedged signing (today's website default):    ${hA === hB ? 'ONE object' : 'TWO objects'} (the ids change on every run: hedged signing draws fresh randomness)`);
console.log(`   red, created_at from each device's clock:          ${cA.slice(0, 16)} / ${cB.slice(0, 16)}  ${cA === cB ? 'ONE object' : 'TWO objects'}`);
const sigOk = ml_dsa65.verify(ml_dsa65.sign(enc.encode('x'), kp.secretKey, { extraEntropy: false }), enc.encode('x'), kp.publicKey);
console.log(`   deterministic signature verifies: ${sigOk}`);
