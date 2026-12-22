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
