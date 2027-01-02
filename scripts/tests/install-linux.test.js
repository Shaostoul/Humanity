// scripts/install-linux.sh, the one-line Linux setup of the beginner guide (2026-12-16): its pieces
// one by one, and the one line kept identical everywhere a person can copy it from.
//
// The whole run, on a fresh Ubuntu 24.04, is CI's: .github/workflows/install-linux.yml. These tests
// are the fast half, on any computer with bash (Git Bash on Windows): the script is SOURCED, which
// runs nothing (its last line starts main only when it is executed), and each function is called on
// its own.
//
// Run: node --test scripts/tests/install-linux.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { spawnSync } = require('child_process');

const ROOT = path.join(__dirname, '..', '..');
const SCRIPT = path.join(ROOT, 'scripts', 'install-linux.sh');
const read = (p) => fs.readFileSync(path.join(ROOT, p), 'utf8');
// Forward slashes: bash on Windows takes C:/... but not C:\... inside a command string.
const SCRIPT_POSIX = SCRIPT.replace(/\\/g, '/');

/** Source the script in bash and run `body` after it; stdout, stderr and the exit code. */
function inScript(body, env = {}) {
  const r = spawnSync('bash', ['-c', `source "${SCRIPT_POSIX}"\n${body}`], {
    encoding: 'utf8',
    env: Object.assign({}, process.env, env),
  });
  return { out: r.stdout, err: r.stderr, code: r.status };
}

// The real list's shape (scripts/vps/regen-releases-manifest: newest tag first, one url per file),
// with the newest release still uploading: its Linux archive is not there yet.
const MANIFEST = JSON.stringify({
  generated: '2026-12-16T00:00:00+00:00',
  base_url: 'https://united-humanity.us/releases',
  releases: [
    { tag: 'v0.1590.0', assets: [
      { name: 'HumanityOS-android-arm64.apk', size: 1, url: 'https://united-humanity.us/releases/v0.1590.0/HumanityOS-android-arm64.apk' },
      { name: 'HumanityOS-relay-linux-x64', size: 1, url: 'https://united-humanity.us/releases/v0.1590.0/HumanityOS-relay-linux-x64' },
    ] },
    { tag: 'v0.1589.10', assets: [
      { name: 'HumanityOS-linux-x64', size: 1, url: 'https://united-humanity.us/releases/v0.1589.10/HumanityOS-linux-x64' },
      { name: 'HumanityOS-linux-x64.tar.gz', size: 1, url: 'https://united-humanity.us/releases/v0.1589.10/HumanityOS-linux-x64.tar.gz' },
      { name: 'HumanityOS-linux-x64.zip', size: 1, url: 'https://united-humanity.us/releases/v0.1589.10/HumanityOS-linux-x64.zip' },
    ] },
    { tag: 'v0.1589.9', assets: [
      { name: 'HumanityOS-linux-x64.tar.gz', size: 1, url: 'https://united-humanity.us/releases/v0.1589.9/HumanityOS-linux-x64.tar.gz' },
    ] },
  ],
}, null, 1);

test('the script parses, and is stored with Linux line endings', () => {
  const r = spawnSync('bash', ['-n', SCRIPT_POSIX], { encoding: 'utf8' });
  assert.strictEqual(r.status, 0, r.stderr);
  assert.ok(!fs.readFileSync(SCRIPT, 'utf8').includes('\r'), 'a carriage return breaks bash on Linux ("bad interpreter")');
});

test('the newest release WITH a Linux archive is the one installed', () => {
  const file = path.join(require('../lib/scratch.js').dir(), `hum_install_linux_${process.pid}.json`);
  fs.writeFileSync(file, MANIFEST);
  try {
    const r = inScript(`latest_linux_url < "${file.replace(/\\/g, '/')}"`);
    assert.strictEqual(r.out.trim(), 'https://united-humanity.us/releases/v0.1589.10/HumanityOS-linux-x64.tar.gz', r.err);
    const t = inScript('release_tag_of https://united-humanity.us/releases/v0.1589.10/HumanityOS-linux-x64.tar.gz');
    assert.strictEqual(t.out.trim(), 'v0.1589.10');
    const none = inScript('printf "%s" "{\\"releases\\": []}" | latest_linux_url; echo "[$?]"');
    assert.strictEqual(none.out.trim(), '[0]', 'an empty list gives no address and no failure (install_game then says so)');
  } finally {
    fs.rmSync(file, { force: true });
  }
});

// The size a person reads is the newest release's own (2027-01-01): a release from before carries the whole game in this
// file, a later one a small first download, and a release with its world apart also has everything in one zip.
test('what it says of the download is true of the release it brings, with the world in it or apart', () => {
  const at = 'https://united-humanity.us/releases/v9.9.9/', asset = (name, size) => ({ name, size, url: at + name });
  const list = (...assets) => JSON.stringify({ releases: [{ tag: 'v9.9.9', assets }] }, null, 1);
  const words = (l) => { const r = spawnSync('bash', ['-c', `source "${SCRIPT_POSIX}"; download_words ${at}HumanityOS-linux-x64.tar.gz`], { encoding: 'utf8', input: l }); assert.strictEqual(r.status, 0, r.stderr); return r.stdout; };
  const all = asset('HumanityOS-linux-x64.tar.gz', 778690385), small = asset('HumanityOS-linux-x64.tar.gz', 164898228), program = asset('HumanityOS-linux-x64', 239995544);
  assert.strictEqual(words(list(program, all, asset('HumanityOS-linux-x64.zip', 766534480))), '779 MB');
  assert.strictEqual(words(list(program, small, asset('HumanityOS-linux-x64-whole.zip', 783761880))), "165 MB; the game's world comes by itself once it runs");
  assert.strictEqual(words('{}'), 'a large file', 'a list that gives no size stops nothing');
});

test('version_ge compares C library versions number by number', () => {
  const cases = [['2.39', '2.35', true], ['2.35', '2.35', true], ['2.31', '2.35', false],
    ['2.4', '2.35', false], ['3.0', '2.35', true], ['2.35.1', '2.35', true]];
  for (const [a, b, want] of cases) {
    const r = inScript(`if version_ge ${a} ${b}; then echo yes; else echo no; fi`);
    assert.strictEqual(r.out.trim(), want ? 'yes' : 'no', `${a} >= ${b}`);
  }
});

test('the menu entry starts the program, quoted, and names the icon only when there is one', () => {
  const r = inScript('desktop_entry "/home/a b/Games/HumanityOS/HumanityOS-linux-x64" "/home/a b/Games/HumanityOS" humanityos');
  for (const line of ['[Desktop Entry]', 'Type=Application', 'Name=HumanityOS',
    'Exec="/home/a b/Games/HumanityOS/HumanityOS-linux-x64"', 'Path=/home/a b/Games/HumanityOS',
    'Icon=humanityos', 'Terminal=false']) {
    assert.ok(r.out.split('\n').includes(line), `${line} missing from:\n${r.out}`);
  }
  assert.match(r.out, /^Categories=.*\bGame;/m);
  const bare = inScript('desktop_entry /x/HumanityOS-linux-x64 /x ""');
  assert.ok(!/^Icon=/m.test(bare.out), 'no Icon line without an icon');
});

test('the program is found by the name the release gives it', () => {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum_install_linux_'));
  const d = dir.replace(/\\/g, '/');
  try {
    assert.strictEqual(inScript(`game_program "${d}"`).out.trim(), '', 'an empty folder has no program');
    fs.writeFileSync(path.join(dir, 'HumanityOS'), '');
    assert.strictEqual(inScript(`game_program "${d}"`).out.trim(), `${d}/HumanityOS`);
    fs.writeFileSync(path.join(dir, 'HumanityOS-linux-x64'), '');
    assert.strictEqual(inScript(`game_program "${d}"`).out.trim(), `${d}/HumanityOS-linux-x64`,
      'the release names it HumanityOS-linux-x64 (build-desktop.yml asset_name)');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the options: --help lists them, an unknown one is refused', () => {
  const help = spawnSync('bash', [SCRIPT_POSIX, '--help'], { encoding: 'utf8' });
  assert.strictEqual(help.status, 0);
  for (const o of ['--play', '--develop', '--dev-box', '--check', '--uninstall', '--yes']) {
    assert.ok(help.stdout.includes(o), `--help does not mention ${o}`);
  }
  const bad = spawnSync('bash', [SCRIPT_POSIX, '--plya'], { encoding: 'utf8' });
  assert.strictEqual(bad.status, 2);
  assert.match(bad.stderr, /Unknown option: --plya/);
});

test('--check only looks: on Linux it says what the computer has, elsewhere it stops', () => {
  const home = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hum_install_linux_home_'));
  try {
    const r = spawnSync('bash', [SCRIPT_POSIX, '--check'], { encoding: 'utf8', env: Object.assign({}, process.env, { HOME: home }) });
    if (process.platform === 'linux') {
      assert.strictEqual(r.status, 0, r.stderr);
      assert.match(r.stdout, /What this computer has/);
      assert.ok(!fs.existsSync(path.join(home, 'Games')), '--check installed something');
    } else {
      assert.strictEqual(r.status, 1);
      assert.match(r.stderr, /This script is for Linux/);
    }
  } finally {
    fs.rmSync(home, { recursive: true, force: true });
  }
});

// The one line a person copies, the same everywhere they can copy it from: the script's own header,
// the guide, and the website's download page (its words, data/i18n/en.json). A drifted copy would
// send someone to a file that is not there.
test('the one line is identical in the script, the guide and the download page', () => {
  const line = read('scripts/install-linux.sh').match(/^#   (wget -qO install-linux\.sh \S+ && bash install-linux\.sh)$/m);
  assert.ok(line, 'the script header has no one-line form');
  const one = line[1];
  assert.ok(read('docs/user/install-linux.md').includes(one), 'docs/user/install-linux.md lacks the one line');
  const en = JSON.parse(read('data/i18n/en.json'));
  assert.strictEqual(en.download && en.download.linux_one_line, one, 'data/i18n/en.json download.linux_one_line differs');
  assert.ok(read('web/pages/download.html').includes('data-i18n="download.linux_one_line"'), 'the download page does not show the one line');
});

test('the website serves the script at the address the one line names', () => {
  const sync = read('scripts/sync-web-root.sh');
  assert.match(sync, /cp "\$SRC\/scripts\/install-linux\.sh" "\$DST\/install-linux\.sh"/,
    'scripts/sync-web-root.sh does not copy the script to the web root');
});

// GitHub issue 11 (2026-12-16): the dev-box ending told the person to look for "Open HumanityOS when
// I sign in", a switch renamed on 2026-12-15. It now names the app's own words by key, read from
// data/i18n/en.json in the code it just downloaded, so the two cannot drift apart again. Seen red
// 2026-12-17 with the old literal line put back: "the dev-box ending names a literal setting".
test('the dev-box ending names the sign-in setting in the app\'s own words', () => {
  const en = JSON.parse(read('data/i18n/en.json'));
  const repo = ROOT.replace(/\\/g, '/');
  const words = (key) => inScript(`app_words ${key}`, { HUMANITY_REPO_DIR: repo }).out;
  assert.strictEqual(words('settings.start_at_sign_in'), en.settings.start_at_sign_in);
  assert.strictEqual(words('settings.start_at_sign_in_open'), en.settings.start_at_sign_in_open);
  assert.strictEqual(words('chat.rows.group_empty').includes('[['), false, 'a glossary mark becomes plain words');
  assert.match(words('chat.rows.group_empty'), /end-to-end encrypted/, 'the shown words of [[words|term]] are kept');
  assert.strictEqual(words('no.such_key'), 'no.such_key', 'a key with no words says the key');
  const script = read('scripts/install-linux.sh');
  const line = script.split('\n').find((l) => l.includes('To open HumanityOS when you sign in'));
  assert.ok(line, 'the dev-box ending still says how to open HumanityOS at sign-in');
  assert.ok(!/'Open HumanityOS when I sign in'/.test(line), 'the dev-box ending names a literal setting');
  for (const key of line.match(/app_words ([a-z_.]+)/g).map((m) => m.split(' ')[1])) {
    const v = key.split('.').reduce((o, k) => o && o[k], en);
    assert.strictEqual(typeof v, 'string', `${key} names no words in data/i18n/en.json`);
  }
});
