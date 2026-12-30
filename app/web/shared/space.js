// SPACE BEHIND A PAGE, and the worlds in it (2026-12-25; the Roadmap, docs/design/roadmap-flight.md): gas and
// stars, a star's light, and a planet that is alive, half finished or not begun. Which there are is
// data/gui/worlds.json; their pictures are data/gui/pictures/, drawn once by scripts/gen-space-pictures.js.
// The app's twin is src/gui/widgets/space.rs. Styles: /shared/space.css.
(function (root) {
  'use strict';

  const FOLDER = '/data/gui/pictures/';
  /** A number from 0 to 1 that is always the same for the same two (space.rs `pick`). */
  function pick(n, salt) {
    let h = Math.imul(n, 0x9e3779b9) ^ Math.imul(salt, 0x85ebca6b);
    h = Math.imul(h ^ (h >>> 15), 0xc2b2ae35);
    h = Math.imul(h ^ (h >>> 13), 0x27d4eb2f);
    return ((h ^ (h >>> 16)) >>> 0) / 0xffffffff;
  }

  /** The stars over all of a canvas `w` by `h`, in `ink`. */
  function stars(g, w, h, ink) {
    g.fillStyle = ink;
    for (let n = 0; n < Math.min(1500, (w * h) / 1800); n++) {
      const x = w * pick(n, 1), y = h * pick(n, 2), big = pick(n, 3), half = big > 0.985 ? 1.3 : big > 0.9 ? 0.85 : 0.5;
      g.globalAlpha = 0.25 + 0.65 * pick(n, 4);
      g.fillRect(x - half, y - half, 2 * half, 2 * half);
      if (big > 0.992) { g.globalAlpha *= 0.3; g.fillRect(x - 7, y - 0.4, 14, 0.8); g.fillRect(x - 0.4, y - 7, 0.8, 14); }
    }
    g.globalAlpha = 1;
  }

  /** A star's light round x, y, `reach` out, in the file's colours from its middle outwards. */
  function star(g, file, x, y, reach) {
    const [white, core, glow, edge] = file.star, light = g.createRadialGradient(x, y, 0, x, y, reach);
    const clear = (c, a) => c + Math.round(a * 255).toString(16).padStart(2, '0');
    [[0, white], [0.14, core], [0.24, clear(glow, 0.75)], [0.5, clear(edge, 0.22)], [1, clear(edge, 0)]].forEach(([at, c]) => light.addColorStop(at, c));
    g.fillStyle = light;
    g.fillRect(x - reach, y - reach, 2 * reach, 2 * reach);
  }

  /** World number `n`, as far as it has come ('alive', 'half', or 'lines' in the colour of --tone). */
  function world(doc, file, n, far) {
    const half = file.worlds.filter((w) => w.half);
    if (far === 'lines') {
      const cage = doc.createElement('span');
      cage.className = 'space-world lines';
      cage.style.setProperty('--picture', 'url(' + FOLDER + file.cage + '.webp)');
      return cage;
    }
    const img = doc.createElement('img');
    img.className = 'space-world';
    img.alt = '';
    img.draggable = false;
    img.src = FOLDER + (far === 'half' ? half[n % half.length].picture + '_half' : file.worlds[n % file.worlds.length].picture) + '.webp';
    return img;
  }

  const api = { FOLDER, pick, stars, star, world };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosSpace = api;
})(typeof window !== 'undefined' ? window : globalThis);
