#!/usr/bin/env node
// build.js - build the models scripts/blender/models/*.py describe, in the person's own Blender
// running in the background (docs/design/blender-models.md).
//
//   just blender-models                    list the models, and which are out of date
//   just blender-models washer stove       build these
//   just blender-models --stale            build every model whose script changed since its .glb
//   just blender-models washer --preview   also draw it, a quick look before the game
//
// Only a person who changes a model needs Blender: the game reads the committed .glb files. The
// script and surfaces.json are the source, the .glb is what they make, and
// assets/models/machines/manifest.json says which script text and surfaces each .glb was made from, so one
// edited without a rebuild is caught (scripts/tests/blender-models.test.js).
//
// No window, no add-on, nothing sent anywhere: Blender starts with --background --factory-startup
// --offline-mode, its own settings folder pointed at a scratch folder so the person's Blender is
// never touched, on four threads below normal priority (the operator's share of his PC).

'use strict';
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawn } = require('child_process');
const { findBlender } = require('../simready/find-blender');

const REPO = path.resolve(__dirname, '..', '..');
const SCRIPTS = path.join(__dirname, 'models');
const OUT = path.join(REPO, 'assets', 'models', 'machines');
const MANIFEST = path.join(OUT, 'manifest.json');
const THREADS = 4;

const names = () => fs.readdirSync(SCRIPTS).filter((f) => f.endsWith('.py')).map((f) => f.slice(0, -3)).sort();

/** A short fingerprint of what a model is made from: its script's text, line endings aside, and the
 * surfaces.json rows it names, so a changed surface asks for the models that wear it. hos_model.py is
 * left out: a change there is the changer's to rebuild after, and most change no model. */
function scriptHash(name) {
  const text = fs.readFileSync(path.join(SCRIPTS, `${name}.py`), 'utf8').replace(/\r\n/g, '\n');
  const { surfaces } = JSON.parse(fs.readFileSync(path.join(__dirname, 'surfaces.json'), 'utf8'));
  const worn = Object.keys(surfaces).filter((k) => text.includes(`"${k}"`)).sort().map((k) => k + JSON.stringify(surfaces[k]));
  return crypto.createHash('sha256').update([text, ...worn].join('\n')).digest('hex').slice(0, 16);
}

const readManifest = () => (fs.existsSync(MANIFEST) ? JSON.parse(fs.readFileSync(MANIFEST, 'utf8')) : { models: {} });

function isStale(name, manifest) {
  const m = manifest.models[name];
  return !m || m.script !== scriptHash(name) || !fs.existsSync(path.join(OUT, name, `${name}.glb`));
}

function runBlender(exe, name, args, scratch) {
  const argv = ['--background', '--factory-startup', '--offline-mode', '--threads', String(THREADS), '--python-exit-code', '3',
    '--python', path.join(SCRIPTS, `${name}.py`), '--', JSON.stringify(args)];
  const env = { ...process.env, BLENDER_USER_RESOURCES: path.join(scratch, 'user'), PYTHONPATH: '', PYTHONDONTWRITEBYTECODE: '1' };
  return new Promise((resolve, reject) => {
    const child = spawn(exe, argv, { windowsHide: true, env, stdio: ['ignore', 'pipe', 'pipe'] });
    try { os.setPriority(child.pid, os.constants.priority.PRIORITY_BELOW_NORMAL); } catch { /* best effort */ }
    let all = '';
    const hear = (d) => {
      all += d;
      for (const line of String(d).split(/\r?\n/)) if (line.startsWith('[model]')) console.log(`  ${line.slice(8)}`);
    };
    child.stdout.on('data', hear);
    child.stderr.on('data', hear);
    child.on('close', (code) => (code === 0 ? resolve() : reject(new Error(`${name}: Blender ended with ${code}\n${all.split('\n').slice(-25).join('\n')}`))));
  });
}

async function build(exe, name, preview) {
  const scratch = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), `hos-model-${name}-`));
  console.log(`${name}:`);
  await runBlender(exe, name, { out: scratch, threads: THREADS, preview }, scratch);
  const facts = JSON.parse(fs.readFileSync(path.join(scratch, `${name}.json`), 'utf8'));
  fs.mkdirSync(path.join(OUT, name), { recursive: true });
  const glb = path.join(OUT, name, `${name}.glb`);
  fs.copyFileSync(path.join(scratch, `${name}.glb`), glb);
  const manifest = readManifest();
  manifest.models[name] = { script: scriptHash(name), ...facts, bytes: fs.statSync(glb).size };
  manifest.models = Object.fromEntries(Object.entries(manifest.models).sort(([a], [b]) => (a < b ? -1 : 1)));
  fs.writeFileSync(MANIFEST, JSON.stringify({
    _comment: 'Written by scripts/blender/build.js (just blender-models): what each model here was made from and what came out. Never edited by hand.',
    models: manifest.models,
  }, null, 2) + '\n');
  const m = manifest.models[name];
  console.log(`  assets/models/machines/${name}/${name}.glb: ${m.triangles} triangles, ${m.pictures.join(' + ')} at ${m.px} px, ${(m.bytes / 1e6).toFixed(2)} MB, ${m.size_m.join(' x ')} m`);
  if (preview) {
    // Kept beside the runs' own folders: a run's folder is deleted when the run ends (scripts/lib/scratch.js).
    const kept = path.join(require('../lib/scratch.js').root(), 'model-previews');
    fs.mkdirSync(kept, { recursive: true });
    fs.copyFileSync(path.join(scratch, 'preview.png'), path.join(kept, `${name}.png`));
    console.log(`  drawn: ${path.join(kept, `${name}.png`)}`);
  }
  fs.rmSync(scratch, { recursive: true, force: true });
}

async function main() {
  const args = process.argv.slice(2);
  const preview = args.includes('--preview');
  const manifest = readManifest();
  const wanted = args.includes('--stale') ? names().filter((n) => isStale(n, manifest)) : args.filter((a) => !a.startsWith('--'));
  const unknown = wanted.filter((n) => !names().includes(n));
  if (unknown.length) throw new Error(`no script for ${unknown.join(', ')} in scripts/blender/models/ (there are: ${names().join(', ')})`);
  if (!wanted.length) {
    for (const n of names()) console.log(`${n}${isStale(n, manifest) ? ': OUT OF DATE, run `just blender-models ' + n + '`' : ': up to date'}`);
    return;
  }
  let exe;
  try {
    exe = findBlender();
  } catch (e) {
    throw new Error(`Building a model needs Blender (free, https://www.blender.org), and it is not on this computer where I looked. Playing the game never needs it. ${e.message}`);
  }
  for (const n of wanted) await build(exe, n, preview);
}

module.exports = { names, scriptHash, readManifest, isStale, OUT, SCRIPTS };
if (require.main === module) {
  main().catch((e) => {
    console.error(e.message);
    process.exitCode = 1;
  });
}
