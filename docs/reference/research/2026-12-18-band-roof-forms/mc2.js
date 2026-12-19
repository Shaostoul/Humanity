const R=7765,W=9318,PI=Math.PI,rnd=Math.random;
function run(z0,iso,rh,n=2000000){let open=0,thru=0;
 for(let i=0;i<n;i++){let dx,dy,dz;
  if(iso){const cz=rnd(),phi=2*PI*rnd(),sz=Math.sqrt(1-cz*cz);dx=-cz;dy=sz*Math.cos(phi);dz=sz*Math.sin(phi);}
  else{const u=rnd(),phi=2*PI*rnd(),sr=Math.sqrt(u);dx=-Math.sqrt(1-u);dy=sr*Math.cos(phi);dz=sr*Math.sin(phi);}
  const t=2*R*(-dx)/(dx*dx+dy*dy),z=z0+t*dz; if(Math.abs(z)>W/2){open++; const ze=dz>0?W/2:-W/2,te=(ze-z0)/dz; if(Math.hypot(R+te*dx,te*dy)<rh)thru++;}}
 return `${(open/n*100).toFixed(1)}% open, ${(thru/n*100).toFixed(1)}% through hole`;}
for (const iso of [false,true]) for (const z0 of [0,W/4,W/2-1]) console.log(iso?'iso':'cos', z0.toFixed(0), run(z0,iso,0.5*R));
