// orgrules15-future-head.mjs: V3 (v15) makes the no-book turn name "every head of volume v this phone stores" and
// dates it "the newest created_at in its own past". P1 rule 3: an honest app signs "Nothing whose past holds an entry
// dated more than FUTURE_SLACK_MS ahead of this phone's clock". No store rule (S1 to S4b') looks at dates (C1), so one
// member's entry dated years ahead is stored by every phone and stays a head (honest apps never build on it). Before
// v15 the turn named only its writer's own heads, so this never reached it. Deterministic.
const DAY = 86400000, now = Date.UTC(2027, 0, 10), SLACK = 10 * 60 * 1000; // FUTURE_SLACK_MS: any value below a year
const E = []; const add = (e) => { e.n = E.length; E.push(e); return e; };
const pastOf = (n) => { const s = new Set(), st = [...E[n].prev]; while (st.length) { const x = st.pop(); if (s.has(x)) continue; s.add(x); st.push(...E[x].prev); } return s; };
const head = new Map(); const sign = (by, at, targets = []) => { const own = head.has(by) ? [head.get(by)] : []; const e = add({ by, at, prev: [...own, ...targets] }); head.set(by, e.n); return e; };
sign('O', now - 60 * DAY); for (const w of ['A', 'M', 'P']) sign(w, now - 59 * DAY, [0]);
for (let i = 0; i < 40; i++) sign(['O', 'A', 'P'][i % 3], now - 50 * DAY + i * DAY, [head.get(['O', 'A', 'P'][(i + 1) % 3])]);
const ef = sign('M', Date.UTC(2099, 0, 1)); // one entry, dated 2099, naming M's own head
const stored = new Set(E.map((e) => e.n));
const named = new Set(); for (const n of stored) for (const p of E[n].prev) named.add(p);
const heads = [...stored].filter((n) => !named.has(n));
const T = add({ by: 'O', kind: 'turn', prev: heads }); T.at = Math.max(...[...pastOf(T.n)].map((n) => E[n].at));
const rule3 = (n) => ![...pastOf(n), n].some((x) => E[x].at > now + SLACK);
console.log(`heads the owner's phone stores: ${heads.length}, among them M's entry dated ${new Date(E[ef.n].at).toISOString().slice(0, 10)}`);
console.log(`V3's turn names every head: its created_at is ${new Date(T.at).toISOString().slice(0, 10)}; may an honest app sign it under rule 3? ${rule3(T.n) ? 'yes' : 'NO'}`);
const first = add({ by: 'P', at: now, prev: [T.n] });
console.log(`if it is signed anyway, the first entry of the new volume (any member's re-signed vote, P1 rule 9): rule 3 allows it? ${rule3(first.n) ? 'yes' : 'NO: every honest app is frozen in the new volume until 2099'}`);
const T2 = add({ by: 'O', kind: 'turn', prev: heads.filter((n) => E[n].at <= now + SLACK) }); T2.at = Math.max(...[...pastOf(T2.n)].map((n) => E[n].at));
console.log(`with the line "leave out heads rule 3 forbids, and what follows them": turn dated ${new Date(T2.at).toISOString().slice(0, 10)}, rule 3 allows it: ${rule3(T2.n)}; left out: M's one entry`);
