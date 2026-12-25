/*
 * Who runs this server (2026-11-30), for the website's privacy page and rules page.
 *
 * Reads GET /api/server-operator (src/relay/server_operator.rs): what the server's owner said about
 * who runs it (who is responsible, one address for privacy questions and legal notices, the
 * country, the regulators people may complain to) and this server's own numbers behind "how long
 * it is kept". Draws:
 *  - #server-operator (the privacy page): the notice the Philippines' Data Privacy Act, Section
 *    16(b), asks for, as it applies to this software, item by item, in the same keys and order as
 *    the desktop app's Server Settings > Who runs this server
 *    (src/gui/pages/server_settings/operator.rs `ITEMS`): who runs it, what is kept, why, how, who
 *    sees it, what a machine decides, how long, the person's rights and where to complain, what a
 *    court order can reach, and each picked regulator's notes;
 *  - #server-operator-notices (the rules page): where legal notices go.
 * A server whose owner said nothing says so in words ("This server's operator has not said who
 * they are yet"), never a blank. Everything the owner typed goes in with textContent only; a link
 * is made only to a regulator's https:// home page from the built-in data file, and a mailto: only
 * for an address that is plainly an email address.
 *
 * Needs /shared/i18n-en.js and /shared/i18n.js loaded first (the words are by key).
 */
(function () {
  'use strict';

  var ROUTE = '/api/server-operator';

  /** The notice's plain items, in the desktop app's order: a title key and its words' key. */
  var ITEMS = [
    ['server_operator.item_what_title', 'server_operator.item_what'],
    ['server_operator.item_why_title', 'server_operator.item_why'],
    ['server_operator.item_how_title', 'server_operator.item_how'],
    ['server_operator.item_who_title', 'server_operator.item_who'],
    ['server_operator.item_machine_title', 'server_operator.item_machine']
  ];

  function t(key, vars) {
    return window.i18n && window.i18n.t ? window.i18n.t(key, vars) : key;
  }

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined && text !== null) e.textContent = String(text);
    return e;
  }

  /** The route's answer, or a rejection whose message is the words to show. */
  function load() {
    return fetch(ROUTE, { cache: 'no-cache' }).then(function (r) {
      if (r.status === 404) throw new Error(t('server_operator.old_server'));
      if (!r.ok) throw new Error(t('server_operator.no_answer'));
      return r.json();
    }, function () { throw new Error(t('server_operator.no_answer')); });
  }

  function operatorOf(data) {
    var op = (data && data.operator) || {};
    return {
      responsible: String(op.responsible || ''),
      contact: String(op.contact || ''),
      country: String(op.country || ''),
      regulators: Array.isArray(op.regulators) ? op.regulators : [],
      updated: String(op.updated || '')
    };
  }

  function isEmpty(op) {
    return !op.responsible && !op.contact && !op.country && op.regulators.length === 0;
  }

  function isSaid(op) {
    return !!(op.responsible.trim() && op.contact.trim());
  }

  /** "How long it is kept", in this server's numbers (the desktop's `long_lines`). */
  function longLines(keeps) {
    var k = keeps || {};
    var out = [t('server_operator.long_private', { days: k.private_message_days })];
    if (Number.isInteger(k.room_message_minutes)) {
      out.push(k.room_message_minutes > 0
        ? t('server_operator.long_rooms_for', { time: window.HosKeepTime.words(k.room_message_minutes) })
        : t('server_operator.long_rooms_kept'));
    }
    out.push(t('server_operator.long_logs'));
    out.push(t('server_operator.long_erased', { days: k.erased_account_days }));
    out.push(t('server_operator.long_reports', { days: k.report_days_after_decision }));
    out.push(t('server_operator.long_backups'));
    return out;
  }

  /** The contact address: a mailto: link when it is plainly an email address, else text. */
  function contactNode(contact) {
    if (/^[^\s@<>"']+@[^\s@<>"']+\.[^\s@<>"']+$/.test(contact)) {
      var a = el('a', 'pp-op-contact', contact);
      a.href = 'mailto:' + contact;
      a.setAttribute('data-tip-desc', t('server_operator.contact_link_hint'));
      return a;
    }
    return el('span', 'pp-op-contact', contact);
  }

  /** One regulator, its name and country opening where it takes complaints (its `web`). */
  function regulatorNode(r) {
    var words = t('server_operator.regulator_line', { name: r.name, country: r.country });
    if (typeof r.web === 'string' && r.web.indexOf('https://') === 0) {
      var a = el('a', 'pp-op-reg', words);
      a.href = r.web;
      a.target = '_blank';
      a.rel = 'noopener';
      a.setAttribute('data-tip-desc', t('server_operator.regulator_link_hint'));
      return a;
    }
    return el('span', 'pp-op-reg', words);
  }

  function regulatorList(regs) {
    var ul = el('ul', 'pp-op-regs');
    regs.forEach(function (r) {
      var li = el('li');
      li.appendChild(regulatorNode(r));
      ul.appendChild(li);
    });
    return ul;
  }

  function field(dl, label, value, node) {
    if (!value) return;
    dl.appendChild(el('dt', null, label));
    var dd = el('dd');
    dd.appendChild(node || document.createTextNode(value));
    dl.appendChild(dd);
  }

  /** Who runs it, as the owner said it, or that nothing is said. */
  function whoNode(data) {
    var op = operatorOf(data);
    var box = el('div', 'pp-op-who');
    if (!isSaid(op)) box.appendChild(el('p', 'pp-op-unsaid', t('server_operator.not_said')));
    if (isEmpty(op)) return box;
    var dl = el('dl', 'pp-op-fields');
    field(dl, t('server_operator.responsible_label'), op.responsible);
    field(dl, t('server_operator.contact_label'), op.contact, op.contact ? contactNode(op.contact) : null);
    field(dl, t('server_operator.country_label'), op.country);
    box.appendChild(dl);
    var regs = (data && data.regulators) || [];
    if (regs.length) {
      box.appendChild(el('p', 'pp-op-label', t('server_operator.regulators_label')));
      box.appendChild(regulatorList(regs));
    }
    if (op.updated) box.appendChild(el('p', 'pp-note', t('server_operator.updated_line', { date: op.updated })));
    return box;
  }

  /** The whole section for the privacy page, into `box`. */
  function renderSection(box, data) {
    box.textContent = '';
    box.appendChild(el('h2', null, t('server_operator.title')));
    box.appendChild(el('p', 'pp-note', t('server_operator.intro')));
    box.appendChild(whoNode(data));
    ITEMS.forEach(function (it) {
      box.appendChild(el('h3', null, t(it[0])));
      box.appendChild(el('p', null, t(it[1])));
    });
    box.appendChild(el('h3', null, t('server_operator.item_long_title')));
    var ul = el('ul', 'pp-op-long');
    longLines(data && data.keeps).forEach(function (line) { ul.appendChild(el('li', null, line)); });
    box.appendChild(ul);
    box.appendChild(el('h3', null, t('server_operator.item_rights_title')));
    box.appendChild(el('p', null, t('server_operator.item_rights')));
    var op = operatorOf(data);
    box.appendChild(el('p', null, op.contact.trim()
      ? t('server_operator.rights_contact', { contact: op.contact })
      : t('server_operator.rights_no_contact')));
    var regs = (data && data.regulators) || [];
    if (regs.length) {
      box.appendChild(el('p', null, t('server_operator.complain')));
      box.appendChild(regulatorList(regs));
    } else {
      box.appendChild(el('p', null, t('server_operator.complain_none')));
    }
    box.appendChild(el('h3', null, t('server_operator.item_court_title')));
    box.appendChild(el('p', null, t('server_operator.item_court')));
    regs.forEach(function (r) {
      (r.notes || []).forEach(function (key) {
        if (typeof key === 'string' && key.indexOf('server_operator.') === 0) box.appendChild(el('p', 'pp-op-note', t(key)));
      });
    });
    box.appendChild(el('p', 'pp-note pp-op-bridge', t('server_operator.bridge')));
  }

  /** The section when the server did not answer: the words for why, never a blank. */
  function renderFailed(box, why) {
    box.textContent = '';
    box.appendChild(el('h2', null, t('server_operator.title')));
    box.appendChild(el('p', 'pp-op-unsaid', t('server_operator.not_said')));
    box.appendChild(el('p', 'pp-note', why));
    box.appendChild(el('p', 'pp-note pp-op-bridge', t('server_operator.bridge')));
  }

  /** Where legal notices go, for the rules page, into `box`. */
  function renderNotices(box, data) {
    box.textContent = '';
    var op = operatorOf(data);
    if (!isSaid(op)) {
      box.appendChild(el('span', null, t('server_operator.not_said')));
      return;
    }
    box.appendChild(el('span', null, t('server_operator.notices_to', { responsible: op.responsible, contact: op.contact })));
  }

  function start() {
    var section = document.getElementById('server-operator');
    var notices = document.getElementById('server-operator-notices');
    if (!section && !notices) return;
    load().then(function (data) {
      if (section) renderSection(section, data);
      if (notices) renderNotices(notices, data);
    }, function (e) {
      var why = (e && e.message) || t('server_operator.no_answer');
      if (section) renderFailed(section, why);
      if (notices) {
        notices.textContent = '';
        notices.appendChild(el('span', null, t('server_operator.not_said')));
      }
    });
  }

  window.hosServerOperator = {
    ITEMS: ITEMS,
    load: load,
    longLines: longLines,
    renderSection: renderSection,
    renderFailed: renderFailed,
    renderNotices: renderNotices,
    start: start
  };

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
