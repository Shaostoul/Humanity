/**
 * Was one of your things recalled? The website's twin of crates/humanity-protocol/src/recalls.rs (`key`, `List`) and of
 * the asking in src/gui/pages/stuff_recalls.rs (docs/design/real-products.md, rung 2). The server hands everybody the
 * same whole list, and the comparing happens here, so no server learns what anybody owns. Both apps are held to the
 * same cases by scripts/tests/fixtures/recalls-v1.json.
 */

/** A number as it is compared: its letters and digits alone, in capitals; '' where nothing can be compared. */
export function key(number) {
  const plain = String(number || '').replace(/[^A-Za-z0-9]/g, '').toUpperCase();
  return plain.length >= 4 && plain.length <= 24 && /\d/.test(plain) ? plain : '';
}

/** The list ready to be asked: the day it was read, and `naming(number)`, the recalls that name it, newest first. */
export function listOf(all) {
  const byNumber = new Map();
  for (const r of all.recalls) {
    for (const n of r.numbers) {
      if (!byNumber.has(n)) byNumber.set(n, []);
      byNumber.get(n).push(r);
    }
  }
  return { read: all.read, naming: (number) => byNumber.get(key(number)) || [] };
}

/** This server's list. */
export async function read() {
  const answer = await fetch('/api/recalls');
  if (!answer.ok) throw new Error('recalls ' + answer.status);
  return listOf(await answer.json());
}
