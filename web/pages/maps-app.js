// Moved out of web/pages/maps.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
// ============================================================================
// HumanityOS 3D Orbit Map, Galaxy to Street seamless zoom
// ============================================================================
'use strict';

// ---- DOM refs ----
const canvas = document.getElementById('map-canvas');
const ctx = canvas.getContext('2d');
const tooltip = document.getElementById('hover-tooltip');
const pageApp = document.getElementById('page-app');
const detailsBox = document.getElementById('maps-details');
const mapFooter = document.getElementById('map-footer');
// The bodies' list and the details (/pages/maps-panels.js).
const panels = window.HosMapsPanels;
/** The page's own font for what the canvas writes, as the app's map writes in its own. */
const MAP_FONT = '"Noto Sans", sans-serif';

// ---- Constants ----
const TWO_PI = Math.PI * 2;
const DEG2RAD = Math.PI / 180;
const RAD2DEG = 180 / Math.PI;
const AU_METERS = 1.496e11;
const LY_METERS = 9.461e15;
const PC_METERS = 3.086e16;
const EARTH_RADIUS = 6.371e6;
const EARTH_CIRC = 4.007e7;

// Accent color from theme tokens (canvas cannot use var() directly).
const ACCENT = (getComputedStyle(document.documentElement).getPropertyValue('--accent') || '').trim() || '#ed8c24';

// Reduced motion freezes ambient ANIMATION only (pulses, auto-rotation, orbital drift).
// The static galaxy backdrop still draws; it only moves with user input.
// (shell.js sets the attribute first: the person's choice, or the device's own while none is made.)
const REDUCED_MOTION = document.documentElement.hasAttribute('data-reduced-motion');

// ---- Words, by key (data/i18n/en.json) ----
const mapT = (k, v) => (window.i18n ? window.i18n.t(k, v) : k);
// A body built into this file carries `key`: what it is called is maps.body.<key> and its line
// maps.body.<key>_line. Its `name` is only how the code and the data files know it. A body read from
// a data file (a moon, a dwarf planet, a fleet ship) has the file's own words.
const nameOf = (o) => (o.key ? mapT('maps.body.' + o.key) : o.name);
const lineOf = (o) => (o.key ? mapT('maps.body.' + o.key + '_line') : o.desc);

// ---- Zoom state ----
// zoomLevel: 0 = galaxy, 60 = street. Continuous float.
const state = {
  zoomLevel: 0,
  panX: 0,
  panY: 0,
  // 3D orbit angles (radians)
  orbitTilt: 0.4,    // tilt from top (0 = top-down, PI/2 = edge-on)
  orbitRotation: 0,  // rotation around Y axis
  // Navigation context
  focusStar: null,
  focusPlanet: null,
  // For tile view
  tileLat: 0,
  tileLng: 0,
  // Animation
  animating: false,
  selectedObject: null,
  // The chosen body when it is none of PLANETS (an asteroid, say): drawn with its orbit while it is
  // chosen, as the app's system_view.rs draws one.
  extraBody: null,
  // What the solar system draws, by the switches at the map's top right.
  layers: { orbits: true, names: true, belts: true },
};

// Zoom thresholds
const ZOOM_GALAXY_MAX = 5;
const ZOOM_STELLAR_MIN = 3;
const ZOOM_STELLAR_MAX = 10;
const ZOOM_SYSTEM_MIN = 8;
const ZOOM_SYSTEM_MAX = 18;
const ZOOM_GLOBE_MIN = 16;
const ZOOM_GLOBE_MAX = 24;
const ZOOM_TILE_MIN = 22;

// ---- Star catalog (30 named stars with galactic x,y,z in parsecs) ----
const STARS = [
  { key: 'sol', name: 'Sol', x: 0, y: 0, z: 0, mag: -26.74, absMag: 4.83, spectral: 'G2V', color: '#fff8e7', radius: 1, temp: 5778 },
  { key: 'alpha_centauri_a', name: 'Alpha Centauri A', x: -0.50, y: -0.36, z: -1.17, mag: -0.01, absMag: 4.38, spectral: 'G2V', color: '#fff8e7', temp: 5790 },
  { key: 'alpha_centauri_b', name: 'Alpha Centauri B', x: -0.50, y: -0.36, z: -1.17, mag: 1.33, absMag: 5.71, spectral: 'K1V', color: '#ffd2a1', temp: 5260 },
  { key: 'proxima_centauri', name: 'Proxima Centauri', x: -0.47, y: -0.36, z: -1.15, mag: 11.13, absMag: 15.53, spectral: 'M5.5V', color: '#ffb56c', temp: 3042 },
  { key: 'barnards_star', name: "Barnard's Star", x: -0.01, y: -1.82, z: -0.02, mag: 9.51, absMag: 13.22, spectral: 'M4V', color: '#ffb56c', temp: 3134 },
  { key: 'sirius', name: 'Sirius', x: -1.61, y: 0.47, z: -1.05, mag: -1.46, absMag: 1.42, spectral: 'A1V', color: '#cad8ff', temp: 9940 },
  { key: 'procyon', name: 'Procyon', x: -2.05, y: -0.88, z: -0.66, mag: 0.34, absMag: 2.66, spectral: 'F5IV', color: '#f8f7ff', temp: 6530 },
  { key: 'vega', name: 'Vega', x: 0.86, y: -3.60, z: 7.11, mag: 0.03, absMag: 0.58, spectral: 'A0V', color: '#cad8ff', temp: 9602 },
  { key: 'altair', name: 'Altair', x: -2.32, y: -3.36, z: 2.04, mag: 0.76, absMag: 2.21, spectral: 'A7V', color: '#d3e0ff', temp: 7670 },
  { key: 'arcturus', name: 'Arcturus', x: -9.90, y: 3.19, z: 10.26, mag: -0.05, absMag: -0.31, spectral: 'K1.5III', color: '#ffd2a1', temp: 4286 },
  { key: 'capella', name: 'Capella', x: 2.94, y: 4.22, z: 12.17, mag: 0.08, absMag: -0.48, spectral: 'G8III', color: '#fff4e8', temp: 4970 },
  { key: 'rigel', name: 'Rigel', x: -81, y: -135, z: -241, mag: 0.13, absMag: -7.84, spectral: 'B8Ia', color: '#aabfff', temp: 12100 },
  { key: 'betelgeuse', name: 'Betelgeuse', x: -38, y: -108, z: -197, mag: 0.42, absMag: -6.05, spectral: 'M1Ia', color: '#ffb56c', temp: 3600 },
  { key: 'aldebaran', name: 'Aldebaran', x: -8.08, y: -7.38, z: 11.71, mag: 0.85, absMag: -0.63, spectral: 'K5III', color: '#ffc56c', temp: 3910 },
  { key: 'spica', name: 'Spica', x: -30.2, y: -17.5, z: 77.1, mag: 0.97, absMag: -3.55, spectral: 'B1III', color: '#aabfff', temp: 22400 },
  { key: 'antares', name: 'Antares', x: -35.8, y: -15.4, z: -145, mag: 1.09, absMag: -5.28, spectral: 'M1.5Iab', color: '#ffb56c', temp: 3660 },
  { key: 'pollux', name: 'Pollux', x: -4.89, y: 1.30, z: 9.37, mag: 1.14, absMag: 1.09, spectral: 'K0III', color: '#ffd2a1', temp: 4666 },
  { key: 'fomalhaut', name: 'Fomalhaut', x: -2.21, y: -6.06, z: -3.76, mag: 1.16, absMag: 1.72, spectral: 'A3V', color: '#d3e0ff', temp: 8590 },
  { key: 'deneb', name: 'Deneb', x: 113, y: 267, z: 431, mag: 1.25, absMag: -8.38, spectral: 'A2Ia', color: '#cad8ff', temp: 8525 },
  { key: 'regulus', name: 'Regulus', x: -11.9, y: -0.99, z: 23.4, mag: 1.40, absMag: -0.52, spectral: 'B7V', color: '#aabfff', temp: 12460 },
  { key: 'castor', name: 'Castor', x: 2.73, y: 5.50, z: 14.5, mag: 1.58, absMag: 0.59, spectral: 'A1V', color: '#cad8ff', temp: 10286 },
  { key: 'polaris', name: 'Polaris', x: 14.2, y: 50.2, z: 117, mag: 1.98, absMag: -3.64, spectral: 'F7Ib', color: '#f8f7ff', temp: 6015 },
  { key: 'tau_ceti', name: 'Tau Ceti', x: -2.73, y: -2.05, z: -1.54, mag: 3.50, absMag: 5.69, spectral: 'G8.5V', color: '#fff4e8', temp: 5344 },
  { key: 'epsilon_eridani', name: 'Epsilon Eridani', x: -1.82, y: -1.90, z: -0.99, mag: 3.73, absMag: 6.19, spectral: 'K2V', color: '#ffd2a1', temp: 5084 },
  { key: 'wolf_359', name: 'Wolf 359', x: -0.97, y: -1.89, z: 0.49, mag: 13.54, absMag: 16.64, spectral: 'M6.5V', color: '#ffb56c', temp: 2800 },
  { key: 'cygni_61_a', name: '61 Cygni A', x: 1.94, y: -2.38, z: 2.25, mag: 5.21, absMag: 7.49, spectral: 'K5V', color: '#ffd2a1', temp: 4526 },
  { key: 'ross_128', name: 'Ross 128', x: -1.39, y: -2.98, z: 0.46, mag: 11.13, absMag: 13.51, spectral: 'M4V', color: '#ffb56c', temp: 3192 },
  { key: 'luytens_star', name: "Luyten's Star", x: -0.85, y: -3.26, z: -1.55, mag: 9.86, absMag: 11.97, spectral: 'M3.5V', color: '#ffb56c', temp: 3382 },
  { key: 'canopus', name: 'Canopus', x: -19.4, y: 5.64, z: -94.2, mag: -0.74, absMag: -5.71, spectral: 'A9II', color: '#f8f7ff', temp: 7400 },
  { key: 'achernar', name: 'Achernar', x: -7.31, y: -25.1, z: -38.5, mag: 0.46, absMag: -1.46, spectral: 'B6V', color: '#aabfff', temp: 14500 },
];

// ---- Planet data ----
const PLANETS = [
  { key: 'mercury', name: 'Mercury', semiMajor: 0.387, period: 0.241, ecc: 0.206, incl: 7.0, color: '#a0a0a0', radius: 2440, mass: '3.30e23 kg', gravity: '3.7 m/s2', get atmo() { return mapT('maps.fact.atmosphere_trace'); }, temp: 167, moons: 0, type: 'maps.type_terrestrial' },
  { key: 'venus', name: 'Venus', semiMajor: 0.723, period: 0.615, ecc: 0.007, incl: 3.4, color: '#e8c87a', radius: 6052, mass: '4.87e24 kg', gravity: '8.87 m/s2', atmo: 'CO2 (96.5%), N2 (3.5%)', temp: 464, moons: 0, type: 'maps.type_terrestrial' },
  { key: 'earth', name: 'Earth', semiMajor: 1.000, period: 1.000, ecc: 0.017, incl: 0.0, color: '#4488cc', radius: 6371, mass: '5.97e24 kg', gravity: '9.81 m/s2', atmo: 'N2 (78%), O2 (21%)', temp: 15, moons: 1, type: 'maps.type_terrestrial', hasMap: true },
  { key: 'mars', name: 'Mars', semiMajor: 1.524, period: 1.881, ecc: 0.093, incl: 1.9, color: '#cc6644', radius: 3390, mass: '6.42e23 kg', gravity: '3.72 m/s2', atmo: 'CO2 (95%), N2 (2.7%)', temp: -65, moons: 2, type: 'maps.type_terrestrial' },
  { key: 'jupiter', name: 'Jupiter', semiMajor: 5.203, period: 11.86, ecc: 0.049, incl: 1.3, color: '#d4a574', radius: 69911, mass: '1.90e27 kg', gravity: '24.79 m/s2', atmo: 'H2 (90%), He (10%)', temp: -110, moons: 95, type: 'maps.type_gas_giant' },
  { key: 'saturn', name: 'Saturn', semiMajor: 9.537, period: 29.46, ecc: 0.054, incl: 2.5, color: '#e8d5a0', radius: 58232, mass: '5.68e26 kg', gravity: '10.44 m/s2', atmo: 'H2 (96%), He (3%)', temp: -140, moons: 146, type: 'maps.type_gas_giant' },
  { key: 'uranus', name: 'Uranus', semiMajor: 19.19, period: 84.01, ecc: 0.047, incl: 0.8, color: '#7ec8c8', radius: 25362, mass: '8.68e25 kg', gravity: '8.87 m/s2', atmo: 'H2 (83%), He (15%), CH4 (2%)', temp: -195, moons: 28, type: 'maps.type_ice_giant' },
  { key: 'neptune', name: 'Neptune', semiMajor: 30.07, period: 164.8, ecc: 0.009, incl: 1.8, color: '#4466dd', radius: 24622, mass: '1.02e26 kg', gravity: '11.15 m/s2', atmo: 'H2 (80%), He (19%), CH4 (1%)', temp: -200, moons: 16, type: 'maps.type_ice_giant' },
  { key: 'pluto', name: 'Pluto', semiMajor: 39.48, period: 247.9, ecc: 0.249, incl: 17.2, color: '#c8b89a', radius: 1188, mass: '1.31e22 kg', gravity: '0.62 m/s2', get atmo() { return mapT('maps.fact.atmosphere_thin', { gases: 'N2, CH4, CO' }); }, temp: -230, moons: 5, type: 'maps.type_dwarf_planet', dwarf: true },
];

PLANETS.forEach((p, i) => {
  p.startAngle = (i * 137.508 * DEG2RAD) % TWO_PI;
});

// ---- Real orbits, colours and belts (Maps increment 2, /shared/sol-orbits.js) ----
// The same files the desktop app reads: every body's orbit and map colour from
// /data/star_systems/sol.json, 20,000 real minor planets from /data/maps/belts.json
// (the Minor Planet Center's MPCORB). Until they load (or if they cannot), the
// view falls back to the placeholder spread above, and says so.
let SOL = null;
let BELTSET = null;
let beltPositions = null;
let beltPositionsT = NaN;
// The belts and orbit trails, drawn once per view into an offscreen layer.
let mapsStatic = null;
if (window.HosSol) {
  HosSol.loadSol().then((s) => {
    SOL = s;
    for (const p of PLANETS) {
      const b = s && s.bodies.get(p.solId || p.name.toLowerCase());
      if (b && b.map_color) p.color = b.map_color;
    }
    fillBodies();
    requestRender();
  }).catch(() => {});
  HosSol.loadBelts().then((b) => { BELTSET = b; requestRender(); }).catch(() => {});
}

// ---- Belt landmarks (facts from data/world/solar_system.ron) ----
const BELTS = [
  { key: 'asteroid_belt', name: 'Asteroid Belt', type: 'maps.type_belt', landmarkAU: 2.77, labelAngle: 2.4,
    get mass() { return mapT('maps.fact.mass_total', { mass: '2.39e21 kg' }); } },
  { key: 'kuiper_belt', name: 'Kuiper Belt', type: 'maps.type_belt', landmarkAU: 40, labelAngle: 5.5,
    get mass() { return mapT('maps.fact.mass_total_estimated', { mass: '3.0e22 kg' }); } },
];

// ---- Moons + dwarf planets from the repo dataset (/data/solar-system.json) ----
// The page still works from the built-in skeleton if this fetch fails.
const MOONS = [];
function formatMass(kg) {
  if (typeof kg !== 'number') return kg;
  return kg.toExponential(2).replace('e+', 'e') + ' kg';
}
fetch('/data/solar-system.json')
  .then(r => (r.ok ? r.json() : null))
  .then(data => i18n.texts('solar-system.json', data))
  .then(data => {
    if (!data) return;
    const moonById = {};
    for (const m of (data.moons || [])) moonById[m.id] = m;
    for (const p of (data.planets || [])) {
      const local = PLANETS.find(x => x.name.toLowerCase() === p.id);
      if (!local) continue;
      if (p.dayLength) local.dayLength = p.dayLength;
      if (p.temperature) local.tempRange = p.temperature;
      if (p.resources && p.resources.length) local.resources = p.resources;
      local.moonList = [];
      local.moonNames = [];
      for (const mid of (p.moons || [])) {
        const m = moonById[mid];
        if (!m) continue;
        const moon = {
          name: m.name,
          solId: mid === 'luna' ? 'moon' : mid, // sol.json's id: the name is in the reader's language
          type: 'maps.type_moon',
          get desc() { return mapT('maps.moon_of', { name: nameOf(local) }); },
          radiusKm: m.radius,
          mass: formatMass(m.mass),
          gravity: m.gravity + ' m/s2',
          orbitKm: m.orbit.semiMajor,
          periodDays: m.orbit.period,
          ecc: m.orbit.eccentricity,
          tempRange: m.temperature,
          color: m.color || '#aaaaaa',
        };
        local.moonList.push(moon);
        local.moonNames.push(m.name);
        MOONS.push(moon);
      }
    }
    for (const d of (data.dwarfPlanets || [])) {
      if (PLANETS.some(x => x.name.toLowerCase() === d.id)) continue;
      PLANETS.push({
        name: d.name,
        solId: d.id,
        semiMajor: d.orbit.semiMajor,
        period: +(d.orbit.period / 365.25).toFixed(2),
        ecc: d.orbit.eccentricity,
        incl: d.orbit.inclination,
        color: d.color,
        radius: d.radius,
        mass: formatMass(d.mass),
        type: 'maps.type_dwarf_planet',
        desc: d.description || '',
        dwarf: true,
        startAngle: (PLANETS.length * 137.508 * DEG2RAD) % TWO_PI,
      });
    }
    requestRender();
  })
  .catch(() => {});

// ---- Server fleet (/data/fleet.json; a 404 means no fleet is shown) ----
let FLEET = [];
fetch('/data/fleet.json')
  .then(r => (r.ok ? r.json() : null))
  .then(list => i18n.texts('fleet.json', list))
  .then(list => {
    if (Array.isArray(list)) { FLEET = list; requestRender(); }
  })
  .catch(() => {});

// ---- Asteroid belt ----
const ASTEROID_COUNT = 400;
const asteroids = [];
for (let i = 0; i < ASTEROID_COUNT; i++) {
  const r = 2.1 + Math.random() * 1.2;
  const angle = Math.random() * TWO_PI;
  const jitter = (Math.random() - 0.5) * 0.15;
  const zJitter = (Math.random() - 0.5) * 0.3;
  asteroids.push({ r, angle, jitter, zJitter });
}

// ---- Kuiper belt ----
const KUIPER_COUNT = 300;
const kuiperObjects = [];
for (let i = 0; i < KUIPER_COUNT; i++) {
  const r = 30 + Math.random() * 25;
  const angle = Math.random() * TWO_PI;
  const jitter = (Math.random() - 0.5) * 2;
  const zJitter = (Math.random() - 0.5) * 3;
  kuiperObjects.push({ r, angle, jitter, zJitter });
}

// ---- Galaxy spiral arm parameters ----
const GALAXY_ARMS = [
  { name: 'Perseus', startAngle: 0, color: 'rgba(120,160,255,0.15)' },
  { name: 'Sagittarius-Carina', startAngle: Math.PI * 0.5, color: 'rgba(120,160,255,0.12)' },
  { name: 'Scutum-Centaurus', startAngle: Math.PI, color: 'rgba(120,160,255,0.13)' },
  { name: 'Norma-Outer', startAngle: Math.PI * 1.5, color: 'rgba(120,160,255,0.11)' },
];
const GALAXY_PITCH = 12 * DEG2RAD;
const SOL_DISTANCE_KPC = 8.15;

const galaxyParticles = [];
GALAXY_ARMS.forEach(arm => {
  for (let i = 0; i < 600; i++) {
    const t = i / 600;
    const r = 1 + t * 14;
    const theta = arm.startAngle + Math.log(r) / Math.tan(GALAXY_PITCH);
    const spread = 0.8 * (0.5 + t * 0.5);
    const px = r * Math.cos(theta) + (Math.random() - 0.5) * spread;
    const py = r * Math.sin(theta) + (Math.random() - 0.5) * spread;
    const pz = (Math.random() - 0.5) * 0.3;
    const brightness = 0.2 + Math.random() * 0.6;
    const size = 0.5 + Math.random() * 1.5;
    galaxyParticles.push({ x: px, y: py, z: pz, brightness, size });
  }
});
for (let i = 0; i < 300; i++) {
  const r = Math.random() * 2.5;
  const theta = Math.random() * TWO_PI;
  const px = r * Math.cos(theta) * 0.7;
  const py = r * Math.sin(theta);
  const pz = (Math.random() - 0.5) * 0.5;
  const brightness = 0.5 + Math.random() * 0.5;
  galaxyParticles.push({ x: px, y: py, z: pz, brightness, size: 0.5 + Math.random() });
}

// ---- Earth continent outlines (simplified lat/lng) ----
const CONTINENTS = [
  { color: '#3a6b3a', points: [[49,-125],[60,-140],[71,-157],[62,-165],[55,-168],[51,-178],[65,170],[72,-155],[71,-100],[60,-65],[48,-55],[44,-65],[30,-82],[25,-80],[20,-88],[15,-88],[17,-100],[20,-105],[30,-115],[35,-120],[40,-124],[49,-125]] },
  { color: '#3a6b3a', points: [[12,-70],[10,-62],[5,-52],[-5,-35],[-15,-39],[-23,-41],[-34,-52],[-42,-62],[-55,-68],[-55,-72],[-46,-75],[-40,-68],[-30,-70],[-18,-70],[-5,-78],[2,-77],[7,-76],[12,-70]] },
  { color: '#4a7a4a', points: [[36,-6],[38,0],[43,5],[44,12],[40,26],[42,30],[45,37],[48,18],[50,5],[52,7],[55,12],[54,22],[56,24],[60,30],[62,25],[65,28],[71,26],[70,18],[63,10],[58,5],[56,3],[52,0],[48,-5],[44,-8],[36,-6]] },
  { color: '#4a7a4a', points: [[37,-1],[35,10],[32,32],[25,35],[15,42],[12,44],[5,42],[0,43],[-5,40],[-12,42],[-22,36],[-27,33],[-34,22],[-35,18],[-30,17],[-20,13],[-10,14],[0,10],[5,2],[5,-5],[5,-10],[10,-15],[15,-17],[20,-17],[25,-15],[30,-10],[35,-2],[37,-1]] },
  { color: '#3a6b3a', points: [[42,30],[40,50],[25,55],[25,65],[30,70],[20,90],[25,95],[22,100],[10,105],[5,104],[0,110],[10,120],[22,115],[30,120],[35,130],[40,132],[42,135],[45,140],[50,142],[52,140],[55,135],[60,130],[55,70],[55,62],[53,55],[50,42],[45,37],[42,30]] },
  { color: '#5a8a4a', points: [[-12,132],[-14,127],[-22,114],[-28,114],[-32,116],[-35,118],[-38,145],[-35,150],[-28,154],[-24,152],[-18,146],[-15,140],[-12,136],[-12,132]] },
  { color: '#e8e8e8', points: [[-65,-60],[-68,-30],[-70,0],[-72,30],[-70,60],[-68,90],[-70,120],[-72,150],[-70,180],[-68,-150],[-70,-120],[-68,-90],[-65,-60]] },
];

// ---- OSM Tile cache ----
class TileCache {
  constructor(maxSize = 250) {
    this.cache = new Map();
    this.loading = new Set();
    this.maxSize = maxSize;
  }
  getTile(z, x, y) {
    const n = Math.pow(2, z);
    x = ((x % n) + n) % n;
    const key = `${z}/${x}/${y}`;
    if (this.cache.has(key)) {
      const entry = this.cache.get(key);
      entry.lastUsed = Date.now();
      return entry.img;
    }
    if (!this.loading.has(key)) {
      this.loading.add(key);
      const img = new Image();
      img.crossOrigin = 'anonymous';
      img.onload = () => {
        this.evictIfNeeded();
        this.cache.set(key, { img, lastUsed: Date.now() });
        this.loading.delete(key);
        requestRender();
      };
      img.onerror = () => { this.loading.delete(key); };
      img.src = `https://basemaps.cartocdn.com/dark_all/${z}/${x}/${y}.png`;
    }
    return null;
  }
  evictIfNeeded() {
    while (this.cache.size >= this.maxSize) {
      let oldest = Infinity, oldestKey = null;
      for (const [k, v] of this.cache) {
        if (v.lastUsed < oldest) { oldest = v.lastUsed; oldestKey = k; }
      }
      if (oldestKey) this.cache.delete(oldestKey);
      else break;
    }
  }
}
const tileCache = new TileCache();

// ---- Galaxy sky backdrop ----
// A faint all-sky panorama (crop centered near the galactic core) drawn behind the
// map content in space-scale views. It pans with the camera yaw/pitch, so nearby
// galaxies and cosmic structure act as fixed landmarks while you spin the map.
// The picture comes the way the site's own space background does (web/shared/shell.js,
// hosSpaceSteps, 2026-12-08): the small step first, then the size this screen needs, each
// swapped in when it arrives, so the map never waits on the big file and a phone never
// fetches the largest. Until the first step arrives there is simply no backdrop.
let galaxySky = null;
(function loadGalaxySky(urls) {
  if (!urls.length) return;
  const pic = new Image();
  pic.onload = () => { galaxySky = pic; requestRender(); loadGalaxySky(urls.slice(1)); };
  pic.src = urls[0];
})(window.hosSpaceSteps ? window.hosSpaceSteps() : []);

function drawGalaxyBackdrop() {
  if (!galaxySky) return;
  const z = state.zoomLevel;
  // Space-scale views only: fade out as the street-level tile map fades in.
  let alpha = 0.25;
  if (state.focusPlanet && state.focusPlanet.hasMap && z >= ZOOM_TILE_MIN) {
    alpha *= 1 - smoothstep(ZOOM_TILE_MIN, ZOOM_TILE_MIN + 2, z);
  }
  if (alpha <= 0.005) return;

  const iw = galaxySky.naturalWidth, ih = galaxySky.naturalHeight;
  if (!iw || !ih) return;
  // Cover the viewport with margin so pitch panning never exposes an edge.
  const s = Math.max(W / iw, H / ih) * 1.3;
  const dw = iw * s, dh = ih * s;
  // Camera yaw pans the panorama horizontally; one full turn wraps one image width.
  const yawFrac = ((state.orbitRotation / TWO_PI) % 1 + 1) % 1;
  const ox = yawFrac * dw;
  // Camera pitch shifts it vertically within the overflow margin.
  const tiltFrac = Math.max(0, Math.min(1, state.orbitTilt / (Math.PI * 0.45)));
  const oy = (H - dh) * (0.25 + 0.5 * tiltFrac);

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.drawImage(galaxySky, -ox, oy, dw, dh);
  if (dw - ox < W) ctx.drawImage(galaxySky, dw - ox, oy, dw, dh);
  ctx.restore();
}

// ---- 3D projection helper ----
// Project a 3D point (x, y, z) to 2D screen using tilt and rotation.
function project3D(x, y, z, cx, cy, scale) {
  const cosTilt = Math.cos(state.orbitTilt);
  const sinTilt = Math.sin(state.orbitTilt);
  const cosRot = Math.cos(state.orbitRotation);
  const sinRot = Math.sin(state.orbitRotation);

  // Rotate around Y
  const rx = x * cosRot - z * sinRot;
  const rz = x * sinRot + z * cosRot;
  // Tilt around X
  const ry = y * cosTilt - rz * sinTilt;

  return {
    sx: cx + rx * scale,
    sy: cy + ry * scale,
    depth: rz * cosTilt + y * sinTilt
  };
}

// ---- Rendering ----
let W, H;
let renderScheduled = false;
let animationTime = 0;
let lastFrameTime = 0;

function resize() {
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  W = rect.width;
  H = rect.height;
  canvas.width = W * dpr;
  canvas.height = H * dpr;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  requestRender();
}

function requestRender() {
  if (!renderScheduled) {
    renderScheduled = true;
    requestAnimationFrame(render);
  }
}

function render(ts) {
  renderScheduled = false;
  lastFrameTime = ts;
  animationTime = ts;

  ctx.clearRect(0, 0, W, H);

  // Background: deep space gradient
  const bgGrad = ctx.createRadialGradient(W/2, H/2, 0, W/2, H/2, Math.max(W, H) * 0.7);
  bgGrad.addColorStop(0, '#0c0e18');
  bgGrad.addColorStop(1, '#040608');
  ctx.fillStyle = bgGrad;
  ctx.fillRect(0, 0, W, H);

  // Faint galaxy panorama behind everything (space-scale views only)
  drawGalaxyBackdrop();

  // Background stars
  drawBackgroundStars();

  const z = state.zoomLevel;

  if (z < ZOOM_GALAXY_MAX) {
    renderGalaxy(ctx, 1);
  }
  if (z >= ZOOM_STELLAR_MIN && z < ZOOM_STELLAR_MAX) {
    const fadeIn = smoothstep(ZOOM_STELLAR_MIN, ZOOM_STELLAR_MIN + 2, z);
    const fadeOut = 1 - smoothstep(ZOOM_STELLAR_MAX - 2, ZOOM_STELLAR_MAX, z);
    renderStellar(ctx, fadeIn * fadeOut);
  }
  if (z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX && state.focusStar) {
    const fadeIn = smoothstep(ZOOM_SYSTEM_MIN, ZOOM_SYSTEM_MIN + 2, z);
    const fadeOut = 1 - smoothstep(ZOOM_SYSTEM_MAX - 2, ZOOM_SYSTEM_MAX, z);
    renderSystem3D(ctx, fadeIn * fadeOut);
  }
  if (z >= ZOOM_GLOBE_MIN && z < ZOOM_GLOBE_MAX && state.focusPlanet) {
    const fadeIn = smoothstep(ZOOM_GLOBE_MIN, ZOOM_GLOBE_MIN + 2, z);
    const fadeOut = 1 - smoothstep(ZOOM_GLOBE_MAX - 2, ZOOM_GLOBE_MAX, z);
    renderGlobe(ctx, fadeIn * fadeOut);
  }
  if (z >= ZOOM_TILE_MIN && state.focusPlanet && state.focusPlanet.hasMap) {
    const fadeIn = smoothstep(ZOOM_TILE_MIN, ZOOM_TILE_MIN + 2, z);
    renderTiles(ctx, fadeIn);
  }

  updateView();
  updateVoyage();
  updateNeedle();

  // Continue animating for system/globe views (ambient motion; skipped under reduced motion)
  if (!REDUCED_MOTION &&
      ((z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX && state.focusStar) ||
       (z >= ZOOM_GLOBE_MIN && z < ZOOM_GLOBE_MAX && state.focusPlanet))) {
    requestRender();
  }
}

// Background star field
let bgStars = null;
function drawBackgroundStars() {
  if (!bgStars || bgStars.w !== W || bgStars.h !== H) {
    bgStars = { w: W, h: H, stars: [] };
    for (let i = 0; i < 200; i++) {
      bgStars.stars.push({
        x: Math.random() * W,
        y: Math.random() * H,
        r: 0.3 + Math.random() * 1.2,
        b: 0.2 + Math.random() * 0.6,
      });
    }
  }
  for (const s of bgStars.stars) {
    ctx.fillStyle = `rgba(200,210,240,${s.b})`;
    ctx.beginPath();
    ctx.arc(s.x, s.y, s.r, 0, TWO_PI);
    ctx.fill();
  }
}

function smoothstep(edge0, edge1, x) {
  const t = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
}

// ============================================================================
// GALAXY RENDERER (3D tilt)
// ============================================================================
/** How many pixels a thousand parsecs are in the whole galaxy, at zoom z. */
function galaxyScale(z) { return Math.min(W, H) / 35 * Math.pow(1.4, z); }

function renderGalaxy(ctx, alpha) {
  ctx.save();
  ctx.globalAlpha = alpha;

  const cx = W / 2 + state.panX;
  const cy = H / 2 + state.panY;
  const scale = galaxyScale(state.zoomLevel);

  // Central glow
  const bulgeR = 3 * scale;
  const bulgeGrad = ctx.createRadialGradient(cx, cy, 0, cx, cy, bulgeR);
  bulgeGrad.addColorStop(0, 'rgba(255,240,200,0.35)');
  bulgeGrad.addColorStop(0.3, 'rgba(255,220,160,0.15)');
  bulgeGrad.addColorStop(1, 'rgba(255,200,100,0)');
  ctx.fillStyle = bulgeGrad;
  ctx.fillRect(0, 0, W, H);

  // Draw particles with 3D tilt
  const tiltFactor = Math.cos(state.orbitTilt);
  for (const p of galaxyParticles) {
    const sx = cx + p.x * scale;
    const sy = cy + (p.y * tiltFactor + p.z * Math.sin(state.orbitTilt)) * scale;
    if (sx < -10 || sx > W + 10 || sy < -10 || sy > H + 10) continue;

    const r = p.size * Math.max(0.5, scale / 15);
    ctx.fillStyle = `rgba(180,200,255,${p.brightness * 0.7})`;
    ctx.beginPath();
    ctx.arc(sx, sy, r, 0, TWO_PI);
    ctx.fill();
  }

  // Sol marker
  const solX = cx + SOL_DISTANCE_KPC * scale;
  const solY = cy;
  const pulse = 0.7 + 0.3 * Math.sin(animationTime * 0.003);

  const solGlow = ctx.createRadialGradient(solX, solY, 0, solX, solY, 12);
  solGlow.addColorStop(0, `rgba(255,200,50,${0.8 * pulse})`);
  solGlow.addColorStop(1, 'rgba(255,200,50,0)');
  ctx.fillStyle = solGlow;
  ctx.beginPath();
  ctx.arc(solX, solY, 12, 0, TWO_PI);
  ctx.fill();

  ctx.fillStyle = '#ffcc33';
  ctx.beginPath();
  ctx.arc(solX, solY, 3, 0, TWO_PI);
  ctx.fill();

  ctx.fillStyle = '#ffcc33';
  ctx.font = '11px ' + MAP_FONT;
  ctx.textAlign = 'left';
  ctx.fillText(mapT('maps.you_are_here'), solX + 8, solY + 4);

  if (state.zoomLevel < 2) {
    ctx.fillStyle = 'rgba(200,200,255,0.5)';
    ctx.font = '14px ' + MAP_FONT;
    ctx.textAlign = 'center';
    ctx.fillText(mapT('maps.galaxy_title'), cx, cy - Math.min(W, H) / 2.3);
    ctx.font = '10px ' + MAP_FONT;
    ctx.fillText(mapT('maps.galaxy_facts'), cx, cy - Math.min(W, H) / 2.3 + 16);
  }

  ctx.restore();
  if (!REDUCED_MOTION && alpha > 0 && state.zoomLevel < 3) requestRender();
}

// ============================================================================
// STELLAR NEIGHBORHOOD RENDERER
// ============================================================================
/** How many pixels a parsec is among the stars, at zoom z. */
function stellarScale(z) { return 20 * Math.pow(1.5, z - ZOOM_STELLAR_MIN); }

function renderStellar(ctx, alpha) {
  ctx.save();
  ctx.globalAlpha = alpha;

  const cx = W / 2 + state.panX;
  const cy = H / 2 + state.panY;
  const scale = stellarScale(state.zoomLevel);
  const magCutoff = 6 + (state.zoomLevel - ZOOM_STELLAR_MIN) * 2;

  // Grid
  ctx.strokeStyle = 'rgba(100,100,150,0.1)';
  ctx.lineWidth = 0.5;
  const gridStep = Math.max(1, Math.pow(10, Math.floor(Math.log10(200 / scale))));
  for (let g = -100; g <= 100; g += gridStep) {
    const gx = cx + g * scale;
    const gy = cy + g * scale;
    if (gx > 0 && gx < W) { ctx.beginPath(); ctx.moveTo(gx, 0); ctx.lineTo(gx, H); ctx.stroke(); }
    if (gy > 0 && gy < H) { ctx.beginPath(); ctx.moveTo(0, gy); ctx.lineTo(W, gy); ctx.stroke(); }
  }

  // Every name on this map goes through one collision pass (shared/label-placer.js,
  // the twin of the app's widgets/label_placer.rs): stars brightest-first,
  // then the ring labels, so no two names print over each other (Alpha
  // Centauri A, B and Proxima share one spot on this map).
  const labels = new HosLabels.LabelPlacer({ x0: 2, y0: 2, x1: W - 2, y1: H - 2 }, HosLabels.LABEL_GAP);

  // Distance rings. Their labels are placed after the stars, so a ring's
  // "2 pc" never costs a star its name.
  ctx.strokeStyle = 'rgba(100,150,200,0.12)';
  ctx.lineWidth = 0.5;
  const rings = [];
  for (const r of [1, 2, 5, 10, 20, 50]) {
    const pr = r * scale;
    if (pr > 5 && pr < W * 2) {
      ctx.beginPath();
      ctx.arc(cx, cy, pr, 0, TWO_PI);
      ctx.stroke();
      rings.push({ pr, text: `${r} pc` }); // i18n-exempt: a unit (parsecs)
    }
  }

  // The corner's words, and the fleet's way, under the stars.
  const corner = document.getElementById('maps-voyage');
  if (!corner.hidden) labels.reserve({ x0: 0, y0: 0, x1: corner.offsetLeft + corner.offsetWidth, y1: corner.offsetTop + corner.offsetHeight });
  drawVoyage(ctx, cx, cy, scale, labels);

  // Draw stars with 3D projection; names are placed after every dot is down.
  const named = [];
  for (const star of STARS) {
    if (star.absMag > magCutoff && !star.name.startsWith('Sol')) continue;

    const p = project3D(star.x, star.z, star.y, cx, cy, scale);
    if (p.sx < -50 || p.sx > W + 50 || p.sy < -50 || p.sy > H + 50) continue;

    const sizeFactor = Math.max(1.5, 8 - star.absMag * 0.4);
    const r = sizeFactor * Math.min(1, scale / 50);

    // Glow
    const glow = ctx.createRadialGradient(p.sx, p.sy, 0, p.sx, p.sy, r * 3);
    glow.addColorStop(0, star.color);
    glow.addColorStop(0.3, star.color.replace(')', ',0.3)').replace('rgb', 'rgba'));
    glow.addColorStop(1, 'rgba(0,0,0,0)');
    ctx.fillStyle = glow;
    ctx.beginPath();
    ctx.arc(p.sx, p.sy, r * 3, 0, TWO_PI);
    ctx.fill();

    ctx.fillStyle = star.color;
    ctx.beginPath();
    ctx.arc(p.sx, p.sy, r, 0, TWO_PI);
    ctx.fill();

    if (star.absMag < 6 || scale > 60) {
      named.push({ star, x: p.sx, y: p.sy, r });
    }

    // Store screen pos for hit testing
    star._sx = p.sx;
    star._sy = p.sy;
    star._sr = r;
  }

  // Brightest first (Sol, at magnitude -26.7, always keeps its name); every
  // labelled dot is reserved so a name never covers another labelled star.
  named.sort((a, b) => a.star.mag - b.star.mag);
  for (const n of named) {
    labels.reserveExact({ x0: n.x - n.r, y0: n.y - n.r, x1: n.x + n.r, y1: n.y + n.r });
  }
  ctx.fillStyle = 'rgba(220,220,240,0.8)';
  ctx.textAlign = 'left';
  ctx.textBaseline = 'top';
  for (const n of named) {
    ctx.font = '10px ' + MAP_FONT;
    const w = ctx.measureText(nameOf(n.star)).width;
    const spot = labels.place(HosLabels.pointCandidates(n.x, n.y, n.r, w, 12, 3));
    if (spot) ctx.fillText(nameOf(n.star), spot.x0, spot.y0);
  }

  // Ring labels: just outside the ring where it crosses the horizontal
  // (right, where they always sat, then left), else just inside it at the
  // top or bottom. A ring with no clear spot goes unlabelled.
  ctx.fillStyle = 'rgba(100,150,200,0.3)';
  ctx.font = '9px ' + MAP_FONT;
  for (const ring of rings) {
    const w = ctx.measureText(ring.text).width, h = 11;
    const spot = labels.place([
      { x0: cx + ring.pr + 3, y0: cy - 3 - h, x1: cx + ring.pr + 3 + w, y1: cy - 3 },
      { x0: cx - ring.pr - 3 - w, y0: cy - 3 - h, x1: cx - ring.pr - 3, y1: cy - 3 },
      { x0: cx - w / 2, y0: cy - ring.pr + 3, x1: cx + w / 2, y1: cy - ring.pr + 3 + h },
      { x0: cx - w / 2, y0: cy + ring.pr - 3 - h, x1: cx + w / 2, y1: cy + ring.pr - 3 },
    ]);
    if (spot) ctx.fillText(ring.text, spot.x0, spot.y0);
  }

  ctx.restore();
}

// ============================================================================
// 3D SOLAR SYSTEM RENDERER
// ============================================================================
function renderSystem3D(ctx, alpha) {
  const DRAWN = state.extraBody ? PLANETS.concat(state.extraBody) : PLANETS;
  const orbitOf = (p) => (SOL ? SOL.orbits.get(p.solId || p.name.toLowerCase()) : null);
  ctx.save();
  ctx.globalAlpha = alpha;

  const cx = W / 2 + state.panX;
  const cy = H / 2 + state.panY;
  const baseScale = 30 * Math.pow(1.4, state.zoomLevel - ZOOM_SYSTEM_MIN);

  function auToPixels(au) {
    return Math.log2(1 + au * 4) * baseScale;
  }

  const cosTilt = Math.cos(state.orbitTilt);
  const sinTilt = Math.sin(state.orbitTilt);

  // ── Maps increment 2: the app's look on the web (src/gui/pages/maps/system_view.rs).
  //    Every body at its REAL place on today's date (sol.json through
  //    /shared/sol-orbits.js), its real colour, lit on the side facing the Sun;
  //    orbits that fade behind their bodies; the real belts as dust; the Sun's
  //    glare; names placed so none overlap. Distances are compressed (the log
  //    scale above), the app's Diagram mode, and the view says so. ──
  const HS = window.HosSol;
  const css = getComputedStyle(document.documentElement);
  const cssVar = (name, fallback) => (css.getPropertyValue(name) || '').trim() || fallback;
  const tSec = HS ? HS.secondsSinceJ2000() : 0;
  // An ecliptic AU position (x to the March equinox, z to ecliptic north) on
  // the canvas: its distance from the Sun through the log scale, north up.
  function toScreen(p) {
    const r = Math.hypot(p[0], p[1], p[2]);
    const k = r > 0 ? auToPixels(r) / r : 0;
    const x3 = p[0] * k;
    const z3 = -p[1] * k;
    const y3 = -p[2] * k;
    return { sx: cx + x3, sy: cy + z3 * cosTilt + y3 * sinTilt, depth: z3 * sinTilt };
  }
  const labels = window.HosLabels ? new HosLabels.LabelPlacer({ x0: 2, y0: 2, x1: W - 2, y1: H - 2 }, HosLabels.LABEL_GAP) : null;

  // The Sun: its glare (the eye's point-spread, the app's bodies::glare_at)
  // and a limb-darkened disc.
  const sunR = Math.max(6, baseScale * 0.18);
  const degPerPx = 60 / Math.max(H, 1);
  const glareR = Math.min(30 / degPerPx, Math.max(W, H));
  // A stop's place on the gradient is a share from 0 to 1, and addColorStop refuses anything
  // outside it with an IndexSizeError. Worked out as (rr - sunR) / (glareR - sunR), the last stop
  // came to 1.0000000000000002 on about one canvas height in 25 at any one zoom step, and on a
  // third of heights at one step or another on the way in (402 px at 6.1 AU/px, for one): the
  // throw stopped the frame, the map went blank and the page showed its error note
  // (BUG-589, GitHub #52). So each share is held to 0..1, the last is exactly 1, and when a short
  // canvas zoomed in leaves the glare no wider than the disc there is no glare ring to draw.
  if (glareR > sunR) {
    const sunGlow = ctx.createRadialGradient(cx, cy, sunR, cx, cy, glareR);
    for (let i = 0; i <= 12; i++) {
      const f = i / 12;
      const rr = sunR * Math.pow(glareR / sunR, f);
      const g = HS ? HS.glareAt((rr - sunR) * degPerPx + 0.25) : (1 - f) * 0.5;
      const at = i === 12 ? 1 : Math.min(1, Math.max(0, (rr - sunR) / (glareR - sunR)));
      sunGlow.addColorStop(at, `rgba(255,244,234,${(i === 12 ? 0 : g).toFixed(3)})`);
    }
    ctx.fillStyle = sunGlow;
    ctx.beginPath();
    ctx.arc(cx, cy, glareR, 0, TWO_PI);
    ctx.fill();
  }
  const limb = ctx.createRadialGradient(cx, cy, 0, cx, cy, sunR);
  limb.addColorStop(0, '#fffaf2');
  limb.addColorStop(1, '#d8c8b0');
  ctx.fillStyle = limb;
  ctx.beginPath();
  ctx.arc(cx, cy, sunR, 0, TWO_PI);
  ctx.fill();
  if (labels) labels.reserveExact({ x0: cx - sunR, y0: cy - sunR, x1: cx + sunR, y1: cy + sunR });

  // The belts and the orbit trails change only with the view and, slowly,
  // with the date, so they are drawn once into an offscreen layer and reused
  // while neither moves (the page redraws every frame for its animation, and
  // drawing 20,000 points and the trails each frame cost about 12 ms).
  if (BELTSET && (!beltPositions || !(Math.abs(tSec - beltPositionsT) <= 6 * 3600))) {
    // Moved to today only when the clock has moved six hours (belts.rs).
    beltPositions = HS.propagateBelts(BELTSET, tSec);
    beltPositionsT = tSec;
  }
  const layerKey = [W, H, cx, cy, baseScale, state.orbitTilt, Math.floor(tSec / 600), !!SOL, !!BELTSET, beltPositionsT, state.layers.orbits, state.layers.belts, state.extraBody && state.extraBody.name].join('|');
  if (!mapsStatic || mapsStatic.key !== layerKey) {
    const dpr = window.devicePixelRatio || 1;
    const off = (mapsStatic && mapsStatic.canvas) || document.createElement('canvas');
    off.width = Math.max(1, Math.round(W * dpr));
    off.height = Math.max(1, Math.round(H * dpr));
    const sctx = off.getContext('2d');
    sctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    sctx.clearRect(0, 0, W, H);
    // The belts: the real minor planets' dust, a pixel each, rock or ice.
    if (!state.layers.belts) {
      // switched off
    } else if (BELTSET && beltPositions) {
      const tones = BELTSET.classes.map((c) => (c.tone === 'ice' ? cssVar('--map-belt-outer', 'rgba(158,189,224,0.55)') : cssVar('--map-belt', 'rgba(209,189,158,0.55)')));
      for (let c = 0; c < tones.length; c++) {
        sctx.fillStyle = tones[c];
        for (let i = 0; i < BELTSET.n; i++) {
          if (BELTSET.cls[i] !== c) continue;
          const s = toScreen([beltPositions[i * 3], beltPositions[i * 3 + 1], beltPositions[i * 3 + 2]]);
          if (s.sx < 0 || s.sx > W || s.sy < 0 || s.sy > H) continue;
          sctx.fillRect(s.sx - 0.6, s.sy - 0.6, 1.2, 1.2);
        }
      }
    } else {
      sctx.fillStyle = cssVar('--map-belt', 'rgba(150,140,120,0.3)');
      for (const a of asteroids) {
        const r = auToPixels(a.r + a.jitter);
        const sx = cx + r * Math.cos(a.angle);
        const sy = cy + r * Math.sin(a.angle) * cosTilt + a.zJitter * baseScale * 0.15 * sinTilt;
        if (sx < -5 || sx > W + 5 || sy < -5 || sy > H + 5) continue;
        sctx.fillRect(sx - 0.5, sy - 0.5, 1, 1);
      }
    }
    // The orbit trails: bright at the body, fading to a faint line half an
    // orbit behind it (orbits.rs trail_alpha), the body itself a vertex.
    // Segments are gathered by brightness (16 steps) into one path each, so a
    // redraw strokes a few dozen paths, not a thousand segments.
    if (SOL && state.layers.orbits) {
      const styles = [
        { colour: cssVar('--map-orbit-planet', 'rgba(107,148,219,0.85)'), width: 1.2, paths: [] },
        { colour: cssVar('--map-orbit-minor', 'rgba(179,148,107,0.7)'), width: 0.8, paths: [] },
      ];
      for (const planet of DRAWN) {
        const orb = orbitOf(planet);
        if (!orb) continue;
        const st = styles[planet.dwarf ? 1 : 0];
        const E0 = HS.eccentricAnomalyAt(orb, tSec);
        const M0 = E0 - orb.e * Math.sin(E0);
        const N = 160;
        let prev = toScreen(HS.orbitPoint(orb, E0, tSec));
        for (let k = 1; k <= N; k++) {
          const E = E0 + (k / N) * TWO_PI;
          const behind = 1 - (E - orb.e * Math.sin(E) - M0) / TWO_PI;
          const t = Math.max(0, 1 - behind / 0.5);
          const level = Math.round((0.22 + 0.78 * Math.pow(t, 1.3)) * 15);
          const next = toScreen(HS.orbitPoint(orb, E, tSec));
          const p = st.paths[level] || (st.paths[level] = new Path2D());
          p.moveTo(prev.sx, prev.sy);
          p.lineTo(next.sx, next.sy);
          prev = next;
        }
      }
      for (const st of styles) {
        sctx.strokeStyle = st.colour;
        sctx.lineWidth = st.width;
        st.paths.forEach((p, level) => {
          if (!p) return;
          sctx.globalAlpha = level / 15;
          sctx.stroke(p);
        });
      }
      sctx.globalAlpha = 1;
    }
    mapsStatic = { key: layerKey, canvas: off };
  }
  ctx.drawImage(mapsStatic.canvas, 0, 0, W, H);

  // Planets: the real place when sol.json is in, else the old spread.
  const yearFraction = (Date.now() / 1000 / 86400 / 365.25);
  const renderOrder = [];
  for (const planet of DRAWN) {
    const orb = orbitOf(planet);
    let px, py, depth, orbitR;
    if (orb) {
      const s = toScreen(HS.positionAU(orb, tSec));
      px = s.sx; py = s.sy; depth = s.depth;
      orbitR = auToPixels(orb.a);
    } else {
      orbitR = auToPixels(planet.semiMajor);
      const inclRad = (planet.incl || 0) * DEG2RAD;
      const angle = planet.startAngle + (yearFraction / planet.period) * TWO_PI;
      const x3 = orbitR * Math.cos(angle);
      const z3 = orbitR * Math.sin(angle) * Math.cos(inclRad);
      const y3 = orbitR * Math.sin(angle) * Math.sin(inclRad);
      px = cx + x3; py = cy + z3 * cosTilt + y3; depth = z3 * sinTilt;
      ctx.strokeStyle = `rgba(100,120,160,${planet.dwarf ? 0.15 : 0.25})`;
      ctx.lineWidth = planet.dwarf ? 0.5 : 0.8;
      ctx.beginPath();
      ctx.ellipse(cx, cy, orbitR, orbitR * cosTilt, 0, 0, TWO_PI);
      ctx.stroke();
    }
    const planetR = Math.max(3, Math.min(14, Math.log2(planet.radius / 1000 + 1) * 3));
    renderOrder.push({ planet, px, py, planetR, depth, orbitR });
  }

  // Sort by depth for proper occlusion
  renderOrder.sort((a, b) => a.depth - b.depth);

  // Moons resolve once zoomed in enough to separate them from the planet disc
  const showMoons = state.zoomLevel >= ZOOM_SYSTEM_MIN + 4;
  const dayNumber = Date.now() / 86400000;

  for (const { planet, px, py, planetR } of renderOrder) {
    // Saturn rings
    if (planet.name === 'Saturn') {
      ctx.strokeStyle = 'rgba(210,190,140,0.5)';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.ellipse(px, py, planetR * 2.2, planetR * 0.8 * cosTilt, -0.3, 0, TWO_PI);
      ctx.stroke();
    }
    // The disc, lit on the side facing the Sun (seen from above, a planet
    // is half lit, its terminator square to the line to the Sun), in its
    // real colour through the app's exposure curve.
    const col = HS ? HS.iconColours(planet.color) : { lit: planet.color, night: '#111' };
    ctx.fillStyle = col.night;
    ctx.beginPath();
    ctx.arc(px, py, planetR, 0, TWO_PI);
    ctx.fill();
    const toSun = Math.atan2(cy - py, cx - px);
    ctx.fillStyle = col.lit;
    ctx.beginPath();
    ctx.arc(px, py, planetR, toSun - Math.PI / 2, toSun + Math.PI / 2);
    ctx.closePath();
    ctx.fill();
    if (labels) labels.reserveExact({ x0: px - planetR, y0: py - planetR, x1: px + planetR, y1: py + planetR });

    planet._sx = px;
    planet._sy = py;
    planet._sr = planetR;

    // Moons (real data from /data/solar-system.json), exaggerated orbit spacing
    if (planet.moonList && planet.moonList.length) {
      if (showMoons) {
        for (let mi = 0; mi < planet.moonList.length; mi++) {
          const moon = planet.moonList[mi];
          const mr = planetR + 7 + mi * 5;
          const ma = (dayNumber / moon.periodDays) * TWO_PI + mi * 1.9;
          const msx = px + mr * Math.cos(ma);
          const msy = py + mr * Math.sin(ma) * cosTilt;
          const dotR = Math.max(1, Math.min(2.5, Math.log2(moon.radiusKm / 300 + 1.5)));
          const mb = SOL && SOL.bodies.get(String(moon.name).toLowerCase());
          ctx.fillStyle = mb && mb.map_color ? HS.iconColours(mb.map_color).lit : moon.color;
          ctx.beginPath();
          ctx.arc(msx, msy, dotR, 0, TWO_PI);
          ctx.fill();
          moon._sx = msx;
          moon._sy = msy;
          moon._sr = dotR;
        }
      } else {
        for (const moon of planet.moonList) moon._sx = undefined;
      }
    }
  }

  // Names, through the label placer (the twin of the app's): the Sun first,
  // then the planets bigger on screen first, then dwarf planets; a name with
  // no clear spot is left out rather than printed over another.
  ctx.font = `${cssVar('--map-label-size', '12.5px')} ${MAP_FONT}`;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'top';
  const named = [{ name: mapT('maps.body.sun'), x: cx, y: cy, r: sunR, minor: false }].concat(
    renderOrder
      .slice()
      .sort((a, b) => (a.planet.dwarf ? 1 : 0) - (b.planet.dwarf ? 1 : 0) || b.planetR - a.planetR)
      .map((o) => ({ name: nameOf(o.planet), x: o.px, y: o.py, r: o.planetR, minor: !!o.planet.dwarf }))
  );
  for (const n of state.layers.names ? named : []) {
    const w = ctx.measureText(n.name).width;
    const h = 13;
    const spot = labels ? labels.place(HosLabels.pointCandidates(n.x, n.y, n.r, w, h, 3)) : { x0: n.x - w / 2, y0: n.y - n.r - h - 4 };
    if (!spot) continue;
    ctx.fillStyle = cssVar('--map-label-halo', 'rgba(0,0,0,0.8)');
    for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) ctx.fillText(n.name, spot.x0 + dx, spot.y0 + dy);
    ctx.fillStyle = n.minor ? cssVar('--map-label-minor', '#a3a8b8') : cssVar('--map-label', '#e0e3ed');
    ctx.fillText(n.name, spot.x0, spot.y0);
  }
  ctx.textBaseline = 'alphabetic';
  // Belt landmarks (clickable labels; facts from data/world/solar_system.ron)
  for (const belt of BELTS) {
    const br = auToPixels(belt.landmarkAU);
    const bx = cx + br * Math.cos(belt.labelAngle);
    const by = cy + br * Math.sin(belt.labelAngle) * cosTilt;
    if (!state.layers.belts || br < 50 || bx < 20 || bx > W - 20 || by < 20 || by > H - 20) {
      belt._sx = undefined;
      continue;
    }
    ctx.fillStyle = 'rgba(170,160,140,0.55)';
    ctx.font = 'italic 10px ' + MAP_FONT;
    ctx.textAlign = 'center';
    ctx.fillText(nameOf(belt), bx, by - 4);
    belt._sx = bx;
    belt._sy = by;
  }

  // Server fleet markers (/data/fleet.json), anchored to the body they orbit
  if (state.focusStar && state.focusStar.name === 'Sol' && FLEET.length) {
    for (const ship of FLEET) {
      const host = PLANETS.find(p => p.name.toLowerCase() === String(ship.orbit_body || '').toLowerCase());
      if (!host || host._sx === undefined) { ship._sx = undefined; continue; }
      const hr = Math.max(6, host._sr || 6);
      const fx = host._sx + hr + 12;
      const fy = host._sy - hr - 10;
      // Leader line from the planet to the marker
      ctx.strokeStyle = 'rgba(220,220,240,0.35)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(host._sx + hr * 0.7, host._sy - hr * 0.7);
      ctx.lineTo(fx - 4, fy + 4);
      ctx.stroke();
      // Ship glyph: small accent diamond
      ctx.fillStyle = ACCENT;
      ctx.beginPath();
      ctx.moveTo(fx, fy - 5);
      ctx.lineTo(fx + 4, fy);
      ctx.lineTo(fx, fy + 5);
      ctx.lineTo(fx - 4, fy);
      ctx.closePath();
      ctx.fill();
      ctx.font = '10px ' + MAP_FONT;
      ctx.textAlign = 'left';
      ctx.fillText(mapT('maps.ship_status', { name: ship.name, status: ship.status }), fx + 8, fy + 3);
      ship._sx = fx;
      ship._sy = fy;
    }
  } else {
    for (const ship of FLEET) ship._sx = undefined;
  }

  ctx.restore();
}

// ============================================================================
// GLOBE RENDERER
// ============================================================================
function renderGlobe(ctx, alpha) {
  ctx.save();
  ctx.globalAlpha = alpha;

  const planet = state.focusPlanet;
  if (!planet) { ctx.restore(); return; }

  const cx = W / 2 + state.panX;
  const cy = H / 2 + state.panY;
  const globeR = Math.min(W, H) * 0.35 * Math.pow(1.2, state.zoomLevel - ZOOM_GLOBE_MIN);
  const rotAngle = animationTime * 0.0001;

  if (planet.name === 'Earth') {
    const oceanGrad = ctx.createRadialGradient(cx - globeR * 0.3, cy - globeR * 0.3, 0, cx, cy, globeR);
    oceanGrad.addColorStop(0, '#3366aa');
    oceanGrad.addColorStop(1, '#1a3366');
    ctx.fillStyle = oceanGrad;
    ctx.beginPath();
    ctx.arc(cx, cy, globeR, 0, TWO_PI);
    ctx.fill();

    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, globeR, 0, TWO_PI);
    ctx.clip();

    for (const cont of CONTINENTS) {
      ctx.fillStyle = cont.color;
      ctx.beginPath();
      let first = true;
      for (const [lat, lng] of cont.points) {
        const adjLng = lng * DEG2RAD + rotAngle;
        const latR = lat * DEG2RAD;
        const cosLat = Math.cos(latR);
        const x = cx + globeR * cosLat * Math.sin(adjLng);
        const y = cy - globeR * Math.sin(latR);
        const vis = Math.cos(latR) * Math.cos(adjLng);
        if (vis < -0.1) continue;
        if (first) { ctx.moveTo(x, y); first = false; }
        else ctx.lineTo(x, y);
      }
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();
  } else {
    const grad = ctx.createRadialGradient(cx - globeR * 0.3, cy - globeR * 0.3, 0, cx, cy, globeR);
    grad.addColorStop(0, lightenColor(planet.color, 40));
    grad.addColorStop(0.7, planet.color);
    grad.addColorStop(1, darkenColor(planet.color, 60));
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.arc(cx, cy, globeR, 0, TWO_PI);
    ctx.fill();

    // Mars features
    if (planet.name === 'Mars') {
      ctx.fillStyle = 'rgba(180,90,40,0.3)';
      for (let i = 0; i < 8; i++) {
        const a = rotAngle + i * 0.8;
        const lat = Math.sin(i * 1.7) * 0.6;
        const fx = cx + globeR * 0.6 * Math.cos(lat) * Math.sin(a);
        const fy = cy - globeR * 0.5 * Math.sin(lat + i * 0.3);
        const fr = globeR * (0.05 + Math.abs(Math.sin(i * 2.3)) * 0.1);
        if (Math.cos(lat) * Math.cos(a) > 0) {
          ctx.beginPath(); ctx.arc(fx, fy, fr, 0, TWO_PI); ctx.fill();
        }
      }
      ctx.fillStyle = 'rgba(220,220,230,0.5)';
      ctx.beginPath(); ctx.ellipse(cx, cy - globeR * 0.92, globeR * 0.2, globeR * 0.08, 0, 0, TWO_PI); ctx.fill();
      ctx.beginPath(); ctx.ellipse(cx, cy + globeR * 0.94, globeR * 0.15, globeR * 0.06, 0, 0, TWO_PI); ctx.fill();
    }

    // Jupiter bands
    if (planet.name === 'Jupiter') {
      ctx.save();
      ctx.beginPath(); ctx.arc(cx, cy, globeR, 0, TWO_PI); ctx.clip();
      for (let i = -5; i <= 5; i++) {
        const by = cy + i * globeR * 0.14;
        const bw = Math.sqrt(Math.max(0, globeR * globeR - (by - cy) * (by - cy)));
        ctx.fillStyle = i % 2 === 0 ? 'rgba(180,140,90,0.2)' : 'rgba(210,170,110,0.15)';
        ctx.fillRect(cx - bw, by - globeR * 0.05, bw * 2, globeR * 0.1);
      }
      const grsx = cx + globeR * 0.3 * Math.cos(rotAngle * 2);
      if (Math.cos(rotAngle * 2) > 0) {
        ctx.fillStyle = 'rgba(200,100,60,0.4)';
        ctx.beginPath(); ctx.ellipse(grsx, cy + globeR * 0.22, globeR * 0.12, globeR * 0.08, 0.1, 0, TWO_PI); ctx.fill();
      }
      ctx.restore();
    }

    // Saturn rings
    if (planet.name === 'Saturn') {
      ctx.strokeStyle = 'rgba(210,190,140,0.4)';
      for (let r = 1.3; r < 2.2; r += 0.15) {
        ctx.lineWidth = 3;
        ctx.beginPath(); ctx.ellipse(cx, cy, globeR * r, globeR * r * 0.3, 0, 0, Math.PI); ctx.stroke();
      }
    }
  }

  // Atmosphere
  const atmoColor = planet.name === 'Earth' ? '100,180,255' :
                    planet.name === 'Mars' ? '200,140,100' :
                    planet.name === 'Venus' ? '220,200,150' : '150,170,200';
  const atmoGrad = ctx.createRadialGradient(cx, cy, globeR * 0.95, cx, cy, globeR * 1.15);
  atmoGrad.addColorStop(0, `rgba(${atmoColor},0.15)`);
  atmoGrad.addColorStop(0.5, `rgba(${atmoColor},0.08)`);
  atmoGrad.addColorStop(1, `rgba(${atmoColor},0)`);
  ctx.fillStyle = atmoGrad;
  ctx.beginPath();
  ctx.arc(cx, cy, globeR * 1.15, 0, TWO_PI);
  ctx.fill();

  ctx.fillStyle = 'rgba(220,220,240,0.8)';
  ctx.font = '14px ' + MAP_FONT;
  ctx.textAlign = 'center';
  ctx.fillText(nameOf(planet), cx, cy - globeR - 20);

  if (planet.name === 'Earth' && state.zoomLevel < ZOOM_TILE_MIN) {
    ctx.fillStyle = 'rgba(200,200,220,0.4)';
    ctx.font = '11px ' + MAP_FONT;
    ctx.fillText(mapT('maps.keep_zooming'), cx, cy + globeR + 30);
  }

  ctx.restore();
  if (!REDUCED_MOTION) requestRender();
}

// ============================================================================
// TILE MAP RENDERER
// ============================================================================
function renderTiles(ctx, alpha) {
  ctx.save();
  ctx.globalAlpha = alpha;

  const tileZoom = Math.max(0, Math.min(19, Math.floor(state.zoomLevel - ZOOM_TILE_MIN + 2)));
  const n = Math.pow(2, tileZoom);
  const tileScreenSize = 256 * Math.pow(1.3, state.zoomLevel - ZOOM_TILE_MIN);

  const latRad = state.tileLat * DEG2RAD;
  const centerTileX = (state.tileLng + 180) / 360 * n;
  const centerTileY = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n;

  const cx = W / 2 + state.panX;
  const cy = H / 2 + state.panY;
  const tilesX = Math.ceil(W / tileScreenSize) + 2;
  const tilesY = Math.ceil(H / tileScreenSize) + 2;
  const startTileX = Math.floor(centerTileX - tilesX / 2);
  const startTileY = Math.floor(centerTileY - tilesY / 2);

  for (let dy = -1; dy <= tilesY; dy++) {
    for (let dx = -1; dx <= tilesX; dx++) {
      const tx = startTileX + dx;
      const ty = startTileY + dy;
      if (ty < 0 || ty >= n) continue;

      const screenX = cx + (tx - centerTileX) * tileScreenSize;
      const screenY = cy + (ty - centerTileY) * tileScreenSize;
      if (screenX > W + tileScreenSize || screenX + tileScreenSize < 0) continue;
      if (screenY > H + tileScreenSize || screenY + tileScreenSize < 0) continue;

      const img = tileCache.getTile(tileZoom, tx, ty);
      if (img) {
        ctx.drawImage(img, screenX, screenY, tileScreenSize, tileScreenSize);
      } else {
        ctx.fillStyle = '#151515';
        ctx.fillRect(screenX, screenY, tileScreenSize, tileScreenSize);
        ctx.strokeStyle = '#222';
        ctx.strokeRect(screenX, screenY, tileScreenSize, tileScreenSize);
      }
    }
  }

  ctx.restore();
}

// ============================================================================
// UI helpers
// ============================================================================
/** Is the ship's plan open over the map? */
function shipOpen() { return document.getElementById('ship-plan').classList.contains('open'); }

/** Which of the page's views the zoom is at: the Earth's surface, the solar system (its planets close
 *  to as well), or the stars. */
function viewAt(z) {
  if (z >= ZOOM_TILE_MIN && state.focusPlanet && state.focusPlanet.hasMap) return 'planet';
  return z >= ZOOM_SYSTEM_MIN ? 'system' : 'galaxy';
}

let shownView = null, shownFooter = null;
/** Say where the zoom has come to, or that the ship's plan is open: the view's button, the columns
 *  beside the map, the words on how it is driven and the line at the map's foot. */
function updateView() {
  const view = shipOpen() ? 'ship' : viewAt(state.zoomLevel);
  if (view !== shownView) {
    // What is not a body of the solar system (a star, say) is left with the view it was chosen in.
    if (shownView && state.selectedObject && !solBody(state.selectedObject)) closeInfo();
    shownView = view;
    pageApp.dataset.view = view;
    document.querySelectorAll('[data-map-view]').forEach((b) => {
      const on = b.dataset.mapView === view;
      b.classList.toggle('active', on);
      if (on) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current');
    });
    const words = document.getElementById('maps-controls-words');
    words.setAttribute('data-i18n', 'maps.controls_' + view);
    words.textContent = mapT('maps.controls_' + view);
  }
  // Close to a planet there are no orbits, names or belts to switch.
  const whole = view === 'system' && state.zoomLevel < ZOOM_SYSTEM_MAX;
  document.getElementById('maps-layers').hidden = !whole;
  const place = [state.focusStar && nameOf(state.focusStar), state.focusPlanet && nameOf(state.focusPlanet), getScaleText()].filter(Boolean).join(' · ');
  const lines = view === 'ship' ? [] : view === 'planet' ? [place + ' · &copy; <a href="https://www.openstreetmap.org/copyright" target="_blank">OpenStreetMap</a> contributors, &copy; <a href="https://carto.com/" target="_blank">CARTO</a>'] // i18n-exempt: the credit the map's makers ask for, in their words
    : view === 'system' ? [place + (whole ? ' · ' + mapT(SOL ? 'maps.compressed' : 'maps.loading_orbits') : ''), mapT('maps.help_system')]
      : [place];
  const html = lines.map((l) => '<span>' + l + '</span>').join('');
  if (html !== shownFooter) { shownFooter = html; mapFooter.innerHTML = html; }
}

// ---- The fleet's way (shared/fleet-voyage.js; /data/fleet/voyage.json; a file that is not there means no line) ----
let voyage = null;
fetch('/data/fleet/voyage.json').then((r) => (r.ok ? r.json() : null)).then((file) => {
  const ly = HosHomeNeedle.LY_PER_PC;
  voyage = file && HosFleetVoyage.route(file, (star) => {
    const s = STARS.find((o) => o.name === star.star || o.name === star.also);
    return s && [s.x * ly, s.y * ly, s.z * ly];
  });
  requestRender();
}).catch(() => {});

/** The line from Sol to the next star, flown and still to fly, its stops, and a ring round where the fleet is. */
function drawVoyage(ctx, cx, cy, scale, labels) {
  if (!voyage) return;
  const at = voyage.places.map((p) => project3D(p.at[0], p.at[2], p.at[1], cx, cy, scale / HosHomeNeedle.LY_PER_PC));
  ctx.save();
  ctx.strokeStyle = ctx.fillStyle = cssVar('--accent', '#ff8811');
  for (let i = 1; i < at.length; i++) {
    const flown = i <= voyage.here;
    ctx.lineWidth = flown ? 1.5 : 1;
    ctx.setLineDash(flown ? [] : [5, 4]);
    ctx.beginPath(); ctx.moveTo(at[i - 1].sx, at[i - 1].sy); ctx.lineTo(at[i].sx, at[i].sy); ctx.stroke();
  }
  ctx.setLineDash([]);
  voyage.places.forEach((p, i) => {
    if (p.star || Math.hypot(at[i].sx - at[i - 1].sx, at[i].sy - at[i - 1].sy) < 12) return;
    ctx.beginPath(); ctx.arc(at[i].sx, at[i].sy, 3, 0, TWO_PI);
    if (i < voyage.here) ctx.fill(); else { ctx.save(); ctx.fillStyle = cssVar('--map-space', '#04060a'); ctx.fill(); ctx.restore(); ctx.stroke(); }
    labels.reserveExact({ x0: at[i].sx - 3, y0: at[i].sy - 3, x1: at[i].sx + 3, y1: at[i].sy + 3 });
  });
  const here = at[voyage.here], word = mapT('maps.voyage.fleet');
  ctx.lineWidth = 1.5;
  ctx.beginPath(); ctx.arc(here.sx, here.sy, 14, 0, TWO_PI); ctx.stroke();
  ctx.font = '11px ' + MAP_FONT;
  ctx.textAlign = 'left'; ctx.textBaseline = 'top';
  const spot = labels.place(HosLabels.pointCandidates(here.sx, here.sy, 14, ctx.measureText(word).width, 13, 3));
  if (spot) ctx.fillText(word, spot.x0, spot.y0);
  ctx.restore();
}

/** The same in words, in the map's corner while the near stars are shown. */
function updateVoyage() {
  const corner = document.getElementById('maps-voyage'), z = state.zoomLevel;
  const shown = !!voyage && !shipOpen() && z >= ZOOM_STELLAR_MIN && z < ZOOM_SYSTEM_MIN;
  if (corner.hidden === shown) corner.hidden = !shown;
  if (!shown) return;
  const lines = HosFleetVoyage.words(voyage, mapT), spans = corner.querySelectorAll('span');
  [0, 1].forEach((i) => { if (spans[i].textContent !== (lines[i] || '')) spans[i].textContent = lines[i] || ''; });
}

/** A press on it brings the whole way into the middle, and large. */
function showVoyage() {
  state.zoomLevel = ZOOM_SYSTEM_MIN - 0.1;
  const k = stellarScale(state.zoomLevel) / HosHomeNeedle.LY_PER_PC;
  const at = voyage.places.map((p) => project3D(p.at[0], p.at[2], p.at[1], 0, 0, k));
  const middle = (f) => (Math.min(...at.map(f)) + Math.max(...at.map(f))) / 2;
  state.panX = -middle((p) => p.sx);
  state.panY = -middle((p) => p.sy);
  requestRender();
}

/** The needle home (shared/home-needle.js): to Earth in the solar system, to Sol among the stars. Close to a planet, over the whole
 *  galaxy and on the ship's plan there is none. */
function updateNeedle() {
  const needle = document.getElementById('maps-needle'), z = state.zoomLevel;
  const earth = PLANETS.find((p) => p.name === 'Earth');
  let at = null, ly = null;
  if (!shipOpen() && z >= ZOOM_SYSTEM_MIN && z < ZOOM_GLOBE_MIN && state.focusStar && earth._sx !== undefined) at = [earth._sx, earth._sy];
  else if (!shipOpen() && z >= ZOOM_STELLAR_MIN && z < ZOOM_SYSTEM_MIN) {
    at = [W / 2 + state.panX, H / 2 + state.panY];
    ly = Math.hypot(state.panX, state.panY) / stellarScale(z) * HosHomeNeedle.LY_PER_PC;
  }
  const out = at && (at[0] < 0 || at[0] > W || at[1] < 0 || at[1] > H);
  if (needle.hidden === !!out) needle.hidden = !out;
  if (!out) return;
  const say = HosHomeNeedle.words(nameOf(earth), ly, mapT), words = needle.querySelector('span');
  if (words.textContent !== say) words.textContent = say;
  // Under the switches, over the line at the foot, and beside the zoom.
  const spot = HosHomeNeedle.place(W, H, at[0], at[1], { left: 12, right: 64, top: 60, bottom: 64 }, [needle.offsetWidth / 2, needle.offsetHeight / 2]);
  needle.style.left = spot.left.toFixed(1) + 'px';
  needle.style.top = spot.top.toFixed(1) + 'px';
  needle.querySelector('svg').style.transform = 'rotate(' + spot.angle.toFixed(3) + 'rad)';
}

/** A press on it goes there: Earth fills the map, or Sol stands in the middle again. */
function needleHome() {
  if (state.zoomLevel >= ZOOM_SYSTEM_MIN) { focusBody({ id: 'earth' }); return; }
  state.panX = 0; state.panY = 0;
  requestRender();
}

/** Go to a view: the app's Planet, Solar System and Galaxy tabs (mod.rs view_tab), each a place on
 *  this map's one zoom. */
function goToView(view) {
  closeShipPlan();
  state.panX = 0;
  state.panY = 0;
  if (view === 'planet') {
    state.focusStar = STARS[0];
    state.focusPlanet = PLANETS.find((p) => p.name === 'Earth');
    if (state.zoomLevel < ZOOM_TILE_MIN) { state.tileLat = 20; state.tileLng = 0; }
    animateZoomTo(ZOOM_TILE_MIN + 2);
  } else if (view === 'system') {
    state.focusStar = STARS[0];
    state.focusPlanet = null;
    animateZoomTo(ZOOM_SYSTEM_MIN + 2);
  } else {
    state.focusStar = null;
    state.focusPlanet = null;
    animateZoomTo(ZOOM_STELLAR_MIN + 3);
  }
}

/** Where the columns do not fit side by side, show one of them (maps/panes.rs). */
function showPane(pane) {
  pageApp.dataset.pane = pane;
  document.querySelectorAll('[data-map-pane]').forEach((b) => b.classList.toggle('active', b.dataset.mapPane === pane));
}

/** Switch what the solar system draws. */
function switchLayer(id) {
  state.layers[id] = !state.layers[id];
  const b = document.querySelector('[data-map-layer="' + id + '"]');
  if (b) b.setAttribute('aria-pressed', String(state.layers[id]));
  document.getElementById('maps-credit').hidden = !state.layers.belts;
  requestRender();
}

/** The scale at the map's corner: what one of its pixels is, by the same numbers the map is drawn with. */
function getScaleText() {
  const z = state.zoomLevel;
  if (z < ZOOM_STELLAR_MIN) return `~${(1000 * HosHomeNeedle.LY_PER_PC / galaxyScale(z)).toFixed(0)} ly/px`;
  if (z < ZOOM_SYSTEM_MIN) return `~${(HosHomeNeedle.LY_PER_PC / stellarScale(z)).toFixed(3)} ly/px`;
  if (z < ZOOM_GLOBE_MIN) return `~${(40 / Math.pow(1.4, z - ZOOM_SYSTEM_MIN)).toFixed(1)} AU/px`;
  if (z < ZOOM_TILE_MIN) return `~${(10000 / Math.pow(1.3, z - ZOOM_GLOBE_MIN)).toFixed(0)} km/px`;
  const tileZoom = Math.floor(z - ZOOM_TILE_MIN + 2);
  const metersPerPx = EARTH_CIRC * Math.cos(state.tileLat * DEG2RAD) / (256 * Math.pow(2, tileZoom));
  if (metersPerPx > 1000) return `${(metersPerPx / 1000).toFixed(1)} km/px`;
  return `${metersPerPx.toFixed(0)} m/px`;
}

function animateZoomTo(targetZoom, duration = 600) {
  const startZoom = state.zoomLevel;
  const startTime = performance.now();
  const startPanX = state.panX;
  const startPanY = state.panY;

  function step(now) {
    const t = Math.min(1, (now - startTime) / duration);
    const ease = t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
    state.zoomLevel = startZoom + (targetZoom - startZoom) * ease;
    state.panX = startPanX * (1 - ease);
    state.panY = startPanY * (1 - ease);
    requestRender();
    if (t < 1) requestAnimationFrame(step);
  }
  requestAnimationFrame(step);
}

/** The body of sol.json an object of this page is, or null (a star, a belt, a ship). */
function solBody(obj) {
  if (!SOL || !obj) return null;
  if (obj.solId) return SOL.bodies.get(obj.solId) || null;
  return obj.map_color !== undefined || PLANETS.includes(obj) || MOONS.includes(obj) || obj.name === 'Sun'
    ? SOL.bodies.get(String(obj.name).toLowerCase()) || null : null;
}

/** The facts of a thing sol.json does not list, as the details panel takes them. */
function otherFacts(obj) {
  const rows = [];
  if (obj.status) rows.push([mapT('maps.fact.status'), obj.status]);
  if (obj.orbitBody) rows.push([mapT('maps.fact.orbiting'), obj.orbitBody]);
  if (obj.spectral) rows.push([mapT('maps.fact.spectral_type'), obj.spectral]);
  if (obj.temp !== undefined) rows.push([mapT('maps.fact.temperature'), `${obj.temp}${obj.spectral ? ' K' : ' C'}`]);
  if (obj.radius) rows.push([mapT('maps.fact.radius'), typeof obj.radius === 'number' && obj.radius > 100 ? `${obj.radius.toLocaleString()} km` : `${obj.radius} R\u2609`]);
  if (obj.mass) rows.push([mapT('maps.fact.mass'), obj.mass]);
  if (obj.semiMajor) rows.push([mapT('maps.fact.semi_major_axis'), `${obj.semiMajor} AU`]);
  if (obj.period) rows.push([mapT('maps.fact.orbital_period'), mapT('maps.fact.years', { n: obj.period })]);
  if (obj.mag !== undefined) rows.push([mapT('maps.fact.apparent_magnitude'), obj.mag.toFixed(2)]);
  if (obj.absMag !== undefined) rows.push([mapT('maps.fact.absolute_magnitude'), obj.absMag.toFixed(2)]);
  return { name: nameOf(obj), sub: obj.type ? mapT(obj.type) : '', sections: rows.length ? [{ rows }] : [], about: lineOf(obj) || '' };
}

const findBody = (id) => (SOL ? SOL.bodies.get(id) : null);
const bodyList = panels ? panels.list(document.getElementById('maps-body-list'), { choose: (b) => { showInfo(b); focusBody(b); } }) : null;
function fillBodies() { if (bodyList && SOL) bodyList.fill([...SOL.bodies.values()], findBody); }

/** Show what is known of `obj` (null: nothing chosen) in the details, and mark it in the list. */
function showInfo(obj) {
  state.selectedObject = obj;
  if (!panels) return;
  const b = solBody(obj), minor = b && b.type === 'asteroid';
  state.extraBody = minor ? { solId: b.id, name: b.name, dwarf: true, color: b.map_color || '#888888', radius: b.physical.radius_km || 1, moons: 0 } : null;
  const earth = b && b.id === 'earth';
  panels.show(detailsBox, obj && (b ? panels.details(b, findBody) : otherFacts(obj)), {
    focus: b ? () => focusBody(b) : STARS.includes(obj) && obj.name === 'Sol' ? () => goToView('system') : null,
    surface: earth ? () => goToView('planet') : null,
    choose: (m) => { showInfo(m); focusBody(m); },
  });
  if (bodyList) bodyList.mark(b ? b.id : null);
  // A star's (or another thing's) details stand beside the map in the views without the columns; a
  // body's belong to the solar system, as the app's.
  pageApp.classList.toggle('chosen', !!obj && !b);
  requestRender();
}

function closeInfo() { if (state.selectedObject) showInfo(null); }

/** Take the map to a body of sol.json: a planet up close, a moon by its planet, the Sun or an asteroid
 *  in the whole solar system. */
function focusBody(b) {
  const near = (id) => PLANETS.find((p) => (p.solId || p.name.toLowerCase()) === id);
  const planet = near(b.id) || (b.type === 'moon' && near(b.parent));
  if (planet) { state.focusStar = STARS[0]; zoomToPlanet(planet); } else goToView('system');
}

function zoomToPlanet(planet) {
  state.focusPlanet = planet;
  state.panX = 0;
  state.panY = 0;
  if (planet.hasMap) {
    state.tileLat = 20;
    state.tileLng = 0;
  }
  animateZoomTo(ZOOM_GLOBE_MIN + 2);
}

function zoomIn() {
  state.zoomLevel = Math.min(60, state.zoomLevel + 1.5);
  autoFocusOnZoom();
  requestRender();
}

function zoomOut() {
  state.zoomLevel = Math.max(0, state.zoomLevel - 1.5);
  if (state.zoomLevel < ZOOM_SYSTEM_MIN) { state.focusStar = null; state.focusPlanet = null; }
  if (state.zoomLevel < ZOOM_GLOBE_MIN) state.focusPlanet = null;
  requestRender();
}

function resetView() {
  state.orbitTilt = 0.4;
  state.orbitRotation = 0;
  goToView('system');
}

function autoFocusOnZoom() {
  if (state.zoomLevel >= ZOOM_SYSTEM_MIN && !state.focusStar) {
    state.focusStar = STARS[0];
    state.panX = 0;
    state.panY = 0;
  }
  if (state.zoomLevel >= ZOOM_GLOBE_MIN && !state.focusPlanet) {
    // Keep the promised "seamless galaxy to street" zoom flowing instead of
    // hitting an invisible wall: past the solar-system tier it goes to the chosen
    // planet, or to Earth (their home world) when none is, so the wheel continues
    // all the way to the surface map.
    state.focusPlanet = (PLANETS.includes(state.selectedObject) && state.selectedObject)
      || PLANETS.find((p) => p.name === 'Earth') || PLANETS[2];
    state.tileLat = 20;
    state.tileLng = 0;
  }
}

// ---- Color helpers ----
function lightenColor(hex, amount) {
  const num = parseInt(hex.replace('#', ''), 16);
  const r = Math.min(255, (num >> 16) + amount);
  const g = Math.min(255, ((num >> 8) & 0xff) + amount);
  const b = Math.min(255, (num & 0xff) + amount);
  return `rgb(${r},${g},${b})`;
}
function darkenColor(hex, amount) {
  const num = parseInt(hex.replace('#', ''), 16);
  const r = Math.max(0, (num >> 16) - amount);
  const g = Math.max(0, ((num >> 8) & 0xff) - amount);
  const b = Math.max(0, (num & 0xff) - amount);
  return `rgb(${r},${g},${b})`;
}

// ============================================================================
// INPUT HANDLING
// ============================================================================

// ---- Mouse wheel zoom ----
canvas.addEventListener('wheel', e => {
  e.preventDefault();
  const delta = -Math.sign(e.deltaY) * 0.8;
  state.zoomLevel = Math.max(0, Math.min(60, state.zoomLevel + delta));
  autoFocusOnZoom();

  if (state.zoomLevel >= ZOOM_TILE_MIN && state.focusPlanet && state.focusPlanet.hasMap) {
    const rect = canvas.getBoundingClientRect();
    const mx = e.clientX - rect.left - W / 2;
    const my = e.clientY - rect.top - H / 2;
    if (delta > 0) { state.panX -= mx * 0.1; state.panY -= my * 0.1; }
    else { state.panX += mx * 0.05; state.panY += my * 0.05; }
  }

  if (state.zoomLevel < ZOOM_SYSTEM_MIN) { state.focusStar = null; state.focusPlanet = null; }
  if (state.zoomLevel < ZOOM_GLOBE_MIN) state.focusPlanet = null;
  requestRender();
}, { passive: false });

// ---- Mouse drag (pan + orbit rotation) ----
let dragging = false;
let dragStartX, dragStartY;
let dragPanStartX, dragPanStartY;
let orbitDragStartTilt, orbitDragStartRot;
let rightDragging = false;

canvas.addEventListener('mousedown', e => {
  if (e.button === 2) {
    // Right-drag: orbit rotation
    rightDragging = true;
    dragStartX = e.clientX;
    dragStartY = e.clientY;
    orbitDragStartTilt = state.orbitTilt;
    orbitDragStartRot = state.orbitRotation;
    canvas.classList.add('dragging');
    e.preventDefault();
    return;
  }
  dragging = true;
  dragStartX = e.clientX;
  dragStartY = e.clientY;
  dragPanStartX = state.panX;
  dragPanStartY = state.panY;
  orbitDragStartTilt = state.orbitTilt;
  orbitDragStartRot = state.orbitRotation;
  canvas.classList.add('dragging');
});

canvas.addEventListener('contextmenu', e => e.preventDefault());

window.addEventListener('mousemove', e => {
  if (rightDragging) {
    state.orbitTilt = orbitDragStartTilt + (e.clientY - dragStartY) * 0.005;
    state.orbitTilt = Math.max(0, Math.min(Math.PI * 0.45, state.orbitTilt));
    state.orbitRotation = orbitDragStartRot + (e.clientX - dragStartX) * 0.005;
    requestRender();
    return;
  }

  if (dragging) {
    const z = state.zoomLevel;
    // In system view, left-drag rotates the orbit
    if (z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX && state.focusStar && !state.focusPlanet) {
      state.orbitTilt = orbitDragStartTilt + (e.clientY - dragStartY) * 0.005;
      state.orbitTilt = Math.max(0, Math.min(Math.PI * 0.45, state.orbitTilt));
      state.orbitRotation = orbitDragStartRot + (e.clientX - dragStartX) * 0.005;
    } else {
      state.panX = dragPanStartX + (e.clientX - dragStartX);
      state.panY = dragPanStartY + (e.clientY - dragStartY);
    }
    requestRender();
  }

  // Hover tooltip: only with the mouse on the map itself, never on what lies over it. The ship's plan covers it whole, and planets
  // answered from under its rooms ("Jupiter - 5.203 AU" over the Council chamber, GitHub issue 208).
  if (!dragging && !rightDragging) {
    if (e.target !== canvas) { tooltip.style.display = 'none'; return; }
    const rect = canvas.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    handleHover(mx, my, e.clientX, e.clientY);
  }
});

window.addEventListener('mouseup', e => {
  if (rightDragging) {
    rightDragging = false;
    canvas.classList.remove('dragging');
    return;
  }
  if (dragging) {
    dragging = false;
    canvas.classList.remove('dragging');
    if (state.zoomLevel >= ZOOM_TILE_MIN && state.focusPlanet && state.focusPlanet.hasMap) {
      commitTilePan();
    }
  }
});

function commitTilePan() {
  const tileZoom = Math.max(0, Math.min(19, Math.floor(state.zoomLevel - ZOOM_TILE_MIN + 2)));
  const tileScreenSize = 256 * Math.pow(1.3, state.zoomLevel - ZOOM_TILE_MIN);
  const n = Math.pow(2, tileZoom);

  const dtx = -state.panX / tileScreenSize;
  const dty = -state.panY / tileScreenSize;

  const latRad = state.tileLat * DEG2RAD;
  const oldTileX = (state.tileLng + 180) / 360 * n;
  const oldTileY = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n;

  const newTileX = oldTileX + dtx;
  const newTileY = oldTileY + dty;

  state.tileLng = (newTileX / n) * 360 - 180;
  const latN = Math.PI - TWO_PI * newTileY / n;
  state.tileLat = RAD2DEG * Math.atan(0.5 * (Math.exp(latN) - Math.exp(-latN)));
  state.tileLat = Math.max(-85, Math.min(85, state.tileLat));

  state.panX = 0;
  state.panY = 0;
  requestRender();
}

// ---- Click to select ----
canvas.addEventListener('click', e => {
  // Ignore if we dragged
  if (Math.abs(e.clientX - dragStartX) > 5 || Math.abs(e.clientY - dragStartY) > 5) return;
  const rect = canvas.getBoundingClientRect();
  handleClick(e.clientX - rect.left, e.clientY - rect.top);
});

// ---- Double click to zoom ----
canvas.addEventListener('dblclick', e => {
  e.preventDefault();
  state.zoomLevel = Math.min(60, state.zoomLevel + 3);
  autoFocusOnZoom();
  requestRender();
});

// ---- Touch support ----
let touchStartDist = 0;
let touchStartZoom = 0;
let touchStartPanX = 0, touchStartPanY = 0;
let touchStartCenterX = 0, touchStartCenterY = 0;

canvas.addEventListener('touchstart', e => {
  e.preventDefault();
  if (e.touches.length === 1) {
    dragging = true;
    dragStartX = e.touches[0].clientX;
    dragStartY = e.touches[0].clientY;
    dragPanStartX = state.panX;
    dragPanStartY = state.panY;
    orbitDragStartTilt = state.orbitTilt;
    orbitDragStartRot = state.orbitRotation;
  } else if (e.touches.length === 2) {
    dragging = false;
    const dx = e.touches[1].clientX - e.touches[0].clientX;
    const dy = e.touches[1].clientY - e.touches[0].clientY;
    touchStartDist = Math.sqrt(dx * dx + dy * dy);
    touchStartZoom = state.zoomLevel;
    touchStartPanX = state.panX;
    touchStartPanY = state.panY;
    touchStartCenterX = (e.touches[0].clientX + e.touches[1].clientX) / 2;
    touchStartCenterY = (e.touches[0].clientY + e.touches[1].clientY) / 2;
  }
}, { passive: false });

canvas.addEventListener('touchmove', e => {
  e.preventDefault();
  if (e.touches.length === 1 && dragging) {
    const z = state.zoomLevel;
    if (z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX && state.focusStar && !state.focusPlanet) {
      state.orbitTilt = orbitDragStartTilt + (e.touches[0].clientY - dragStartY) * 0.005;
      state.orbitTilt = Math.max(0, Math.min(Math.PI * 0.45, state.orbitTilt));
      state.orbitRotation = orbitDragStartRot + (e.touches[0].clientX - dragStartX) * 0.005;
    } else {
      state.panX = dragPanStartX + (e.touches[0].clientX - dragStartX);
      state.panY = dragPanStartY + (e.touches[0].clientY - dragStartY);
    }
    requestRender();
  } else if (e.touches.length === 2) {
    const dx = e.touches[1].clientX - e.touches[0].clientX;
    const dy = e.touches[1].clientY - e.touches[0].clientY;
    const dist = Math.sqrt(dx * dx + dy * dy);
    const scale = dist / touchStartDist;
    state.zoomLevel = Math.max(0, Math.min(60, touchStartZoom + Math.log2(scale) * 3));
    autoFocusOnZoom();

    const cx = (e.touches[0].clientX + e.touches[1].clientX) / 2;
    const cy = (e.touches[0].clientY + e.touches[1].clientY) / 2;
    state.panX = touchStartPanX + (cx - touchStartCenterX);
    state.panY = touchStartPanY + (cy - touchStartCenterY);
    requestRender();
  }
}, { passive: false });

canvas.addEventListener('touchend', e => {
  if (dragging) {
    dragging = false;
    if (state.zoomLevel >= ZOOM_TILE_MIN && state.focusPlanet && state.focusPlanet.hasMap) {
      commitTilePan();
    }
  }
  if (e.touches.length === 0 && e.changedTouches.length === 1) {
    const t = e.changedTouches[0];
    if (Math.abs(t.clientX - dragStartX) < 5 && Math.abs(t.clientY - dragStartY) < 5) {
      const rect = canvas.getBoundingClientRect();
      handleClick(t.clientX - rect.left, t.clientY - rect.top);
    }
  }
}, { passive: false });

// ---- Keyboard ----
window.addEventListener('keydown', e => {
  const step = 30;
  switch (e.key) {
    case '+': case '=': zoomIn(); break;
    case '-': case '_': zoomOut(); break;
    case 'ArrowLeft': state.panX += step; requestRender(); break;
    case 'ArrowRight': state.panX -= step; requestRender(); break;
    case 'ArrowUp': state.panY += step; requestRender(); break;
    case 'ArrowDown': state.panY -= step; requestRender(); break;
    case 'Home': resetView(); break;
    case 'Escape': closeInfo(); break;
  }
});

// ---- Hit testing ----
function handleClick(mx, my) {
  const z = state.zoomLevel;

  if (z >= ZOOM_STELLAR_MIN && z < ZOOM_STELLAR_MAX) {
    for (const star of STARS) {
      if (star._sx === undefined) continue;
      const dx = mx - star._sx, dy = my - star._sy;
      const hitR = Math.max(10, (star._sr || 5)) * 2;
      if (dx * dx + dy * dy < hitR * hitR) {
        showInfo(star);
        return;
      }
    }
  }

  if (z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX + 2 && state.focusStar) {
    // Fleet markers first (they sit close to their host planet)
    for (const ship of FLEET) {
      if (ship._sx === undefined) continue;
      const dx = mx - ship._sx, dy = my - ship._sy;
      if (dx * dx + dy * dy < 12 * 12) {
        const body = String(ship.orbit_body || '');
        const host = PLANETS.find(p => p.name.toLowerCase() === body.toLowerCase());
        showInfo({
          name: ship.name,
          type: 'maps.type_fleet_vessel',
          desc: ship.note || '',
          status: ship.status,
          orbitBody: host ? nameOf(host) : body ? body.charAt(0).toUpperCase() + body.slice(1) : undefined,
        });
        return;
      }
    }
    // Moons next (smaller hit radius than their planet)
    for (const moon of MOONS) {
      if (moon._sx === undefined) continue;
      const dx = mx - moon._sx, dy = my - moon._sy;
      if (dx * dx + dy * dy < 6 * 6) {
        showInfo(moon);
        return;
      }
    }
    // Belt landmark labels
    for (const belt of BELTS) {
      if (belt._sx === undefined) continue;
      const dx = mx - belt._sx, dy = my - belt._sy;
      if (dx * dx + dy * dy < 30 * 30) {
        showInfo(belt);
        return;
      }
    }
    for (const planet of PLANETS) {
      if (planet._sx === undefined) continue;
      const dx = mx - planet._sx, dy = my - planet._sy;
      const hitR = Math.max(14, planet._sr * 1.5);
      if (dx * dx + dy * dy < hitR * hitR) {
        showInfo(planet);
        return;
      }
    }
    const cx = W / 2 + state.panX;
    const cy = H / 2 + state.panY;
    const baseScale = 30 * Math.pow(1.4, z - ZOOM_SYSTEM_MIN);
    const sunR = Math.max(8, baseScale * 0.3);
    const dx = mx - cx, dy = my - cy;
    if (dx * dx + dy * dy < sunR * sunR * 4) {
      showInfo({ key: 'sun', name: 'Sun', type: 'maps.type_g_star', spectral: 'G2V', temp: 5778, radius: '696,340 km', mass: '1.989e30 kg', gravity: '274 m/s2', atmo: mapT('maps.fact.atmosphere_plasma'), color: '#ffee88' });
      return;
    }
  }

  closeInfo();
}

function handleHover(mx, my, clientX, clientY) {
  const z = state.zoomLevel;
  let found = null;

  if (z >= ZOOM_STELLAR_MIN && z < ZOOM_STELLAR_MAX) {
    for (const star of STARS) {
      if (star._sx === undefined) continue;
      const dx = mx - star._sx, dy = my - star._sy;
      const hitR = Math.max(8, (star._sr || 5)) * 2;
      if (dx * dx + dy * dy < hitR * hitR) { found = star; break; }
    }
  }

  if (!found && z >= ZOOM_SYSTEM_MIN && z < ZOOM_SYSTEM_MAX && state.focusStar) {
    for (const ship of FLEET) {
      if (ship._sx === undefined) continue;
      const dx = mx - ship._sx, dy = my - ship._sy;
      if (dx * dx + dy * dy < 12 * 12) { found = { name: mapT('maps.ship_status', { name: ship.name, status: ship.status }) }; break; }
    }
    if (!found) for (const moon of MOONS) {
      if (moon._sx === undefined) continue;
      const dx = mx - moon._sx, dy = my - moon._sy;
      if (dx * dx + dy * dy < 6 * 6) { found = moon; break; }
    }
    if (!found) for (const belt of BELTS) {
      if (belt._sx === undefined) continue;
      const dx = mx - belt._sx, dy = my - belt._sy;
      if (dx * dx + dy * dy < 30 * 30) { found = belt; break; }
    }
    if (!found) for (const planet of PLANETS) {
      if (planet._sx === undefined) continue;
      const dx = mx - planet._sx, dy = my - planet._sy;
      const hitR = Math.max(10, planet._sr) * 2;
      if (dx * dx + dy * dy < hitR * hitR) { found = planet; break; }
    }
  }

  if (found) {
    tooltip.style.display = 'block';
    tooltip.style.left = (clientX - canvas.getBoundingClientRect().left + 12) + 'px';
    tooltip.style.top = (clientY - canvas.getBoundingClientRect().top - 10) + 'px';
    tooltip.textContent = nameOf(found) + (found.spectral ? ` (${found.spectral})` : '') + (found.semiMajor ? ` - ${found.semiMajor} AU` : ''); // i18n-exempt: a unit (AU)
    canvas.style.cursor = 'pointer';
  } else {
    tooltip.style.display = 'none';
    canvas.style.cursor = dragging ? 'grabbing' : 'grab';
  }
}

// ---- Init ----
window.addEventListener('resize', resize);
// The columns beside the map come and go with the view, and the canvas takes the room they leave.
if (window.ResizeObserver) new ResizeObserver(resize).observe(document.getElementById('map-wrap'));
// It opens on the solar system, as the app's does (MapsState::default).
state.focusStar = STARS[0];
state.zoomLevel = ZOOM_SYSTEM_MIN + 2;
showInfo(null);
resize();
requestRender();

// ---- The ship's plan (Maps increment 3, /shared/ship-plan.js) ----
// The app's level view on the web: the level picker lists the ship's levels top to bottom
// (/shared/level-picker.js, the same rule as the app's), a level shows its rooms filled and
// named and its walls; drag to pan, scroll to zoom, Escape to go back to the map.
const shipPlan = { plan: null, ordinal: 0, view: null, drag: null };
const shipCanvas = document.getElementById('ship-plan-canvas');
const shipCtx = shipCanvas.getContext('2d');
function cssVar(name, fallback) {
  const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return v || fallback;
}
function drawShipPlan() {
  if (!shipPlan.plan) return;
  const r = shipCanvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  shipCanvas.width = Math.round(r.width * dpr);
  shipCanvas.height = Math.round(r.height * dpr);
  shipCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const view = { ...shipPlan.view, w: r.width, h: r.height };
  const colours = {
    space: cssVar('--map-space', '#030306'),
    edge: cssVar('--map-room-edge', 'rgba(204,214,235,0.75)'),
    fill: cssVar('--map-room-fill', '#8c94a3'),
    alpha: parseFloat(cssVar('--map-room-fill-alpha', '0.32')) || 0.32,
    label: cssVar('--map-label', '#e0e3ed'),
    halo: cssVar('--map-label-halo', 'rgba(0,0,0,0.8)'),
    accent: cssVar('--accent', '#ed8c24'),
  };
  HosShipPlan.draw(shipCtx, shipPlan.plan, view, shipPlan.ordinal, colours, HosShipFind.boxes(shipCtx, view, shipFind.chosen));
  HosShipFind.draw(shipCtx, view, shipFind.way, shipFind.chosen, colours, shipPlan.ordinal);
  const rows = HosLevelPicker.pickerRows(shipPlan.plan.levels, null, shipPlan.ordinal);
  HosLevelPicker.renderPicker(document.getElementById('ship-plan-picker'), shipPlan.plan.name || shipPlan.plan.ship, rows, (o) => {
    shipPlan.ordinal = o;
    drawShipPlan();
  });
}
function openShipPlan() {
  document.getElementById('ship-plan').classList.add('open');
  updateView();
  const show = () => {
    if (!shipPlan.view) {
      // Open on your home, a room's name readable.
      const home = shipPlan.plan.bodies.find((b) => b.id === 'home') || shipPlan.plan.bodies[0];
      const size = home.size || shipPlan.plan.designs[home.design].size;
      shipPlan.view = { cx: home.origin[0] + size[0] / 2, cz: home.origin[2] + size[2] / 2, scale: 6 };
    }
    if (shipPlan.plan.partly) document.getElementById('ship-plan-note').textContent = mapT('maps.ship_note') + ' ' + mapT('maps.ship_note_partly');
    drawShipPlan();
  };
  if (!shipFind.sf) HosShipFind.load().then((sf) => { shipFind.sf = sf; fillShipFindFrom(); listShipFinds(); }).catch(() => {});
  if (shipPlan.plan) show();
  else HosShipPlan.loadPlan().then((p) => { shipPlan.plan = p; show(); }).catch((e) => {
    document.getElementById('ship-plan-note').textContent = mapT('maps.ship_plan_failed', { why: e.message });
  });
}
function closeShipPlan() {
  document.getElementById('ship-plan').classList.remove('open');
  updateView();
  requestRender();
}
shipCanvas.addEventListener('mousedown', (e) => { shipPlan.drag = [e.clientX, e.clientY]; shipCanvas.classList.add('dragging'); });
window.addEventListener('mouseup', () => { shipPlan.drag = null; shipCanvas.classList.remove('dragging'); });
window.addEventListener('mousemove', (e) => {
  if (!shipPlan.drag || !shipPlan.view) return;
  shipPlan.view.cx -= (e.clientX - shipPlan.drag[0]) / shipPlan.view.scale;
  shipPlan.view.cz -= (e.clientY - shipPlan.drag[1]) / shipPlan.view.scale;
  shipPlan.drag = [e.clientX, e.clientY];
  drawShipPlan();
});
shipCanvas.addEventListener('wheel', (e) => {
  if (!shipPlan.view) return;
  e.preventDefault();
  shipPlan.view.scale = Math.min(60, Math.max(0.05, shipPlan.view.scale * Math.pow(1.0015, -e.deltaY)));
  drawShipPlan();
}, { passive: false });
window.addEventListener('keydown', (e) => {
  if (!shipOpen()) return;
  if (e.key === 'Escape') closeShipPlan();
  e.stopImmediatePropagation();
}, true);
window.addEventListener('resize', () => { if (shipOpen()) drawShipPlan(); });

// ---- Find and Directions aboard (Maps increment 4, /shared/ship-find.js) ----
// The app's Find box on the web: what you type lists what matches aboard, the nearest to where
// the walk starts first; choosing one shows its level, draws the walk from "From" (your home
// unless you pick another: the web cannot know where you stand) and frames it.
const shipFind = { sf: null, chosen: null, way: null };
function shipFindFrom() {
  const sf = shipFind.sf;
  const id = document.getElementById('ship-find-from').value || sf.home;
  return sf.finds.find((f) => f.id === id) || sf.finds.find((f) => f.id === sf.home);
}
function fillShipFindFrom() {
  const sel = document.getElementById('ship-find-from');
  sel.textContent = '';
  for (const f of HosShipFind.startNames(mapT, shipFind.sf)) {
    const o = document.createElement('option');
    o.value = f.id;
    o.textContent = f.name;
    sel.appendChild(o);
  }
}
function listShipFinds() {
  const box = document.getElementById('ship-find-box');
  const out = document.getElementById('ship-find-results');
  out.textContent = '';
  if (!shipFind.sf || shipFind.chosen || !box.value.trim()) return;
  const found = HosShipFind.search(shipFind.sf.finds, box.value, shipFindFrom().at, shipFind.sf.most_results);
  if (!found.length) {
    const none = document.createElement('div');
    none.id = 'ship-find-none';
    none.textContent = mapT('maps.find.none');
    out.appendChild(none);
    return;
  }
  for (const f of found) {
    const b = document.createElement('button');
    b.type = 'button';
    b.setAttribute('data-tip-desc', mapT('maps.find.result_hint'));
    b.appendChild(document.createTextNode(f.name + '  \u00B7  '));
    const kind = document.createElement('span');
    kind.className = 'ship-find-kind';
    kind.textContent = HosShipFind.kindWords(mapT, f);
    b.appendChild(kind);
    b.addEventListener('click', () => chooseShipFind(f));
    out.appendChild(b);
  }
}
function chooseShipFind(f) {
  const sf = shipFind.sf;
  shipFind.chosen = f;
  shipFind.way = HosShipFind.directions(sf, shipFindFrom(), f);
  // Its level shown, and the walk framed (or the find itself, when there is no walk).
  const levels = shipPlan.plan.levels;
  shipPlan.ordinal = levels[HosShipPlan.levelAt(levels, f.at[1] + 0.1)].ordinal;
  const pts = shipFind.way.line ? shipFind.way.line : [[f.at[0], f.at[2]]];
  const xs = pts.map((p) => p[0]), zs = pts.map((p) => p[1]);
  const r = shipCanvas.getBoundingClientRect();
  const span = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...zs) - Math.min(...zs), 20);
  shipPlan.view = { cx: (Math.max(...xs) + Math.min(...xs)) / 2, cz: (Math.max(...zs) + Math.min(...zs)) / 2, scale: Math.min(12, Math.min(r.width, r.height) * 0.7 / span) };
  const card = document.getElementById('ship-find-card');
  card.hidden = false;
  document.getElementById('ship-find-name').textContent = f.name;
  document.getElementById('ship-find-kind').textContent = HosShipFind.kindWords(mapT, f);
  document.getElementById('ship-find-walk').textContent = shipFind.way.not ? mapT(shipFind.way.not) : HosShipFind.walkWords(mapT, shipFind.way);
  const legs = document.getElementById('ship-find-legs');
  legs.textContent = '';
  for (const words of shipFind.way.legs ? HosShipFind.legsWords(mapT, sf, shipFind.way) : []) {
    const li = document.createElement('li');
    li.textContent = words;
    legs.appendChild(li);
  }
  listShipFinds();
  drawShipPlan();
}
function clearShipFind() {
  shipFind.chosen = null;
  shipFind.way = null;
  document.getElementById('ship-find-box').value = '';
  document.getElementById('ship-find-card').hidden = true;
  listShipFinds();
  drawShipPlan();
}
document.getElementById('ship-find-box').addEventListener('input', () => {
  shipFind.chosen = null;
  shipFind.way = null;
  document.getElementById('ship-find-card').hidden = true;
  listShipFinds();
  drawShipPlan();
});
document.getElementById('ship-find-from').addEventListener('change', () => {
  if (shipFind.chosen) chooseShipFind(shipFind.chosen);
  else listShipFinds();
});

// Continuous animation loop (ambient only; reduced motion renders on input instead)
requestAnimationFrame(function tick(ts) {
  animationTime = ts;
  if (REDUCED_MOTION) return;
  const z = state.zoomLevel;
  if (z < ZOOM_STELLAR_MIN || (z >= ZOOM_GLOBE_MIN && z < ZOOM_GLOBE_MAX && state.focusPlanet)) {
    if (Math.floor(ts / 50) % 3 === 0) requestRender();
  }
  requestAnimationFrame(tick);
});
