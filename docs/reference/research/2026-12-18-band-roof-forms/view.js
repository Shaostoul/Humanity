const R=7765,W=9318,PI=Math.PI,rnd=Math.random,d=x=>x*180/PI;
// 1. elevation limits along the axis
console.log('mid: end view from', d(Math.atan(66/(W/2))).toFixed(1),'to',d(Math.atan(4*R/W)).toFixed(1),'deg; axis point at',d(Math.atan(R/(W/2))).toFixed(1),'deg');
console.log('100 m from edge: near end',d(Math.atan(66/100)).toFixed(0),'to',d(Math.atan(2*R/100)).toFixed(1),'; far end',d(Math.atan(66/(W-100))).toFixed(1),'to',d(Math.atan(2*R/(W-100))).toFixed(1));
// 3. hole fractions, iso (dose) and cos
function hole(z0,rh,iso,n=3000000){let t=0;for(let i=0;i<n;i++){let dx,dy,dz;if(iso){const cz=rnd(),ph=2*PI*rnd(),sz=Math.sqrt(1-cz*cz);dx=-cz;dy=sz*Math.cos(ph);dz=sz*Math.sin(ph);}else{const u=rnd(),ph=2*PI*rnd(),sr=Math.sqrt(u);dx=-Math.sqrt(1-u);dy=sr*Math.cos(ph);dz=sr*Math.sin(ph);}
 const tt=2*R*(-dx)/(dx*dx+dy*dy),z=z0+tt*dz;if(Math.abs(z)<=W/2)continue;const ze=dz>0?W/2:-W/2,te=(ze-z0)/dz;if(Math.hypot(R+te*dx,te*dy)<rh)t++;}return t/n;}
for(const rh of [250,500,1000,2000]){const m=hole(0,rh,true),e=hole(W/2-100,rh,true);console.log(`hole r ${rh} m: iso share middle ${(m*100).toFixed(2)}%, edge ${(e*100).toFixed(2)}%; angular radius from middle ${d(Math.atan(rh/Math.hypot(R,W/2))).toFixed(1)} deg`);}
// Fresnel, unpolarised, glass n=1.46 in air, 8 surfaces (4 panes)
function Rf(n1,n2,ti){const st=n1/n2*Math.sin(ti);if(st>=1)return 1;const tt=Math.asin(st),ci=Math.cos(ti),ct=Math.cos(tt);const rs=((n1*ci-n2*ct)/(n1*ci+n2*ct))**2,rp=((n2*ci-n1*ct)/(n2*ci+n1*ct))**2;return (rs+rp)/2;}
for(const a of [0,30,50,60,70,80]){const r=Rf(1,1.46,a*PI/180);console.log(`incidence ${a}: 8 air-glass surfaces pass ${((1-r)**8*100).toFixed(0)}%`);}
// water/glass wall at 45 and 70 deg
for(const a of [45,70]) console.log(`water-glass wall at ${a}: ${(2*Rf(1.333,1.46,a*PI/180)*100).toFixed(1)}% reflected per wall (n 1.46)`);
// water path through still disc vs roof water, Pope & Fry coefficients
const ab={450:0.0092,550:0.057,650:0.34};
for(const e of [20,45,60]){const disc=10/Math.cos(e*PI/180),roof=10/Math.sin(e*PI/180);const f=L=>Object.entries(ab).map(([w,a])=>w+':'+(Math.exp(-a*L)*100).toFixed(0)+'%').join(' ');console.log(`elev ${e}: disc path ${disc.toFixed(1)} m (${f(disc)}); plan roof under crown ${roof.toFixed(1)} m (${f(roof)})`);}
// centrifugal pressure, cell height
const g=9.80665;console.log('rim pressure unbroken',(1000*g*R/2/1e6).toFixed(1),'MPa; cell for 1 atm at rim',(101300/(1000*g)).toFixed(1),'m');
// spinning disc: total outward pull on rim if carried by spokes, per metre of rim
const w2=g/R,F=2*PI/3*10000*w2*R**3;console.log('spoke pull on rim',(F/(2*PI*R)/1e6).toFixed(0),'MN/m; carbon equiv thickness at rim over 10 m deep? area',(F/1.275e9).toFixed(0),'m2');
// disc equilibrium temperature: sees band 68%, other disc 32%
{const S=1+(1+0.694)/0.694,F12=0.5*(S-Math.sqrt(S*S-4));const Tr=[260,280,293];for(const T of Tr)console.log(`F12 ${F12.toFixed(2)}; band surfaces at ${T} K -> passive disc ${(T*Math.pow((1-F12)/(2-F12),0.25)).toFixed(0)} K`);}
// heat to keep disc liquid at 283 K with outer emissivity e
for(const e of [0.1,0.2,0.9]){console.log(`outer emissivity ${e}: ${(e*5.67e-8*283**4).toFixed(0)} W/m2, ${(e*5.67e-8*283**4*2*PI*R*R*2/1e9).toFixed(0)} GW for both discs`);}
// dose: MSL RAD 1.84 mSv/day cruise
const day=1.84;console.log('bare-window hemisphere approx',(day/2/24*1000).toFixed(0),'uSv/h; full',(day/24*1000).toFixed(0),'uSv/h; per yr full',(day*365.25/1000).toFixed(2),'Sv');
for(const h of [26,52,200]) console.log(`${h} h/yr at half-sky window: ${(h*day/2/24).toFixed(1)} mSv`);
