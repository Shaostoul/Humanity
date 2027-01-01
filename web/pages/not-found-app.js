/*
 * The page shown for an address that is not here (web/pages/404.html): it works out which page was meant
 * (2026-12-28, the operator: "a wildcard redirect webpage? Like one that pops up if a page was misspelled and
 * possibly offer correct alternatives?").
 *
 *  - The same page but for capitals, a slash at the end, ".html" or "/pages/" in front: it goes there at once,
 *    before anything is drawn, with the address's ?part and #part.
 *  - A likely typing mistake: "Did you mean Donate?", with up to two more. It never goes there by itself,
 *    since a wrong guess would confuse people.
 *  - Nothing close: the page as it is.
 *
 * The address is a stranger's text. It is only ever shown as text, cut short, and every link and jump is one of
 * our own addresses, from web/shared/site-pages.js (written by scripts/gen-page-meta.js, never a list of its
 * own), so nobody can use this page to send people elsewhere. Nothing about the address is sent or stored.
 */
(function (root) {
  'use strict';

  const inNode = typeof module === 'object' && module && module.exports;
  const PAGES = inNode ? require('../shared/site-pages.js') : root.HOS_SITE_PAGES;
  const Text = inNode ? require('../shared/text-find.js') : root.HosTextFind;

  const MOST = 3; // suggestions
  const READ = 64; // the most letters of an address that are compared
  const SHOWN = 60; // the most letters of an address that are shown

  function decoded(path) {
    try { return decodeURIComponent(path); } catch (e) { return path; }
  }

  /** An address without what is put round a page's name: slashes, "pages/", ".html" and capitals. */
  function bare(path) {
    return decoded(String(path)).toLowerCase()
      .replace(/^[/\\]+/, '').replace(/[/\\]+$/, '').replace(/^pages\//, '').replace(/\.html?$/, '').replace(/^index$/, '');
  }

  /** Where to go at once, or null: the same page written another way. Never the address we are at (that would go round for ever). */
  function sameButFor(loc) {
    const asked = bare(loc.pathname);
    const page = PAGES.find((p) => bare(p.path) === asked);
    return page && page.path !== loc.pathname ? page.path + loc.search + loc.hash : null;
  }

  /** Only the letters and digits, without capitals and accents: "Cómo-hacer" and "comohacer" are the same. */
  function letters(s) {
    return Array.from(Text.fold(s, true).text.replace(/[^\p{L}\p{M}\p{N}]+/gu, '')).slice(0, READ);
  }

  /** How many letters are missing, extra, wrong, or swapped with their neighbour. */
  function mistakes(a, b) {
    let before = [], last = Array.from({ length: b.length + 1 }, (_, j) => j);
    for (let i = 1; i <= a.length; i++) {
      const row = [i];
      for (let j = 1; j <= b.length; j++) {
        const same = a[i - 1] === b[j - 1] ? 0 : 1;
        row[j] = Math.min(last[j] + 1, row[j - 1] + 1, last[j - 1] + same);
        if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) row[j] = Math.min(row[j], before[j - 2] + 1);
      }
      before = last;
      last = row;
    }
    return last[b.length];
  }

  /** How many mistakes still make it a likely typing mistake, by the length of the shorter word. */
  function allowed(n) { return n < 3 ? 0 : n < 6 ? 1 : n < 9 ? 2 : 3; }

  /** The pages an address is close to, the closest first. `nameOf(page)` is the page's name in the reader's language. */
  function near(pathname, nameOf) {
    const asked = bare(pathname);
    // The whole address, and its first part alone: /libary/soap is close to the Library.
    const words = [letters(asked), letters(asked.split('/')[0])];
    // No letters in it: nothing to be near to (the front page's own address has none either).
    if (!words[0].length) return [];
    const found = [];
    for (const page of PAGES) {
      if (!page.name) continue;
      let least = Infinity, start = false;
      for (const form of [letters(page.path), letters(nameOf(page))]) {
        for (const word of words) {
          const n = mistakes(word, form);
          if (n > allowed(Math.min(word.length, form.length)) || n > least) continue;
          start = (n === least && start) || word[0] === form[0];
          least = n;
        }
      }
      if (least < Infinity) found.push({ page, least, start });
    }
    found.sort((a, b) => a.least - b.least || b.start - a.start);
    return found.filter((f) => f.least <= found[0].least + 1).slice(0, MOST).map((f) => f.page);
  }

  /** The address as it is shown: no spaces or hidden letters (nobody can write a sentence into the page with it), and cut short. */
  function shown(pathname) {
    const all = Array.from(decoded(pathname).replace(/[\s\p{C}\p{Z}]+/gu, '%20'));
    return all.length > SHOWN ? all.slice(0, SHOWN).join('') + '…' : all.join('');
  }

  if (inNode) {
    module.exports = { sameButFor, near, shown, mistakes };
    return;
  }

  const to = sameButFor(root.location);
  const doc = root.document;
  if (to) {
    doc.documentElement.style.visibility = 'hidden'; // "This page is not here" does not flash by on the way
    root.location.replace(to);
    return;
  }

  function draw() {
    const t = root.i18n.t;
    const pages = near(root.location.pathname, (p) => t(p.name));
    const box = doc.getElementById('nf-near');
    box.textContent = '';
    pages.forEach((page, i) => {
      const a = doc.createElement('a');
      a.className = 'hos-button ' + (i ? 'secondary' : 'primary nf-best');
      a.href = page.path;
      a.dataset.tipDesc = t(page.about);
      const icon = doc.createElement('span');
      icon.setAttribute('aria-hidden', 'true');
      if (page.icon && root.hosIcon) icon.innerHTML = hosIcon(page.icon, i ? 18 : 24);
      const name = doc.createElement('span');
      name.textContent = i ? t(page.name) : t('not_found.did_you_mean', { name: t(page.name) });
      a.append(icon, name);
      box.append(a);
      if (!i && pages.length > 1) {
        const br = doc.createElement('span');
        br.className = 'nf-break';
        box.append(br);
      }
    });
    box.hidden = !pages.length;
    // One button stands out: the guess where there is one, the front door where there is none.
    const door = doc.getElementById('nf-door');
    door.classList.toggle('primary', !pages.length);
    door.classList.toggle('secondary', !!pages.length);
    const asked = doc.getElementById('nf-asked');
    asked.textContent = t('not_found.asked', { address: shown(root.location.pathname) });
    asked.hidden = false;
  }
  // The reader's language may arrive before the page is there, or after.
  doc.addEventListener('DOMContentLoaded', () => {
    draw();
    root.addEventListener('languagechange', draw);
  });
})(typeof window !== 'undefined' ? window : globalThis);
