// Round six's delivery findings, ported to round seven's API (keys 0x21+k, the regress world), at the real
// SIGNER_MAX (512) unless CAPS=test (8). Each prints what the round-six script printed and a verdict.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY, HOUR } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
if (process.env.CAPS === 'test') org.setCaps({ signerMax: 8, maxEntries: 10000 });
const FL = org.CAPS.signerMax + 3;
const card = async (w, q, subs) => { const st = await foldOf(w, subs); const p = st.proposals.get(q); if (!p) return 'no card'; const r = p.result; return `${r.outcome} ${r.yes}-${r.no}-${r.abstain} of ${r.electorate}`; };
const has = (w, subs, id) => subs.some((s) => idOf(w, s) === id);
// f1: a removed member's old-view flood vs an honest counted vote.
{
  const w = await world(m, {});
  const O = 0, A = 1, X = 6, Y = 4, B = 8, C = 2;
  await w.enrol(O, A, 'admin'); const [, xAcc] = await w.enrol(O, X); for (const k of [Y, B, C]) await w.enrol(O, k);
  const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: w.clock + 3 * DAY } });
  await w.sign('Oy', O, { act: 'vote', proposal: q, choice: 'yes' }); await w.sign('Bn', B, { act: 'vote', proposal: q, choice: 'no' }); await w.sign('Cn', C, { act: 'vote', proposal: q, choice: 'no' });
  await w.sign('R_X', O, { act: 'remove', who: keyOf(X) });
  const beforeY = w.all().slice();
  const vY = await w.sign('vY', Y, { act: 'vote', proposal: q, choice: 'yes' });
  await w.sign('R_Y', A, { act: 'remove', who: keyOf(Y) }, { view: beforeY });
  const honest = w.subsOf(w.all());
  const flood = []; for (let n = 0; n < FL; n++) flood.push((await raw(w, X, { act: 'listing', name: 'x' + n, level: 'members' }, [xAcc], w.clock + n)).sub);
  const k1 = (await org.store(w.orgId, [...honest, ...flood], m.deps)).objects;
  console.log(`f1  flood ${FL}: store keeps vY ${has(w, k1, vY)} | card on stored ${await card(w, q, k1)} vs whole ${await card(w, q, honest)} | flood kept ${flood.filter((s) => has(w, k1, idOf(w, s))).length} -> ${has(w, k1, vY) ? 'CLOSED' : 'OPEN'}`);
  // and through the mail: the gate refuses X's notes.
  const P = phone(B, honest);
  const r = await take(w, P, [{ from: X, objects: flood.slice(0, 2) }], w.clock + HOUR);
  console.log(`f1  X's note at a member's phone: stores ${r.stores} folds ${r.folds} merged ${r.merged} parked ${P.parked.length}`);
}
// f3: the join law at the cap (book), X's flood past SIGNER_MAX.
{
  const helper = { id: 'helper', name: 'helper', rank: 30, perms: ['members.invite', 'members.remove', 'roles.assign'] };
  const w = await world(m, { book: true });
  const O = 0, R2 = 1, X = 6, P = 11, C = 2;
  await w.enrol(O, R2, 'admin'); await w.enrol(O, C);
  await w.sign('role', O, { act: 'role_set', role: helper });
  const [, xAcc] = await w.enrol(O, X, 'helper');
  const inv = await w.sign('inv', X, { act: 'invite', who: keyOf(P), role: 'member', until: w.clock + 300 * DAY });
  await w.sign('page1', O, { act: 'minute' });
  const viewInv = w.all().slice();
  await w.sign('O removes X', O, { act: 'remove', who: keyOf(X) }, { prev: [xAcc] });
  await w.sign('P acc', P, { act: 'accept', invite: inv }, { prev: [inv] });
  const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: w.clock + 3 * DAY } });
  const vc = await w.sign('vc', C, { act: 'vote', proposal: q, choice: 'no' });
  const v = await w.sign('vP', P, { act: 'vote', proposal: q, choice: 'yes' }, { prev: [vc] });
  const rB = await w.sign('R2 removes X', R2, { act: 'remove', who: keyOf(X) }, { view: viewInv, aside: true });
  const B = [...w.subsOf(viewInv), w.rows.find((r) => r.id === rB).sub];
  const flood = []; for (let n = 0; n < FL; n++) flood.push((await raw(w, X, { act: 'listing', name: 'x' + n, level: 'members' }, [xAcc], w.clock + n)).sub);
  const A = [...w.subsOf(w.all()), ...flood];
  const sA = (await org.store(w.orgId, A, m.deps)).objects;
  const lhs = (await org.store(w.orgId, [...sA, ...B], m.deps)).objects;
  const rhs = (await org.store(w.orgId, [...A, ...B], m.deps)).objects;
  const ids = (s) => s.map((x) => idOf(w, x)).sort().join();
  console.log(`f3  A then B keeps P's vote ${has(w, lhs, v)} | all at once ${has(w, rhs, v)} | law ${ids(lhs) === ids(rhs)} (${lhs.length} vs ${rhs.length}) -> ${ids(lhs) === ids(rhs) && has(w, lhs, v) ? 'CLOSED' : 'OPEN'}`);
}
// f6: book village, no attacker.
{
  const w = await world(m, { book: true });
  const O = 0, A = 1;
  const [, aAcc] = await w.enrol(O, A, 'admin');
  const vs = [20, 21, 22, 23, 24, 25, 26, 27, 28, 29];
  for (const v of vs) await w.enrol(A, v);
  await w.sign('p1', O, { act: 'minute' });
  await w.sign('O removes A', O, { act: 'remove', who: keyOf(A) }, { prev: [aAcc] });
  await w.sign('p2', O, { act: 'minute' });
  const st0 = await w.fold();
  let head = org.buildable(st0, keyOf(O), w.clock);
  const subs = w.subsOf(w.all());
  const put = async (k, act) => { const e = await raw(w, k, act, head, (w.clock += 1000)); subs.push(e.sub); head = [e.id]; return e.id; };
  let last = null;
  for (let i = 0; i <= 60; i++) {
    const q = await put(O, { act: 'propose', motion: { kind: 'everyday', title: 'Q' + i, body: '', closesAt: w.clock + 3 * DAY } });
    const ids = []; for (const v of vs) ids.push(await put(v, { act: 'vote', proposal: q, choice: 'yes' }));
    last = { q, ids };
  }
  const k = (await org.store(w.orgId, subs, m.deps)).objects;
  console.log(`f6  villagers members ${vs.filter((v) => org.memberOf(st0, keyOf(v))).length}/10 | last question's votes stored ${last.ids.filter((x) => has(w, k, x)).length}/10 | card on stored ${await card(w, last.q, k)} -> ${last.ids.every((x) => has(w, k, x)) ? 'CLOSED' : 'OPEN'}`);
}
// c2: a former member's notes naming made-up ids: how many wants.
{
  const w = await world(m, {});
  const O = 0, X = 6;
  await w.enrol(O, X);
  const ppl = Array.from({ length: 20 }, (_, i) => 20 + i);
  for (const k of ppl) await w.enrol(O, k);
  const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: w.clock + 30 * DAY } });
  const qAt = w.clock;
  await w.sign('R_X', O, { act: 'remove', who: keyOf(X) });
  const P = phone(ppl[0], w.subsOf(w.all()));
  P.view = await foldOf(w, P.log);
  const rnd = () => Array.from({ length: 64 }, () => '0123456789abcdef'[Math.floor(Math.random() * 16)]).join('');
  let now = w.clock + MIN; const asked = new Map(); let items = 0, ids = 0;
  for (const kind of ['listing', 'vote']) {
    for (let n = 0; n < 16; n++) {
      const objs = [];
      for (let j = 0; j < 2; j++) objs.push((await raw(w, X, kind === 'vote' ? { act: 'vote', proposal: q, choice: 'yes' } : { act: 'listing', name: 'x' + n + j, level: 'members' }, [q, ...Array.from({ length: 15 }, rnd)], qAt + 1000 + n * 2 + j)).sub);
      const r = await take(w, P, [{ from: X, objects: objs }], now);
      if (r.stores > 0) { const out = om.wants(r.after || P.view, keyOf(P.k), asked, P.parked, now, m.blake3); items += out.length; for (const it of out) ids += it.ids.length; }
      now += 1000;
    }
    console.log(`c2  X (removed) sends 16 notes of ${kind}s naming 480 made-up ids: wants queued ${items} items, ${ids} ids; parked ${P.parked.reduce((a, n) => a + n.objects.length, 0)}`);
  }
  let week = 0;
  const view = await foldOf(w, P.log);
  for (let t = now + om.ASK_TTL_MS; t < now + om.PARKED_TTL_MS; t += om.ASK_TTL_MS) { P.parked = om.giveUp(w.orgId, asked, om.trimParked(P.parked, t), t, m.blake3); for (const it of om.wants(view, keyOf(P.k), asked, P.parked, t, m.blake3)) week += it.ids.length; }
  console.log(`c2  over the week from those 32 notes: ${week} more ids asked -> ${ids + week <= 200 ? 'CLOSED (bounded)' : 'OPEN'}`);
}
// s2: lapsed invitees vs an honest invitee's vote.
{
  const w = await world(m, {});
  const O = 0, A = 1, B = 8, V = 4;
  await w.enrol(O, A, 'admin'); await w.enrol(O, B);
  const syb = Array.from({ length: 8 }, (_, i) => 30 + i);
  for (const k of syb) await w.sign('inv' + k, A, { act: 'invite', who: keyOf(k), role: 'member', until: w.clock + 1000 });
  const invV = await w.sign('invV', O, { act: 'invite', who: keyOf(V), role: 'member', until: w.clock + 7 * DAY });
  const base = w.all().slice();
  const accV = await w.sign('accV', V, { act: 'accept', invite: invV }, { aside: true, prev: [invV] });
  const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: w.clock + 3 * DAY } }, { aside: true, prev: [accV] });
  const vV = await w.sign('vV', V, { act: 'vote', proposal: q, choice: 'yes' }, { aside: true, prev: [q] });
  const sub = (id) => w.rows.find((r) => r.id === id).sub;
  const P = phone(B, w.subsOf(base));
  let now = w.clock + 2 * DAY;
  for (const k of syb) for (let n = 0; n < 16; n++) { const objs = []; for (let j = 0; j < 2; j++) objs.push((await raw(w, k, { act: 'listing', name: 's' + k + n + j, level: 'members' }, [base[base.length - 1], '0'.repeat(63) + '1'], now)).sub); await take(w, P, [{ from: k, objects: objs }], now); now += 1000; }
  const parked = P.parked.reduce((a, n) => a + n.objects.length, 0);
  await take(w, P, [{ from: O, objects: [sub(q)] }], now += 1000);
  await take(w, P, [{ from: V, objects: [sub(vV)] }], now += 1000);
  await take(w, P, [{ from: O, objects: [sub(accV)] }], now += 1000);
  // V's vote may come again through haves/wants once V is a member; what matters is whether it was evicted.
  console.log(`s2  eight lapsed invitees parked ${parked} objects | after V's acceptance: V's vote stored ${has(w, P.log, vV)} | parked ${P.parked.reduce((a, n) => a + n.objects.length, 0)}`);
}
