// Where the main thread's time goes in a running game (or any program), by function (2027-01-01).
//
//   node scripts/where-time-goes.js [--pid N] [--thread "helper 0"] [--seconds 20] [--every 10] [--under <text>] [--least 1] [--save FILE] [--read FILE]
//
// WHY. The Performance page's rows time what somebody thought of timing. On 2027-01-01 the row "lawns" took 4 ms outside the ship,
// where there is no lawn: something else ran in that part, and no row could say what. This asks the running game itself: it looks at the
// main thread's stack a hundred times a second (scripts/stackdump/hos-stackdump.rs, `--sample`) and counts in which functions it was.
// It starts nothing, changes nothing and needs no special build, only the .pdb file beside the program, which every build here leaves.
//
// It prints every function that was there in at least `--least` percent of the looks, with what it called in it and by itself.
// `--thread` looks at another thread than the main one, by its name: the cores that help with a picture are "helper 0" and on.
// What the compiler folded into its caller is counted as the caller's. `--under <text>` takes only the looks with a function whose name
// holds the text, and only what lies under it. `--save` keeps the looks in a file, and `--read` reads them back in place of a game.
"use strict";

const fs = require("fs");
const { spawnSync } = require("child_process");

/** A Rust symbol as one reads it: `_ZN4core3ptr..17h0123E` and `_RNvNtCs1_4core3ptr..` as `core::ptr..`; anything else as it is. */
function plain(name) {
  const [, module, symbol] = /^(?:([^!]*)!)?(.*)$/.exec(name);
  // One without a name of its own (`function_at`) says where it starts and which name comes before it.
  const near = /^(\?[0-9a-f]+~)(.*)$/.exec(symbol);
  if (near) return near[1] + plain(module && !/\.exe$/i.test(module) ? `${module}!${near[2]}` : near[2]);
  const old = /^_ZN(.*)E/.exec(symbol);
  let parts = [];
  if (old || symbol.startsWith("_R")) {
    const s = old ? old[1] : symbol.slice(2);
    for (let i = 0; i < s.length; ) {
      const m = /^(\d+)_?/.exec(s.slice(i));
      // In the newer way of writing a name, `s_` and `Cs1a2b_` number things and are no part of the name.
      const skip = !old && /^(?:Cs|s|S|B)[0-9a-zA-Z]*_/.exec(s.slice(i));
      if (skip) { i += skip[0].length; continue; }
      if (!m) { i += 1; continue; }
      const from = i + (old ? m[1].length : m[0].length);
      const part = s.slice(from, from + Number(m[1]));
      if (part.length === Number(m[1]) && part.length > 0) parts.push(part);
      i = from + Number(m[1]);
    }
    if (old && /^h[0-9a-f]{16}$/.test(parts[parts.length - 1] || "")) parts.pop();
  }
  const said = parts.length ? parts.join("::") : symbol;
  return module && !/\.exe$/i.test(module) ? `${module}!${said}` : said;
}

/** The looks of a dump, `{ row: [outermost .. innermost], n }`. */
function looks(text) {
  const out = [];
  for (const line of text.split(/\r?\n/).slice(1)) {
    const m = /^(.*) (\d+)$/.exec(line);
    if (m) out.push({ row: m[1].split(";").map(plain), n: Number(m[2]) });
  }
  return out;
}

/** Each function's share of the looks: `all` with what it called, `own` by itself; `under`: only below a function with that in its name. */
function shares(rows, under) {
  const all = new Map();
  const own = new Map();
  let total = 0;
  for (const { row, n } of rows) {
    const from = under ? row.findIndex((f) => f.includes(under)) : 0;
    if (from < 0) continue;
    total += n;
    const part = row.slice(from);
    for (const f of new Set(part)) all.set(f, (all.get(f) || 0) + n);
    const last = part[part.length - 1];
    own.set(last, (own.get(last) || 0) + n);
  }
  return { total, all, own };
}

function main(argv) {
  const of = (flag, other) => (argv.includes(flag) ? argv[argv.indexOf(flag) + 1] : other);
  const file = of("--read", null);
  let text = file && fs.readFileSync(file, "utf8");
  if (!text) {
    const seconds = Number(of("--seconds", 20));
    const every = Number(of("--every", 10));
    let pid = of("--pid", null);
    if (!pid) {
      // The game, not the base service that waits in the background: the largest of them.
      const list = spawnSync("tasklist", ["/FI", "IMAGENAME eq HumanityOS.exe", "/FO", "CSV", "/NH"], { encoding: "utf8", windowsHide: true }).stdout || "";
      const found = [...list.matchAll(/^"[^"]*","(\d+)","[^"]*","[^"]*","([^"]*)"/gm)].map((m) => [Number(m[2].replace(/\D/g, "")), m[1]]).sort((a, b) => b[0] - a[0]);
      if (!found.length) return console.error("where-time-goes: no game is running (or say --pid N)"), 1;
      pid = found[0][1];
    }
    const d = require("./lib/stack-dump.js").dumperExe();
    if (!d.ok) return console.error(d.error), 1;
    const r = spawnSync(d.exe, [pid, "--sample", String(Math.round((seconds * 1000) / every)), "--every", String(every), ...(of("--thread", null) ? ["--thread", of("--thread")] : [])], { encoding: "utf8", maxBuffer: 1 << 28, windowsHide: true });
    if (r.status !== 0) return console.error(`where-time-goes: ${(r.stderr || "").trim() || r.error}`), 1;
    text = r.stdout;
  }
  if (of("--save", null)) fs.writeFileSync(of("--save"), text);
  const least = Number(of("--least", 1));
  const whole = looks(text);
  const every = whole.reduce((a, l) => a + l.n, 0);
  const s = shares(whole, of("--under", null));
  console.log(`${text.split(/\r?\n/)[0]}; ${s.total} of ${every} counted`);
  console.log("  with what it calls | by itself | percent of all looks");
  for (const [f, n] of [...s.all].sort((a, b) => b[1] - a[1])) {
    const pc = (v) => ((v * 100) / every).toFixed(1).padStart(6);
    if ((n * 100) / every >= least) console.log(`${pc(n)} ${pc(s.own.get(f) || 0)}  ${f}`);
  }
  return 0;
}

module.exports = { plain, looks, shares };
if (require.main === module) process.exit(main(process.argv.slice(2)));
