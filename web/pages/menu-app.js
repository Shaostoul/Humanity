/**
 * The Menu page (docs/design/navigation-redesign.md sections 4 and 11, 2026-12-01): the website's
 * mirror of the app's Menu page (src/gui/pages/menu/mod.rs). Every page of data/gui/navigation.json
 * as chapters, one per category in the file's order, each page a large row with its name and its
 * one-line hint, nothing collapsed; then the file's chapters after them: Help (the guidance for the
 * page the Menu was opened over, from data/help/topics.json, and Report a problem) and How buttons
 * show (the button style, the breadcrumb's separator, which top bar). With the corners, a chapter
 * the file gives a `realm` closes that realm's table of contents alone (13.19: System's, the Menu
 * button being gone with the corners); /menu with no realm still holds them all.
 *
 * With the four corners (the top bar's third choice on a computer, 2026-12-17) the pages are listed
 * by realm instead, as the app's realm_chapters: /menu#life (a corner's address) holds that realm
 * alone, its groups and their pages A to Z in the language shown (Intl.Collator), each group under a
 * line in its realm's colour; /menu with no realm holds all four, Life, System, Play, Society.
 * Desktop-only pages are dimmed and open /download, as Cheats does in the categories.
 *
 * It draws from window.hosNav, which web/shared/shell.js builds from the same generated copy of the
 * menu file its top bar uses (scripts/gen-navigation.js), so the two can never list different
 * pages. The choices are kept in the website's settings store under the app's config names
 * (nav_display_mode, nav_separator, nav_top_bar), and the bar above follows each at once.
 */
(function () {
  'use strict';
  var nav = window.hosNav;
  var root = document.getElementById('menu-chapters');
  var here = document.getElementById('menu-here');
  if (!nav || !root) return;
  function t(key, vars) { return window.i18n ? window.i18n.t(key, vars) : key; }
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }

  // The page the Menu was opened over: the bar's Menu button remembers it; else where the browser
  // came from on this site. The Menu itself is never "where you were".
  var from = '';
  try { from = sessionStorage.getItem('hos_menu_from') || ''; } catch (e) { /* the referrer then */ }
  if (!from && document.referrer && document.referrer.indexOf(location.origin + '/') === 0) {
    from = document.referrer.slice(location.origin.length);
  }
  var fromPath = nav.normPath(from.split('#')[0].split('?')[0] || '/');
  var fromHash = from.indexOf('#') >= 0 ? from.slice(from.indexOf('#')) : '';
  if (fromPath === '/menu') { fromPath = '/'; fromHash = ''; }
  var fromHref = from ? nav.crumbs(fromPath, fromHash).slice(-1)[0] : null;
  fromHref = fromHref && fromHref.role !== 'home' ? fromHref.e.href : '';

  // With the corners no line (13.19, as the app): the page is a realm's table of contents, its heading
  // names the realm and its corner is lit, so naming the page it was opened over would say a third
  // thing, and the wrong one ("You are here: Humanity · Chat" over Play's pages).
  function sayWhere() {
    here.hidden = nav.topBar() === 'corners';
    var levels = from ? nav.crumbs(fromPath, fromHash) : nav.crumbs('/menu', '');
    here.textContent = here.hidden ? '' : t('menu.you_are_here', { path: nav.pathWords(levels) });
  }

  document.getElementById('menu-back').addEventListener('click', function () { nav.menuBack(); });

  // ── A chapter per category: its page first, then its items ──
  function row(e) {
    var li = el('li');
    // A desktop-only page (Cheats, 2026-12-11): dimmed, saying where it is, and opening /download.
    var a = el('a', e.desktop ? 'menu-row menu-row-desktop' : 'menu-row');
    a.href = e.href;
    // (Never the desktop-only row: its /download is Play's page here.)
    if (fromHref && e.href === fromHref && !e.desktop) a.setAttribute('aria-current', 'location');
    var icon = el('span', 'menu-row-icon');
    icon.setAttribute('aria-hidden', 'true');
    if (e.icon === 'humanity') { icon.className += ' menu-h'; icon.textContent = 'H'; } // i18n-exempt: the brand mark, not a word
    else if (e.icon && window.hosIcon) icon.innerHTML = hosIcon(e.icon, 22);
    var text = el('span', 'menu-row-text');
    text.appendChild(el('span', 'menu-row-name', nav.word(e)));
    var hint = nav.hint(e);
    if (hint) text.appendChild(el('span', 'menu-row-hint', hint));
    if (e.desktop) {
      text.appendChild(el('span', 'menu-row-where', t('nav.in_desktop_app')));
      a.setAttribute('data-tip-desc', t('nav.in_desktop_app_hint'));
      a.setAttribute('data-i18n-tip', 'nav.in_desktop_app_hint');
    }
    a.appendChild(icon);
    a.appendChild(text);
    // A choice takes the Menu's place in the history, as in the app: Back from the page chosen
    // returns to the page the Menu was opened over, not to the Menu. A new tab or window
    // (Ctrl, Shift, the middle button) opens as a link does.
    a.addEventListener('click', function (ev) {
      if (ev.button !== 0 || ev.ctrlKey || ev.metaKey || ev.shiftKey || ev.altKey) return;
      ev.preventDefault();
      location.replace(e.href);
    });
    li.appendChild(a);
    return li;
  }
  function chapter(id, title, hint) {
    var sec = el('section', 'menu-chapter');
    sec.id = 'menu-' + id;
    var h = el('h2', '', title);
    h.id = 'menu-' + id + '-title';
    sec.setAttribute('aria-labelledby', h.id);
    sec.appendChild(h);
    if (hint) sec.appendChild(el('p', '', hint));
    root.appendChild(sec);
    return sec;
  }
  // The pages, by category (the two rows' and the phone's order), or by realm with the corners.
  var pages = el('div');
  root.appendChild(pages);
  function chapterIn(parent, id, title, hint) {
    var sec = chapter(id, title, hint);
    parent.appendChild(sec);
    return sec;
  }
  // The language shown decides A to Z (ui-system.md principle 7: "Sort in the language being shown,
  // not by key").
  var collator = window.Intl && Intl.Collator ? new Intl.Collator(document.documentElement.lang || undefined, { sensitivity: 'base' }) : null;
  function byWords(a, b) { return collator ? collator.compare(a.words, b.words) : (a.words < b.words ? -1 : a.words > b.words ? 1 : 0); }
  function listPages() {
    pages.textContent = '';
    var realms = nav.topBar() === 'corners' ? (nav.realms || []) : [];
    if (!realms.length) {
      nav.tree.forEach(function (c) {
        var sec = chapterIn(pages, 'cat-' + c.id, nav.word(c));
        var list = el('ul', 'menu-rows');
        list.appendChild(row(c));
        c.items.forEach(function (i) { list.appendChild(row(i)); });
        sec.appendChild(list);
      });
      return;
    }
    var one = realms.filter(function (r) { return '#' + r.id === location.hash; })[0];
    if (!one) pages.appendChild(el('p', 'menu-note', t('realm.all_note')));
    (one ? [one] : realms).forEach(function (r) {
      var sec = chapterIn(pages, 'realm-' + r.id, nav.word(r));
      sec.classList.add('menu-realm');
      sec.style.setProperty('--realm', 'var(' + r.colour + ')');
      if (one) sec.appendChild(el('p', 'menu-note', t('realm.view_note', { realm: nav.word(r) })));
      r.groups.map(function (g) { return { g: g, words: nav.word(g) }; }).sort(byWords).forEach(function (x) {
        sec.appendChild(el('h3', 'menu-group', x.words));
        var list = el('ul', 'menu-rows');
        x.g.items.map(function (i) { return { i: i, words: nav.word(i) }; }).sort(byWords).forEach(function (y) { list.appendChild(row(y.i)); });
        sec.appendChild(list);
      });
    });
  }
  // The chapters after the pages, and which show: all of them, but with the corners on one realm's
  // table of contents only those the file gives that realm (13.19).
  var afterChapters = [];
  function showChapters() {
    var one = nav.topBar() === 'corners' ? (nav.realms || []).filter(function (r) { return '#' + r.id === location.hash; })[0] : null;
    afterChapters.forEach(function (x) { x.sec.hidden = !!one && x.realm !== one.id; });
  }
  listPages();
  window.addEventListener('hashchange', function () { listPages(); showChapters(); });

  // ── Help: the guidance for the page you were on, then Report a problem ──
  function helpChapter(c) {
    var sec = chapter(c.id, t(c.key), t(c.hintKey));
    afterChapters.push({ sec: sec, realm: c.realm });
    var topics = el('div');
    sec.appendChild(topics);
    var none = el('p', '', t('menu.help_none'));
    topics.appendChild(none);
    var report = el('a', 'menu-btn', t('help.report_problem'));
    report.href = '/bugs';
    report.setAttribute('data-tip-desc', t('help.report_problem_hint'));
    report.setAttribute('data-i18n-tip', 'help.report_problem_hint');
    sec.appendChild(report);
    fetch('/data/help/topics.json', { cache: 'no-cache' })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (data) {
        // Opened straight from its address, there is no page it was opened over: nothing to show.
        var ids = (from && data && data.pages && data.pages[fromPath]) || [];
        var shown = 0;
        ids.forEach(function (id) {
          var topic = data.topics && data.topics[id];
          if (!topic) return;
          var box = el('div', 'menu-topic');
          box.appendChild(el('h3', '', topic.title || id));
          // The topics' paragraphs carry a little markup (bold); read as plain text here, so
          // nothing in the file can draw a control.
          (topic.body || []).forEach(function (p) {
            var words = new DOMParser().parseFromString(String(p), 'text/html').body.textContent;
            box.appendChild(el('p', '', words));
          });
          topics.appendChild(box);
          shown++;
        });
        if (shown) none.remove();
      })
      .catch(function () { /* offline: "nothing written yet" stays, and Report a problem */ });
  }

  // ── How buttons show: three choices, each a group of large radio rows ──
  function choice(sec, name, legendKey, hintKey, options, current, onPick) {
    var fs = el('fieldset', 'menu-choice');
    fs.appendChild(el('legend', '', t(legendKey)));
    if (hintKey) fs.appendChild(el('p', '', t(hintKey)));
    options.forEach(function (o) {
      var label = el('label', 'menu-option');
      var input = document.createElement('input');
      input.type = 'radio';
      input.name = name;
      input.value = o.value;
      input.checked = o.value === current;
      input.setAttribute('data-tip-desc', o.hint);
      input.addEventListener('change', function () { if (input.checked) onPick(o.value); });
      var words = el('span');
      words.appendChild(el('strong', '', o.label));
      words.appendChild(el('small', '', o.hint));
      label.appendChild(input);
      label.appendChild(words);
      fs.appendChild(label);
    });
    sec.appendChild(fs);
  }
  function barChapter(c) {
    var sec = chapter(c.id, t(c.key), t(c.hintKey));
    afterChapters.push({ sec: sec, realm: c.realm });
    var prefs = nav.prefs();
    choice(sec, 'nav_display_mode', 'nav.display_mode', 'nav.display_mode_hint', [
      { value: 'both', label: t('nav.display_both'), hint: t('nav.display_both_hint') },
      { value: 'icon', label: t('nav.display_icon'), hint: t('nav.display_icon_hint') },
      { value: 'text', label: t('nav.display_text'), hint: t('nav.display_text_hint') },
    ], prefs.nav_display_mode || 'both', function (v) {
      nav.setPref('nav_display_mode', v);
      if (nav.applyMode) nav.applyMode(v);
    });
    var sepNow = nav.separators.some(function (s) { return s.id === prefs.nav_separator; }) ? prefs.nav_separator : nav.crumb.sep;
    choice(sec, 'nav_separator', 'nav.breadcrumb_separator', '', nav.separators.map(function (s) {
      return { value: s.id, label: t('nav.separator_choice', { name: nav.word(s), text: s.text }), hint: nav.hint(s) };
    }), sepNow, function (v) {
      nav.setPref('nav_separator', v);
      if (nav.refreshBar) nav.refreshBar();
      sayWhere();
    });
    // The four corners are a computer's (the app's bar_choices): not offered on a phone's screen.
    // A to Z in the language shown, as the app lists them.
    var bars = [
      { value: 'menu', label: t('nav.top_bar_menu'), hint: t('nav.top_bar_menu_hint') },
      { value: 'rows', label: t('nav.top_bar_rows'), hint: t('nav.top_bar_rows_hint') },
    ];
    var phone = window.matchMedia && window.matchMedia('(max-width: ' + nav.phoneWidth + 'px)').matches;
    if (!phone) bars.push({ value: 'corners', label: t('nav.top_bar_corners'), hint: t('nav.top_bar_corners_hint') });
    bars = bars.map(function (b) { b.words = b.label; return b; }).sort(byWords);
    choice(sec, 'nav_top_bar', 'nav.top_bar', '', bars, nav.topBar(), function (v) {
      nav.setPref('nav_top_bar', v);
      if (nav.refreshBar) nav.refreshBar();
      listPages();
      showChapters();
      sayWhere();
    });
  }

  nav.chapters.forEach(function (c) {
    if (c.kind === 'help') helpChapter(c);
    else if (c.kind === 'bar_choices') barChapter(c);
  });
  showChapters();
  sayWhere();
})();
