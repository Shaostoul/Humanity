#!/usr/bin/env node
// THE SOUNDS OF A HIT, AND THE CALLS OF CREATURES, MADE HERE (2026-12-23; docs/design/alien-invasions.md
// sections 10 and 14). Nobody recorded them and nothing is downloaded: each is worked out from the
// numbers below, so they are ours to give away (CC0, assets/audio/LICENSE.md).
//
//   node scripts/make-hit-sounds.js           write assets/audio/sfx/<name>.wav
//   node scripts/make-hit-sounds.js --check   say whether the files are what this script makes
//
// After a change also run `just loudness`: how loud each sound is, is measured from the files.
//
// A blow is heard as three things at once: the THUMP of something heavy giving way (a low tone that
// falls in pitch as it dies), the SLAP of the surface (a burst of noise, dull for a body, sharp for
// something hard), and the RING of whatever struck, if it is hard. So each sound is a few of these:
//   thump  from and to are its pitch in Hz; fade is how long it takes to die down, in seconds
//   noise  low and high are what is let through, in Hz; rise is how long it takes to begin
//   ring   the pitches it rings at, in Hz
//   sweep  noise whose pitch rises to a peak and falls again: something moving fast through the air
//   blast  a horn: the pitches it sounds at, in Hz, held for `lasts` seconds; `edge` is how harsh it is
//   rush   noise that is held for `lasts` seconds and then dies down: water, or steam
//   call   a throat (THROATS) saying something (SAYS), below
// All: at = when it starts, loud = how loud beside the others.
'use strict';
const fs = require('fs');
const path = require('path');

const RATE = 44100;
const SOUNDS = {
  // A blow on you: felt more than heard, low and close.
  body_hit: { seconds: 0.42, parts: [
    { kind: 'thump', at: 0, from: 105, to: 48, fade: 0.085, loud: 1.0 },
    { kind: 'noise', at: 0, low: 90, high: 700, rise: 0.002, fade: 0.045, loud: 1.1 },
    { kind: 'noise', at: 0.004, low: 700, high: 1900, rise: 0.001, fade: 0.012, loud: 0.18 },
  ] },
  // Your fist on something: higher and shorter.
  punch: { seconds: 0.32, parts: [
    { kind: 'thump', at: 0, from: 165, to: 78, fade: 0.05, loud: 0.9 },
    { kind: 'noise', at: 0, low: 250, high: 1500, rise: 0.001, fade: 0.026, loud: 1.3 },
    { kind: 'noise', at: 0.002, low: 1500, high: 3600, rise: 0.001, fade: 0.008, loud: 0.22 },
  ] },
  // Something held in the hand landing on a body: the thump, and the thing itself ringing for a moment.
  sword_hit: { seconds: 0.45, parts: [
    { kind: 'thump', at: 0, from: 150, to: 70, fade: 0.055, loud: 0.8 },
    { kind: 'noise', at: 0, low: 400, high: 2400, rise: 0.001, fade: 0.022, loud: 1.1 },
    { kind: 'ring', at: 0, hz: [612, 1487, 2741], fade: 0.075, loud: 0.3 },
  ] },
  // Anything on steel plate over a hollow hull: hardly any thump, and the plate ringing at pitches that do not belong together.
  steel_hit: { seconds: 0.6, parts: [
    { kind: 'thump', at: 0, from: 210, to: 120, fade: 0.04, loud: 0.45 },
    { kind: 'noise', at: 0, low: 900, high: 5200, rise: 0.0006, fade: 0.010, loud: 0.9 },
    { kind: 'ring', at: 0, hz: [327, 871, 1693, 2790], fade: 0.10, loud: 0.8 },
    { kind: 'noise', at: 0.03, low: 200, high: 700, rise: 0.004, fade: 0.05, loud: 0.25 },
  ] },
  // Anything on a crystal: a crack with nothing dull in it, and the stone ringing like a glass.
  stone_hit: { seconds: 0.7, parts: [
    { kind: 'noise', at: 0, low: 1800, high: 9000, rise: 0.0004, fade: 0.007, loud: 1.0 },
    { kind: 'thump', at: 0, from: 260, to: 170, fade: 0.025, loud: 0.35 },
    { kind: 'ring', at: 0, hz: [1410, 2230, 3670, 5120], fade: 0.16, loud: 0.6 },
    { kind: 'noise', at: 0.05, low: 2500, high: 8000, rise: 0.01, fade: 0.05, loud: 0.16 },
  ] },
  // Crystals grinding steel away. It is started again before it has died down, so it never stops.
  door_eaten: { seconds: 2.1, parts: [
    { kind: 'rush', at: 0, low: 2200, high: 7500, rise: 0.3, lasts: 1.5, fade: 0.16, loud: 1.0 },
    { kind: 'rush', at: 0, low: 420, high: 900, rise: 0.3, lasts: 1.5, fade: 0.16, loud: 0.45 },
    { kind: 'ring', at: 0.21, hz: [2890, 4310], fade: 0.03, loud: 0.30 },
    { kind: 'ring', at: 0.58, hz: [3170, 4630], fade: 0.03, loud: 0.22 },
    { kind: 'ring', at: 0.83, hz: [2710, 4090], fade: 0.03, loud: 0.34 },
    { kind: 'ring', at: 1.29, hz: [3050, 4480], fade: 0.03, loud: 0.26 },
    { kind: 'ring', at: 1.52, hz: [2830, 4220], fade: 0.03, loud: 0.30 },
  ] },
  // A swing that meets nothing.
  sword_swing: { seconds: 0.36, parts: [
    { kind: 'sweep', at: 0, from: 420, peak: 1700, to: 520, width: 0.55, lasts: 0.30, loud: 1.0 },
  ] },
  // Something as big as a person falling: the hip, then the shoulder, and it settles.
  body_fall: { seconds: 0.75, parts: [
    { kind: 'thump', at: 0, from: 92, to: 44, fade: 0.09, loud: 1.0 },
    { kind: 'noise', at: 0, low: 80, high: 600, rise: 0.003, fade: 0.06, loud: 0.7 },
    { kind: 'thump', at: 0.13, from: 110, to: 55, fade: 0.07, loud: 0.65 },
    { kind: 'noise', at: 0.13, low: 120, high: 900, rise: 0.003, fade: 0.05, loud: 0.5 },
    { kind: 'noise', at: 0.22, low: 300, high: 1500, rise: 0.05, fade: 0.11, loud: 0.10 },
  ] },
  // One round from a guard gun: the crack, the push of air behind it, the hall answering, and its working parts.
  guard_gun: { seconds: 0.50, parts: [
    { kind: 'noise', at: 0, low: 1200, high: 5200, rise: 0.0004, fade: 0.007, loud: 1.0 },
    { kind: 'thump', at: 0, from: 190, to: 62, fade: 0.045, loud: 0.9 },
    { kind: 'noise', at: 0.001, low: 250, high: 1600, rise: 0.001, fade: 0.030, loud: 0.9 },
    { kind: 'noise', at: 0.012, low: 160, high: 900, rise: 0.012, fade: 0.120, loud: 0.22 },
    { kind: 'ring', at: 0.028, hz: [1240, 2310, 3470], fade: 0.030, loud: 0.12 },
  ] },
  // What drives attackers off (data/attacks/scares.ron). The horn: two notes a third apart, harsh, with the wall answering.
  guard_horn: { seconds: 2.2, parts: [
    { kind: 'blast', at: 0, hz: [349, 440], rise: 0.03, lasts: 1.7, fade: 0.05, edge: 3.0, loud: 1.0 },
    { kind: 'blast', at: 0.09, hz: [349, 440], rise: 0.05, lasts: 1.7, fade: 0.14, edge: 1.5, loud: 0.18 },
  ] },
  // The floodlight's switch far off in its case, and the case ticking once as it warms.
  guard_floodlight: { seconds: 0.55, parts: [
    { kind: 'thump', at: 0, from: 210, to: 90, fade: 0.03, loud: 1.0 },
    { kind: 'noise', at: 0, low: 900, high: 3200, rise: 0.0006, fade: 0.010, loud: 0.6 },
    { kind: 'ring', at: 0.004, hz: [540, 1130], fade: 0.09, loud: 0.25 },
    { kind: 'ring', at: 0.36, hz: [1980, 3100], fade: 0.02, loud: 0.10 },
  ] },
  // Water out of a row of nozzles. It is started again before it has died down, so it never stops.
  guard_spray: { seconds: 2.4, parts: [
    { kind: 'rush', at: 0, low: 900, high: 6500, rise: 0.25, lasts: 1.9, fade: 0.12, loud: 1.0 },
    { kind: 'rush', at: 0, low: 250, high: 900, rise: 0.25, lasts: 1.9, fade: 0.12, loud: 0.35 },
  ] },
  // The air drier (data/attacks/scares.ron): a big slow fan, and the air it pulls through. Started again before it has died down.
  guard_drier: { seconds: 3.4, parts: [
    { kind: 'blast', at: 0, hz: [58, 116], rise: 0.35, lasts: 2.9, fade: 0.15, edge: 1.2, loud: 0.5 },
    { kind: 'rush', at: 0, low: 180, high: 1400, rise: 0.35, lasts: 2.9, fade: 0.15, loud: 0.8 },
  ] },
  // A heavy foot on the ship's deck: the weight, and the plates under it answering.
  heavy_step: { seconds: 0.70, parts: [
    { kind: 'thump', at: 0, from: 62, to: 34, fade: 0.16, loud: 1.0 },
    { kind: 'noise', at: 0, low: 60, high: 300, rise: 0.004, fade: 0.07, loud: 0.6 },
    { kind: 'ring', at: 0.006, hz: [118, 187, 293], fade: 0.12, loud: 0.45 },
  ] },
};

// THE CALLS (rung 6d). What is said has the same shape in every throat, so whoever has learnt that a call
// which rises means "it has found you" knows it of the next kind too. Each file is <throat>_<what>.wav.
//   pitch  how high, as times the throat's own `hz`, by how far through the call it is (0 to 1)
//   loud   how loud, of 1; open: how wide its mouth is, of 1
//   rough  how much rougher than the throat always is
const SAYS = {
  // It has found somebody and goes for them: it rises.
  finds: { seconds: 0.95, pitch: [[0, 0.6], [0.4, 0.8], [1, 1.5]], loud: [[0, 0], [0.12, 0.55], [0.75, 1], [1, 0]], open: [[0, 0.1], [0.7, 1], [1, 0.7]], rough: 1 },
  // It is about to strike: short, sharp and as rough as it gets.
  strikes: { seconds: 0.34, pitch: [[0, 1.25], [0.3, 1.35], [1, 0.8]], loud: [[0, 0], [0.06, 1], [0.6, 0.8], [1, 0]], open: [[0, 0.7], [0.3, 1], [1, 0.4]], rough: 1.6 },
  // It was struck: up at once, and high.
  hurt: { seconds: 0.36, pitch: [[0, 1.7], [0.2, 2.6], [1, 1.6]], loud: [[0, 0], [0.05, 1], [0.5, 0.7], [1, 0]], open: [[0, 1], [1, 0.5]], rough: 0.5 },
  // It has had enough and goes: it falls, all the way.
  leaves: { seconds: 1.15, pitch: [[0, 1.7], [0.15, 1.8], [1, 0.6]], loud: [[0, 0], [0.08, 0.9], [0.5, 0.7], [1, 0]], open: [[0, 0.8], [1, 0.1]], rough: 0.4 },
  // It dies: it falls, breaks up and runs out of breath.
  dies: { seconds: 1.7, pitch: [[0, 1.9], [0.25, 1.2], [1, 0.35]], loud: [[0, 0], [0.04, 1], [0.35, 0.6], [0.7, 0.3], [1, 0]], open: [[0, 1], [1, 0.2]], rough: 1.8 },
};
// The throat of one that weighs 60 kg. The game plays it slower for a heavier one and faster for a lighter one, by what
// was measured on animals (data/species/rules.ron, `voice`).
//   hz      how many times a second it opens in an ordinary call
//   throat  how long it is, in metres. It rings like any tube shut at one end: at c/4L, and three, five and seven times that.
//   bends   how far its ringing moves with the pitch: 0 a throat of flesh, 1 one that changes shape with every sound
//   sharp   how long it rings: small is a hard shell, large is soft flesh
//   voice, breath, click   how much there is of each: folds that swing, air that rushes, and two hard edges that knock
//   rough   how uneven one swing is with the next
const THROATS = {
  growl: { hz: 135, throat: 0.2, bends: 0.1, sharp: 0.22, voice: 1, breath: 0.1, click: 0, rough: 0.35 },
  hiss: { hz: 38, throat: 0.085, bends: 0.95, sharp: 0.3, voice: 0, breath: 1, click: 0, rough: 0.45 },
  click: { hz: 26, throat: 0.055, bends: 0.6, sharp: 0.05, voice: 0, breath: 0, click: 1, rough: 0.3 },
  // Not a throat but a motor in a steel case: every turn is like the last, and the case rings long at pitches of its own.
  hum: { hz: 98, throat: 0.31, bends: 0.0, sharp: 0.09, voice: 1, breath: 0.03, click: 0, rough: 0.05 },
  // Nor here: stone rubbed along stone, that sings like the rim of a glass. Its note bends all the way with the call.
  ring: { hz: 410, throat: 0.105, bends: 1.0, sharp: 0.03, voice: 0.6, breath: 0.12, click: 0, rough: 0.08 },
};
const SOUND_MPS = 350;
for (const throat of Object.keys(THROATS)) {
  for (const says of Object.keys(SAYS)) {
    SOUNDS[`${throat}_${says}`] = { seconds: SAYS[says].seconds, parts: [{ kind: 'call', at: 0, throat, says, loud: 1 }] };
  }
}

/** The highest point of each file, of 1: enough room that nothing is clipped. */
const PEAK = 0.8;

/** The same numbers every time, from the sound's name. */
function noiseFrom(name) {
  let s = 2166136261;
  for (const c of name) s = Math.imul(s ^ c.charCodeAt(0), 16777619) >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 2147483648 - 1;
  };
}

/** What a band lets through, sample by sample; the band may move (a state-variable filter). */
function band() {
  let low = 0, mid = 0;
  return (x, hz, width) => {
    const g = Math.tan(Math.PI * Math.min(hz, RATE * 0.45) / RATE);
    const k = width;
    const a = 1 / (1 + g * (g + k));
    const v1 = a * (mid + g * (x - low));
    const v2 = low + g * v1;
    mid = 2 * v1 - mid;
    low = 2 * v2 - low;
    return v1 * k;
  };
}

/** What a list of [when, how much] says at `x`, straight between two of them. */
function along(list, x) {
  const i = list.findIndex(([at]) => at >= x);
  if (i <= 0) return list[i < 0 ? list.length - 1 : 0][1];
  const [[a, from], [b, to]] = [list[i - 1], list[i]];
  return from + (to - from) * (x - a) / (b - a);
}

/** One call, sample by sample. */
function call({ throat, says }, n, noise) {
  const [t, s] = [THROATS[throat], SAYS[says]];
  const rough = Math.min(1, t.rough * s.rough);
  const rings = [1, 3, 5, 7].map((times) => ({ hz: times * SOUND_MPS / (4 * t.throat), much: times ** -0.8, filter: band() }));
  let turn = 1, one = 1, uneven = 1, knock = 0;
  const out = [];
  for (let i = 0; i < n; i++) {
    const x = i / n;
    const [pitch, open] = [along(s.pitch, x), along(s.open, x)];
    turn += t.hz * pitch * uneven / RATE;
    if (turn >= 1) {
      // The next swing: not quite as long as the last, nor as strong.
      turn -= 1;
      uneven = 1 + 0.12 * rough * noise();
      one = 1 - rough * 0.5 * (1 + noise());
      knock = one;
    }
    // Folds snap shut and drift open; air rushes more while they are open; a knock is over at once.
    const air = noise();
    const source = t.voice * one * (1 - 2 * turn) * Math.min(1, turn * 12)
      + t.breath * air * (t.voice ? 1 : 1 - rough + rough * one * (1 - turn))
      + t.click * knock * (1 + air) * 6;
    knock *= 0.55;
    const bend = pitch ** t.bends;
    let v = 0;
    rings.forEach((r, k) => { v += r.much * r.filter(source, r.hz * bend * (k ? 1 : 0.75 + 0.5 * open), t.sharp); });
    out.push(v);
  }
  // A throat gives way as it gets loud: the highest points are pressed down, so a few knocks are heard as well as a roar.
  const most = out.reduce((m, v) => Math.max(m, Math.abs(v)), 1e-9);
  return out.map((v, i) => Math.tanh(v / most * (t.click ? 7 : 2.5)) * along(s.loud, i / n) * (0.5 + 0.5 * along(s.open, i / n)));
}

function part(p, out, noise) {
  const from = Math.round(p.at * RATE);
  const filter = band();
  let turn = 0;
  const ringing = p.hz ? p.hz.map((_, i) => i * 1.7) : [];
  // Noise is brought to the same strength whatever the width of its band, before `loud`.
  const alone = p.kind === 'call' ? call(p, out.length - from, noise) : [];
  for (let i = from + alone.length; i < out.length; i++) {
    const t = (i - from) / RATE;
    let v = 0;
    if (p.kind === 'thump') {
      turn += (p.to + (p.from - p.to) * Math.exp(-t / (p.fade * 0.5))) / RATE;
      v = Math.sin(2 * Math.PI * turn) * Math.exp(-t / p.fade) * Math.min(1, t / 0.0015);
    } else if (p.kind === 'noise') {
      const mid = Math.sqrt(p.low * p.high);
      v = filter(noise(), mid, (p.high - p.low) / mid) * Math.min(1, t / p.rise) * Math.exp(-t / p.fade);
    } else if (p.kind === 'ring') {
      p.hz.forEach((hz, n) => { v += Math.sin(2 * Math.PI * hz * t + ringing[n]) * Math.exp(-t / (p.fade / (1 + n * 0.6))) / (n + 1); });
      v *= Math.min(1, t / 0.001);
    } else if (p.kind === 'blast') {
      const held = Math.min(1, t / p.rise) * (t < p.lasts ? 1 : Math.exp(-(t - p.lasts) / p.fade));
      v = p.hz.reduce((sum, hz) => sum + Math.tanh(p.edge * Math.sin(2 * Math.PI * hz * t)), 0) * held;
    } else if (p.kind === 'rush') {
      const mid = Math.sqrt(p.low * p.high);
      v = filter(noise(), mid, (p.high - p.low) / mid) * Math.min(1, t / p.rise) * (t < p.lasts ? 1 : Math.exp(-(t - p.lasts) / p.fade));
    } else if (p.kind === 'sweep') {
      const x = Math.min(1, t / p.lasts);
      const up = Math.sin(Math.PI * x);
      const end = x < 0.5 ? p.from : p.to;
      v = filter(noise(), end + (p.peak - end) * up, p.width) * up * up * (x < 1 ? 1 : 0);
    } else throw new Error(`no such part: ${p.kind}`);
    alone.push(v);
  }
  const most = alone.reduce((m, v) => Math.max(m, Math.abs(v)), 1e-9);
  alone.forEach((v, i) => { out[from + i] += v / most * p.loud; });
}

function make(name) {
  const { seconds, parts } = SOUNDS[name];
  const out = new Array(Math.round(seconds * RATE)).fill(0);
  const noise = noiseFrom(name);
  for (const p of parts) part(p, out, noise);
  // To nothing over the last 30 ms, so it does not end in a click.
  const tail = Math.round(0.03 * RATE);
  for (let i = 0; i < tail; i++) out[out.length - 1 - i] *= i / tail;
  const most = out.reduce((m, v) => Math.max(m, Math.abs(v)), 1e-9);
  const data = Buffer.alloc(44 + out.length * 2);
  data.write('RIFF', 0, 'ascii'); data.writeUInt32LE(36 + out.length * 2, 4); data.write('WAVEfmt ', 8, 'ascii');
  data.writeUInt32LE(16, 16); data.writeUInt16LE(1, 20); data.writeUInt16LE(1, 22);
  data.writeUInt32LE(RATE, 24); data.writeUInt32LE(RATE * 2, 28); data.writeUInt16LE(2, 32); data.writeUInt16LE(16, 34);
  data.write('data', 36, 'ascii'); data.writeUInt32LE(out.length * 2, 40);
  out.forEach((v, i) => data.writeInt16LE(Math.round(v / most * PEAK * 32767), 44 + i * 2));
  return data;
}

module.exports = { SOUNDS, make };
if (require.main === module) {
  const dir = path.join(__dirname, '..', 'assets', 'audio', 'sfx');
  const check = process.argv.includes('--check');
  let wrong = 0;
  for (const name of Object.keys(SOUNDS)) {
    const file = path.join(dir, `${name}.wav`);
    const data = make(name);
    if (check) {
      const same = fs.existsSync(file) && fs.readFileSync(file).equals(data);
      if (!same) { wrong++; console.error(`${name}.wav is not what this script makes: run node scripts/make-hit-sounds.js`); }
    } else {
      fs.writeFileSync(file, data);
      console.log(`${name}.wav  ${(data.length / 1024).toFixed(0)} KB, ${SOUNDS[name].seconds} s`);
    }
  }
  if (check && !wrong) console.log(`${Object.keys(SOUNDS).length} sounds are what this script makes`);
  process.exitCode = wrong ? 1 : 0;
}
