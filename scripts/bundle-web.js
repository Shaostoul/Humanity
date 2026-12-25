#!/usr/bin/env node
/**
 * bundle-web.js — Build a local web bundle for desktop offline mode.
 *
 * Copies all web-servable files into app/web/ and generates
 * a manifest.json with SHA-256 hashes so the desktop app can compare
 * local vs remote for background sync.
 */

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const ROOT = path.resolve(__dirname, '..');
const OUT = path.join(ROOT, 'app', 'web');

// Source directories to bundle: [src relative to ROOT, dest relative to OUT, extensions]
// IMPORTANT: dest paths must mirror the VPS nginx layout so nav links work in both
// browser (nginx rewrites) and Tauri (static file serving).
const SOURCES = [
  // The root's own scripts: the service worker, /sw.js (2026-12-18, BUG-545: a worker covers only
  // its folder, so it sits at the root, as sync-web-root.sh puts it on the site).
  { src: 'web',                               dest: '',                 exts: ['.js'] },
  { src: 'web/shared',                        dest: 'shared',           exts: ['.js', '.css', '.json'] },
  // The spec sheets the app writes for the website: their numbers and their models (docs/design/spec-sheets.md).
  { src: 'web/shared/sheets',                 dest: 'shared/sheets',    exts: ['.json', '.glb'] },
  { src: 'web/shared/icons',                  dest: 'shared/icons',     exts: ['.png', '.svg', '.ico'] },
  { src: 'web/chat',                          dest: 'chat',             exts: ['.html', '.js', '.css', '.ico', '.png', '.svg'] },
  // web/activities was deleted in the 2026-07-05 fluff trim (game.html + the old
  // activities hub + a half-built gardening game); no source dir remains to bundle.
  { src: 'assets/icons',                     dest: 'assets/icons',     exts: ['.png', '.svg'] },
];

// Pages get special treatment: HTML goes to root (nginx serves /tasks → /tasks.html),
// JS companion files go to pages/ subfolder (loaded via <script src="/pages/tasks-app.js">).
const PAGES_SRC = path.join(ROOT, 'web/pages');

function sha256(buffer) {
  return 'sha256:' + crypto.createHash('sha256').update(buffer).digest('hex');
}

function rmdir(dir) {
  if (fs.existsSync(dir)) {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

function ensureDir(dir) {
  fs.mkdirSync(dir, { recursive: true });
}

function copyFiles(srcDir, destDir, exts) {
  const copied = [];
  if (!fs.existsSync(srcDir)) return copied;

  const entries = fs.readdirSync(srcDir, { withFileTypes: true });
  for (const entry of entries) {
    if (!entry.isFile()) continue;
    const ext = path.extname(entry.name).toLowerCase();
    if (!exts.includes(ext)) continue;

    const srcPath = path.join(srcDir, entry.name);
    const destPath = path.join(destDir, entry.name);
    ensureDir(destDir);
    fs.copyFileSync(srcPath, destPath);

    const content = fs.readFileSync(destPath);
    const stat = fs.statSync(destPath);
    const modified = Math.floor(stat.mtimeMs / 1000);

    copied.push({
      path: '/' + path.relative(OUT, destPath).replace(/\\/g, '/'),
      hash: sha256(content),
      size: stat.size,
      modified,
    });
  }
  return copied;
}

// ── Main ────────────────────────────────────────────────────────────────────

console.log('Bundling web files for desktop...\n');

// Clean output directory.
rmdir(OUT);
ensureDir(OUT);

let allFiles = [];

for (const { src, dest, exts } of SOURCES) {
  const srcDir = path.join(ROOT, src);
  const destDir = path.join(OUT, dest);
  const copied = copyFiles(srcDir, destDir, exts);
  allFiles.push(...copied);
  if (copied.length > 0) {
    console.log(`  ${dest}/  ${copied.length} files`);
  }
}

// Pages: HTML → root level (so /tasks resolves to /tasks.html), JS → pages/ subfolder
if (fs.existsSync(PAGES_SRC)) {
  let htmlCount = 0, jsCount = 0;
  const entries = fs.readdirSync(PAGES_SRC, { withFileTypes: true });
  for (const entry of entries) {
    if (!entry.isFile()) continue;
    const ext = path.extname(entry.name).toLowerCase();
    const srcPath = path.join(PAGES_SRC, entry.name);

    if (ext === '.html') {
      // HTML pages go to root so /tasks → /tasks.html works
      const destPath = path.join(OUT, entry.name);
      fs.copyFileSync(srcPath, destPath);
      const content = fs.readFileSync(destPath);
      const stat = fs.statSync(destPath);
      allFiles.push({
        path: '/' + entry.name,
        hash: sha256(content),
        size: stat.size,
        modified: Math.floor(stat.mtimeMs / 1000),
      });
      htmlCount++;
    } else if (ext === '.js' || ext === '.css') {
      // JS/CSS companion files go to pages/ subfolder
      const destDir = path.join(OUT, 'pages');
      ensureDir(destDir);
      const destPath = path.join(destDir, entry.name);
      fs.copyFileSync(srcPath, destPath);
      const content = fs.readFileSync(destPath);
      const stat = fs.statSync(destPath);
      allFiles.push({
        path: '/pages/' + entry.name,
        hash: sha256(content),
        size: stat.size,
        modified: Math.floor(stat.mtimeMs / 1000),
      });
      jsCount++;
    }
  }
  console.log(`  (root)  ${htmlCount} page HTML files`);
  if (jsCount > 0) console.log(`  pages/  ${jsCount} JS/CSS files`);
}

// Sort by path for deterministic output.
allFiles.sort((a, b) => a.path.localeCompare(b.path));

const totalSize = allFiles.reduce((sum, f) => sum + f.size, 0);

// Read version from tauri.conf.json.
let version = '0.0.0';
try {
  const conf = JSON.parse(fs.readFileSync(path.join(ROOT, 'app', 'tauri.conf.json'), 'utf8'));
  version = conf.version || version;
} catch { /* use fallback */ }

// /index.html is the homepage, web/pages/index.html, copied with the other pages above, as nginx's
// `location = /` serves it on the site. Until 2026-12-18 (BUG-546) this wrote a redirect to the chat
// over it (its comment said it mirrored the VPS nginx default, which it no longer did) and listed
// /index.html a second time, so the manifest named the homepage's hash for a file no longer there.

// Write manifest.
const manifest = {
  version,
  files: allFiles,
  total_size: totalSize,
  file_count: allFiles.length,
};
fs.writeFileSync(path.join(OUT, 'manifest.json'), JSON.stringify(manifest, null, 2));

// A sign on the door. This tree is a byte-for-byte copy of web/, so a repo-wide
// grep hits it and an agent (or a person) edits the copy and wonders why nothing
// changed. It has cost at least two sessions real time that way. The note is
// written by the generator rather than committed by hand so it survives every
// regeneration, and it is excluded from the manifest below so it never counts
// as a bundled asset.
const readme = `# app/web is GENERATED. Do not edit anything here.

Every file in this directory is a copy written by \`scripts/bundle-web.js\`,
which runs inside \`just ship\`. Editing a file here changes nothing: your edit
is overwritten by the next ship, and this tree is not served to anyone.

## Where to edit instead

The sources are \`web/shared/\`, \`web/chat/\`, \`web/pages/\` and \`assets/icons/\`.
The LIVE site is laid out by \`scripts/sync-web-root.sh\`, which reads \`web/\` and
never looks at this directory.

## What this is for

An in-app OFFLINE web bundle, so the desktop app could serve these pages with no
network. The bundle is built and committed, but nothing consumes it yet: the
feature is half-built.

Whether to finish it (regenerate and wire it up) or drop it (remove this tree,
\`scripts/bundle-web.js\`, and the \`bundle-web\` lines in the Justfile) is an open
decision recorded in \`docs/PRIORITIES.md\`. It is deliberately not being made by
whoever is passing through, because dropping it deletes a feature rather than
tidying junk.
`;
fs.writeFileSync(path.join(OUT, 'README.md'), readme);

// Stats.
const sizeMB = (manifest.total_size / 1024 / 1024).toFixed(2);
console.log(`\nBundle complete:`);
console.log(`  Files:  ${manifest.file_count}`);
console.log(`  Size:   ${sizeMB} MB`);
console.log(`  Output: ${OUT}`);
