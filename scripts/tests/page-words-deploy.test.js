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
    /** The lines themselves; \`node\` is whether this server has one. */
    const sync = (node) => bash(`set -euo pipefail; SRC=repo; DST=site
      command() { ${node ? 'return 0' : 'return 1'}; }
      node() { mkdir -p "$3/en"; echo made > "$3/en/own.js"; }
      ${LINES[0]}`);
    run({ bash, bring, sync, has: () => bash('cd site/shared && find . -type f | sort | tr "\\n" " "'), head: bash('git -C repo rev-parse HEAD') });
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

test('the clean-up of build leftovers, which the deploy runs in between, leaves the lists lying', () => {
  server(({ bash, bring, head }) => {
    bring(head);
    fs.copyFileSync(path.join(ROOT, 'scripts', 'clear-build-cache.sh'), path.join(bash('pwd -W 2>/dev/null || pwd'), 'clear.sh'));
    bash('mkdir -p repo/target/debug && echo x > repo/target/debug/leftover && bash clear.sh "$PWD/repo"');
    assert.strictEqual(bash('ls repo/target'), 'page-words.tar.gz');
  });
});

test('the deploy makes the lists from its own commit and copies them before the server is updated', () => {
  const yml = read('.github/workflows/deploy.yml');
  assert.match(yml, /node scripts\/page-words\.js --out page-words\n\s+printf '%s' "\$GITHUB_SHA" > page-words\/commit/);
  const copy = yml.indexOf('page-words.tar.gz root@"$HOST":/opt/Humanity/target/page-words.tar.gz');
  assert.ok(copy > 0 && copy < yml.indexOf('- name: Update the server'), 'copied before the update');
});
