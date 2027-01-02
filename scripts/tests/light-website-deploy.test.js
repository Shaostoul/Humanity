// What is sent lighter than the repository holds it reaches a live server, which has no node to make it: the pages' own word lists
// (scripts/page-words.js, docs/design/words-i18n.md section 13) and the scripts without our comments (scripts/bare-web.js).
//
// Run: node --test scripts/tests/light-website-deploy.test.js
//
// The deploy makes it on GitHub and brings it as target/light-website.tar.gz; scripts/clear-build-cache.sh, which the deploy runs next, leaves
// it lying; scripts/sync-web-root.sh unpacks it when it was made from the commit it lays out, makes it itself where there is node, and
// otherwise goes without, so that the server sends the repository's own files and never those of another commit.
//
// This runs the two scripts' own lines under bash in a folder of its own.

'use strict';
const test = require('node:test'), assert = require('node:assert'), fs = require('node:fs'), path = require('node:path');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const BASH = process.platform !== 'win32' ? 'bash' : ['C:/Program Files/Git/bin/bash.exe', 'C:/Program Files/Git/usr/bin/bash.exe'].find((p) => fs.existsSync(p)) || 'bash';
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8').replace(/\r\n/g, '\n');
/** sync-web-root.sh's lines for it: from the variable to the words in their place, and at the end the scripts over the full ones. */
const LAYOUT = read('scripts/sync-web-root.sh');
const LINES = /LIGHT="\$DST\/\.light"\n[\s\S]*?\nif \[ -d "\$LIGHT\/words" \]; then\n[\s\S]*?\nfi\n/.exec(LAYOUT), LAST = /\nif \[ -d "\$LIGHT\/web" \]; then\n[\s\S]*?\nfi\nrm -rf "\$LIGHT"\n/.exec(LAYOUT);

function server(run) {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum-light-website-'));
  const bash = (script) => {
    const r = spawnSync(BASH, ['-c', script], { cwd: dir, encoding: 'utf8', env: { ...process.env, MSYS_NO_PATHCONV: '1' } });
    assert.strictEqual(r.status, 0, r.stderr + r.stdout);
    return r.stdout.trim();
  };
  try {
    bash(`git init -q repo && git -C repo -c user.name=t -c user.email=t@t commit -q --allow-empty -m one && mkdir -p repo/target repo/scripts repo/web/chat site/chat site/shared/words/en light/words/en light/web/chat
      echo old > site/shared/words/en/old.js; echo new > light/words/en/donate.js
      echo 'a = 1; // why' > repo/web/chat/app.js; echo 'b = 1; // why' > repo/web/chat/more.js; touch -d '2026-05-06 07:08:09' repo/web/chat/app.js
      echo 'a = 1;' > light/web/chat/app.js; echo 'x { }' | tee repo/web/chat/not-laid-out.css > light/web/chat/not-laid-out.css`);
    /** The archive as the deploy brings it, made from \`commit\`. */
    const bring = (commit) => bash(`printf '%s' "${commit}" > light/commit && tar -czf repo/target/light-website.tar.gz -C light .`);
    /** What is left on the server of a copy that broke off after six tenths, the name of the commit still readable in it. */
    const breakOff = (commit) => bash(`printf '%s' "${commit}" > light/commit; head -c 200000 /dev/urandom > light/words/en/large.js
      tar -czf whole.tar.gz -C light ./commit ./web ./words && head -c $(($(wc -c < whole.tar.gz) * 6 / 10)) whole.tar.gz > repo/target/light-website.tar.gz`);
    /** The lines themselves, and the full files laid out between them; `node` is whether this server has one, `first` what is said before them,
     *  `curl` what it does when it is asked for a file. */
    const sync = (node, first = '', curl = 'echo "$*" >> asked; return 22') => bash(`set -euo pipefail; unset MSYS_NO_PATHCONV; SRC="$PWD/repo"; DST=site; ${first}
      command() { ${node ? 'return 0' : 'return 1'}; }
      curl() { ${curl}; }
      node() { local to="\${@: -1}"; case "$*" in *page-words.js*) mkdir -p "$to/en"; echo made > "$to/en/own.js";; *) mkdir -p "$to/chat"; echo 'a = 1; ' > "$to/chat/app.js";; esac; }
      ${LINES[0]}
      cp repo/web/chat/*.js site/chat/
      ${LAST[0]}
      echo whole`);
    run({ bash, bring, breakOff, sync, has: () => bash('cd site/shared && find . -type f | sort | tr "\\n" " "'), chat: () => bash('cat site/chat/*.js; ls site/chat | wc -l; ls -A site | tr "\\n" " "'), head: bash('git -C repo rev-parse HEAD') });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}

test('the lists of the commit that is laid out are put in place, and the old ones go', () => {
  assert.ok(LINES && LAST, 'sync-web-root.sh lays out the word lists and the scripts');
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

const OURS = 'a = 1; // why\nb = 1; // why\n2\nchat shared';
test('the scripts without comments lie over the full ones, each with the time of our own file, and nothing else is added', () => {
  server(({ bash, bring, sync, chat, head }) => {
    bring(head);
    assert.match(sync(false), /whole$/);
    assert.strictEqual(chat(), 'a = 1;\nb = 1; // why\n2\nchat shared', 'one is lighter, one goes as it is, and no other file is there');
    assert.strictEqual(bash('stat -c %Y site/chat/app.js'), bash('stat -c %Y repo/web/chat/app.js'), 'a browser that has it need not load it again');
  });
});

test('without them, or with half an archive or another commit\'s, the full scripts are sent', () => {
  server(({ bash, bring, breakOff, sync, chat, has, head }) => {
    for (const [what, set] of [['none', () => {}], ['another commit', () => bring('0123456789')], ['half', () => breakOff(head)], ['only the words', () => { bash('mv light/web away'); bring(head); }]]) {
      set();
      assert.match(sync(false), /sent as the repository holds them\nwhole$/, what);
      assert.strictEqual(chat(), OURS, what);
    }
    assert.match(has(), /words\/en\/donate\.js/, 'the words are laid out all the same');
    bash('mv away light/web && mv light/words away');
    bring(head);
    assert.match(sync(false), /every page reads the whole list\nwhole$/);
    assert.match(chat(), /^a = 1;\n/, 'and the scripts without the words');
    bash('rm -f repo/target/light-website.tar.gz');
    sync(true);
    assert.match(chat(), /^a = 1; *\n/, 'with node it makes its own');
  });
});

test('a file that cannot be moved leaves the full one, and the layout goes on', () => {
  server(({ bring, sync, chat, head }) => {
    bring(head);
    assert.match(sync(false, 'mv() { case "$*" in *app.js*) return 1;; *) /usr/bin/env mv "$@";; esac; }'), /whole$/);
    assert.strictEqual(chat(), OURS);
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

test('the clean-up of build leftovers, which the deploy runs in between, leaves it lying', () => {
  server(({ bash, bring, head }) => {
    bring(head);
    fs.copyFileSync(path.join(ROOT, 'scripts', 'clear-build-cache.sh'), path.join(bash('pwd -W 2>/dev/null || pwd'), 'clear.sh'));
    bash('mkdir -p repo/target/debug && echo x > repo/target/debug/leftover && bash clear.sh "$PWD/repo"');
    assert.strictEqual(bash('ls repo/target'), 'light-website.tar.gz');
  });
});

/** The steps of deploy.yml that have to do with it, each from its dash to the next step. */
const steps = () => read('.github/workflows/deploy.yml').split(/\n(?= {6}- )/).filter((s) => /light-website/.test(s.replace(/^\s*#.*$/gm, ''))).map((s) => s.replace(/\n\n[\s\S]*$/, ''));

// Seen red 2027-01-02: none of the four had continue-on-error, so one failed upload would have updated no server at all.
test('no step for it can hold up a deploy: each may fail, none may hang, and the next one asks whether it went well', () => {
  const all = steps();
  assert.strictEqual(all.length, 4, 'made, uploaded, fetched, copied');
  for (const s of all) { assert.match(s, /\n {8}continue-on-error: true\n/, s); assert.match(s, /\n {8}timeout-minutes: 5\n/, s); }
  for (const [first, next] of [[all[0], all[1]], [all[2], all[3]]]) {
    assert.match(first, /\n {8}id: light\n/);
    assert.match(next, /\n {8}if: steps\.light\.outcome == 'success'\n/);
  }
});

test('the deploy makes it from its own commit and copies it before the server is updated', () => {
  const yml = read('.github/workflows/deploy.yml');
  assert.match(yml, /run: bash scripts\/pack-light-website\.sh light-website\.tar\.gz\n/);
  assert.match(read('scripts/pack-light-website.sh'), /rev-parse HEAD \| tr -d '\\n' > "\$light\/commit"/);
  const copy = yml.indexOf('light-website.tar.gz root@"$HOST":/opt/Humanity/target/light-website.tar.gz');
  assert.ok(copy > 0 && copy < yml.indexOf('- name: Update the server'), 'copied before the update');
});

// A server that follows the releases (public.guide) has no node, and no deploy brings it anything. The release carries it
// (.github/workflows/build-desktop.yml), and sync-web-root.sh, which an update runs from the release's own files, fetches them.
test('a server without node on a release fetches that of the release, a whole one of that commit only', () => {
  server(({ bash, breakOff, sync, has, head }) => {
    const packed = 'repo/target/light-website.tar.gz';
    const release = (commit) => bash(`printf '%s' "${commit}" > light/commit && tar -czf release.tgz -C light ./commit ./words ./web`);
    const gives = `echo "$*" >> asked; cp release.tgz ${packed}`, asked = () => bash('cat asked 2>/dev/null || true');
    release(head);
    sync(false, '', gives);
    assert.strictEqual(has() + asked(), '', 'on no release there is nothing to ask for');
    bash('git -C repo -c user.name=t -c user.email=t@t tag -a v9.1.0 -m x');
    sync(false, '', gives);
    assert.strictEqual(has(), './words/en/donate.js');
    assert.match(asked(), /^.*--max-time \d+ -o \S*\/target\/light-website\.tar\.gz \S+\/v9\.1\.0\/light-website\.tar\.gz$/);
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
      assert.strictEqual(/v9\.1\.0 brought no lighter website/.test(said), what !== 'another', what);
      assert.strictEqual(has(), '', what);
    }
    // With node it makes its own and asks nobody.
    bash(`rm -f asked ${packed}`);
    sync(true, '', gives);
    assert.strictEqual(has() + asked(), './words/en/own.js');
  });
});

test('every release packs it, and goes out without them when that fails', () => {
  const yml = read('.github/workflows/build-desktop.yml');
  const soft = '\n        continue-on-error: true\n        timeout-minutes: 5\n';
  assert.ok(yml.includes("\n        id: light" + soft + '        run: bash scripts/pack-light-website.sh light-website.tar.gz\n'), 'packed');
  assert.ok(yml.includes("\n        if: steps.light.outcome == 'success'" + soft + '        uses: softprops/action-gh-release@v2\n        with:\n          draft: true\n          files: |\n            light-website.tar.gz\n'), 'uploaded by itself');
  assert.ok(!require('../publish-release.js').expectedAssets('v9.1.0').includes('light-website.tar.gz'), 'nothing waits for it');
  // The web server has to read what comes out of it, and mktemp's folder is for its owner alone.
  assert.match(read('scripts/pack-light-website.sh'), /tar --mode='u=rwX,go=rX' /);
});
