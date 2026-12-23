/**
 * Donate page logic. Mirrors the desktop app's Donate page
 * (src/gui/pages/donate.rs) and reads the same data files, which
 * tests/page_parity_lint.rs checks on both sides:
 *
 *   /data/donate/routes.json     the ways to give, shown first, in file order:
 *                                today the maintainer on Patreon, each with one
 *                                plain sentence saying where the money goes and
 *                                whether it is tax-deductible
 *   /data/donate/methods.json    more direct links to the maintainer
 *   /data/donate/charities.json  charities the maintainer endorses
 *   /data/donate/faq.json        the FAQ
 *
 * plus the Money part (the books this server's owner publishes, /shared/money-view.js) and the connected server's funding block from /api/server-info (its goal
 * and any addresses it lists). Entries with no link or address are not shown,
 * the same as native: a "coming soon" card is a dead end for someone trying to
 * give. There is no "raised so far" figure, because nothing tracks one; the
 * goal is shown on its own, as native does.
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

  /** Format USD amount with commas */
  function fmtUSD(n) {
    return i18n.t('donate.goal_usd', { amount: Math.round(n).toLocaleString('en-US') });
  }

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

  /** What every card starts with (donate.rs paint_icon): the service's circle, its name, and a line under it. */
  function headOf(abbrev, color, name, line, lineClass) {
    var head = el('div', 'donate-head');
    var icon = el('span', 'donate-icon', abbrev);
    icon.setAttribute('aria-hidden', 'true');
    icon.style.backgroundColor = color;
    head.appendChild(icon);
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

  /** Fetch one data file and return the named array (empty on any failure). */
  async function loadList(path, key) {
    try {
      var resp = await fetch(path, { cache: 'no-cache' });
      // In the person's language, where there is a translation (docs/design/words-i18n.md, section 10).
      var json = await i18n.texts(path.replace('/data/', ''), await resp.json());
      return (json && Array.isArray(json[key])) ? json[key] : [];
    } catch (e) {
      return [];
    }
  }

  /** Compare links loosely: case, a trailing slash and http/https do not make two different links. */
  function sameLink(a, b) {
    function norm(u) { return String(u || '').trim().toLowerCase().replace(/^https?:\/\//, '').replace(/\/+$/, ''); }
    return norm(a) !== '' && norm(a) === norm(b);
  }

  // ── Ways to give (data/donate/routes.json) ──

  function renderRoutes(routes) {
    var section = document.getElementById('routes-section');
    var grid = document.getElementById('routes-grid');
    grid.replaceChildren();
    routes.forEach(function (r) {
      if (!r || !String(r.name || '').trim() || !String(r.url || '').trim()) return;
      var card = el('div', 'hos-card donate-card');
      card.appendChild(headOf(r.abbrev || networkAbbrev(r.name), r.color || networkColor(r.name), r.name, r.kind, 'donate-kind'));
      card.appendChild(el('span', 'hos-badge sm ' + (r.tax_deductible ? 'success' : 'no'), i18n.t(r.tax_deductible ? 'donate.tax_deductible' : 'donate.not_tax_deductible')));
      if (r.about) card.appendChild(el('p', 'donate-about', r.about));
      card.appendChild(el('p', '', r.goes_to || ''));
      if (r.note) card.appendChild(el('p', 'donate-small', r.note));
      var act = el('div', 'donate-do');
      act.appendChild(openLink(r.url, r.button || i18n.t('donate.open'), 'donate.route_open_hint'));
      act.appendChild(el('span', 'donate-url small', r.url));
      card.appendChild(act);
      grid.appendChild(card);
    });
    section.hidden = !grid.children.length;
  }

  // ── More direct links + the server's addresses ──

  function renderAddressCards(addresses) {
    var grid = document.getElementById('source-grid');
    grid.replaceChildren();
    addresses.forEach(function (entry) {
      var card = el('div', 'hos-card donate-card');
      var head = headOf(entry.abbrev || networkAbbrev(entry.network), entry.color || networkColor(entry.network), entry.network, entry.label, 'donate-about');
      var act = el('div', 'donate-do');
      if (entry.type === 'url') {
        act.appendChild(el('span', 'donate-url', entry.value));
        act.appendChild(openLink(entry.value, i18n.t('donate.open'), 'donate.link_open_hint'));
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

  /**
   * The server's goal, shown as an amount and its label with no progress bar,
   * the same as native. Until 2026-10-04 this page drew "$0 raised" against the
   * goal, and $0 beside every source, because the only thing it could total was
   * crypto balances and no address is configured; native had already dropped
   * that figure as made up.
   */
  function renderGoal(funding) {
    var section = document.getElementById('goal-section');
    var goal = funding && Number(funding.goal_usd);
    section.hidden = !goal || goal <= 0;
    if (section.hidden) return false;
    document.getElementById('goal-amount').textContent = fmtUSD(goal);
    document.getElementById('goal-label').textContent = funding.goal_label || '';
    return true;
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

  async function renderMoney() {
    var section = document.getElementById('money');
    try {
      var answer = await (await import('/shared/books-desk.js')).askServer();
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

  /** /money (money-app.js) opens the page at the Money part, and /money#Sample%20Hosting at that bar. */
  function goToMoney(money) {
    var at = /^#money(?::(.+))?$/.exec(location.hash);
    if (!at || !money) return;
    var name = '';
    try { name = decodeURIComponent(at[1] || ''); } catch (e) { /* not a name: the part itself */ }
    if (!money.open(money.page, name)) document.getElementById('money').scrollIntoView({ block: 'start' });
  }

  // ── Init ──

  async function init() {
    var funding = null;
    try {
      var resp = await fetch('/api/server-info');
      var info = await resp.json();
      funding = (info && info.funding) ? info.funding : null;
    } catch (e) { /* offline or no relay: the data files below still render */ }

    var routes = await loadList('/data/donate/routes.json', 'routes');
    renderRoutes(routes);

    // More direct links first (data/donate/methods.json), then the server's
    // addresses, de-duped by network name and by link, and never repeating a
    // route that already has its own card above. Native's build_donation_sources
    // applies the same three rules.
    var entries = [];
    var seenNetwork = {};
    function add(e) {
      if (!e || !e.network || !String(e.value || '').trim()) return;
      if (seenNetwork[e.network.toLowerCase()]) return;
      if (routes.some(function (r) { return sameLink(r.url, e.value); })) return;
      if (entries.some(function (x) { return sameLink(x.value, e.value); })) return;
      seenNetwork[e.network.toLowerCase()] = true;
      entries.push(e);
    }
    (await loadList('/data/donate/methods.json', 'methods')).forEach(add);
    if (funding && Array.isArray(funding.addresses)) funding.addresses.forEach(add);
    renderAddressCards(entries);
    var hasGoal = renderGoal(funding);
    document.getElementById('direct-section').hidden = !(entries.length || hasGoal);

    renderCharities(await loadList('/data/donate/charities.json', 'charities'));
    renderFaq(await loadList('/data/donate/faq.json', 'entries'));
  }

  // The Money part does not wait for the lists above it, but a link to it does: they push it down.
  Promise.all([renderMoney(), init()]).then(function (both) {
    goToMoney(both[0]);
    addEventListener('hashchange', function () { goToMoney(both[0]); });
  });
})();
