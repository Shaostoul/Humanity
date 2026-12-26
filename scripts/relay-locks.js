#!/usr/bin/env node
// The relay takes its locks in one order (BUG-795, 2026-12-26).
//
//   node scripts/relay-locks.js          the check: exit 1 where two of the relay's locks are waited for in two orders, or one
//                                        is asked for again by whoever holds it
//   node scripts/relay-locks.js --show   every lock that is waited for while another is held, and where
//
// WHY. As long as the relay's locks are always taken in one order, nobody can wait for somebody who waits for them. No test finds
// a place that does otherwise by chance, so it is looked for in the text: from where a lock of `RelayState` is taken until it is
// let go, which others are waited for, there or in the functions called there? That may have no circle.
//
// It reads Rust as text, by the language's own rule for how long a lock is held: a `let` that keeps it holds it to the end of its
// block (or its `drop`); anything else to the end of the statement, a struct literal's other fields and the arms of a `match` on it
// included, an `if`'s condition only to its `{`, and what an arm or a field of `json!` takes only to its comma. A call is followed where it is waited for: `door::knock(..).await` into door.rs, a
// bare `knock(..).await` into the same file, and where neither has one, into whatever has that name.
//
// ONE LOCK TWICE (2026-12-26). The small locks (a `std::sync` one, or a function that hands one out, as `state.line()`) are never held
// over a wait, so they have no order to keep; but `(state.line().a(), state.line().b())` holds the first to the end of the
// statement and waits for itself for ever, and the whole relay with it. That is looked for in each function's own text.
"use strict";

const fs = require("fs");
const path = require("path");

const RELAY = path.join(__dirname, "..", "src", "relay");
/** Names of functions that are also what everything else is called: never followed. */
const COMMON = new Set(["read", "write", "lock", "next", "send", "recv", "get", "insert", "remove", "new", "run", "push", "take", "open", "close", "wait", "changed"]);

/** The text with comments and strings blanked, every character still where it was. Pure. */
function blanked(s) {
  const gone = (m) => m.replace(/[^\n]/g, " ");
  return s.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|r(#*)"[\s\S]*?"\1|b?"(?:\\[\s\S]|[^"\\])*"|'(?:\\.[^']*|[^'\\])'/g, gone);
}

/** Where the bracket opened at `at` closes. */
function closes(s, at) {
  let d = 0;
  for (let i = at; i < s.length; i++) {
    if ("([{".includes(s[i])) d++;
    else if (")]}".includes(s[i]) && --d === 0) return i;
  }
  return s.length;
}

/** Whether the `{` at `at` begins a struct's fields and not a block. */
function isStruct(s, at) {
  const before = s.slice(Math.max(0, at - 160), at).trimEnd();
  return /(^|[^\w])([A-Z]\w*)$/.test(before) && !/(->|\bimpl\b|\bfor\b|\bstruct\b|\benum\b|\bmatch\b|\bif\b|\bin\b|\bwhile\b)[^;{}()]*$/.test(before);
}

/** How many brackets around `at` close before the comma that ends what it stands in, an arm of a `match` or a field of `json!` (each is
 *  a statement of its own there); null where it stands in neither. */
function toItsComma(s, at) {
  let out = 0;
  for (let i = at - 1, d = 0; i >= 0; i--) {
    if (")]}".includes(s[i])) d++;
    else if ("([{".includes(s[i]) && d-- === 0) {
      if (s[i] === "{" && !isStruct(s, i)) return /\bmatch\b[^;{}]*$|\bjson!\s*\(\s*$|[^:]:\s*$/.test(s.slice(Math.max(0, i - 300), i)) ? out : null;
      [out, d] = [out + 1, 0];
    }
  }
  return null;
}

/** Where in `s` a lock taken at `from`, the taking written up to `to`, is held: from where to where, as pairs. Pure. */
function held(s, from, to) {
  // Back to where its statement begins.
  let start = from;
  for (let d = 0; start > 0; start--) {
    const c = s[start - 1];
    if (")]".includes(c)) d++;
    else if ("([".includes(c)) d = Math.max(0, d - 1);
    else if (c === "}") {
      if (d === 0 && /^\s*\n/.test(s.slice(start))) break;
      d++;
    } else if (c === "{") {
      if (d > 0) d--;
      else if (!isStruct(s, start - 1)) break;
    } else if (c === ";" && d === 0) break;
  }
  const said = s.slice(start, from);
  const asked = /(?:^|[^\w])(if|while|match|for)\b(\s+let\b)?[^{};]*$/.exec(said);
  // (`let on = *state.lockdown.read().await;` keeps a copy and not the lock; `&mut *` keeps the lock.)
  const kept = /^\s*let\s+(?:mut\s+)?(\w+)\s*(?::[^=]*)?=\s*(?:&\s*(?:mut\s+)?\*?)?[\w\s.:]*$/.exec(said);
  if (kept && /^\s*;/.test(s.slice(to))) {
    const where = [];
    let a = to;
    for (let i = to, d = 0; i < s.length; i++) {
      if (s[i] === "{") d++;
      else if (s[i] === "}" && --d < 0) return [...where, [a, i]];
      else if (s.startsWith(`drop(${kept[1]})`, i)) {
        where.push([a, i]);
        if (d === 0) return where;
        // Let go in one branch: the rest of that branch is without it, what comes after the branch is not.
        for (let e = 0; i < s.length && e >= 0; i++) e += s[i] === "{" ? 1 : s[i] === "}" ? -1 : 0;
        d--;
        a = i--;
      }
    }
    return [...where, [a, s.length]];
  }
  const control = /^\s*(?:else\s+)?(if|while|match|for)\b/.test(said);
  const comma = toItsComma(s, from);
  for (let i = to, d = 0; i < s.length; i++) {
    const c = s[i];
    if (c === "{" && d <= 0 && asked && !asked[2] && /if|while/.test(asked[1])) return [[to, i]];
    if (c === "," && comma !== null && d === -comma) return [[to, i]];
    if ("([{".includes(c)) d++;
    else if (")]}".includes(c)) {
      d--;
      if (c === "}" && d === 0 && control && !/^\s*(else\b|\.|\?)/.test(s.slice(i + 1, i + 40))) return [[to, i]];
      // Past the end of the block it stands in; a struct's or a call's own closing bracket is not one.
      if (c === "}" && d < 0 && s.slice(i + 1).match(/^\s*([\s\S])/)?.[1] !== ")" && !structCloses(s, i)) return [[to, i]];
    } else if (c === ";" && d <= 0) return [[to, i]];
  }
  return [[to, s.length]];
}

/** Whether the `}` at `at` ends a struct's fields. */
function structCloses(s, at) {
  let d = 0;
  for (let i = at; i >= 0; i--) {
    if (s[i] === "}") d++;
    else if (s[i] === "{" && --d === 0) return isStruct(s, i);
  }
  return false;
}

/** The locks somebody waits for, as RelayState has them: fields that are a tokio lock, and the two that stand in a type of their own. */
function locksIn(relay) {
  const at = relay.indexOf("pub struct RelayState {");
  const fields = relay.slice(at, closes(relay, relay.indexOf("{", at)));
  const names = [...fields.matchAll(/\bpub\s+(\w+):\s*(?:tokio::sync::)?(RwLock|tokio::sync::Mutex|Mutex)</g)].filter((m) => !/std::sync::Mutex$/.test(fields.slice(m.index, m.index + m[0].length - 1))).map((m) => m[1]);
  if (/\bpub\s+attacks:\s*tokio::sync::Mutex</.test(fields) && !names.includes("attacks")) names.push("attacks");
  return [...new Set([...names, "game_world", "told"])];
}

/** { "held -> waited for": [where] } of the files `{ name: text }`. Pure. */
function edges(files, locks) {
  const taking = new RegExp(`\\.\\s*(${locks.join("|")})\\s*\\.\\s*(?:read|write|lock)\\(\\)\\s*\\.\\s*await`, "g");
  const funcs = [];
  for (const [file, text] of Object.entries(files)) {
    const tests = text.search(/#\[cfg\(test\)\]\s*(#\[[^\n]*\]\s*)?(pub(\([a-z]+\))? )?mod \w+ \{/);
    const s = blanked(tests < 0 ? text : text.slice(0, tests));
    // What a spawned task does, nobody here waits for.
    const spawned = [...s.matchAll(/\b(?:tokio::)?(?:task::)?spawn(?:_blocking)?\(/g)].map((m) => [m.index, closes(s, m.index + m[0].length - 1)]);
    for (const m of s.matchAll(/\basync fn (\w+)|\basync move \{/g)) {
      const args = m[1] ? closes(s, s.indexOf("(", m.index)) : m.index;
      const open = s.indexOf("{", args);
      if (open < 0) continue;
      const own = [open, closes(s, open)];
      const within = (at) => !spawned.some(([a, b]) => a > own[0] && b <= own[1] && at > a && at < b);
      funcs.push({ file, s, name: m[1] || null, own, within, line: (at) => s.slice(0, at).split("\n").length });
    }
  }
  const byName = new Map();
  for (const f of funcs) if (f.name && !COMMON.has(f.name)) byName.set(f.name, [...(byName.get(f.name) || []), f]);
  const takes = (f, a, b) => [...f.s.slice(a, b).matchAll(taking)].map((m) => ({ lock: m[1], at: a + m.index, end: a + m.index + m[0].length })).filter((t) => f.within(t.at));
  const calls = (f, a, b) =>
    [...f.s.slice(a, b).matchAll(/(?:\b(\w+)\s*::\s*)?\b(\w+)\s*(?:::<[^>()]*>)?\(/g)].flatMap((m) => {
      const same = byName.get(m[2]);
      const at = a + m.index;
      if (!same || !f.within(at) || !/^\s*\.\s*await\b/.test(f.s.slice(closes(f.s, at + m[0].length - 1) + 1))) return [];
      const there = same.filter((g) => (m[1] ? new RegExp(`(^|/)${m[1]}(/mod)?\\.rs$`).test(g.file) : g.file === f.file));
      return there.length ? there : same;
    });
  // Everything a function waits for, itself or through whom it calls.
  const named = funcs.filter((f) => f.name);
  for (const f of named) [f.waits, f.calls] = [new Set(takes(f, ...f.own).map((t) => t.lock)), calls(f, ...f.own)];
  for (let more = true; more; ) {
    more = false;
    for (const f of named) for (const c of f.calls) for (const l of c.waits) if (!f.waits.has(l)) more = !!f.waits.add(l);
  }
  const out = {};
  for (const f of funcs) {
    for (const t of takes(f, ...f.own)) {
      const add = (lock, how) => (out[`${t.lock} -> ${lock}`] ||= new Set()).add(`${f.file}:${f.line(t.at)}${f.name ? ` ${f.name}` : ""}${how}`);
      for (const [a, b] of held(f.s, t.at, t.end)) {
        takes(f, a, Math.min(b, f.own[1])).forEach((o) => add(o.lock, ""));
        for (const c of new Set(calls(f, a, Math.min(b, f.own[1])))) for (const l of c.waits) add(l, `, through ${c.name}`);
      }
    }
  }
  return Object.fromEntries(Object.entries(out).map(([k, v]) => [k, [...v]]));
}

/** Those of `edges` that lie on a circle. Pure. */
function circles(found) {
  const to = {};
  for (const e of Object.keys(found)) {
    const [a, b] = e.split(" -> ");
    (to[a] ||= new Set()).add(b);
  }
  const leads = (a, b, seen = new Set()) => a === b || (!seen.has(a) && !!seen.add(a) && [...(to[a] || [])].some((n) => leads(n, b, seen)));
  return Object.keys(found).filter((e) => {
    const [a, b] = e.split(" -> ");
    return leads(b, a);
  });
}

/** Where one of the small locks is asked for again, by the same words, while it is held: ["file:line words"]. Pure. */
function twice(files) {
  const own = Object.entries(files).map(([file, text]) => {
    const tests = text.search(/#\[cfg\(test\)\]\s*(#\[[^\n]*\]\s*)?(pub(\([a-z]+\))? )?mod \w+ \{/);
    return [file, blanked(tests < 0 ? text : text.slice(0, tests))];
  });
  const handed = own.flatMap(([, s]) => [...s.matchAll(/\bfn (\w+)\(&self\)\s*->\s*[\w:]*(?:Mutex|RwLockRead|RwLockWrite)Guard</g)].map((m) => m[1]));
  const taking = new RegExp(`((?:\\b\\w+\\s*\\.\\s*)+)(${[...new Set([...handed, "lock", "read", "write"])].join("|")})\\(\\)(?!\\s*\\.\\s*await)(?:\\s*\\.\\s*(?:unwrap\\(\\)|expect\\(\\s*\\)|unwrap_or_else\\(\\|\\w+\\|\\s*\\w+\\.into_inner\\(\\)\\)))?`, "g");
  const out = [];
  for (const [file, s] of own) {
    const takes = [...s.matchAll(taking)].map((m) => ({ words: m[1].replace(/\s/g, "") + (handed.includes(m[2]) ? m[2] : ""), at: m.index, end: m.index + m[0].length }));
    for (const t of takes) {
      for (const [a, b] of held(s, t.at, t.end)) {
        if (takes.some((o) => o.words === t.words && o.at >= a && o.at < b)) out.push(`${file}:${s.slice(0, t.at).split("\n").length} ${t.words}`);
      }
    }
  }
  return out;
}

function relayFiles(dir = RELAY) {
  const files = {};
  for (const f of fs.readdirSync(dir, { recursive: true })) {
    const name = String(f).replace(/\\/g, "/");
    if (name.endsWith(".rs") && !/(^|[/_])tests?\.rs$/.test(name)) files[name] = fs.readFileSync(path.join(dir, name), "utf8").replace(/\r\n/g, "\n");
  }
  return files;
}

function main(argv) {
  const files = relayFiles();
  const locks = locksIn(files["relay.rs"]);
  const found = edges(files, locks);
  if (argv.includes("--show")) for (const [e, where] of Object.entries(found).sort()) console.log(`${e}\n    ${where.join("\n    ")}`);
  const bad = circles(found);
  for (const e of bad) console.error(`relay-locks: ${e.replace(" -> ", " is held while waiting for ")}, and somewhere the other way round:\n    ${found[e].join("\n    ")}`);
  if (bad.length) console.error("Read the first, let it go, then ask for the next (docs/design/relay-architecture.md, One list at a time).");
  const again = twice(files);
  for (const w of again) console.error(`relay-locks: ${w} is asked for again while it is held, so it waits for itself for ever. Keep it in a \`let\` and use that.`);
  if (bad.length || again.length) return 1;
  console.log(`>> lint ok: relay-locks (${locks.length} locks of the relay, ${Object.keys(found).length} pairs of them held together, no two in both orders, none asked for twice)`);
  return 0;
}

module.exports = { blanked, held, locksIn, edges, circles, twice, relayFiles };

if (require.main === module) process.exit(main(process.argv.slice(2)));
