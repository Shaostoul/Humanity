#!/usr/bin/env node
// Tiny static preview server that mirrors the production nginx routing so web pages
// can be previewed locally exactly as they are served live:
//   /            -> web/pages/index.html  (prod flattens web/pages/* into the web
//                                          root, so its /index.html IS this file)
//   /library     -> web/pages/library.html  (mirrors nginx `try_files $uri.html`,
//                                            the catch-all every extensionless
//                                            page link on the site relies on)
//   /pages/*     -> web/pages/*      (and /shared, /chat, /activities likewise)
//   /data/*      -> data/*           (the same dir the deploy rsyncs to /var/www/.../data)
//   /docs/*      -> docs/*
//   /assets/*    -> assets/*
// It does NOT proxy /api or /ws unless a relay is named (--api, below), so pages that
// need the live relay show their empty/offline state, which is fine for layout checks. Static-content pages
// (like the roadmap, which reads /data/roadmap.json) render fully. With a relay named, it also
// sends what nginx sends the relay: /uploads/* (the files people put up) and one Media item's
// own page, /files/<number> (2026-10-12, docs/design/media-round-5-plan.md 3.6), while /files
// itself stays the static page.
//
//   node scripts/preview-server.js [port]   (default 8099)
//
// It sends the site's Content-Security-Policy with every page and file, as nginx does
// (2026-11-20, docs/PRIORITIES.md item 6b), so whatever breaks the policy shows as a violation in
// the browser's console here first, not on the live site. The policy is read from the repo's copy
// of the server config, scripts/nginx/humanity.conf (the main server block's line), so a change
// there is tried before it goes live. --no-csp (or HUMANITY_PREVIEW_CSP=0) leaves it off.

const http = require('http');
const fs = require('fs');
const path = require('path');
const PAGE_WORDS = require('./page-words.js');

const ROOT = path.join(__dirname, '..');
const PORT = parseInt(process.argv[2] || process.env.PORT || '8099', 10);

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
  '.wasm': 'application/wasm',
  // The crawlers' files at the web root (web/robots.txt, web/sitemap.xml), as nginx types them.
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
};

// The policy to send, or null (see above).
const CSP = (() => {
  if (process.argv.includes('--no-csp') || process.env.HUMANITY_PREVIEW_CSP === '0') return null;
  const conf = fs.readFileSync(path.join(ROOT, 'scripts', 'nginx', 'humanity.conf'), 'utf8');
  const m = /add_header\s+Content-Security-Policy\s+"([^"]+)"/.exec(conf);
  if (!m) throw new Error('no Content-Security-Policy line in scripts/nginx/humanity.conf (--no-csp runs without one)');
  return m[1];
})();
/** A response's headers, with the policy unless --no-csp. */
function withCsp(headers) {
  return CSP ? { ...headers, 'Content-Security-Policy': CSP } : headers;
}

// Map a URL path to a file on disk, mirroring nginx aliases.
function resolve(urlPath) {
  let p = decodeURIComponent(urlPath.split('?')[0]);
  // Prod's web root holds web/pages/* flattened, so its index.html is this one.
  if (p === '/' || p === '') return path.join(ROOT, 'web', 'pages', 'index.html');
  // Aliased top-level dirs served from the repo root (not from web/).
  for (const alias of ['/data/', '/docs/', '/assets/']) {
    if (p.startsWith(alias)) return path.join(ROOT, p.slice(1));
  }
  // Everything else is served from web/.
  return path.join(ROOT, 'web', p.slice(1));
}

// Extensionless fallback mirroring nginx `try_files $uri $uri.html`: on prod the
// flattened pages make /library resolve to library.html, so locally an
// extensionless miss retries web/pages/<name>.html, then web/<name>.html (/chat/read), before 404ing.
function fallback(urlPath) {
  const p = decodeURIComponent(urlPath.split('?')[0]);
  if (path.extname(p) || p.includes('..')) return null;
  const beside = path.join(ROOT, 'web', p.slice(1) + '.html');
  return fs.existsSync(beside) ? beside : path.join(ROOT, 'web', 'pages', p.slice(1) + '.html');
}

// Optional same-origin proxy to a locally running relay, so a page that TALKS
// to the relay can actually be exercised here instead of only being looked at.
//
//   node scripts/preview-server.js 8099 --api http://127.0.0.1:8787
//   HUMANITY_PREVIEW_API=http://127.0.0.1:8787 node scripts/preview-server.js
//
// To SIGN IN through it the relay must know this address as one of its own names: start the relay
// with PUBLIC_HOSTS=127.0.0.1:8099,localhost:8099 (src/relay/audience.rs).
//
// Without this, /api and /ws 404 and every relay-backed page can only be
// verified as far as its empty state, which is how a broken admin call ships:
// the page looks right and nobody ever watched a request leave it. Proxying
// through the SAME origin also sidesteps the relay's browser-origin allowlist,
// which does not (and should not) list this dev port.
const API_TARGET = (() => {
  const flag = process.argv.indexOf('--api');
  const raw = (flag !== -1 && process.argv[flag + 1]) || process.env.HUMANITY_PREVIEW_API || '';
  if (!raw) return null;
  try {
    return new URL(raw);
  } catch {
    console.warn(`preview server: ignoring unparseable --api value "${raw}"`);
    return null;
  }
})();

// What the relay answers rather than a file from disk, as nginx routes it
// (scripts/nginx/humanity.conf): /health, everything under /api/ and /uploads/, and one Media
// item's page, /files/<number> (a regular-expression location there; /files alone is a page).
function goesToRelay(url) {
  const p = url.split('?')[0];
  return p === '/health' || p.startsWith('/api/') || p.startsWith('/uploads/') || /^\/files\/\d+$/.test(p);
}

function proxyToRelay(req, res) {
  // No X-Real-IP: only this computer can reach this server, so the relay sees 127.0.0.1 either way,
  // and with a forwarding header it refuses every request signed for 127.0.0.1 or localhost
  // (client_addr.rs `direct_peer`: those names are good only from this computer itself).
  // The Host stays the one the browser asked for, as nginx passes it on: a sign-in is signed for
  // the address the person opened, and the relay refuses it when the two differ (audience.rs).
  const headers = { ...req.headers };
  delete headers['x-real-ip'];
  const opts = {
    hostname: API_TARGET.hostname,
    port: API_TARGET.port || (API_TARGET.protocol === 'https:' ? 443 : 80),
    path: req.url,
    method: req.method,
    // Present the relay's own origin as the Host so it sees a request that
    // looks local to it, not one from this dev port.
    headers,
  };
  const client = API_TARGET.protocol === 'https:' ? require('https') : http;
  const upstream = client.request(opts, (up) => {
    res.writeHead(up.statusCode || 502, up.headers);
    up.pipe(res);
  });
  upstream.on('error', (e) => {
    res.writeHead(502, { 'Content-Type': 'text/plain' });
    res.end(`502: relay at ${API_TARGET.origin} did not answer (${e.message})`);
  });
  req.pipe(upstream);
}

const server = http.createServer((req, res) => {
  if (API_TARGET && goesToRelay(req.url)) {
    proxyToRelay(req, res);
    return;
  }
  // A page's own words, made as it asks for them (scripts/page-words.js).
  const words = req.url.startsWith('/shared/words/') ? PAGE_WORDS.answer(req.url.split('?')[0]) : null;
  if (words !== null) {
    res.writeHead(200, withCsp({ 'Content-Type': req.url.split('?')[0].endsWith('.js') ? 'text/javascript' : 'application/json' }));
    res.end(words);
    return;
  }
  let file = resolve(req.url);
  fs.stat(file, (err, st) => {
    if (!err && st.isDirectory()) file = path.join(file, 'index.html');
    else if (err) {
      const retry = fallback(req.url);
      if (retry && fs.existsSync(retry)) file = retry;
    }
    fs.readFile(file, (e, buf) => {
      if (e) {
        // The site's own 404 page, as nginx's `error_page 404 /404.html` serves it (2026-11-07,
        // BUG-277), at the missing address and with the 404 status; plain text if it is gone.
        fs.readFile(path.join(ROOT, 'web', 'pages', '404.html'), (e2, page) => {
          if (e2) {
            res.writeHead(404, { 'Content-Type': 'text/plain' });
            res.end('404: ' + req.url);
            return;
          }
          res.writeHead(404, withCsp({ 'Content-Type': 'text/html; charset=utf-8' }));
          res.end(page);
        });
        return;
      }
      const ext = path.extname(file).toLowerCase();
      res.writeHead(200, withCsp({ 'Content-Type': TYPES[ext] || 'application/octet-stream' }));
      res.end(buf);
    });
  });
});

// The chat's WebSocket (/ws) too, when a relay is named (2026-10-12): the upgrade request is
// passed through as raw bytes with the relay's own Origin (its browser-origin allowlist does not
// list this dev port) and the Host the browser asked for, as nginx passes it on, then the two sockets are joined. Two browser tabs on two origins
// (http://127.0.0.1:PORT and http://localhost:PORT keep separate storage, so two identities) can
// then talk through one local relay, the way a real two-person test needs.
server.on('upgrade', (req, socket, head) => {
  if (!API_TARGET || !req.url.startsWith('/ws')) { socket.destroy(); return; }
  const up = require('net').connect(Number(API_TARGET.port || 80), API_TARGET.hostname, () => {
    const headers = { ...req.headers, origin: API_TARGET.origin };
    const CRLF = String.fromCharCode(13, 10);
    const lines = Object.entries(headers).map(([k, v]) => `${k}: ${v}`).join(CRLF);
    up.write(`${req.method} ${req.url} HTTP/1.1${CRLF}${lines}${CRLF}${CRLF}`);
    if (head && head.length) up.write(head);
    up.pipe(socket);
    socket.pipe(up);
  });
  up.on('error', () => socket.destroy());
  socket.on('error', () => up.destroy());
});

// Loopback only, like every dev listener here: on Windows a program listening on every address
// raises a firewall prompt once per program path (CLAUDE.md, "No Windows Firewall prompts").
server.listen(PORT, '127.0.0.1', () => {
  console.log(`preview server on http://127.0.0.1:${PORT}  (root: ${ROOT})`);
  if (API_TARGET) console.log(`  /api, /uploads, /files/<number>, /health and /ws proxied to ${API_TARGET.origin}`);
  else console.log('  /api not proxied (pass --api http://127.0.0.1:PORT to reach a local relay)');
  if (CSP) console.log('  sending the site\'s Content-Security-Policy (scripts/nginx/humanity.conf; --no-csp to leave it off): ' + CSP.slice(0, 60) + '...');
  else console.log('  no Content-Security-Policy sent (--no-csp)');
});
