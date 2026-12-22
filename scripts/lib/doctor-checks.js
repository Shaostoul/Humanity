// THE CHECKS BEHIND `just doctor` (2026-12-16): is this computer ready to develop HumanityOS?
//
// Why: getting the Linux laptop ready (docs/ai/linux-dev-box.md) meant answering "what is this
// computer missing?" by hand, about ten commands across toolchains, sign-ins, scheduled guards,
// the graphics driver and downloaded game files. The operator, offered one command for it: "Yes,
// build both" (2026-12-16, with the ONLY HERE line in `just brief`). The first run on the Windows
// PC found its share guard (the core kept free for him) had not run since 2026-10-25.
//
// Each check is a function of `sys` (the world: commands, files, platform), so the tests feed it
// canned answers and never touch the real machine. Each returns
//   { name, level, detail, fix }
// where level is one of
//   ok       ready
//   missing  development here is broken or unsafe without it (`just doctor` exits 1)
//   warn     works, but worse or riskier than it should be
//   info     a fact worth knowing (an optional piece, what this computer has)
// It never signs in, installs or changes anything, and it never prints a token, an email address
// or a key: sign-ins are checked by exit code only. Tested by scripts/tests/doctor.test.js.
'use strict';

const path = require('path');
const NODE_PIN = require('./node-pin');

const DISK_WARN_GB = 150; // the setup script's own warning: each worktree's target/ is 8 to 10 GB
const DISK_MISSING_GB = 40; // under this a release build can fail part way
const MEM_WARN_GB = 16; // under this the build slot runs compiles one at a time

/** The folder Claude Code keeps this checkout's memory in: the absolute path with every character
 *  that is not a letter or digit turned into '-' (C:\Humanity -> C--Humanity, the Windows PC's
 *  folder, checked 2026-12-16; /home/u/Humanity -> -home-u-Humanity, as the setup script prints). */
function claudeMemoryDir(home, repo) {
  return path.join(home, '.claude', 'projects', repo.replace(/[^A-Za-z0-9]/g, '-'), 'memory');
}

/** Where the dev scripts keep per-machine state (pc-disk-guard.js, boot-lock.js): %LOCALAPPDATA%,
 *  or ~/AppData/Local where there is none. */
function stateDir(sys) {
  return path.join(sys.env.LOCALAPPDATA || path.join(sys.home, 'AppData', 'Local'), 'HumanityOS');
}

function ran(r) {
  return r && r.status === 0;
}
function firstLine(s) {
  return String(s || '').split(/\r?\n/).find((l) => l.trim()) || '';
}
function hoursSince(sys, iso) {
  const t = Date.parse(iso);
  return Number.isFinite(t) ? (sys.now() - t) / 3600000 : null;
}
function result(name, level, detail, fix = '') {
  return { name, level, detail, fix };
}

// ── The checks, in the order they print ─────────────────────────────────────────────────────

function gitIdentity(sys) {
  const n = sys.run('git', ['config', 'user.name']);
  const e = sys.run('git', ['config', 'user.email']);
  if (ran(n) && n.stdout.trim() && ran(e) && e.stdout.trim()) return result('Git identity', 'ok', 'name and email are set');
  return result('Git identity', 'missing', 'git does not know who makes the commits', 'git config --global user.name "Your Name"; git config --global user.email "you@example.com"');
}

function rust(sys) {
  const pin = (sys.read(path.join(sys.repo, 'rust-toolchain.toml')) || '').match(/^channel\s*=\s*"([^"]+)"/m);
  const v = sys.run('rustc', ['-V'], { cwd: sys.repo });
  if (!ran(v)) return result('Rust', 'missing', 'rustc is not installed', 'curl --proto =https --tlsv1.2 -sSf https://sh.rustup.rs | sh (Windows: rustup-init.exe), then reopen the terminal');
  const have = (v.stdout.match(/rustc (\S+)/) || [])[1] || firstLine(v.stdout);
  if (pin && have !== pin[1]) return result('Rust', 'warn', `rustc ${have}, but rust-toolchain.toml pins ${pin[1]}`, 'rustup toolchain install (in the repo), or install rustup if rustc came from elsewhere');
  return result('Rust', 'ok', `${have}${pin ? ', as rust-toolchain.toml pins' : ''}`);
}

function node(sys) {
  // The pinned version or newer (.node-version, BUG-574): an older one can hang as a script exits.
  const pin = (sys.read(path.join(sys.repo, NODE_PIN.PIN_FILE)) || '').trim().replace(/^v/, '');
  const have = String(sys.nodeVersion).replace(/^v/, '');
  if (!pin) return result('Node.js', 'warn', `${sys.nodeVersion}, and no ${NODE_PIN.PIN_FILE} says which version the project uses`, `restore ${NODE_PIN.PIN_FILE} (git checkout)`);
  if (NODE_PIN.compare(have, pin) >= 0) return result('Node.js', 'ok', sys.nodeVersion);
  const risk = NODE_PIN.carriesExitFix(have) ? '' : ` and can hang as a script exits (${NODE_PIN.ISSUE})`;
  return result('Node.js', 'warn', `${sys.nodeVersion} is older than the pinned ${pin}${risk}`, `install Node.js ${pin} (scripts/install-linux.sh --develop does it on Linux)`);
}

function just(sys) {
  const r = sys.run('just', ['--version']);
  if (ran(r)) return result('just', 'ok', firstLine(r.stdout));
  return result('just', 'missing', 'just is not installed: every dev recipe is in the Justfile', 'cargo install just --locked');
}

function github(sys) {
  const v = sys.run('gh', ['--version']);
  if (!ran(v)) return result('GitHub CLI', 'missing', 'gh is not installed (releases, CI runs and `just deliver-release` use it)', 'install it from https://cli.github.com, then gh auth login and gh auth setup-git');
  const a = sys.run('gh', ['auth', 'status'], { timeout: 20000 });
  if (!ran(a)) return result('GitHub CLI', 'missing', 'gh is installed but not signed in, so nothing can be pushed', 'gh auth login, then gh auth setup-git');
  return result('GitHub CLI', 'ok', 'installed and signed in');
}

function githubReachable(sys) {
  const r = sys.run('git', ['ls-remote', '--exit-code', 'origin', 'HEAD'], { cwd: sys.repo, timeout: 30000 });
  if (ran(r)) return result('GitHub reachable', 'ok', 'origin answers');
  return result('GitHub reachable', 'missing', `git cannot reach origin: ${firstLine(r && r.stderr) || 'no answer'}`, 'check the network; git remote -v names the address');
}

function claudeCode(sys) {
  const r = sys.run('claude', ['--version']);
  if (ran(r)) return result('Claude Code', 'ok', firstLine(r.stdout));
  // On Windows the Claude desktop app carries its own copy, so a missing command is normal there.
  if (sys.platform === 'win32') return result('Claude Code', 'info', 'no `claude` command (the desktop app carries its own)');
  // A note, not a warning (2026-12-16): AI is optional, never required (CLAUDE.md), and every
  // contributor's computer is checked here, not only the project's own laptop, where a session
  // started in tmux needs it (scripts/install-linux.sh --dev-box installs it).
  return result('Claude Code', 'info', 'no `claude` command (optional: nothing here needs AI; a Claude session started on this computer would)', 'curl -fsSL https://claude.ai/install.sh | bash');
}

function buildSlot(sys) {
  const r = sys.run(process.execPath, [path.join(sys.repo, 'scripts', 'build-slot.js'), 'status'], { cwd: sys.repo, timeout: 30000 });
  const line = firstLine(r && r.stdout);
  if (ran(r) && /installed and current/.test(line)) return result('Build slot', 'ok', 'installed and current (compiles take turns for memory)');
  return result('Build slot', 'missing', line ? line.replace(/^build slot:\s*/, '') : 'not installed: parallel compiles can run the computer out of memory', 'just build-slot');
}

function gitHooks(sys) {
  const r = sys.run('git', ['rev-parse', '--git-path', 'hooks'], { cwd: sys.repo });
  const dir = ran(r) ? path.resolve(sys.repo, r.stdout.trim()) : path.join(sys.repo, '.git', 'hooks');
  const body = sys.read(path.join(dir, 'pre-commit')) || '';
  if (body.includes('install-git-hooks.js')) return result('Git hooks', 'ok', 'pre-commit and pre-push installed');
  return result('Git hooks', 'info', 'not installed (optional: CI checks the same on every push)', 'just install-hooks');
}

function diskGuard(sys) {
  const fix = sys.platform === 'win32' ? 'just install-disk-guard (one UAC prompt)' : 'bash scripts/install-linux.sh --develop (it schedules the guard)';
  let scheduled;
  if (sys.platform === 'win32') scheduled = ran(sys.run('schtasks', ['/query', '/tn', 'HumanityOS Dev Disk Guard']));
  else {
    const c = sys.run('crontab', ['-l']);
    scheduled = ran(c) && c.stdout.includes('pc-disk-guard.js');
  }
  if (!scheduled) return result('Disk guard', 'missing', 'not scheduled: cargo never prunes its build folders, and parallel builds once filled C: overnight', fix);
  let last = null;
  try {
    last = JSON.parse(sys.read(path.join(stateDir(sys), 'disk-guard-last.json')) || 'null');
  } catch (_) {
    last = null;
  }
  const h = last && hoursSince(sys, last.at);
  if (h == null) return result('Disk guard', 'warn', 'scheduled, but no run is on record yet', 'just disk-guard --dry-run (to see it work)');
  if (h > 3) return result('Disk guard', 'warn', `scheduled, but it last ran ${Math.round(h)} h ago (it runs hourly)`, fix);
  return result('Disk guard', 'ok', `scheduled; last ran ${Math.max(0, Math.round(h))} h ago`);
}

function shareGuard(sys) {
  // The operator's share of his PC (CLAUDE.md, "one screen, one GPU, his share"): Windows only.
  // A dedicated Linux box needs none (docs/ai/linux-dev-box.md).
  if (sys.platform !== 'win32') return result('Share guard', 'info', 'not needed here: this is a dedicated development computer');
  const installed = ran(sys.run('schtasks', ['/query', '/tn', 'HumanityOS PC Share Guard']));
  let last = null;
  try {
    last = sys.mtime(path.join(stateDir(sys), 'share-guard.json'));
  } catch (_) {
    last = null;
  }
  const mins = last == null ? null : (sys.now() - last) / 60000;
  if (mins != null && mins <= 5) return result('Share guard', 'ok', 'running: builds and rigs stay below normal priority and off the last core');
  const since = last == null ? 'has never run here' : `last ran ${new Date(last).toISOString().slice(0, 10)}`;
  return result('Share guard', 'missing', `${installed ? 'installed but not running' : 'not installed'}; it ${since}. Without it builds and rigs compete with whatever you are doing`, 'just install-share-guard (one UAC prompt; starts at every sign-in)');
}

function disk(sys) {
  let s;
  try {
    s = sys.statfs(sys.repo);
  } catch (_) {
    return result('Free disk', 'info', 'could not measure');
  }
  const free = Math.round((s.bavail * s.bsize) / 1e9);
  if (free < DISK_MISSING_GB) return result('Free disk', 'missing', `${free} GB free where the repo is: a release build can fail part way`, sys.platform === 'win32' ? 'just disk-guard' : 'node scripts/pc-disk-guard.js');
  if (free < DISK_WARN_GB) return result('Free disk', 'warn', `${free} GB free; each worktree's build folder takes 8 to 10 GB`, 'remove finished worktrees (the orchestrator: just clean-worktrees --dry-run first)');
  return result('Free disk', 'ok', `${free} GB free`);
}

function memory(sys) {
  const gb = Math.round(sys.totalmem / 1073741824);
  if (gb < MEM_WARN_GB) return result('Memory', 'warn', `${gb} GB: the build slot will run compiles one at a time`);
  return result('Memory', 'ok', `${gb} GB`);
}

function graphics(sys) {
  const r = sys.run('nvidia-smi', ['--query-gpu=name,driver_version', '--format=csv,noheader']);
  if (!ran(r)) {
    return result('Graphics', 'warn', 'no NVIDIA driver answered (nvidia-smi). Rigs and game boots need a working GPU driver; other cards are fine if their driver is installed', sys.platform === 'linux' ? 'Menu > Administration > Driver Manager' : '');
  }
  const [name, driver] = firstLine(r.stdout).split(',').map((x) => x.trim());
  const major = Number(String(driver).split('.')[0]);
  // NVIDIA's 590 series dropped the GTX 10 cards (Pascal); 580 is their last (sources in
  // docs/ai/linux-dev-box.md). The PC's Windows driver numbers are a different series.
  if (sys.platform === 'linux' && /GTX 10\d0|TITAN X|TITAN Xp|Quadro P/i.test(name) && major >= 590) {
    return result('Graphics', 'missing', `${name} on driver ${driver}: the 590 series dropped this card`, 'Driver Manager: the nvidia-driver-580 series');
  }
  return result('Graphics', 'ok', `${name}, driver ${driver}`);
}

function gameDownloads(sys) {
  // The optional downloads the app offers (Settings > Graphics and the update line); data/ beside
  // the exe holds them, and git does not (they are per computer).
  const files = [
    ['data/stars-athyg.bin', 'the 2.5 million star catalogue'],
    ['data/stars-gaia25m.bin', 'the 25 million star catalogue'],
    ['data/galaxy_glow_ultra.png', 'the sharpest Milky Way glow'],
  ];
  const packs = [
    ['data/models/packs', 'furniture models'],
    ['data/characters/packs', 'garment textures'],
    ['data/music/packs', 'instruments'],
  ];
  const missing = [];
  for (const [rel, what] of files) if (!sys.exists(path.join(sys.repo, rel))) missing.push(what);
  for (const [rel, what] of packs) if (!sys.listDir(path.join(sys.repo, rel)).length) missing.push(what);
  if (!missing.length) return result('Game downloads', 'ok', 'star catalogues, Milky Way glow and every pack are here');
  return result('Game downloads', 'info', `not downloaded here: ${missing.join(', ')}. Rigs show plain boxes where a model pack is missing`, 'the app downloads them (Settings > Graphics), or copy them from a computer that has them');
}

function claudeMemory(sys) {
  const dir = claudeMemoryDir(sys.home, sys.repo);
  if (sys.exists(path.join(dir, 'MEMORY.md'))) return result('Claude memory', 'ok', `here (${dir})`);
  // Without Claude Code here (and no desktop app, which only Windows and macOS have) there is no
  // session to start without it: a note, as Claude Code's own line is (2026-12-16).
  if (sys.platform !== 'win32' && !ran(sys.run('claude', ['--version']))) {
    return result('Claude memory', 'info', `not here, and no Claude Code to use it (${dir})`);
  }
  return result('Claude memory', 'warn', `not here yet: sessions on this computer start without what Claude has learned (${dir})`, 'the "Claude memory" synced folder (docs/ai/linux-dev-box.md, "Claude\'s memory moves with it")');
}

function serverAccess(sys) {
  const cfg = sys.read(path.join(sys.home, '.ssh', 'config')) || '';
  const has = (host) => new RegExp(`^\\s*Host\\s+(.*\\s)?${host}(\\s|$)`, 'mi').test(cfg);
  const out = [];
  out.push(has('humanity-vps')
    ? result('Server access', 'ok', 'the humanity-vps alias is set up (just status, just logs work here)')
    : result('Server access', 'info', 'no humanity-vps alias: the server recipes (just status, just logs) will not work here. Pushes still deploy. Whether this computer gets a server key is the operator\'s call'));
  if (sys.platform === 'win32') {
    out.push(has('humanity-laptop')
      ? result('Laptop alias', 'ok', 'humanity-laptop is set up for the Claude app\'s SSH environment')
      : result('Laptop alias', 'info', 'no humanity-laptop alias yet (only needed once development moves to the laptop)', 'docs/ai/linux-dev-box.md, "The key the Windows PC uses"'));
  }
  return out;
}

function workOnlyHere(sys) {
  let s;
  try {
    s = sys.localWork();
  } catch (e) {
    return result('Work only here', 'info', `could not check: ${firstLine(e.message)}`);
  }
  const W = require('./local-work');
  if (W.isEmpty(s)) return result('Work only here', 'ok', 'GitHub has everything: every branch, main pushed, no stashes');
  const level = s.named.length || s.mainAhead || s.stashes ? 'warn' : 'info';
  return result('Work only here', level, W.summaryLine(s).replace(/ -- just local-work$/, ''), 'just local-work (another computer, cloning from GitHub, would not have it)');
}

const CHECKS = [gitIdentity, rust, node, just, github, githubReachable, claudeCode, buildSlot, gitHooks, diskGuard, shareGuard, disk, memory, graphics, gameDownloads, claudeMemory, serverAccess, workOnlyHere];

/** Every check's results, in order (a check may return several). A check that throws is reported,
 *  never fatal: one broken probe must not hide the rest. */
function runAll(sys, checks = CHECKS) {
  const out = [];
  for (const c of checks) {
    try {
      const r = c(sys);
      out.push(...(Array.isArray(r) ? r : [r]));
    } catch (e) {
      out.push(result(c.name, 'warn', `the check itself failed: ${firstLine(e.message)}`));
    }
  }
  return out;
}

module.exports = { CHECKS, claudeMemoryDir, runAll, stateDir, checks: { gitIdentity, rust, node, just, github, githubReachable, claudeCode, buildSlot, gitHooks, diskGuard, shareGuard, disk, memory, graphics, gameDownloads, claudeMemory, serverAccess, workOnlyHere } };
