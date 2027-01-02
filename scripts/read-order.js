#!/usr/bin/env node
// Which of the app's files does a run of the game read, and when? For the order in which the world's files
// come after a small first download (docs/design/downloadable-packs.md section 7, rung 3): what a newcomer's
// way never reads can come last.
//
//   node scripts/read-order.js mark <folder>                    before the run: every file reads "not yet"
//   node scripts/read-order.js list <folder> [name=HH:MM:SS]... after it: what was read, by stretch of time
//   node scripts/read-order.js list <folder> --files > order.txt    ... and each file with its second
//
// <folder> is the one the game runs from, with data/ and assets/ in it: a delivered build or a copy of one.
// It changes nothing but the files' "last read" time, which the computer itself keeps: no game code, no
// slower run. `mark` sets that time far back and tries one file, and says so where the computer keeps no
// such times. Names with a time (title=20:31:05 town=20:32:40) cut the run into its steps: a step is what
// was first read from its time to the next one's.
//
// What it cannot see: a second read of the same file, who read it (a virus scanner counts too, so mark right
// before the run), and a file that was looked for and is not there. Test: scripts/tests/read-order.test.js.
'use strict';

const fs = require('fs');
const path = require('path');

/** What `mark` writes: long before any of our files. */
const NOT_YET = new Date('2000-01-01T00:00:00Z');

/** Every file under data/ and assets/ of `root`, as the release names them. */
function files(root) {
  const out = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(path.join(root, dir), { withFileTypes: true })) {
      const at = `${dir}/${e.name}`;
      if (e.isDirectory()) walk(at);
      else if (e.isFile()) out.push(at);
    }
  };
  for (const top of ['data', 'assets']) if (fs.existsSync(path.join(root, top))) walk(top);
  if (!out.length) throw new Error(`${root} holds neither data/ nor assets/`);
  return out;
}

/** Sets a file's last read time far back, its last change as it was. */
function unread(file) {
  fs.utimesSync(file, NOT_YET, fs.statSync(file).mtime);
}

/** Marks every file as not read yet. Returns how many; throws where the computer keeps no such times. */
function mark(root) {
  const all = files(root);
  const first = path.join(root, all[0]);
  unread(first);
  fs.readFileSync(first);
  if (fs.statSync(first).atimeMs < NOT_YET.getTime() + 1000) throw new Error('this computer does not keep when a file was last read');
  for (const f of all) unread(path.join(root, f));
  return all.length;
}

/** Every file of `root` with its size and when it was first read since `mark` (null: not read), in that order. */
function reads(root) {
  const all = files(root).map((file) => {
    const s = fs.statSync(path.join(root, file));
    return { file, size: s.size, at: s.atimeMs < NOT_YET.getTime() + 1000 ? null : s.atimeMs };
  });
  return all.sort((a, b) => (a.at ?? Infinity) - (b.at ?? Infinity) || (a.file < b.file ? -1 : 1));
}

/** `reads` cut into steps: [{ name, files }], the last one "never read". `marks` is [[name, ms]...] in time's order. */
function steps(list, marks) {
  const cuts = [['before', -Infinity], ...marks];
  const out = cuts.map(([name, from], i) => {
    const to = i + 1 < cuts.length ? cuts[i + 1][1] : Infinity;
    return { name, files: list.filter((f) => f.at !== null && f.at >= from && f.at < to) };
  });
  return [...out.filter((s) => s.files.length), { name: 'never read', files: list.filter((f) => f.at === null) }];
}

const mb = (fs_) => (fs_.reduce((a, f) => a + f.size, 0) / 1e6).toFixed(1);

/** A step's folders by size, the largest first. */
function folders(list) {
  const sum = new Map();
  for (const f of list) {
    const dir = f.file.split('/').slice(0, f.file.startsWith('assets/') ? 3 : 2).join('/');
    sum.set(dir, [...(sum.get(dir) || []), f]);
  }
  return [...sum].sort((a, b) => mb(b[1]) - mb(a[1])).map(([dir, l]) => `${dir} ${mb(l)}`);
}

module.exports = { mark, reads, steps, folders };

if (require.main === module) {
  const [verb, root, ...rest] = process.argv.slice(2);
  if (verb === 'mark' && root) {
    console.log(`${mark(root)} files marked as not read yet. Start the game now.`);
  } else if (verb === 'list' && root) {
    const list = reads(root);
    const start = list[0].at;
    const day = new Date(start || Date.now());
    const marks = rest.filter((a) => a.includes('=')).map((a) => {
      const [name, clock] = a.split('=');
      const [h, m, s] = clock.split(':').map(Number);
      return [name, new Date(day.getFullYear(), day.getMonth(), day.getDate(), h, m, s || 0).getTime()];
    }).sort((a, b) => a[1] - b[1]);
    if (rest.includes('--files')) {
      for (const f of list) console.log(`${f.at === null ? 'never' : ((f.at - start) / 1000).toFixed(1)}\t${f.size}\t${f.file}`);
    } else {
      for (const s of steps(list, marks)) console.log(`${s.name}: ${s.files.length} files, ${mb(s.files)} MB\n  ${folders(s.files).slice(0, 12).join(', ')}`);
    }
  } else {
    console.error('usage: node scripts/read-order.js mark <folder> | list <folder> [name=HH:MM:SS]... [--files]');
    process.exit(2);
  }
}
