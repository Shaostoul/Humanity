/**
 * The Donate page (/donate), as the desktop app draws it (src/gui/pages/donate.rs). Both read the
 * same four files (tests/page_parity_lint.rs):
 *   /data/donate/methods.json        the ways to give money, side by side in the file's order
 *   /data/donate/page.json           what a life needs, as pictures, and the ways to help without money
 *   /data/donate/charities.json      independent charities the maintainer stands behind
 *   /data/donate/faq.json            the questions
 * what giving goes to, by the month and by the wish (/pages/donate-giving.js), the books this server's
 * owner publishes (the Money part, /shared/money-view.js), and the connected server's own addresses
 * (/api/server-info).
 * That each way is a tip to the maintainer, and not tax-deductible, is the page's own line
 * (donate.tip_line), said once under them all. An entry with no link or address is not shown.
 */
(function () {
  'use strict';

  // Words come from data/i18n/en.json by key (i18n.t; donate.html loads i18n.js
  // first). Cards built here carry data-i18n-tip and go through i18n.apply, so
  // each link and button gets its plain-language hint.

  // ── Network icon colors for the colored-circle abbreviation display ──
  var networkColors = {
    'github sponsors': '#c678dd',
    'solana (sol)':    '#9945ff',
    'bitcoin (btc)':   '#f7931a',
    'ethereum (eth)':  '#627eea',
    'monero (xmr)':    '#ff6600',
    'litecoin (ltc)':  '#bfbbbb',
    'polygon (matic)': '#8247e5',
    'avalanche (avax)':'#e84142',
    'cardano (ada)':   '#0033ad',
    'dogecoin (doge)': '#c2a633'
  };

  /** Extract a short abbreviation from network name, e.g. "Solana (SOL)" -> "SOL" */
  function networkAbbrev(name) {
    var match = name.match(/\(([^)]+)\)/);
    if (match) return match[1];
    // Fallback: first 3 chars uppercase
    return name.replace(/[^a-zA-Z]/g, '').substring(0, 3).toUpperCase();
  }

  /** Get icon color for a network name (case-insensitive lookup, fallback to accent) */
  function networkColor(name) {
    return networkColors[name.toLowerCase()] || '#4a9';
  }

  // ── Helpers ──

  /** An element with its words. */
  function el(tag, cls, words) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words !== undefined) e.textContent = words;
    return e;
  }

  /** Copy an address; the button says so for two seconds, then says Copy again. */
  function copyAddress(addr, button) {
    var done = function () {
      button.textContent = i18n.t('donate.copied');
      setTimeout(function () { button.textContent = i18n.t('donate.copy'); }, 2000);
    };
    navigator.clipboard.writeText(addr).then(done).catch(function () {
      var ta = document.createElement('textarea'); // hint-exempt: an off-screen box used only to copy the address, never seen
      ta.value = addr;
      ta.style.position = 'fixed';
      ta.style.left = '-9999px';
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      document.body.removeChild(ta);
      done();
    });
  }

  /** The QR code of `text`, or nothing when it cannot be drawn (its library's own SVG). */
  function qrOf(text) {
    var box = el('div', 'donate-qr');
    if (typeof qrcode === 'undefined') return box;
    try {
      var qr = qrcode(0, 'M');
      qr.addData(text);
      qr.make();
      box.insertAdjacentHTML('beforeend', qr.createSvgTag(3, 2));
    } catch (e) { /* too long for a code: the address is still there to copy */ }
    return box;
  }

  /** donate.rs paint_icon: a circle in the service's own colour, its letters white. */
  function iconOf(abbrev, color) {
    var icon = el('span', 'donate-icon', abbrev);
    icon.setAttribute('aria-hidden', 'true');
    icon.style.backgroundColor = color;
    return icon;
  }

  /** What an address's card starts with: the circle, the name, and a line under it. */
  function headOf(abbrev, color, name, line, lineClass) {
    var head = el('div', 'donate-head');
    head.appendChild(iconOf(abbrev, color));
    var words = el('div');
    words.appendChild(el('h3', '', name));
    if (line) words.appendChild(el('div', lineClass, line));
    head.appendChild(words);
    return head;
  }

  /** The orange button that opens `url` in a new tab, with its hint. */
  function openLink(url, words, hint) {
    var a = el('a', 'hos-button primary', words);
    a.href = url;
    a.target = '_blank';
    a.rel = 'noopener';
    i18n.hint(a, hint);
    return a;
  }

  /** Fetch one data file and return its named arrays, in an object (each empty on any failure). */
  async function loadLists(path, keys) {
    var json = null;
    try {
      var resp = await fetch(path, { cache: 'no-cache' });
      // In the person's language, where there is a translation (docs/design/words-i18n.md, section 10).
      json = await i18n.texts(path.replace('/data/', ''), await resp.json());
    } catch (e) { /* the page's own words still stand */ }
    var lists = {};
    keys.forEach(function (key) { lists[key] = (json && Array.isArray(json[key])) ? json[key] : []; });
    return lists;
  }

  /** The one list a file has. */
  async function loadList(path, key) { return (await loadLists(path, [key]))[key]; }

  /** Compare links loosely: case, a trailing slash and http/https do not make two different links. */
  function sameLink(a, b) {
    function norm(u) { return String(u || '').trim().toLowerCase().replace(/^https?:\/\//, '').replace(/\/+$/, ''); }
    return norm(a) !== '' && norm(a) === norm(b);
  }

  /** An icon from /shared/icons.js, in the colour of what it stands in. */
  function addIcon(to, name, size) { to.insertAdjacentHTML('afterbegin', hosIcon(name, size)); }

  // ── Ways to give (data/donate/methods.json) ──

  /** One card: the service's circle, its name, how often, and Give. All are one size (donate.html). */
  function renderWays(ways) {
    var grid = document.getElementById('ways-grid');
    grid.replaceChildren();
    ways.forEach(function (w) {
      var card = el('div', 'hos-card donate-way');
      card.appendChild(iconOf(w.abbrev || networkAbbrev(w.network), w.color || networkColor(w.network)));
      card.appendChild(el('h3', '', w.network));
      if (w.label) card.appendChild(el('p', 'donate-about', w.label));
      var give = openLink(w.value, i18n.t('donate.give'), 'donate.link_open_hint');
      give.setAttribute('aria-label', i18n.t('donate.give_on', { network: w.network })); // four buttons say Give
      card.appendChild(give);
      grid.appendChild(card);
    });
    document.getElementById('ways-section').hidden = !grid.children.length;
  }

  // ── What a life needs, and giving without money (data/donate/page.json) ──

  /** A picture each, its word under it. */
  function renderNeeds(needs) {
    var row = document.getElementById('donate-needs');
    row.replaceChildren.apply(row, needs.map(function (n) {
      var li = el('li');
      li.appendChild(el('span', '', i18n.t(n.name)));
      addIcon(li, n.icon, 32);
      return li;
    }));
  }

  function renderFree(ways) {
    var grid = document.getElementById('free-grid');
    grid.replaceChildren();
    ways.forEach(function (w) {
      if (!w || !w.name || !w.href) return;
      var tile = el('a', 'hos-card clickable');
      tile.href = w.href;
      if (/^https?:/.test(w.href)) { tile.target = '_blank'; tile.rel = 'noopener'; }
      var words = el('span');
      words.appendChild(el('span', 'name', i18n.t(w.name)));
      if (w.line) words.appendChild(el('span', 'sub', i18n.t(w.line)));
      tile.appendChild(words);
      addIcon(tile, w.icon, 28);
      if (w.hint) i18n.hint(tile, w.hint);
      grid.appendChild(tile);
    });
  }

  // ── The server's own addresses ──

  function renderAddressCards(addresses) {
    var grid = document.getElementById('source-grid');
    grid.replaceChildren();
    addresses.forEach(function (entry) {
      var card = el('div', 'hos-card donate-card');
      var head = headOf(entry.abbrev || networkAbbrev(entry.network), entry.color || networkColor(entry.network), entry.network, entry.label, 'donate-about');
      var act = el('div', 'donate-do');
      if (entry.type === 'url') {
        act.appendChild(el('span', 'donate-url', entry.value));
        act.appendChild(openLink(entry.value, i18n.t('donate.give'), 'donate.link_open_hint'));
      } else {
        act.appendChild(el('span', 'donate-url address', entry.value));
        var copy = el('button', 'hos-button secondary', i18n.t('donate.copy'));
        copy.type = 'button';
        i18n.hint(copy, 'donate.copy_address_hint');
        copy.addEventListener('click', function () { copyAddress(entry.value, copy); });
        act.appendChild(copy);
      }
      head.lastChild.appendChild(act);
      if (entry.type === 'address') {
        // A wallet app reads the coin from the code's own word for it.
        var net = entry.network.toLowerCase();
        head.lastChild.appendChild(qrOf((net.includes('bitcoin') ? 'bitcoin:' : net.includes('ethereum') ? 'ethereum:' : '') + entry.value));
      }
      card.appendChild(head);
      grid.appendChild(card);
    });
  }

  // ── Charities the maintainer endorses (data/donate/charities.json) ──
  // Independent nonprofits, not HumanityOS funding. Rendered into their own grid.

  function renderCharities(list) {
    var section = document.getElementById('charities-section');
    var grid = document.getElementById('charities-grid');
    grid.replaceChildren();
    list.forEach(function (c) {
      if (!c || !c.name) return;
      var card = el('div', 'hos-card donate-card');
      card.appendChild(el('h3', '', c.name));
      if (c.mission) card.appendChild(el('p', 'donate-mission', c.mission));
      if (c.note) card.appendChild(el('p', 'donate-small', c.note));
      if (c.url) {
        var act = el('div', 'donate-do');
        act.appendChild(openLink(c.url, i18n.t('donate.donate_button'), 'donate.charity_donate_hint'));
        card.appendChild(act);
      }
      grid.appendChild(card);
    });
    section.hidden = !grid.children.length;
  }

  // ── FAQ (data/donate/faq.json) ──

  function renderFaq(entries) {
    var section = document.getElementById('faq-section');
    var list = document.getElementById('faq-list');
    list.replaceChildren();
    entries.forEach(function (e) {
      if (!e || !e.question) return;
      var item = el('details', 'hos-card hos-fold faq-item');
      var q = el('summary', '', e.question);
      i18n.hint(q, 'donate.faq_question_hint');
      item.appendChild(q);
      item.appendChild(el('div', 'faq-a', e.answer || ''));
      list.appendChild(item);
    });
    section.hidden = !list.children.length;
  }

  // ── The Money part (2026-12-22, docs/design/money-page.md) ──
  // The books this server's owner publishes, asked for and checked in this browser
  // (/shared/books-desk.js) and drawn as the desktop app draws them (/shared/money-view.js; the
  // app's src/gui/pages/money.rs). A server that publishes none shows no part and no way down to it.

  /** What the server answered about its books; nothing when it cannot be asked. */
  async function askBooks() {
    try {
      return await (await import('/shared/books-desk.js')).askServer();
    } catch (e) {
      console.warn('[donate] the books could not be asked for', e);
      return null;
    }
  }

  async function renderMoney(asking) {
    var section = document.getElementById('money');
    try {
      var answer = await asking;
      if (!answer || answer.state === 'nothing') return null;
      if (answer.state === 'refused') {
        section.replaceChildren(el('div', 'hos-card', i18n.t('books.page_refused')));
        section.hidden = false;
        return { page: null, open: function () { return false; } };
      }
      if (!answer.published.books.books.length) return null;
      var money = await import('/shared/money-view.js');
      var page = money.draw(section, answer.published, money.today(), money.newView());
      section.hidden = false;
      document.getElementById('money-jump').hidden = false;
      return { page: page, open: money.openBar };
    } catch (e) {
      console.warn('[donate] the money part could not be drawn', e);
      return null;
    }
  }

  // ── What giving goes to ──

  async function renderGiving(asking) {
    try {
      var books = asking.then(function (a) { return a && a.published ? a.published.books : null; });
      var today = (await import('/shared/money-view.js')).today();
      await (await import('/pages/donate-giving.js')).draw(books, today);
    } catch (e) {
      console.warn('[donate] what giving goes to could not be drawn', e);
    }
  }

  /** /money (money-app.js) opens the page at the Money part, and /money#Sample%20Hosting at that bar. */
  function goToMoney(money) {
    var at = /^#money(?::(.+))?$/.exec(location.hash);
    if (!at || !money) return;
    var name = '';
    try { name = decodeURIComponent(at[1] || ''); } catch (e) { /* not a name: the part itself */ }
    if (!money.open(money.page, name)) document.getElementById('money').scrollIntoView({ block: 'start' });
  }

  /** /donate#dream-pc opened that wish (donate-giving.js); what was drawn above it since may have pushed it down. */
  function goToWish() {
    var under = document.getElementById('giving-parts');
    if (location.hash && !under.hidden) under.firstElementChild.scrollIntoView({ block: 'start', behavior: 'instant' });
  }

  // ── Init ──

  async function init() {
    // The ways to give money, then the server's addresses: each service once, by its name and by its link.
    // Native's build_tip_sources applies the same rules.
    var seen = {}, links = [];
    function fresh(e) {
      if (!e || !e.network || !String(e.value || '').trim()) return false;
      if (seen[e.network.toLowerCase()] || links.some(function (l) { return sameLink(l, e.value); })) return false;
      seen[e.network.toLowerCase()] = true;
      links.push(e.value);
      return true;
    }
    var page = loadLists('/data/donate/page.json', ['needs', 'without_money']); // both files at once
    renderWays((await loadList('/data/donate/methods.json', 'methods')).filter(fresh));
    page = await page;
    renderNeeds(page.needs);
    renderFree(page.without_money);

    var funding = null;
    try {
      var resp = await fetch('/api/server-info');
      var info = await resp.json();
      funding = (info && info.funding) ? info.funding : null;
    } catch (e) { /* offline or no relay: the data files below still render */ }

    var addresses = (funding && Array.isArray(funding.addresses) ? funding.addresses : []).filter(fresh);
    renderAddressCards(addresses);
    document.getElementById('direct-section').hidden = !addresses.length;

    renderCharities(await loadList('/data/donate/charities.json', 'charities'));
    renderFaq(await loadList('/data/donate/faq.json', 'entries'));
  }

  // The Money part does not wait for the lists above it, but a link to it does: they push it down.
  var asking = askBooks();
  Promise.all([renderMoney(asking), init(), renderGiving(asking)]).then(function (all) {
    goToMoney(all[0]);
    goToWish();
    addEventListener('hashchange', function () { goToMoney(all[0]); });
  });
})();
