#!/usr/bin/env node
// The held-key lint (2026-12-15): every i18n key written in Rust code exists in data/i18n/en.json.
//
// tests/i18n_lint.rs checks the keys passed straight to `t("..")`. Since words moved out of the
// modules that hand them to Chat and Settings, many keys are HELD instead: returned by a
// `label_key()` or `hint_key()` fn, kept in a data array (`TIME_SPEED_PRESETS`), passed to
// `tf(key, ..)` from a match, or given back by another crate that has no words of its own
// (`humanity_protocol::key_card::Refusal::key`). A typo in one of those shows the person the
// key instead of words, and no compile or ratchet notices. This reads every string literal in
// src/ and crates/ shaped like a key (lower case, dot-separated, its first part one of en.json's
// top-level groups) and fails on any that en.json does not hold as words, or, for a `tn` key, as a
// group with `one` and `other`.
//
// Not keys, so skipped: comment lines, file names and paths (`safety/outside_help.json`), and the
// literals listed in NOT_KEYS below, each with why. A key built at run time
// (`format!("reach.meaning.{}.{}", ..)`) is out of its sight: give it a test that walks every
// value with `humanity_core::i18n::has` (net/reach.rs `every_kind_and_audience_has_its_sentence`).
//
// Seen red 2026-12-15 with net/reach.rs's "reach.kind.message" misspelt "reach.kind.mesage":
// "src/net/reach.rs:62: reach.kind.mesage". Run by `just lints` and CI's Verify.
//
// Usage: node scripts/check-held-i18n-keys.js [--list]   (--list prints every key it checked)
'use strict';
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
// en.json flattened the way humanity_core::i18n reads it: every string under its dotted path. A
// key may also be written flat at any level (`"wip.badge_hint"` at the top), which reads the same.
const words = new Map();
(function flatten(obj, prefix) {
  for (const [k, v] of Object.entries(obj)) {
    const at = prefix ? prefix + '.' + k : k;
    if (typeof v === 'string') words.set(at, v);
    else if (v && typeof v === 'object') flatten(v, at);
  }
})(JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8')), '');
const groups = new Set([...words.keys()].map((k) => k.split('.')[0]));
// Words for `key`: a string, or for a `tn` count its `one` and `other`.
const hasWords = (key) => words.has(key) || (words.has(key + '.one') && words.has(key + '.other'));

// Key-shaped literals that are something else, each with its reason.
const NOT_KEYS = new Map([
  // Keys a test writes wrong on purpose, to see the refusal.
  ['nav.mapz', 'navigation_tests: a misspelt label key the nav loader must refuse'],
  ['privacy.no_such_key', 'privacy.rs tests: a tier name key the parser must refuse'],
  ['room_types.kitchen.purpose', 'room_types.rs test: a type with no key keeps its file\'s words'],
  ['instrument_packs.instrument.fixture_upright', 'stream_tests: a test instrument\'s words key, never shown'],
  // A file name that reads as a key since the Game page's words are the group `game`.
  ['game.exe', 'src/games tests: a made-up game\'s program file'],
  // The relay's admin action ids (relay/admin), which share a first word with a page's words.
  ['attack.status', 'admin action id'],
  ['attack.drill', 'admin action id'],
  ['attack.start', 'admin action id'],
  ['attack.stop', 'admin action id'],
  ['giving.wish', 'admin action id'],
  ['giving.step', 'admin action id'],
  ['giving.line', 'admin action id'],
  ['giving.remove', 'admin action id'],
  ['giving.as_shipped', 'admin action id'],
  ['flood.status', 'admin action id'],
  ['flood.attack', 'admin action id'],
  ['flood.connections', 'admin action id'],
  ['flood.limits', 'admin action id'],
  ['flood.allowance', 'admin action id'],
  ['line.status', 'admin action id'],
  ['line.set', 'admin action id'],
  ['line.ask_away', 'admin action id'],
  ['orgs.event', 'admin action id'],
  ['orgs.announce', 'admin action id'],
  ['orgs.answer', 'admin action id'],
  ['orgs.say', 'admin action id'],
  ['orgs.found', 'admin action id'],
  ['orgs.log', 'admin action id'],
  // Other names.
  ['studio.stream_key', 'the stream key field\'s egui id (SecretField::new)'],
  ['protected.pin_first', 'a PIN or phrase field\'s egui id (SecretField::new)'],
  ['protected.pin_second', 'a PIN or phrase field\'s egui id (SecretField::new)'],
  ['protected.prompt_input', 'a PIN or phrase field\'s egui id (SecretField::new)'],
  ['protected.forgot_phrase', 'a PIN or phrase field\'s egui id (SecretField::new)'],
  ['chat.public.guide', 'a host name in relay/origins_tests'],
  ['calls.example', 'a host name in the relay tests'],
  ['files.example.com', 'a host name in public_files_tests'],
  ['notes.xyz', 'a file name with an unknown extension in resumable_tests'],
]);

function rustFiles(dir, out) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'target' || entry.name.startsWith('.')) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) rustFiles(full, out);
    else if (entry.name.endsWith('.rs')) out.push(full);
  }
  return out;
}

const files = [...rustFiles(path.join(ROOT, 'src'), []), ...rustFiles(path.join(ROOT, 'crates'), [])];
const list = process.argv.includes('--list');
let checked = 0;
const missing = [];
for (const file of files) {
  const rel = path.relative(ROOT, file).split(path.sep).join('/');
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  lines.forEach((line, i) => {
    if (/^\s*\/\//.test(line)) return;
    for (const m of line.matchAll(/"([a-z][a-z0-9_]*(?:\.[a-z0-9_]+)+)"/g)) {
      const key = m[1];
      if (!groups.has(key.split('.')[0])) continue;
      if (/\.(json|jsonl|ron|csv|toml|md|rs|js|html|wgsl|png|jpg|tif|glb|gltf|stl|txt|log|pdf|mp4|bin|wav|ogg|db|key)$/.test(key)) continue;
      if (NOT_KEYS.has(key)) continue;
      checked++;
      if (list) console.log(`${rel}:${i + 1}: ${key}`);
      if (!hasWords(key)) missing.push(`${rel}:${i + 1}: ${key}`);
    }
  });
}

if (missing.length) {
  console.log(`LINT FAILED: check-held-i18n-keys: ${missing.length} key(s) en.json does not hold as words:`);
  for (const m of missing) console.log('  ' + m);
  console.log('Add the words with node scripts/i18n-add.js, fix the key, or (only for a literal that is not a key) add it to NOT_KEYS with its reason.');
  process.exit(1);
}
console.log(`>> lint ok: check-held-i18n-keys (${checked} keys in ${files.length} Rust files)`);
