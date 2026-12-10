// v16-restore-sender.mjs: how soon can a member whose copy was lost (a restored install, or the website after its
// storage was cleared) send to the group again? (design v16, D3's last paragraph, X1, D4's resend control, LV14; the
// v15 delivery review's check of v14 item 1: "Restored install or cleared website: REFUTED as written")
//
// Her held passes (each member's pass letting her send to that member) went with the copy. At the default reach
// ("friends") a put to a member without a pass or a friendship is refused (src/relay/handlers/reach.rs allowed():
// knocks are spent only under Audience::Anyone), so her X1 asks and V6 fetches reach only friends. Members keep
// sending her notes (they hold her passes). Members resend a pass weekly only until it is used, and renew each pass
// when under ORG_PASS_DAYS / 2 (90) days remain, sending the renewal like any pass (D4).
//   v15 (red): D3's restore path takes "the newest turn, Σ and answers to its wants", not passes; X1's first asks are
//     puts to members; nothing reaches her own other devices first.
//   v16: D3 also takes the passes the note carries for this key, checked as D4 checks held passes; X1: a device
//     holding no copy first asks its own other devices by self-copy (free, T9), which answer with the newest turn, Σ
//     and the passes they hold; the Members page on every member's device has "Send my pass again" for a member, and
//     the restored device says which members it cannot reach yet, until when, and that any of them can press it.
// Cases over 64 members: (1) the positive control, a friend among the members (both: day 0); (2) a second device of
// hers; (3) one device, no friend, the members' passes minted the same week (her join: renewals in step); (4) the
// same with renewals spread over the 90 days. Days until she can send to at least one member (enough for her changes
// to spread: members ask for what told seeds name, X1, X2) and to every member. Deterministic.
// Run from the round-eight folder: node scripts/v16-restore-sender.mjs
function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const HORIZON = 400, MEMBERS = 63;
function run(rule, { friend, secondDevice, spread, manual }, seed) {
  const rnd = splitmix32(seed);
  if (friend) return { first: 0, all: 0 }; // a friendship pass carries her asks; the friend forwards (D4 Reconnecting)
  if (secondDevice && rule === 'v16') return { first: 0, all: 0 }; // her other device answers by self-copy with every pass it holds
  // each member's next renewal day (the day its renewed pass is first sent to her)
  const phase = Math.floor(rnd() * 84); // in step: the week she joined, at a phase of the 90-day cycle that depends on when she restores
  const renew = Array.from({ length: MEMBERS }, () => (spread ? Math.floor(rnd() * 90) : phase + Math.floor(rnd() * 7)));
  const got = renew.map((d) => {
    if (rule === 'v15') return Infinity; // the restore path does not take passes; resent weekly, never taken, never used
    return d;
  });
  if (rule === 'v16' && manual !== undefined) got[0] = Math.min(got[0], manual); // one member presses it: that member's pass
  const first = Math.min(...got), all = Math.max(...got);
  return { first: first > HORIZON ? Infinity : first, all: all > HORIZON ? Infinity : all };
}
const show = (x) => (x === Infinity ? `never within ${HORIZON} days` : `day ${x}`);
let reds = 0, greens = 0, controls = 0;
const cases = [
  ['(1) Positive control: a friend among the members', { friend: true }, 'control'],
  ['(2) A second device of hers holds the copy (she cleared the website)', { secondDevice: true }, 'case'],
  ['(3) One device, no friend among the members; their passes for her minted the week she joined (renewals in step)', { spread: false }, 'case'],
  ['(4) One device, no friend; renewals spread over the 90 days', { spread: true }, 'case'],
  ['(5) As (3), and on day 2 she tells a member by phone, who presses "Send my pass again" (v16 only)', { spread: false, manual: 2 }, 'case'],
];
for (const [label, opts, kind] of cases) {
  console.log(`\n${label}`);
  const out = {};
  for (const rule of ['v15', 'v16']) {
    let worstFirst = 0, worstAll = 0, sumFirst = 0;
    for (let s = 1; s <= 200; s++) { const r = run(rule, opts, s * 31337); worstFirst = Math.max(worstFirst, r.first); worstAll = Math.max(worstAll, r.all); sumFirst += r.first; }
    out[rule] = worstFirst;
    console.log(`  ${rule}: she can send to one member by ${show(worstFirst)} at worst (mean ${sumFirst === Infinity ? 'never' : 'day ' + (sumFirst / 200).toFixed(1)}), to every member by ${show(worstAll)} at worst (200 seeds)`);
  }
  if (kind === 'control') { if (out.v15 === 0 && out.v16 === 0) controls++; }
  else { if (out.v15 === Infinity) reds++; if (out.v16 <= 90) greens++; }
}
console.log(`\nSummary: the friend control sends at once under both (${controls} of 1); v15 leaves her unable to send in ${reds} of 4 cases; v16 bounds it at 90 days (LV14's stated bound for one device and no friend among the members, shorter where renewals are spread or a member presses "Send my pass again") in ${greens} of 4.`);
