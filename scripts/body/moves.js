// A BODY AS ONE MOVEMENT PER POINT (docs/design/bodies-from-bones.md, "The body people have, and how it is swapped").
// Our people stand on MakeHuman's numbered points, because clothes, hair, bones, sliders and skins all hang on those numbers. A better
// figure is therefore not a new mesh but a list: how far each of those points goes from MakeHuman's own shape. This reads and writes
// such a list: scripts/body/moves/<body>-<female|male>.bin.
//   "HOSMOV01"; u32 points; points x (i16 x, y, z), hundredths of a millimetre, MakeHuman's axes (x to the left hand, y up, z ahead).
'use strict';
const fs = require('fs');
const path = require('path');

const DIR = path.join(__dirname, 'moves');
const MAGIC = 'HOSMOV01';
/** One step of a stored number, metres. */
const UNIT = 1e-5;
const GENDERS = ['female', 'male'];

const fileOf = (body, gender) => path.join(DIR, `${body}-${gender}.bin`);

/** The list as bytes. Throws where a point goes further than the numbers reach (33 cm). */
function encode(move) {
  const out = Buffer.alloc(12 + move.length * 2);
  out.write(MAGIC, 0, 'latin1');
  out.writeUInt32LE(move.length / 3, 8);
  move.forEach((m, i) => {
    const q = Math.round(m / UNIT);
    if (!(Math.abs(q) <= 32767)) throw new Error(`point ${Math.floor(i / 3)} goes ${m} m: more than a body's movement file holds`);
    out.writeInt16LE(q, 12 + i * 2);
  });
  return out;
}

/** The bytes as metres, x y z by x y z. */
function decode(bytes) {
  if (bytes.toString('latin1', 0, 8) !== MAGIC || bytes.length !== 12 + bytes.readUInt32LE(8) * 6) throw new Error('not a body movement file');
  return Float64Array.from({ length: (bytes.length - 12) / 2 }, (_, i) => bytes.readInt16LE(12 + i * 2) * UNIT);
}

/** A body's movements, `{ female, male }`. */
function read(body) {
  return Object.fromEntries(GENDERS.map((g) => [g, decode(fs.readFileSync(fileOf(body, g)))]));
}

/** Whose shape each list goes to, for the files made with it: the line in a model file, and what its source note says of the licence. A figure
 * that is public domain needs none of its own. (docs/reference/findings/2027-01-01-mhr-body-licence.md) */
const SHAPE = {
  mhr: {
    copyright: 'Body shape derived from MHR, Copyright (c) Meta Platforms, Inc. and affiliates, Apache License 2.0; base mesh, skeleton and weights from MakeHuman, CC0 1.0; changed by HumanityOS',
    note: ['Not CC0: the files named in MHR-SOURCE.md. Their shape is derived from MHR (Copyright (c) Meta Platforms, Inc.', 'and affiliates) and they are under the Apache License 2.0 (MHR-LICENSE.txt).'],
  },
  blender: { copyright: "Body shape from Blender Studio's Human Base Meshes, base mesh, skeleton and weights from MakeHuman, both CC0 1.0; changed by HumanityOS", note: [] },
};

/** The bodies there are lists for. */
const names = () => [...new Set(fs.readdirSync(DIR).map((f) => f.replace(/-(female|male)\.bin$/, '')))].sort();

module.exports = { SHAPE, read, encode, decode, fileOf, names, GENDERS, UNIT };
