// Round-seven delivery critic harness: wraps the worktree's own regress world (scripts/lib/org-regress.mjs),
// zero signatures taken as good. REPO env overrides the worktree.
import path from 'node:path';
import { pathToFileURL } from 'node:url';
export const REPO = process.env.REPO || 'C:/Humanity/.claude/worktrees/agent-a767f697d305a0043';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
export const laws = await imp('scripts/lib/org-laws.mjs');
export const regress = await imp('scripts/lib/org-regress.mjs');
export const mail = await imp('web/shared/org-mail.js');
export const { keyOf, T0, MIN, HOUR, DAY } = laws;
export async function mods() { return regress.load(REPO); }
export async function world(m, opts) { return regress.world(m, opts); }
export const zeroSig = async () => new Uint8Array(3309);
/** Build one dishonest entry by person k with exactly `prev`, not added to w.rows (fast path). */
export async function raw(w, k, act, prev, at) {
  const b = await w.mods.org.buildEntry(w.orgId, act, { authorPublicKey: keyOf(k), sign: zeroSig, blake3: w.mods.blake3, createdAt: at, prev });
  return { id: b.objectId, sub: b.submission };
}
/** A phone of person k holding the subs given. */
export function phone(k, subs) { return { k, log: subs.slice(), parked: [], asked: new Map(), answered: new Map() }; }
/** Deliver notes [{from: k, objects}] to phone p at now; returns takeNotes' result. */
export async function take(w, p, notes, now) {
  const r = await mail.takeNotes(w.orgId, p.log, notes.map((n) => ({ from: keyOf(n.from), objects: n.objects })), p.parked, keyOf(p.k), now, w.mods.deps);
  p.parked = mail.trimParked(r.parked, now);
  p.view = r.after;
  return r;
}
export async function foldOf(w, subs) { return (await w.mods.org.fold(w.orgId, subs, w.mods.deps)).state; }
export const idOf = (w, s) => w.mods.org.objectIdOf(s, w.mods.blake3);
