// How bright a set of pictures is, for judging a change to the light, the exposure or the tone curve
// (docs/design/lighting.md 2.8): the share of pixels at pure white and at pure black, where the picture has
// lost what was there, and the middle and the bright end of the rest. One folder, or two side by side.
// usage: node scripts/hdr-ab/brightness.js <dir> [<dir after>] [--only id,id]
const fs = require('fs');
const path = require('path');
const sharp = require(require.resolve('sharp', { paths: [path.join(__dirname, '..', '..')] }));

const args = process.argv.slice(2);
const at = args.indexOf('--only');
const only = at < 0 ? null : args.splice(at, 2)[1].split(',');

async function figures(file) {
  const { data, info } = await sharp(file).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const hist = new Uint32Array(256);
  let white = 0;
  let black = 0;
  const n = info.width * info.height;
  for (let i = 0; i < data.length; i += 3) {
    const r = data[i], g = data[i + 1], b = data[i + 2];
    if (r >= 254 && g >= 254 && b >= 254) white++;
    if (r <= 1 && g <= 1 && b <= 1) black++;
    hist[Math.round(0.2126 * r + 0.7152 * g + 0.0722 * b)]++;
  }
  const at = (share) => {
    let seen = 0;
    for (let v = 0; v < 256; v++) {
      seen += hist[v];
      if (seen >= share * n) return v;
    }
    return 255;
  };
  return { white: (100 * white) / n, black: (100 * black) / n, mid: at(0.5), high: at(0.95) };
}

(async () => {
  const dirs = args;
  const ids = fs.readdirSync(dirs[0]).filter((f) => f.endsWith('.png')).map((f) => f.slice(0, -4)).filter((id) => !only || only.includes(id));
  const say = (f) => (f ? `${f.white.toFixed(2).padStart(6)} ${f.black.toFixed(2).padStart(6)} ${String(f.mid).padStart(4)} ${String(f.high).padStart(4)}` : 'missing'.padStart(23));
  const rows = [];
  // Four pictures at a time: each is 14 MB unpacked.
  for (let i = 0; i < ids.length; i += 4) {
    rows.push(...await Promise.all(ids.slice(i, i + 4).map(async (id) => {
      const got = await Promise.all(dirs.map((d) => (fs.existsSync(path.join(d, `${id}.png`)) ? figures(path.join(d, `${id}.png`)) : null)));
      return `${id.padEnd(28)} ${got.map(say).join('  |')}`;
    })));
  }
  console.log(`${''.padEnd(28)} ${dirs.map(() => 'white% black%  mid high').join('  |')}`);
  console.log(rows.join('\n'));
})();
