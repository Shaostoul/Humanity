#!/usr/bin/env node
/**
 * gen-web-galaxy-bg.js
 *
 * Regenerates the website's space background from the Milky Way glow bake, as a LADDER of sizes
 * (2026-12-08). The bake is REAL integrated starlight (scripts/build-galaxy-glow.js accumulates the
 * star catalog into an equirectangular all-sky texture), so the website background is the same sky
 * the game renders. Run this whenever the bake is rebuilt.
 *
 * WHY A LADDER. The operator, 2026-12-08: "Are we able to mipmap the background for the website?
 * So people can start with downloading the lowest to highest resolution gradually instead of going
 * to full resolution immediately. That way they can see something immediately instead of sitting
 * on a black screen for a long time?" Before, every page fetched one 189 KB, 2560-wide baseline
 * JPEG that paints nothing until its last byte arrives, and a phone fetched the desktop size too.
 *
 * WHAT IT WRITES
 *   - The TINY picture (64x36, about half a KB): not a file. It is written INTO web/shared/shell.js,
 *     between the `// [space-ladder]` lines, as a data: address, so it paints with the page's first
 *     frame without asking the server for anything. shell.js shows it blurred.
 *   - The STEPS, web/shared/bg/galaxy-core-<width>.jpg, 640, 1280, 1920 and 2560 wide, progressive
 *     JPEG (a progressive JPEG arrives coarse first and sharpens, where a baseline one fills in from
 *     the top). shell.js fetches the 640 step first, then the one step that fits the screen, and
 *     fades each in over the last once it is decoded. The widths shell.js knows are written into the
 *     same lines, so the script and the page cannot disagree.
 *   Any other picture in web/shared/bg/ is removed (the old single galaxy-core.jpg, and
 *   galaxy-core-hero.jpg, a tighter crop the landing page stopped using in v0.861.12 when its seam
 *   with the sitewide sky showed).
 *
 * WHY JPEG, MEASURED 2026-12-08 (sharp 0.35.5 on this crop, the 2560 step): progressive mozjpeg at
 * quality 80 is 139 KB and looks the same as the old file (side by side, at full brightness and at
 * the page's 34%); WebP is about 30% smaller at the same SSIM and AVIF about half, but neither paints
 * progressively, and both would need a JPEG copy beside them for older phones and a second path in
 * shell.js to choose. With the ladder the first sharp picture is already about 12 KB, so the saving
 * is small and the extra path is not worth carrying (Keep It Stupid Simple).
 *
 * WHY sharp, NOT ffmpeg (which this used to call): ffmpeg's JPEG encoder cannot write a progressive
 * JPEG. sharp (libvips with mozjpeg) can; it is already in package.json's devDependencies.
 *
 * Source: data/galaxy_glow_ultra.png (16384x8192, from the 25M-star catalog; gitignored, download it
 * via Settings > Graphics), falling back to the committed data/galaxy_glow.png. A worktree has no
 * ultra bake: point at the main checkout's with --source <png> (never copy it into the repo).
 *
 * Crop math (unchanged since v0.861.9): the galactic core (Sagittarius bulge; RA 266.42 deg,
 * Dec -29.0 deg) lands at u = 0.2401, v = 0.661 of the equirect (see the mapping contract in
 * assets/shaders/galaxy_glow.wgsl). At 16384x8192 that is pixel (3934, 5414). The crop frames the
 * band arcing diagonally with plenty of dark space for text. At the 2048x1024 fallback resolution
 * every number is scaled by /8.
 *
 * AFTER RUNNING: shell.js's bytes changed, so give it a fresh ?v= where a page loads it at one and
 * record it (node scripts/record-script-versions.js; scripts/tests/script-versions-web.test.js says
 * what is wrong). If a step's width stayed the same but its picture changed, also bump CACHE_NAME in
 * web/shared/sw.js: the service worker answers pictures from its cache first.
 *
 * Usage: node scripts/gen-web-galaxy-bg.js [--source <png>]
 * Held by scripts/tests/space-bg-ladder-web.test.js.
 */
'use strict';
const fs = require('fs');
const path = require('path');
const sharp = require('sharp');

const ROOT = path.resolve(__dirname, '..');
const ULTRA = path.join(ROOT, 'data', 'galaxy_glow_ultra.png');
const BASE = path.join(ROOT, 'data', 'galaxy_glow.png');
const OUT_DIR = path.join(ROOT, 'web', 'shared', 'bg');
const SHELL = path.join(ROOT, 'web', 'shared', 'shell.js');

// The ladder. TINY is inlined into shell.js; STEPS are files. All 16:9, the crop's shape.
const TINY = { width: 64, height: 36, quality: 60 };
const STEPS = [640, 1280, 1920, 2560];
const STEP_QUALITY = 80;

// The crop, in pixels of the 16384x8192 ultra bake: width, height, left, top.
const CROP = { width: 6400, height: 3600, left: 734, top: 3414 };

const argSource = process.argv.indexOf('--source');
const src = argSource > 0 ? process.argv[argSource + 1] : (fs.existsSync(ULTRA) ? ULTRA : BASE);
if (!src || !fs.existsSync(src)) {
  console.error('No source bake at ' + src);
  process.exit(1);
}

(async () => {
  const meta = await sharp(src, { limitInputPixels: false }).metadata();
  const scale = meta.width / 16384;
  if (scale < 1) {
    console.warn('Source is ' + meta.width + ' wide, not the 16384-wide ultra bake: the steps will be soft.');
    console.warn('Download the ultra bake (Settings > Graphics) for full quality.');
  }
  const r = (n) => Math.round(n * scale);
  // Crop once into a lossless copy; every size is made from it.
  const crop = await sharp(src, { limitInputPixels: false })
    .extract({ left: r(CROP.left), top: r(CROP.top), width: r(CROP.width), height: r(CROP.height) })
    .png({ compressionLevel: 0 })
    .toBuffer();

  // Clear the folder of every picture the new ladder does not name.
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const keep = new Set(STEPS.map((w) => 'galaxy-core-' + w + '.jpg'));
  for (const f of fs.readdirSync(OUT_DIR)) {
    if (!keep.has(f)) {
      fs.rmSync(path.join(OUT_DIR, f));
      console.log('removed web/shared/bg/' + f);
    }
  }

  for (const w of STEPS) {
    const file = path.join(OUT_DIR, 'galaxy-core-' + w + '.jpg');
    await sharp(crop)
      .resize(w, Math.round(w * 9 / 16))
      .jpeg({ quality: STEP_QUALITY, mozjpeg: true, progressive: true })
      .toFile(file);
    console.log('wrote web/shared/bg/galaxy-core-' + w + '.jpg  ' + fs.statSync(file).size + ' bytes');
  }

  // The tiny picture: baseline (a progressive JPEG's extra scan headers cost more than they save at
  // this size), written into shell.js.
  const tiny = await sharp(crop)
    .resize(TINY.width, TINY.height)
    .jpeg({ quality: TINY.quality, mozjpeg: true, progressive: false })
    .toBuffer();
  const lines = [
    '  // [space-ladder] Written by scripts/gen-web-galaxy-bg.js: run it again rather than edit these lines.',
    '  var SPACE_LADDER = {',
    "    tiny: 'data:image/jpeg;base64," + tiny.toString('base64') + "',",
    '    widths: [' + STEPS.join(', ') + ']',
    '  };',
    '  // [/space-ladder]',
  ].join('\n');
  const shell = fs.readFileSync(SHELL, 'utf8');
  // From the opening line to the end of the closing one, leaving that line's own ending (CRLF in a
  // Windows checkout) in place.
  const block = /^[ \t]*\/\/ \[space-ladder\][^\r\n]*\r?\n[\s\S]*?^[ \t]*\/\/ \[\/space-ladder\][^\r\n]*/m;
  if (!block.test(shell)) {
    console.error('web/shared/shell.js has no `// [space-ladder]` ... `// [/space-ladder]` lines to write into.');
    process.exit(1);
  }
  const eol = shell.includes('\r\n') ? '\r\n' : '\n';
  const updated = shell.replace(block, lines.split('\n').join(eol));
  if (updated !== shell) {
    fs.writeFileSync(SHELL, updated, 'utf8');
    console.log('wrote the tiny picture (' + tiny.length + ' bytes) and the widths into web/shared/shell.js');
    console.log('shell.js changed: give it a fresh ?v= and run node scripts/record-script-versions.js');
  } else {
    console.log('web/shared/shell.js already holds this ladder');
  }
  console.log('from ' + path.basename(src));
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
