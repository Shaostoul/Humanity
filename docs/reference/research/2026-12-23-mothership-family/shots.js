// shots.js (2026-12-24): one row for each picture of a ship or of one of its parts: which ship, what the picture shows (its file name), and where the eye stands. view.js draws them.
// Run: node shots.js <folder> [pixels wide, 2560] [how many at once, 3] [only names that start with this]. It leaves pictures that are there already.
// ship: whose sizes; draw: which of view.js' drawings; cam: p, to and fov in metres, or fit: the whole ship seen from the direction p; near: how far from the eye's target things still throw shadows; fill: how brightly the lit floors light what stands inside a ring; sun: where the light comes from
const G = require('./ships.js'), { S } = G, L = require('./link.js'), N = require('./nested.js'), D = S.ours.disc, B = G.BACK, back = D.x + G.DISC.deep;
const whole = (p, fov = 36) => ({ p, to: [0, 0, 0], fov, fit: 1 });
const shots = {
  'ours-1-bow': { ship: 'ours', draw: 'ours', what: 'our mothership, from ahead', cam: whole([-8.2, 3.1, -7.2]) },
  'ours-2-stern': { ship: 'ours', draw: 'ours', what: 'our mothership, from behind, with its docks', cam: whole([7.4, 3.3, -6.6]), sun: [0.55, 0.75, -0.6] },
  'ours-3-side': { ship: 'ours', draw: 'ours', what: 'our mothership, from the side', cam: whole([-1.2, 1.5, -10], 30) },
  'ours-4-into-the-bow': { ship: 'ours', draw: 'ours', what: 'our mothership, looking in through the open bow', cam: { p: [-3300, 900, -1500], to: [900, -120, 60], fov: 62 }, fill: 0.34 },
  'ours-5-mast': { ship: 'ours', draw: 'ours', what: 'the mast, with its mirror and the glass observatory', cam: { p: [-1010, 150, -330], to: [-430, -20, 40], fov: 60 }, near: 1300 },
  'ours-6-observatory': { ship: 'ours', draw: 'ours', what: 'the glass observatory on the tip of the mast', cam: { p: [-905, 42, -84], to: [-770, -6, 14], fov: 52 }, near: 500 },
  'ours-7-spine': { ship: 'ours', draw: 'ours', what: 'the spine, with homes all round it', cam: { p: [420, 330, -330], to: [2300, 90, 20], fov: 64 }, fill: 0.46 },
  'ours-8-towers': { ship: 'ours', draw: 'ours', what: 'the still towers between the two rings', cam: { p: [1850, 1050, -1000], to: [2800, 140, 260], fov: 68 }, fill: 0.46 },
  'ours-9-wheels': { ship: 'ours', draw: 'link', like: 'link', what: 'the great wheels between the two rings' },
  'ours-10-hoop': { ship: 'ours', draw: 'link', like: 'hoop', what: 'over the hoop, with a ring on each side' },
  'ours-11-hoop-cut-open': { ship: 'ours', draw: 'grip', like: 'grip', what: 'the hoop cut open, with its magnets and clamps' },
  'ours-12-outside': { ship: 'ours', draw: 'ours', what: 'the hull from below, with its cooling panels', cam: { p: [1500, -3050, -900], to: [3400, -2150, 60], fov: 62 }, sun: [-0.35, -0.62, -0.75] },
  'ours-13-back': { ship: 'ours', draw: 'ours', like: 'back', what: 'the back of the disc, with all of its docks', cam: { p: [9, 1.9, -2.9], to: [0, 0, 0], fov: 34, fit: (p) => p[0] > D.x - 20 } },
  'ours-14-docks': { ship: 'ours', draw: 'ours', like: 'pier', what: 'the docks, with ships 400 m long', near: 1500 },
  'ours-15-main-hub': { ship: 'ours', draw: 'ours', like: 'back', what: 'the main hub, where the eight piers meet', cam: { p: [back + 420, 330, -520], to: [back + 30, 20, 20], fov: 58 }, near: 1300 },
  'ours-16-repair-bay': { ship: 'ours', draw: 'ours', like: 'back', what: 'the repair bay, tanks and an engine bank', cam: { p: [back + 460, 1780, -760], to: [back + 20, 1330, 90], fov: 62 }, near: 1700 },
  'ours-17-rim': { ship: 'ours', draw: 'ours', like: 'back', what: 'the rim, with cooling blades, thrusters and a dish', cam: { p: [back + 700, 2300, -1500], to: [back + 30, 2050, 330], fov: 60 }, near: 2200 },
  'ours-18-disc-leaves': { ship: 'ours', draw: 'leaving', like: 'leaving', what: 'the stronger disc leaves the rings (an idea)' },
  'ours-19-stronger-disc': { ship: 'ours', draw: 'disc', like: 'disc', what: 'the stronger disc (an idea)', cam: whole([7.2, 3.2, -6]) },
  'lotus-dark': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, back: 1, dark: 1, day: [0.30, 0.30], ra: 18, milky: 1, cam: { p: [-14200, 1500, -2050], to: [5000, -20, 560], fov: 50 }, what: 'the lotus ship with no star near (an idea)' },
  // The opening shot, five stills of one camera's path. 1: from behind the ship and very far off with a long lens, the ship before the full Moon, both it and the camera in the Earth's shadow; then the camera is past its bow and looks back toward the Earth's dark side.
  // phi: how many degrees the Earth's middle stands to the left of the star (15 an hour); from: as fromStar() in view.js says; open: how far the flower is out, 0 in its sleeves to 1; shut: how far the steel petals round the bow are; day: how bright the gardens are, bow ring and stern ring
  // The second scene: the open end to the star, a very large asteroid ahead and to one side, and everybody's craft flying to it (asteroid.js). ra and lean: the middle of the Milky Way stands behind the ship, for out there any way up will do; earth: which way the Earth lies
  'asteroid': { ship: 'ours', draw: 'asteroid', like: 'sail', t: 0, day: [0.8, 0.8], ra: 17.8, lean: [33, 52], milky: 1.7, stars: 0.8, glare: 0.35, air: 0.35, sun: [-1, 0.16, -0.10], earth: [1, 0.055, 0.21], cam: { p: [-19000, 2200, 3800], to: [1000, 345, 3555], fov: 47 }, what: 'the residents\' mining craft fly to an asteroid (an idea)' },
  'opening-1-moon': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, back: 1, dark: 1, day: [0.3, 0.3], moon: [-1, -0.0532, 0.0318], stars: 0.35, cam: { p: [1900000, 100000, -60000], to: [3400, -800, 1200], fov: 1.16 }, what: 'the opening shot, 1 of 5, before the Moon (an idea)' },
  'opening-2-night': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, back: 1, phi: 4.6, air: 3, day: [0.3, 0.3], from: { km: 22, ship: [11.5, 3.2], look: [-0.5, 1.2] }, what: 'the opening shot, 2 of 5, night (an idea)' },
  'opening-3-first-light': { ship: 'ours', draw: 'sail', like: 'sail', t: 0.62, back: 1, open: 0.30, phi: 8.45, air: 2.4, flare: 2.4, day: [0.3, 0.3], from: { km: 74, ship: [27, 4.2], look: [14.2, 3] }, what: 'the opening shot, 3 of 5, first light (an idea)' },
  'opening-4-half-lit': { ship: 'ours', draw: 'sail', like: 'sail', t: 0.95, back: 1, open: 0.66, glow: 1.25, phi: 8.75, air: 3.4, flare: 2.2, day: [0.42, 0.34], from: { km: 74, ship: [27, 4.2], look: [14.2, 3] }, what: 'the opening shot, 4 of 5, half lit (an idea)' },
  'opening-5-day': { ship: 'ours', draw: 'sail', like: 'sail', t: 2.3, back: 1, open: 1, glow: 1.5, flash: [[0, 2, 1], [1, 7, 0.6]], phi: 12, air: 5, day: [1, 1], from: { km: 74, ship: [27, 4.2], look: [14.2, 3] }, what: 'the opening shot, 5 of 5, day (an idea)' },
  // The armor round the still front, its plates shut over the mast's mirror and the observatory; and the open flower from the side, a bowl 28 km across
  // A film (clip.js flower): the keels slide out of their sleeves, the film spreads, and the camera swings from beside the ship to ahead of it, where the star shines through the leaves. t in seconds, 18 of them for what takes two and a half hours
  'flower-opens': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, back: 1, glow: 1.4, day: [1, 1], open: (t) => Math.min(1, Math.max(0, (t - 0.8) / 13.5)), flash: [[0, 6, 0.8]], cam: (t) => { const u = Math.min(1, Math.max(0, t / 17)), e = u * u * (3 - 2 * u), az = (62 - 34 * e) * Math.PI / 180, d = 21000 + 34000 * Math.min(1, e * 1.25); return { p: [6500 - d * Math.cos(az), d * (0.20 + 0.10 * e), -d * Math.sin(az)], to: [2500 + 4000 * e, -200, 0], fov: 38 }; }, what: 'the flower opens (an idea)' },
  'bow-shut': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, shut: 1, day: [0.6, 0.6], cam: { p: [-9900, 3260, -6300], to: [500, -60, 350], fov: 54 }, what: 'the armor round the bow, shut (an idea)' },
  'bow-open': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, open: 1, day: [0.6, 0.6], cam: { p: [-9900, 3260, -6300], to: [500, -60, 350], fov: 54 }, what: 'the armor round the bow, open (an idea)' },
  'flower-behind': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, open: 1, day: [1, 1], cam: { p: [38000, 11000, -17000], to: [8600, 300, -1200], fov: 67 }, what: 'the open flower from behind, the harbor in its heart (an idea)' },
  'flower-side': { ship: 'ours', draw: 'sail', like: 'sail', t: 1, back: 1, open: 1, glow: 1.4, flash: [[0, 6, 0.8]], day: [1, 1], cam: { p: [-44000, 15000, -24000], to: [6500, -200, 0], fov: 38 }, what: 'the open flower from ahead and to the side (an idea)' },
  // Inside the bow ring, looking at its open end: the two spiral roads and the ribs they hang on
  'spiral-roads': { ship: 'ours', draw: 'sail', like: 'sail', t: 0, roads: 1, dark: 1, day: [0.30, 0.30], ra: 18, cam: { p: [2150, -1660, -260], to: [0, -960, 120], fov: 92 }, what: 'the two spiral roads, from inside the ring (an idea)' },
  'growing-1-bow': { ship: 'growing', draw: 'growing', what: 'the growing ship, from ahead', cam: whole([-8.2, 3.1, -7.2]) },
  'growing-2-stern': { ship: 'growing', draw: 'growing', what: 'the growing ship, from behind, with its docks', cam: whole([7.0, 3.3, -7.2]), sun: [0.45, 0.8, -0.65] },
  'growing-3-side': { ship: 'growing', draw: 'growing', what: 'the growing ship, from the side', cam: whole([-1.0, 1.3, -10], 30) },
  'growing-4-into-the-bow': { ship: 'growing', draw: 'growing', what: 'the growing ship, looking in at its three pairs of rings', cam: { p: [-2300, 1250, -2100], to: [1500, 60, 60], fov: 60 }, fill: 0.34 },
  'growing-5-first-pair': { ship: 'growing', draw: 'growing', what: 'the growing ship, its first and smallest rings', cam: { p: [-950, 900, -1650], to: [440, 60, 0], fov: 58 } },
  'growing-6-between': { ship: 'growing', draw: 'growing', what: 'the growing ship, the turning mirror between two pairs of rings', cam: { p: [2930, 1500, -1560], to: [3150, 40, 40], fov: 46 } },
  'growing-7-inside': { ship: 'growing', draw: 'growing', what: 'the growing ship, inside its newest pair of rings', cam: { p: [3420, 900, -1050], to: [5000, -60, 160], fov: 70 }, fill: 0.46 },
  'growing-8-back': { ship: 'growing', draw: 'growing', like: 'back', what: 'the back of the growing ship, with its docks', cam: { p: [9, 1.9, -2.9], to: [0, 0, 0], fov: 34, fit: (p) => p[0] > S.growing.disc.x - 20 } },
  'port-1-bow': { ship: 'port', draw: 'port', what: 'the port, from one end (an idea)', cam: whole([-8.2, 3.1, -7.2]) },
  'port-2-stern': { ship: 'port', draw: 'port', what: 'the port, from the other end (an idea)', cam: whole([7.4, 3.3, -6.6]) },
  'port-3-side': { ship: 'port', draw: 'port', what: 'the port, from the side (an idea)', cam: whole([-1.0, 1.3, -10], 30) },
  'port-4-harbor': { ship: 'port', draw: 'port', like: 'harbour', what: 'the port, looking into its harbor (an idea)', near: 1500 },
  'port-5-hall': { ship: 'port', draw: 'port', like: 'harbour', what: 'the port, ships at their berths in the hall (an idea)', cam: { p: [S.port.hall[0] + 420, 10, -14], to: [S.port.hall[0] + 1500, -40, 40], fov: 80 }, near: 1800 },
  'port-6-rings': { ship: 'port', draw: 'port', what: 'the port, homes round the harbor (an idea)', cam: { p: [-1250, 900, -1150], to: [700, 40, 60], fov: 62 }, fill: 0.34 },
  'port-7-between': { ship: 'port', draw: 'port', what: 'the port, the still towers between its two rings (an idea)', cam: { p: [330, 800, -640], to: [1000, 210, 220], fov: 70 }, fill: 0.46 },
  'factory-1-stern': { ship: 'factory', draw: 'factory', what: 'the factory ship, with an asteroid in its mouth (an idea)', cam: whole([7.6, 3.4, -7.4]) },
  'factory-2-bow': { ship: 'factory', draw: 'factory', what: 'the factory ship, from ahead (an idea)', cam: whole([-8.0, 3.0, -7.0]) },
  'factory-3-side': { ship: 'factory', draw: 'factory', what: 'the factory ship, from the side (an idea)', cam: whole([-0.8, 1.9, -10], 30) },
  'factory-4-mouth': { ship: 'factory', draw: 'factory', like: 'factory', what: 'the factory ship, its mouth and the asteroid inside (an idea)', cam: { p: [3900, 620, -1150], to: [2500, 0, 0], fov: 44 }, near: 1500 },
  'factory-5-asteroid': { ship: 'factory', draw: 'factory', like: 'factory', what: 'inside the mouth of the factory ship, behind the asteroid (an idea)', cam: { p: [2110, 215, -190], to: [2700, -70, 60], fov: 74 }, near: 900 },
  'factory-6-homes': { ship: 'factory', draw: 'factory', what: 'the factory ship, its two small rings of homes (an idea)', cam: { p: [-560, 420, -760], to: [300, 20, 0], fov: 56 }, near: 1500, sun: [-0.45, 0.62, -0.65] },
  'factory-7-wings': { ship: 'factory', draw: 'factory', what: 'the factory ship, its tanks and halls, between two of its cooling wings (an idea)', cam: { p: [760, 250, -1300], to: [1640, 20, -260], fov: 64 }, sun: [-0.25, 0.42, -0.85] },
  'nested-1-bow': { ship: 'nested', draw: 'nested', what: 'the nested ship, from ahead (an idea)', cam: whole([-8.2, 3.1, -7.2]) },
  'nested-2-stern': { ship: 'nested', draw: 'nested', what: 'the nested ship, from behind, with its docks (an idea)', cam: whole([7.4, 3.3, -6.6]), sun: [0.55, 0.75, -0.6] },
  'nested-3-side': { ship: 'nested', draw: 'nested', what: 'the nested ship, from the side (an idea)', cam: whole([-1.0, 1.3, -10], 30) },
  'nested-4-cut-open': { ship: 'nested', draw: 'nestedcut', like: 'nestedcut', what: 'the nested ship, cut open to show rings within rings (an idea)' },
  'nested-5-into-the-bow': { ship: 'nested', draw: 'nested', what: 'the nested ship, looking in at three floors, one above the other (an idea)', cam: { p: [-2500, 1500, -1900], to: [300, 260, -160], fov: 62 }, fill: 0.34 },
  'nested-6-brim': { ship: 'nested', draw: 'nested', what: 'the nested ship, its brim, the cooling ring that stands still (an idea)', cam: { p: [900, 4300, -3700], to: [2740, 2600, -500], fov: 56 } },
  'nested-7-waist': { ship: 'nested', draw: 'nested', what: 'the nested ship, its waist from inside, where its two halves meet (an idea)', cam: { p: [2270, 1120, -560], to: [2800, 180, 260], fov: 74 }, fill: 0.46 },
  'nested-8-two-floors': { ship: 'nested', draw: 'nested', what: 'the nested ship, between the outer floor and the ring above it (an idea)', cam: { p: [-560, 1960, -560], to: [900, 1800, 260], fov: 70 }, fill: 0.46 },
  'nested-9-back': { ship: 'nested', draw: 'nested', like: 'back', what: 'the back of the nested ship, with its docks (an idea)', cam: { p: [9, 1.9, -2.9], to: [0, 0, 0], fov: 34, fit: (p) => p[0] > N.ship.disc.x - 20 } },
};
module.exports = { shots };
if (require.main === module) { const { spawn } = require('child_process'), fs = require('fs'), path = require('path'), [, , dir = '.', wide = '2560', jobs = '3', only = ''] = process.argv; fs.mkdirSync(dir, { recursive: true });
  const todo = Object.entries(shots).filter(([k]) => k.startsWith(only)); let i = 0, live = 0; const next = () => { while (live < +jobs && i < todo.length) { const [k, q] = todo[i++], out = path.join(dir, `2026-12-24 ${q.what}.png`); if (fs.existsSync(out)) continue; live++; const p = spawn(process.execPath, [path.join(__dirname, 'view.js'), k, wide, out + '.part'], { stdio: 'inherit' }); p.on('exit', (c) => { live--; if (c === 0) fs.renameSync(out + '.part', out); else console.error(k + ' failed'); next(); }); } }; next(); }
