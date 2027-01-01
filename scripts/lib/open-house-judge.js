// The judge of `just verify-open-house` (scripts/verify-copresence.js --open-house;
// docs/design/who-may-come-in.md, rungs 1 and 2): does a home let the real game in exactly as long as its
// person says so? One game and one scripted neighbour, Ada (second-player.js), on a throwaway relay.
//
// The rig's record (its manifest) and the relay's log go in, a list of checks comes out; pure, so a saved run
// is judged again with --dry-verdict and the tests (scripts/tests/open-house-judge.test.js) need no game.
//
//   homes        both hold a home, and not the same one
//   gardens      the game walks from one street through two gardens that lie back to back to the next, and back: nothing stops it
//                and the server never puts it back (no fences between homes, 2026-12-31)
//   shut         with the choice as it is born (nobody), the game walks in at Ada's gate and through her garden with nobody putting it back
//                (no fences between homes, 2026-12-31), and her house stops it: it ends before her front door
//   told_open    Ada chooses everybody: the game hears of it at once
//   walked_in    the game walks through the gate and her front door into her house, never put back, and Ada
//                sees it in there
//   opened_near  her home is the one the game opened for this player, so its rooms are there to look at
//   sent         the game opened its own home too, and the server shows it to Ada, with no name in it
//   real_rooms   Ada shows that copy as her own rooms, and in the game they stand on her plot, furnished
//   told_shut    Ada chooses nobody again: the game hears of it at once
//   a_minute     whoever is inside is not thrown out at once, and is on the street a minute later, by the
//                server's own word (visit_over)
//   private      no line of the relay's log has Ada's key beside her home
//   pictures     the shut front door with what it says, the gate with its sign, and the room, were photographed (a person looks at them)
//   clean        no panic, and nothing read from built-in data

"use strict";

/** How far past the line a step still counts as outside, metres (home_doors.rs EDGE_M). */
const EDGE_M = 0.5;
/** How far from where a guest stands in her house the shut door keeps the game, metres: nearer is inside, and farther than the second it was
 *  stopped by something else on the way. */
const SHORT_OF_M = 1;
const AT_THE_HOUSE_M = 8;
/** How soon the game must hear that a home opened or shut, seconds. */
const TOLD_WITHIN_S = 5;
/** The fewest pieces that make a furnished home: a new homestead has about ninety. */
const FURNISHED = 50;
/** How long whoever is inside has to leave, seconds (home_doors.rs LEAVE_S), and how much later the rig may
 *  see them outside: the server looks at the next step they send, and the rig looks every two seconds. */
const LEAVE_S = 60;
const LEAVE_LATE_S = 15;
/** The server's word for a visit that ended (move_check.rs VISIT_OVER). */
const VISIT_OVER = "visit_over";

const num = (v) => (typeof v === "number" && Number.isFinite(v) ? v : null);
const m1 = (v) => (num(v) === null ? "?" : v.toFixed(1));

/** How far past the gate's line `p` stands, metres: above 0 on the plot, below 0 on the street. `door` is the
 *  rig's own reading of the game's door points ({ axis, mouth_plot, step_zone, step_plot }). Null without them. */
function pastGate(door, p) {
  if (!door || !Array.isArray(p) || !Array.isArray(door.mouth_plot)) return null;
  const k = door.axis === "x" ? 0 : 2;
  const way = Math.sign(door.step_plot[k] - door.step_zone[k]);
  return way * (p[k] - door.mouth_plot[k]);
}

/** Is `p` over the floor of `box` ({ min, max })? */
function onPlot(box, p) {
  return !!box && Array.isArray(p) && [0, 2].every((k) => p[k] >= box.min[k] && p[k] <= box.max[k]);
}

/** Every check of a run: { checks: [{ id, ok, detail }], pass }. `relayLog` is the relay's log's text, or null. */
function judgeOpenHouse(m, { relayLog = null } = {}) {
  const checks = [];
  const check = (id, ok, detail) => checks.push({ id, ok: !!ok, detail });
  const ada = m.ada || {};
  const game = m.game || {};
  const box = m.her_box || null;

  check("homes", ada.plot && game.plot && ada.plot !== game.plot, `Ada holds ${ada.plot || "no home"}, the game ${game.plot || "no home"}`);

  const moves = (r) => (num(r.corrections_after) === null || num(r.corrections_before) === null ? null : r.corrections_after - r.corrections_before);
  const over = m.gardens || {};
  check(
    "gardens",
    over.there === true && over.back === true && moves(over) === 0,
    over.there === undefined ? "the walk through the gardens was not recorded" : `${over.there ? "to the next street" : `stopped at ${JSON.stringify(over.end)}`}${over.back ? " and back" : ""}; put back ${moves(over) ?? "an unknown number of"} times`
  );

  const shut = m.shut || {};
  const offHouse = (p) => (Array.isArray(p) && Array.isArray(shut.target) ? Math.hypot(p[0] - shut.target[0], p[2] - shut.target[2]) : null);
  const nearest = Math.min(...[...(shut.track || []), shut.end].map(offHouse).filter((v) => v !== null));
  const end = offHouse(shut.end);
  const garden = pastGate(m.door, shut.end);
  const moved = moves(shut);
  check(
    "shut",
    end !== null && shut.arrived === false && nearest >= SHORT_OF_M && end <= AT_THE_HOUSE_M && garden > EDGE_M && moved === 0 && (shut.open_homes || []).length === 0,
    end === null
      ? "the walk to the shut house was not recorded"
      : `the walk ended ${m1(garden)} m past the gate's line, ${m1(end)} m from where a guest stands in her house, and was never nearer than ${m1(nearest)} m (${SHORT_OF_M} to ${AT_THE_HOUSE_M} m: at the shut door); put back ${moved === null ? "an unknown number of" : moved} times; ${(shut.open_homes || []).length} homes said to be open`
  );

  const told = (id, r, want) =>
    check(
      id,
      r && r.answered === want && num(r.told_after_s) !== null && r.told_after_s <= TOLD_WITHIN_S,
      !r ? "not recorded" : `the server answered Ada "${r.answered || "nothing"}"; the game ${num(r.told_after_s) === null ? "never heard of it" : `heard of it ${m1(r.told_after_s)} s later`} (at most ${TOLD_WITHIN_S} s)`
    );
  told("told_open", m.opened, "everybody");

  const inside = m.walk_in || {};
  const seen = (inside.seen_by_ada || []).filter((p) => onPlot(box, p)).length;
  const put_back = num(inside.corrections_after) === null || num(inside.corrections_before) === null ? null : inside.corrections_after - inside.corrections_before;
  check(
    "walked_in",
    inside.arrived === true && onPlot(box, inside.at) && put_back === 0 && seen > 0,
    `the game ${inside.arrived ? "arrived" : "did NOT arrive"} in her house${onPlot(box, inside.at) ? "" : ", or not on her plot"}; put back ${put_back === null ? "an unknown number of" : put_back} times on the way; Ada saw it on her plot at ${seen} places`
  );
  check(
    "opened_near",
    ada.plot && inside.near === ada.plot && (inside.open_plots || []).includes(ada.plot),
    `the home opened for this player: ${inside.near || "none"}; its rooms laid out: ${(inside.open_plots || []).join(", ") || "none"}`
  );
  const copied = m.copied || {};
  check(
    "sent",
    num(copied.bytes) > 0 && copied.name === "" && copied.plot === game.plot,
    copied.plot ? `Ada was shown the home on ${copied.plot}: ${copied.bytes} bytes, ${copied.machines} machines, ${copied.name ? `named "${copied.name}"` : "no name"}` : `Ada was never shown the game's home: ${copied.error || "not recorded"}`
  );
  const shown = inside.shown_home || {};
  check(
    "real_rooms",
    ada.plot && shown.plot === ada.plot && num(shown.pieces) >= FURNISHED,
    shown.plot ? `on ${shown.plot} stand its own walls and ${shown.pieces} pieces of furniture (at least ${FURNISHED})` : "a plain home stood there while the game was inside"
  );
  told("told_shut", m.shut_again, "nobody");

  const out = m.put_out || {};
  const on = (out.track || []).filter((t) => onPlot(box, t.at));
  const off = (out.track || []).find((t) => !onPlot(box, t.at));
  check(
    "a_minute",
    on.length > 0 && off && off.t_s >= LEAVE_S && off.t_s <= LEAVE_S + LEAVE_LATE_S && out.reason === VISIT_OVER,
    !(out.track || []).length
      ? "not recorded"
      : inside.arrived !== true
      ? "not judged: the game never came into her house, and nobody is put out of a garden"
      : `still inside ${on.length ? m1(on[on.length - 1].t_s) : "0"} s after Ada shut her home, ${off ? `on the street at ${m1(off.t_s)} s` : "and never put on the street"} (${LEAVE_S} s, and at most ${LEAVE_LATE_S} s late); the server's word: ${out.reason || "none"}`
  );

  const lines = typeof relayLog === "string" ? relayLog.split(/\r?\n/) : null;
  const key = typeof ada.key === "string" && ada.key.length >= 12 ? ada.key.slice(0, 12).toLowerCase() : null;
  const telling = lines && key && ada.plot ? lines.filter((l) => l.toLowerCase().includes(key) && l.includes(ada.plot)) : null;
  check("private", telling && telling.length === 0, telling === null ? "the relay's log or Ada's key was not recorded" : telling.length ? `the relay's log says who lives where: ${telling[0].slice(0, 160)}` : "no line of the relay's log has Ada's key beside her home");

  const shots = m.pictures || {};
  check("pictures", shots.door && shots.gate && shots.inside, `the shut door: ${shots.door || "NOT taken"}; the gate: ${shots.gate || "NOT taken"}; the room: ${shots.inside || "NOT taken"}`);

  const builtin = m.builtin_data || [];
  check("clean", m.panics === 0 && builtin.length === 0, `${m.panics} panics; ${builtin.length ? `built-in data was read: ${builtin[0]}` : "every data file read from disk"}`);

  const aborted = (m.steps || []).find((s) => s.id === "abort" || s.id === "timeout");
  if (aborted) check(aborted.id, false, aborted.detail);
  return { checks, pass: checks.every((c) => c.ok) };
}

module.exports = { EDGE_M, LEAVE_S, VISIT_OVER, pastGate, onPlot, judgeOpenHouse };
