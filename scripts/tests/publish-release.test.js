// A release is published only once every file it should carry is on it (scripts/publish-release.js,
// 2026-12-04, BUG-460): the draft `just tag --release` makes stays a draft while files are missing,
// and the workflows' upload lists and the script's EXPECTED list are the same files. `gh` is never
// run: the runner the script is given records each call and answers it.
//
// Run:  node --test scripts/tests/publish-release.test.js   (in `just rig-tests`)
//
// Seen red 2026-12-04 against the workflows before: "build-desktop.yml: an upload step without draft:
// true (softprops publishes the draft at its end)", and, against the script with the state check
// taken out, "an asset still uploading counted as there".

'use strict';

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const { publishRelease, expectedAssets, WITHOUT_WAITING } = require(path.join(ROOT, 'scripts', 'publish-release.js'));
const TAG = 'v1.2.3';

/** A fake `gh`: each `release view` answers the next of `views` (the last one repeats). */
function fake(views, editStatus = 0) {
  const calls = [];
  let i = 0;
  const run = (cmd, args) => {
    calls.push([cmd, ...args].join(' '));
    if (cmd !== 'gh') return { status: 127, stdout: '', stderr: 'not allowed' };
    if (args[0] === 'release' && args[1] === 'view') {
      const v = views[Math.min(i++, views.length - 1)];
      if (v === null) return { status: 1, stdout: '', stderr: 'release not found' };
      return { status: 0, stdout: JSON.stringify(v), stderr: '' };
    }
    if (args[0] === 'release' && args[1] === 'edit') return { status: editStatus, stdout: '', stderr: editStatus ? 'HTTP 500' : '' };
    return { status: 1, stdout: '', stderr: 'unexpected gh call' };
  };
  return { run, calls };
}

const asset = (name, state = 'uploaded') => ({ name, state });
const draft = (names, extra = []) => ({ isDraft: true, assets: [...names.map((n) => asset(n)), ...extra] });

function attempt(argv, views, opts = {}) {
  const f = fake(views, opts.editStatus);
  let t = 0;
  const res = publishRelease({ argv: [TAG, '--repo=o/r', ...argv], run: f.run, sleep: (ms) => (t += ms), now: () => t });
  return { ...res, calls: f.calls, out: res.lines.join('\n'), slept: t };
}

const PUBLISH = `gh release edit ${TAG} --draft=false --repo o/r`;

test('a draft carrying every file is published', () => {
  const res = attempt([], [draft(expectedAssets(TAG), [asset('release-manifest.json')])]);
  assert.strictEqual(res.code, 0, res.out);
  assert.ok(res.calls.includes(PUBLISH), res.calls.join(' | '));
});

test('a file missing keeps it a draft, named, and is an error unless --if-complete', () => {
  const some = expectedAssets(TAG).filter((n) => !n.startsWith('HumanityOS-android'));
  let res = attempt([], [draft(some)]);
  assert.strictEqual(res.code, 1, res.out);
  assert.ok(!res.calls.includes(PUBLISH), 'a release with files missing was published');
  assert.match(res.out, /HumanityOS-android-arm64-update\.apk/, 'the missing files are not named');
  res = attempt(['--if-complete'], [draft(some)]);
  assert.strictEqual(res.code, 0, res.out);
  assert.ok(!res.calls.includes(PUBLISH));
});

// THE MAP PACKS (2026-12-09, docs/design/platforms.md S8): the phone app fetches them from the
// release's own assets, so a release is not published until every pack data/maps/packs.json names is
// on it. Seen red 2026-12-09 against publish-release.js before it read the catalog: "f00-320212.hmpack
// is not waited for" (and the workflow check beside it: "a workflow uploads a file
// scripts/publish-release.js does not wait for").
test('a release without a map pack its catalog names stays a draft, the pack named', () => {
  const catalog = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'maps', 'packs.json'), 'utf8')).packs.map((p) => p.file);
  assert.ok(catalog.length >= 2, 'the catalog names the map packs');
  for (const pack of catalog) assert.ok(expectedAssets(TAG).includes(pack), `${pack} is not waited for`);
  const res = attempt([], [draft(expectedAssets(TAG).filter((n) => n !== catalog[0]))]);
  assert.strictEqual(res.code, 1, 'a release without its map pack was published');
  assert.ok(!res.calls.includes(PUBLISH), 'a release without its map pack was published');
  assert.ok(res.out.includes(catalog[0]), `the missing pack is not named: ${res.out}`);
});

test('an asset still uploading counts as missing', () => {
  const names = expectedAssets(TAG);
  // Each computer's first download and everything in one file (2027-01-01).
  for (const label of ['windows-x64', 'linux-x64', 'macos-arm64', 'macos-x64']) {
    for (const end of ['.zip', '-whole.zip', '.tar.gz']) assert.ok(names.includes(`HumanityOS-${label}${end}`), `HumanityOS-${label}${end} is not waited for`);
  }
  const res = attempt([], [draft(names.slice(1), [asset(names[0], 'starter')])]);
  assert.strictEqual(res.code, 1, 'an asset still uploading counted as there');
  assert.ok(!res.calls.includes(PUBLISH));
});

test('with a wait it asks again until the last file arrives, then publishes', () => {
  const some = expectedAssets(TAG).slice(2);
  const res = attempt(['--wait-minutes=5'], [null, draft(some), draft(some), draft(expectedAssets(TAG))]);
  assert.strictEqual(res.code, 0, res.out);
  assert.ok(res.calls.includes(PUBLISH), res.out);
  assert.strictEqual(res.slept, 90000, `asked ${res.slept / 30000 + 1} times`);
  // Never longer than the wait.
  const late = attempt(['--wait-minutes=1'], [draft(some)]);
  assert.strictEqual(late.code, 1);
  assert.ok(late.slept <= 60000 + 30000, `waited ${late.slept} ms for a 1-minute wait`);
});

test('a published release is left as it is, and a failed publish says how to retry', () => {
  let res = attempt([], [{ isDraft: false, assets: [] }]);
  assert.strictEqual(res.code, 0, res.out);
  assert.ok(!res.calls.some((c) => c.includes('release edit')));
  res = attempt([], [draft(expectedAssets(TAG))], { editStatus: 1 });
  assert.strictEqual(res.code, 1);
  assert.match(res.out, /gh release edit v1\.2\.3 --draft=false/);
});

test('a tag that is not vX.Y.Z is refused before gh is asked', () => {
  const res = publishRelease({ argv: ['main'], run: () => assert.fail('gh was run'), log: () => {} });
  assert.strictEqual(res.code, 1);
});

// ---- The workflows ----

const read = (name) => fs.readFileSync(path.join(ROOT, '.github', 'workflows', name), 'utf8').replace(/\r\n/g, '\n');

/** The top-level jobs of a workflow's text: name -> its lines. */
function jobs(text) {
  const out = {};
  let cur = null;
  let inJobs = false;
  for (const line of text.split('\n')) {
    if (/^jobs:\s*$/.test(line)) {
      inJobs = true;
      continue;
    }
    if (!inJobs) continue;
    const m = line.match(/^ {2}([A-Za-z0-9_-]+):\s*$/);
    if (m) {
      cur = m[1];
      out[cur] = [];
    } else if (cur) out[cur].push(line);
  }
  return out;
}

/** The names a job's `files: |` lists upload, its matrix filled in, for release `tag`. */
function uploads(lines, tag) {
  const rows = [];
  for (const l of lines) {
    const label = l.match(/^\s*(?:- \w+: \S+\s*)?label: (\S+)\s*$/) || l.match(/^\s+label: (\S+)\s*$/);
    if (label) rows.push({ label: label[1] });
    const assetName = l.match(/^\s+asset_name: (\S+)\s*$/);
    if (assetName && rows.length) rows[rows.length - 1].asset_name = assetName[1];
  }
  const files = [];
  let indent = -1;
  for (const l of lines) {
    const ind = l.match(/^ */)[0].length;
    if (indent >= 0) {
      if (l.trim() === '' || ind <= indent) indent = -1;
      else {
        files.push(l.trim());
        continue;
      }
    }
    if (/^\s*files: \|\s*$/.test(l)) indent = ind;
  }
  const names = new Set();
  for (const f of files) {
    // A glob (2026-12-09, the map packs: `data/maps/packs/*.hmpack`): softprops uploads every match
    // under its own name, so it stands for the repo's files it matches (one folder, `*` in the name).
    if (f.includes('*')) {
      const dir = path.posix.dirname(f);
      const re = new RegExp('^' + path.posix.basename(f).replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*') + '$');
      for (const n of fs.readdirSync(path.join(ROOT, dir))) if (re.test(n)) names.add(n);
      continue;
    }
    for (const row of rows.length ? rows : [{}]) {
      const name = f
        .replace(/\$\{\{ matrix\.label \}\}/g, row.label)
        .replace(/\$\{\{ matrix\.asset_name \}\}/g, row.asset_name)
        .replace(/\$\{\{ github\.ref_name \}\}/g, tag)
        .replace(/^dist\//, '');
      names.add(name);
    }
  }
  return names;
}

test('the expected files are exactly the ones the tag workflows upload', () => {
  const uploaded = new Set();
  for (const wf of ['build-desktop.yml', 'build-android.yml']) {
    for (const lines of Object.values(jobs(read(wf)))) for (const n of uploads(lines, TAG)) uploaded.add(n);
  }
  const expected = new Set(expectedAssets(TAG));
  const notExpected = [...uploaded].filter((n) => !expected.has(n));
  const notUploaded = [...expected].filter((n) => !uploaded.has(n));
  assert.deepStrictEqual(notExpected, WITHOUT_WAITING, 'a workflow uploads a file scripts/publish-release.js does not wait for');
  assert.deepStrictEqual(notUploaded, [], 'scripts/publish-release.js waits for a file no workflow uploads (the release would never be published)');
});

// softprops/action-gh-release v2.6.2 publishes the tag's draft at the end of a step unless the step
// says `draft: true` (its finalizeRelease, read 2026-12-04), so every upload step must say it.
test('every upload step keeps the draft a draft, and the last steps publish it once it is whole', () => {
  for (const wf of ['build-desktop.yml', 'build-android.yml']) {
    const steps = read(wf).split(/\n\s+- (?=name:|uses:)/).filter((s) => /uses: softprops\/action-gh-release/.test(s));
    assert.ok(steps.length > 0, `${wf} has no upload step`);
    for (const step of steps) {
      assert.match(step, /\n\s+draft: true\n/, `${wf}: an upload step without draft: true (softprops publishes the draft at its end):\n${step}`);
    }
  }
  const desktop = jobs(read('build-desktop.yml'));
  const publish = (desktop.publish || []).join('\n');
  assert.match(publish, /needs: \[build, relay, bundle-data\]/, 'the publish job does not wait for every desktop job');
  assert.match(publish, /node scripts\/publish-release\.js "\$TAG" --wait-minutes=\d+/, 'the publish job does not run publish-release.js with a wait');
  for (const after of ['mirror-to-vps', 'notify']) {
    assert.match((desktop[after] || []).join('\n'), /needs: \[?[^\]\n]*publish/, `${after} runs before the release is published`);
  }
  const android = read('build-android.yml');
  const upload = android.indexOf('dist/HumanityOS-android-arm64-update.apk.sha256');
  const last = android.indexOf('node scripts/publish-release.js "$TAG" --if-complete');
  assert.ok(last > upload && upload > 0, 'build-android.yml does not try to publish after its upload');
});
