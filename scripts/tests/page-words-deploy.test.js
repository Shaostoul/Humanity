// The pages' own word lists reach a live server, which has no node to make them (scripts/page-words.js, docs/design/words-i18n.md section 13).
//
// Run: node --test scripts/tests/page-words-deploy.test.js
//
// The deploy makes them on GitHub and brings them as target/page-words.tar.gz; scripts/clear-build-cache.sh, which the deploy runs next, leaves
// them lying; scripts/sync-web-root.sh unpacks them when they were made from the commit it lays out, makes them itself where there is node,
// and otherwise takes them away, so that every page reads the whole list and never the words of another commit.
//
// This runs the two scripts' own lines under bash in a folder of its own.

'use strict';
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const BASH = process.platform !== 'win32' ? 'bash' : ['C:/Program Files/Git/bin/bash.exe', 'C:/Program Files/Git/usr/bin/bash.exe'].find((p) => fs.existsSync(p)) || 'bash';
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8').replace(/\r\n/g, '\n');
/** sync-web-root.sh's lines for the word lists, from the variable to the last move. */
const LINES = /WORDS="\$DST\/shared\/words"\n[\s\S]*?\nif \[ -d "\$WORDS\.new" \]; then mv [^\n]*\n/.exec(read('scripts/sync-web-root.sh'));

function server(run) {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum-page-words-'));
  const bash = (script) => {
    const r = spawnSync(BASH, ['-c', script], { cwd: dir, encoding: 'utf8', env: { ...process.env, MSYS_NO_PATHCONV: '1' } });
    assert.strictEqual(r.status, 0, r.stderr + r.stdout);
    return r.stdout.trim();
  };
  try {
    bash(`git init -q repo && git -C repo -c user.name=t -c user.email=t@t commit -q --allow-empty -m one && mkdir -p repo/target repo/scripts site/shared/words/en lists/en
      echo old > site/shared/words/en/old.js; echo new > lists/en/donate.js`);
    /** The lists as the deploy brings them, made from \`commit\`. */
    const bring = (commit) => bash(`printf '%s' "${commit}" > lists/commit && tar -czf repo/target/page-words.tar.gz -C lists .`);
    /** What is left on the server of a copy that broke off after six tenths, the name of the commit still readable in it. */
    const breakOff = (commit) => bash(`printf '%s' "${commit}" > lists/commit; head -c 200000 /dev/urandom > lists/en/large.js
      tar -czf whole.tar.gz -C lists ./commit ./en && head -c $(($(wc -c < whole.tar.gz) * 6 / 10)) whole.tar.gz > repo/target/page-words.tar.gz`);
    /** The lines themselves; `node` is whether this server has one, `first` what is said before them,
     *  `curl` what it does when it is asked for a file. */
    const sync = (node, first = '', curl = 'echo "$*" >> asked; return 22') => bash(`set -euo pipefail; unset MSYS_NO_PATHCONV; SRC="$PWD/repo"; DST=site; ${first}
      command() { ${node ? 'return 0' : 'return 1'}; }
      curl() { ${curl}; }
      node() { mkdir -p "$3/en"; echo made > "$3/en/own.js"; }
      ${LINES[0]}`);
    run({ bash, bring, breakOff, sync, has: () => bash('cd site/shared && find . -type f | sort | tr "\\n" " "'), head: bash('git -C repo rev-parse HEAD') });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}

test('the lists of the commit that is laid out are put in place, and the old ones go', () => {
  assert.ok(LINES, 'sync-web-root.sh lays out the word lists');
  server(({ bring, sync, has, head }) => { bring(head); sync(false); assert.strictEqual(has(), './words/en/donate.js'); });
});

test('the lists of another commit are never used: without node there are none, with node it makes its own', () => {
  server(({ bring, sync, has }) => {
    bring('0123456789');
    assert.match(sync(false), /every page reads the whole list/);
    assert.strictEqual(has(), '');
    sync(true);
    assert.strictEqual(has(), './words/en/own.js');
  });
});

// Seen red 2027-01-02 on the lines before it: "tar: Unexpected EOF in archive", and the script
// ended there with 2, the chat already new and the pages still old.
test('half an archive of the right commit: the layout goes on to its end, and nothing of the half is served', () => {
  server(({ breakOff, sync, has, head }) => {
    breakOff(head);
    assert.match(sync(false), /every page reads the whole list/);
    assert.strictEqual(has(), '');
    breakOff(head);
    sync(true);
    assert.strictEqual(has(), './words/en/own.js', 'with node it makes its own, without a leftover of the half');
  });
});

// On somebody's own server the checkout can belong to the relay's user while the layout runs as root; git then refuses to answer.
// Seen red 2027-01-02 on the lines before it: no list at all where './words/en/donate.js' belongs.
test('a checkout that belongs to another user: its lists are used all the same', () => {
  server(({ bring, sync, has, head }) => {
    bring(head);
    sync(false, 'export GIT_TEST_ASSUME_DIFFERENT_OWNER=1');
    assert.strictEqual(has(), './words/en/donate.js');
  });
  assert.match(LINES[0], /--no-same-owner --no-same-permissions/, "unpacked as root, the files don't belong to a number of GitHub's machine");
});

test('the clean-up of build leftovers, which the deploy runs in between, leaves the lists lying', () => {
  server(({ bash, bring, head }) => {
    bring(head);
    fs.copyFileSync(path.join(ROOT, 'scripts', 'clear-build-cache.sh'), path.join(bash('pwd -W 2>/dev/null || pwd'), 'clear.sh'));
    bash('mkdir -p repo/target/debug && echo x > repo/target/debug/leftover && bash clear.sh "$PWD/repo"');
    assert.strictEqual(bash('ls repo/target'), 'page-words.tar.gz');
  });
});

/** The steps of deploy.yml that have to do with the lists, each from its dash to the next step. */
const steps = () => read('.github/workflows/deploy.yml').split(/\n(?= {6}- )/).filter((s) => /page-words/.test(s.replace(/^\s*#.*$/gm, ''))).map((s) => s.replace(/\n\n[\s\S]*$/, ''));

// Seen red 2027-01-02: none of the four had continue-on-error, so one failed upload would have updated no server at all.
test('no step for the lists can hold up a deploy: each may fail, none may hang, and the next one asks whether it went well', () => {
  const all = steps();
  assert.strictEqual(all.length, 4, 'made, uploaded, fetched, copied');
  for (const s of all) { assert.match(s, /\n {8}continue-on-error: true\n/, s); assert.match(s, /\n {8}timeout-minutes: 5\n/, s); }
  for (const [first, next] of [[all[0], all[1]], [all[2], all[3]]]) {
    assert.match(first, /\n {8}id: words\n/);
    assert.match(next, /\n {8}if: steps\.words\.outcome == 'success'\n/);
  }
});

test('the deploy makes the lists from its own commit and copies them before the server is updated', () => {
  const yml = read('.github/workflows/deploy.yml');
  assert.match(yml, /run: bash scripts\/pack-page-words\.sh page-words\.tar\.gz\n/);
  assert.match(read('scripts/pack-page-words.sh'), /rev-parse HEAD \| tr -d '\\n' > "\$lists\/commit"/);
  const copy = yml.indexOf('page-words.tar.gz root@"$HOST":/opt/Humanity/target/page-words.tar.gz');
  assert.ok(copy > 0 && copy < yml.indexOf('- name: Update the server'), 'copied before the update');
});

// A server that follows the releases (public.guide) has no node, and no deploy brings it anything. The release carries the lists
// (.github/workflows/build-desktop.yml), and sync-web-root.sh, which an update runs from the release's own files, fetches them.
test('a server without node on a release fetches the lists of that release, whole ones of that commit only', () => {
  server(({ bash, breakOff, sync, has, head }) => {
    const packed = 'repo/target/page-words.tar.gz';
    const release = (commit) => bash(`printf '%s' "${commit}" > lists/commit && tar -czf release.tgz -C lists ./commit ./en`);
    const gives = `echo "$*" >> asked; cp release.tgz ${packed}`, asked = () => bash('cat asked 2>/dev/null || true');
    release(head);
    sync(false, '', gives);
    assert.strictEqual(has() + asked(), '', 'on no release there is nothing to ask for');
    bash('git -C repo -c user.name=t -c user.email=t@t tag -a v9.1.0 -m x');
    sync(false, '', gives);
    assert.strictEqual(has(), './words/en/donate.js');
    assert.match(asked(), /^.*--max-time \d+ -o \S*\/target\/page-words\.tar\.gz \S+\/v9\.1\.0\/page-words\.tar\.gz$/);
    sync(false, '', gives);
    assert.strictEqual(asked().split('\n').length, 1, 'what lies there already is not fetched again');
    // A download that broke off, a release without the file, and one of another commit: the layout goes on, and the pages read the whole list.
    breakOff(head);
    bash(`mv ${packed} half.tgz`);
    for (const [what, curl] of [['half', `cp half.tgz ${packed}; return 18`], ['none', 'return 22'], ['another', gives]]) {
      release('0123456789');
      bash(`rm -f ${packed}`);
      const said = sync(false, '', curl);
      assert.match(said, /every page reads the whole list/, what);
      assert.strictEqual(/v9\.1\.0 brought no word lists/.test(said), what !== 'another', what);
      assert.strictEqual(has(), '', what);
    }
    // With node it makes its own and asks nobody.
    bash(`rm -f asked ${packed}`);
    sync(true, '', gives);
    assert.strictEqual(has() + asked(), './words/en/own.js');
  });
});

test('every release packs the lists, and goes out without them when that fails', () => {
  const yml = read('.github/workflows/build-desktop.yml');
  const soft = '\n        continue-on-error: true\n        timeout-minutes: 5\n';
  assert.ok(yml.includes("\n        id: words" + soft + '        run: bash scripts/pack-page-words.sh page-words.tar.gz\n'), 'packed');
  assert.ok(yml.includes("\n        if: steps.words.outcome == 'success'" + soft + '        uses: softprops/action-gh-release@v2\n        with:\n          draft: true\n          files: |\n            page-words.tar.gz\n'), 'uploaded by itself');
  assert.ok(!require('../publish-release.js').expectedAssets('v9.1.0').includes('page-words.tar.gz'), 'nothing waits for it');
  // The web server has to read what comes out of it, and mktemp's folder is for its owner alone.
  assert.match(read('scripts/pack-page-words.sh'), /tar --mode='u=rwX,go=rX' /);
});
