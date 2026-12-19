// Two bands end to end on one axis: A spans z in [-W,0], gap G, B spans [G, G+W]. Outer discs at z=-W-d and z=G+W+d (radius R+20).
// From a floor point in A, cosine-weighted rays: escape if they leave through the middle gap annulus (cross radius R at z in (0,G)) or pass the outer disc rims.
const R=7765,W=9318,PI=Math.PI,rnd=Math.random;
function run(z0,G,d,n=3000000){let gap=0,rim=0;
 for(let i=0;i<n;i++){const u=rnd(),ph=2*PI*rnd(),sr=Math.sqrt(u);const dx=-Math.sqrt(1-u),dy=sr*Math.cos(ph),dz=sr*Math.sin(ph);
  const t=2*R*(-dx)/(dx*dx+dy*dy),z=z0+t*dz;              // where the line meets radius R again
  if(z>=-W&&z<=0)continue;                                   // A's own far side
  if(z>0&&z<G){gap++;continue;}                              // through the gap between the rings
  if(z>=G&&z<=G+W)continue;                                  // B's far side (shielded hull)
  const zd=z<0?-W-d:G+W+d,td=(zd-z0)/dz; if(Math.hypot(R+td*dx,td*dy)>R+20)rim++;}
 return `gap ${(gap/n*100).toFixed(2)}%, past disc rims ${(rim/n*100).toFixed(2)}%`;}
for(const G of [80]) for(const z0 of [-W/2,-100,-W+100]) console.log(`G ${G} m, floor at ${z0.toFixed(0)}: ${run(z0,G,30)}`);
