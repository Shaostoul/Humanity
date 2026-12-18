// PARKED VANTAGES (2026-12-18). A vantage in tests/visual/vantages.json that was staged in a place
// the world no longer has carries `"parked": "<why, and what re-staging it needs>"`, and the probe
// sweep leaves it out, printing that sentence, instead of photographing whatever now stands at its
// pose and grading it against a description of something else.
//
// Why it exists: the operator's yes of 2026-12-18 ("Yes, delete them") retired the hand-made seed
// ship: the 55 x 89 m acre with its upstairs, stair, ladder, ramp, mushroom racks and plant room,
// First Street and the cabin block. The player's home is now one person's homestead on a cell of the
// generated colony ring (docs/design/ship-generator.md section 9). The vantages of those places are
// kept, not deleted (CLAUDE.md's forever-development rule: dev tooling is never trimmed), each with
// the sentence that says what its re-staging needs, the way the parked rigs refuse
// (scripts/lib/respawn-judge.js PARKED). Re-staging one is: give it a pose in a place that exists,
// rewrite its desc and expect from a capture, and delete its `parked` line.
//
// `--only` naming a parked vantage leaves it out the same way, so a parked vantage is never booted
// for by accident; one whose parked sentence is empty is not parked.

/** The vantages to photograph and the ones left out: `{ kept, parked }`, `parked` as
 *  `{ id, why }` in file order. A `parked` value that is not a non-empty string is not parked. */
function splitParked(vantages) {
  const kept = [];
  const parked = [];
  for (const v of vantages || []) {
    const why = typeof v.parked === "string" ? v.parked.trim() : "";
    if (why) parked.push({ id: v.id, why });
    else kept.push(v);
  }
  return { kept, parked };
}

/** One line per parked vantage, for the sweep's log. */
function parkedLines(parked) {
  return parked.map((p) => `  parked: ${p.id}: ${p.why}`);
}

module.exports = { splitParked, parkedLines };
