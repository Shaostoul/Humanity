// Builds v12-rules-door.mjs from v11-rules-door.mjs (rules critic, 2026-12-08).
const fs = require('fs'); let s = fs.readFileSync('v11-rules-door.mjs', 'utf8'); const must = (a, b) => { if (!s.includes(a)) throw new Error('anchor missing: ' + a.slice(0, 70)); s = s.replace(a, b); };
must('// v11-rules copy', '// v12-rules copy (rules critic, 2026-12-08) of v11-rules-door.mjs. Added: policy v12 = v11 + D5 *Kinds* as v12 writes it\n// (a switch over a removal row keeps that row beneath it; cert_restore of that switch turns it back into the removal with\n// its tag and the later org_until, then the device checks it as Reconciling says); switch toggles with ids/prev and a\n// per-cycle "off" measure (as the delivery critic\'s v12 model); cfg.pushOut [{id, d}]: from day d the entry is gone\n// from every store and from the truth (S3\' push-out by its signer).\n// v11-rules copy');
must("  v11:       {", "  v12:       { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true },\n  v12own:    { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true, ownUntil: true },\n  v11:       {");
must("const truthHeld = (d) => new Set(events.filter((e) => e.d <= d).map((e) => e.id));", "const pushOut = cfg.pushOut || []; const gone = (id, d) => pushOut.some((p) => p.id === id && d >= p.d);\n  const truthHeld = (d) => new Set(events.filter((e) => e.d <= d && !gone(e.id, d)).map((e) => e.id));");
const a0 = s.indexOf('  const doActions = (X, d) =>'), a1 = s.indexOf('  const wrong = { open: [], shut: [] };');
s = s.slice(0, a0) + `  const doActions = (X, d) => { for (const a of actions) if (a.d <= d && a.by === X.k && !a.done) {
      if (a.prev && !actions.find((b) => b.id === a.prev && b.done)) continue;
      if (a.act === 'off') { if (row && row.kind === 'removal') row = { kind: 'switch', until: d + 187, under: pol.stack ? { ...row } : null }; else if (row) row.until = d + 187; else row = { kind: 'switch', until: d + 187 };
        X.knowsSwitch = true; a.done = true; a.doneDay = d; }
      else if (a.act === 'on') { if (!actions.some((b) => b.act === 'off' && b.done && b.doneDay <= d && (!a.prev || b.id === a.prev))) continue; if (pol.catchAll && !X.caught) continue;
        if (row && row.kind === 'switch') row = (pol.stack && row.under && (!pol.ownUntil || row.under.until >= d)) ? { ...row.under, until: pol.ownUntil ? row.under.until : Math.max(row.under.until, row.until) } : null;
        a.done = true; a.doneDay = d; X.knowsSwitch = false;
        if (st(X) === 'lost') write(X, 'after-restore'); else if (pol.stack && row && row.kind === 'removal') reconcile(X, 'after-restore'); } } };
` + s.slice(a1);
must("const offA = actions.find((a) => a.act === 'off' && a.done), onA = actions.find((a) => a.act === 'on' && a.done); const off = !!offA && (!onA || onA.doneDay > d || (onA.doneDay === d && false));",
 "let off = false; for (const a of actions) if (a.act === 'off' && a.done && a.doneDay <= d) { const on = actions.find((b) => b.act === 'on' && b.done && b.prev === a.id) || (!a.id && actions.find((b) => b.act === 'on' && b.done && !b.prev)); if (!on || on.doneDay > d) off = true; }");
must("    if (row && d > row.until) row = null;", "    if (row && d > row.until) row = null;\n    for (const p of pushOut) if (p.d === d) for (const X of Object.values(D)) { X.held.delete(p.id); X.order = X.order.filter((o) => o !== p.id); }");
must('const storeOne = (X, id) => { const e = ev.get(id); if (X.held.has(id)) return true;', 'const storeOne = (X, id) => { const e = ev.get(id); if (X.held.has(id)) return true; if (gone(id, today)) return false; // pushed out of every store: no one can send it');
fs.writeFileSync('v12-rules-door.mjs', s); console.log('written');
