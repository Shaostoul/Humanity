// No release turns a path that was ever a file into a folder, or a folder into a file (BUG-431,
// 2026-12-17, scripts/check-path-kinds.js, run by `just tag` and `just preflight`).
//
// Run: node --test scripts/tests/check-path-kinds.test.js
//
// A device moves a release's changed files into place all or nothing (src/updater/data_sync.rs
// move_in); a file cannot take a folder's place, nor a folder's file be written over a file, so such
// a release could never be moved in by a device holding the old kind. What it proves:
//  1. The rule on lists: a file now inside a path once a file, and a file now where a path once held
//     files, are both found, however deep, and names that only share a beginning are not.
//  2. The rule on real git history, in a throwaway repository: a file a later commit removed still
//     counts (a device keeps a file a release dropped), so a folder of its name is refused; a repo
//     where nothing changed kind passes.
//  3. This repository passes as it is.
//
// Red first, 2026-12-17: 1 and 2 with kindChanges answering no changes, "a file once a file is a
// folder now" and "a file removed long ago still counts"; the tag script's own refusal is
// scripts/tests/tag-release.test.js "a release that changes a path from a file to a folder".

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const kinds = require('../check-path-kinds.js');

test('the rule finds a file become a folder and a folder become a file, and nothing else', () => {
  const history = ['data/items.csv', 'data/maps/old.ron', 'data/a/b/c.txt', 'data/notes.md'];
  const current = ['data/items.csv/rows.csv', 'data/maps', 'data/a/b', 'data/notes.mdx', 'data/notes/x.md'];
  const got = kinds.kindChanges(history, current);
  assert.deepStrictEqual(got.fileToFolder, ['data/items.csv'], 'a file once a file is a folder now');
  assert.deepStrictEqual(got.folderToFile, ['data/a/b', 'data/maps'], 'a file now where files once sat, however deep');
  assert.deepStrictEqual(kinds.kindChanges(['data/x.ron'], ['data/x.ron', 'data/x.ron.bak', 'data/xy/z']), { fileToFolder: [], folderToFile: [] }, 'names that only share a beginning are not the same path');
  assert.deepStrictEqual(kinds.foldersOf('a/b/c'), ['a', 'a/b']);
});

function repo() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'path-kinds-'));
  const g = (...args) => execFileSync('git', ['-C', dir, ...args], { stdio: ['ignore', 'pipe', 'pipe'] }).toString();
  g('init', '-q');
  g('config', 'user.name', 'test');
  g('config', 'user.email', 'test@example.invalid');
  g('config', 'commit.gpgsign', 'false');
  const write = (p, text) => {
    fs.mkdirSync(path.dirname(path.join(dir, p)), { recursive: true });
    fs.writeFileSync(path.join(dir, p), text);
  };
  const commit = (msg) => { g('add', '-A'); g('commit', '-q', '--no-verify', '-m', msg); };
  return { dir, g, write, commit, cleanup: () => fs.rmSync(dir, { recursive: true, force: true }) };
}

test('on real history a file removed long ago still counts, and a repo where nothing changed kind passes', () => {
  const r = repo();
  try {
    r.write('data/garden.ron', 'one');
    r.write('data/keep.csv', 'a,b');
    r.commit('a release with data/garden.ron as a file');
    r.g('rm', '-q', 'data/garden.ron');
    r.commit('a later release drops it');
    let history = kinds.historyPaths(r.dir);
    assert.deepStrictEqual(kinds.kindChanges(history, ['data/keep.csv']), { fileToFolder: [], folderToFile: [] }, 'nothing changed kind yet');
    r.write('data/garden.ron/beds.ron', 'two');
    r.commit('a folder of the dropped file\'s name');
    history = kinds.historyPaths(r.dir);
    assert.deepStrictEqual(kinds.kindChanges(history, ['data/keep.csv', 'data/garden.ron/beds.ron']).fileToFolder, ['data/garden.ron'], 'a file removed long ago still counts');
  } finally {
    r.cleanup();
  }
});

test('this repository passes as it is', () => {
  const root = path.join(__dirname, '..', '..');
  const history = kinds.historyPaths(root);
  if (history === null) return; // a shallow clone (CI) cannot tell; `just tag` runs in a full checkout
  const got = kinds.kindChanges(history, require('../lib/release-files.js').releaseFiles(root));
  assert.deepStrictEqual(got, { fileToFolder: [], folderToFile: [] });
});
