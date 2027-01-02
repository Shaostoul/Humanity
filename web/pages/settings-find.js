// Settings > "Find a setting" (2026-12-24), as the app's (src/gui/pages/settings/find.rs): a word typed in
// the box lists the settings it means, and a press goes to one and marks it. What there is to find is
// read off the page itself, every row by the name it shows; what else people call a setting is
// data/gui/settings_find.json, the app's own file (keys of data/i18n, so each language has its own words).
(function () {
  'use strict';
  const MARKED_FOR = 5000; // ms a setting gone to stays marked, as in the app
  const box = document.getElementById('settings-find');
  const list = document.getElementById('settings-found');
  const sections = document.getElementById('settings-sections');
  const page = document.getElementById('settings-body'); // what the results stand in place of
  if (!box || !list || !sections || !page) return;
  let other = { settings: {}, sections: {}, theme_page: '' };
  let asked = false;
  let marked = null;

  const say = (key) => (key ? window.i18n.t(key) : '');
  const shown = (el) => (el ? el.textContent.trim() : '');

  /** The other words, asked for when the box is first used; names alone still find a setting without them. */
  function read() {
    if (asked) return;
    asked = true;
    fetch('/data/gui/settings_find.json', { cache: 'no-cache' })
      .then((r) => (r.ok ? r.json() : null))
      .then((f) => { if (f) { other = f; draw(); } })
      .catch((e) => console.warn('Settings: the other words for settings could not be read:', e));
  }

  /** How well `name` or its `also` words are meant by `typed`: 0 best (it starts so, or people call the setting
   *  exactly that), 2 least, -1 not. The section's name may give some of the words, never all of them. */
  function rank(typed, name, also, section) {
    const words = typed.split(/\s+/);
    [name, also, section] = [name, also, section].map((w) => w.toLowerCase());
    const here = (w) => name.includes(w) || also.includes(w);
    const called = section !== '' && also.split(',').some((w) => w.trim() === typed);
    if (called || name.startsWith(typed)) return 0;
    if (words.every((w) => name.includes(w))) return 1;
    if (words.some(here) && words.every((w) => here(w) || section.includes(w))) return 2;
    return -1;
  }

  /** Everything the typed words mean, the best first; a section before a setting as good. */
  function found() {
    const typed = box.value.trim().toLowerCase();
    if (!typed) return [];
    const out = [];
    const add = (how, name, section, go) => { if (how >= 0) out.push({ how, name, section, go }); };
    const navs = Array.from(sections.querySelectorAll('.s-nav[data-sec]'));
    navs.forEach((nav) => {
      const id = nav.dataset.sec;
      add(rank(typed, shown(nav), say(other.sections[id]), ''), shown(nav), { nav, name: '' }, () => { showSection(id); });
    });
    add(rank(typed, say('nav.theme'), say(other.theme_page), ''), say('nav.theme'), null, () => { location.href = '/theme'; });
    navs.forEach((nav) => {
      const id = nav.dataset.sec;
      document.querySelectorAll('#sec-' + id + ' .setting-row').forEach((row) => {
        const label = row.querySelector('.setting-label > strong, .setting-label > label');
        const name = shown(label);
        const away = row.closest('[hidden]');
        if (!name || (away && away !== page)) return;
        const how = rank(typed, name, say(other.settings[label.dataset.i18n]), shown(nav));
        add(how, name, { nav, name: shown(nav) }, () => { showSection(id); mark(row); });
      });
    });
    return out.sort((a, b) => a.how - b.how);
  }

  /** The row gone to, in sight and ringed for a few seconds. */
  function mark(row) {
    if (marked) { clearTimeout(marked.timer); marked.row.classList.remove('s-marked'); }
    row.classList.add('s-marked');
    row.scrollIntoView({ block: 'center', behavior: 'instant' }); // at once, as in the app
    marked = { row, timer: setTimeout(() => { row.classList.remove('s-marked'); marked = null; }, MARKED_FOR) };
  }

  /** To what was pressed: the box is empty again, and the page back. */
  function go(f) {
    box.value = '';
    draw();
    f.go();
  }

  /** The list under the box, in place of the page while something is typed. */
  function draw() {
    const typing = box.value.trim() !== '';
    page.hidden = typing;
    list.hidden = !typing;
    list.replaceChildren();
    if (!typing) return;
    const button = (cls, words, hint, press) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = cls;
      b.textContent = words;
      b.dataset.tipDesc = say(hint);
      b.addEventListener('click', press);
      list.appendChild(b);
      return b;
    };
    button('hos-button secondary', say('settings.find.all'), 'settings.find.all_hint', () => { box.value = ''; draw(); box.focus(); });
    const all = found();
    if (!all.length) {
      const none = document.createElement('p');
      none.textContent = say('settings.find.none');
      list.appendChild(none);
      return;
    }
    all.forEach((f) => {
      const b = button('s-nav', f.name, 'settings.find.result_hint', () => go(f));
      if (!f.section) return;
      // Its section's colour, which settings.html gives the section's name in the list.
      b.style.setProperty('--section', getComputedStyle(f.section.nav).getPropertyValue('--section'));
      if (f.section.name) {
        b.classList.add('s-setting');
        const where = document.createElement('small');
        where.textContent = f.section.name;
        b.appendChild(where);
      }
    });
  }

  box.addEventListener('focus', read);
  box.addEventListener('input', () => { read(); draw(); });
  box.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { const first = found()[0]; if (first) { e.preventDefault(); go(first); } }
    if (e.key === 'Escape' && box.value) { e.stopPropagation(); box.value = ''; draw(); }
  });
})();
