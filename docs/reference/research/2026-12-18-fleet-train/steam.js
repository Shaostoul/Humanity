// steam.js: how much electricity a steam plant loses when its condenser runs hotter, by the steam
// tables (IAPWS-IF97, regions 1, 2 and 4). cooling.js reads it. Run it alone for its own checks.
const R=0.461526;
const I1=[0,0,0,0,0,0,0,0,1,1,1,1,1,1,2,2,2,2,2,3,3,3,4,4,4,5,8,8,21,23,29,30,31,32];
const J1=[-2,-1,0,1,2,3,4,5,-9,-7,-1,0,1,3,-3,0,1,3,17,-4,0,6,-5,-2,10,-8,-11,-6,-29,-31,-38,-39,-40,-41];
const n1=[0.14632971213167,-0.84548187169114,-0.37563603672040e1,0.33855169168385e1,-0.95791963387872,0.15772038513228,-0.16616417199501e-1,0.81214629983568e-3,0.28319080123804e-3,-0.60706301565874e-3,-0.18990068218419e-1,-0.32529748770505e-1,-0.21841717175414e-1,-0.52838357969930e-4,-0.47184321073267e-3,-0.30001780793026e-3,0.47661393906987e-4,-0.44141845330846e-5,-0.72694996297594e-15,-0.31679644845054e-4,-0.28270797985312e-5,-0.85205128120103e-9,-0.22425281908000e-5,-0.65171222895601e-6,-0.14341729937924e-12,-0.40516996860117e-6,-0.12734301741641e-8,-0.17424871230634e-9,-0.68762131295531e-18,0.14478307828521e-19,0.26335781662795e-22,-0.11947622640071e-22,0.18228094581404e-23,-0.93537087292458e-25];
function r1(T,p){const pi=p/16.53,tau=1386/T;let g=0,gt=0;for(let i=0;i<34;i++){const a=(7.1-pi)**I1[i],b=tau-1.222;g+=n1[i]*a*b**J1[i];gt+=n1[i]*a*J1[i]*b**(J1[i]-1);}return{h:R*T*tau*gt,s:R*(tau*gt-g)};}
const J0=[0,1,-5,-4,-3,-2,-1,2,3];
const n0=[-0.96927686500217e1,0.10086655968018e2,-0.56087911283020e-2,0.71452738081455e-1,-0.40710498223928,0.14240819171444e1,-0.43839511319450e1,-0.28408632460772,0.21268463753307e-1];
const I2=[1,1,1,1,1,2,2,2,2,2,3,3,3,3,3,4,4,4,5,6,6,6,7,7,7,8,8,9,10,10,10,16,16,18,20,20,20,21,22,23,24,24,24];
const J2=[0,1,2,3,6,1,2,4,7,36,0,1,3,6,35,1,2,3,7,3,16,35,0,11,25,8,36,13,4,10,14,29,50,57,20,35,48,21,53,39,26,40,58];
const n2=[-0.17731742473213e-2,-0.17834862292358e-1,-0.45996013696365e-1,-0.57581259083432e-1,-0.50325278727930e-1,-0.33032641670203e-4,-0.18948987516315e-3,-0.39392777243355e-2,-0.43797295650573e-1,-0.26674547914087e-4,0.20481737692309e-7,0.43870667284435e-6,-0.32277677238570e-4,-0.15033924542148e-2,-0.40668253562649e-1,-0.78847309559367e-9,0.12790717852285e-7,0.48225372718507e-6,0.22922076337661e-5,-0.16714766451061e-10,-0.21171472321355e-2,-0.23895741934104e2,-0.59059564324270e-17,-0.12621808899101e-5,-0.38946842435739e-1,0.11256211360459e-10,-0.82311340897998e1,0.19809712802088e-7,0.10406965210174e-18,-0.10234747095929e-12,-0.10018179379511e-8,-0.80882908646985e-10,0.10693031879409,-0.33662250574171,0.89185845355421e-24,0.30629316876232e-12,-0.42002467698208e-5,-0.59056029685639e-25,0.37826947613457e-5,-0.12768608934681e-14,0.73087610595061e-28,0.55414715350778e-16,-0.94369707241210e-6];
function r2(T,p){const tau=540/T;let g=Math.log(p),gt=0;for(let i=0;i<9;i++){g+=n0[i]*tau**J0[i];gt+=n0[i]*J0[i]*tau**(J0[i]-1);}for(let i=0;i<43;i++){const a=p**I2[i],b=tau-0.5;g+=n2[i]*a*b**J2[i];gt+=n2[i]*a*J2[i]*b**(J2[i]-1);}return{h:R*T*tau*gt,s:R*(tau*gt-g)};}
const n4=[0.11670521452767e4,-0.72421316703206e6,-0.17073846940092e2,0.12020824702470e5,-0.32325550322333e7,0.14915108613530e2,-0.48232657361591e4,0.40511340542057e6,-0.23855557567849,0.65017534844798e3];
function psat(T){const v=T+n4[8]/(T-n4[9]);const A=v*v+n4[0]*v+n4[1],B=n4[2]*v*v+n4[3]*v+n4[4],C=n4[5]*v*v+n4[6]*v+n4[7];return(2*C/(-B+Math.sqrt(B*B-4*A*C)))**4;}
function tsat(p){let a=273.16,b=640;for(let i=0;i<80;i++){const m=(a+b)/2;psat(m)<p?a=m:b=m;}return(a+b)/2;}

const liq = (T) => r1(T, Math.max(psat(T), 0.001)), vap = (T) => r2(T, psat(T));
const find = (f, a, b) => { for (let i = 0; i < 80; i++) { const m = (a + b) / 2; f(m) ? a = m : b = m; } return (a + b) / 2; };
// Steam at pressure p, known by its entropy or by its enthalpy (`by`: 's' or 'h'): wet or dry.
function state(p, by, v) {
  const T = tsat(p), f = liq(T), g = vap(T);
  if (v < g[by]) { const x = (v - f[by]) / (g[by] - f[by]); return { h: f.h + x * (g.h - f.h), s: f.s + x * (g.s - f.s), x }; }
  return { ...r2(find((t) => r2(t, p)[by] < v, T, 1073), p), x: 1 };
}
// One plant: steam at T1 (K) and p1 (MPa), a turbine of 88% (J, less where the steam is wet), `n` feed
// heaters up to Tfw. Returns the share of the heat that leaves as work, pumps paid.
function plant(T1, p1, Tc, { eta = 0.88, n = 0, Tfw = 0 } = {}) {
  const pc = psat(Tc), N = 300, k = (pc / p1) ** (1 / N), line = [{ p: p1, ...r2(T1, p1), x: 1 }];
  for (let i = 0; i < N; i++) {
    const a = line[i], p = a.p * k, h = a.h - eta * a.x * (a.h - state(p, 's', a.s).h);
    line.push({ p, ...state(p, 'h', h), h });
  }
  const near = (p) => line.reduce((a, b) => Math.abs(Math.log(b.p / p)) < Math.abs(Math.log(a.p / p)) ? b : a);
  const h1 = line[0].h, T = [Tc];
  if (n && Tfw > Tc + 5) for (let i = 1; i <= n; i++) T.push(Tc + (Tfw - Tc) * i / n);
  let flow = 1, work = 0;
  for (let i = T.length - 1; i > 0; i--) {
    const hb = liq(T[i - 1]).h, hx = near(psat(T[i])).h, y = flow * (liq(T[i]).h - hb) / (hx - hb);
    work += y * (h1 - hx); flow -= y;
  }
  const pump = p1 * 1e3 * 0.00105 / 0.8;
  return (work + flow * (h1 - line[N].h) - pump) / (h1 - liq(T[T.length - 1]).h - pump);
}
module.exports = { plant, psat };
if (require.main === module) {
  console.log(`water boils at 100 C at ${(psat(373.15) * 1000).toFixed(1)} kPa (one atmosphere is 101.3)`);
  console.log(`boiling a kilogram there takes ${(vap(373.15).h - liq(373.15).h).toFixed(0)} kJ (2,257 in any steam table)`);
  console.log(`HTR-PM's steam and a 5 kPa condenser: ${(plant(840, 13.25, 306, { n: 6, Tfw: 478 }) * 100).toFixed(1)}% before the plant's own use; built, 210 or 211 MW of 500: 42%`);
}
