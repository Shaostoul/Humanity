// The map of the ship's homes (web/shared/home-map.js), its sums: every address there and back, what is free,
// and the view. The app's twin (src/gui/pages/home_map/plan.rs) reads the same answers from
// scripts/tests/fixtures/home-map.json, so the two maps cannot come apart.
//
// Run: node --test scripts/tests/home-map.test.js   (in `just rig-tests`)
// After a change made on purpose: node scripts/tests/home-map.test.js --write
"use strict";
const fs = require("fs");
const path = require("path");
const M = require(path.join(__dirname, "..", "..", "web", "shared", "home-map.js"));
const FIXTURE = path.join(__dirname, "fixtures", "home-map.json");

/** A small made-up ring of 8 rows by 24 plots, and what the map says of it. */
function answers() {
  const rows=8,cols=24;let kinds='';for(let i=0;i<rows*cols;i++)kinds+='hhhhhhhphhhhshhhhhhlhhhrhhhhhhc'[i%30];
  for(const c of [0,14])kinds=kinds.slice(0,3*cols+c)+'c'+kinds.slice(3*cols+c+1);
  // The first in five homes is lived in, some of the rest are not ready yet.
  kinds=[...kinds].map((k,i)=>k!=='h'?k:i%5===2?'t':i%11===4?'x':i%37===6?'g':i===133?'n':k).join('');
  const ring={ring:0,rows,cols,block:4,along_m:34,around_m:55,path_m:6,cross_m:7.987,margin_m:2.5,line_every:3,squares:[[3,0],[3,14]],hall_m:[21.5,118.25],kinds};
  const mine={street:2,number:9};
  const p=M.makePlan(ring),st=M.states(p,M.plotAt(p,2,9));
  const r6=(v)=>+v.toFixed(6),r=(a)=>a.map(r6);
  const homes=[0,5,25,47,100,130,191];
  const views=[[900,300,0,300,140,0],[900,300,0,300,140,1],[900,300,0,1300,100,1.6],[380,560,0,300,140,0],[380,560,0,700,200,1],[380,560,0,20,60,2]].map(([w,h,_,vs,x,z])=>{const v=M.makeView(p,w,h);v.s=vs;v.x=x;v.z=z;M.settle(p,v);const k=M.scales(p,v),box=M.toBox(p,v,k,330,150);const pts=[[10,10],[w/2,h/2],[w*0.7,h*0.35]];
   return {w,h,s:vs,x,z,settled:r([v.s,v.x,v.z]),scales:r([k.s,k.x]),box_of_330_150:r(box),under:pts.map(q=>[q[0],q[1],M.plotUnder(p,v,q[0],q[1])])}});
  const from=[[2,9],[1,1],[4,48],[5,2]];
  // Homes free or none, bunks free, full or none built, and a person with nothing, a home, a bunk or a number.
  const offers=[];for(const free of [3,0])for(const [bunks,bunks_free] of [[144,5],[144,0],[0,0]])for(const [home,bunk,number] of [[false,false,0],[true,false,0],[false,true,0],[false,false,214]]){if(bunk&&!bunks)continue;const room={bunks,bunks_free,waiting:213,bunk,number};for(const [held,closed] of [[false,false],[false,true],[true,true]])offers.push({free,home,held,closed,room,offer:M.offer(room,home,free,held,closed)})}
  // A server with no barracks and no list.
  for(const free of [3,0])for(const home of [false,true])for(const [held,closed] of [[false,false],[false,true],[true,false]])offers.push({free,home,held,closed,room:null,offer:M.offer(null,home,free,held,closed)});
  const out={_:"The answers web/shared/home-map.js and src/gui/pages/home_map/plan.rs must both give (scripts/tests/home-map.test.js, plan_tests.rs). Written by scripts/tests/home-map.test.js --write after a change made on purpose.",
   ring,mine,
   standings:Array.from(st).join(''),
   homes:homes.map(i=>({i,id:M.idOf(p,i),address:M.address(p,i),middle:r([M.middle(p,i).s,M.middle(p,i).x]),walk_m:r6(M.walkMetres(p,i)),minutes:M.walkMinutes(p,i)})),
   numbers:Array.from({length:rows*cols},(_,i)=>M.homeNumber(p,i)),
   nearest_free_number:[1,33,69,150,999].map(n=>({n,i:M.nearestFreeNumber(p,st,n)})),
   none:[[0,1],[1,2],[5,1],[6,1],[2,0],[2,49]],
   free:from.map(([street,number])=>({street,number,next:M.nextFree(p,st,street,number,1),before:M.nextFree(p,st,street,number,-1),list:M.freeOnStreet(p,st,street,number,5)})),
   nearest:[[0,100],[700,20],[1400,250]].map(([a,b])=>({s:a,x:b,i:M.nearestFree(p,st,a,b)})),nearest_square:M.nearestSquare(p,st),
   steps:[[0,-1,0],[0,0,-1],[28,1,0],[28,0,1],[100,12,0],[190,0,1]].map(([i,ds,dx])=>({i,ds,dx,to:M.step(p,st,i,ds,dx)})),
   nearest_square_full:M.nearestSquare(p,st.map(s=>s===M.FREE?M.TAKEN:s)),offers,
   grain:[[0,0],[7,3],[-4,19]].map(([a,b])=>({x:a,y:b,is:r6(M.grain(a,b))})),cloud:[[0.5,0.25],[3.7,-2.2]].map(([a,b])=>({x:a,y:b,is:r6(M.cloud(a,b))})),
   house:[[0,0],[3,17],[7,23]].map(([a,b])=>{const h=M.houseParts(a,b);return {row:a,col:b,house:r(h.house),glass:r(h.glass),bed:r(h.beds[2]),tree:r(h.trees[3])}}),views};
  return out;
}

if (process.argv.includes("--write")) {
  fs.writeFileSync(FIXTURE, JSON.stringify(answers(), null, 1) + "\n");
  console.log("wrote " + FIXTURE);
} else {
  const { test } = require("node:test");
  const assert = require("node:assert");
  const kept = JSON.parse(fs.readFileSync(FIXTURE, "utf8"));
  const plan = M.makePlan(kept.ring);

  test("the map gives the answers the app gives", () => assert.deepStrictEqual(JSON.parse(JSON.stringify(answers())), kept));

  test("a home's number finds it again, and a plot that is no home has none", () => {
    const LETTERS = "htxgn", homes = [...kept.ring.kinds].filter((k) => LETTERS.includes(k)).length;
    for (const k of LETTERS) assert.ok(kept.ring.kinds.includes(k), k + " is on the ring");
    const seen = kept.numbers.filter((n) => n > 0).sort((a, b) => a - b);
    assert.deepStrictEqual(seen, Array.from({ length: homes }, (_, i) => i + 1), "every home has one number, from 1");
    kept.numbers.forEach((n, i) => { if (n) assert.equal(M.homeNumbered(plan, n), i); else assert.ok(!LETTERS.includes(kept.ring.kinds[i])); });
    const written = kept.numbers.map((n) => (n ? 1000 - n : 0)), other = M.makePlan({ ...kept.ring, written });
    assert.strictEqual(M.homeNumbered(other, 1000 - kept.numbers[0]), 0, "as the server wrote them down, on a ship that counts them otherwise");
    for (const n of [0, -1, homes + 1]) assert.equal(M.homeNumbered(plan, n), -1);
  });

  test("every plot of the ship's ring has an address of its own, there and back", () => {
    const p = M.makePlan({ ...kept.ring, rows: 72, cols: 252, squares: [[35, 0]], kinds: "h".repeat(72 * 252) });
    const seen = new Set();
    for (let i = 0; i < 72 * 252; i++) {
      const a = M.address(p, i);
      assert.strictEqual(M.plotAt(p, a.street, a.number), i);
      seen.add(a.street + "/" + a.number);
    }
    assert.strictEqual(seen.size, 72 * 252);
  });

  // Worked out by hand, so the answers above cannot be wrong together.
  test("odd numbers stand on one side of a street and even ones on the other", () => {
    assert.deepStrictEqual(M.address(plan, 0), { street: 1, number: 1 }, "the first plot faces the first street");
    assert.deepStrictEqual(M.address(plan, 24), { street: 2, number: 2 }, "the plot behind it faces the second");
    assert.deepStrictEqual(M.address(plan, 48), { street: 2, number: 1 }, "across the second street from it");
    assert.deepStrictEqual(M.address(plan, 23), { street: 1, number: 3 }, "across Main Street from the first: the numbers go up outward, the two sides taking turns");
    assert.deepStrictEqual(M.address(plan, 1), { street: 1, number: 5 }, "the second past Main Street");
    assert.strictEqual(M.idOf(plan, 23), "r0-0-1", "and it is named by how far out it is, as the ship names it");
    assert.strictEqual(M.plotOfId(plan, "r0-0-1"), 23);
    for (const [street, number] of kept.none) assert.strictEqual(M.plotAt(plan, street, number), -1, street + "/" + number);
    for (const bad of [NaN, 1.5, "2", undefined]) assert.strictEqual(M.plotAt(plan, bad, 1), -1, String(bad));
  });

  // Worked out by hand: the second square, in column 14, stands by the fourth cross path, at 4 x 227.987 m.
  test("the walk is to the nearest town square, by the path that square stands on", () => {
    const near = (i, metres, what) => assert.ok(Math.abs(M.walkMetres(plan, i) - metres) < 1e-6, what + ": " + M.walkMetres(plan, i));
    near(4 * 24 + 8, 6 * 55 + 7.987, "six plots and a path along the square's own street");
    near(14, 2 * (4 * 227.987 - 825.4545) + (133.5 - 5.5), "from the first street: to the path, along it, and to the square");
    near(24 + 1, 58.9935 + 27.5 + 54 + 31.4935, "by Main Street the first one is nearer");
    const one = M.makePlan({ ...kept.ring, squares: [[3, 0]] });
    for (let i = 0; i < 192; i++) assert.ok(M.walkMetres(plan, i) <= M.walkMetres(one, i), "a second square makes no walk longer");
  });

  test("a taken home is never offered, and a place that is no home never picked", () => {
    const st = M.states(plan, M.plotAt(plan, 2, 9));
    let at = M.nearestSquare(plan, st);
    for (let n = 0; n < 200; n++) {
      const a = M.address(plan, at);
      at = M.nextFree(plan, st, a.street, a.number, n % 3 ? 1 : -1);
      assert.strictEqual(st[at], M.FREE);
      assert.notStrictEqual(st[M.step(plan, st, at, n % 2 ? 1 : 0, n % 2 ? 0 : 1)], M.SHARED);
    }
    const none = st.map((s) => (s === M.FREE ? M.TAKEN : s));
    assert.strictEqual(M.nextFree(plan, none, 2, 1, 1), -1);
    assert.notStrictEqual(none[M.nearestSquare(plan, none)], M.SHARED, "with no home free the map still starts at one");
    assert.deepStrictEqual(M.freeOnStreet(plan, none, 2, 1, 5), []);
  });

  // Worked out by hand: a home that is lived in or not ready is a home all the same, and no other ring's.
  test("a letter a plot says what it is, and an id names one plot of this ring", () => {
    const p = M.makePlan({ ...kept.ring, rows: 2, cols: 4, squares: [[0, 0]], kinds: "htxcgnlz" });
    assert.deepStrictEqual(Array.from(M.states(p, 1)), [M.FREE, M.MINE, M.SHUT, M.SHARED, M.PRIZE, M.NEVER, M.SHARED, M.SHARED], "a letter not known is no home");
    assert.strictEqual(M.states(p, -1)[1], M.TAKEN);
    assert.strictEqual(M.idOf(p, 5), "r0-1-2");
    assert.strictEqual(M.plotOfId(p, "r0-1-2"), 5);
    for (const bad of ["r1-1-1", "r0-2-0", "r0-0-4", "r0-0", "", null, undefined, 5]) assert.strictEqual(M.plotOfId(p, bad), -1, String(bad));
  });

  // Worked out by hand: nobody is left with nothing to do, and nobody is offered what is not there.
  test("there is always a next step: a home, then a bunk, then the transport list", () => {
    const room = { bunks: 144, bunks_free: 1, waiting: 0, bunk: false, number: 0 };
    assert.deepStrictEqual(M.offer(room, false, 1), { says: "no_home", better: null, note: null, can: [] }, "a free home comes first");
    assert.deepStrictEqual(M.offer(room, false, 0).can, ["take_bunk"]);
    assert.deepStrictEqual(M.offer({ ...room, bunks_free: 0 }, false, 0).can, ["join_list"]);
    assert.strictEqual(M.offer({ ...room, bunks: 0, bunks_free: 0 }, false, 0).says, "list_offer_no_bunks", "no word of bunks where none stand");
    assert.deepStrictEqual(M.offer({ ...room, number: 214 }, false, 0), { says: "list_mine", better: "bunk_free_now", note: "bunk_note", can: ["take_bunk", "leave_list"] });
    assert.deepStrictEqual(M.offer(room, false, 3, false, true), { says: "not_open", better: null, note: "bunk_note", can: ["take_bunk"] }, "homes are not open, whatever is free");
    assert.strictEqual(M.offer(room, false, 0, true, true).says, "held_for_you", "but theirs is theirs");
    assert.strictEqual(M.offer(room, true, 0, true, false).better, "held_for_you");
    for (const { offer, home, held, free, closed, room: r } of kept.offers.filter((o) => o.room)) {
      assert.ok(home || held || r.bunk || r.number || (free && !closed) || offer.can.length, "nothing to do: " + JSON.stringify(r));
      assert.ok(!offer.can.includes("take_bunk") || r.bunks_free > 0, "a bunk that is not there");
    }
  });

  test("a point of the map answers with the plot drawn there, at every stop and either way up", () => {
    for (const [w, h] of [[1470, 456], [384, 567]]) for (const z of [0, 0.4, 1, 1.5, 2]) for (const i of [0, 30, 95, 191]) {
      const v = M.makeView(plan, w, h), m = M.middle(plan, i);
      Object.assign(v, { s: m.s, x: m.x, z });
      M.settle(plan, v);
      const at = M.toBox(plan, v, M.scales(plan, v), m.s, m.x);
      assert.strictEqual(M.plotUnder(plan, v, at[0], at[1]), i, [w, z, i].join(" "));
    }
  });
}
