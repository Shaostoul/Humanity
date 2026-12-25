// A THING'S SPEC SHEET on the website (docs/design/spec-sheets.md, 2026-12-24), the desktop's
// src/gui/widgets/spec_sheet.rs: a model of the thing you can turn, and its numbers beside it, in a window over the page.
//
// No number is typed here. The app writes the sheet from the game's own files and sums, model and all
// (web/shared/sheets/<kind>.json and .glb; crates/humanity-systems/src/ship_sheet_tests.rs writes them and fails when
// they are out of date), because the ship generator does not run in a browser. Each row comes with its label, its hint
// and its figures already said; the words round them are data/i18n's, so the sheet follows the language.
//
// HosSpecSheet.open(kind, name): `kind` the sheet's file, `name` the key of the thing's name. It needs
// /shared/spec-sheet.css and /shared/model-view.js on the page. It keeps nothing.
(function (root) {
  'use strict';

  const FOLDER = '/shared/sheets/';
  // Under this width the model stands over the rows (spec-sheet.css says the same).
  const SIDE_BY_SIDE = 820;

  /** A row's value in the reader's language. */
  function value(row, t) {
    if (row.name) return t(row.name);
    const said = t(row.unit, { n: row.n, m: row.m });
    return row.first ? t('spec_sheet.units.by', { a: row.first, b: said }) : said;
  }

  function open(kind, name) {
    const doc = root.document;
    const i18n = root.i18n;
    const t = i18n.t;
    const from = doc.activeElement;
    const el = (tag, cls, words) => {
      const e = doc.createElement(tag);
      e.className = cls;
      if (words !== undefined) e.textContent = words;
      return e;
    };
    const title = t('spec_sheet.title', { thing: t(name) });
    const shade = el('div', 'spec-sheet');
    const panel = el('div', 'spec-sheet-panel');
    panel.setAttribute('role', 'dialog');
    panel.setAttribute('aria-modal', 'true');
    panel.setAttribute('aria-label', title);
    const bar = el('div', 'spec-sheet-bar');
    const shut = el('button', 'hos-button secondary sm', t('common.close'));
    shut.type = 'button';
    bar.append(el('h2', 'spec-sheet-title', title), i18n.hint(shut, 'spec_sheet.close_hint'));
    const body = el('div', 'spec-sheet-body');
    const picture = el('div', 'spec-sheet-picture');
    const rows = el('div', 'spec-sheet-rows');
    rows.appendChild(el('p', 'spec-sheet-about', t('spec_sheet.making')));
    body.append(picture, rows);
    panel.append(bar, body);
    shade.appendChild(panel);

    const view = root.HosModelView.open(picture, {
      name: title,
      fileName: 'sheet.glb',
      waiting: t('spec_sheet.making'),
      line: t('spec_sheet.turn_hint'),
      height: () => (root.innerWidth < SIDE_BY_SIDE ? root.innerHeight * 0.36 : rows.clientHeight - 32),
      fetchBytes: (signal) => fetch(FOLDER + kind + '.glb', { cache: 'no-cache', signal }).then((r) => {
        if (!r.ok) throw new Error(String(r.status));
        return r.arrayBuffer();
      }),
    });

    function close() {
      view.close();
      shade.remove();
      doc.removeEventListener('keydown', onKey, true);
      if (from && typeof from.focus === 'function') from.focus();
    }
    function onKey(e) {
      if (e.key === 'Escape') {
        e.stopPropagation();
        close();
      } else if (e.key === 'Tab') {
        // Tab goes round inside the window while it is open.
        const stops = Array.from(panel.querySelectorAll('button, canvas'));
        const at = stops.indexOf(doc.activeElement);
        e.preventDefault();
        stops[(at + (e.shiftKey ? stops.length - 1 : 1) + (at < 0 && e.shiftKey ? 1 : 0)) % stops.length].focus();
      }
    }
    shut.addEventListener('click', close);
    shade.addEventListener('pointerdown', (e) => { if (e.target === shade) close(); });
    doc.addEventListener('keydown', onKey, true);
    doc.body.appendChild(shade);
    shut.focus();

    let all = false;
    function show(sheet) {
      rows.replaceChildren(el('p', 'spec-sheet-about', t(sheet.about)));
      for (const group of sheet.groups) {
        const shown = group.rows.filter((r) => all || !r.more);
        if (!shown.length) continue;
        const card = el('section', 'tint-section tint-blue spec-sheet-group');
        card.appendChild(el('h3', 'spec-sheet-heading', t(group.title)));
        const list = el('dl', 'spec-sheet-list');
        for (const r of shown) {
          const line = el('div', 'spec-sheet-row');
          line.append(el('dt', 'spec-sheet-label', t(r.label)), el('dd', 'spec-sheet-value', value(r, t)));
          list.appendChild(i18n.hint(line, r.hint));
        }
        card.appendChild(list);
        rows.appendChild(card);
      }
      const more = el('button', 'hos-button secondary sm', t(all ? 'spec_sheet.fewer' : 'spec_sheet.more'));
      more.type = 'button';
      more.addEventListener('click', () => {
        all = !all;
        show(sheet);
        rows.querySelector('button').focus();
      });
      rows.append(i18n.hint(more, all ? 'spec_sheet.fewer_hint' : 'spec_sheet.more_hint'), el('p', 'spec-sheet-foot', t('spec_sheet.web_change')));
    }
    const done = fetch(FOLDER + kind + '.json', { cache: 'no-cache' })
      .then((r) => (r.ok ? r.json() : Promise.reject(new Error(String(r.status)))))
      .then(show)
      .catch((e) => { rows.replaceChildren(el('p', 'spec-sheet-about', t('spec_sheet.unread', { why: e.message }))); });
    return { close, done };
  }

  const api = { open, value };
  root.HosSpecSheet = api;
  if (typeof module === 'object' && module && module.exports) module.exports = api;
})(typeof window !== 'undefined' ? window : globalThis);
