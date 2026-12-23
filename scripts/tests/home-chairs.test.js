// A CHAIR AT A TABLE FACES IT (data/machines/home*.ron).
//
// A chair's front is its own -Z (data/characters/interactions.ron, "chair_seat"), so its row's turn says
// where its back stands. While chairs were plain blocks of one height with the desk nobody saw that the
// player's own chair had its back through the desk top; the chair of 2026-12-23 has a real back, and it
// came up through the oak. Sixteen dining chairs and four garden chairs had their backs to the table too.
//
// Seen RED 2026-12-23 on the rows as they were: "home_cell.ron: chair_1 has its back to table_1", and
// eighteen more in home.ron and home_solo.ron.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const MACHINES = path.resolve(__dirname, '..', '..', 'data', 'machines');
/** What a person sits AT (the kinds a chair is drawn up to), and how near a chair must stand to be at it. */
const SAT_AT = /^(desk|dining_table|side_table)$/;
const NEAR_M = 2.0;
/** Chairs that stand by a table to look at something else. */
const LOOKS_AWAY = { 'home_cell.ron': ['seat_1'] }; // the seat in the sun: the garden before it, its table behind

function rows(file) {
  const text = fs.readFileSync(path.join(MACHINES, file), 'utf8');
  const re = /id:\s*"([^"]+)",\s*machine:\s*"([^"]+)",\s*room:\s*"([^"]+)",\s*offset:\s*\(([^)]+)\),\s*rotation:\s*([\d.]+)/g;
  return [...text.matchAll(re)].map((m) => ({ id: m[1], machine: m[2], room: m[3], at: m[4].split(',').map(Number), turn: Number(m[5]) }));
}

test('a chair at a table or a desk faces it', () => {
  const wrong = [];
  let seen = 0;
  for (const file of fs.readdirSync(MACHINES).filter((f) => /^home.*\.ron$/.test(f)).sort()) {
    const all = rows(file);
    for (const chair of all.filter((r) => r.machine === 'chair' && !(LOOKS_AWAY[file] || []).includes(r.id))) {
      const near = all
        .filter((t) => SAT_AT.test(t.machine) && t.room === chair.room && Math.abs(t.at[1] - chair.at[1]) < 0.5)
        .map((t) => ({ t, dx: t.at[0] - chair.at[0], dz: t.at[2] - chair.at[2] }))
        .map((n) => ({ ...n, d: Math.hypot(n.dx, n.dz) }))
        .sort((a, b) => a.d - b.d)[0];
      if (!near || near.d > NEAR_M) continue;
      seen += 1;
      const a = (chair.turn * Math.PI) / 180;
      // Its front, -Z turned by the row: how much of it points at the table.
      const toward = (near.dx * -Math.sin(a) + near.dz * -Math.cos(a)) / near.d;
      if (toward < -0.5) wrong.push(`${file}: ${chair.id} has its back to ${near.t.id}`);
    }
  }
  assert.ok(seen >= 20, `only ${seen} chairs stand at a table: the rows are read wrong`);
  assert.deepStrictEqual(wrong, []);
});
