// K1: K3's supporters read EVERY stored entry, refused ones included (org-log.js `supporters`, org_count.rs
// `supporters`: `for e in 0..n`, no verdict read), while A6 relays only what the count counts. So a refused
// entry that follows one page of a fork moves the canonical book on the phone that holds it and travels to no
// other phone: two honest phones count differently at quiescence, for ever.
// Book organisation; the clerk C writes page 2 on two phones (the known limit "an honest clerk with two
// phones"): pages 2a and 2b, a 0-0 tie. A plain member M signs one refused act (a removal M may not make)
// following 2a alone and seals it to phone A only.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
const w = await world(m, { book: true });
const O = 0, C = 2, V1 = 3, V2 = 4, M = 9, M2 = 10;
await w.enrol(O, C); await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, M); await w.enrol(O, M2);
await w.sign('O names C clerk', O, { act: 'clerk', who: keyOf(C) });
const closesAt = w.clock + 30 * MIN;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
await w.sign('V1 yes', V1, { act: 'vote', proposal: q, choice: 'yes' });
await w.sign('V2 yes', V2, { act: 'vote', proposal: q, choice: 'yes' });
await w.sign('page 1', C, { act: 'minute' });
w.clock = closesAt + 10 * MIN;
const view = w.all().slice();
const p1 = w.id('page 1');
const pa = await w.sign('page 2a', C, { act: 'minute', seq: 2, after: p1 }, { prev: org.buildable(await w.fold(view), keyOf(C), w.clock), at: w.clock + 1 });
const pb = await w.sign('page 2b', C, { act: 'minute', seq: 2, after: p1 }, { prev: org.buildable(await w.fold(view), keyOf(C), w.clock), at: w.clock + 2 });
const honest = w.all().slice();
// M's refused act following page 2a alone.
const e = await w.sign('M removes V1 (not permitted)', M, { act: 'remove', who: keyOf(V1) }, { prev: [pa], at: w.clock + 3, aside: true });
const eB = await w.sign('M2 removes V2 (not permitted)', M2, { act: 'remove', who: keyOf(V2) }, { prev: [pb], at: w.clock + 4, aside: true });
const subs = (ids) => w.subsOf(ids);
const show = async (label, ids) => {
  const st = await foldOf(w, subs(ids));
  const r = st.proposals.get(q).result;
  const line = st.log.find((l) => l.entryId === e);
  console.log(label.padEnd(44), '| book', JSON.stringify(st.book.pages.map((x) => (x === p1 ? 'p1' : x === pa ? 'p2a' : x === pb ? 'p2b' : x.slice(0, 6)))), '| stopped', st.book.stopped ? st.book.stopped.supporters.join('-') : null, '| Q', r.outcome, r.yes + '-' + r.no, r.finality, '| M\'s act', line ? line.refused : 'absent');
  return st;
};
await show('every phone without M\'s act', honest);
const stA = await show('phone A (M sealed the act to A alone)', [...honest, e]);
// A6: what phone A tells and answers.
const heads = om.haveHeads(stA);
console.log('A\'s have heads include M\'s act:', heads.includes(e), '| include p2a:', heads.includes(pa));
const ans = om.answer(stA, keyOf(V2), [e], om.haveHeads(await foldOf(w, subs(honest))), new Map(), w.clock + 10);
console.log('A\'s answer to a member asking for M\'s act by id:', JSON.stringify(ans.map((x) => x.ids.length)), '(objects sent)');
// Quiescence: run haves/wants/answers between A and B until nothing moves.
const A = phone(V1, subs([...honest, e])), B = phone(V2, subs(honest));
A.view = await foldOf(w, A.log); B.view = await foldOf(w, B.log);
let now = w.clock + 60 * MIN;
for (let round = 0; round < 6; round++) {
  now += 11 * MIN;
  for (const [x, y] of [[A, B], [B, A]]) {
    const hv = om.haves(x.view, org.hex(keyOf(y.k)));
    for (const h of hv) {
      const back = om.onHave(y.view, keyOf(x.k), h.ids, y.asked, now);
      for (const want of back.wants) {
        const items = om.answer(x.view, keyOf(y.k), want.ids, want.heads, x.answered, now);
        const ids = items.flatMap((it) => it.ids);
        const objs = x.log.filter((s) => ids.includes(idOf(w, s)));
        if (objs.length) await take(w, y, [{ from: x.k, objects: objs }], now);
      }
    }
  }
}
const fa = await foldOf(w, A.log), fb = await foldOf(w, B.log);
console.log('after 6 have/want rounds: A holds M\'s act', A.log.some((s) => idOf(w, s) === e), '| B holds it', B.log.some((s) => idOf(w, s) === e));
console.log('A shows Q', fa.proposals.get(q).result.finality, 'book', fa.book.pages.length, '| B shows Q', fb.proposals.get(q).result.finality, 'book', fb.book.pages.length, fb.book.stopped ? '(stopped at a tie)' : '');
// Two members, two phones: each phone a different canonical page.
await show('phone A2 (M\'s act on 2a only)', [...honest, e]);
await show('phone B2 (M2\'s act on 2b only)', [...honest, eB]);
await show('a phone with both acts', [...honest, e, eB]);
