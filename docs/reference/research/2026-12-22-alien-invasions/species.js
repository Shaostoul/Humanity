// A test of the species plan in docs/design/alien-invasions.md section 2. NOT game code: it exists to
// check that parts drawn from a seed always make a species that hangs together, and to count them.
// Run: node species.js [how many seeds] [seeds to print, by commas]
'use strict';

// SplitMix64, as crates/humanity-systems/src/sim_seed.rs mixes: whole numbers only, so every
// computer draws the same.
const M64 = (1n << 64n) - 1n;
function mix(z) {
  z = (z + 0x9E3779B97F4A7C15n) & M64;
  z = ((z ^ (z >> 30n)) * 0xBF58476D1CE4E5B9n) & M64;
  z = ((z ^ (z >> 27n)) * 0x94D049BB133111EBn) & M64;
  return z ^ (z >> 31n);
}
class Draw {
  constructor(seed) { this.s = BigInt(seed); }
  next() { this.s = (this.s + 0x9E3779B97F4A7C15n) & M64; return mix(this.s); }
  below(n) { return Number(this.next() % BigInt(n)); }
}

// Each part: needs (tags that must already be there), not (tags that rule it out), gives (tags it adds),
// f (the families it belongs to; none = all), w (weight).
const P = (id, o = {}) => ({ id, needs: [], not: [], gives: [], f: null, w: 10, ...o });
const A = 'animal', C = 'machine', D = 'demon', F = 'fungus', K = 'crystal';
const FAM = [A, C, D, F, K];

const SLOTS = {
  origin: [
    P('dark_world', { gives: ['dark'], f: [A, F, K] }),
    P('heavy_world', { gives: ['high_g'], f: [A, K] }),
    P('light_world', { gives: ['low_g'], f: [A, F] }),
    P('sea_world', { gives: ['wet'], f: [A, F] }),
    P('hot_world', { gives: ['hot'], f: [A, K] }),
    P('open_space', { gives: ['vacuum_ok'], f: [K, F] }),
    P('built', { gives: ['vacuum_ok', 'dry', 'powered'], f: [C], w: 30 }),
    P('elsewhere', { gives: ['hot', 'dry'], f: [D] }),
    P('elsewhere_cold', { gives: ['cold', 'dark'], f: [D] }),
  ],
  body: [
    P('two_legs', { gives: ['legs', 'hands', 'tall'], not: ['high_g'], f: [A, C, D], m: [30, 600] }),
    P('four_legs', { gives: ['legs'], f: [A, C, D], m: [10, 3000] }),
    P('six_low_legs', { gives: ['legs', 'low'], f: [A, C, K], m: [1, 800] }),
    P('many_legs', { gives: ['legs', 'low', 'long'], f: [A, C], m: [5, 400] }),
    P('limbless', { gives: ['low', 'long', 'nolegs'], f: [A, D, F], m: [5, 5000] }),
    P('shell_dome', { gives: ['low', 'shell'], f: [A, K, F], m: [20, 2000] }),
    P('wheel', { gives: ['round', 'nolegs'], f: [C, K], m: [20, 1500] }),
    P('floating_bag', { gives: ['floats', 'soft', 'nolegs'], not: ['high_g', 'dry'], f: [A, F], m: [2, 200] }),
    P('cloud_of_small', { gives: ['cloud', 'nolegs'], f: [C, D, F], m: [1, 60] }),
    P('hovering_frame', { gives: ['floats', 'nolegs'], f: [C], m: [5, 300] }),
  ],
  skin: [
    P('hide', { gives: ['skin'], not: ['cloud'], f: [A] }),
    P('fur', { gives: ['skin', 'burns'], not: ['wet', 'hot', 'cloud', 'shell'], f: [A] }),
    P('scales', { gives: ['plated1'], not: ['cloud'], f: [A, D] }),
    P('horn_plate', { gives: ['plated2', 'heavy'], not: ['cloud', 'floats'], f: [A, D] }),
    P('slime', { gives: ['skin', 'needs_wet'], not: ['dry', 'hot', 'cloud'], f: [A, F] }),
    P('metal_plate', { gives: ['plated2', 'heavy', 'conducts'], not: ['cloud'], f: [C] }),
    P('ceramic_tile', { gives: ['plated1', 'brittle'], not: ['cloud'], f: [C] }),
    P('bare_frame', { gives: ['conducts'], f: [C] }),
    P('embers', { gives: ['glows'], f: [D] }),
    P('smoke', { gives: ['glows', 'soft'], f: [D] }),
    P('bark', { gives: ['plated1', 'burns'], not: ['cloud'], f: [F] }),
    P('threads', { gives: ['skin', 'burns'], f: [F] }),
    P('crystal', { gives: ['plated2', 'brittle', 'heavy'], not: ['cloud', 'floats'], f: [K] }),
    P('sand_crust', { gives: ['plated1', 'brittle'], not: ['cloud'], f: [K] }),
  ],
  moves: [
    P('walks', { needs: ['legs'], gives: ['on_floor'] }),
    P('runs', { needs: ['legs'], not: ['heavy'], gives: ['on_floor', 'fast'] }),
    P('climbs', { needs: ['legs'], not: ['heavy', 'tall'], gives: ['on_floor', 'climbs'] }),
    P('leaps', { needs: ['legs'], not: ['heavy', 'high_g'], gives: ['on_floor', 'fast'] }),
    P('slides', { needs: ['nolegs', 'low'], gives: ['on_floor'] }),
    P('creeps', { needs: ['shell'], gives: ['on_floor', 'slow'] }),
    P('rolls', { needs: ['round'], gives: ['on_floor', 'fast'] }),
    P('drifts', { needs: ['floats'], gives: ['in_air'] }),
    P('flits', { needs: ['cloud'], gives: ['in_air', 'fast'] }),
    P('burrows', { needs: ['low'], not: ['floats', 'soft'], gives: ['on_floor', 'burrows'] }),
  ],
  breathes: [
    P('our_air', { gives: ['needs_air'], not: ['powered', 'vacuum_ok'], f: [A, F, D] }),
    P('other_air', { gives: ['carries_air'], not: ['powered', 'vacuum_ok', 'cloud'], f: [A, F] }),
    P('holds_breath', { gives: ['short_time'], not: ['powered', 'vacuum_ok'], f: [A] }),
    P('nothing_power', { needs: ['powered'], gives: ['needs_power'], f: [C] }),
    P('heat', { needs: ['hot'], gives: ['needs_heat'], f: [D, K] }),
    P('warmth_of_others', { needs: ['cold'], gives: ['needs_heat'], f: [D] }),
    P('light', { needs: ['vacuum_ok'], not: ['powered'], gives: ['needs_light'], f: [K, F] }),
    P('minerals', { gives: ['eats_rock'], f: [K] }),
  ],
  sense1: [
    P('sight', { gives: ['sees'], not: ['dark'] }),
    P('light_seeker', { gives: ['sees', 'to_light'] }),
    P('radio', { gives: ['hears_radio'], f: [C, K, D] }),
    P('smell', { gives: ['smells'], not: ['dry'], f: [A, F, D] }),
    P('sound', { gives: ['hears'] }),
    P('ground', { gives: ['feels'], needs: ['on_floor'] }),
  ],
  gets_in: [
    P('through_the_door', { gives: ['door'] }),
    P('cuts_a_hole', { gives: ['hole'], f: [C, K] }),
    P('acid_hole', { gives: ['hole'], f: [A, F], needs: ['skin'] }),
    P('digs_under', { gives: ['hole'], needs: ['burrows'], w: 30 }),
    P('drops_in_pods', { gives: ['hole', 'fast_in'] }),
    P('stowed_in_cargo', { gives: ['hidden'], not: ['heavy'] }),
    P('through_a_tear', { gives: ['tear'], f: [D], w: 40 }),
    P('through_the_network', { gives: ['net'], needs: ['powered'], f: [C] }),
  ],
  weapon: [
    P('bite', { needs: ['skin'], gives: ['near', 'kinetic'], not: ['cloud'], f: [A] }),
    P('claws', { gives: ['near', 'kinetic'], not: ['cloud', 'round', 'floats'], f: [A, D, K] }),
    P('ram', { gives: ['near', 'kinetic', 'shoves'], not: ['cloud', 'floats', 'soft'] }),
    P('sting', { gives: ['near', 'chemical'], f: [A, F] }),
    P('spit_acid', { gives: ['far', 'chemical'], f: [A, F], not: ['cloud'] }),
    P('spines', { gives: ['far', 'kinetic'], f: [A, K, F], not: ['cloud'] }),
    P('shock', { gives: ['near', 'energy'], f: [C, A, K] }),
    P('cutter', { gives: ['near', 'thermal'], f: [C], not: ['cloud'] }),
    P('bolt_gun', { gives: ['far', 'kinetic'], f: [C], not: ['cloud'] }),
    P('beam', { gives: ['far', 'energy'], f: [C, K, D], not: ['cloud'] }),
    P('burning_touch', { gives: ['near', 'thermal'], f: [D] }),
    P('chilling_touch', { gives: ['near', 'thermal'], needs: ['cold'], f: [D] }),
    P('drains_power', { gives: ['near', 'energy', 'power'], f: [C, D, K] }),
    P('choking_dust', { gives: ['near', 'chemical'], f: [F] }),
  ],
  mind: [
    P('swarm', { gives: ['m_swarm'] }),
    P('pack', { gives: ['m_pack'], f: [A, C, D] }),
    P('raider', { gives: ['m_raid'], f: [A, C, D] }),
    P('siege', { gives: ['m_siege'] }),
    P('stalker', { gives: ['m_stalk'], f: [A, D, C] }),
    P('orders', { gives: ['m_orders'], needs: ['powered'], f: [C], w: 20 }),
    P('led', { gives: ['m_led'] }),
    P('curious', { gives: ['m_curious'], w: 5 }),
  ],
  wants: [
    P('food', { f: [A, F], not: ['powered'], gives: ['w_food'] }),
    P('nest', { f: [A, F, K], gives: ['w_nest'] }),
    P('metal', { f: [C, K], gives: ['w_metal'] }),
    P('power', { f: [C, D, K], gives: ['w_power'] }),
    P('heat', { f: [D, K], needs: ['needs_heat'], gives: ['w_heat'] }),
    P('water', { f: [A, F], gives: ['w_water'] }),
    P('quiet', { gives: ['w_quiet'] }),
    P('way_out', { f: [C, D, A], not: ['cloud'], gives: ['w_out'] }),
    P('something_it_lost', { gives: ['w_lost'], w: 5 }),
    P('territory', { f: [A, F, K, D], gives: ['w_terr'] }),
  ],
  fears: [
    P('bright_light', { not: ['to_light', 'glows'], gives: ['f_light'] }),
    P('fire', { needs: ['burns'], gives: ['f_fire'], w: 40 }),
    P('water_spray', { f: [D, K, C], not: ['wet'], gives: ['f_water'] }),
    P('loud_sound', { needs: ['hears'], gives: ['f_sound'], w: 30 }),
    P('cold', { needs: ['hot'], gives: ['f_cold'], w: 30 }),
    P('dry_air', { needs: ['needs_wet'], gives: ['f_dry'], w: 40 }),
    P('losing_its_leader', { needs: ['m_led'], gives: ['f_leader'], w: 40 }),
    P('radio_noise', { needs: ['hears_radio'], gives: ['f_radio'], w: 30 }),
    P('losses', { not: ['m_swarm', 'm_orders'], gives: ['f_loss'] }),
    P('nothing', { needs: ['m_orders'], gives: [] }),
    P('pain', { gives: [], w: 1 }),
  ],
  leaves: [
    P('bodies', { not: ['powered', 'glows'] }),
    P('wreck_and_parts', { needs: ['powered'], w: 30 }),
    P('eggs', { f: [A] }),
    P('spores', { f: [F], w: 30 }),
    P('acid_pools', { needs: ['chemical'] }),
    P('ash', { f: [D] }),
    P('shards', { f: [K], w: 20 }),
    P('foul_air', { needs: ['carries_air'], w: 30 }),
    P('live_batteries', { needs: ['powered'] }),
  ],
};
const ORDER = Object.keys(SLOTS);

function allowed(p, fam, tags) {
  return (!p.f || p.f.includes(fam)) && p.needs.every(t => tags.has(t)) && !p.not.some(t => tags.has(t));
}

const KMH = { run: [25.5, 0.26, 22, 0.6], fly: [142.8, 0.24, 2.4, 0.72] };
const topSpeed = (M, how) => { const [a, b, h, i] = KMH[how]; return a * M ** b * (1 - Math.exp(-h * M ** -i)) / 3.6; };

// What answers exist against a species, by kind of answer. The rule: at least two kinds.
function answers(t) {
  const a = { fight: [], hide: [], place: [], end: [] };
  if (t.has('brittle')) a.fight.push('blunt blows');
  if (t.has('skin') || t.has('soft')) a.fight.push('cuts');
  if (t.has('conducts')) a.fight.push('electric shock');
  if (t.has('burns')) a.fight.push('flame');
  if (t.has('plated1') || t.has('plated2')) a.fight.push('aim for the joints');
  if (t.has('f_leader') || t.has('m_led')) a.fight.push('fell the leader');
  if (t.has('sees')) a.hide.push('dark, smoke');
  if (t.has('to_light')) a.hide.push('a lamp as a lure');
  if (t.has('hears')) a.hide.push('keep quiet');
  if (t.has('feels')) a.hide.push('stand still');
  if (t.has('smells')) a.hide.push('wind and masking');
  if (t.has('hears_radio')) a.hide.push('radios off');
  if (t.has('needs_air')) a.place.push('vent the section');
  if (t.has('short_time')) a.place.push('hold the door until it tires');
  if (t.has('needs_heat')) a.place.push('chill the section');
  if (t.has('needs_light')) a.place.push('lamps out');
  if (t.has('needs_power')) a.place.push('cut the power it feeds on');
  if (t.has('carries_air')) a.place.push('break its air tank');
  if (t.has('net')) a.place.push('unplug the section');
  for (const [k, v] of [['f_light', 'floodlights'], ['f_water', 'fire hoses'], ['f_sound', 'sirens'], ['f_cold', 'cold'], ['f_dry', 'dry air'], ['f_radio', 'radio noise'], ['f_fire', 'fire line']]) if (t.has(k)) a.place.push(v);
  for (const [k, v] of [['w_food', 'lay out food away from the doors'], ['w_metal', 'give it scrap'], ['w_power', 'lead it off with a live cable'], ['w_heat', 'a heater outside'], ['w_water', 'open a tank outside'], ['w_quiet', 'shut down the noise it came for'], ['w_out', 'offer passage'], ['w_lost', 'give it back']]) if (t.has(k)) a.end.push(v);
  return a;
}

function make(seed) {
  const d = new Draw(seed);
  const fam = FAM[d.below(FAM.length)];
  const tags = new Set(); const sp = { fam, parts: {} };
  let stuck = null;
  for (const slot of ORDER) {
    const opts = SLOTS[slot].filter(p => allowed(p, fam, tags));
    if (!opts.length) { stuck = slot; break; }
    let r = d.below(opts.reduce((s, p) => s + p.w, 0));
    const pick = opts.find(p => (r -= p.w) < 0);
    sp.parts[slot] = pick.id; pick.gives.forEach(t => tags.add(t));
    if (slot === 'body') sp.range = pick.m;
  }
  if (stuck) return { stuck, sp };
  // mass on a log scale in the body's range, in 1/1000 steps
  const [lo, hi] = sp.range; const u = d.below(1000) / 1000;
  sp.mass = lo * (hi / lo) ** u;
  const plate = tags.has('plated2') ? 0.35 : tags.has('plated1') ? 0.15 : 0;
  const how = tags.has('in_air') ? 'fly' : 'run';
  let v = topSpeed(sp.mass, how) * (1 - plate);
  if (sp.parts.moves === 'walks') v *= 0.45;
  if (['slides', 'burrows'].includes(sp.parts.moves)) v *= 0.3;
  if (sp.parts.moves === 'creeps') v *= 0.12;
  if (sp.parts.moves === 'climbs') v *= 0.6;
  if (sp.parts.moves === 'drifts') v *= 0.12;
  if (sp.parts.moves === 'flits') v *= 0.35;
  sp.speed = v; sp.health = 14 * sp.mass ** 0.4 * (1 + plate); sp.plate = plate;
  sp.tags = tags; sp.ans = answers(tags);
  return { sp };
}

if (require.main === module) main();
function main() {
  const N = Number(process.argv[2] || 100000);
  let stuck = {}, kinds = [0, 0, 0, 0, 0], sig = new Set(), glance = new Set(), few = 0, sp0 = [];
  const fighters = [];
  for (let s = 1; s <= N; s++) {
    const r = make(s);
    if (r.stuck) { stuck[r.stuck] = (stuck[r.stuck] || 0) + 1; continue; }
    const k = Object.values(r.sp.ans).filter(a => a.length).length;
    kinds[k]++; if (k < 2) few++;
    sig.add(r.sp.fam + Object.values(r.sp.parts).join());
    glance.add(['body', 'skin', 'moves', 'weapon', 'mind'].map(x => r.sp.parts[x]).join());
  }
  console.log('seeds', N, 'stuck', stuck, 'answers by number of kinds (0..4)', kinds);
  console.log('distinct part lists met', sig.size, ' distinct at a glance (body, skin, moves, weapon, mind)', glance.size);
  console.log('parts in all', ORDER.reduce((n, s) => n + SLOTS[s].length, 0), 'slots', ORDER.length);

  // exact count of every legal part list, by walking the choices with the tags as the state
  function count(slots, fam) {
    const memo = new Map();
    // only the tags a later slot asks about matter to the count
    const later = slots.map((_, i) => new Set(slots.slice(i).flatMap(x => SLOTS[x].flatMap(p => [...p.needs, ...p.not]))));
    const go = (i, tags) => {
      if (i === slots.length) return 1n;
      const key = i + '|' + [...tags].filter(t => later[i].has(t)).sort().join();
      if (memo.has(key)) return memo.get(key);
      let n = 0n;
      for (const p of SLOTS[slots[i]]) if (allowed(p, fam, tags)) { const t = new Set(tags); p.gives.forEach(x => t.add(x)); n += go(i + 1, t); }
      memo.set(key, n); return n;
    };
    return go(0, new Set());
  }
  let tot = 0n; for (const f of FAM) { const c = count(ORDER, f); tot += c; console.log('  ', f, c.toString()); }
  console.log('every legal part list', tot.toString());

  // how often must the "not like the last five" rule draw again?
  let recent = [], redraws = 0, maxre = 0, met = 0; let seed = 777n;
  for (let a = 1; a <= 5000; a++) {
    for (let t = 0; ; t++) {
      const r = make(mix(seed ^ BigInt(a * 1000 + t)));
      if (r.stuck) continue;
      const g = ['body', 'skin', 'moves', 'weapon', 'mind'].map(x => r.sp.parts[x]);
      if (recent.every(o => o.filter((x, i) => x !== g[i]).length >= 3)) { recent.push(g); if (recent.length > 5) recent.shift(); redraws += t; maxre = Math.max(maxre, t); met++; break; }
    }
  }
  console.log('5000 attacks in a row: redraws an attack', (redraws / met).toFixed(2), 'worst', maxre);

  for (const s of (process.argv[3] || '3,8,11,12').split(',').map(Number)) {
    const { sp, stuck } = make(s); if (stuck) { console.log(s, 'stuck', stuck); continue; }
    console.log('\nseed', s, sp.fam, JSON.stringify(sp.parts));
    console.log('  mass', sp.mass.toFixed(0), 'kg  top speed', sp.speed.toFixed(1), 'm/s  health', sp.health.toFixed(0), 'plate', sp.plate);
    console.log('  answers', JSON.stringify(sp.ans));
  }
  const t0 = process.hrtime.bigint(); for (let i = 0; i < 10000; i++) make(i); console.log('\nmaking one:', Number(process.hrtime.bigint() - t0) / 1e4 / 1e3, 'us (node)');
}
module.exports = { make };
