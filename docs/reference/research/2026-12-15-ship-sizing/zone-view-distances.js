// How far away each part of a generated ship can still be seen as its own colour (2026-12-16).
// Assumes the operator's screen: 2,560 pixels across a 60 degree view (the view angle is a
// judgement; change FOV_DEG and PX to see another screen). A part reads as a coloured shape at
// about 20 pixels and is still a dot of its colour at 2 pixels.
const FOV_DEG = 60, PX = 2560;
const radPerPx = (FOV_DEG * Math.PI / 180) / PX;
const parts = [
  ['a 6 m path between homes', 6],
  ['a home cell, 21 m along (34 m around)', 21],
  ['a sector pair hub, 60 m across', 60],
  ['a sector ring, 540 m across at the hull', 540],
  ['a sector car (pair), 660 m long', 660],
  ['Drum 1 as three cars, 1,980 m long', 1980],
  ['a 10,000 colony ring, 2.04 km across', 2040],
  ['a 100,000 colony ring, 4.97 km across', 4970],
  ['a 1,000,000 colony ring, 15.58 km across', 15580],
  ['the 1,000,000 colony pair, 18.7 km long', 18728],
];
const fmt = m => m >= 1000 ? (m / 1000).toLocaleString('en-US', { maximumFractionDigits: 0 }) + ' km' : m.toFixed(0) + ' m';
console.log(`one pixel = ${(radPerPx * 1e3).toFixed(3)} mrad (${FOV_DEG} degrees over ${PX} px)`);
for (const [name, size] of parts) {
  const at20 = size / (20 * radPerPx), at2 = size / (2 * radPerPx);
  console.log(`${name}: a shape to ${fmt(at20)}, a dot to ${fmt(at2)}`);
}
