#!/usr/bin/env node
/**
 * first-program-check.js: every way a start of HumanityOS can go on Windows, with the real small program
 * (crates/humanity-first) and real files. Each question's window is found, read, photographed and answered as a person
 * would. The big part is a stand-in of a few hundred KB (crates/humanity-first/src/stand_in.rs) that starts, stops
 * and crashes as it is told, so it all takes about a minute; every installed copy starts with this program, so the
 * release build runs it before anything is published (.github/workflows/build-desktop.yml).
 *
 *   cargo build --release -p humanity-first --features program --bin HumanityFirst
 *   cargo rustc --release -p humanity-first --lib --crate-type cdylib --features stand-in
 *   node scripts/first-program-check.js [--small <exe>] [--standin <dll>] [--shots <folder>]
 *
 * IT OPENS WINDOWS, so it runs on GitHub's Windows machine; on a person's own computer only with --here. Everything is
 * in a folder of its own (HUMANITY_DATA_DIR): no installed HumanityOS is touched.
 */
'use strict';

const assert = require('assert');
const { spawn, spawnSync } = require('child_process');
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { join } = require('./join-program.js');
const { listProcesses } = require('./lib/platform.js');
const { changeOver } = require('./lib/two-parts.js');

const ROOT = path.resolve(__dirname, '..');
const WORDS = Object.fromEntries(['en', 'zh'].map((l) => [l, JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', `${l}.json`), 'utf8')).way_back]));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Finds a window by its title, writes its text to the output and its picture to `shot`, and presses `button`. */
const PRESS = `
param([string]$Title, [int]$Button, [string]$Shot, [int]$Wait)
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class W {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w, int id);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr w, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w, out R r);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w, out uint pid);
  [DllImport("kernel32.dll")] public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("shcore.dll")] public static extern int GetProcessDpiAwareness(IntPtr process, out int awareness);
  public struct R { public int L, T, Ri, B; }
}
'@
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$until = (Get-Date).AddSeconds($Wait)
do { $w = [W]::FindWindowW('#32770', $Title); if ($w -eq [IntPtr]::Zero) { Start-Sleep -Milliseconds 100 } } while ($w -eq [IntPtr]::Zero -and (Get-Date) -lt $until)
if ($w -eq [IntPtr]::Zero) { Write-Error "no window named: $Title"; exit 1 }
Start-Sleep -Milliseconds 400
$s = New-Object Text.StringBuilder 4096
[void][W]::GetWindowTextW([W]::GetDlgItem($w, 0xFFFF), $s, 4096)
$r = New-Object W+R; [void][W]::GetWindowRect($w, [ref]$r)
$b = New-Object Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
[Drawing.Graphics]::FromImage($b).CopyFromScreen($r.L, $r.T, 0, 0, $b.Size)
$b.Save($Shot)
# 2: the program draws each screen at its own scale. The game runs in this same process after a No, and could not change
# it any more. (Of the process, not of this window: Windows makes every message box for the main screen's scale.)
$id = [uint32]0; $scaled = -1; [void][W]::GetWindowThreadProcessId($w, [ref]$id)
[void][W]::GetProcessDpiAwareness([W]::OpenProcess(0x1400, $false, $id), [ref]$scaled)
if ($scaled -ne 2) { Write-Error "the program is not made for a scaled screen: $scaled"; exit 1 }
$at = [W]::GetDlgItem($w, $Button)
if ($at -eq [IntPtr]::Zero -and $Button -ne 1) {
  # Not a message box: Windows' window with named buttons, whose words only a screen reader's way in gives.
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  $all = [Windows.Automation.AutomationElement]::FromHandle($w).FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current }
  $said = ($all | Where-Object { $_.AutomationId -eq 'ContentText' } | ForEach-Object { $_.Name }) -join ' '
  $named = $all | Where-Object { $_.AutomationId -eq "CommandButton_$Button" }
  if (-not $named) { Write-Error "no button $Button among: $(($all | ForEach-Object { $_.AutomationId + '=' + $_.Name }) -join '; ')"; exit 1 }
  [Console]::Out.Write($said + [char]10 + ((6, 7 | ForEach-Object { $id = "CommandButton_$_"; '[' + ($all | Where-Object { $_.AutomationId -eq $id } | Select-Object -First 1).Name + ']' }) -join ' '))
  [void][W]::PostMessageW($w, 0x466, [IntPtr]$Button, [IntPtr]::Zero)
  exit 0
}
[Console]::Out.Write($s.ToString())
if ($at -eq [IntPtr]::Zero -and $Button -eq 1) { $at = [W]::GetDlgItem($w, 2) }
if ($at -eq [IntPtr]::Zero) { Write-Error "no button $Button"; exit 1 }
[void][W]::PostMessageW($at, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
`;
const [YES, NO, OK] = [6, 7, 1];

/** One person's computer: an exe, their folder, and what the stand-in is told. */
class Computer {
  constructor(t, name, { language = 'en' } = {}) {
    this.t = t;
    this.name = name;
    this.dir = path.join(t.work, name);
    this.data = path.join(this.dir, 'me');
    this.exe = path.join(this.dir, 'app', 'HumanityOS-windows-x64.exe');
    this.program = path.join(this.data, 'program');
    fs.mkdirSync(path.join(this.data, 'saves'), { recursive: true });
    fs.mkdirSync(path.dirname(this.exe), { recursive: true });
    fs.writeFileSync(path.join(this.data, 'config.json'), JSON.stringify({ language, update_install: 'ByItself', user_name: 'me' }));
    fs.writeFileSync(path.join(this.data, 'saves', 'home.ron'), 'a save');
    // A database as a crash leaves one: what was written last is still in the file beside it.
    fs.writeFileSync(path.join(this.data, 'saves', 'things.db'), 'SQLite format 3\0 and its pages');
    fs.writeFileSync(path.join(this.data, 'saves', 'things.db-wal'), 'what was written last');
  }
  tell(version, what) { fs.writeFileSync(path.join(this.data, `${version}.txt`), what); }
  ran() { try { return fs.readFileSync(path.join(this.data, 'ran.txt'), 'utf8').split(/\r?\n/).filter(Boolean); } catch { return []; } }
  record() { return JSON.parse(fs.readFileSync(path.join(this.program, 'program.json'), 'utf8')); }
  parts() { return fs.readdirSync(this.program).filter((f) => f.endsWith('.dll')).sort(); }
  part(version) { return path.join(this.program, this.parts().find((f) => f.startsWith(`HumanityOS-${version}-`))); }
  env(extra) {
    const { HUMANITY_NO_HANDOFF: _, ...env } = process.env;
    return { ...env, HUMANITY_DATA_DIR: this.data, HUMANITY_NO_FOCUS: '1', ...extra };
  }
  /** Start the exe and wait for its end; `press`: the windows that open meanwhile, in order. */
  async start({ args = [], press = [], env = {} } = {}) {
    const begun = Date.now();
    const child = spawn(this.exe, args, { env: this.env(env), stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '';
    for (const s of [child.stdout, child.stderr]) s.on('data', (d) => { out += d; });
    const ended = new Promise((r) => child.on('exit', (code) => r(code)));
    const said = [];
    for (const [title, button] of press) said.push(await this.t.press(title, button, `${this.name}-${++this.t.shots}`));
    const code = await Promise.race([ended, sleep(60000).then(() => 'still running after a minute')]);
    if (typeof code === 'string') child.kill();
    return { code, out: out.trim(), said, ms: Date.now() - begun };
  }
  /** Wait until the last starts are \`lines\`. */
  async lastRan(...lines) {
    for (let i = 0; i < 100 && this.ran().slice(-lines.length).join('\n') !== lines.join('\n'); i++) await sleep(100);
    assert.deepStrictEqual(this.ran().slice(-lines.length), lines);
  }
  /** What the engine's updater leaves in two parts: a new part beside the old one, and the record. */
  update(version, before, dll = this.t.dll(version)) {
    const sha256 = crypto.createHash('sha256').update(dll).digest('hex');
    const file = `HumanityOS-${version}-${sha256.slice(0, 8)}.dll`;
    fs.writeFileSync(path.join(this.program, file), dll);
    const old = this.record();
    assert.strictEqual(old.version, before);
    fs.writeFileSync(path.join(this.program, 'program.json'), JSON.stringify({ version, before, updates: path.join(this.data, 'updates'), part: { file, size: dll.length, sha256 }, part_before: old.part, taken: old.taken, exe: old.exe }));
  }
}

const CASES = {
  async 'a normal start, and the next'(t) {
    const pc = new Computer(t, 'normal');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    assert.strictEqual((await pc.start({ args: ['--runs-here'] })).out, 'HumanityOS 0.1600.0 runs here');
    assert.ok(!fs.existsSync(path.join(pc.program, 'program.json')), 'a trial run wrote something down');
    const [first, second] = [await pc.start(), await pc.start()];
    assert.deepStrictEqual([first.code, second.code], [0, 0]);
    assert.deepStrictEqual(pc.ran(), ['0.1600.0 started', '0.1600.0 ended', '0.1600.0 started', '0.1600.0 ended']);
    assert.strictEqual(pc.record().ended_well, true);
    const other = await pc.start({ args: ['--open', 'chat'] });
    assert.deepStrictEqual([other.code, pc.ran().pop()], [0, '0.1600.0 --open chat']);
    return `the first start ${first.ms} ms, the next ${second.ms} ms`;
  },

  async 'a version that crashes at its start: the third start asks, and Yes goes back'(t) {
    const pc = new Computer(t, 'crash');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0');
    pc.tell('0.1601.0', 'crash');
    for (const n of [1, 2]) assert.ok((await pc.start()).code !== 0, `start ${n} did not crash`);
    const no = await pc.start({ press: [[WORDS.en.title, NO]] });
    assert.ok(no.code !== 0 && no.said[0].includes('has stopped unexpectedly more than once'), JSON.stringify(no));
    assert.deepStrictEqual(pc.ran().slice(-3), ['0.1601.0 started', '0.1601.0 started', '0.1601.0 started']);
    const yes = await pc.start({ press: [[WORDS.en.title, YES]] });
    assert.strictEqual(yes.code, 0);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
    const copy = path.join(pc.data, 'backups', 'before-going-back-from-0.1601.0');
    assert.ok(yes.said[0].endsWith('[Go back to 0.1600.0] [Keep 0.1601.0]') && !yes.said[0].includes(copy), yes.said[0]);
    assert.strictEqual(fs.readFileSync(path.join(copy, 'saves', 'home.ron'), 'utf8'), 'a save');
    assert.strictEqual(fs.readFileSync(path.join(copy, 'saves', 'things.db-wal'), 'utf8'), 'what was written last');
    assert.ok(fs.existsSync(path.join(copy, 'saves', 'things.db')) && fs.existsSync(path.join(copy, 'config.json')));
    assert.ok(fs.readFileSync(path.join(pc.data, 'updates', 'data-put-back.txt'), 'utf8').includes('0.1601.0'));
    assert.strictEqual((await pc.start()).code, 0);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
  },

  async 'delivered over a program that is one file: that one is kept, and Yes goes back to it'(t) {
    const pc = new Computer(t, 'delivered');
    // Any program that starts and ends will do for the one before.
    fs.copyFileSync(path.join(process.env.SystemRoot, 'System32', 'whoami.exe'), pc.exe);
    const before = fs.readFileSync(pc.exe);
    const file = path.join(pc.dir, 'delivered.exe');
    fs.writeFileSync(file, t.release('0.1601.0'));
    changeOver(pc.exe, file, { version: '0.1601.0', before: '0.1600.0' });
    pc.tell('0.1601.0', 'crash');
    for (const n of [1, 2]) assert.ok((await pc.start()).code !== 0, `start ${n} did not crash`);
    // Built again under the same number and delivered once more: the one to go back to stays.
    const again = Buffer.from(t.dll('0.1601.0'));
    again[again.length - 1] ^= 1;
    fs.writeFileSync(pc.exe, t.release('0.1601.0', again));
    for (const n of [1, 2]) assert.ok((await pc.start()).code !== 0, `start ${n} of the second build did not crash`);
    const { code, said } = await pc.start({ press: [[WORDS.en.title, YES]] });
    assert.ok(code === 0 && said[0].includes('Go back to version 0.1600.0'), `${code} ${said[0]}`);
    assert.ok(fs.readFileSync(pc.exe).equals(before), 'the program before is not back in its place');
  },

  async 'the big part missing, and damaged: Yes goes back'(t) {
    for (const [how, words] of [['missing', WORDS.en.missing], ['damaged', WORDS.en.damaged]]) {
      const pc = new Computer(t, how);
      fs.writeFileSync(pc.exe, t.release('0.1600.0'));
      await pc.start();
      pc.update('0.1601.0', '0.1600.0');
      if (how === 'missing') fs.rmSync(pc.part('0.1601.0'));
      else fs.truncateSync(pc.part('0.1601.0'), 5000);
      const { code, said } = await pc.start({ press: [[WORDS.en.title, YES]] });
      assert.ok(code === 0 && said[0].includes(words) && said[0].endsWith('[Not now]'), `${how}: ${code} ${said[0]}`);
      await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
    }
  },

  async 'a big part Windows cannot load, whole as it is: Yes goes back'(t) {
    const pc = new Computer(t, 'cannot-load');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0', t.dll('0.1601.0').subarray(0, 60000));
    const { code, said } = await pc.start({ press: [[WORDS.en.title, YES]] });
    assert.ok(code === 0 && said[0].includes('Windows could not load its main file'), said[0]);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
  },

  async 'missing or damaged with the same version in the exe: put right without a word'(t) {
    const pc = new Computer(t, 'put-right');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    fs.rmSync(pc.part('0.1600.0'));
    assert.strictEqual((await pc.start()).code, 0);
    fs.truncateSync(pc.part('0.1600.0'), 5000);
    assert.strictEqual((await pc.start()).code, 0);
    fs.rmSync(pc.program, { recursive: true });
    assert.strictEqual((await pc.start()).code, 0);
    assert.strictEqual(pc.ran().filter((l) => l === '0.1600.0 ended').length, 4);
  },

  async 'nothing left to start: it says so and where to download it again'(t) {
    const pc = new Computer(t, 'nothing');
    const whole = t.release('0.1600.0');
    fs.writeFileSync(pc.exe, whole.subarray(0, whole.length - 1000));
    const cut = await pc.start({ press: [[WORDS.en.cannot_start, NO]] });
    assert.ok(cut.code === 1 && cut.said[0].includes('not complete') && cut.said[0].includes('united-humanity.us/download') && cut.said[0].endsWith(`[${WORDS.en.open_page}] [${WORDS.en.close}]`), cut.said[0]);
    const quiet = await pc.start({ args: ['--background'] });
    assert.ok(quiet.code === 1 && quiet.out.includes('not complete'), `the base service at sign-in: ${JSON.stringify(quiet)}`);
    const rig = await pc.start({ env: { HUMANITY_NO_HANDOFF: '1' } });
    assert.strictEqual(rig.code, 1, "a script's boot");
  },

  async 'a folder it cannot write in: it names the folder'(t) {
    const pc = new Computer(t, 'no-folder');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    fs.writeFileSync(pc.program, 'a file stands there');
    const { code, said } = await pc.start({ press: [[WORDS.en.cannot_start, OK]] });
    assert.ok(code === 1 && said[0].includes('could not write its files') && said[0].includes(pc.program), said[0]);
  },

  async 'the questions in Chinese'(t) {
    const pc = new Computer(t, 'chinese', { language: 'zh' });
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0');
    fs.rmSync(pc.part('0.1601.0'));
    const { said } = await pc.start({ press: [[WORDS.zh.title, NO]] });
    assert.ok(said[0].includes(WORDS.zh.missing) && !/\{\{/.test(said[0]) && said[0].endsWith(`[换回 0.1600.0] [${WORDS.zh.not_now}]`), said[0]);
    // Nothing to go back to: the part before is gone, and the exe, which holds that version too, is cut short.
    fs.rmSync(pc.part('0.1600.0'));
    fs.truncateSync(pc.exe, fs.statSync(pc.exe).size - 1000);
    const none = await pc.start({ press: [[WORDS.zh.cannot_start, NO]] });
    assert.ok(none.said[0].includes('重新下载'), none.said[0]);
  },

  async 'a restart into an update: the new version starts once the old one has ended'(t) {
    const pc = new Computer(t, 'restart');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    pc.tell('0.1600.0', 'restart');
    const start = pc.start();
    while (!pc.ran().length) await sleep(50);
    pc.update('0.1601.0', '0.1600.0');
    assert.strictEqual((await start).code, 0);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended', '0.1601.0 started', '0.1601.0 ended');
  },

  async 'the exe moved, renamed and in a folder nobody may write in'(t) {
    const pc = new Computer(t, 'moved');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0');
    const there = path.join(pc.dir, 'another place 你好');
    fs.mkdirSync(there);
    fs.renameSync(pc.exe, path.join(there, 'My HumanityOS.exe'));
    pc.exe = path.join(there, 'My HumanityOS.exe');
    spawnSync('icacls', [there, '/deny', `${os.userInfo().username}:(OI)(CI)(WD,AD,WEA,WA)`]);
    assert.strictEqual((await pc.start()).code, 0);
    await pc.lastRan('0.1601.0 started', '0.1601.0 ended');
    assert.deepStrictEqual(fs.readdirSync(there), ['My HumanityOS.exe']);
  },

  async 'the guide\'s way: the version before downloaded once more, in a new folder'(t) {
    const pc = new Computer(t, 'again');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0');
    pc.tell('0.1601.0', 'crash');
    assert.ok((await pc.start()).code !== 0);
    const first = pc.exe;
    pc.exe = path.join(pc.dir, 'new folder', 'HumanityOS-windows-x64.exe');
    fs.mkdirSync(path.dirname(pc.exe));
    fs.copyFileSync(first, pc.exe);
    assert.strictEqual((await pc.start()).code, 0);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
    assert.ok(fs.readFileSync(path.join(pc.data, 'updates', 'data-put-back.txt'), 'utf8').includes('0.1601.0'));
    pc.exe = first;
    assert.strictEqual((await pc.start()).code, 0);
    await pc.lastRan('0.1600.0 started', '0.1600.0 ended');
  },

  async 'another start while it runs: no question, and one that still runs counts as no crash'(t) {
    const pc = new Computer(t, 'twice');
    fs.writeFileSync(pc.exe, t.release('0.1600.0'));
    await pc.start();
    pc.update('0.1601.0', '0.1600.0');
    pc.tell('0.1601.0', 'stay');
    const first = spawn(pc.exe, [], { env: pc.env(), stdio: 'ignore' }); // with HUMANITY_DATA_DIR, as every start here
    while (pc.ran().pop() !== '0.1601.0 started') await sleep(50);
    pc.tell('0.1601.0', '');
    for (let i = 0; i < 4; i++) assert.strictEqual((await pc.start()).code, 0);
    const { starts, unfinished } = pc.record();
    assert.deepStrictEqual([starts, unfinished], [[first.pid], 0]);
    first.kill();
  },
};

/** The whole screen as a picture, and what runs, for a case that failed on GitHub's machine. */
function seen(shot) {
  const look = `Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$s = [Windows.Forms.Screen]::PrimaryScreen.Bounds
$b = New-Object Drawing.Bitmap $s.Width, $s.Height
[Drawing.Graphics]::FromImage($b).CopyFromScreen(0, 0, 0, 0, $b.Size)
$b.Save('${shot}')`;
  const { stdout, stderr } = spawnSync('powershell', ['-NoProfile', '-Command', look], { encoding: 'utf8' });
  if ((stdout + stderr).trim()) console.log(`        ${(stdout + stderr).trim()}`);
  for (const p of listProcesses().filter((p) => /hos-first/.test(p.exe || ''))) console.log(`        still runs: ${p.pid} ${p.cmd}`);
}

async function main(argv, cases = CASES) {
  const opt = (name, otherwise) => { const i = argv.indexOf(name); return i >= 0 ? argv[i + 1] : otherwise; };
  if (process.platform !== 'win32' || !(process.env.CI || argv.includes('--here'))) {
    console.log('first-program-check: it opens windows, so it runs on GitHub\'s Windows machine (or here with --here)');
    return 2;
  }
  const release = path.join(ROOT, 'target', 'release');
  const small = fs.readFileSync(opt('--small', path.join(release, 'HumanityFirst.exe')));
  const standin = fs.readFileSync(opt('--standin', path.join(release, 'humanity_first.dll')));
  const at = standin.indexOf('stand-in version: ');
  assert.ok(at > 0, 'the stand-in holds no place for its version');
  const work = fs.mkdtempSync(path.join(require('./lib/scratch.js').dir(), 'hos-first-'));
  const shots = path.resolve(opt('--shots', path.join(work, 'shots')));
  fs.mkdirSync(shots, { recursive: true });
  const script = path.join(work, 'press.ps1');
  fs.writeFileSync(script, '\ufeff' + PRESS);
  const t = {
    work,
    shots: 0,
    dll(version) { const d = Buffer.from(standin); d.write(version.padEnd(22), at + 18, 'latin1'); return d; },
    release(version, big = this.dll(version)) { return join({ small, big, version, level: 3 }); },
    press(title, button, name) {
      return new Promise((resolve, reject) => {
        const p = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', script, '-Title', title, '-Button', String(button), '-Shot', path.join(shots, `${name}.png`), '-Wait', '40']);
        const out = [];
        let err = '';
        p.stdout.on('data', (d) => out.push(d));
        p.stderr.on('data', (d) => { err += d; });
        p.on('exit', (code) => (code === 0 ? resolve(Buffer.concat(out).toString('utf8').replace(/\r\n/g, '\n')) : reject(new Error(err))));
      });
    },
  };
  let failed = 0;
  for (const [name, run] of Object.entries(cases)) {
    try {
      const note = await run(t);
      console.log(`ok      ${name}${note ? ` (${note})` : ''}`);
    } catch (e) {
      failed++;
      console.log(`FAILED  ${name}\n        ${String(e && e.stack ? e.stack : e).split('\n').slice(0, 12).join('\n        ')}`);
      if (process.env.CI) seen(path.join(shots, `failed-${failed}.png`));
    }
  }
  console.log(`${Object.keys(cases).length - failed} of ${Object.keys(cases).length} cases; pictures in ${shots}`);
  return failed ? 1 : 0;
}

if (require.main === module) main(process.argv.slice(2)).then((code) => process.exit(code), (e) => { console.error(e); process.exit(1); });
module.exports = { CASES, Computer, main, WORDS, YES, NO };
