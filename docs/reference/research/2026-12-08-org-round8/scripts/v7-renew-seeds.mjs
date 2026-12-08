// v7's rule (resend until used; a door note carrying a pass waits 30 days) on v6-renew-repair.mjs's model,
// over 8 different random seeds of 400 two-year runs each: the spread of dead pairs, so the must-show and
// Q6's quoted cells ("0 of 400 at about 10 days, 2 at about 14") are read as a rate, not one seed's count.
import { readFileSync } from 'node:fs';
const src = readFileSync(new URL('./v6-renew-repair.mjs', import.meta.url), 'utf8');
const simSrc = src.slice(src.indexOf('function sim'), src.indexOf('let seed'));
const sim = new Function('PASS_TTL', 'EVERY', simSrc + '; return sim;')(30, false);
for (const [ka, km] of [[7, 7], [10, 10], [14, 14], [21, 21]]) {
  const deads = [], days = [];
  for (const s0 of [12345, 1, 2, 3, 4, 5, 6, 7]) {
    let seed = s0; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
    let dead = 0, cannot = 0;
    for (let run = 0; run < 400; run++) {
      const oa = Array.from({ length: 731 }, () => rnd() < 1 / ka), om = Array.from({ length: 731 }, () => rnd() < 1 / km);
      const r = sim((d) => oa[d], (d) => om[d]); if (r.bothDead !== null) dead++; cannot += r.aCannot;
    }
    deads.push(dead); days.push((100 * cannot / 400 / 730).toFixed(1));
  }
  console.log(`both about every ${String(ka).padStart(2)} days: dead of 400 per seed ${deads.join(', ')}; % days without ${days.join(', ')}`);
}
