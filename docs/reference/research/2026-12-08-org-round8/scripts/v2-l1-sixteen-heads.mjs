// v2-L1 (round-eight v2, S4b + P1 rules 2 and 5, no book): S4b admits each of a lone member's chains at
// OWN_UNSEEN_MAX of their own unfollowed entries. S3' keeps SIGNER_MAX of their seeds, and P1 rule 2 merges
// "others' heads it holds, at most 16 per other signer", so one honest entry absorbs SIGNER_MAX x
// OWN_UNSEEN_MAX of theirs, not OWN_UNSEEN_MAX. The member re-seeds after every honest entry. Rule 5 then
// leaves out every other person's head (they all carry the junk): honest members stop carrying on from each
// other, so a close is never confirmed (N2), and each member's own entries stay unseen until rule 6 stops them.
// v2's test caps (section 10): SIGNER_MAX 4, OWN_UNSEEN_MAX 8, MAX_ENTRIES 96, RESERVE 16. A person's heads are
// v2's (section 3: entries no other entry OF THEIRS follows). Round seven's fold gives verdicts and `sees`.
import { mods, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org, decision } = m;
const reg = (await import('./h7.mjs')).regress;
const SM = 4, OU = 8, MAXE = 96, RESERVE = 16, LIMIT = MAXE - RESERVE;
const CHAINS = Number(process.env.CHAINS ?? SM); // 0 = control
const STEPS = Number(process.env.STEPS || 40);
const O = 0, V1 = 3, V2 = 4, V3 = 5, X = 6;
const w = await reg.world(m, {});
await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, V3); await w.enrol(O, X);
const closesAt = w.clock + 30 * MIN;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
const pastOf = (rows, ids) => { const seen = new Set(); const walk = ids.slice(); while (walk.length) { const id = walk.pop(); if (seen.has(id) || !rows.has(id)) continue; seen.add(id); for (const p of rows.get(id).sees) walk.push(p); } return seen; };
function personHeads(st, rows, did) {
  const mine = st.stored.filter((r) => r.did === did && st.log.find((l) => l.entryId === r.id && !l.refused));
  const covered = new Set();
  for (const r of mine) for (const p of pastOf(rows, r.sees)) covered.add(p);
  return mine.filter((r) => !covered.has(r.id)).map((r) => r.id);
}
function ownUnseen(rows, id) {
  const me = rows.get(id).did; const P = pastOf(rows, [id]); const seen = new Set();
  for (const u of P) if (rows.get(u).did !== me) for (const v of pastOf(rows, rows.get(u).sees)) seen.add(v);
  let n = 0; for (const u of P) if (rows.get(u).did === me && !seen.has(u)) n++;
  return n;
}
let st = await w.fold(); let rows = new Map(st.stored.map((r) => [r.id, r]));
let lastHonest = q, worstX = 0, signed = 0, carried = 0, frozen = null, closeConfirmed = false;
const people = [V1, V2, V3];
for (let step = 0; step < STEPS; step++) {
  for (let c = 0; c < CHAINS; c++) { let prev = [lastHonest]; for (let i = 0; i < OU; i++) prev = [await w.sign('x' + step + '.' + c + '.' + i, X, { act: 'listing', name: 'x' + step + '_' + c + '_' + i, level: 'members' }, { prev, at: w.clock + 1 + c * OU + i })]; }
  w.clock += CHAINS * OU + 1000;
  st = await w.fold(); rows = new Map(st.stored.map((r) => [r.id, r]));
  for (const r of st.stored) if (r.did === st.did(keyOf(X))) worstX = Math.max(worstX, ownUnseen(rows, r.id));
  const who = step === 6 ? O : people[step % 3];
  const me = st.did(keyOf(who));
  const own = personHeads(st, rows, me);
  let others = [];
  for (const k of [O, ...people, X]) if (k !== who) others.push(...personHeads(st, rows, st.did(keyOf(k))).slice(0, 16));
  let heads = [...own, ...others];
  if (pastOf(rows, heads).size + 1 >= LIMIT) heads = own; // rule 5: leave out other people's heads
  if (pastOf(rows, heads).size + 1 >= LIMIT) { frozen = 'step ' + step + ': end of life for P' + who; break; }
  const followsOther = people.concat([O]).filter((k) => k !== who).some((k) => personHeads(st, rows, st.did(keyOf(k))).some((h) => pastOf(rows, heads).has(h)));
  if (followsOther) carried++;
  if (who === O) { const votes = (decision.closeAct(st, q) || { votes: [] }).votes; lastHonest = await w.sign('O closes', O, { act: 'close', proposal: q, votes }, { prev: heads, at: Math.max(w.clock, closesAt + 6 * MIN) }); w.clock = Math.max(w.clock, closesAt + 6 * MIN) + 1; }
  else if (step < 6) lastHonest = await w.sign('vote ' + step, who, { act: 'vote', proposal: q, choice: 'yes' }, { prev: heads });
  else lastHonest = await w.sign('honest ' + step, who, { act: 'listing', name: 'n' + step, level: 'members' }, { prev: heads });
  signed++;
  if (step > 6 && !closeConfirmed) { st = await w.fold(); rows = new Map(st.stored.map((r) => [r.id, r])); const c = w.byName.get('O closes'); closeConfirmed = !!c && st.stored.some((r) => r.did !== st.did(keyOf(O)) && r.did !== st.did(keyOf(X)) && pastOf(rows, r.sees).has(c)); }
}
console.log('caps: SIGNER_MAX', SM, 'OWN_UNSEEN_MAX', OU, 'MAX_ENTRIES', MAXE, 'RESERVE', RESERVE, '| lone member X: chains per honest entry', CHAINS, '| steps', STEPS);
console.log('largest own-unseen count of any X entry:', worstX, '(S4b admits up to', OU + ')');
console.log('honest entries signed:', signed, '| of them carrying on from another honest member\'s latest entry:', carried, '| ' + (frozen || 'not frozen'));
console.log('O\'s close (step 6) confirmed by an HONEST electorate member other than O (N2; X's own entries follow it, and X can drop them):', closeConfirmed);
