#!/usr/bin/env node
/**
 * intake-contribution.js: take in something a person gave to HumanityOS, for review, and log it
 * once it lands (2026-12-11, rebuilt 2026-12-12; docs/design/contributions.md).
 *
 * A person gives it from the app (the Donate page's "Give something you made",
 * src/gui/pages/give_made.rs): one file (a chosen folder is packed by the app into
 * `<folder>.tar.gz`, leaving out build leftovers and files that usually hold passwords), sent
 * encrypted in a direct message whose marker carries what was given (what it is called, what it
 * does, the name to show, the promise they ticked and the BLAKE3 of the exact bytes). The receiver
 * presses Save on it in the chat, which writes the file and, beside it, `<file>.given.json`
 * (src/gui/pages/chat/attach_view.rs). Then:
 *
 *   just intake <file>                     unpack it for review (this script, no flags)
 *   just intake --accept <folder> --commits <sha>[,<sha>] [--release vX.Y.Z]
 *                                          log it in data/contributions.json once it has landed
 *   just intake --accept-pr --title "..." --name "..." --commits <sha> [--release vX.Y.Z]
 *                                          log work sent through GitHub the same way
 *
 * SAFETY, which is the point: what someone sends is DATA until a person has read it. This script
 * never runs anything from it (no build, no install, no script, no opening in a program); it reads
 * the archive itself in plain JavaScript (zip, tar, tar.gz: no system unzip, whose handling of odd
 * archives differs between machines), refuses an archive with any entry that would land outside
 * its folder (an absolute path, a drive, `..`), a link, an encrypted or zip64 entry, or more than
 * the size and count caps (an archive bomb), and writes everything under `.intake/<id>/`, which git
 * ignores. Its report, INTAKE.md, lists what a reviewer must look at first: programs and other
 * binaries, scripts and build hooks that would run on a build or install, dependency manifests,
 * licence files and SPDX lines, things that look like secrets, and every web address the code
 * names (a livestream app reaches out to the internet; the reviewer should see where).
 *
 * The fingerprint: the BLAKE3 in the note is checked against the file (web/shared/blake3.js, the
 * same hash the app takes on its upload worker). A file whose fingerprint does not match, or with
 * no note beside it (sent some other way), is still unpacked for review, and the report says so
 * plainly; `--accept` refuses it, because then nothing records that its maker made the promise.
 * Ask them to give it again from the app.
 *
 * The log: `--accept` appends the work to data/contributions.json (shown in the app's Settings >
 * Credits, "People who built it") with only what the giver chose to be public: the title, the name
 * to show (or none), how it came in (app or github), the agreement, the file's fingerprint, the
 * days, the commits and the release. Never their key, their address or their message. Writing the
 * log keeps every other key in that file (send_to, leave_out) as it was.
 */
'use strict';

const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const ROOT = path.resolve(__dirname, '..');
const INTAKE_DIR = path.join(ROOT, '.intake');
const LOG_PATH = path.join(ROOT, 'data', 'contributions.json');

/** The caps an archive is held to: a gift is source code, not a disk image. */
const CAPS = { entries: 20000, totalBytes: 512 * 1024 * 1024, fileBytes: 256 * 1024 * 1024 };

/** The agreement names this build knows (src/net/dm_pq.rs GIVE_AGREEMENT; offer-v1, its first
 * name, was replaced on 2026-12-12 before any release carried it). */
const AGREEMENTS = ['give-v1'];

// ── BLAKE3 ──────────────────────────────────────────────────────────────────

function blake3Hex(bytes) {
  const B = require(path.join(ROOT, 'web', 'shared', 'blake3.js'));
  return B.toHex(B.hash(new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.length)));
}

// ── Paths an entry may take ─────────────────────────────────────────────────

const RESERVED = /^(con|prn|aux|nul|com[0-9]|lpt[0-9])(\..*)?$/i;

/**
 * The entry's path as a safe relative path with forward slashes, or null with the reason when it
 * would land outside its folder or cannot be written on Windows.
 */
function safeEntryPath(name) {
  const n = String(name).replace(/\\/g, '/');
  if (!n || n.includes('\0')) return { why: 'an empty or NUL name' };
  if (n.startsWith('/') || /^[a-zA-Z]:/.test(n)) return { why: 'an absolute path' };
  const parts = n.split('/').filter((p) => p !== '' && p !== '.');
  if (parts.some((p) => p === '..')) return { why: 'a ".." step out of its folder' };
  for (const p of parts) {
    if (/[<>:"|?*\x00-\x1f]/.test(p)) return { why: `a character Windows cannot hold in "${p}"` };
    if (RESERVED.test(p)) return { why: `a name Windows reserves ("${p}")` };
    if (/[ .]$/.test(p)) return { why: `a name ending in a space or dot ("${p}")` };
  }
  if (!parts.length) return { why: 'no name' };
  return { rel: parts.join('/') };
}

// ── Reading archives ────────────────────────────────────────────────────────

/** What a file holds by its first bytes and name: zip, tar.gz, tar, or a single file. */
function kindOf(bytes, name) {
  if (bytes.length >= 4 && bytes.readUInt32LE(0) === 0x04034b50) return 'zip';
  if (bytes.length >= 4 && bytes.readUInt32LE(0) === 0x06054b50) return 'zip'; // an empty zip
  if (bytes.length >= 2 && bytes[0] === 0x1f && bytes[1] === 0x8b) return 'tar.gz';
  if (bytes.length >= 262 && bytes.toString('latin1', 257, 262) === 'ustar') return 'tar';
  if (/\.tar$/i.test(name) && bytes.length % 512 === 0) return 'tar';
  return 'file';
}

/**
 * The zip's entries, read from its central directory: { entries: [{name, dir, size, read()}],
 * refused: [{name, why}] }. Throws on an archive it cannot read at all.
 */
function readZip(buf) {
  let eocd = -1;
  for (let i = buf.length - 22; i >= Math.max(0, buf.length - 65557); i--) {
    if (buf.readUInt32LE(i) === 0x06054b50) { eocd = i; break; }
  }
  if (eocd < 0) throw new Error('not a zip (no end-of-directory record)');
  const count = buf.readUInt16LE(eocd + 10);
  const cdSize = buf.readUInt32LE(eocd + 12);
  const cdOff = buf.readUInt32LE(eocd + 16);
  if (count === 0xffff || cdOff === 0xffffffff || cdSize === 0xffffffff) throw new Error('a zip64 archive (too big to give this way; send a smaller one)');
  if (cdOff + cdSize > buf.length) throw new Error('its directory runs past the end of the file');
  const entries = [];
  const refused = [];
  let p = cdOff;
  for (let i = 0; i < count; i++) {
    if (buf.readUInt32LE(p) !== 0x02014b50) throw new Error('a broken directory entry');
    const madeBy = buf.readUInt16LE(p + 4);
    const flags = buf.readUInt16LE(p + 8);
    const method = buf.readUInt16LE(p + 10);
    const crc = buf.readUInt32LE(p + 16);
    const csize = buf.readUInt32LE(p + 20);
    const usize = buf.readUInt32LE(p + 24);
    const nlen = buf.readUInt16LE(p + 28);
    const xlen = buf.readUInt16LE(p + 30);
    const clen = buf.readUInt16LE(p + 32);
    const ext = buf.readUInt32LE(p + 38);
    const lho = buf.readUInt32LE(p + 42);
    const name = buf.toString(flags & 0x800 ? 'utf8' : 'latin1', p + 46, p + 46 + nlen);
    p += 46 + nlen + xlen + clen;
    const dir = name.endsWith('/') || name.endsWith('\\');
    const unixMode = (madeBy >> 8) === 3 ? (ext >>> 16) : 0;
    if ((unixMode & 0o170000) === 0o120000) { refused.push({ name, why: 'a link (it could point anywhere on this computer)' }); continue; }
    if (flags & 0x1) { refused.push({ name, why: 'encrypted (send it without a password)' }); continue; }
    if (csize === 0xffffffff || usize === 0xffffffff || lho === 0xffffffff) { refused.push({ name, why: 'a zip64 entry' }); continue; }
    if (dir) { entries.push({ name, dir: true, size: 0 }); continue; }
    if (method !== 0 && method !== 8) { refused.push({ name, why: `packed a way this reader does not read (method ${method})` }); continue; }
    entries.push({
      name, dir: false, size: usize,
      read() {
        if (buf.readUInt32LE(lho) !== 0x04034b50) throw new Error(`${name}: a broken local header`);
        const start = lho + 30 + buf.readUInt16LE(lho + 26) + buf.readUInt16LE(lho + 28);
        const raw = buf.subarray(start, start + csize);
        const out = method === 0 ? Buffer.from(raw) : zlib.inflateRawSync(raw, { maxOutputLength: Math.max(usize, 1) });
        if (out.length !== usize) throw new Error(`${name}: unpacked to ${out.length} bytes, its directory says ${usize}`);
        if (zlib.crc32 && (zlib.crc32(out) >>> 0) !== (crc >>> 0)) throw new Error(`${name}: its checksum does not match`);
        return out;
      },
    });
  }
  return { entries, refused };
}

/** A tar's entries (after gunzip for .tar.gz), same shape as readZip's. */
function readTar(buf) {
  const entries = [];
  const refused = [];
  let p = 0;
  let longName = null;
  let paxPath = null;
  const str = (a, b) => buf.toString('utf8', a, b).replace(/\0.*$/s, '');
  while (p + 512 <= buf.length) {
    const block = buf.subarray(p, p + 512);
    if (block.every((b) => b === 0)) break;
    const size = parseInt(str(p + 124, p + 136).trim() || '0', 8);
    if (!Number.isFinite(size) || size < 0) throw new Error('a broken tar header');
    const type = String.fromCharCode(buf[p + 156] || 48);
    const prefix = buf.toString('latin1', p + 257, p + 262) === 'ustar' ? str(p + 345, p + 500) : '';
    let name = (prefix ? prefix + '/' : '') + str(p, p + 100);
    const dataStart = p + 512;
    const data = () => buf.subarray(dataStart, dataStart + size);
    p = dataStart + Math.ceil(size / 512) * 512;
    if (type === 'L') { longName = data().toString('utf8').replace(/\0.*$/s, ''); continue; }
    if (type === 'x') {
      const m = /(?:^|\n)\d+ path=([^\n]*)\n/.exec(data().toString('utf8'));
      paxPath = m ? m[1] : null;
      continue;
    }
    if (type === 'g') continue;
    if (longName) { name = longName; longName = null; }
    if (paxPath) { name = paxPath; paxPath = null; }
    if (type === '1' || type === '2') { refused.push({ name, why: 'a link (it could point anywhere on this computer)' }); continue; }
    if (type === '5') { entries.push({ name, dir: true, size: 0 }); continue; }
    if (type !== '0' && type !== '\0' && type !== '7') { refused.push({ name, why: `a special entry (type ${JSON.stringify(type)})` }); continue; }
    if (dataStart + size > buf.length) throw new Error(`${name}: runs past the end of the archive`);
    entries.push({ name, dir: false, size, read: () => Buffer.from(data()) });
  }
  return { entries, refused };
}

/** The archive's entries, or a single file as one entry. */
function entriesOf(bytes, name) {
  const kind = kindOf(bytes, name);
  if (kind === 'zip') return { kind, ...readZip(bytes) };
  if (kind === 'tar.gz') return { kind, ...readTar(zlib.gunzipSync(bytes, { maxOutputLength: CAPS.totalBytes + 1 })) };
  if (kind === 'tar') return { kind, ...readTar(bytes) };
  return { kind, entries: [{ name: path.basename(name), dir: false, size: bytes.length, read: () => bytes }], refused: [] };
}

/**
 * Check every entry before anything is written: an archive with any path out of its folder, or
 * over the caps, is not unpacked at all (refused entries such as links are left out and listed).
 * Returns { files: [{rel, size, read}], refused, stop } where stop is the reason nothing is written.
 */
function plan(listing) {
  const files = [];
  const refused = [...listing.refused];
  let total = 0;
  if (listing.entries.length > CAPS.entries) return { files, refused, stop: `${listing.entries.length} entries, over the ${CAPS.entries} a gift may hold` };
  const seen = new Set();
  for (const e of listing.entries) {
    const safe = safeEntryPath(e.name);
    if (!safe.rel) return { files, refused, stop: `"${e.name}" is ${safe.why}; nothing was unpacked` };
    if (e.dir) continue;
    if (e.size > CAPS.fileBytes) return { files, refused, stop: `"${e.name}" unpacks to ${e.size} bytes, over the ${CAPS.fileBytes} cap` };
    total += e.size;
    if (total > CAPS.totalBytes) return { files, refused, stop: `it unpacks to over ${CAPS.totalBytes} bytes` };
    const key = safe.rel.toLowerCase();
    if (seen.has(key)) { refused.push({ name: e.name, why: 'a second file with the same name (Windows does not tell case apart)' }); continue; }
    seen.add(key);
    files.push({ rel: safe.rel, size: e.size, read: e.read });
  }
  return { files, refused, stop: null };
}

// ── What a reviewer looks at first ──────────────────────────────────────────

const BINARY_EXT = /\.(exe|dll|so|dylib|bin|jar|class|pyc|pyo|wasm|msi|apk|app|dmg|deb|rpm|o|a|lib|obj|node|com|scr|sys)$/i;
const SCRIPT_EXT = /\.(ps1|psm1|bat|cmd|sh|bash|vbs|vbe|wsf|hta|reg|lnk|desktop|command|applescript)$/i;
const HOOK_NAMES = /(^|\/)(build\.rs|setup\.py|setup\.cfg|Makefile|CMakeLists\.txt|\.npmrc|Dockerfile|\.github\/workflows\/[^/]+|install\.[a-z]+|postinstall[^/]*)$/i;
const MANIFESTS = /(^|\/)(Cargo\.toml|Cargo\.lock|package\.json|package-lock\.json|yarn\.lock|pnpm-lock\.yaml|requirements[^/]*\.txt|pyproject\.toml|Pipfile|go\.mod|pom\.xml|build\.gradle[^/]*|[^/]+\.csproj|[^/]+\.sln|Gemfile)$/;
const LICENCE_NAMES = /(^|\/)(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)[^/]*$/i;
const TEXT_EXT = /\.(rs|js|mjs|cjs|ts|tsx|jsx|py|go|java|kt|cs|cpp|cc|c|h|hpp|swift|rb|php|lua|html|htm|css|json|toml|yaml|yml|ini|cfg|conf|md|txt|xml|svg|ps1|bat|cmd|sh|wgsl|glsl|hlsl|ron|csv|env|properties|gradle|cmake)$/i;

const SECRET_PATTERNS = [
  ['a private key', /-----BEGIN [A-Z ]*PRIVATE KEY-----/],
  ['an AWS access key', /\bAKIA[0-9A-Z]{16}\b/],
  ['a GitHub token', /\bgh[pousr]_[A-Za-z0-9]{36,}\b/],
  ['a Google API key', /\bAIza[0-9A-Za-z_-]{35}\b/],
  ['an OpenAI-style key', /\bsk-[A-Za-z0-9_-]{20,}\b/],
  ['a Slack token', /\bxox[abprs]-[A-Za-z0-9-]{10,}\b/],
  ['a named secret with a value', /\b(api[_-]?key|secret|token|passw(or)?d|client[_-]?secret)\b\s*[:=]\s*["']?[A-Za-z0-9_\-./+]{12,}/i],
];

/** Findings over the files to be written: the lists INTAKE.md shows. */
function survey(files) {
  const out = { binaries: [], scripts: [], hooks: [], manifests: [], licences: [], spdx: new Map(), secrets: [], hosts: new Map(), byExt: new Map(), dependencies: [] };
  for (const f of files) {
    const ext = (/\.([^./]+)$/.exec(f.rel) || [, '(none)'])[1].toLowerCase();
    const e = out.byExt.get(ext) || { count: 0, bytes: 0 };
    e.count += 1; e.bytes += f.size; out.byExt.set(ext, e);
    if (BINARY_EXT.test(f.rel)) out.binaries.push(f.rel);
    if (SCRIPT_EXT.test(f.rel)) out.scripts.push(f.rel);
    if (HOOK_NAMES.test(f.rel)) out.hooks.push(f.rel);
    if (MANIFESTS.test(f.rel)) out.manifests.push(f.rel);
    if (LICENCE_NAMES.test(f.rel)) out.licences.push(f.rel);
    if (!TEXT_EXT.test(f.rel) || f.size > 4 * 1024 * 1024) continue;
    const text = f.bytes.toString('utf8');
    if (text.includes('\0')) { out.binaries.push(f.rel + ' (named like text, holds binary)'); continue; }
    for (const m of text.matchAll(/SPDX-License-Identifier:\s*([^\s*/]+)/g)) {
      out.spdx.set(m[1], (out.spdx.get(m[1]) || 0) + 1);
    }
    const lines = text.split(/\r?\n/);
    lines.forEach((line, i) => {
      for (const [what, re] of SECRET_PATTERNS) {
        if (re.test(line)) out.secrets.push(`${f.rel}:${i + 1}: ${what}`);
      }
    });
    for (const m of text.matchAll(/\b(?:https?|wss?|rtmps?|rtsp):\/\/([A-Za-z0-9.-]+)/g)) {
      const host = m[1].toLowerCase();
      const h = out.hosts.get(host) || [];
      if (h.length < 3 && !h.includes(f.rel)) h.push(f.rel);
      out.hosts.set(host, h);
    }
    if (/(^|\/)package\.json$/.test(f.rel)) {
      try {
        const pj = JSON.parse(text);
        for (const k of ['preinstall', 'install', 'postinstall', 'prepare', 'prepublish']) {
          if (pj.scripts && pj.scripts[k]) out.hooks.push(`${f.rel}: scripts.${k} = ${String(pj.scripts[k]).slice(0, 120)}`);
        }
        for (const k of ['dependencies', 'devDependencies', 'optionalDependencies']) {
          for (const [n, v] of Object.entries(pj[k] || {})) out.dependencies.push(`${f.rel}: ${n} ${v}`);
        }
      } catch (_) { out.manifests.push(`${f.rel} (does not parse as JSON)`); }
    }
    if (/(^|\/)requirements[^/]*\.txt$/.test(f.rel)) {
      for (const l of lines) if (l.trim() && !l.trim().startsWith('#')) out.dependencies.push(`${f.rel}: ${l.trim()}`);
    }
    if (/(^|\/)Cargo\.toml$/.test(f.rel)) {
      let inDeps = false;
      for (const l of lines) {
        if (/^\s*\[/.test(l)) inDeps = /dependencies\]\s*$/.test(l);
        else if (inDeps && /^\s*[A-Za-z0-9_-]+\s*=/.test(l)) out.dependencies.push(`${f.rel}: ${l.trim()}`);
      }
    }
  }
  return out;
}

// ── The note beside the file ────────────────────────────────────────────────

/** The note beside `file` (or at `notePath`) saying what was given, checked against the file;
 * never throws. */
function readGiven(file, bytes, notePath) {
  const p = notePath || file + '.given.json';
  const res = { path: p, found: false, verified: false, problems: [], note: null, blake3: blake3Hex(bytes) };
  let note;
  try { note = JSON.parse(fs.readFileSync(p, 'utf8')); } catch (e) {
    res.problems.push(fs.existsSync(p) ? `the note does not parse (${e.message})` : 'no note beside the file: it was not given from the app\'s "Give something you made", so nothing records the giver\'s promise');
    return res;
  }
  res.found = true;
  res.note = note;
  const given = note && note.given;
  if (!note || note.kind !== 'humanityos-given' || note.v !== 1 || !given) { res.problems.push('the note is not a HumanityOS gift note (kind humanityos-given, v 1)'); return res; }
  if (!AGREEMENTS.includes(given.agreed)) res.problems.push(`it names an agreement this script does not know (${JSON.stringify(given.agreed)})`);
  if (typeof given.blake3 !== 'string' || given.blake3 !== res.blake3) res.problems.push(`the file's BLAKE3 (${res.blake3}) is not the one the note names (${given.blake3}): this is not the file that was given`);
  if (typeof note.size === 'number' && note.size !== bytes.length) res.problems.push(`the file is ${bytes.length} bytes; the note says ${note.size}`);
  if (!given.title || !String(given.title).trim()) res.problems.push('the note has no title');
  res.verified = res.problems.length === 0;
  return res;
}

// ── The report ──────────────────────────────────────────────────────────────

function slug(s) {
  return String(s || 'gift').toLowerCase().normalize('NFKD').replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 40) || 'gift';
}

function today() {
  return new Date().toISOString().slice(0, 10);
}

function dayOf(ms) {
  return Number.isFinite(ms) && ms > 0 ? new Date(ms).toISOString().slice(0, 10) : today();
}

function human(n) {
  if (n >= 1048576) return `${(n / 1048576).toFixed(1)} MB`;
  if (n >= 1024) return `${Math.round(n / 1024)} KB`;
  return `${n} B`;
}

function report({ id, file, size, given, listing, planned, found, intakeDir }) {
  const g = (given.note && given.note.given) || {};
  const from = (given.note && given.note.from) || {};
  const L = [];
  L.push(`# Intake: ${g.title || path.basename(file)}`, '');
  L.push(`Made by scripts/intake-contribution.js on ${today()}. Nothing in this folder has been run. Read before you build.`, '');
  L.push('## What was given', '');
  if (given.found) {
    L.push(`- What it is: ${g.title || '(none)'}`);
    L.push(`- Name to show: ${g.name ? g.name : 'asked not to be named'}`);
    L.push(`- Agreement: ${g.agreed || '(none)'} (its words: give_made.promise_intro and promise_1 to promise_4 in data/i18n/en.json, kept in docs/design/contributions.md)`);
    L.push(`- From: ${from.name || '(no name)'} (key ${String(from.key || '').slice(0, 16)}..., the key the direct message's signature was checked against)`);
    L.push(`- Sent: ${dayOf(given.note.sent_ms)}`);
    if (g.about) L.push('', 'In their words:', '', ...String(g.about).split(/\r?\n/).map((l) => `> ${l}`));
  }
  L.push('', `- File: ${path.basename(file)}, ${human(size)}, BLAKE3 ${given.blake3}`);
  L.push(given.verified ? '- Fingerprint and agreement: CHECKED. This is the file that was given, under the agreement named.' : `- Fingerprint and agreement: NOT CHECKED. ${given.problems.join('; ')}.`);
  L.push('', '## What it holds', '');
  L.push(`${listing.kind === 'file' ? 'A single file' : `A ${listing.kind} archive`}: ${planned.files.length} files, ${human(planned.files.reduce((a, f) => a + f.size, 0))}.`);
  if (planned.stop) L.push('', `**Not unpacked:** ${planned.stop}.`);
  if (planned.refused.length) L.push('', 'Left out:', '', ...planned.refused.map((r) => `- ${r.name}: ${r.why}`));
  const byExt = [...found.byExt.entries()].sort((a, b) => b[1].count - a[1].count);
  if (byExt.length) L.push('', '| Kind | Files | Size |', '| --- | --- | --- |', ...byExt.map(([e, v]) => `| .${e} | ${v.count} | ${human(v.bytes)} |`));
  const section = (title, why, items) => {
    L.push('', `## ${title}`, '', why, '');
    if (!items.length) L.push('None found.');
    else L.push(...items.slice(0, 200).map((x) => `- ${x}`), ...(items.length > 200 ? [`- ... and ${items.length - 200} more`] : []));
  };
  section('Programs and other binaries', 'Nothing compiled comes in: the project builds from source. Each of these needs a reason or its source.', found.binaries);
  section('Scripts and build hooks', 'These run when someone builds or installs (build.rs, npm install scripts, setup.py, CI files) or when double-clicked. Read every one before any build.', [...found.scripts, ...found.hooks]);
  section('Dependencies', 'Each new dependency is a tool to compare before adopting (CLAUDE.md, "Every new tool gets compared") and a licence to check against docs/reference/findings/2026-11-20-dependency-licences-and-agpl.md.', [...found.manifests.map((m) => `manifest: ${m}`), ...found.dependencies]);
  section('Licences', 'Licence files and SPDX lines. Code that is not the sender\'s own needs a licence that allows it in an AGPL-3.0-or-later program, its licence file beside it and a line in LICENSES.md.', [...found.licences, ...[...found.spdx.entries()].map(([k, v]) => `SPDX ${k}: ${v} file(s)`)]);
  section('Looks like a secret', 'A key or password left in the code. Never commit it: tell the sender so they can revoke it, and take it out.', found.secrets);
  section('Web addresses it names', 'Where the code reaches out to. Check each against docs/reference/media-stance.md and the platform\'s own terms before it ships.', [...found.hosts.entries()].sort().map(([h, fs2]) => `${h} (${fs2.join(', ')})`));
  L.push('', '## Next', '');
  L.push(`1. Read the unpacked files in \`${path.relative(ROOT, path.join(intakeDir, 'unpacked')).replace(/\\/g, '/')}\`, starting with the lists above.`);
  L.push('2. Search docs/FEATURES.md for what it does: enhance what exists rather than add a second one.');
  L.push('3. Bring it in the house way (native first, words in en.json, data in data/, the lints), crediting it in the commit message with a line:');
  L.push(`   \`Contributed-by: ${g.name || 'someone who asked not to be named'} (contribution ${id}, agreement ${g.agreed || 'none'}, BLAKE3 ${given.blake3.slice(0, 16)})\``);
  L.push(`4. Once it has landed: \`just intake --accept ${path.relative(ROOT, intakeDir).replace(/\\/g, '/')} --commits <sha>\` logs it in data/contributions.json.`);
  return L.join('\n') + '\n';
}

// ── Taking it in ────────────────────────────────────────────────────────────

/** Unpack `file` for review under `intakeRoot`; returns what was done. Writes nothing outside it. */
function intake(file, { notePath = null, intakeRoot = INTAKE_DIR } = {}) {
  const bytes = fs.readFileSync(file);
  const given = readGiven(file, bytes, notePath);
  const g = (given.note && given.note.given) || {};
  const baseId = `${dayOf(given.note && given.note.sent_ms)}-${slug(g.title || path.basename(file).replace(/\.[^.]+$/, ''))}`;
  let id = baseId;
  for (let n = 2; fs.existsSync(path.join(intakeRoot, id)); n++) id = `${baseId}-${n}`;
  const dir = path.join(intakeRoot, id);
  let listing;
  try {
    listing = entriesOf(bytes, path.basename(file));
  } catch (e) {
    listing = { kind: 'unreadable archive', entries: [], refused: [{ name: path.basename(file), why: e.message }] };
  }
  const planned = plan(listing);
  fs.mkdirSync(path.join(dir, 'original'), { recursive: true });
  fs.copyFileSync(file, path.join(dir, 'original', path.basename(file)));
  if (given.found) fs.copyFileSync(given.path, path.join(dir, 'original', path.basename(given.path)));
  const written = [];
  if (!planned.stop) {
    const into = path.join(dir, 'unpacked');
    for (const f of planned.files) {
      const target = path.join(into, ...f.rel.split('/'));
      // Belt and braces: the planned path must still resolve inside the folder.
      if (!path.resolve(target).startsWith(path.resolve(into) + path.sep)) throw new Error(`${f.rel} would land outside the intake folder`);
      try {
        f.bytes = f.read();
      } catch (e) {
        planned.refused.push({ name: f.rel, why: e.message });
        continue;
      }
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, f.bytes, { flag: 'wx' });
      written.push(f);
    }
  }
  const found = survey(written);
  planned.files = written;
  fs.writeFileSync(path.join(dir, 'INTAKE.md'), report({ id, file, size: bytes.length, given, listing, planned, found, intakeDir: dir }));
  const record = {
    id,
    file: path.basename(file),
    size: bytes.length,
    blake3: given.blake3,
    verified: given.verified,
    problems: given.problems,
    given: given.note && given.note.given,
    from: given.note && given.note.from,
    sent_ms: given.note && given.note.sent_ms,
    received: dayOf(given.note && given.note.sent_ms),
    files: written.length,
    unpacked: !planned.stop,
  };
  fs.writeFileSync(path.join(dir, 'intake.json'), JSON.stringify(record, null, 2) + '\n');
  return { id, dir, record, planned, found };
}

// ── Logging it ──────────────────────────────────────────────────────────────

function readLog(logPath) {
  return JSON.parse(fs.readFileSync(logPath, 'utf8'));
}

function writeLog(logPath, log) {
  fs.writeFileSync(logPath, JSON.stringify(log, null, 2) + '\n');
}

/** Log an intake folder's gift as taken in. Throws, with the words to show, when it may not be. */
function accept(intakeDir, { commits, release = '', logPath = LOG_PATH, takenIn = today() }) {
  const rec = JSON.parse(fs.readFileSync(path.join(intakeDir, 'intake.json'), 'utf8'));
  if (!rec.verified) throw new Error(`not logged: ${rec.problems.join('; ')}. Ask them to give it again from the app (Donate page, "Give something you made").`);
  if (!commits.length) throw new Error('not logged: name the commits it landed in (--commits <sha>[,<sha>])');
  return addEntry(logPath, {
    id: rec.id,
    title: rec.given.title,
    name: rec.given.name || '',
    via: 'app',
    agreed: rec.given.agreed,
    blake3: rec.blake3,
    received: rec.received,
    taken_in: takenIn,
    landed_in: commits,
    release,
  });
}

/** Log work sent through GitHub (a pull request, under its inbound=outbound licence). */
function acceptPr({ title, name = '', commits, release = '', logPath = LOG_PATH, takenIn = today() }) {
  if (!title || !String(title).trim()) throw new Error('not logged: give it a --title');
  if (!commits.length) throw new Error('not logged: name the commits it landed in (--commits <sha>[,<sha>])');
  return addEntry(logPath, { id: `${takenIn}-${slug(title)}`, title: String(title).trim(), name: String(name).trim(), via: 'github', agreed: 'inbound=outbound', blake3: '', received: takenIn, taken_in: takenIn, landed_in: commits, release });
}

function addEntry(logPath, entry) {
  const log = readLog(logPath);
  log.contributions = log.contributions || [];
  if (log.contributions.some((c) => c.id === entry.id)) throw new Error(`not logged: ${entry.id} is already in the log`);
  log.contributions.push(entry);
  writeLog(logPath, log);
  return entry;
}

// ── Command line ────────────────────────────────────────────────────────────

function arg(argv, name) {
  const i = argv.indexOf(name);
  return i >= 0 ? argv[i + 1] : undefined;
}

function main(argv) {
  const commits = (arg(argv, '--commits') || '').split(',').map((s) => s.trim()).filter(Boolean);
  const release = arg(argv, '--release') || '';
  if (argv.includes('--accept-pr')) {
    const e = acceptPr({ title: arg(argv, '--title'), name: arg(argv, '--name') || '', commits, release });
    console.log(`Logged ${e.id} in data/contributions.json. Stage it with your commit: just mine data/contributions.json`);
    return 0;
  }
  if (argv.includes('--accept')) {
    const dir = path.resolve(arg(argv, '--accept') || '');
    const e = accept(dir, { commits, release });
    console.log(`Logged ${e.id} in data/contributions.json (name shown: ${e.name || 'not named'}). Stage it: just mine data/contributions.json`);
    return 0;
  }
  const file = argv.find((a) => !a.startsWith('--') && a !== arg(argv, '--note'));
  if (!file) {
    console.error('usage: just intake <file> [--note <file.given.json>]\n       just intake --accept <.intake/folder> --commits <sha>[,<sha>] [--release vX]\n       just intake --accept-pr --title "..." [--name "..."] --commits <sha> [--release vX]');
    return 2;
  }
  const { dir, record, planned, found } = intake(path.resolve(file), { notePath: arg(argv, '--note') ? path.resolve(arg(argv, '--note')) : null });
  const rel = path.relative(ROOT, dir).replace(/\\/g, '/');
  console.log(`Taken in for review: ${rel}/ (report: ${rel}/INTAKE.md)`);
  console.log(record.verified ? `It checks: "${record.given.title}", name shown ${record.given.name || 'not named'}, agreement ${record.given.agreed}.` : `NOT CHECKED: ${record.problems.join('; ')}`);
  console.log(planned.stop ? `Not unpacked: ${planned.stop}` : `${record.files} files unpacked. Nothing was run.`);
  const look = found.binaries.length + found.scripts.length + found.hooks.length + found.secrets.length;
  if (look) console.log(`Look first: ${found.binaries.length} binaries, ${found.scripts.length + found.hooks.length} scripts or build hooks, ${found.secrets.length} possible secrets (INTAKE.md lists them).`);
  return 0;
}

module.exports = { safeEntryPath, kindOf, readZip, readTar, entriesOf, plan, survey, readGiven, intake, accept, acceptPr, blake3Hex, CAPS };

if (require.main === module) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (e) {
    console.error(e.message);
    process.exitCode = 1;
  }
}
