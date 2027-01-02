// giving.js: what giving goes to (docs/design/funding.md, 2027-01-01): the sums behind the Donate page's
// monthly steps. The twin of crates/humanity-protocol/src/giving.rs, whose comments hold the why; both are
// held to scripts/tests/fixtures/giving-v1.json. Drawn by /pages/donate-giving.js.
//
// A step: { id, icon, name, brings, lines, note, cite, link }. A line: { id, what, usd, every ('month' or
// 'year'), as_of ('2027-01'), later_usd, later_from }. No step's amount is typed anywhere.

import { cents, parseDate } from './server-books.js';

/** What `lines` come to on `day`, in cents a month: a line by the year counts a twelfth, rounded once. */
function monthCents(lines, day) {
  let twelfths = 0;
  for (const l of lines) {
    const from = parseDate(l.later_from);
    const later = from !== null && day >= from;
    twelfths += (cents(later ? l.later_usd : l.usd) || 0) * (l.every === 'year' ? 1 : 12);
  }
  return Math.floor((twelfths + 6) / 12);
}

/** What each step comes to on `day`, in cents a month: { own, total (with every step before it), next:
 *  [the next day total changes, what it is then] or null }. */
export function amounts(steps, day) {
  const soFar = [];
  return steps.map((s) => {
    const lines = s.lines || [];
    soFar.push(...lines);
    const total = monthCents(soFar, day);
    const days = soFar.map((l) => parseDate(l.later_from)).filter((d) => d !== null && d > day).sort((a, b) => a - b);
    const next = days.map((d) => [d, monthCents(soFar, d)]).find(([, c]) => c !== total) || null;
    return { own: monthCents(lines, day), total, next };
  });
}

/** An amount as it is shown: whole dollars, and from a hundred dollars on to the nearest ten. */
export function about(c) {
  const dollars = Math.floor((c + 50) / 100);
  return dollars < 100 ? dollars : Math.floor((dollars + 5) / 10) * 10;
}

/** The oldest and the newest month the lines' figures are from, or null. */
export function months(lines) {
  const all = lines.map((l) => l.as_of).filter(Boolean).sort();
  return all.length ? [all[0], all[all.length - 1]] : null;
}
