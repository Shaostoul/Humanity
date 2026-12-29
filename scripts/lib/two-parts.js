/**
 * two-parts.js: HumanityOS in two parts as `just deliver` makes and puts it in place (docs/design/updater.md, "Two parts
 * on Windows"). archive-build.js calls it, so the operator's own copy starts as everybody's does.
 */
'use strict';

const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');
const { MARK, joinFiles } = require('../join-program.js');

/** Whether the exe at `file` is in two parts: join-program.js's mark is the end of it. */
function inTwoParts(file) {
  const fd = fs.openSync(file, 'r');
  try {
    const end = Buffer.alloc(MARK.length);
    const { size } = fs.fstatSync(fd);
    return size > MARK.length && fs.readSync(fd, end, 0, MARK.length, size - MARK.length) === MARK.length && end.equals(MARK);
  } finally {
    fs.closeSync(fd);
  }
}

/**
 * Put `file`, in two parts, in the place of `exe`, a program that is one file, and keep that one beside it as the
 * updater of such a version does, so the new one's first start finds a version to go back to
 * (crates/humanity-first/src/first.rs `told`, whole.rs `old_exe`). `before`: the version `exe` is, when known.
 */
function changeOver(exe, file, { version, before }) {
  fs.copyFileSync(file, `${exe}.new`); // a full disk ends here, with nothing changed
  fs.renameSync(exe, `${exe}.old`); // a running program can be renamed
  fs.renameSync(`${exe}.new`, exe);
  // A build of the version it replaces: "the version you had before it" says more than the same number twice.
  const record = { version, before: before && before !== version ? before : '' };
  fs.writeFileSync(`${exe}.last-update.json`, JSON.stringify(record, null, 2) + '\n');
}

/** The stack a Windows program's header asks for its first thread, in bytes. */
function stackAsked(file) {
  const fd = fs.openSync(file, 'r');
  try {
    const head = Buffer.alloc(4096);
    fs.readSync(fd, head, 0, head.length, 0);
    return Number(head.readBigUInt64LE(head.readUInt32LE(0x3c) + 24 + 72)); // PE32+: SizeOfStackReserve
  } finally {
    fs.closeSync(fd);
  }
}

/** The game runs on the small program's first thread: one that asks for less stack than the whole program ends at start (BUG-852). */
function sameStack(small, whole) {
  const [has, needs] = [stackAsked(small), stackAsked(whole)];
  if (has < needs) throw new Error(`${path.basename(small)} asks for ${has} bytes of stack, the whole program for ${needs}: the game would end at start (BUG-852; crates/humanity-first/build.rs)`);
}

/**
 * Both parts of this tree's release build, joined; answers the file. Beside a finished `cargo build --release --features
 * native` the big part is one more link (crates/humanity-big-part), and the small program its own few crates. Packed
 * lightly: the same file as a release's to whoever starts it, larger, in seconds instead of a minute and a half.
 */
function build(root, version) {
  const cargo = (...args) => {
    const { status, error } = spawnSync('cargo', ['build', '--release', ...args], { cwd: root, stdio: 'inherit' });
    if (error || status !== 0) throw new Error(`cargo build --release ${args.join(' ')}: ${error ? error.message : `exit code ${status}`}`);
  };
  cargo('-p', 'humanity-big-part', '--features', 'native');
  cargo('-p', 'humanity-first', '--features', 'program', '--bin', 'HumanityFirst');
  const at = (name) => path.join(root, 'target', 'release', name);
  const out = at('HumanityOS-windows-x64.exe');
  sameStack(at('HumanityFirst.exe'), at('HumanityOS.exe'));
  console.log(joinFiles(at('HumanityFirst.exe'), at('humanity_big_part.dll'), out, { version, level: 3 }));
  return out;
}

module.exports = { inTwoParts, changeOver, stackAsked, sameStack, build };
