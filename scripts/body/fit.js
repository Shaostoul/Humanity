#!/usr/bin/env node
// A BETTER FIGURE FOR OUR PEOPLE, MADE FROM A SOURCE (scripts/body/README.md): MakeHuman's points are posed like the source, laid on its
// surface, brought back to our own pose, made alike on both sides and smoothed where our rules ask for it. What comes out is one
// movement per point, for the woman and the man: scripts/body/moves/<name>-<female|male>.bin.
//
//   node scripts/body/fit.js mhr              write the movements (about two minutes a body)
//   node scripts/body/fit.js mhr --check      exit 1 if the files differ from what this makes
//   node scripts/body/fit.js mhr --only male  one of the two
//
// Then the figure people have is PEOPLE in scripts/gen-makehuman-body.js. Deterministic: no randomness, no clock in the output.
'use strict';
const fs = require('fs');
const sources = require('./sources.js');
const pose = require('./pose.js');
const { fit, ALL } = require('./fit-pose.js');
const { drape, unpose } = require('./drape.js');
const { finish, check, sizes } = require('./finish.js');
const moves = require('./moves.js');

/** How each source is read: how the arms stand at the start of the search, how finely its surface is drawn on, and whose bones' lengths
 * the figure keeps (MHR's are found by its build's numbers, so ours stay; Blender's figures bring their own). `bones`: the sculpted figure,
 * made before it, whose bones and muscles it shows under its skin (relief.js). `toward`: how far it goes to that figure's own fullness, 0 to 1
 * (toward.js): MHR's man is flat at the chest, the shoulders and the seat; halfway is the operator's word of 2027-01-02. */
const SOURCES = {
  mhr: { arms: { female: 0.1, male: 0.1 }, fine: true, lengths: 'ours', bones: 'blender', toward: { female: 0, male: 0.5 } },
  blender: { arms: { female: -0.33, male: -0.25 }, fine: 0.003, lengths: 'source' },
};

function make(name, gender, say) {
  const how = SOURCES[name], body = pose.T.bodies[gender];
  const got = fit(gender, sources[name](gender), [['upperarm01.L', 'rz', how.arms[gender]]], say);
  const surface = sources[name](gender, how.fine).at(got.beta);
  const posed = pose.pose(body.P, pose.bones(body.joints, got.v), ALL);
  const V = drape(posed, surface, say);
  const { P } = unpose(V, body, got.v, how.lengths);
  const done = finish(name, gender, { P, V }, say, how.bones && moves.read(how.bones)[gender], how.toward?.[gender]);
  say(`${name} ${gender}: ${sizes(done.S, done.tip, body.height)}; ${check(done.S)}`);
  return moves.encode(done.delta);
}

function main() {
  const name = process.argv[2], only = process.argv[process.argv.indexOf('--only') + 1], checking = process.argv.includes('--check');
  if (!SOURCES[name]) { console.error(`which figure? ${Object.keys(SOURCES).join(' or ')}`); process.exit(1); }
  let differs = 0;
  for (const gender of moves.GENDERS) {
    if (process.argv.includes('--only') && only !== gender) continue;
    const bytes = make(name, gender, console.log), file = moves.fileOf(name, gender);
    if (!checking) fs.writeFileSync(file, bytes);
    else if (!fs.existsSync(file) || !fs.readFileSync(file).equals(bytes)) { differs++; console.error(`${file} differs from what scripts/body/fit.js makes`); }
  }
  if (differs) process.exit(1);
  console.log(checking ? `the figure "${name}" matches its maker` : `the figure "${name}" is written`);
}

if (require.main === module) main();
module.exports = { make, SOURCES };
