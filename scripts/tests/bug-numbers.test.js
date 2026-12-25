// scripts/bug-numbers.js on throwaway repositories: each test makes a bare "origin" in the OS temp
// folder (prefix hum_bugnum_, swept by `just clean-test-temp` if a run is killed) and clones of it
// that play the sessions. Never this checkout. Git runs with an empty global config and no system
// config, so the machine's own settings cannot change what a test sees.
//
// THE FAILURE IT CLOSES (2026-12-20). Seven sessions worked in parallel and each took "the next
// free BUG number" from main when it STARTED a fix, then landed hours later: in one afternoon
// BUG-570 was claimed twice, 571 three times and 578 twice, and the orchestrator handed numbers out
// by message. Now a session writes the placeholder (BUG-NEW, BUG-NEW-2, ...) while it works, and
// the script numbers it in the commits about to be pushed, from main as it is at the push.
//
// What each test proves, against the brief's list:
// - two placeholders get two numbers (test 1);
// - the same placeholder in three files gets one number, in prose, constant and snake forms (2);
// - the commit messages are renumbered, every commit's (3);
// - a number main took meanwhile is skipped: before the first run (4a), after a run and before the
//   push (4b), and after a rebase whose conflict kept both entries (4c);
// - files outside the session's commits are untouched, in a checkout like C:\Humanity (CRLF
//   working files, another session's uncommitted and staged edits, its placeholder in the same
//   file) (5);
// - an existing numbered entry is never changed (6, and the collision tests);
// - refusals change nothing (7); a merge at the tip is numbered with its parents kept, and two
//   merged changes that both use a placeholder are refused (8); merging one, numbering it, then
//   merging and numbering the next gives each its own number (8b, the orchestrator's merge flow);
//   a second run is a no-op (9); the passages that explain the placeholder are left alone (10);
//   the push guard hook warns before a hand push to main that would send a placeholder (11).
// The guard (`--check`, in `just lints` and GitHub's Verify): a placeholder that reached main
// fails (G1), a BUG number heading two entries fails (G2), an explained placeholder passes and an
// unclosed explanation fails (G3), a pull request may carry placeholders but not duplicates (G4),
// and today's docs/BUGS.md passes (G5).
//
// SEEN RED (2026-12-20). Before scripts/bug-numbers.js existed, tests 1 to 10 and G1 to G5 (17 then)
// all failed: "Error: Cannot find module '...\scripts\bug-numbers.js'". Then each guard was broken
// on purpose in a copy (HOS_BUG_NUMBERS_SCRIPT / HOS_PUSH_GUARD_SCRIPT point the tests at it), and
// the tests aimed at it went red:
//   the collision moved on every line, not only the session's added ones -> 4c ("every line main
//     had is unchanged, b's BUG-580 included")
//   numbers main took meanwhile not detected -> 4b, 4c ("did not match /BUG-580 -> BUG-581/")
//   the next number from HEAD's list only, not main's -> 4a ("did not match /BUG-NEW -> BUG-581/")
//   the next number from main's list only, not HEAD's -> 8b ("the second takes the number after
//     the first, not the first again")
//   commit messages not rewritten -> 1, 3, 4b, 4c, 6, 8, 9, 11
//   working tree and index checked out instead of patched -> 5, 5b ("the other session's
//     uncommitted entry keeps its placeholder")
//   zero-context patch used without the once-only check -> 5b
//   explanation regions ignored -> 2, 3, 4a, 4b, 4c, 5, 5b, 6, 8, 9, 10, 11, G1, G3
//   explanation markers counted anywhere on a line -> 10 ("BUG-NEW-3 heads no entry")
//   the script and its test not exempt -> 10
//   merged changes sharing a placeholder not refused -> 8
//   a placeholder with no entry not refused -> 7
//   the guard's duplicate check off -> G2, G4; its placeholder check off -> G1, G4 (both said
//     ">> lint ok"); a pull request judged like main -> G4; CI judging origin/main, not the
//     commit it checked out -> G4; its suggested number read from the checked tree only, not
//     main as fetched -> G4 ("the next free number is BUG-580" with 580 on main; a real defect,
//     found by running --check --ref HEAD on this branch, fixed the same day)
//   the push guard never warning -> 11
//   a changed heading counted as a new one, as it was until 2026-12-22 -> 6b ("BUG-579 -> BUG-580
//     (origin/main took BUG-579 meanwhile)", which main had all along), 6c (it guessed, and exited 0)

// bug-numbers:off (this whole file is fixtures; scripts/bug-numbers.js also exempts it by name)
'use strict';

// The tests run one after another (about 85 s): each is a chain of synchronous git calls, so a
// concurrency option would change nothing.
const { test, after } = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');

const ROOT = path.join(__dirname, '..', '..');
// HOS_BUG_NUMBERS_SCRIPT points the tests at another copy (how each guard was seen red, above).
const SCRIPT = process.env.HOS_BUG_NUMBERS_SCRIPT || path.join(ROOT, 'scripts', 'bug-numbers.js');
const HOOK = process.env.HOS_PUSH_GUARD_SCRIPT || path.join(ROOT, 'scripts', 'hook-push-guard.js');

const made = [];
after(() => {
  for (const d of made) fs.rmSync(d, { recursive: true, force: true });
});

const BASE_BUGS = [
  '# Bug Tracker',
  '',
  '<!-- bug-numbers:off -->',
  'A new bug is written BUG-NEW (BUG-NEW-2 for a second) until the push numbers it.',
  '<!-- bug-numbers:on -->',
  '',
  '## Resolved Bugs',
  '',
  '### BUG-046: an old entry in the old heading style',
  '- **Status**: Fixed (see BUG-578)',
  '',
  '## BUG-578: the entry before last',
  '- **Seen**: a thing; bug_578 names its test.',
  '',
  '## BUG-579: the last entry',
  '- **Seen**: another thing.',
  '',
].join('\n');

function entry(head, body) {
  return `## ${head}\n- **Seen**: ${body}\n\n`;
}

/** A bare origin holding BASE_BUGS and a little code, and a function that clones it. */
function world({ autocrlf = false } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hum_bugnum_test_'));
  made.push(dir);
  const globalCfg = path.join(dir, 'empty-gitconfig');
  fs.writeFileSync(globalCfg, '');
  const hooks = path.join(dir, 'no-hooks');
  fs.mkdirSync(hooks);
  const ENV = { ...process.env };
  for (const k of Object.keys(ENV)) if (/^(GIT_|GITHUB_)/i.test(k)) delete ENV[k];
  Object.assign(ENV, { GIT_CONFIG_GLOBAL: globalCfg, GIT_CONFIG_NOSYSTEM: '1', GIT_TERMINAL_PROMPT: '0' });
  let msgN = 0;

  const g = (cwd, args, { ok = true } = {}) => {
    const r = spawnSync('git', args, { cwd, encoding: 'utf8', env: ENV, windowsHide: true });
    if (ok && r.status !== 0) throw new Error(`git ${args.join(' ')} (in ${cwd}): ${r.stderr}${r.stdout}`);
    return r;
  };
  const origin = path.join(dir, 'origin.git');
  g(dir, ['init', '-q', '--bare', '-b', 'main', origin]);

  function clone(name) {
    const w = path.join(dir, name);
    const cfg = { 'user.name': name, 'user.email': `${name}@example.invalid`, 'core.autocrlf': autocrlf ? 'true' : 'false', 'commit.gpgsign': 'false', 'core.hooksPath': hooks };
    // `clone -c` sets these before the checkout, so with core.autocrlf the files arrive CRLF, as on the PC.
    g(dir, ['clone', '-q', ...Object.entries(cfg).flatMap(([k, v]) => ['-c', `${k}=${v}`]), origin, w]);
    const s = {
      dir: w,
      git: (...args) => g(w, args).stdout,
      gitTry: (...args) => g(w, args, { ok: false }),
      write(file, text) {
        fs.mkdirSync(path.dirname(path.join(w, file)), { recursive: true });
        fs.writeFileSync(path.join(w, file), text);
      },
      append(file, text) {
        fs.appendFileSync(path.join(w, file), text);
      },
      read: (file) => fs.readFileSync(path.join(w, file), 'utf8'),
      readBytes: (file) => fs.readFileSync(path.join(w, file)),
      show: (spec) => g(w, ['show', spec]).stdout,
      msg: (rev = 'HEAD') => g(w, ['log', '-1', '--format=%B', rev]).stdout.replace(/\n+$/, ''),
      head: () => g(w, ['rev-parse', 'HEAD']).stdout.trim(),
      commit(message, ...files) {
        g(w, ['add', '--', ...files]);
        const mf = path.join(dir, `msg-${++msgN}.txt`);
        fs.writeFileSync(mf, message);
        g(w, ['commit', '-q', '--no-verify', '-F', mf]);
        return s.head();
      },
      push: () => g(w, ['push', '-q', 'origin', 'HEAD:main']),
      run(...args) {
        const r = spawnSync(process.execPath, [SCRIPT, ...args], { cwd: w, encoding: 'utf8', env: ENV, windowsHide: true });
        return { status: r.status, out: (r.stdout || '') + (r.stderr || ''), stdout: r.stdout || '' };
      },
      pushGuard(command = 'git push origin main') {
        const r = spawnSync(process.execPath, [HOOK], { input: JSON.stringify({ tool_input: { command } }), encoding: 'utf8', env: { ...ENV, PUSH_GUARD_REPO: w }, windowsHide: true });
        return (r.stdout || '') + (r.stderr || '');
      },
      runEnv(extra, ...args) {
        const r = spawnSync(process.execPath, [SCRIPT, ...args], { cwd: w, encoding: 'utf8', env: { ...ENV, ...extra }, windowsHide: true });
        return { status: r.status, out: (r.stdout || '') + (r.stderr || '') };
      },
    };
    return s;
  }

  // The seed: main as the sessions find it.
  const seed = clone('seed');
  seed.write('docs/BUGS.md', BASE_BUGS);
  seed.write('src/lib.rs', 'fn main() {}\n// BUG-579: the last fix lives here.\n');
  seed.write('docs/notes.md', 'Notes.\n');
  seed.commit('base', 'docs/BUGS.md', 'src/lib.rs', 'docs/notes.md');
  seed.push();
  return { dir, clone, g };
}

/** The numbered headings of a BUGS.md text, in order. */
const headings = (text) => [...text.matchAll(/^#{2,3} (BUG-[0-9A-Z-]+)/gm)].map((m) => m[1]);

// ---------------------------------------------------------------------------------------------

test('1. two placeholders get two numbers, BUG-NEW before BUG-NEW-2', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: the first fix', 'one thing') + entry('BUG-NEW-2: the second fix', 'like BUG-NEW, but more'));
  a.write('src/a.rs', '// BUG-NEW-2: the second\n// BUG-NEW: the first\n');
  a.commit('Two fixes (BUG-NEW, BUG-NEW-2)', 'docs/BUGS.md', 'src/a.rs');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-580/);
  assert.match(r.out, /BUG-NEW-2 -> BUG-581/);
  const bugs = a.show('HEAD:docs/BUGS.md');
  assert.deepStrictEqual(headings(bugs), ['BUG-046', 'BUG-578', 'BUG-579', 'BUG-580', 'BUG-581']);
  assert.match(bugs, /^- \*\*Seen\*\*: like BUG-580, but more$/m);
  assert.strictEqual(a.show('HEAD:src/a.rs'), '// BUG-581: the second\n// BUG-580: the first\n');
  assert.strictEqual(a.msg(), 'Two fixes (BUG-580, BUG-581)');
  assert.strictEqual(a.git('status', '--porcelain'), '', 'the working tree and the index follow the rewritten commit');
});

test('2. the same placeholder in three files gets one number, in each of its forms', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: the fix', 'held by `bug_new_holds_its_line` and BUG_NEW_ROUTE'));
  a.write('src/a.rs', '// The fix (BUG-NEW).\n#[test]\nfn bug_new_holds_its_line() {}\nconst BUG_NEW_ROUTE: u8 = 1;\n');
  a.write('docs/notes.md', 'Notes.\nSee BUG-NEW in docs/BUGS.md.\n');
  a.commit('The fix (BUG-NEW)', 'docs/BUGS.md', 'src/a.rs', 'docs/notes.md');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.strictEqual((r.out.match(/ -> BUG-/g) || []).length, 1, 'one assignment line for one placeholder:\n' + r.out);
  assert.match(a.show('HEAD:docs/BUGS.md'), /^## BUG-580: the fix\n- \*\*Seen\*\*: held by `bug_580_holds_its_line` and BUG_580_ROUTE$/m);
  assert.strictEqual(a.show('HEAD:src/a.rs'), '// The fix (BUG-580).\n#[test]\nfn bug_580_holds_its_line() {}\nconst BUG_580_ROUTE: u8 = 1;\n');
  assert.strictEqual(a.show('HEAD:docs/notes.md'), 'Notes.\nSee BUG-580 in docs/BUGS.md.\n');
});

test('3. every commit message about to be pushed is renumbered', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: the fix', 'x'));
  a.commit('Record the bug (BUG-NEW)\n\nThe entry for BUG-NEW.\n', 'docs/BUGS.md');
  a.write('src/a.rs', '// BUG-NEW\n');
  a.commit('Fix it (BUG-NEW)', 'src/a.rs');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.strictEqual(a.msg('HEAD'), 'Fix it (BUG-580)');
  assert.strictEqual(a.msg('HEAD~1'), 'Record the bug (BUG-580)\n\nThe entry for BUG-580.');
  assert.strictEqual(a.git('rev-list', '--count', 'origin/main..HEAD').trim(), '2', 'still two commits');
  assert.match(a.git('log', '-1', '--format=%an %ae', 'HEAD'), /^a a@example\.invalid/, 'the author is kept');
});

test('4a. a number main took before the run is skipped', () => {
  const w = world();
  const a = w.clone('a');
  const b = w.clone('b');
  a.append('docs/BUGS.md', entry('BUG-NEW: a\'s fix', 'a'));
  a.commit('a\'s fix (BUG-NEW)', 'docs/BUGS.md');
  b.append('docs/BUGS.md', entry('BUG-580: b\'s fix', 'b'));
  b.commit('b\'s fix (BUG-580)', 'docs/BUGS.md');
  b.push();

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-581/);
  assert.match(a.show('HEAD:docs/BUGS.md'), /^## BUG-581: a's fix$/m);
});

test('4b. a number main took after the run, before the push, is renumbered on the rerun', () => {
  const w = world();
  const a = w.clone('a');
  const b = w.clone('b');
  a.append('docs/BUGS.md', entry('BUG-NEW: a\'s fix', 'a, see BUG-578'));
  a.write('src/a.rs', '// BUG-NEW and bug_new\n');
  a.commit('a\'s fix (BUG-NEW)', 'docs/BUGS.md', 'src/a.rs');
  let r = a.run();
  assert.match(r.out, /BUG-NEW -> BUG-580/);

  // b lands BUG-580 first; a's push would be rejected, and a runs the script again.
  b.append('docs/BUGS.md', entry('BUG-580: b\'s fix', 'b'));
  b.commit('b\'s fix (BUG-580)', 'docs/BUGS.md');
  b.push();
  r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-580 -> BUG-581/);
  assert.match(a.show('HEAD:docs/BUGS.md'), /^## BUG-581: a's fix\n- \*\*Seen\*\*: a, see BUG-578$/m, 'a reference to an old bug is kept');
  assert.strictEqual(a.show('HEAD:src/a.rs'), '// BUG-581 and bug_581\n');
  assert.strictEqual(a.msg(), 'a\'s fix (BUG-581)');

  // Then a rebases (both appended to BUGS.md: keep both entries), and the rerun has nothing to do.
  const reb = a.gitTry('rebase', 'origin/main');
  assert.notStrictEqual(reb.status, 0, 'both appended at the end of BUGS.md, so the rebase stops on it');
  const theirs = a.show('origin/main:docs/BUGS.md');
  a.write('docs/BUGS.md', theirs + entry('BUG-581: a\'s fix', 'a, see BUG-578'));
  a.git('add', '--', 'docs/BUGS.md');
  a.git('-c', 'core.editor=true', 'rebase', '--continue');
  r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /nothing to number/);
  assert.deepStrictEqual(headings(a.show('HEAD:docs/BUGS.md')), ['BUG-046', 'BUG-578', 'BUG-579', 'BUG-580', 'BUG-581']);
  a.push();
});

test('4c. after a rebase that kept both entries, the session\'s copy of the taken number moves, main\'s stays', () => {
  const w = world();
  const a = w.clone('a');
  const b = w.clone('b');
  a.append('docs/BUGS.md', entry('BUG-NEW: a\'s fix', 'a'));
  a.write('src/a.rs', '// BUG-NEW\n');
  a.commit('a\'s fix (BUG-NEW)', 'docs/BUGS.md', 'src/a.rs');
  assert.match(a.run().out, /BUG-NEW -> BUG-580/);
  b.append('docs/BUGS.md', entry('BUG-580: b\'s fix', 'b, which a might cite as BUG-580'));
  b.write('src/b.rs', '// BUG-580: b\n');
  b.commit('b\'s fix (BUG-580)', 'docs/BUGS.md', 'src/b.rs');
  b.push();

  a.git('fetch', '-q', 'origin');
  assert.notStrictEqual(a.gitTry('rebase', 'origin/main').status, 0);
  a.write('docs/BUGS.md', a.show('origin/main:docs/BUGS.md') + entry('BUG-580: a\'s fix', 'a'));
  a.git('add', '--', 'docs/BUGS.md');
  a.git('-c', 'core.editor=true', 'rebase', '--continue');
  const before = a.show('HEAD:docs/BUGS.md');
  assert.strictEqual((before.match(/^## BUG-580:/gm) || []).length, 2, 'the rebase left two BUG-580 entries');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-580 -> BUG-581/);
  const bugs = a.show('HEAD:docs/BUGS.md');
  assert.ok(bugs.startsWith(a.show('origin/main:docs/BUGS.md')), 'every line main had is unchanged, b\'s BUG-580 included');
  assert.match(bugs, /^## BUG-581: a's fix$/m);
  assert.strictEqual(a.show('HEAD:src/a.rs'), '// BUG-581\n');
  assert.strictEqual(a.show('HEAD:src/b.rs'), '// BUG-580: b\n', 'b\'s file is not the session\'s');
});

test('5. in a shared checkout, other sessions\' files and lines are untouched (CRLF working tree)', () => {
  const w = world({ autocrlf: true });
  const a = w.clone('a');
  assert.ok(a.read('docs/BUGS.md').includes('\r\n'), 'the working tree has CRLF line ends, like the PC');
  a.append('docs/BUGS.md', entry('BUG-NEW: a\'s fix', 'a').replace(/\n/g, '\r\n'));
  a.write('src/a.rs', '// BUG-NEW\r\n');
  a.commit('a\'s fix (BUG-NEW)', 'docs/BUGS.md', 'src/a.rs');
  // Another session, mid-edit in the same checkout: its own placeholder in the same BUGS.md, right
  // under a's entry, a modified tracked file, an untracked file and a staged file, all naming BUG-NEW.
  a.append('docs/BUGS.md', entry('BUG-NEW: the other session\'s fix', 'not a\'s').replace(/\n/g, '\r\n'));
  a.write('src/lib.rs', 'fn main() {}\r\n// BUG-579: the last fix lives here.\r\n// BUG-NEW: the other session\r\n');
  a.write('src/theirs.rs', '// BUG-NEW: untracked, the other session\'s\r\n');
  a.write('docs/notes.md', 'Notes.\r\nStaged by the other session: BUG-NEW\r\n');
  a.git('add', '--', 'docs/notes.md');
  const lib = a.readBytes('src/lib.rs');
  const theirs = a.readBytes('src/theirs.rs');
  const notes = a.readBytes('docs/notes.md');
  const staged = a.git('diff', '--cached');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-580/);
  assert.ok(a.readBytes('src/lib.rs').equals(lib), 'a modified file outside the commit is byte for byte the same');
  assert.ok(a.readBytes('src/theirs.rs').equals(theirs), 'an untracked file is byte for byte the same');
  assert.ok(a.readBytes('docs/notes.md').equals(notes), 'a staged file is byte for byte the same');
  assert.strictEqual(a.git('diff', '--cached'), staged, 'the index holds the other session\'s staged change, unchanged');
  const bugs = a.read('docs/BUGS.md');
  assert.match(bugs, /^## BUG-580: a's fix\r$/m, 'a\'s entry is numbered in the working file, CRLF kept');
  assert.match(bugs, /^## BUG-NEW: the other session's fix\r$/m, 'the other session\'s uncommitted entry keeps its placeholder');
  assert.strictEqual(a.read('src/a.rs'), '// BUG-580\r\n');
  assert.strictEqual(a.show('HEAD:src/lib.rs'), 'fn main() {}\n// BUG-579: the last fix lives here.\n', 'HEAD holds only what was committed');
});

test('5b. another session\'s edits right beside a numbered line are kept; its identical line is never patched for yours', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: a\'s fix', 'a'));
  a.write('src/a.rs', 'one\n// BUG-NEW\nthree\n');
  a.commit('a\'s fix (BUG-NEW)', 'docs/BUGS.md', 'src/a.rs');
  // Both neighbours edited: no context line matches, so only a zero-context patch applies.
  a.write('src/a.rs', 'one, edited by another session\n// BUG-NEW\nthree, edited too\n');
  let r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.strictEqual(a.read('src/a.rs'), 'one, edited by another session\n// BUG-580\nthree, edited too\n');
  assert.strictEqual(a.show('HEAD:src/a.rs'), 'one\n// BUG-580\nthree\n');

  // Now the other session's own placeholder line, word for word the same as the session's, sits
  // one line above it: a zero-context patch could land on either, so nothing is changed.
  const b = w.clone('b');
  b.append('docs/BUGS.md', entry('BUG-NEW: b\'s fix', 'b'));
  b.write('src/b.rs', 'one\n// BUG-NEW\nthree\n');
  b.commit('b\'s fix (BUG-NEW)', 'docs/BUGS.md', 'src/b.rs');
  const dirty = '// BUG-NEW\none, edited\n// BUG-NEW\nthree, edited\n';
  b.write('src/b.rs', dirty);
  const head = b.head();
  r = b.run();
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /uncommitted edits on the very lines to be numbered, in: .*src\/b\.rs/);
  assert.strictEqual(b.head(), head, 'nothing was changed');
  assert.strictEqual(b.read('src/b.rs'), dirty);
});

test('6. an existing numbered entry is never changed, even when the session edits it', () => {
  const w = world();
  const a = w.clone('a');
  const bugs0 = a.read('docs/BUGS.md');
  a.write('docs/BUGS.md', bugs0.replace('- **Seen**: another thing.\n', '- **Seen**: another thing.\n- **Follow-up**: the rest is BUG-NEW.\n') + entry('BUG-NEW: the rest', 'y'));
  a.commit('The rest of BUG-579 (BUG-NEW)', 'docs/BUGS.md');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  const bugs = a.show('HEAD:docs/BUGS.md');
  for (const line of bugs0.split('\n')) assert.ok(bugs.split('\n').includes(line), `main's line is kept: ${line}`);
  assert.match(bugs, /^- \*\*Follow-up\*\*: the rest is BUG-580\.$/m);
  assert.strictEqual(a.msg(), 'The rest of BUG-579 (BUG-580)', 'the numbered reference in the message is kept');
});

test('6b. marking an open entry FIXED keeps its number, in the list, the code and the message', () => {
  const w = world();
  const a = w.clone('a');
  const bugs0 = a.read('docs/BUGS.md');
  const open = bugs0.match(/^## (BUG-579: .*)$/m)[1];
  a.write('docs/BUGS.md', bugs0.replace(open, `${open} (FIXED)`) + entry('BUG-NEW: found on the way', 'y'));
  a.write('src/lib.rs', 'fn main() {}\n// BUG-579: fixed here, by bug_579_stays_fixed.\n');
  a.commit('Fix it (BUG-579)', 'docs/BUGS.md', 'src/lib.rs');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-580/);
  assert.deepStrictEqual(headings(a.show('HEAD:docs/BUGS.md')), ['BUG-046', 'BUG-578', 'BUG-579', 'BUG-580'], 'the fixed bug keeps its number');
  assert.strictEqual(a.show('HEAD:src/lib.rs'), 'fn main() {}\n// BUG-579: fixed here, by bug_579_stays_fixed.\n');
  assert.strictEqual(a.msg(), 'Fix it (BUG-579)');
  assert.match(a.run().out, /nothing to number/);
});

test('6c. an entry marked FIXED beside a second entry under its number is refused, not guessed at', () => {
  const w = world();
  const a = w.clone('a');
  const bugs0 = a.read('docs/BUGS.md');
  const open = bugs0.match(/^## (BUG-579: .*)$/m)[1];
  a.write('docs/BUGS.md', bugs0.replace(open, `${open} (FIXED)`) + entry('BUG-579: another bug', 'y'));
  const before = a.commit('Two at once', 'docs/BUGS.md');
  const r = a.run();
  assert.notStrictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-579/);
  assert.strictEqual(a.head(), before, 'nothing is changed');
});

test('7. refusals change nothing and say what to do', () => {
  const w = world();
  const a = w.clone('a');
  a.write('src/a.rs', '// BUG-NEW\n');
  a.commit('A fix with no entry (BUG-NEW)', 'src/a.rs');
  const head = a.head();
  let r = a.run();
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /BUG-NEW heads no entry in docs\/BUGS\.md/);
  assert.strictEqual(a.head(), head);

  a.append('docs/BUGS.md', entry('BUG-NEW: one', 'x') + entry('BUG-NEW: another', 'y'));
  a.commit('Two entries under one placeholder', 'docs/BUGS.md');
  const head2 = a.head();
  r = a.run();
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /BUG-NEW heads 2 entries/);
  assert.strictEqual(a.head(), head2);
  assert.strictEqual(a.git('status', '--porcelain'), '');
});

test('8. a merge at the tip (a pull request) is numbered with its parents kept; two merged changes sharing a placeholder are refused', () => {
  const w = world();
  const a = w.clone('a');
  a.git('checkout', '-q', '-b', 'pr1');
  a.append('docs/BUGS.md', entry('BUG-NEW: the pull request\'s bug', 'p'));
  const side = a.commit('Record a bug (BUG-NEW)', 'docs/BUGS.md');
  a.git('checkout', '-q', 'main');
  a.write('docs/notes.md', 'Notes, changed on main first.\n');
  a.commit('A change on main first', 'docs/notes.md');
  a.git('merge', '-q', '--no-ff', '-m', 'Merge pull request #1: record a bug (BUG-NEW)', 'pr1');

  let r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-580/);
  const parents = a.git('log', '-1', '--format=%P').trim().split(' ');
  assert.strictEqual(parents.length, 2, 'still a merge');
  assert.strictEqual(parents[1], side, 'the pull request\'s own commit is its second parent, unchanged');
  assert.strictEqual(a.msg(), 'Merge pull request #1: record a bug (BUG-580)');
  assert.match(a.show('HEAD:docs/BUGS.md'), /^## BUG-580: the pull request's bug$/m);
  assert.match(r.out, /came in through a merge/);

  // Two pull requests merged before numbering: each wrote BUG-NEW for its own bug.
  const b = w.clone('b');
  for (const n of [1, 2]) {
    b.git('checkout', '-q', '-b', `pr${n}`, 'origin/main');
    b.write(`docs/pr${n}.md`, `PR ${n} fixes BUG-NEW.\n`);
    b.commit(`PR ${n}`, `docs/pr${n}.md`);
  }
  b.git('checkout', '-q', 'main');
  b.git('merge', '-q', '--no-ff', '-m', 'Merge pr1', 'pr1');
  b.git('merge', '-q', '--no-ff', '-m', 'Merge pr2', 'pr2');
  const head = b.head();
  r = b.run();
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /number each merge before the next/);
  assert.strictEqual(b.head(), head);
});

test('8b. the merge flow: merge one pull request, number it, merge the next, number it; each bug gets its own number', () => {
  // What the orchestrator's merge does for the cloud project's pull requests (merge-prs.js) and
  // the merge-agent skill: both pull requests wrote BUG-NEW for their own bug.
  const w = world();
  const a = w.clone('a');
  a.git('checkout', '-q', '-b', 'pr1');
  a.append('docs/BUGS.md', entry('BUG-NEW: the first pull request\'s bug', 'p1'));
  a.write('docs/pr1.md', 'PR 1 fixes BUG-NEW.\n');
  a.commit('PR 1 (BUG-NEW)', 'docs/BUGS.md', 'docs/pr1.md');
  a.git('checkout', '-q', '-b', 'pr2', 'origin/main');
  // Its entry higher up, so the two merges do not conflict.
  a.write('docs/BUGS.md', a.read('docs/BUGS.md').replace('## Resolved Bugs', entry('BUG-NEW: the second pull request\'s bug', 'p2') + '## Resolved Bugs'));
  a.write('docs/pr2.md', 'PR 2 fixes BUG-NEW.\n');
  a.commit('PR 2 (BUG-NEW)', 'docs/BUGS.md', 'docs/pr2.md');
  a.git('checkout', '-q', 'main');

  a.git('merge', '-q', '--no-ff', '-m', 'Merge pull request #1 (BUG-NEW)', 'pr1');
  let r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-580/);
  a.git('merge', '-q', '--no-ff', '-m', 'Merge pull request #2 (BUG-NEW)', 'pr2');
  r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /BUG-NEW -> BUG-581/, 'the second takes the number after the first, not the first again');

  const bugs = a.show('HEAD:docs/BUGS.md');
  assert.match(bugs, /^## BUG-580: the first pull request's bug$/m);
  assert.match(bugs, /^## BUG-581: the second pull request's bug$/m);
  assert.strictEqual(a.show('HEAD:docs/pr1.md'), 'PR 1 fixes BUG-580.\n');
  assert.strictEqual(a.show('HEAD:docs/pr2.md'), 'PR 2 fixes BUG-581.\n');
  assert.strictEqual(a.msg('HEAD^1'), 'Merge pull request #1 (BUG-580)');
  assert.strictEqual(a.msg(), 'Merge pull request #2 (BUG-581)');
  assert.strictEqual(a.git('log', '-1', '--format=%P').trim().split(' ').length, 2, 'still a merge');
  const check = a.run('--check', '--ref', 'HEAD');
  assert.strictEqual(check.status, 0, `what would be pushed passes the guard: ${check.out}`);
});

// A versioned web script (a page loads it as `/chat/a.js?v=N`) is recorded in
// scripts/tests/fixtures/script-versions.json by the hash of its bytes, and a version means one set
// of bytes for ever (scripts/record-script-versions.js). Numbering a placeholder inside the script
// changes its bytes after the version was recorded: on 2026-12-20 the push of BUG-590 left main's
// table naming bytes that never shipped, and scripts/tests/script-versions-web.test.js failed on
// main. A version main does not hold yet has never been served (only main is deployed), so
// the numbering records the numbered bytes under it in the same rewrite; a version main holds is
// never rewritten. Seen red 2026-12-20 before bug-numbers.js did so: "the version takes the
// numbered bytes" (the table still held the placeholder's).
test('9b. a versioned web script the numbering changes keeps its unpushed version true to its bytes (2026-12-20)', () => {
  const crypto = require('crypto');
  const hash = (text) => crypto.createHash('sha256').update(text.replace(/\r\n/g, '\n'), 'utf8').digest('hex');
  const TABLE = 'scripts/tests/fixtures/script-versions.json';
  const table = (t) => JSON.stringify(t, null, 2) + '\n';
  const w = world();
  const s = w.clone('s');
  const v1 = 'const a = 1;\n';
  s.write('web/chat/a.js', v1);
  s.write('web/chat/index.html', '<script src="/chat/a.js?v=1"></script>\n');
  s.write(TABLE, table({ 'chat/a.js': { 1: hash(v1) } }));
  s.commit('a versioned script', 'web/chat/a.js', 'web/chat/index.html', TABLE);
  s.push();

  const a = w.clone('a');
  const v2 = 'const a = 2; // the fix (BUG-NEW)\n';
  a.write('web/chat/a.js', v2);
  a.write('web/chat/index.html', '<script src="/chat/a.js?v=2"></script>\n');
  a.write(TABLE, table({ 'chat/a.js': { 1: hash(v1), 2: hash(v2) } }));
  a.append('docs/BUGS.md', entry('BUG-NEW: the fix', 'in web/chat/a.js'));
  a.commit('The fix (BUG-NEW)', 'web/chat/a.js', 'web/chat/index.html', TABLE, 'docs/BUGS.md');

  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  const shipped = a.show('HEAD:web/chat/a.js');
  assert.strictEqual(shipped, 'const a = 2; // the fix (BUG-580)\n');
  const t = JSON.parse(a.show('HEAD:' + TABLE));
  assert.strictEqual(t['chat/a.js']['2'], hash(shipped), 'the version takes the numbered bytes');
  assert.strictEqual(t['chat/a.js']['1'], hash(v1), 'a version main holds is never rewritten');
  assert.strictEqual(a.show('HEAD:' + TABLE), table({ 'chat/a.js': { 1: hash(v1), 2: hash(shipped) } }), 'written as record-script-versions.js writes it');
  assert.strictEqual(a.git('status', '--porcelain'), '', 'the working tree and the index follow the rewritten commit');
});

test('9. a second run has nothing to do and changes nothing', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: x', 'x'));
  a.commit('x (BUG-NEW)', 'docs/BUGS.md');
  assert.strictEqual(a.run().status, 0);
  const head = a.head();
  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /nothing to number/);
  assert.strictEqual(a.head(), head);
  assert.match(a.run('--dry-run').out, /nothing to number/);
});

test('10. passages that explain the placeholder, and the script itself, are left alone', () => {
  const w = world();
  const a = w.clone('a');
  const guide = '# Guide\n<!-- bug-numbers:off -->\nWrite BUG-NEW, then BUG-NEW-2, or bug_new in a name.\n' +
    'Wrap such a passage in comment lines starting bug-numbers:off and bug-numbers:on; this line names both.\nStill explained: BUG-NEW-3.\n' +
    '<!-- bug-numbers:on -->\nThis fix is BUG-NEW.\n';
  a.write('docs/guide.md', guide);
  a.write('scripts/bug-numbers.js', '// the real script names BUG-NEW in its patterns\n');
  a.append('docs/BUGS.md', entry('BUG-NEW: x', 'x'));
  a.commit('x (BUG-NEW)', 'docs/BUGS.md', 'docs/guide.md', 'scripts/bug-numbers.js');
  const r = a.run();
  assert.strictEqual(r.status, 0, r.out);
  assert.strictEqual(a.show('HEAD:docs/guide.md'), guide.replace('This fix is BUG-NEW.', 'This fix is BUG-580.'));
  assert.strictEqual(a.show('HEAD:scripts/bug-numbers.js'), '// the real script names BUG-NEW in its patterns\n');

  // An explanation never closed would hide every placeholder after it: refused.
  a.write('docs/guide.md', guide.replace('<!-- bug-numbers:on -->\n', '') + 'And BUG-NEW-2 here.\n');
  a.append('docs/BUGS.md', entry('BUG-NEW-2: y', 'y'));
  a.commit('y (BUG-NEW-2)', 'docs/BUGS.md', 'docs/guide.md');
  const r2 = a.run();
  assert.strictEqual(r2.status, 1, r2.out);
  assert.match(r2.out, /docs\/guide\.md:2 opens bug-numbers:off and nothing closes it/);
});

test('11. the push guard (scripts/hook-push-guard.js) warns before a push to main that would send a placeholder, and not after numbering', () => {
  const w = world();
  const a = w.clone('a');
  assert.strictEqual(a.pushGuard(), '', 'nothing to say about a push with nothing in it');
  a.append('docs/BUGS.md', entry('BUG-NEW: x', 'x'));
  a.commit('x (BUG-NEW)', 'docs/BUGS.md');
  const warned = a.pushGuard();
  assert.match(warned, /still hold BUG placeholders \(docs\/BUGS\.md; 1 commit message\)/);
  assert.match(warned, /just bug-numbers/);
  assert.strictEqual(a.run().status, 0);
  assert.strictEqual(a.pushGuard(), '', 'numbered: no warning');
});

// --- the guard ---------------------------------------------------------------------------------

test('G1. a placeholder that reached main fails the guard, naming the file and line', () => {
  const w = world();
  const a = w.clone('a');
  assert.strictEqual(a.run('--check').status, 0, a.run('--check').out);
  a.append('docs/BUGS.md', entry('BUG-NEW: pushed by hand', 'x'));
  a.write('src/a.rs', 'fn bug_new_holds() {}\n');
  a.commit('Pushed without numbering', 'docs/BUGS.md', 'src/a.rs');
  a.push();
  const r = a.run('--check');
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /LINT FAILED: bug-numbers --check/);
  assert.match(r.out, /docs\/BUGS\.md:17: ## BUG-NEW: pushed by hand/);
  assert.match(r.out, /src\/a\.rs:1: fn bug_new_holds/);
  assert.match(r.out, /next free number is BUG-580/);
});

test('G2. a BUG number heading two entries fails the guard', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-579: a second entry under a taken number', 'x'));
  const r = a.run('--check');
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /BUG-579 heads 2 entries in docs\/BUGS\.md \(lines 15 and 17\)/);
});

test('G3. an explained placeholder passes; an explanation never closed fails', () => {
  const w = world();
  const a = w.clone('a');
  a.write('docs/guide.md', '<!-- bug-numbers:off -->\nWrite BUG-NEW.\n<!-- bug-numbers:on -->\n');
  a.commit('A guide', 'docs/guide.md');
  a.push();
  let r = a.run('--check');
  assert.strictEqual(r.status, 0, r.out);
  a.write('docs/guide.md', '<!-- bug-numbers:off -->\nWrite BUG-NEW.\n');
  a.commit('A guide, its close lost', 'docs/guide.md');
  a.push();
  r = a.run('--check');
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /docs\/guide\.md:1 opens bug-numbers:off and nothing closes it/);
});

test('G4. a pull request may carry placeholders, never a duplicate; CI on main checks HEAD', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: in a pull request', 'x'));
  a.commit('A pull request', 'docs/BUGS.md');
  let r = a.runEnv({ GITHUB_ACTIONS: 'true', GITHUB_EVENT_NAME: 'pull_request' }, '--check');
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /pull request/);
  r = a.runEnv({ GITHUB_ACTIONS: 'true', GITHUB_EVENT_NAME: 'push' }, '--check');
  assert.strictEqual(r.status, 1, 'on a push, CI judges the commit it checked out:\n' + r.out);
  // Main took BUG-580 meanwhile: the fix it suggests counts main's list too, not only the stale
  // branch's (which would say 580 again).
  const b = w.clone('b');
  b.append('docs/BUGS.md', entry('BUG-580: landed meanwhile', 'y'));
  b.commit('BUG-580', 'docs/BUGS.md');
  b.push();
  a.git('fetch', '-q');
  r = a.run('--check', '--ref', 'HEAD');
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /next free number is BUG-581/);
  a.append('docs/BUGS.md', entry('BUG-579: again', 'x'));
  r = a.runEnv({ GITHUB_ACTIONS: 'true', GITHUB_EVENT_NAME: 'pull_request' }, '--check');
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /BUG-579 heads 2 entries/);
});

// 2026-12-23: a branch's whole Verify, started by hand before it lands, failed on the very placeholder
// the rules tell it to keep, and the ten steps after that one never ran. Red with the event not known.
test('G6. a branch checked by hand may carry placeholders, main checked by hand may not', () => {
  const w = world();
  const a = w.clone('a');
  a.append('docs/BUGS.md', entry('BUG-NEW: on a branch', 'x'));
  a.commit('A branch', 'docs/BUGS.md');
  const by_hand = (branch) => a.runEnv({ GITHUB_ACTIONS: 'true', GITHUB_EVENT_NAME: 'workflow_dispatch', GITHUB_REF_NAME: branch }, '--check');
  let r = by_hand('claude/some-lane');
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /a branch checked by hand/);
  assert.strictEqual(by_hand('main').status, 1, 'main holds no placeholder, whoever asks');
  a.append('docs/BUGS.md', entry('BUG-579: again', 'x'));
  assert.strictEqual(by_hand('claude/some-lane').status, 1, 'two entries with one number are wrong anywhere');
});

test('G5. today\'s docs/BUGS.md uses each number once and closes every explanation', () => {
  const B = require(SCRIPT);
  const text = fs.readFileSync(path.join(ROOT, 'docs', 'BUGS.md'), 'utf8');
  assert.deepStrictEqual(B.duplicateHeadings(text), []);
  assert.strictEqual(B.exemptLines(text).unclosed, null);
  assert.ok(B.headings(text).nums.length > 500, 'the headings are read (both ## and ### entries)');
});

// The script leaves the explanations alone (test 10), but a merge numbered by a search and replace of its
// own put BUG-731 where the rule means the second placeholder (4bbe6ab695, 2026-12-24).
// Seen red on that commit's docs/BUGS.md: "docs/BUGS.md: BUG-NEW-2 is still a placeholder".
test('G7. the rules still show the placeholders they explain, not a number somebody filled in', () => {
  const B = require(SCRIPT);
  for (const [file, shown] of [['docs/BUGS.md', ['BUG-NEW', 'BUG-NEW-2', 'BUG-NEW-3', 'BUG_NEW', 'bug_new']], ['CLAUDE.md', ['BUG-NEW', 'BUG-NEW-2', 'BUG_NEW', 'bug_new']]]) {
    const { lines, exempt } = B.exemptLines(fs.readFileSync(path.join(process.env.HOS_BUG_GUIDE_DIR || ROOT, file), 'utf8'));
    const explained = lines.filter((_, i) => exempt.has(i)).join('\n');
    for (const word of shown) assert.ok(explained.includes('`' + word + '`'), `${file}: ${word} is still a placeholder`);
  }
});
// bug-numbers:on
