#!/usr/bin/env node
// THE SOUNDS MADE HERE: of a hit (2026-12-23; docs/design/alien-invasions.md section 14) and a hen's voice
// (2027-01-02; docs/design/ship-animals.md, rung 4). Nobody recorded
// them and nothing is downloaded: each is worked out from the numbers below, so they are ours to give
// away (CC0, assets/audio/LICENSE.md).
//
//   node scripts/make-sounds.js           write assets/audio/sfx/<name>.wav
//   node scripts/make-sounds.js --check   say whether the files are what this script makes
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
//   voice  a throat and what it sounds in: pitch in Hz along its length, mouth the pitches it favours as [Hz, width, loud],
//          breath how much air is heard, flutter how deep and flutters how many times a second it trembles; lasts, and
//          rise and fall as shares of that
// All: at = when it starts, loud = how loud beside the others.
'use strict';
const fs = require('fs');
const path = require('path');

const RATE = 44100;
const HEN = { kind: 'voice', mouth: [[760, 240, 1], [1480, 340, 0.42], [2650, 600, 0.10]], breath: 0.10, flutter: 0.15, flutters: 31, rise: 0.12, fall: 0.6 };
const SOUNDS = {
  // A hen about her day: three short low notes, the last a little longer.
  hen_cluck: { seconds: 0.62, parts: [
    { ...HEN, at: 0, lasts: 0.075, pitch: [390, 430, 300], loud: 0.65 },
    { ...HEN, at: 0.20, lasts: 0.070, pitch: [380, 410, 290], loud: 0.5 },
    { ...HEN, at: 0.41, lasts: 0.110, pitch: [380, 440, 270], loud: 1.0 },
  ] },
  // A hen content, to herself: one long low note that trembles and sinks.
  hen_croon: { seconds: 1.0, parts: [
    { ...HEN, at: 0, lasts: 0.92, pitch: [265, 315, 300, 235], breath: 0.16, flutter: 0.6, flutters: 18, rise: 0.25, fall: 0.5, loud: 1.0 },
  ] },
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
  // A heavy foot on the ship's deck: the weight, and the plates under it answering.
  heavy_step: { seconds: 0.70, parts: [
    { kind: 'thump', at: 0, from: 62, to: 34, fade: 0.16, loud: 1.0 },
    { kind: 'noise', at: 0, low: 60, high: 300, rise: 0.004, fade: 0.07, loud: 0.6 },
    { kind: 'ring', at: 0.006, hz: [118, 187, 293], fade: 0.12, loud: 0.45 },
  ] },
};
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

function part(p, out, noise) {
  const from = Math.round(p.at * RATE);
  const filter = band();
  let turn = 0;
  const ringing = p.hz ? p.hz.map((_, i) => i * 1.7) : [];
  // Noise is brought to the same strength whatever the width of its band, before `loud`.
  const alone = [];
  for (let i = from; i < out.length; i++) {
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
    } else if (p.kind === 'sweep') {
      const x = Math.min(1, t / p.lasts);
      const up = Math.sin(Math.PI * x);
      const end = x < 0.5 ? p.from : p.to;
      v = filter(noise(), end + (p.peak - end) * up, p.width) * up * up * (x < 1 ? 1 : 0);
    } else if (p.kind === 'voice') {
      const x = t / p.lasts;
      if (x < 1) {
        const k = x * (p.pitch.length - 1), n = Math.min(p.pitch.length - 2, Math.floor(k));
        const hz = p.pitch[n] + (p.pitch[n + 1] - p.pitch[n]) * (k - n);
        turn += hz / RATE;
        // Every overtone of the throat as loud as the mouth lets it out.
        for (let h = 1; h * hz < 5000; h++) {
          const out = p.mouth.reduce((sum, [at, width, loud]) => sum + loud / (1 + ((h * hz - at) / width) ** 2), 0);
          v += Math.sin(2 * Math.PI * h * turn) * out / Math.sqrt(h);
        }
        v += filter(noise(), p.mouth[0][0], 0.8) * p.breath * 4;
        const ease = (s) => { const c = Math.min(1, Math.max(0, s)); return c * c * (3 - 2 * c); };
        v *= ease(x / p.rise) * ease((1 - x) / p.fall) * (1 - p.flutter * (0.5 - 0.5 * Math.cos(2 * Math.PI * p.flutters * t)));
      }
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
      if (!same) { wrong++; console.error(`${name}.wav is not what this script makes: run node scripts/make-sounds.js`); }
    } else {
      fs.writeFileSync(file, data);
      console.log(`${name}.wav  ${(data.length / 1024).toFixed(0)} KB, ${SOUNDS[name].seconds} s`);
    }
  }
  if (check && !wrong) console.log(`${Object.keys(SOUNDS).length} sounds are what this script makes`);
  process.exitCode = wrong ? 1 : 0;
}
