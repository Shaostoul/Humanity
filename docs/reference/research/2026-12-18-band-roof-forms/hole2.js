const R=7765,W=9318,PI=Math.PI,rnd=Math.random;
function run(z0,rh,n=4000000){let thru=0;
 for(let i=0;i<n;i++){const u=rnd(),phi=2*PI*rnd(),sr=Math.sqrt(u);const dx=-Math.sqrt(1-u),dy=sr*Math.cos(phi),dz=sr*Math.sin(phi);
  const t=2*R*(-dx)/(dx*dx+dy*dy),z=z0+t*dz; if(Math.abs(z)<=W/2)continue; const ze=dz>0?W/2:-W/2,te=(ze-z0)/dz; if(Math.hypot(R+te*dx,te*dy)<rh)thru++;}
 return (thru/n*100).toFixed(3)+'%';}
console.log('500 m hub hole: middle',run(0,500),' quarter',run(W/4,500),' edge',run(W/2-1,500));
