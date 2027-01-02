// A measurement only: what the scripts weigh without their comments and indents (strings, templates and patterns are kept whole).
const fs = require('fs'), path = require('path'), zlib = require('zlib');
function strip(t, keep) {
  let o = '', i = 0, last = ''; const n = t.length, stack = [];
  const re = () => /[(,=:\[!&|?{};+\-*%~^<>]$/.test(last) || /(^|\W)(return|typeof|case|in|of|delete|void|throw|new|else|do)$/.test(o.slice(-12)) || !last;
  while (i < n) {
    const c = t[i], d = t[i + 1];
    if (c === '/' && d === '/') { while (i < n && t[i] !== '\n') i++; continue; }
    if (c === '/' && d === '*') { const e = t.indexOf('*/', i + 2); i = e < 0 ? n : e + 2; continue; }
    if (c === '"' || c === "'") { let j = i + 1; while (j < n && t[j] !== c) j += t[j] === '\\' ? 2 : 1; o += t.slice(i, j + 1); last = c; i = j + 1; continue; }
    if (c === '`' || (c === '}' && stack.length && stack[stack.length - 1] === 0)) {
      if (c === '}') stack.pop(); let j = i + 1;
      while (j < n && t[j] !== '`' && !(t[j] === '$' && t[j + 1] === '{')) j += t[j] === '\\' ? 2 : 1;
      if (t[j] === '`') { o += t.slice(i, j + 1); last = '`'; i = j + 1; } else { o += t.slice(i, j + 2); last = '{'; stack.push(0); i = j + 2; } continue;
    }
    if (c === '/' && re()) { let j = i + 1, k = false; while (j < n && (t[j] !== '/' || k)) { if (t[j] === '[') k = true; else if (t[j] === ']') k = false; j += t[j] === '\\' ? 2 : 1; } o += t.slice(i, j + 1); last = '/x'; i = j + 1; continue; }
    if (stack.length) { if (c === '{') stack[stack.length - 1]++; else if (c === '}') stack[stack.length - 1]--; }
    o += c; if (!/\s/.test(c)) last = c; i++;
  }
  if (keep) return o;
  return o.replace(/^[ \t]+/gm, '').replace(/[ \t]+$/gm, '').replace(/\n{2,}/g, '\n');
}
module.exports = strip;
if (require.main === module) {
  const kb = (t) => zlib.gzipSync(t, { level: 6 }).length / 1024; let a = 0, b = 0, bad = []; const rows = [];
  const html = fs.readFileSync('web/chat/index.html', 'utf8');
  for (const m of html.matchAll(/<script src="(\/(?:chat|shared)\/[^"?]+)/g)) {
    const f = path.join('web', m[1]); if (!fs.existsSync(f)) continue; const t = fs.readFileSync(f, 'utf8'), s = strip(t);
    try { new (require('vm').Script)(s); } catch (e) { bad.push(m[1] + ' ' + e.message); continue; }
    a += kb(t); b += kb(s); rows.push([kb(t), kb(s), m[1]]);
  }
  console.log('all', a.toFixed(0), 'KB, without comments', b.toFixed(0), 'KB; not read:', bad.join('; ').slice(0, 300));
  console.log(rows.sort((x, y) => (y[0] - y[1]) - (x[0] - x[1])).slice(0, 8).map((r) => `${r[2]} ${r[0].toFixed(0)}>${r[1].toFixed(0)}`).join('; '));
}
