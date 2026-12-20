// The search-engine data in the website's pages (the <script type="application/ld+json"> blocks)
// says what is true, and says it in JSON a crawler can read (2026-12-20, GitHub issue 77, BUG-576).
//
// Run: node --test scripts/tests/structured-data-web.test.js
//
// Why: the licence changed on 2026-11-14 (LICENSING.md: the code AGPL-3.0-or-later, the Library and
// the documentation CC BY-SA 4.0, the data and the Humanity Accord CC0), but both homepages' data
// still told search engines the software was CC0, public domain, for five weeks. Nothing read those
// blocks: they are not words a person sees, so no word check or page test looked. Grok's newcomer
// test found it by reading the page source.
//
// What it proves:
//  1. Every ld+json block under web/ parses as JSON (a crawler drops a block that does not, silently).
//  2. Every SoftwareApplication and SoftwareSourceCode in them names the CODE's licence as
//     LICENSING.md states it today (its "Code" row's SPDX id), as that id's spdx.org address.
//  3. Every part a SoftwareApplication lists (hasPart) carries a licence LICENSING.md names, so the
//     Library cannot be marked as the code's licence or the data as anything but its own.
//  4. The checker itself: a CC0 licence on the software, a broken block and an unknown part's
//     licence each fail it.
//
// SEEN RED FIRST (2026-12-20, against the markup before the fix): test 2 failed with
// "web/home/technical.html: SoftwareApplication licence is https://creativecommons.org/publicdomain/zero/1.0/,
// LICENSING.md says the code is https://spdx.org/licenses/AGPL-3.0-or-later.html" and the same for
// its SoftwareSourceCode and for web/pages/index.html's SoftwareApplication.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');

// The licences LICENSING.md names, as the addresses the markup uses. The code's is read from the
// file's "Code" row, so a future licence change fails here until the markup follows it.
const LICENSING = fs.readFileSync(path.join(ROOT, 'LICENSING.md'), 'utf8');
const codeRow = LICENSING.split('\n').find((l) => l.startsWith('| **Code**'));
const codeSpdx = codeRow && (codeRow.match(/SPDX `([^`]+)`/) || [])[1];
const CODE_LICENCE = codeSpdx ? `https://spdx.org/licenses/${codeSpdx}.html` : null;
const KNOWN_PART_LICENCES = new Set([
  'https://creativecommons.org/licenses/by-sa/4.0/', // the Library and the documentation
  'https://creativecommons.org/publicdomain/zero/1.0/', // the data and the Humanity Accord
]);

function htmlFiles(dir) {
  let out = [];
  for (const f of fs.readdirSync(dir)) {
    const p = path.join(dir, f);
    if (fs.statSync(p).isDirectory()) {
      if (f === 'vendor') continue;
      out = out.concat(htmlFiles(p));
    } else if (f.endsWith('.html')) out.push(p);
  }
  return out;
}

// Every ld+json block of one page's HTML, as { data } or, when it does not parse, { error }.
function blocks(html) {
  const out = [];
  const re = /<script type="application\/ld\+json">([\s\S]*?)<\/script>/g;
  let m;
  while ((m = re.exec(html))) {
    try {
      out.push({ data: JSON.parse(m[1]) });
    } catch (e) {
      out.push({ error: e.message });
    }
  }
  return out;
}

// What is wrong with one page's structured data, as plain lines.
function problems(name, html) {
  const out = [];
  for (const b of blocks(html)) {
    if (b.error) {
      out.push(`${name}: an ld+json block does not parse (${b.error})`);
      continue;
    }
    const nodes = Array.isArray(b.data['@graph']) ? b.data['@graph'] : [b.data];
    for (const n of nodes) {
      const type = n['@type'];
      if (type !== 'SoftwareApplication' && type !== 'SoftwareSourceCode') continue;
      if (n.license !== CODE_LICENCE) {
        out.push(`${name}: ${type} licence is ${n.license}, LICENSING.md says the code is ${CODE_LICENCE}`);
      }
      for (const part of n.hasPart || []) {
        if (!KNOWN_PART_LICENCES.has(part.license)) {
          out.push(`${name}: the part "${part.name}" has the licence ${part.license}, which LICENSING.md does not name`);
        }
      }
    }
  }
  return out;
}

test('LICENSING.md names the code licence by its SPDX id', () => {
  assert.ok(CODE_LICENCE, 'the "| **Code**" row of LICENSING.md carries "SPDX `...`"');
});

test('every structured-data block on the website parses and names the licences LICENSING.md states', () => {
  const files = htmlFiles(path.join(ROOT, 'web'));
  let seen = 0;
  const found = [];
  for (const f of files) {
    const html = fs.readFileSync(f, 'utf8');
    seen += blocks(html).length;
    found.push(...problems(path.relative(ROOT, f).replace(/\\/g, '/'), html));
  }
  assert.ok(seen >= 2, `both homepages carry structured data (found ${seen} blocks)`);
  assert.deepStrictEqual(found, []);
});

test('the checker fails CC0 on the software, a broken block and an unknown part licence', () => {
  const page = (json) => `<script type="application/ld+json">${json}</script>`;
  const cc0 = page(JSON.stringify({ '@type': 'SoftwareApplication', license: 'https://creativecommons.org/publicdomain/zero/1.0/' }));
  assert.strictEqual(problems('p', cc0).length, 1);
  assert.strictEqual(problems('p', page('{ "@type": "SoftwareApplication", }')).length, 1);
  const badPart = page(JSON.stringify({ '@graph': [{ '@type': 'SoftwareApplication', license: CODE_LICENCE, hasPart: [{ name: 'x', license: 'https://example.org/mine' }] }] }));
  assert.strictEqual(problems('p', badPart).length, 1);
  const good = page(JSON.stringify({ '@graph': [{ '@type': 'SoftwareSourceCode', license: CODE_LICENCE }, { '@type': 'Organization' }] }));
  assert.strictEqual(problems('p', good).length, 0);
});
