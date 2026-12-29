//! Moist air that rises, cools and condenses: the way a cloud's shape comes about.
//!
//! The equations are the usual ones of large-eddy models of cumulus (anelastic; what is kept are the liquid-water potential temperature
//! and the total water; a cell holds as much liquid as it has water past saturation). A staggered grid, periodic sideways, closed below
//! and above. Momentum by 5th order upwind fluxes, the two kept quantities by WENO5, so a cloud's edge neither smears nor rings; three
//! Runge-Kutta stages a step, the pressure exact by Fourier in x and y and a sweep in z. No rain and no ice: it makes shapes, not weather.
use std::f32::consts::PI;

const G: f32 = 9.81; const RD: f32 = 287.0; const CP: f32 = 1004.0; const LV: f32 = 2.5e6; const P0: f32 = 1.0e5;

#[derive(Clone, Copy)] struct P<T>(*mut T);
unsafe impl<T> Send for P<T> {} unsafe impl<T> Sync for P<T> {}
impl<T: Copy> P<T> { #[inline(always)] unsafe fn at(self, i: usize) -> T { *self.0.add(i) } #[inline(always)] unsafe fn set(self, i: usize, v: T) { *self.0.add(i) = v } }
fn p<T>(v: &mut [T]) -> P<T> { P(v.as_mut_ptr()) }

/// `f` over 0..n in as many pieces as there are threads.
fn each(n: usize, threads: usize, f: impl Fn(usize) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..threads { s.spawn(|| loop { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= n { break } f(i) }); });
}

fn qsat(t: f32, pr: f32) -> f32 { let e = 611.2 * (17.67 * (t - 273.15) / (t - 29.65)).exp(); 0.622 * e / (pr - 0.378 * e) }
/// Potential temperature and liquid water of a parcel.
#[inline(always)] fn condense(thl: f32, qt: f32, exner: f32, pr: f32) -> (f32, f32) {
    let tl = thl * exner; let qs = qsat(tl, pr);
    if qt <= qs { return (thl, 0.0) }
    // One step on the tangent and two of Newton.
    let mut t = tl; let mut qc = 0.0;
    for _ in 0..3 { let q = qsat(t, pr); let dq = q * 17.67 * 243.5 / ((t - 29.65) * (t - 29.65)); let f = t - tl - LV / CP * (qt - q); t -= f / (1.0 + LV / CP * dq); qc = (t - tl) * CP / LV; }
    (t / exner, qc.max(0.0))
}

struct Fft { n: usize, rev: Vec<usize>, cos: Vec<f32>, sin: Vec<f32> }
impl Fft {
    fn new(n: usize) -> Self { let b = n.trailing_zeros(); Fft { n, rev: (0..n).map(|i| i.reverse_bits() >> (usize::BITS - b)).collect(), cos: (0..n / 2).map(|i| (2.0 * PI * i as f32 / n as f32).cos()).collect(), sin: (0..n / 2).map(|i| -(2.0 * PI * i as f32 / n as f32).sin()).collect() } }
    fn go(&self, re: &mut [f32], im: &mut [f32], back: bool) {
        for i in 0..self.n { let j = self.rev[i]; if j > i { re.swap(i, j); im.swap(i, j) } }
        let mut len = 2;
        while len <= self.n { let (h, st) = (len / 2, self.n / len);
            for a in (0..self.n).step_by(len) { for k in 0..h { let (c, mut s) = (self.cos[k * st], self.sin[k * st]); if back { s = -s }
                let (x, y) = (re[a + k + h] * c - im[a + k + h] * s, re[a + k + h] * s + im[a + k + h] * c);
                re[a + k + h] = re[a + k] - x; im[a + k + h] = im[a + k] - y; re[a + k] += x; im[a + k] += y; } }
            len *= 2; }
    }
}

#[inline(always)] fn up5(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, u: f32) -> f32 {
    let c6 = (37.0 * (d + c) - 8.0 * (e + b) + (f + a)) / 60.0; let di = ((f - a) - 5.0 * (e - b) + 10.0 * (d - c)) / 60.0; u * c6 - u.abs() * di }
#[inline(always)] fn weno(a: f32, b: f32, c: f32, d: f32, e: f32, eps: f32) -> f32 {
    let (p0, p1, p2) = ((2.0 * a - 7.0 * b + 11.0 * c) / 6.0, (-b + 5.0 * c + 2.0 * d) / 6.0, (2.0 * c + 5.0 * d - e) / 6.0);
    let s = |x: f32, y: f32| 13.0 / 12.0 * x * x + 0.25 * y * y;
    let (b0, b1, b2) = (s(a - 2.0 * b + c, a - 4.0 * b + 3.0 * c), s(b - 2.0 * c + d, b - d), s(c - 2.0 * d + e, 3.0 * c - 4.0 * d + e));
    let t5 = (b0 - b2).abs(); let w = |g: f32, be: f32| { let r = t5 / (be + eps); g * (1.0 + r * r) }; let (w0, w1, w2) = (w(0.1, b0), w(0.6, b1), w(0.3, b2));
    (w0 * p0 + w1 * p1 + w2 * p2) / (w0 + w1 + w2) }
#[inline(always)] fn face(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, u: f32, eps: f32) -> f32 {
    if eps == 0.0 { up5(a, b, c, d, e, f, u) } else if u > 0.0 { u * weno(a, b, c, d, e, eps) } else { u * weno(f, e, d, c, b, eps) } }

struct Grid { n: usize, nz: usize, h: f32, threads: usize }
/// -div(rho U q)/rho into `out`. `fu(i,j,k)` is the speed at the left face of q's box, fv its front one, fw its lower one times that
/// face's density; `rc` the density at q's own height. `low`: the first level that moves, 1 for the rising wind itself, whose boxes lie
/// half a cell higher, from the middle of one cell to the middle of the next. Ground and lid close the others' lowest and highest face;
/// its own are in the open air, half a cell off, where it still moves. (Closed as well until 2026-12-25: a downdraft at the ground had
/// no brake, grew by its own square and blew the air up within minutes.)
fn advect(g: &Grid, q: &[f32], out: &mut [f32], eps: f32, rc: &[f32], low: usize, fu: impl Fn(usize, usize, usize) -> f32 + Sync, fv: impl Fn(usize, usize, usize) -> f32 + Sync, fw: impl Fn(usize, usize, usize) -> f32 + Sync) {
    let (n, nz) = (g.n, g.nz); let m = n - 1; let o = p(out); let at = |i: usize, j: usize, k: usize| i + n * (j + n * k);
    each(nz, g.threads, |k| { if k < low { for i in 0..n * n { unsafe { o.set(at(i, 0, k), 0.0) } } return }
        let mut fx = vec![0.0f32; n + 1]; let mut fy = vec![0.0f32; n * (n + 1)]; let mut fz = [vec![0.0f32; n], vec![0.0f32; n]];
        for j in 0..n { for i in 0..n { let s = |a: isize| q[at(i, (j as isize + a) as usize & m, k)]; fy[i + n * j] = face(s(-3), s(-2), s(-1), s(0), s(1), s(2), fv(i, j, k), eps); } }
        for i in 0..n { fy[i + n * n] = fy[i]; }
        for j in 0..n {
            for i in 0..n { let s = |a: isize| q[at((i as isize + a) as usize & m, j, k)]; fx[i] = face(s(-3), s(-2), s(-1), s(0), s(1), s(2), fu(i, j, k), eps); }
            fx[n] = fx[0];
            for (e, kk) in [k, k + 1].into_iter().enumerate() { for i in 0..n {
                fz[e][i] = if kk == 0 || kk >= nz + low { 0.0 } else { let u = fw(i, j, kk);
                    if kk >= low + 3 && kk + 2 < nz { face(q[at(i, j, kk - 3)], q[at(i, j, kk - 2)], q[at(i, j, kk - 1)], q[at(i, j, kk)], q[at(i, j, kk + 1)], q[at(i, j, kk + 2)], u, eps) }
                    else { let (a, b) = (q[at(i, j, kk - 1)], if kk < nz { q[at(i, j, kk)] } else { 0.0 }); if eps == 0.0 { u * 0.5 * (a + b) } else if u > 0.0 { u * a } else { u * b } } }; } }
            for i in 0..n { let d = (fx[i + 1] - fx[i] + fy[i + n * (j + 1)] - fy[i + n * j] + (fz[1][i] - fz[0][i]) / rc[k]) / g.h; unsafe { o.set(at(i, j, k), -d) } }
        } });
}

/// What is left after a run: liquid water, kg in a cubic metre, x first, then y, then z.
pub struct Air { pub n: usize, pub nz: usize, pub h: f32, pub water: Vec<f32> }

/// Runs the air for `minutes`. `get(key, usual)`: the recipe's own number, or the usual one.
pub fn run(minutes: f32, threads: usize, get: impl Fn(&str, f32) -> f32) -> Air {
    let n = get("n", 128.0) as usize; let nz = get("nz", 128.0) as usize; let h = get("h", 25.0);
    let (base, qv0, lapse, top, inv) = (get("mixed", 700.0), get("q", 15.5e-3), get("lapse", 3.6e-3), get("top", 2500.0), get("inv", 0.02));
    let (dry, shear, heat, patch, warm, wet) = (get("dry", 3.6e-6), get("shear", 1.0e-3), get("heat", 0.06), get("patch", 0.35), get("radius", 450.0), get("wet", 1.2e-4));
    let (stop, seed, humid, above) = (get("stop", 1500.0), get("seed", 7.0) as u32, get("humid", 0.8), get("above", 0.004));
    let (cfl, longest, watch) = (get("cfl", 0.95), get("longest", 4.0), get("watch", f32::INFINITY) * 60.0);
    let g = Grid { n, nz, h, threads }; let nn = n * n; let len = nn * nz; let m = n - 1;
    let at = move |i: usize, j: usize, k: usize| i + n * (j + n * k);
    // The air at rest.
    let th0 = |z: f32| 300.0 + lapse * (z - base).clamp(0.0, top - base) + inv * (z - top).max(0.0).min(300.0) + above * (z - top - 300.0).max(0.0);
    let most = |z: f32| (qv0 - 0.2e-6 * z.min(base) - dry * (z - base).clamp(0.0, top - base) - 2.0e-5 * (z - top).clamp(0.0, 200.0)).max(1.5e-3);
    // THE SKY STARTS CLEAR: above the mixed layer no level holds more than `humid` of what it could. A recipe that said more had a
    // slab of cloud from side to side before anything rose (2026-12-25: 1.06 g/kg in 245,760 places from the first minute).
    let (mut ex, mut q0) = (vec![0.0f32; nz + 1], vec![0.0f32; nz]); ex[0] = 1.0;
    for k in 0..nz {
        let z = (k as f32 + 0.5) * h; let e = ex[k] - 0.5 * G * h / (CP * th0(z));
        q0[k] = if z < base { most(z) } else { most(z).min(humid * qsat(th0(z) * e, P0 * e.powf(CP / RD))) };
        ex[k + 1] = ex[k] - G * h / (CP * th0(z) * (1.0 + 0.61 * q0[k]));
    }
    let qt0 = |k: usize| q0[k];
    let exc: Vec<f32> = (0..nz).map(|k| 0.5 * (ex[k] + ex[k + 1])).collect(); let prc: Vec<f32> = exc.iter().map(|e| P0 * e.powf(CP / RD)).collect();
    let thv0: Vec<f32> = (0..nz).map(|k| { let z = (k as f32 + 0.5) * h; let (t, q) = condense(th0(z), qt0(k), exc[k], prc[k]); assert!(z < base || q == 0.0, "a cloud from side to side at {z} m, before anything rose"); t * (1.0 + 0.61 * (qt0(k) - q) - q) }).collect();
    let rc: Vec<f32> = (0..nz).map(|k| prc[k] / (RD * thv0[k] * exc[k])).collect(); let rf: Vec<f32> = (0..=nz).map(|k| if k == 0 { rc[0] } else if k == nz { rc[nz - 1] } else { 0.5 * (rc[k] + rc[k - 1]) }).collect();
    let mut r = seed.wrapping_mul(2654435761) | 1; let mut dice = || { r ^= r << 13; r ^= r >> 17; r ^= r << 5; (r >> 8) as f32 / 16777216.0 - 0.5 };
    let (mut u, mut v, mut w, mut th, mut qt) = (vec![0.0f32; len], vec![0.0f32; len], vec![0.0f32; len], vec![0.0f32; len], vec![0.0f32; len]);
    let wind = |z: f32| shear * (z - 0.5 * nz as f32 * h);
    for k in 0..nz { let z = (k as f32 + 0.5) * h; for i in 0..nn { let c = i + nn * k; let mixed = if z < base { 1.0 } else { 0.0 }; u[c] = wind(z); th[c] = th0(z) + 0.4 * mixed * dice(); qt[c] = qt0(k) + 1.0e-4 * mixed * dice(); } }
    let fft = Fft::new(n); let lam: Vec<f32> = (0..n).map(|i| (2.0 * (2.0 * PI * i as f32 / n as f32).cos() - 2.0) / (h * h)).collect();
    let (mut re, mut im) = (vec![0.0f32; len], vec![0.0f32; len]);
    let mut project = |u: &mut [f32], v: &mut [f32], w: &mut [f32]| {
        let (pr, pi) = (p(&mut re), p(&mut im));
        { let (u, v, w) = (&*u, &*v, &*w); each(nz, threads, |k| { let (mut a, mut b) = (vec![0.0f32; nn], vec![0.0f32; nn]);
            for j in 0..n { for i in 0..n { let top = if k + 1 < nz { rf[k + 1] * w[at(i, j, k + 1)] } else { 0.0 }; let low = if k > 0 { rf[k] * w[at(i, j, k)] } else { 0.0 };
                a[i + n * j] = (rc[k] * (u[at((i + 1) & m, j, k)] - u[at(i, j, k)] + v[at(i, (j + 1) & m, k)] - v[at(i, j, k)]) + top - low) / h; } }
            plane(&fft, &mut a, &mut b, false); for i in 0..nn { unsafe { pr.set(i + nn * k, a[i]); pi.set(i + nn * k, b[i]) } } }); }
        each(n, threads, |j| { let ih2 = 1.0 / (h * h); let mut c = vec![0.0f32; n * nz];
            for q in [pr, pi] { unsafe {
                for k in 0..nz { for i in 0..n { let (lo, hi) = (if k > 0 { rf[k] * ih2 } else { 0.0 }, if k + 1 < nz { rf[k + 1] * ih2 } else { 0.0 }); let mut d = rc[k] * (lam[i] + lam[j]) - lo - hi; if i + j == 0 { d -= 1.0e-9 }
                    let (cp, qp) = if k > 0 { (c[i + n * (k - 1)], q.at(at(i, j, k - 1))) } else { (0.0, 0.0) }; let den = d - lo * cp; c[i + n * k] = hi / den; q.set(at(i, j, k), (q.at(at(i, j, k)) - lo * qp) / den); } }
                for k in (0..nz - 1).rev() { for i in 0..n { q.set(at(i, j, k), q.at(at(i, j, k)) - c[i + n * k] * q.at(at(i, j, k + 1))) } } } } });
        each(nz, threads, |k| { let mut a: Vec<f32> = (0..nn).map(|i| unsafe { pr.at(i + nn * k) }).collect(); let mut b: Vec<f32> = (0..nn).map(|i| unsafe { pi.at(i + nn * k) }).collect(); plane(&fft, &mut a, &mut b, true); let s = 1.0 / nn as f32; for i in 0..nn { unsafe { pr.set(i + nn * k, a[i] * s) } } });
        let (pu, pv, pw) = (p(u), p(v), p(w));
        each(nz, threads, |k| for j in 0..n { for i in 0..n { let c = at(i, j, k); unsafe { let x = pr.at(c); pu.set(c, pu.at(c) - (x - pr.at(at((i + m) & m, j, k))) / h); pv.set(c, pv.at(c) - (x - pr.at(at(i, (j + m) & m, k))) / h); if k > 0 { pw.set(c, pw.at(c) - (x - pr.at(at(i, j, k - 1))) / h) } } } });
    };
    let mut t = 0.0f32; let mut step = 0; let began = std::time::Instant::now(); let mut said = -1.0f32;
    let mut d: Vec<Vec<f32>> = (0..5).map(|_| vec![0.0f32; len]).collect(); let mut buoy = vec![0.0f32; len]; let mut liq = vec![0.0f32; len];
    while t < minutes * 60.0 {
        let fast = (0..len).step_by(3).map(|c| u[c].abs() + v[c].abs() + w[c].abs()).fold(0.1f32, f32::max); let dt = (cfl * h / fast).min(longest);
        let old = [u.clone(), v.clone(), w.clone(), th.clone(), qt.clone()];
        for (keep, take) in [(0.0f32, 1.0f32), (0.75, 0.25), (1.0 / 3.0, 2.0 / 3.0)] {
            { let (b, l) = (p(&mut buoy), p(&mut liq)); let (th, qt) = (&th, &qt); each(nz, threads, |k| for i in 0..nn { let c = i + nn * k; let (a, q) = condense(th[c], qt[c], exc[k], prc[k]); unsafe { l.set(c, q); b.set(c, G * (a * (1.0 + 0.61 * (qt[c] - q) - q) / thv0[k] - 1.0)) } }); }
            { let (u, v, w) = (&u, &v, &w); let (rfa, rca) = (&rf, &rc); let lft = move |i: usize| (i + m) & m;
              advect(&g, u, &mut d[0], 0.0, rca, 0, |i, j, k| 0.5 * (u[at(lft(i), j, k)] + u[at(i, j, k)]), |i, j, k| 0.5 * (v[at(lft(i), j, k)] + v[at(i, j, k)]), |i, j, k| rfa[k] * 0.5 * (w[at(lft(i), j, k)] + w[at(i, j, k)]));
              advect(&g, v, &mut d[1], 0.0, rca, 0, |i, j, k| 0.5 * (u[at(i, lft(j), k)] + u[at(i, j, k)]), |i, j, k| 0.5 * (v[at(i, lft(j), k)] + v[at(i, j, k)]), |i, j, k| rfa[k] * 0.5 * (w[at(i, lft(j), k)] + w[at(i, j, k)]));
              advect(&g, w, &mut d[2], 0.0, rfa, 1, |i, j, k| 0.5 * (u[at(i, j, k - 1)] + u[at(i, j, k)]), |i, j, k| 0.5 * (v[at(i, j, k - 1)] + v[at(i, j, k)]), |i, j, k| rca[k - 1] * 0.5 * (w[at(i, j, k - 1)] + if k < nz { w[at(i, j, k)] } else { 0.0 }));
              for (s, q, eps) in [(3, &th, 1.0e-3f32), (4, &qt, 1.0e-10)] { advect(&g, q, &mut d[s], eps, rca, 0, |i, j, k| u[at(i, j, k)], |i, j, k| v[at(i, j, k)], |i, j, k| rfa[k] * w[at(i, j, k)]); } }
            let on = if t < stop { 1.0 } else { 0.0 };
            { let dw = p(&mut d[2]); let b = &buoy; let w = &w; each(nz, threads, |k| if k > 0 { let z = k as f32 * h; let damp = ((z - 0.86 * nz as f32 * h) / (0.14 * nz as f32 * h)).max(0.0) * 0.03; for i in 0..nn { let c = i + nn * k; unsafe { dw.set(c, dw.at(c) + 0.5 * (b[c] + b[c - nn]) - damp * w[c]) } } }); }
            // The ground warms and wets the lowest three layers, most of all on one patch.
            for k in 0..3 { let share = [0.6, 0.3, 0.1][k] / h; for j in 0..n { for i in 0..n { let (x, y) = ((i as f32 + 0.5 - n as f32 * 0.5) * h, (j as f32 + 0.5 - n as f32 * 0.5) * h); let near = (-(x * x + y * y) / (warm * warm)).exp() * on; let c = at(i, j, k); d[3][c] += share * (heat + patch * near); d[4][c] += share * wet * (heat + patch * near) / 0.35; } } }
            for (s, f) in [&mut u, &mut v, &mut w, &mut th, &mut qt].into_iter().enumerate() { let f = p(f); let (o, d) = (&old[s], &d[s]); each(nz, threads, |k| for i in 0..nn { let c = i + nn * k; unsafe { f.set(c, keep * o[c] + take * (f.at(c) + dt * d[c])) } }); }
            project(&mut u, &mut v, &mut w);
        }
        t += dt; step += 1;
        if t >= watch && step % 4 == 0 {
            let c = (0..len).max_by(|a, b| (u[*a].abs() + v[*a].abs() + w[*a].abs()).total_cmp(&(u[*b].abs() + v[*b].abs() + w[*b].abs()))).expect("air");
            let (i, j, k) = (c & m, (c / n) & m, c / nn);
            println!("   {:.2} min dt {dt:.2} fastest at {i} {j} {k}: {:.1} {:.1} {:.1} m/s", t / 60.0, u[c], v[c], w[c]);
            for kk in k.saturating_sub(3)..(k + 4).min(nz) { let c = at(i, j, kk); println!("      level {kk}: rise {:6.2}  warmth {:7.2} (at rest {:7.2})  wet {:6.2} g/kg (at rest {:5.2})  water {:.2}  lift {:.3}", w[c], th[c], th0((kk as f32 + 0.5) * h), qt[c] * 1e3, qt0(kk) * 1e3, liq[c] * 1e3, buoy[c]) }
        }
        assert!(fast.is_finite() && fast < 150.0, "it blew up at {:.1} minutes: {fast} m/s", t / 60.0);
        if t >= said + 60.0 { said = t; let q = liq.iter().cloned().fold(0.0f32, f32::max); let cells = liq.iter().filter(|q| **q > 1.0e-5).count(); let (mut lo, mut hi) = (nz, 0); for k in 0..nz { if liq[nn * k..nn * (k + 1)].iter().any(|q| *q > 1.0e-5) { lo = lo.min(k); hi = hi.max(k) } }
            println!("{:5.1} min  step {step}  dt {dt:.2}  fastest rise {:.1} m/s  water {:.2} g/kg in {cells} cells, {:.0} to {:.0} m  ({:.0} s)", t / 60.0, w.iter().cloned().fold(0.0f32, f32::max), q * 1000.0, lo as f32 * h, hi as f32 * h, began.elapsed().as_secs_f32());  }
    }
    // A cloud that has reached the slowed air under the lid is a cloud pressed flat against a ceiling the real sky has not got (the
    // three towers of 2026-12-26: flat tops, and drawn on above the box as a square post). Fewer minutes, or more levels.
    let lid = (0.86 * nz as f32) as usize;
    let up = liq[nn * lid..].iter().filter(|q| **q > 1.0e-5).count();
    assert!(up == 0, "the cloud reached the lid: {up} wet cells above {:.0} m", lid as f32 * h);
    for k in 0..nz { for q in &mut liq[nn * k..nn * (k + 1)] { *q *= rc[k]; } }
    Air { n, nz, h, water: liq }
}

/// A level's two-way transform, in place.
fn plane(f: &Fft, re: &mut [f32], im: &mut [f32], back: bool) {
    let n = f.n; for j in 0..n { f.go(&mut re[n * j..n * (j + 1)], &mut im[n * j..n * (j + 1)], back) }
    let (mut a, mut b) = (vec![0.0f32; n], vec![0.0f32; n]); for i in 0..n { for j in 0..n { a[j] = re[i + n * j]; b[j] = im[i + n * j] } f.go(&mut a, &mut b, back); for j in 0..n { re[i + n * j] = a[j]; im[i + n * j] = b[j] } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHAT IS THE SAME EVERYWHERE STAYS THE SAME, whatever the wind: a wind that neither gathers nor thins out carries as much of it into
    /// a box as out of it. Asked at every height, the ground's and the lid's too, of a quantity in the cells and of one on their floors.
    #[test]
    fn the_wind_makes_nothing_out_of_itself() {
        let (n, nz, h) = (16usize, 12usize, 10.0f32);
        let g = Grid { n, nz, h, threads: 2 };
        let at = |i: usize, k: usize| (i % n) + n * n * k;
        // Rolls: air rising in one half and sinking in the other, down to the ground, from a stream drawn on the cells' corners.
        let roll = |i: usize, k: usize| 40.0 * (2.0 * PI * i as f32 / n as f32).sin() * (PI * k as f32 / nz as f32).sin();
        let (u, w) = (|i: usize, k: usize| (roll(i % n, k + 1) - roll(i % n, k)) / h, |i: usize, k: usize| -(roll(i % n + 1, k) - roll(i % n, k)) / h);
        assert!((0..n).any(|i| w(i, 1) < -0.3), "the air sinks to the ground somewhere");
        let (ones, dense) = (vec![1.0f32; n * n * nz], vec![1.0f32; nz + 1]);
        let mut out = vec![9.0f32; n * n * nz];
        for (low, eps) in [(0, 0.0), (0, 1.0e-3), (1, 0.0)] {
            if low == 0 {
                advect(&g, &ones, &mut out, eps, &dense, 0, |i, _, k| u(i, k), |_, _, _| 0.0, |i, _, k| w(i, k));
            } else {
                // The rising wind's own boxes lie half a cell higher: the speeds at their sides are the mean of two.
                advect(&g, &ones, &mut out, eps, &dense, 1, |i, _, k| 0.5 * (u(i, k - 1) + u(i, k)), |_, _, _| 0.0, |i, _, k| 0.5 * (w(i, k - 1) + if k < nz { w(i, k) } else { 0.0 }));
            }
            // The lid has nothing of the rising wind above it, so its topmost box is left out of the question.
            for k in low..nz - low {
                for i in 0..n {
                    let made = out[at(i, k)];
                    assert!(made.abs() < 1.0e-4, "out of nothing: {made} a second at level {k}, place {i} (first level {low})");
                }
            }
        }
    }
}
