#!/usr/bin/env node
// Who asks for memory in a picture, how often and how much: the biggest askers in a running game (2027-01-02).
//
//   node scripts/who-asks-for-memory.js [--pid N] [--debug DIR] [--pictures 20] [--top 10] [--by bytes|times|big] [--save FILE] [--read FILE]
//
// WHY. scripts/where-time-goes.js tells where the main thread's time goes; on 2027-01-02 two fifths of it went into Windows' memory
// manager. This tells who sends it there: a list built anew in every picture, a growing one that is moved ten times, a copied name.
//
// HOW. It drops debug/memory_request.json for the game (`--debug`, the rig's own folder by default), which then notes every request of
// its main thread for that many pictures, by the calls it came from (crates/humanity-core/src/heap_sites.rs), and has the calls named
// from the .pdb beside the program (scripts/stackdump/hos-stackdump.rs, `--name`). Each request counts for the innermost function of our
// own it came from, with the library's function we called. `big` is how many were of 32 KB and more. `--save` keeps the named notes,
// `--read` makes the list from them again with no game.
"use strict";

const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { plain } = require("./where-time-goes.js");

const REPO = path.resolve(__dirname, "..");

/** The named notes: `{ pictures, lost, rows: [{ grown, times, bytes, big, calls: [{ function, place }] }] }`, the nearest call first. */
function notes(text) {
  const [first, ...lines] = text.split(/\r?\n/);
  const m = /^pictures (\d+) lost (\d+)$/.exec(first.trim());
  if (!m) throw new Error(`not the notes of who asks for memory: "${first.slice(0, 60)}"`);
  const rows = lines.filter(Boolean).map((l) => {
    const [kind, times, bytes, big, calls = ""] = l.split(" ");
    const named = calls.split(";").filter(Boolean).map((c) => {
      const at = c.lastIndexOf("|");
      return { function: plain(at < 0 ? c : c.slice(0, at)), place: at < 0 ? "" : c.slice(at + 1) };
    });
    return { grown: kind === "grown", times: Number(times), bytes: Number(bytes), big: Number(big), calls: named };
  });
  return { pictures: Number(m[1]), lost: Number(m[2]), rows };
}

/** Whose request it is: the innermost function of ours, and the library's function it had called ("" when it asked by itself). */
function asker(calls) {
  const ours = (f) => /^<?humanity_/.test(f) && !/heap_sites/.test(f);
  const i = calls.findIndex((c) => ours(c.function));
  if (i < 0) return { who: calls.length ? calls[calls.length - 1].function : "?", place: "", through: "" };
  const plumbing = /^(<?alloc::|<?core::|<?std::|__rust|__rdl|__rg|<?hashbrown::)/;
  const between = calls.slice(0, i).map((c) => c.function).filter((f) => !/heap_sites|!/.test(f));
  const library = between.filter((f) => !plumbing.test(f));
  return { who: calls[i].function, place: calls[i].place, through: library.length ? library[library.length - 1] : "" };
}

/** The askers, each with what it asked for in one picture. */
function askers({ pictures, rows }) {
  const all = new Map();
  for (const r of rows) {
    const a = asker(r.calls);
    const key = `${a.who}|${a.place}|${a.through}`;
    const s = all.get(key) || { ...a, times: 0, bytes: 0, big: 0, grown: 0 };
    s.times += r.times / pictures;
    s.bytes += r.bytes / pictures;
    s.big += r.big / pictures;
    if (r.grown) s.grown += r.times / pictures;
    all.set(key, s);
  }
  return [...all.values()];
}

/** Ask the running game and have the answer named: the text `notes` reads. */
function ask(pid, debug, pictures) {
  const WR = require("./lib/write-request.js");
  const done = path.join(debug, "memory_done.json");
  fs.rmSync(done, { force: true });
  WR.writeRequest(path.join(debug, "memory_request.json"), { pictures });
  const until = Date.now() + 120_000;
  while (!fs.existsSync(done)) {
    if (Date.now() > until) throw new Error(`no answer in ${debug} after two minutes: does a game run there, and in the world?`);
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
  }
  const d = require("./lib/stack-dump.js").dumperExe();
  if (!d.ok) throw new Error(d.error);
  const answer = JSON.parse(fs.readFileSync(done, "utf8"));
  console.log(`there is: ${Object.entries(answer.counts || {}).map(([k, n]) => `${k} ${n}`).join(", ")}\n`);
  const file = path.join(path.dirname(debug), answer.file);
  const r = spawnSync(d.exe, [String(pid), "--name", file], { encoding: "utf8", timeout: 180_000, maxBuffer: 1 << 28, windowsHide: true });
  if (r.status !== 0) throw new Error((r.stderr || "").trim() || String(r.error));
  return r.stdout;
}

function main(argv) {
  const of = (flag, other) => (argv.includes(flag) ? argv[argv.indexOf(flag) + 1] : other);
  const read = of("--read", null);
  const debug = path.resolve(of("--debug", path.join(REPO, ".probe-rig", "debug")));
  const pid = of("--pid", null) || (!read && fs.readFileSync(path.join(path.dirname(debug), "probe_pid.txt"), "utf8").trim());
  const text = read ? fs.readFileSync(read, "utf8") : ask(pid, debug, Number(of("--pictures", 20)));
  if (of("--save", null)) fs.writeFileSync(of("--save"), text);
  const told = notes(text);
  const list = askers(told);
  const sum = (k) => list.reduce((a, s) => a + s[k], 0);
  const mb = (b) => (b / 1048576).toFixed(2);
  console.log(`a picture asks ${sum("times").toFixed(0)} times for ${mb(sum("bytes"))} MB, ${sum("big").toFixed(0)} times for 32 KB or more${told.lost ? `; ${told.lost} requests found no room in the notes` : ""} (${told.pictures} pictures)`);
  for (const by of of("--by", null) ? [of("--by")] : ["bytes", "times", "big"]) {
    console.log(`\nby ${by}:\n      MB   times  grown    big  who`);
    for (const s of [...list].sort((a, b) => b[by] - a[by]).slice(0, Number(of("--top", 10)))) {
      console.log(`${mb(s.bytes).padStart(8)}${s.times.toFixed(0).padStart(8)}${s.grown.toFixed(0).padStart(7)}${s.big.toFixed(1).padStart(7)}  ${s.who} (${s.place})${s.through ? ` through ${s.through}` : ""}`);
    }
  }
  return 0;
}

if (require.main === module) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (e) {
    console.error(`who-asks-for-memory: ${e.message}`);
    process.exitCode = 1;
  }
}
module.exports = { notes, asker, askers };
