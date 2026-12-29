// A page the website stops shipping is removed from the live site, and the deploy publishes
// only the game data the repo tracks (2026-10-20). Both found by a review of that night's work.
//
//  1. scripts/sync-web-root.sh copies web/pages/ and web/shared/ onto the web root WITHOUT
//     deleting (the web root also holds releases/ and uploads/ that no copy owns), so a page
//     removed from the repo keeps being served until a line removes it by name. The Agents page
//     was deleted from the repo on 2026-08-16 and was still live, linked from the mobile menu,
//     two months later; the Tools, Media and Shared Files pages retired on 2026-10-20 would have
//     joined it.
//  2. Its data step copied EVERY *.json under the server's data/ folder to the public site. On a
//     server that folder is also the running relay's, so a JSON file the relay writes there (a
//     members-only upload, an upload waiting to be published) would have been published.
//
// Run: node --test scripts/tests/web-root-retired.test.js
//
// What it proves:
//  1. Every .html, .js or .css file ever deleted from (or renamed away from) web/pages/ or
//     web/shared/, and not back in the repo, is removed from the web root by a line of the
//     script, at the path the deploy put it (pages/*.html at the root, page scripts under
//     pages/, shared files under shared/). Read from git history, so nothing has to remember,
//     and from what `git status` shows deleted or renamed away and not committed yet, staged or
//     not (BUG-547), so a run before the commit catches a move too. History alone is not enough
//     at the moment it matters: BUG-545 moved web/shared/sw.js, the lane ran this test before
//     committing and it passed, because the move was not in history yet; CI skips this check
//     (its checkout is shallow), so main went red only on the next full run, after the push.
//  2. The check catches what it is for: with a removal taken out of the script it names exactly
//     the file that would stay live. And it counts a removal in a scratch repo however it was
//     made: a committed deletion, a staged rename out of the folder, a staged deletion, a file
//     deleted or renamed and not staged; a file put back is not counted.
//  3. The data step publishes git's list of tracked JSON and CSV (the CSVs since 2026-12-08, for
//     the Library's catalog of things; since 2026-12-09 only the CSVs a page reads), not a
//     wildcard over data/, and refuses a folder that is not a git checkout.
//  4. No removal names a file the website still ships. The removals run before the copy, so such
//     a file survives only by being copied back. Red, 2026-10-20, on the script as v0.1526.1
//     shipped it: "these files are shipped AND removed: + 'pages/shared-files-upload.js'" (the
//     old Shared Files page's upload script, which files.html still loads; listed by mistake).
//
// HOS_SYNC_SCRIPT points the checks at another copy of the script (used to see them red).
//
// Red first, 2026-10-20, run against the script as it was before the fix (523de7fe2):
//   HOS_SYNC_SCRIPT=<that copy> node --test scripts/tests/web-root-retired.test.js
//   1. "these retired files would stay live": agents.html, ai-usage.html, audit.html,
//      dashboard.html, data.html, landing.html, media.html, pages/media-add.js, ... ,
//      pages/tools-app.js, projects.html, shared-files.html, shared/media.css, tools.html
//   3. "the data step publishes a wildcard over data/": the old rsync --include='*.json' line.
//
// Red first for BUG-547, 2026-12-18, in a scratch checkout of 995d169a4 (before BUG-545's move)
// with `git mv web/shared/sw.js web/sw.js` staged and not committed: the test as it was passed
// (the miss the lane's run made); this one failed, naming shared/sw.js as a file that would stay
// live. With 10d6c59f7's `rm -f "$DST/shared/sw.js"` line added to the script it passed.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { execFileSync } = require('child_process');

const REPO = path.resolve(__dirname, '..', '..');
const SCRIPT = process.env.HOS_SYNC_SCRIPT || path.join(REPO, 'scripts', 'sync-web-root.sh');

function gitIn(dir, args) {
  return execFileSync('git', ['-C', dir, ...args], { encoding: 'utf8', maxBuffer: 64 << 20 });
}
const git = (args) => gitIn(REPO, args);

// A shallow checkout (CI's default) has no history to read, so check 1 would pass on nothing.
function shallow() {
  return git(['rev-parse', '--is-shallow-repository']).trim() === 'true';
}

const WATCHED = ['web/pages/', 'web/shared/'];

// The old path of each top-level page, page script or shared file a --name-status listing shows
// deleted or renamed away, that is not in the checkout at `dir` now (a file put back is not gone).
function goneIn(dir, listing, gone) {
  for (const line of listing.split('\n')) {
    const parts = line.trim().split('\t');
    if (parts.length < 2) continue;
    const old = parts[1]; // "D\tpath" or "R100\told\tnew": the old path either way
    if (!/^web\/(pages|shared)\/[^/]+\.(html|js|css)$/.test(old)) continue;
    if (fs.existsSync(path.join(dir, old))) continue;
    gone.add(old);
  }
}

// Every page, page script or shared file that left web/pages/ or web/shared/ and is not back:
// what git history shows, and what is deleted or renamed away and not committed yet (BUG-547).
// `git diff HEAD` sets the working tree, the index's new files included, against the last commit:
// the deletions and renames `git status` lists, staged or not (a `git mv`, a `git rm`, a plain
// delete or rename), all show. Without that half, a run before the commit misses the move.
function retiredFiles(dir = REPO) {
  const gone = new Set();
  goneIn(dir, gitIn(dir, ['log', '--diff-filter=DR', '--name-status', '--format=', '--', ...WATCHED]), gone);
  goneIn(dir, gitIn(dir, ['diff', 'HEAD', '--name-status', '--diff-filter=DR', '--', ...WATCHED]), gone);
  return [...gone].sort();
}

// Where the deploy put a file: pages' HTML flattened to the root, their scripts under pages/,
// shared files under shared/ (scripts/sync-web-root.sh).
function servedAt(repoPath) {
  const base = path.basename(repoPath);
  if (repoPath.startsWith('web/pages/')) return base.endsWith('.html') ? base : 'pages/' + base;
  return 'shared/' + base;
}

// The web-root paths the script removes: the `for old in a b c; do rm -f "$DST/${old}.html"`
// loops, and every "$DST/x" or "$DST"/x on an `rm -f` line (a * matches within one folder).
function removals(text) {
  const pats = [];
  const loopRe = /for old in ([^;]+); do\s*\n\s*rm -f "\$DST\/\$\{old\}(\.[a-z]+)"/g;
  let m;
  while ((m = loopRe.exec(text))) {
    for (const name of m[1].trim().split(/\s+/)) if (name !== '\\') pats.push(name + m[2]);
  }
  for (const line of text.split('\n')) {
    if (!/^\s*rm -f /.test(line)) continue;
    const tokRe = /"\$DST(?:\/([^"]+)"|"\/(\S+))/g;
    let t;
    while ((t = tokRe.exec(line))) {
      const rel = t[1] || t[2];
      if (rel && !rel.includes('${')) pats.push(rel);
    }
  }
  return pats;
}

function covered(rel, pats) {
  return pats.some((p) => {
    const re = '^' + p.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '[^/]*') + '$';
    return new RegExp(re).test(rel);
  });
}

function stillLive(text, files) {
  const pats = removals(text);
  return files.map(servedAt).filter((rel) => !covered(rel, pats)).sort();
}

// True when the data step copies a wildcard over the server's data/ folder.
function publishesWildcard(text) {
  return /rsync[^\n]*(\\\n[^\n]*)*--include='\*\.(?:json|csv)'[^\n]*(\\\n[^\n]*)*"\$SRC\/data\/"/.test(text);
}

const scriptText = () => fs.readFileSync(SCRIPT, 'utf8');

test('every page and page file ever removed from web/ is removed from the live site by name', (t) => {
  if (shallow()) return t.skip('shallow checkout: no history to read');
  const files = retiredFiles();
  assert.ok(files.length >= 20, `expected the known retirements in history, found ${files.length}`);
  assert.deepStrictEqual(stillLive(scriptText(), files), [], 'these retired files would stay live');
});

// Every file the deploy ships, at the path it puts it (the same rules as servedAt).
function shippedFiles() {
  const out = [];
  for (const [dir, under] of [['web/pages', 'pages'], ['web/shared', 'shared']]) {
    for (const name of fs.readdirSync(path.join(REPO, dir))) {
      if (!/\.(html|js|css)$/.test(name)) continue;
      out.push(servedAt(`${dir}/${name}`));
    }
  }
  return out.sort();
}

// The shipped files a removal line matches. The removals run before the copy, so such a file
// survives the deploy only by being copied back, and goes the day the copy order changes.
function removesShipped(text) {
  const pats = removals(text);
  return shippedFiles().filter((rel) => covered(rel, pats));
}

// BUG-547: a removal counts however it was made, committed or not, staged or not. Built in a scratch
// repo, so the test never touches the real checkout's index or files.
test('a removal not committed yet counts too, staged or not', (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'hos-web-root-retired-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const g = (...args) => gitIn(dir, args);
  const put = (rel) => {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true });
    fs.writeFileSync(path.join(dir, rel), rel + '\n');
  };
  const commit = (msg) => g('-c', 'user.name=test', '-c', 'user.email=test@example.invalid', '-c', 'commit.gpgsign=false', 'commit', '-q', '-m', msg);
  g('init', '-q');
  g('config', 'core.autocrlf', 'false');                   // the files as written, and no warnings
  for (const rel of ['web/pages/old.html', 'web/pages/staged-gone.html', 'web/pages/plain-gone-app.js',
                     'web/pages/plain-renamed.css', 'web/shared/moved.js', 'web/shared/back.js', 'web/shared/kept.js']) put(rel);
  g('add', '.');
  commit('start');
  g('rm', '-q', 'web/pages/old.html');
  commit('a page retired');                                  // committed: history has it
  g('mv', 'web/shared/moved.js', 'web/moved.js');            // BUG-545's shape: a staged move out of the folder
  g('rm', '-q', 'web/pages/staged-gone.html');               // a staged deletion
  fs.rmSync(path.join(dir, 'web/pages/plain-gone-app.js'));  // deleted, not staged
  fs.renameSync(path.join(dir, 'web/pages/plain-renamed.css'), path.join(dir, 'web/pages/plain-renamed-2.css')); // renamed, not staged
  g('rm', '-q', 'web/shared/back.js');
  put('web/shared/back.js');                                 // removed and put back: not gone
  const files = retiredFiles(dir);
  assert.deepStrictEqual(files, ['web/pages/old.html', 'web/pages/plain-gone-app.js', 'web/pages/plain-renamed.css',
                                 'web/pages/staged-gone.html', 'web/shared/moved.js']);
  // Where the deploy put them: a script that removes none of them leaves them all live.
  assert.deepStrictEqual(stillLive('', files), ['old.html', 'pages/plain-gone-app.js', 'pages/plain-renamed.css',
                                                'shared/moved.js', 'staged-gone.html']);
});

test('no removal names a file the website still ships', () => {
  assert.deepStrictEqual(removesShipped(scriptText()), [], 'these files are shipped AND removed');
  // A check that cannot fail proves nothing: name a shipped page and it must be caught.
  assert.deepStrictEqual(removesShipped(scriptText().replace('for old in tools ', 'for old in tools files ')), ['files.html']);
});

test('the check names the file a missing removal would leave live (a check that cannot fail proves nothing)', () => {
  const text = scriptText();
  const sample = ['web/pages/agents.html', 'web/pages/tools-app.js', 'web/pages/media-panes.js', 'web/shared/media.css'];
  assert.deepStrictEqual(stillLive(text, sample), []);
  const noAgents = text.replace(/(for old in [^;]*)\bagents\b/, '$1');
  assert.deepStrictEqual(stillLive(noAgents, sample), ['agents.html']);
  const noToolsJs = text.replace(/"\$DST\/pages\/tools-app\.js" ?/, '');
  assert.deepStrictEqual(stillLive(noToolsJs, sample), ['pages/tools-app.js']);
  const noMediaGlob = text.replace(/^rm -f "\$DST"\/pages\/media-\*\.js\n/m, '');
  assert.deepStrictEqual(stillLive(noMediaGlob, sample), ['pages/media-panes.js']);
});

test('the deploy publishes only the data JSON and CSV the repo tracks', () => {
  const text = scriptText();
  assert.ok(!publishesWildcard(text), 'the data step publishes a wildcard over data/');
  assert.match(text, /^web_data_files \| rsync -a --from0 --files-from=- "\$SRC\/" "\$DST\/"$/m);
  assert.match(text, /src_git ls-files -z -- 'data\/\*\.json' /);
  assert.match(text, /not a git checkout[^\n]*refusing/);
  // The old line, which this check exists to catch.
  const old = `rsync -a --prune-empty-dirs \\\n  --include='*/' --include='*.json' --exclude='*' \\\n  "$SRC/data/" "$DST/data/"`;
  assert.ok(publishesWildcard(old), 'the wildcard check no longer recognises the old line');
});

// The files the data step publishes, as the script's own web_data_files lists them for this checkout.
function webDataFiles(text) {
  const fn = text.replace(/\r\n/g, '\n').match(/^web_data_files\(\) \{\n[\s\S]*?\n\}\n/m);
  assert.ok(fn, 'the data step does not say which files it publishes (no web_data_files)');
  const src = REPO.replace(/\\/g, '/');
  const body = 'src_git() { git -c safe.directory="$SRC" -C "$SRC" "$@"; }\n' + fn[0] + 'web_data_files\n';
  const out = execFileSync('bash', ['-c', body], { env: Object.assign({}, process.env, { SRC: src }), encoding: 'utf8', maxBuffer: 64 << 20 });
  return out.split('\u0000').filter(Boolean);
}

// EVERY ICON THAT IS A PICTURE IS ON THE SITE (2026-12-28, Life's sunflower ship): the drawn ones are inside icons.js, a
// picture is fetched. Seen red the same day without its line in web_data_files.
test('the data step publishes the icons that are pictures', () => {
  const files = new Set(webDataFiles(scriptText()));
  const js = fs.readFileSync(path.join(REPO, 'web', 'shared', 'icons.js'), 'utf8');
  const asked = [...js.matchAll(/<image href="\/([^"]+)"/g)].map((m) => m[1]);
  assert.ok(asked.length >= 1, 'icons.js shows a picture');
  assert.deepStrictEqual(asked.filter((f) => !files.has(f)), []);
});

// EVERY TRANSLATION A PAGE MAY ASK FOR IS ON THE SITE (2026-12-22). The pages ask for the files listed
// in web/shared/i18n-en.js (`texts` in window.HOS_I18N_LANGUAGES). Only JSON was published, so the
// Library's twelve Chinese documents answered 404 there and worked on every developer's own copy.
test('the data step publishes every translated file the pages ask for', () => {
  const window = {};
  new Function('window', fs.readFileSync(path.join(REPO, 'web', 'shared', 'i18n-en.js'), 'utf8'))(window);
  const files = new Set(webDataFiles(scriptText()));
  const asked = window.HOS_I18N_LANGUAGES.flatMap((l) => (l.texts || []).map((f) => `data/i18n/${l.code}/${f}`));
  assert.ok(asked.some((f) => f.endsWith('.md')) && asked.length > 50, `the pages ask for ${asked.length} translated files`);
  assert.deepStrictEqual(asked.filter((f) => !files.has(f)), []);
});

// Every file under /data/ the website's own code names, and of every folder it names at least one file (the rest of a
// path is often worked out). A page tested on a checkout finds them all, whatever the live site has: on 2026-12-25 the
// Roadmap went out without one of its planets (BUG-772).
// Seen red that day on the list as it was: "the website asks for these, and the live site does not have them:
// data/music/scores/ (web/pages/music-app.js), ... data/gui/pictures/ (web/shared/space.js)".
test('the data step publishes everything under data/ the website asks for by name', () => {
  // The Library's folder goes out whole, by a line of its own.
  assert.match(scriptText(), /^rsync -a --delete "\$SRC\/data\/library\/" /m);
  const files = webDataFiles(scriptText()).concat(fs.readdirSync(path.join(REPO, 'data', 'library')).map((f) => `data/library/${f}`));
  const has = (name) => (name.endsWith('/') ? files.some((f) => f.startsWith(name)) : files.includes(name));
  const asked = new Map();
  for (const f of execFileSync('git', ['ls-files', 'web'], { cwd: REPO, encoding: 'utf8' }).split('\n').filter((f) => /\.(js|css|html)$/.test(f))) {
    if (!fs.existsSync(path.join(REPO, f))) continue;
    for (const m of fs.readFileSync(path.join(REPO, f), 'utf8').matchAll(/["'`(]\/(data\/[A-Za-z0-9_.\/-]+)/g)) if (!asked.has(m[1])) asked.set(m[1], f);
  }
  assert.ok(asked.size > 60 && asked.has('data/roadmap.json') && asked.has('data/gui/pictures/'), `the paths are read (${asked.size})`);
  const missing = [...asked].filter(([name]) => !has(name)).map(([name, f]) => `${name} (${f})`);
  assert.deepStrictEqual(missing, [], `the website asks for these, and the live site does not have them: ${missing.join(', ')}`);
});

// Without them the Theme page's Panels and backgrounds would offer files the site does not have.
test('the data step publishes what may lie behind the pages, each as its list says', () => {
  const files = webDataFiles(scriptText()).filter((f) => f.startsWith('data/gui/backgrounds/')).map((f) => path.posix.basename(f));
  const listed = JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'gui', 'backgrounds', 'index.json'), 'utf8')).files;
  assert.deepStrictEqual(files.filter((f) => f !== 'index.json').sort(), listed.slice().sort());
  assert.ok(listed.length >= 8 && files.includes('index.json'), files.join());
});

// ONLY THE CSVS A PAGE READS (the seam review, 2026-12-09). The CSVs went out by a wildcard over the
// tracked data/*.csv for the Library's catalog of things, which published data/stars.csv (33.9 MB)
// that no page reads. Now: the catalog's two files, every list categories.csv names, and the Profile
// page's skills (web/pages/profile-app.js reads data/skills/skills.csv), with every tracked JSON file.
// Seen red 2026-12-09 against the script as merged: "the data step does not say which files it
// publishes (no web_data_files)" (it published every tracked CSV, stars.csv included).
test('the data step publishes the CSVs the pages read and no other', () => {
  const files = webDataFiles(scriptText());
  for (const want of ['data/things/categories.csv', 'data/things/columns.csv', 'data/plants.csv', 'data/chemistry/elements.csv', 'data/enchantments.csv', 'data/skills/skills.csv', 'data/skills/families.json']) {
    assert.ok(files.includes(want), `${want} is not published (${files.length} files)`);
  }
  for (const not of ['data/stars.csv', 'data/game.csv']) {
    assert.ok(!files.includes(not), `${not} is published, and no page reads it`);
  }
  // Every list the catalog names is published (a new list is one row in categories.csv and nothing else).
  const rows = fs.readFileSync(path.join(REPO, 'data', 'things', 'categories.csv'), 'utf8').split(/\r?\n/).filter((l) => l && !l.startsWith('#')).slice(1);
  assert.ok(rows.length >= 10, `categories.csv rows: ${rows.length}`);
  for (const row of rows) {
    const file = 'data/' + row.split(',')[2];
    assert.ok(files.includes(file), `the catalog's ${file} is not published`);
  }
});
