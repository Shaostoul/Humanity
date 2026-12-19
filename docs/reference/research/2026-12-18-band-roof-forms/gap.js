const R=7765,W=9318,PI=Math.PI,rnd=Math.random;
// still end discs of radius Rd at axial gap d beyond each band end; share of cosine-weighted floor flux that escapes past the disc rim
function run(z0,d,Rd,n=2000000){let esc=0;
 for(let i=0;i<n;i++){const u=rnd(),phi=2*PI*rnd(),sr=Math.sqrt(u);const dx=-Math.sqrt(1-u),dy=sr*Math.cos(phi),dz=sr*Math.sin(phi);
  const t=2*R*(-dx)/(dx*dx+dy*dy),z=z0+t*dz; if(Math.abs(z)<=W/2)continue;
  const zd=dz>0?W/2+d:-W/2-d,td=(zd-z0)/dz; if(Math.hypot(R+td*dx,td*dy)>Rd)esc++;}
 return (esc/n*100).toFixed(2)+'%';}
for (const d of [10,50,200]) console.log('gap',d,'m: middle',run(0,d,R+20),' edge',run(W/2-1,d,R+20),' edge, disc 200 m oversize',run(W/2-1,d,R+200));
