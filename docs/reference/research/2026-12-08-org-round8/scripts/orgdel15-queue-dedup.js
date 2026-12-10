// orgdel15: the website's outbox queue (web/pages/orgs-app.js `queue`) against a newcomer's passes
// routed through one forwarder (onRows' resend loop and queueOwed both call queue once per pass).
// The function body is read from the file itself, not copied, so this tests the shipped code.
const fs = require('fs');
const src = fs.readFileSync(process.argv[2], 'utf8');
const m = src.replace(/\r\n/g, "\n").match(/function queue\(items\) \{[\s\S]*?\n  \}\n/);
if (!m) { console.log('queue() not found'); process.exit(1); }
console.log('shipped queue():\n' + m[0]);
const kept = { outbox: [] };
const queue = new Function('kept', m[0] + '; return queue;')(kept);
// 63 members besides the newcomer; the inviter F is the forwarder; 62 passes go through F (route()
// returns { org, to: F, ids: [], passes: [{ pass, to: W }] } for each W the newcomer holds no pass of).
const F = 'f'.repeat(8);
for (let i = 0; i < 62; i++) queue([{ org: 'o', to: F, ids: [], passes: [{ pass: 'p' + i, to: 'w' + i }] }]);
const toF = kept.outbox.filter((x) => x.to === F);
console.log('passes routed through the forwarder: 62; outbox items to the forwarder:', toF.length,
  '; passes those items carry:', toF.reduce((n, x) => n + x.passes.length, 0));
// The desktop's twin (src/gui/orgs_store.rs `queue`) compares the whole OutItem (derive PartialEq,
// passes included), so the same 62 calls keep 62 items there.
