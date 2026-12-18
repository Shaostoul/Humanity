#!/usr/bin/env node
/*
 * check-path-kinds.js: no release turns a path that was ever a file into a folder, or a folder into
 * a file (BUG-431, 2026-12-17).
 *
 * WHY. A device updates its files by moving each changed one into its place, all or nothing
 * (src/updater/data_sync.rs `move_in`: the phone's file sync, and the desktop's). A file cannot take
 * the place of a folder, nor a folder's file be written while a file of that name is there, so a
 * release that made `data/x` a folder where it was a file (or the reverse) could never be moved in:
 * every start would put the whole move back and say so once, and the device would keep its older
 * files until a whole install. The data manifest lists files only, so a device never learns that a
 * path changed kind. And a device may hold a file from a release long before the one before this
 * (one that skipped versions, or a file a later release dropped, which a device keeps), so the rule
 * is against every path the release's folders EVER held in git history, not only the last release.
 * Stopping such a release here, before it is tagged, keeps that hardened move simple (Keep It Stupid
 * Simple): a name stays the kind it first was, and a change of layout takes a new name.
 *
 * WHAT. The files a release carries now (scripts/lib/release-files.js releaseFiles, the list its
 * archive and data manifest are made from) against every path ever added under the release's folders
 * (`git log --no-renames --diff-filter=A`, about a second over the whole history). It runs in
 * `just tag` (scripts/tag-release.js, which tags nothing unless it passes) and `just preflight`.
 *
 * Usage: node scripts/check-path-kinds.js            exit 1 naming each path that changed kind
 *        node scripts/check-path-kinds.js --list     also print what was compared
 */
'use strict';

const path = require('path');
const { execFileSync } = require('child_process');
const releaseFilesLib = require('./lib/release-files.js');

/** Every folder a path sits in: "a/b/c" gives "a" and "a/b". */
function foldersOf(p) {
  const parts = p.split('/');
  const out = [];
  for (let i = 1; i < parts.length; i++) out.push(parts.slice(0, i).join('/'));
  return out;
}

/**
 * The paths that changed kind: `fileToFolder`, a path once a file that a file now carried sits
 * inside; `folderToFile`, a file now carried where a path once held files. Both sorted.
 */
function kindChanges(history, current) {
  const once = new Set(history);
  const onceFolders = new Set();
  for (const h of once) for (const f of foldersOf(h)) onceFolders.add(f);
  const fileToFolder = new Set();
  const folderToFile = new Set();
  for (const c of current) {
    for (const f of foldersOf(c)) if (once.has(f)) fileToFolder.add(f);
    if (onceFolders.has(c)) folderToFile.add(c);
  }
  return { fileToFolder: [...fileToFolder].sort(), folderToFile: [...folderToFile].sort() };
}

/** Every path ever added under the release's folders and files, from git history; null in a
 * checkout whose history is cut short (a shallow clone), where the answer would be incomplete. */
function historyPaths(root) {
  const git = (args) => execFileSync('git', ['-C', root, ...args], { stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 1 << 28 }).toString();
  if (git(['rev-parse', '--is-shallow-repository']).trim() === 'true') return null;
  const out = git(['log', '--format=', '--name-only', '--no-renames', '--diff-filter=A', '--', ...releaseFilesLib.ROOTS, ...releaseFilesLib.FILES]);
  return out.split(/\r?\n/).filter(Boolean);
}

function main(argv, root = path.join(__dirname, '..')) {
  const history = historyPaths(root);
  if (history === null) {
    console.error('check-path-kinds: this checkout\'s history is cut short (a shallow clone), so it cannot tell which paths were ever files. Run it in a full checkout.');
    return 1;
  }
  const current = releaseFilesLib.releaseFiles(root);
  if (argv.includes('--list')) console.log(`compared ${current.length} files a release carries now with ${new Set(history).size} paths ever added`);
  const { fileToFolder, folderToFile } = kindChanges(history, current);
  if (fileToFolder.length === 0 && folderToFile.length === 0) {
    console.log('>> path kinds ok: no path a release ever carried as a file is a folder now, nor the reverse');
    return 0;
  }
  console.error('check-path-kinds: a release would change what kind of thing these paths are, and a device');
  console.error('that holds the old one can never move the new one in (BUG-431, src/updater/data_sync.rs move_in):');
  for (const p of fileToFolder) console.error(`  ${p}  was a file, and is a folder now`);
  for (const p of folderToFile) console.error(`  ${p}  was a folder, and is a file now`);
  console.error('Give the new folder or file a name of its own. Nothing was tagged.');
  return 1;
}

module.exports = { kindChanges, foldersOf, historyPaths, main };

if (require.main === module) process.exitCode = main(process.argv.slice(2));
