// Adds policy v12own to v12-rules-mkdoor.cjs (rules critic, 2026-12-08): restore the removal beneath a switch only
// while its own org_until is ahead, keeping that org_until; otherwise delete the switch.
const fs = require('fs'); let s = fs.readFileSync('v12-rules-mkdoor.cjs', 'utf8');
if (!s.includes('v12own')) { const a = s.indexOf("cycle: true, stack: true },"); if (a < 0) throw new Error('anchor');
  const cut = a + "cycle: true, stack: true },".length;
  const nl = String.fromCharCode(92) + 'n';
  s = s.slice(0, cut) + nl + "  v12own:    { trigger: 'transition', tag: 'keeperRec', daily: true, dropMark: true, cycle: true, stack: true, ownUntil: true }," + s.slice(cut); }
fs.writeFileSync('v12-rules-mkdoor.cjs', s); console.log('patched', (s.match(/ownUntil/g) || []).length);
