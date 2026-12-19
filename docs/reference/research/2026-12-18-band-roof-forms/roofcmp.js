const g=9.80665,p=101.3e3,R=7765,W=9318,PI=Math.PI;
const arcR=(S,h)=>(S*S/4+h*h)/(2*h);
// vault 142.8 x 36 vs 48 x 12
for (const [S,h] of [[142.8,36],[48,12]]) { const r=arcR(S,h); console.log(`vault span ${S} rise ${h}: r ${r.toFixed(1)} T ${(p*r/1e6).toFixed(2)} MN/m`); }
// sphere over square 142.8 with rise 36 from corners
{const a=142.8,h=36,hd=a/Math.SQRT2,Rs=(hd*hd+h*h)/(2*h); console.log(`dome on 142.8 square, rise 36 above corners: Rs ${Rs.toFixed(1)}, N=pR/2 ${(p*Rs/2/1e6).toFixed(2)} MN/m each way, total ${(p*Rs/1e6).toFixed(2)} vs vault 9.0`);}
// gutter beam 21 m span carrying p*S
{const w=p*142.8,L=21,M=w*L*L/12; console.log(`gutter line load ${(w/1e6).toFixed(2)} MN/m; M ${(M/1e6).toFixed(0)} MN m; Z steel ${(M/355e6).toFixed(2)} m3, carbon ${(M/1275e6).toFixed(2)} m3`);}
// arch buckling, pinned circular arch: q_cr=(pi^2/alpha^2-1)EI/R^3
for (const [S,h] of [[142.8,36],[48,12]]) { const r=arcR(S,h),al=Math.asin(S/2/r),k=PI*PI/al/al-1; const q=100e3*2*3; const EI=q*r**3/k; console.log(`arch ${S}: alpha ${(al*180/PI).toFixed(1)} deg, EI for water-only x3 at 2 m ribs ${(EI/1e9).toFixed(1)} GN m2, I (E=130GPa) ${(EI/130e9).toFixed(3)} m4`);}
// net vertical per m2 floor at gutter, water 97.46 kPa per m2 roof
{const w=97.46e3; for(const th of [0,30,53.5]){const c=Math.cos(th*PI/180); console.log(`slope ${th}: net vertical per m2 floor ${((w/c - p)/1e3).toFixed(1)} kPa (+ = toward floor)`);} console.log(`balance slope ${(Math.acos(97.46/101.3)*180/PI).toFixed(1)} deg`);}
// shield masses
const floor=2*PI*R*W; console.log(`floor ${(floor/1e6).toFixed(0)} km2; roof water 1.16x10t ${(floor*1.1616*10/1e9).toFixed(2)} Gt; two end discs 10t ${(2*PI*R*R*10/1e9).toFixed(2)} Gt`);
// spinning disc centre tension
{const w=Math.sqrt(g/R),N=3.3/8*10e3*w*w*R*R; console.log(`disc centre membrane ${(N/1e6).toFixed(0)} MN/m`);}
// seal length per pane layer, panes 0.5 x 2 m
{const perRoof=1/0.5+1/2, perFloor=perRoof*1.1616; console.log(`joint ${perRoof} m/m2 roof, ${perFloor.toFixed(2)} m/m2 floor, ${(perFloor*floor/1e3/1e6).toFixed(2)} million km per pane layer`);}
// louvre: 10 m deep cells
for (const c of [0.5,2,10,21]) console.log(`cell pitch ${c} m, depth 10 m: clear cone half-angle ${(Math.atan(c/10)*180/PI).toFixed(0)} deg`);
// Monte Carlo: share of open-end flux (cosine-weighted) passing a central hole radius rh at the end plane
function hole(z0,rh,n=300000){let s=9,rnd=()=>(s=(s*1103515245+12345)%2147483648)/2147483648,open=0,thru=0;
 for(let i=0;i<n;i++){const u=rnd(),v=rnd(),sr=Math.sqrt(u),phi=2*PI*v;const dx=-Math.sqrt(1-u),dy=sr*Math.cos(phi),dz=sr*Math.sin(phi);
  const t=2*R*(-dx)/(dx*dx+dy*dy),z=z0+t*dz; if(Math.abs(z)>W/2){open++; const ze=dz>0?W/2:-W/2, te=(ze-z0)/dz; const x=R+te*dx,y=te*dy; if(Math.hypot(x,y)<rh)thru++;}}
 return [open/n,thru/n];}
for (const z0 of [0,W/2-1]) for (const f of [0.0644,0.25,0.5]) {const [o,t]=hole(z0,f*R); console.log(`z0 ${z0.toFixed(0)} hole ${f}R: open ${(o*100).toFixed(1)}% of floor flux, through hole ${(t*100).toFixed(2)}%`);}
// columns count and loads
console.log(`a: ${Math.round(2*PI*R/142.8)} valleys x ${Math.round(W/21)} cols = ${Math.round(2*PI*R/142.8)*Math.round(W/21)}, each ${(p*142.8*21/g/1e3).toFixed(0)} t`);
console.log(`b: ties at crossings 142.8 x 48: ${Math.round(2*PI*R/142.8)*Math.round(W/48)}, each ${(p*142.8*48/g/1e3).toFixed(0)} t`);
// valley cable for cushion 142.8 x 48, edge along ring path spans 142.8 carrying p*48, sag 14.3
{const w=p*48,L=142.8,f=14.3,H=w*L*L/(8*f); console.log(`valley cable H ${(H/1e6).toFixed(0)} MN, carbon ${(H/1275e6).toFixed(2)} m2, ${(H/1275e6*1560/48).toFixed(0)} kg/m2 floor`);}
// air depth: 48x12 vault on 30 m vs 142.8x36
for (const [S,h] of [[142.8,36],[48,12]]) {const r=arcR(S,h),half=Math.asin(S/2/r),seg=r*r*half-(S/2)*(r-h); console.log(`span ${S}: mean air ${(30+seg/S).toFixed(1)} m`);}
