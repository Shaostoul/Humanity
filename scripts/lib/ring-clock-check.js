// The rig's ring clock gate (BUG-NEW-3, 2026-12-24): the ship's ring is lit by the ship's own hour,
// from inside and from outside.
//
// From v0.1599 a camera outside the ship saw the ring lit by the clock of longitude 0, eight hours off
// the ship's own: full daylight at its midnight, brown evening at its noon. Two vantages photographed
// just that and passed, because nothing but an eye judged them, and the eye that did passed them too.
//
// The game writes the ring's light into every screenshot's done file (engine/zone_view.rs `ring_json`):
// `ring_light` = {inside, hour, lux, street_lamps}, or null while no ring of the ship is lit. A vantage with
// `ring_clock: {hour, inside}` fails unless the ring was lit at that hour (a 24-hour dial, noon at 12) seen
// from that side of the glass, and its light fits the hour: a sunline by day, street lamps by night.
"use strict";

/** Hours the reading may be off: the rig's clock runs on for the settle and the capture. */
const SLACK_H = 0.25;

/** The way round a 24-hour dial between two hours, 0 to 12. */
function apart(a, b) {
  const d = (((a - b) % 24) + 24) % 24;
  return Math.min(d, 24 - d);
}

/**
 * Judge one capture. `vantage` is the vantages.json entry, `shot` the parsed done file.
 * Returns {judged, ok, message, reading}.
 */
function judgeRingClock(vantage, shot) {
  const want = vantage && vantage.ring_clock;
  if (!want) return { judged: false, ok: true, message: "no ring_clock on this vantage", reading: null };
  const got = shot ? shot.ring_light : undefined;
  if (!got || typeof got.hour !== "number") {
    return { judged: true, ok: false, message: "the done file carries no ring_light reading (an older exe, or no ring of the ship is lit)", reading: got || null };
  }
  const read = `the ring read ${got.hour.toFixed(2)} h from ${got.inside ? "inside" : "outside"}, ${Math.round(got.lux)} lux, street lamps at ${got.street_lamps}`;
  const wrong = [];
  if (apart(got.hour, want.hour) > SLACK_H) wrong.push(`the ship's hour there is ${want.hour}`);
  if (got.inside !== want.inside) wrong.push(`the picture is meant from ${want.inside ? "inside" : "outside"}`);
  // Well inside the day (8 to 16) and the night (21 to 3); the hours between are dawn and dusk.
  if (apart(want.hour, 12) <= 4 && !(got.lux > 1000 && got.street_lamps === 0)) wrong.push("it is day there");
  if (apart(want.hour, 0) <= 3 && !(got.lux < 1 && got.street_lamps > 0.9)) wrong.push("it is night there");
  return { judged: true, ok: wrong.length === 0, message: wrong.length ? `${read}, but ${wrong.join(", and ")}` : read, reading: got };
}

module.exports = { judgeRingClock };
