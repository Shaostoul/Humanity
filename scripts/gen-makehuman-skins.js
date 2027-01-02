#!/usr/bin/env node
// PEOPLE'S SKINS, CONVERTED (bodies from bones, rung 0, 2026-12-24; docs/design/bodies-from-bones.md).
// Our own converter, beside scripts/gen-makehuman-look.js: it reads MakeHuman's CC0 photographic skins
// and writes what the game draws on a person near you:
//
//   assets/models/characters/makehuman/skins/<id>.dds   the picture as the game draws it: colour beside
//       the relief worked out from it, every level, BC7 (scripts/lib/skin-texture.js says how, and
//       that the body under the clothes is plain)
//   data/characters/skins.ron    each skin: whose (which body, what age, light or dark), its file and
//       its face's middle colour, which the game divides out so a person keeps the colour they chose
//   assets/models/characters/makehuman/SKINS-SOURCE.md   the licence, the inputs' and outputs' hashes
//
//   node scripts/gen-makehuman-skins.js                 write everything (needs the sources; about 40 s)
//   node scripts/gen-makehuman-skins.js --check         exit 1 if a committed file differs: two skins made
//       afresh, one light and one dark, one of each body, and the others compared with the hashes
//       SKINS-SOURCE.md records (without the sources: the hashes only)
//   node scripts/gen-makehuman-skins.js --check --all   the same with every skin made afresh
//
// It runs below normal priority on four threads at most (two for a check of two): it is part of everybody's
// checks before a push, on a computer its owner is using (2026-12-25).
//
// The inputs are checked before they are read, as the garments' are: each against the CRC-32 the asset
// pack's zip records, the zip against the SHA-256 the finding records. Untrusted input: read as
// numbers, never run. Deterministic.

'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');
const crypto = require('crypto');
const look = require('./gen-makehuman-look.js');
const skinTexture = require('./lib/skin-texture.js');
const { lowerPriority } = require('./lib/platform.js');

const ROOT = process.env.HUMANITY_LOOK_ROOT || path.join(__dirname, '..');
const OUT = path.join(ROOT, 'assets', 'models', 'characters', 'makehuman');
const SKINS_RON = path.join(ROOT, 'data', 'characters', 'skins.ron');
const NOTE = path.join(OUT, 'SKINS-SOURCE.md');

// The skins shipped: one of each age, body and tone. More of MakeHuman's (young light skin has two
// more of each body) are one line each here.
const AGES = ['young', 'middle', 'old'];
const FROM = { young: 'young', middle: 'middleage', old: 'old' };
const TONES = { light: ['caucasian', 'lightskinned'], dark: ['african', 'darkskinned'] };
const SKINS = AGES.flatMap((age) => ['female', 'male'].flatMap((body) => Object.entries(TONES).map(([tone, [folder, word]]) => ({
  id: `skin_${age}_${body}_${tone}`,
  age, body, tone,
  rel: `skins/${FROM[age]}_${folder}_${body}/${FROM[age]}_${word}_${body}_diffuse.png`,
}))));

// The two a check makes afresh: between them both bodies' meshes, a light and a dark picture, and all the
// converter does to either.
const AFRESH = ['skin_young_female_dark', 'skin_old_male_light'];

const { AS_TALL } = skinTexture;
const sha256 = (b) => crypto.createHash('sha256').update(b).digest('hex');
const fail = (m) => { console.error(m); process.exit(1); };
const rel = (p) => path.relative(ROOT, p).replace(/\\/g, '/');

/**
 * A body's triangles as the skins need them: texture coordinates, places on the standing body as if it
 * were `AS_TALL` metres (so one set of heights fits both bodies), and which are the front of the face.
 */
function bodyTriangles(name) {
  const g = JSON.parse(fs.readFileSync(path.join(OUT, `${name}.gltf`), 'utf8'));
  const bin = fs.readFileSync(path.join(OUT, `${name}.bin`));
  const at = (a) => (g.bufferViews[a.bufferView].byteOffset || 0) + (a.byteOffset || 0);
  const out = [];
  let tall = 0;
  for (const m of g.meshes) for (const p of m.primitives) {
    const what = g.materials[p.material].name;
    if (['sclera', 'iris', 'pupil', 'brows'].includes(what)) continue;
    const uvs = at(g.accessors[p.attributes.TEXCOORD_0]), places = at(g.accessors[p.attributes.POSITION]);
    const ix = g.accessors[p.indices], wide = ix.componentType === 5125, from = at(ix);
    for (let k = 0; k < ix.count; k += 3) {
      const v = [0, 1, 2].map((j) => (wide ? bin.readUInt32LE(from + (k + j) * 4) : bin.readUInt16LE(from + (k + j) * 2)));
      const xyz = v.map((i) => [0, 4, 8].map((o) => bin.readFloatLE(places + i * 12 + o)));
      tall = Math.max(tall, ...xyz.map((q) => q[1]));
      out.push({
        uv: v.map((i) => [bin.readFloatLE(uvs + i * 8), bin.readFloatLE(uvs + i * 8 + 4)]),
        xyz, what,
      });
    }
  }
  const k = AS_TALL / tall;
  return out.map(({ uv, xyz, what }) => ({
    uv,
    at: xyz.map((q) => [q[0] * k, q[1] * k, q[2] * k]),
    face: what === 'skin' && xyz.every((q) => q[2] * k > 0.06 && q[1] * k > 1.45),
  }));
}

const fx = (x) => (Number.isInteger(x) ? `${x}.0` : String(x));
function skinsRon(made) {
  const L = [
    "// GENERATED by scripts/gen-makehuman-skins.js from MakeHuman's CC0 skins: never edit by hand, change the",
    '// converter and run it again (docs/design/bodies-from-bones.md). A person wears the skin of their body and',
    '// the age they chose, light or dark by whichever is nearer the skin colour they chose; `mean` is the',
    "// picture's own colour in the middle of the face (linear), divided out so their colour stays theirs.",
    '(',
    `    ages: ${JSON.stringify(AGES)},`,
    '    skins: [',
  ];
  for (const { skin, tex } of made) L.push(`        (id: "${skin.id}", age: "${skin.age}", body: "${skin.body}", texture: "assets/models/characters/makehuman/skins/${skin.id}.dds", texture_px: ${tex.size}, mean: (${tex.mean.map(fx).join(', ')})),`);
  L.push('    ],', ')', '');
  return L.join('\n');
}

function noteText(files, made, used) {
  const mb = files.filter(([p]) => p.endsWith('.dds')).reduce((s, [, b]) => s + b.length, 0) / 1048576;
  return [
    "# People's skins: where they come from",
    '',
    "Made by `scripts/gen-makehuman-skins.js` (HumanityOS, bodies from bones, 2026-12-24) from MakeHuman's",
    'photographic skins. Do not edit these files by hand: change the converter and run it again. The bodies:',
    '`SOURCE.md`; the clothes, hair and face details: `LOOK-SOURCE.md`.',
    '',
    '## Licence',
    '',
    'Dedicated to the public domain under **CC0 1.0 Universal**',
    "(https://creativecommons.org/publicdomain/zero/1.0/). Each skin's material file opens with: \"This asset",
    'was explicitly released as CC0 in september 2020." The full record, with CC0\'s operative words:',
    '`LOOK-SOURCE.md`; the finding: `docs/reference/findings/2026-11-08-character-assets.md`.',
    '',
    '## Sources',
    '',
    `From the asset pack \`${look.PACK_ZIP}\` (SHA-256 \`${look.PACK_SHA256}\`), each file checked against the`,
    'CRC-32 the zip records:',
    '',
    ...used.map(([r, h]) => `  - \`${r}\` \`${h}\``),
    '',
    '## What was made',
    '',
    `${made.length} skins (\`data/characters/skins.ron\`), ${mb.toFixed(1)} MB: each the picture beside the relief worked out`,
    'from it (`scripts/lib/skin-texture.js`), every level down to 4 texels a half, BC7 (sRGB) by our own',
    "encoder. From the collarbones to the knees each is plain, the picture's own mean colour: everyone in the",
    'game is dressed, and nothing under the clothes is shipped. Level 0 against its source, peak',
    'signal-to-noise ratio in dB (about 40 and over is hard to tell apart), and how steep the relief is on',
    'the average:',
    '',
    ...made.map(({ skin, tex }) => `  - \`${skin.id}\`: colour ${tex.psnr.colour}, relief ${tex.psnr.normal}, slope ${tex.slope}`),
    '',
    '## Output hashes (SHA-256)',
    '',
    '`node scripts/gen-makehuman-skins.js --check` compares the files with these when the sources are not on',
    'the machine.',
    '',
    ...files.map(([p, b]) => `- \`${rel(p)}\` \`${sha256(b)}\``),
    '',
  ].join('\n');
}

/** What the committed note and list say of a skin, and its committed file: a skin not made afresh this time. */
function recorded(skin) {
  const dds = committed(path.join(OUT, 'skins', `${skin.id}.dds`));
  if (!dds) fail(`${skin.id}.dds is missing`);
  const row = (committed(SKINS_RON) || '').toString().match(new RegExp(`id: "${skin.id}".*texture_px: (\\d+), mean: \\(([^)]+)\\)`));
  const line = (committed(NOTE) || '').toString().match(new RegExp(`\\\`${skin.id}\\\`: colour ([\\d.]+), relief ([\\d.]+), slope ([\\d.]+)`));
  if (!row || !line) fail(`${skin.id} is not in ${rel(row ? NOTE : SKINS_RON)}`);
  return { dds, size: +row[1], mean: row[2].split(',').map(Number), psnr: { colour: line[1], normal: line[2] }, slope: line[3] };
}

/** The committed files whose hash is not the one SKINS-SOURCE.md records, by name; and how many it records. */
function otherThanRecorded() {
  const want = [...(committed(NOTE) || '').toString().matchAll(/^- `([^`]+)` `([0-9a-f]{64})`$/gm)];
  if (!want.length) fail(`${rel(NOTE)} records no output hashes`);
  return { bad: want.filter(([, r, h]) => { const b = committed(path.join(ROOT, r)); return !b || sha256(b) !== h; }).map((w) => w[1]), of: want.length };
}

/** A committed file as the converter wrote it (text without a checkout's carriage returns); null when it is missing. */
function committed(p) {
  if (!fs.existsSync(p)) return null;
  const b = fs.readFileSync(p);
  return /\.(ron|md)$/.test(p) ? Buffer.from(b.toString().replace(/\r\n/g, '\n')) : b;
}

async function main() {
  const check = process.argv.includes('--check');
  lowerPriority(process.pid);
  // The hashes first: a file changed by hand is named at once.
  if (check) {
    const { bad } = otherThanRecorded();
    for (const r of bad) console.error(`${r} is not the file SKINS-SOURCE.md records`);
    if (bad.length) process.exit(1);
  }
  if (!fs.existsSync(path.join(look.PACK_SRC, look.PACK_ZIP))) {
    if (!check) fail(`the MakeHuman sources are not on this machine (${look.PACK_SRC})`);
    console.log(`the MakeHuman sources are not on this machine: checked the ${otherThanRecorded().of} committed files against SKINS-SOURCE.md's hashes only`);
    return;
  }
  const pack = look.packReader(look.PACK_SRC);
  const bodies = { female: bodyTriangles('makehuman_female'), male: bodyTriangles('makehuman_male') };
  // Four threads at most: the operator keeps a share of his own (CLAUDE.md).
  const threads = Math.max(1, Math.min(+(process.env.HUMANITY_LOOK_THREADS || 4), os.cpus().length - 2));
  const t0 = Date.now();
  // Every picture is read (and checked against the pack) even when only two are made.
  const jobs = SKINS.map((s) => ({ id: s.id, picture: pack.read(s.rel), body: bodies[s.body] }));
  const afresh = check && !process.argv.includes('--all') ? jobs.filter((j) => AFRESH.includes(j.id)) : jobs;
  const done = await skinTexture.makeAll(afresh, threads);
  const made = SKINS.map((skin) => ({ skin, tex: done[afresh.findIndex((j) => j.id === skin.id)] || recorded(skin) }));
  const files = made.map(({ skin, tex }) => [path.join(OUT, 'skins', `${skin.id}.dds`), tex.dds]);
  files.push([SKINS_RON, Buffer.from(skinsRon(made))]);
  files.push([NOTE, Buffer.from(noteText(files, made, pack.used()))]);
  const took = ((Date.now() - t0) / 1000).toFixed(0);
  if (check) {
    const bad = files.filter(([p, b]) => { const have = committed(p); return !have || !have.equals(b); });
    for (const [p] of bad) console.error(`${rel(p)} differs from what scripts/gen-makehuman-skins.js makes`);
    if (bad.length) process.exit(1);
    console.log(`the people's skins match the converter (${files.length} files, ${afresh.length} of ${SKINS.length} skins made afresh, ${took} s)`);
    return;
  }
  for (const [p, b] of files) { fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, b); }
  console.log(`wrote ${files.length} files, ${(files.reduce((s, [, b]) => s + b.length, 0) / 1048576).toFixed(1)} MB, in ${took} s`);
  for (const { skin, tex } of made) console.log(`  ${skin.id.padEnd(26)} mean ${tex.mean.join(' ')}  colour ${tex.psnr.colour} dB  relief ${tex.psnr.normal} dB  slope ${tex.slope}`);
}

if (require.main === module) main().catch((e) => fail(e.message));
module.exports = { SKINS, AGES };
