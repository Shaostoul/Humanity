// The judge of `just verify-start-folder` (scripts/verify-start-folder.js): did a HumanityOS started in a
// folder that its data is not in read every data file, and are the person's choices still theirs? From what
// game.log and base.log say and the settings before and after. Pure, so
// scripts/tests/start-folder-judge.test.js holds it to the operator's own log of 2026-12-23.

"use strict";

/** The lines of a log that say a data file could not be read or was not found. */
function unreadLines(text) {
  return String(text || "")
    .split(/\r?\n/)
    .filter((l) => /\bWARN\b|\bERROR\b/.test(l) && /data[\\/]/.test(l) && /could not be read|not found|is missing|refused \(|is not used|does not parse/.test(l))
    .map((l) => l.trim());
}

/** The starts of a run, in order. */
const WAYS = ["on its own", "through the base service", "with its data in the person's own folder"];

/** Judge one run. `run`:
 *    starts  [{ name, app, first_frame, world, logs: { "game.log": text, "base.log": text }, after }], `app`
 *            the folder its data folder is in, `after` the settings of `chosen` as they were read once it ended
 *    chosen  the settings written before the starts
 *  Returns { ok, checks: [{ id, ok, why }] }. */
function judgeStartFolder(run) {
  const checks = [];
  const check = (id, ok, why) => checks.push({ id, ok: !!ok, why });
  const starts = run.starts || [];
  check("every way", WAYS.every((n) => starts.some((s) => s.name === n)), `started: ${starts.map((s) => s.name).join(", ") || "nothing"}`);
  for (const s of starts) {
    check(`first_frame: ${s.name}`, s.first_frame, s.first_frame ? "drawn" : "no first frame");
    check(`world: ${s.name}`, s.world === true, s.world === true ? "entered" : `not entered (${s.world})`);
    for (const [log, text] of Object.entries(s.logs || {})) {
      const bad = unreadLines(text);
      check(`every file read: ${s.name}, ${log}`, String(text || "").length > 0 && bad.length === 0, bad.length ? `${bad.length} line(s), the first: ${bad[0].slice(0, 300)}` : String(text || "").length ? "nothing missing" : "the log is empty");
      const said = (String(text || "").match(/\[Start\] (.*)/) || [])[1];
      const right = !!said && said.toLowerCase().includes(`working in ${String(s.app).toLowerCase()}`);
      check(`works beside its data: ${s.name}, ${log}`, right, said || "the log does not say where it works");
    }
    const changed = Object.keys(run.chosen || {}).filter((k) => JSON.stringify(run.chosen[k]) !== JSON.stringify((s.after || {})[k]));
    check(`choices kept: ${s.name}`, Object.keys(run.chosen || {}).length > 0 && changed.length === 0, changed.length ? changed.map((k) => `${k} was ${JSON.stringify(run.chosen[k])}, now ${JSON.stringify((s.after || {})[k])}`).join("; ") : "every choice as it was");
  }
  const panics = starts.reduce((n, s) => n + Object.values(s.logs || {}).reduce((m, t) => m + (String(t || "").match(/PANIC/g) || []).length, 0), 0);
  check("no_panics", panics === 0, `${panics} PANIC line(s)`);
  if (run.error) check("ran to its end", false, run.error);
  return { ok: checks.every((c) => c.ok), checks };
}

function verdictLines(result) {
  const out = result.checks.map((c) => `  ${c.ok ? "ok  " : "FAIL"} ${c.id}: ${c.why}`);
  const failed = result.checks.filter((c) => !c.ok).length;
  out.push(result.ok ? `RESULT: PASS (${result.checks.length} checks)` : `RESULT: FAIL (${failed} of ${result.checks.length} checks)`);
  return out;
}

module.exports = { WAYS, unreadLines, judgeStartFolder, verdictLines };
