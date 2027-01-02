// A TRIAL, never to land: copies of web/ to measure. A: without comments. B: A, and without the parts that could come later. C: the menu first
// (everything after it `defer`). D: A and C. E: all three.
const fs = require('fs'), path = require('path'), strip = require('./strip.js');
const LATER = /\/(strip-metadata|chat-file-transfer|file-transfer|upload-clean|upload-window|video-poster|chat-voice-calls|chat-voice-webrtc|chat-voice-streaming|chat-voice-modal|call-connection|sound-levels|ogg-opus|video-dock|chat-reports|report|group-report|chat-game-admin|chat-fleet|qrcode|chat-profile|profile-links|profile-copy|profile-changes|bip39-english|phrase-cover|org-engine|chat-orgs|chat-local-search|chat-home|calendar-mine|calendar-event|calendar-remind|puzzle|chat-held|friend-pass|chat-onboarding|notes-store|text-find|add-link|privacy-tiers)\.js/;
const walk = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) walk(f); else if (/\.js$/.test(e.name) && e.name !== 'i18n-en.js') fs.writeFileSync(f, strip(fs.readFileSync(f, 'utf8'))); } };
for (const [v, bare, fewer, first] of [['A', 1, 0, 0], ['B', 1, 1, 0], ['C', 0, 0, 1], ['D', 1, 0, 1], ['E', 1, 1, 1]]) {
  const to = path.join(process.argv[2], v, 'web'); fs.cpSync('web', to, { recursive: true }); if (bare) walk(to);
  const f = path.join(to, 'chat', 'index.html'); let h = fs.readFileSync(f, 'utf8');
  if (fewer) h = h.replace(/<script src="([^"]+)"[^>]*><\/script>/g, (m, u) => (LATER.test(u) ? '' : m));
  if (first) { const at = h.indexOf('</script>', h.indexOf('<script src="/shared/shell.js')); h = h.slice(0, at) + h.slice(at).replace(/<script src=/g, '<script defer src='); }
  fs.writeFileSync(f, h);
}
