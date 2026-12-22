// The sums behind docs/design/alien-invasions.md: leaks, the spinning hull, the network, crew fights,
// and the size of a species sheet. Run: node figures.js
'use strict';
const { make } = require('./species.js');
const g=1.4,R=287.05,T=293.15,p=101325,Cd=0.6,rho=p/(R*T);
const flux=p/Math.sqrt(T)*Math.sqrt(g/R)*((g+1)/2)**(-(g+1)/(2*(g-1))); // kg/s/m2 choked (NASA Glenn)
console.log('choked flow',flux.toFixed(0),'kg/s/m2 ideal;',(Cd*flux/rho).toFixed(0),'m3/s/m2 with Cd 0.6');
const vol={'a home hangar 55x55x13':55*55*13,'a fire compartment: hangar band 55 m x 14363 m x 13 m':55*14363*13,'a hangar band block 228 x 55 x 13':228*55*13,'the ring 2.09e9':2.09e9,'the FOB dust lock+hangar 20x60x15':20*60*15,'FOB barracks 20x50x15':20*50*15};
for(const [n,V] of Object.entries(vol)) for(const [h,A] of [['0.01 m2 (a fist)',0.01],['1 m2',1],['16 m2 (4 x 4 m)',16]]){const tau=V/(Cd*flux/rho*A); // isothermal exponential
 const f=x=>{const s=-tau*Math.log(x);return s<120?s.toFixed(1)+' s':s<7200?(s/60).toFixed(1)+' min':s<172800?(s/3600).toFixed(1)+' h':(s/86400).toFixed(1)+' days'};
 console.log(n.padEnd(52),h.padEnd(18),'to 70 kPa',f(70/101.325),' to 50%',f(.5));}
// landing on the rim: steel ship
const rimR=2306,w=2*Math.PI/96;console.log('rim speed',(w*rimR).toFixed(0),'pull at hull',(w*w*rimR/9.80665).toFixed(2),'g; let go -> after 10 s drift away',(Math.sqrt(rimR**2+(w*rimR*10)**2)-rimR).toFixed(0),'m; 60 s',(Math.sqrt(rimR**2+(w*rimR*60)**2)-rimR).toFixed(0),'m');
console.log('fall from roof (54.5 m) at 1 g',Math.sqrt(2*9.81*54.5).toFixed(1),'m/s');
// network
const pl=(near,far)=>near*12*10+far*12*2;
console.log('30 near at 10 Hz + 100 far at 2 Hz, 12 B:',pl(30,100),'B/s;  as today\'s 225-250 B JSON:',(30*250*10+100*250*2)/1000,'KB/s');
for(const n of [12,100,500]) console.log(n,'players in the fight: relay sends',(n*(pl(30,100)+2000+300+200)/1e6).toFixed(2),'MB/s',(n*(pl(30,100)+2500)*8/1e6).toFixed(1),'Mbit/s');
// Lanchester square law: crew vs attackers
function fightTo(A,B,a,b,dt=0.05){let t=0;while(A>0.3*A0&&B>0.5*B0&&t<36000){[A,B]=[A-b*B*dt,B-a*A*dt];t+=dt}return [A,B,t]}
let A0,B0;for(const [c,x] of [[20,20],[40,20],[20,40]]){A0=c;B0=x;console.log('crew',c,'attackers',x,'->',fightTo(c,x,1/60,1/60).map(v=>v.toFixed(1)).join(' '))}
// hover: patch areas etc
console.log('mooring clamp for a 10 t craft on the hull hanging at 1 g:',(10e3*9.80665*w*w*rimR/9.80665/1e3).toFixed(0),'kN');

// a species sheet and an attack record as JSON, the size to send once
const sizes = [], shown = {};
for (let s = 1; s <= 300; s++) {
  const { sp } = make(s);
  const kinds = [['scout', 0.35, 20], ['main', 1, 60], ['breaker', 4, 15], ['leader', 1.6, 5]].map(([n, f, share]) => {
    const m = sp.mass * f, health = Math.round(14 * m ** 0.4 * (1 + sp.plate)), damage = Math.round(3 + m ** 0.45);
    return { n, share, mass_kg: +m.toFixed(1), health, speed_m_s: +sp.speed.toFixed(1), weapon: sp.parts.weapon, damage, reach_m: 1.5, every_s: 1.5, points: Math.round(Math.sqrt(health * damage / 1.5)) };
  });
  const sheet = { code: '7F3A-19C2-0B6E-44D1', name: 'Orrun', nickname: 'low grey rams', family: sp.fam, parts: sp.parts, kinds, look: { hue: [30, 200, 12], pattern: 'banded', eyes: 4, limbs: 6, voice: 'low_click' }, senses: { sight: 0.2, sound: 0.9, ground: 1.0 }, courage: 0.5, patience_s: 240, answers: sp.ans };
  sizes.push(Buffer.byteLength(JSON.stringify(sheet)));
  if ([3, 17, 21, 26, 41].includes(s)) shown[s] = kinds[1];
}
sizes.sort((a, b) => a - b);
console.log('species sheet, bytes of JSON: middle', sizes[150], 'largest', sizes.at(-1));
console.log('the main caste of the examples', JSON.stringify(shown, null, 1));
const rec = { id: 41, place: 'ring-1', species: ['7F3A-19C2-0B6E-44D1'], strength: 180, ways: [{ way: 'cargo_lock', at: [1240.5, -18.0, 622.0] }, { way: 'roof', at: [1290.0, 54.0, 640.0] }], wants: 'metal', seen_at: 1797929636, arrives_at: 1797933236, state: 'warned' };
console.log('attack record bytes', Buffer.byteLength(JSON.stringify(rec)));
console.log('a player with 200 attackers near (30 at 10 Hz, 170 at 2 Hz)', pl(30, 170), 'B/s');

// ---- Raids on derelict stations (section 13): what a hole does to the people who made it ----
const q = Cd * flux / rho; // m3 of the room's air a second through each m2 of hole
const say = s => s < 120 ? s.toFixed(1) + ' s' : s < 7200 ? (s / 60).toFixed(1) + ' min' : (s / 3600).toFixed(1) + ' h';
console.log('\nraids: how long a holed place keeps its air (to 70%, to 30%)');
for (const [n, V] of [['a cabin 5 x 4 x 2.5 m', 50], ['a hall 20 x 10 x 5 m', 1000], ['a whole small station 50,000 m3', 5e4]])
  for (const [h, a] of [['a fist, 0.01 m2', 0.01], ['a doorway charge, 2 m2', 2], ['a hull charge, 12 m2', 12]])
    console.log(' ', n.padEnd(34), h.padEnd(24), say(-V / (q * a) * Math.log(0.7)).padEnd(10), say(-V / (q * a) * Math.log(0.3)));
console.log('wind towards a 2 m2 hole, open room (air drawn evenly from a half ball):');
for (const r of [1.5, 2, 3, 5, 10]) { const v = q * 2 / (2 * Math.PI * r * r); console.log('  at', r, 'm', v.toFixed(1), 'm/s; push on a person (0.7 m2)', (0.5 * rho * v * v * 0.7).toFixed(0), 'N'); }
for (const [n, a] of [['a corridor 2.5 x 2.5 m', 6.25], ['a hall 10 x 5 m', 50]]) { const v = q * 2 / a; console.log('  all along', n, v.toFixed(0), 'm/s; push', (0.5 * rho * v * v * 0.7).toFixed(0), 'N'); }
// the push the escaping air gives the station: choked jet into nothing, 1.27 p A for air
const jet = p * (g + 1) * (2 / (g + 1)) ** (g / (g - 1)); // N per m2 of hole
const perKg = jet / flux; // N s for each kg let out
console.log('push from a 2 m2 hole at first', (Cd * jet * 2 / 1e3).toFixed(0), 'kN; each kg let out gives', perKg.toFixed(0), 'N s');
const M = 5e6, R0 = 40, I = M * R0 * R0; // a 5,000 t ring station of 40 m radius
for (const [n, V] of [['one hall of 1,000 m3', 1000], ['the whole 50,000 m3', 5e4]]) { const J = V * rho * perKg; console.log('  a 5,000 t station after losing', n, ': drifts at', (J / M).toFixed(2), 'm/s; let out sideways at the rim it turns once in', (2 * Math.PI / (J * R0 / I)).toFixed(0), 's'); }
const vr = Math.sqrt(9.80665 * R0);
console.log('a 40 m radius station turning for 1 g: once in', (2 * Math.PI * R0 / vr).toFixed(1), 's, rim', vr.toFixed(1), 'm/s; ten seconds after falling through the floor you are', (Math.sqrt(R0 ** 2 + (vr * 10) ** 2) - R0).toFixed(0), 'm out');
// a torn suit: pure oxygen at 29.6 kPa
const RO = 259.8, fluxO = 29.6e3 / Math.sqrt(T) * Math.sqrt(g / RO) * ((g + 1) / 2) ** (-(g + 1) / (2 * (g - 1)));
for (const cm2 of [0.1, 1]) console.log('a', cm2, 'cm2 tear in a suit at 29.6 kPa of oxygen loses', (Cd * fluxO * cm2 * 1e-4 * 1e3).toFixed(2), 'g/s; 0.5 kg lasts', say(0.5 / (Cd * fluxO * cm2 * 1e-4)));
// a practice wreck swung on a cable
for (const r of [100, 225]) { const w1 = Math.sqrt(9.80665 / r); console.log('a wreck swung on', r, 'm of cable for 1 g turns once in', (2 * Math.PI / w1).toFixed(0), 's; what falls off leaves at', (w1 * r).toFixed(0), 'm/s'); }
