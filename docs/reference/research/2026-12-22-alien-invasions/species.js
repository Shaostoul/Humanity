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
const BODIES = [A, C, D, F, K];
// The other forms of existence (section 2.8): beings that are not bodies from another planet. They draw
// only parts that name them, so a tune never gets legs and a slice never gets fur.
const E = 'field', S = 'slice', H = 'shared mind', T = 'other pace', N = 'pattern';
const OTHERS = [E, S, H, T, N];
const FAMS = [...BODIES, ...OTHERS];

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
    P('storm_sky', { gives: ['charged'], f: [E] }),
    P('star_skin', { gives: ['charged', 'hot'], f: [E] }),
    P('elsewhere_bright', { gives: ['charged'], f: [E] }),
    P('elsewhere_deeper', { gives: ['slice'], f: [S] }),
    P('warm_sea', { gives: ['link'], f: [H] }),
    P('nest_world', { gives: ['link'], f: [H] }),
    P('old_network', { gives: ['link', 'powered'], f: [H] }),
    P('elsewhere_crowded', { gives: ['link'], f: [H] }),
    P('hot_dense_world', { gives: ['quick'], f: [T] }),
    P('deep_cold', { gives: ['slow_pace'], f: [T] }),
    P('elsewhere_quick', { gives: ['quick'], f: [T] }),
    P('elsewhere_slow', { gives: ['slow_pace'], f: [T] }),
    P('far_signal', { gives: ['copies'], f: [N] }),
    P('old_recording', { gives: ['copies'], f: [N] }),
    P('elsewhere_song', { gives: ['copies'], f: [N] }),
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
    P('ball_of_light', { gives: ['floats'], f: [E], m: [5, 300] }),
    P('crawling_arc', { gives: ['arc'], f: [E], m: [5, 200] }),
    P('glow_round_metal', { gives: ['wears_metal'], f: [E], m: [20, 800] }),
    P('one_slice', { f: [S], m: [50, 5000] }),
    P('many_slices', { gives: ['pieces'], f: [S], m: [50, 2000] }),
    P('long_slice', { gives: ['pieces'], f: [S], m: [100, 8000] }),
    P('many_walkers', { gives: ['legs'], not: ['powered'], f: [H], m: [1, 40] }),
    P('many_flyers', { gives: ['cloud'], not: ['powered'], f: [H], m: [0.05, 2] }),
    P('spread_mat', { gives: ['mat', 'low', 'nolegs'], not: ['powered'], f: [H], m: [20, 900] }),
    P('borrowed_machines', { gives: ['borrowed'], needs: ['powered'], f: [H], m: [5, 600] }),
    P('quick_runner', { gives: ['legs'], needs: ['quick'], f: [T], m: [2, 80] }),
    P('quick_flyer', { gives: ['cloud'], needs: ['quick'], f: [T], m: [0.2, 10] }),
    P('slow_column', { gives: ['tall'], needs: ['slow_pace'], f: [T], m: [500, 20000] }),
    P('slow_sheet', { gives: ['low'], needs: ['slow_pace'], f: [T], m: [200, 9000] }),
    P('a_tune', { gives: ['heard'], f: [N], m: [5, 300] }),
    P('a_drift_of_colour', { gives: ['seen'], f: [N], m: [5, 300] }),
    P('a_growing_pattern', { gives: ['grown'], f: [N], m: [5, 300] }),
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
    P('steady_glow', { f: [E] }), P('crackle', { f: [E] }), P('faint_shimmer', { f: [E] }),
    P('cut_face', { f: [S] }), P('blank_shine', { f: [S] }), P('changing_rind', { f: [S] }),
    P('thin_shell', { gives: ['brittle'], not: ['powered', 'mat'], f: [H] }),
    P('soft_skin', { gives: ['skin'], not: ['powered'], f: [H] }),
    P('borrowed_casing', { needs: ['borrowed'], f: [H] }),
    P('lean_hide', { gives: ['skin'], needs: ['quick'], f: [T] }),
    P('bright_scales', { gives: ['plated1'], needs: ['quick'], f: [T] }),
    P('stone_rind', { gives: ['plated2', 'brittle'], needs: ['slow_pace'], f: [T] }),
    P('old_ice', { gives: ['brittle', 'melts'], needs: ['slow_pace'], f: [T] }),
    P('worn_by_speakers', { needs: ['heard'], f: [N] }), P('worn_by_birds', { needs: ['heard'], f: [N] }),
    P('worn_by_crew', { needs: ['heard'], f: [N] }), P('worn_by_screens', { needs: ['seen'], f: [N] }),
    P('worn_by_drones', { not: ['grown'], f: [N] }), P('worn_by_metal', { needs: ['grown'], f: [N] }),
    P('worn_by_frost', { needs: ['grown'], f: [N] }),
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
    P('along_wires', { f: [E] }), P('drifts_on_air', { needs: ['floats'], f: [E] }), P('jumps_gaps', { f: [E] }),
    P('comes_and_goes', { f: [S] }), P('slides_past', { f: [S] }),
    P('spreads', { needs: ['mat'], f: [H] }), P('drives', { needs: ['borrowed'], f: [H] }),
    P('in_bursts', { needs: ['quick'], gives: ['overheats'], f: [T], w: 30 }),
    P('by_the_hour', { needs: ['slow_pace'], f: [T] }),
    P('copies_itself', { f: [N] }),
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
    P('current', { gives: ['needs_power'], f: [E] }), P('lightning', { gives: ['needs_charge'], f: [E] }),
    P('nothing_we_know', { f: [S] }),
    P('shared_air', { gives: ['needs_air'], not: ['powered'], f: [H] }),
    P('borrowed_power', { gives: ['needs_power'], needs: ['powered'], f: [H] }),
    P('fast_breath', { gives: ['needs_air'], needs: ['quick'], f: [T] }),
    P('hardly_at_all', { needs: ['slow_pace'], f: [T] }),
    P('being_repeated', { f: [N] }),
  ],
  sense1: [
    P('sight', { gives: ['sees'], not: ['dark'] }),
    P('light_seeker', { gives: ['sees', 'to_light'] }),
    P('radio', { gives: ['hears_radio'], f: [C, K, D] }),
    P('smell', { gives: ['smells'], not: ['dry'], f: [A, F, D] }),
    P('sound', { gives: ['hears'] }),
    P('ground', { gives: ['feels'], needs: ['on_floor'] }),
    P('live_current', { gives: ['feels_current'], f: [E] }), P('radio_waves', { gives: ['hears_radio'], f: [E] }),
    P('moving_weight', { gives: ['feels_weight'], f: [S] }),
    P('all_its_eyes', { gives: ['sees_as_one'], f: [H] }), P('all_its_ears', { gives: ['hears', 'sees_as_one'], f: [H] }),
    P('quick_sight', { gives: ['quick_eyes'], needs: ['quick'], f: [T] }),
    P('warmth', { gives: ['feels_warmth'], needs: ['slow_pace'], f: [T] }),
    P('echo', { gives: ['hears_itself'], f: [N] }),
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
    P('along_cables', { gives: ['cable'], f: [E] }), P('through_an_antenna', { gives: ['cable'], f: [E] }),
    P('a_thin_place', { gives: ['tear'], f: [S, E, T] }),
    P('through_a_shut_door_nobody_locked', { gives: ['door'], not: ['powered'], f: [H, T] }),
    P('in_the_cargo', { gives: ['hidden'], not: ['tall'], f: [H, T, N] }),
    P('through_the_ships_network', { gives: ['net'], needs: ['powered'], f: [H] }),
    P('grows_through_a_seam', { gives: ['hole'], needs: ['slow_pace'], f: [T] }),
    P('by_radio', { f: [N] }), P('in_a_recording', { f: [N] }),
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
    P('arcs', { gives: ['near', 'energy'], f: [E] }), P('empties_batteries', { gives: ['near', 'energy'], f: [E] }),
    P('scorch', { gives: ['near', 'thermal'], f: [E] }),
    P('closes_on_you', { gives: ['near', 'kinetic'], f: [S] }), P('takes_things_out_of_shut_boxes', { f: [S] }),
    P('many_small_bites', { gives: ['near', 'kinetic'], not: ['powered', 'mat'], f: [H] }),
    P('many_stings', { gives: ['near', 'chemical'], not: ['powered'], f: [H] }),
    P('turns_tools_on_you', { gives: ['near', 'kinetic'], needs: ['borrowed'], f: [H] }),
    P('quick_claws', { gives: ['near', 'kinetic'], needs: ['quick'], f: [T] }),
    P('quick_sting', { gives: ['near', 'chemical'], needs: ['quick'], f: [T] }),
    P('slow_crush', { gives: ['near', 'kinetic'], needs: ['slow_pace'], f: [T] }),
    P('stops_the_work', { f: [N] }), P('drowns_out_talk', { not: ['grown'], f: [N] }),
    P('shakes_things_loose', { gives: ['kinetic'], f: [N] }),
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
    P('drawn_like_a_moth', { f: [E], w: 20 }), P('playful', { f: [E] }),
    P('does_not_know_we_are_here', { gives: ['unaware'], not: ['quick'], f: [S, T], w: 20 }), P('puzzled', { f: [S] }),
    P('one_mind', { gives: ['m_one'], f: [H] }),
    P('hungry_pack', { needs: ['quick'], f: [T] }),
    P('no_mind', { f: [N] }), P('somebodys_message', { gives: ['message'], f: [N] }),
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
    P('a_live_cable', { gives: ['w_power'], f: [E] }), P('the_storm_again', { gives: ['w_storm'], f: [E] }),
    P('to_get_free', { gives: ['w_free'], f: [S] }), P('a_lost_piece', { gives: ['w_lost'], f: [S] }), P('to_pass', { gives: ['w_out'], f: [S] }),
    P('room_to_grow', { gives: ['w_room'], f: [H] }), P('feed', { gives: ['w_food'], not: ['powered', 'slow_pace'], f: [H, T] }),
    P('someone_to_talk_to', { gives: ['w_talk'], f: [H] }),
    P('warm_ground', { gives: ['w_heat'], needs: ['slow_pace'], f: [T] }),
    P('to_be_finished', { gives: ['w_finish'], f: [N] }), P('to_reach_someone', { gives: ['w_reach'], needs: ['message'], f: [N] }),
    P('to_go_on', { f: [N] }),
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
    P('being_earthed', { gives: ['f_earth'], f: [E], w: 30 }), P('metal_mesh', { gives: ['f_mesh'], f: [E] }),
    P('being_pinned', { gives: ['f_pin'], f: [S], w: 30 }), P('swung_weights', { gives: ['f_swing'], f: [S] }),
    P('being_cut_off', { gives: ['f_cut'], f: [H], w: 30 }), P('sharp_smoke', { gives: ['f_smoke'], not: ['powered'], f: [H] }),
    P('its_own_heat', { needs: ['overheats'], f: [T], w: 30 }), P('deeper_cold', { gives: ['f_slowcold'], needs: ['slow_pace'], f: [T] }),
    P('silence', { gives: ['f_silence'], f: [N], w: 20 }), P('its_opposite', { gives: ['f_opposite'], f: [N] }),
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
    P('burnt_boards', { f: [E] }), P('magnetised_tools', { f: [E] }), P('sharp_ozone', { f: [E] }),
    P('mirror_image_things', { f: [S] }), P('smooth_cut_pieces', { f: [S] }),
    P('small_bodies', { not: ['powered'], f: [H] }), P('machines_to_start_clean', { needs: ['powered'], f: [H] }), P('a_piece_that_remembers', { f: [H] }),
    P('shed_husks', { needs: ['quick'], f: [T] }), P('a_bent_wall', { needs: ['slow_pace'], f: [T] }),
    P('a_recording_to_study', { f: [N] }), P('crew_who_cannot_stop_humming', { needs: ['heard'], f: [N] }), P('machines_to_reset', { not: ['grown'], f: [N] }),
  ],
};
const ORDER = Object.keys(SLOTS);

function allowed(p, fam, tags) {
  // the other forms take only parts that name them, except a plain way of moving that fits their legs
  const open = !p.f && (BODIES.includes(fam) || p.needs.some(t => t === 'legs' || t === 'cloud') || p.id === 'pain');
  return (open || (p.f && p.f.includes(fam))) && p.needs.every(t => tags.has(t)) && !p.not.some(t => tags.has(t));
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
  if (t.has('needs_air')) a.place.push('draw it into a craft lock and pump it down');
  if (t.has('short_time')) a.place.push('hold the door until it tires');
  if (t.has('needs_heat')) a.place.push('draw it into a small cold room');
  if (t.has('needs_light')) a.place.push('lamps out');
  if (t.has('needs_power')) a.place.push('cut the power it feeds on');
  if (t.has('carries_air')) a.place.push('break its air tank');
  if (t.has('net')) a.place.push('unplug the section');
  for (const [k, v] of [['f_light', 'floodlights'], ['f_water', 'fire hoses'], ['f_sound', 'sirens'], ['f_cold', 'cold'], ['f_dry', 'dry air'], ['f_radio', 'radio noise'], ['f_fire', 'fire line']]) if (t.has(k)) a.place.push(v);
  // the other forms of existence
  if (t.has('m_one')) { a.fight.push('thin them out: fewer bodies, duller mind'); a.end.push('persuade one and you persuade all'); }
  if (t.has('sees_as_one')) a.hide.push('fool one and you fool them all');
  if (t.has('link')) a.place.push('jam the link, or shut doors between its bodies');
  if (t.has('charged')) { a.fight.push('break the solid piece it rides on'); a.place.push('an earthed cable drains it'); }
  if (t.has('feels_current')) a.hide.push('a live cable elsewhere as a lure');
  if (t.has('slice')) { a.fight.push('strike only while a piece is here'); a.place.push('pin a piece while it is here'); }
  if (t.has('feels_weight')) a.hide.push('keep still; swing a heavy load as a lure');
  if (t.has('quick')) a.place.push('hold the door until it overheats');
  if (t.has('quick_eyes')) a.hide.push('move very slowly');
  if (t.has('slow_pace')) { a.fight.push('it cannot dodge'); a.place.push('cool it, or move what it grows towards'); }
  if (t.has('unaware')) a.end.push('leave it a message it has time to notice');
  if (t.has('copies')) { a.place.push('break the chain of copies'); a.hide.push('turn off whatever repeats it'); }
  if (t.has('f_opposite')) a.place.push('play its opposite');
  for (const [k, v] of [['w_storm', 'show it the way back to the storm'], ['w_free', 'free the part that is caught'], ['w_room', 'give it a place of its own'], ['w_talk', 'talk to it'], ['w_finish', 'finish it'], ['w_reach', 'pass the message on']]) if (t.has(k)) a.end.push(v);
  for (const [k, v] of [['w_food', 'lay out food away from the doors'], ['w_metal', 'give it scrap'], ['w_power', 'lead it off with a live cable'], ['w_heat', 'a heater outside'], ['w_water', 'open a tank outside'], ['w_quiet', 'shut down the noise it came for'], ['w_out', 'offer passage'], ['w_lost', 'give it back']]) if (t.has(k)) a.end.push(v);
  return a;
}

function make(seed, fams = BODIES) {
  const d = new Draw(seed);
  const fam = fams[d.below(fams.length)];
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
  if (sp.parts.moves === 'spreads') v = 0.3;
  if (sp.parts.moves === 'by_the_hour') v = 0.001; // about 4 m an hour
  if (['copies_itself', 'comes_and_goes'].includes(sp.parts.moves)) v = 0; // it is not a thing that travels
  if (['along_wires', 'jumps_gaps', 'drifts_on_air', 'slides_past'].includes(sp.parts.moves)) v = 4;
  if (tags.has('overheats')) v *= 2; // twice our pace, for seconds
  sp.speed = v; sp.health = 14 * sp.mass ** 0.4 * (1 + plate); sp.plate = plate;
  sp.tags = tags; sp.ans = answers(tags);
  return { sp };
}

if (require.main === module) {
  console.log('== the first five families: bodies from other planets'); main(BODIES, process.argv[3] || '3,8,11,12');
  console.log('\n== the other forms of existence'); main(OTHERS, process.argv[4] || '1,2,3,4,5');
  console.log('\n== all ten together'); main(FAMS, '');
}
function main(FAM, show) {
  const N = Number(process.argv[2] || 100000);
  let stuck = {}, kinds = [0, 0, 0, 0, 0], sig = new Set(), glance = new Set(), few = 0, sp0 = [];
  // An emptied lock or a cold room is not always near (ship-life-support.md 13.3: a hall can never be
  // emptied), so a species with nothing better for its second kind of answer is drawn again.
  const ROOMS = ['draw it into a craft lock and pump it down', 'draw it into a small cold room'];
  let leans = 0;
  for (let s = 1; s <= N; s++) {
    const r = make(s, FAM);
    if (r.stuck) { stuck[r.stuck] = (stuck[r.stuck] || 0) + 1; continue; }
    const k = Object.values(r.sp.ans).filter(a => a.length).length;
    kinds[k]++; if (k < 2) few++;
    if (k === 2 && r.sp.ans.place.length && r.sp.ans.place.every(a => ROOMS.includes(a))) leans++;
    sig.add(r.sp.fam + Object.values(r.sp.parts).join());
    glance.add(['body', 'skin', 'moves', 'weapon', 'mind'].map(x => r.sp.parts[x]).join());
  }
  console.log('seeds', N, 'stuck', stuck, 'answers by number of kinds (0..4)', kinds, 'only an emptied or cold room for the second (drawn again)', leans);
  console.log('distinct part lists met', sig.size, ' distinct at a glance (body, skin, moves, weapon, mind)', glance.size);
  console.log('parts in all', ORDER.reduce((n, s) => n + SLOTS[s].filter(p => !p.f || p.f.some(x => FAM.includes(x))).length, 0), 'slots', ORDER.length);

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
      const r = make(mix(seed ^ BigInt(a * 1000 + t)), FAM);
      if (r.stuck) continue;
      const g = ['body', 'skin', 'moves', 'weapon', 'mind'].map(x => r.sp.parts[x]);
      if (recent.every(o => o.filter((x, i) => x !== g[i]).length >= 3)) { recent.push(g); if (recent.length > 5) recent.shift(); redraws += t; maxre = Math.max(maxre, t); met++; break; }
    }
  }
  console.log('5000 attacks in a row: redraws an attack', (redraws / met).toFixed(2), 'worst', maxre);

  for (const s of show.split(',').filter(Boolean).map(Number)) {
    const { sp, stuck } = make(s, FAM); if (stuck) { console.log(s, 'stuck', stuck); continue; }
    console.log('\nseed', s, sp.fam, JSON.stringify(sp.parts));
    console.log('  mass', sp.mass.toFixed(0), 'kg  top speed', sp.speed.toFixed(1), 'm/s  health', sp.health.toFixed(0), 'plate', sp.plate);
    console.log('  answers', JSON.stringify(sp.ans));
  }
  const t0 = process.hrtime.bigint(); for (let i = 0; i < 10000; i++) make(i, FAM); console.log('\nmaking one:', Number(process.hrtime.bigint() - t0) / 1e4 / 1e3, 'us (node)');
}
module.exports = { make };
