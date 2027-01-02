#!/usr/bin/env node
// Writes pictures smaller with nothing lost: node scripts/shrink-png.js <picture.png>...
// For pictures that ship and were written without filters (a renderer's or a generator's own output). Each
// is read back and compared before it is replaced, and left alone when less than a hundredth would go
// (scripts/lib/png.js, shrink).
'use strict';

const fs = require('fs');
const { shrink } = require('./lib/png.js');

const files = process.argv.slice(2);
if (!files.length) {
  console.error('usage: node scripts/shrink-png.js <picture.png>...');
  process.exit(2);
}
for (const file of files) {
  const now = fs.readFileSync(file);
  const small = shrink(now);
  const worth = small.length < now.length * 0.99;
  if (worth) fs.writeFileSync(file, small);
  console.log(`${file}: ${now.length} ${worth ? `-> ${small.length}` : 'left as it is'}`);
}
