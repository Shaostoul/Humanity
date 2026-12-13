// Taking in something given to HumanityOS, run under Node:
//
//   node --test scripts/tests/intake-contribution.test.js      (in `just rig-tests`)
//
// What it proves (scripts/intake-contribution.js, docs/design/contributions.md): a gift saved from
// the app is unpacked for review with its fingerprint and agreement checked; its report lists the
// binaries, the build hooks, the possible secrets and the web addresses; an archive with any entry
// that would land outside its folder (a ".." step, an absolute path, a drive) is not unpacked at
// all and nothing is written outside the intake folder; a link is left out; a file that is not the
// one given, or one with no note beside it, is reported NOT CHECKED and `--accept` refuses it;
// and the log entry `--accept` writes carries only what the giver chose (no key, no name of the
// sender's account), keeping the log file's other keys. Every archive here is built by hand, hostile ones included.
//
// Seen red 2026-12-11: with the ".." guard removed from safeEntryPath, "../evil.txt: stopped for the
// right reason" failed; with the zip reader's link check removed, "a link is left out and listed"
// failed.

'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const zlib = require('zlib');
const I = require('../intake-contribution.js');

function tmp(tag) {
  return fs.mkdtempSync(path.join(os.tmpdir(), `hos-intake-${tag}-`));
}

/** A zip of `entries` [{name, data, mode?, method?}], central directory and all, built by hand. */
function zip(entries) {
  const locals = [];
  const centrals = [];
  let off = 0;
  for (const e of entries) {
    const name = Buffer.from(e.name, 'utf8');
    const data = Buffer.from(e.data || '');
    const method = e.method === undefined ? 8 : e.method;
    const packed = method === 8 ? zlib.deflateRawSync(data) : data;
    const crc = zlib.crc32(data) >>> 0;
    const usize = e.declared === undefined ? data.length : e.declared;
    const lh = Buffer.alloc(30);
    lh.writeUInt32LE(0x04034b50, 0); lh.writeUInt16LE(20, 4); lh.writeUInt16LE(0x800, 6); lh.writeUInt16LE(method, 8);
    lh.writeUInt32LE(crc, 14); lh.writeUInt32LE(packed.length, 18); lh.writeUInt32LE(usize, 22); lh.writeUInt16LE(name.length, 26);
    locals.push(lh, name, packed);
    const ch = Buffer.alloc(46);
    ch.writeUInt32LE(0x02014b50, 0); ch.writeUInt16LE(e.mode ? (3 << 8) | 20 : 20, 4); ch.writeUInt16LE(20, 6); ch.writeUInt16LE(0x800, 8);
    ch.writeUInt16LE(method, 10); ch.writeUInt32LE(crc, 16); ch.writeUInt32LE(packed.length, 20); ch.writeUInt32LE(usize, 24);
    ch.writeUInt16LE(name.length, 28); ch.writeUInt32LE(e.mode ? (e.mode << 16) >>> 0 : 0, 38); ch.writeUInt32LE(off, 42);
    centrals.push(ch, name);
    off += 30 + name.length + packed.length;
  }
  const cd = Buffer.concat(centrals);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(entries.length, 8); end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(cd.length, 12); end.writeUInt32LE(off, 16);
  return Buffer.concat([...locals, cd, end]);
}

/** A tar of `entries` [{name, data, type?}]. */
function tar(entries) {
  const blocks = [];
  for (const e of entries) {
    const data = Buffer.from(e.data || '');
    const h = Buffer.alloc(512);
    h.write(e.name, 0, 100, 'utf8');
    h.write('0000644\0', 100); h.write('0000000\0', 108); h.write('0000000\0', 116);
    h.write(data.length.toString(8).padStart(11, '0') + '\0', 124);
    h.write('00000000000\0', 136);
    h.write(e.type || '0', 156);
    h.write('ustar\0', 257); h.write('00', 263);
    h.write('        ', 148);
    let sum = 0; for (const b of h) sum += b;
    h.write(sum.toString(8).padStart(6, '0') + '\0 ', 148);
    blocks.push(h, data, Buffer.alloc((512 - (data.length % 512)) % 512));
  }
  blocks.push(Buffer.alloc(1024));
  return Buffer.concat(blocks);
}

/** Save `bytes` as `name` in `dir` with its gift note beside it, as the app's Save writes it. */
function saved(dir, name, bytes, over = {}) {
  const file = path.join(dir, name);
  fs.writeFileSync(file, bytes);
  const note = {
    kind: 'humanityos-given', v: 1, file: name, size: bytes.length,
    given: { agreed: 'give-v1', title: 'Live backgrounds', about: 'Aquarium and ISS streams as the desktop background.', name: 'Big brother', blake3: I.blake3Hex(bytes), ...over },
    from: { key: 'ab'.repeat(32), name: 'Brother' },
    sent_ms: Date.UTC(2026, 11, 11),
  };
  fs.writeFileSync(file + '.given.json', JSON.stringify(note));
  return file;
}

/** Every file under `dir`, relative, forward slashes. */
function tree(dir) {
  const out = [];
  const walk = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, e.name); if (e.isDirectory()) walk(p); else out.push(path.relative(dir, p).replace(/\\/g, '/')); } };
  if (fs.existsSync(dir)) walk(dir);
  return out.sort();
}

test('a gift from the app is unpacked, checked and surveyed, and nothing is run', () => {
  const where = tmp('good');
  const root = path.join(where, 'intake');
  const bytes = zip([
    { name: 'live-bg/src/main.rs', data: 'fn main() { let url = "https://www.youtube.com/watch?v=abc"; }\n' },
    { name: 'live-bg/package.json', data: JSON.stringify({ scripts: { postinstall: 'node fetch-binaries.js' }, dependencies: { electron: '^30.0.0' } }) },
    { name: 'live-bg/bin/helper.exe', data: 'MZ\0\0', method: 0 },
    { name: 'live-bg/config.ini', data: 'api_key = "AbCdEfGhIjKlMnOpQrStUv"\n' },
    { name: 'live-bg/LICENSE', data: 'MIT License\n' },
    { name: 'live-bg/', data: '' },
  ]);
  const file = saved(where, 'live-bg.zip', bytes);
  const { dir, record, found } = I.intake(file, { intakeRoot: root });
  assert.ok(record.verified, `the gift checks: ${record.problems}`);
  assert.strictEqual(record.files, 5);
  assert.deepStrictEqual(tree(path.join(dir, 'unpacked')), ['live-bg/LICENSE', 'live-bg/bin/helper.exe', 'live-bg/config.ini', 'live-bg/package.json', 'live-bg/src/main.rs']);
  assert.strictEqual(fs.readFileSync(path.join(dir, 'unpacked', 'live-bg', 'src', 'main.rs'), 'utf8').startsWith('fn main()'), true, 'unpacked byte for byte');
  assert.ok(found.binaries.some((b) => b.endsWith('helper.exe')), 'the program is listed');
  assert.ok(found.hooks.some((h) => h.includes('postinstall')), 'the install hook is listed');
  assert.ok(found.secrets.some((s) => s.startsWith('live-bg/config.ini:1')), 'the key is listed');
  assert.ok(found.hosts.has('www.youtube.com'), 'the web address is listed');
  assert.ok(found.dependencies.some((d) => d.includes('electron')), 'the dependency is listed');
  const md = fs.readFileSync(path.join(dir, 'INTAKE.md'), 'utf8');
  for (const must of ['Live backgrounds', 'Big brother', 'give-v1', 'CHECKED', 'helper.exe', 'postinstall', 'www.youtube.com', 'Nothing in this folder has been run', 'Contributed-by: Big brother']) {
    assert.ok(md.includes(must), `INTAKE.md says ${must}`);
  }
  assert.ok(fs.existsSync(path.join(dir, 'original', 'live-bg.zip')) && fs.existsSync(path.join(dir, 'original', 'live-bg.zip.given.json')), 'the original and its note are kept');
  assert.deepStrictEqual(fs.readdirSync(where).sort(), ['intake', 'live-bg.zip', 'live-bg.zip.given.json'], 'nothing is written beside the file');
});

test('an archive with an entry that would land outside its folder is not unpacked at all', () => {
  // Each with the reason it must be stopped for, so every guard is held on its own (".." also ends
  // in a dot, which the trailing-dot rule would catch: without the reason the ".." guard could go
  // unnoticed; seen 2026-12-11, the test stayed green with the ".." guard removed until this).
  const cases = [['../evil.txt', /step out of its folder/], ['a/../../evil.txt', /step out of its folder/], ['/etc/evil', /absolute/], ['C:/Windows/evil.txt', /absolute/], ['C:evil.txt', /absolute/],
    ['..\\evil.txt', /step out of its folder/], ['ok/NUL.txt', /reserves/], ['trailing./x', /space or dot/], ['a\u0001b', /character/]];
  for (const [evil, why] of cases) {
    const where = tmp('slip');
    const root = path.join(where, 'intake');
    const file = saved(where, 'x.zip', zip([{ name: 'fine.txt', data: 'fine' }, { name: evil, data: 'gotcha' }]));
    const { dir, planned } = I.intake(file, { intakeRoot: root });
    assert.ok(planned.stop, `${evil}: stopped`);
    assert.match(planned.stop, why, `${evil}: stopped for the right reason`);
    assert.deepStrictEqual(tree(path.join(dir, 'unpacked')), [], `${evil}: nothing unpacked, the fine file neither`);
    assert.ok(!fs.existsSync(path.join(where, 'evil.txt')) && !fs.existsSync(path.join(root, 'evil.txt')), `${evil}: nothing outside`);
    assert.ok(fs.readFileSync(path.join(dir, 'INTAKE.md'), 'utf8').includes('Not unpacked'), `${evil}: the report says so`);
  }
});

test('a link is left out and listed, and the rest is unpacked', () => {
  const where = tmp('link');
  const file = saved(where, 'x.zip', zip([{ name: 'a.txt', data: 'a' }, { name: 'sneaky', data: '/etc/passwd', mode: 0o120777 }]));
  const { dir, planned } = I.intake(file, { intakeRoot: path.join(where, 'intake') });
  assert.strictEqual(planned.stop, null);
  assert.deepStrictEqual(tree(path.join(dir, 'unpacked')), ['a.txt']);
  assert.ok(planned.refused.some((r) => r.name === 'sneaky' && /link/.test(r.why)));
});

test('an archive over the caps is not unpacked (its directory is believed before anything is inflated)', () => {
  const where = tmp('bomb');
  const file = saved(where, 'x.zip', zip([{ name: 'big.bin', data: 'x', declared: I.CAPS.fileBytes + 1 }]));
  const { dir, planned } = I.intake(file, { intakeRoot: path.join(where, 'intake') });
  assert.ok(planned.stop && /cap/.test(planned.stop), planned.stop);
  assert.deepStrictEqual(tree(path.join(dir, 'unpacked')), []);
});

test('a file that is not the one given, or with no note, is NOT CHECKED and cannot be logged', () => {
  const where = tmp('tamper');
  const logPath = path.join(where, 'contributions.json');
  fs.writeFileSync(logPath, JSON.stringify({ _comment: 'test', contributions: [] }));
  const file = saved(where, 'x.zip', zip([{ name: 'a.txt', data: 'given' }]));
  fs.writeFileSync(file, zip([{ name: 'a.txt', data: 'swapped' }])); // the note now names other bytes
  const a = I.intake(file, { intakeRoot: path.join(where, 'intake') });
  assert.strictEqual(a.record.verified, false);
  assert.ok(a.record.problems.some((p) => /not the file that was given/.test(p)), a.record.problems.join('; '));
  assert.ok(fs.readFileSync(path.join(a.dir, 'INTAKE.md'), 'utf8').includes('NOT CHECKED'));
  assert.throws(() => I.accept(a.dir, { commits: ['abc1234'], logPath }), /Give something you made/);
  const bare = path.join(where, 'bare.zip');
  fs.writeFileSync(bare, zip([{ name: 'a.txt', data: 'x' }]));
  const b = I.intake(bare, { intakeRoot: path.join(where, 'intake') });
  assert.strictEqual(b.record.verified, false);
  assert.ok(b.record.problems.some((p) => /no note beside the file/.test(p)));
  assert.throws(() => I.accept(b.dir, { commits: ['abc1234'], logPath }));
  assert.deepStrictEqual(JSON.parse(fs.readFileSync(logPath, 'utf8')).contributions, [], 'nothing logged');
});

test('accepting logs only what the contributor chose, once', () => {
  const where = tmp('accept');
  const logPath = path.join(where, 'contributions.json');
  fs.writeFileSync(logPath, JSON.stringify({ _comment: 'test', send_to: [{ name: 'Receiver', key: 'cd'.repeat(8) }], leave_out: { private: ['.env'] }, contributions: [] }));
  const file = saved(where, 'x.zip', zip([{ name: 'a.txt', data: 'a' }]));
  const { dir, record } = I.intake(file, { intakeRoot: path.join(where, 'intake') });
  assert.throws(() => I.accept(dir, { commits: [], logPath }), /commits/);
  const e = I.accept(dir, { commits: ['abc1234'], release: 'v0.2000.0', logPath, takenIn: '2026-12-12' });
  assert.deepStrictEqual(e, { id: record.id, title: 'Live backgrounds', name: 'Big brother', via: 'app', agreed: 'give-v1', blake3: record.blake3, received: '2026-12-11', taken_in: '2026-12-12', landed_in: ['abc1234'], release: 'v0.2000.0' });
  const text = fs.readFileSync(logPath, 'utf8');
  const kept = JSON.parse(text);
  assert.deepStrictEqual([kept.send_to, kept.leave_out], [[{ name: 'Receiver', key: 'cd'.repeat(8) }], { private: ['.env'] }], 'the receivers and the leave-out names survive a write');
  assert.ok(!text.includes('ab'.repeat(32)) && !text.includes('Brother"') && !text.includes('Aquarium'), 'no key, no account name, no message in the public log');
  assert.throws(() => I.accept(dir, { commits: ['abc1234'], logPath }), /already in the log/);
  const unnamed = saved(where, 'y.zip', zip([{ name: 'b.txt', data: 'b' }]), { name: '', title: 'Second thing' });
  const u = I.intake(unnamed, { intakeRoot: path.join(where, 'intake') });
  assert.strictEqual(I.accept(u.dir, { commits: ['def5678'], logPath }).name, '', 'asked not to be named: no name');
  const pr = I.acceptPr({ title: 'A fix', name: 'Ada', commits: ['0123abc'], logPath, takenIn: '2026-12-12' });
  assert.deepStrictEqual([pr.via, pr.name, pr.agreed], ['github', 'Ada', 'inbound=outbound']);
});

test('tar and tar.gz are read the same way, a ".." in one stopping it too', () => {
  const where = tmp('tar');
  const good = saved(where, 'x.tar.gz', zlib.gzipSync(tar([{ name: 'p/a.rs', data: 'fn a() {}' }, { name: 'p/', type: '5' }])));
  const g = I.intake(good, { intakeRoot: path.join(where, 'intake') });
  assert.ok(g.record.verified && g.planned.stop === null);
  assert.deepStrictEqual(tree(path.join(g.dir, 'unpacked')), ['p/a.rs']);
  const bad = saved(where, 'y.tar', tar([{ name: 'ok.txt', data: 'ok' }, { name: '../../evil.txt', data: 'x' }]));
  const b = I.intake(bad, { intakeRoot: path.join(where, 'intake') });
  assert.ok(b.planned.stop);
  assert.deepStrictEqual(tree(path.join(b.dir, 'unpacked')), []);
  const linked = saved(where, 'z.tar', tar([{ name: 'ok.txt', data: 'ok' }, { name: 'l', type: '2', data: '' }]));
  const l = I.intake(linked, { intakeRoot: path.join(where, 'intake') });
  assert.deepStrictEqual(tree(path.join(l.dir, 'unpacked')), ['ok.txt']);
});

test('a single file that is not an archive is taken in as itself', () => {
  const where = tmp('single');
  const file = saved(where, 'wallpaper.py', Buffer.from('print("hi")\n'));
  const { dir, record } = I.intake(file, { intakeRoot: path.join(where, 'intake') });
  assert.ok(record.verified);
  assert.deepStrictEqual(tree(path.join(dir, 'unpacked')), ['wallpaper.py']);
});
