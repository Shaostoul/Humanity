#!/usr/bin/env node
/**
 * gen-data-manifest.js
 *
 * Writes `data-manifest-<version>.json` listing every file the release's data archive
 * (HumanityOS-data-<tag>.tar.gz) carries, each with:
 *   - relative path
 *   - byte size
 *   - SHA-256 hash (hex)
 *   - `world: true` when only the 3D world reads it (scripts/lib/release-files.js PHONE_LEFT_OUT):
 *     the phone app, which has no 3D world yet, skips it
 *   - `compiled_in: true` when the program carries it too (crates/humanity-core/src/embedded_data.rs
 *     EMBEDDED_KEYS): the program's data folder refresh writes it, keeping a person's edits
 *   - `optional: true` when a device fetches it only when a person asks (scripts/lib/release-files.js
 *     OPTIONAL, 2026-12-09: the map packs): an update keeps a held one up to date and never fetches
 *     one the device does not hold (src/updater/data_sync.rs `plan`)
 *
 * THE LIST IS THE ARCHIVE'S (2026-11-10): it comes from scripts/lib/release-files.js, the one list
 * the workflow's bundle copy and its data archive are made from, so the manifest never names a file
 * the release does not have and never misses one it does. Until then this walked only data/,
 * assets/icons/ and assets/shaders/: it named none of the models, textures and sounds the archive
 * carries, and named the audio placeholders the archive leaves out. scripts/tests/release-files.test.js
 * checks the two lists are the same (`--paths-only`).
 *
 * THE APP READS IT (2026-11-28, src/updater/data_sync.rs, docs/design/platforms.md rung A2 "Smaller
 * updates"): the phone app compares the files it holds with this list and fetches only the ones that
 * changed. The release's SIGNED manifest (scripts/make-release-manifest.js) lists this file's SHA-256,
 * so every hash here is vouched for by the release keys through it. Each file's address is the app's
 * to know (GitHub's raw file host at the release's tag, and later the project's own servers), so the
 * per-file Forgejo addresses this file carried until that day are gone: they were 1.2 MB of its
 * 2.1 MB, which every phone would have downloaded with each update, and nothing read them.
 *
 * Usage:
 *   node scripts/gen-data-manifest.js <version-tag> [--root=<path>] [--out=<path>]
 *     version-tag: e.g. "v0.130.0"
 *     --root: source root to scan (default: this script's parent directory)
 *     --out:  output path (default: <root>/data-manifest-<version>.json)
 *   node scripts/gen-data-manifest.js --paths-only [--root=<path>]
 *     print the paths the manifest would list, one a line, without hashing (the test's view)
 *
 * Hash function: SHA-256 (universally supported, fast enough for the archive's files, and the hash
 * the app's downloads already compute as they stream, src/updater/fetch.rs).
 */

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const { execFileSync } = require('child_process');
const release = require('./lib/release-files');

const args = process.argv.slice(2);
const rootArg = args.find(a => a.startsWith('--root='));
const ROOT = rootArg ? path.resolve(rootArg.slice('--root='.length)) : path.resolve(__dirname, '..');

if (args.includes('--paths-only')) {
  // Return and let Node exit by itself, never process.exit() here (2026-11-22): on Linux a write to
  // a pipe finishes in the background, so exiting at once cut the list off at the pipe's 64 KiB
  // once the emoji pack made it longer (release-files.test.js went red on CI only; on Windows the
  // write to a pipe completes before it returns). A top-level return is allowed in a CommonJS file.
  process.stdout.write(release.releaseFiles(ROOT).join('\n') + '\n');
  return;
}

const version = args.find(a => !a.startsWith('--'));
if (!version) {
  console.error('usage: gen-data-manifest.js <version-tag> [--root=<path>] [--out=<path>] | --paths-only [--root=<path>]');
  process.exit(1);
}
const outArg = args.find(a => a.startsWith('--out='));
const outputPath = outArg ? path.resolve(outArg.slice('--out='.length)) : path.join(ROOT, `data-manifest-${version}.json`);

function hashFile(filePath) {
  const hash = crypto.createHash('sha256');
  hash.update(fs.readFileSync(filePath));
  return hash.digest('hex');
}

/** The data files compiled into the program: crates/humanity-core/src/embedded_data.rs EMBEDDED_KEYS,
 *  each a path under data/. Throws when the list cannot be read: a manifest that marked nothing
 *  compiled in would have the app fetch files the program's refresh owns. */
function compiledIn(root) {
  const file = path.join(root, 'crates', 'humanity-core', 'src', 'embedded_data.rs');
  const src = fs.readFileSync(file, 'utf8');
  const m = src.match(/pub const EMBEDDED_KEYS\s*:\s*&\[&str\]\s*=\s*&\[([\s\S]*?)\n\];/);
  if (!m) throw new Error(`${file} has no EMBEDDED_KEYS list to read`);
  const keys = [...m[1].replace(/\/\/[^\n]*/g, '').matchAll(/"([^"\\]+)"/g)].map(x => `data/${x[1]}`);
  if (!keys.length) throw new Error(`${file}: EMBEDDED_KEYS reads as empty`);
  return new Set(keys);
}

const compiled = compiledIn(ROOT);
const world = (rel) => release.PHONE_LEFT_OUT.some(r => r.test(rel));

const entries = release.releaseFiles(ROOT).map(rel => {
  const full = path.join(ROOT, rel);
  const entry = { path: rel, size: fs.statSync(full).size, sha256: hashFile(full) };
  if (world(rel)) entry.world = true;
  if (compiled.has(rel)) entry.compiled_in = true;
  // Fetched only when a person asks (release-files.js OPTIONAL, 2026-12-09: the map packs): an update
  // keeps a held one up to date and never fetches one the device does not hold.
  if (release.optionalBy(rel)) entry.optional = true;
  return entry;
});

// The commit's own date (BUG-656, 2026-12-22), so making this file twice for one tag gives the same
// bytes: a release run that is retried makes it again, and the server's copy and the release's signed
// manifest both hold its SHA-256. The clock only where there is no git to ask (a source archive).
function commitDate() {
  try {
    const iso = execFileSync('git', ['log', '-1', '--format=%cI'], { cwd: ROOT, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
    if (iso) return new Date(iso).toISOString();
  } catch { /* no git, or no commit here */ }
  return new Date().toISOString();
}

const totalBytes = entries.reduce((s, e) => s + e.size, 0);

const manifest = {
  _comment:
    'Per-file integrity manifest for the HumanityOS data archive (HumanityOS-data-<tag>.tar.gz): ' +
    'exactly the files it carries, each content-addressable by its sha256. The release\'s signed ' +
    'manifest lists this file\'s sha256, and the app fetches only the files whose hash differs from ' +
    'the ones it holds (src/updater/data_sync.rs).',
  version,
  source_dirs: release.ROOTS,
  source_files: release.FILES,
  excluded: release.EXCLUDED.map(r => `${r.what}: ${r.why}`),
  generated_at: commitDate(),
  file_count: entries.length,
  total_bytes: totalBytes,
  files: entries,
};

// One file a line: readable by a person, and about a fifth smaller than indenting every field (the
// phone downloads it with each update).
const { files, ...head } = manifest;
const text = JSON.stringify(head, null, 2).replace(/\n}$/, ',\n  "files": [\n' + files.map(f => '    ' + JSON.stringify(f)).join(',\n') + '\n  ]\n}');
fs.writeFileSync(outputPath, text + '\n', 'utf8');

const mb = (totalBytes / (1024 * 1024)).toFixed(2);
console.log(`Wrote ${outputPath}: ${entries.length} files, ${mb} MB; ${entries.filter(e => e.world).length} for the 3D world only, ${entries.filter(e => e.compiled_in).length} compiled in, ${entries.filter(e => e.optional).length} optional`);
