/**
 * How the top menu shows (docs/design/navigation-redesign.md sections 2, 4 and 13.21): the button
 * style, the breadcrumb's separator and which top bar. The desktop app draws the three with one
 * function, src/gui/pages/menu/mod.rs `bar_choices`, on its Menu page's last chapter and in
 * Settings > Appearance; this is the website's one copy of it, for the Menu page (menu-app.js) and
 * the Settings page (settings.html), so the two never offer different choices.
 *
 * The choices are kept in the website's settings store under the app's config names
 * (nav_display_mode, corner_display_mode, nav_separator, nav_top_bar) through window.hosNav (web/shared/shell.js), and the
 * bar above follows each at once. Every word is a key of data/i18n/en.json.
 *
 *   window.hosBarChoices(container, changed)
 *     container: where the three groups go (each a fieldset of large radio rows, .hos-choice);
 *     changed:   called after a choice is kept (the Menu page lists its pages again).
 *
 * A page with no script of its own for them (Settings) marks the place instead,
 * <div data-hos-bar-choices></div>, and they are built there once the page is read: the site's
 * Content-Security-Policy allows no script written into a page.
 */
(function () {
  'use strict';
  function t(key, vars) { return window.i18n ? window.i18n.t(key, vars) : key; }
  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }
  // The language shown decides A to Z (ui-system.md principle 7: "Sort in the language being shown,
  // not by key"), as the app's bar_choices sorts the top bars.
  var collator = window.Intl && Intl.Collator ? new Intl.Collator(document.documentElement.lang || undefined, { sensitivity: 'base' }) : null;
  function byWords(a, b) { return collator ? collator.compare(a.label, b.label) : (a.label < b.label ? -1 : a.label > b.label ? 1 : 0); }

  // One choice: a group of large radio rows, each its words and its hint under them.
  function choice(container, name, legendKey, hintKey, options, current, onPick) {
    var fs = el('fieldset', 'hos-choice');
    fs.appendChild(el('legend', '', t(legendKey)));
    if (hintKey) fs.appendChild(el('p', '', t(hintKey)));
    options.forEach(function (o) {
      var label = el('label', 'hos-option');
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
    container.appendChild(fs);
  }

  window.hosBarChoices = function (container, changed) {
    var nav = window.hosNav;
    if (!nav || !container) return;
    var after = typeof changed === 'function' ? changed : function () {};
    var prefs = nav.prefs();
    // The corners' buttons have a choice of their own (13.23: their icons alone unless chosen); on a
    // phone, or with another bar, the choice is that bar's, as the app's bar_choices.
    var corners = nav.topBar() === 'corners';
    choice(container, 'nav_display_mode', 'nav.display_mode', 'nav.display_mode_hint', [
      { value: 'both', label: t('nav.display_both'), hint: t('nav.display_both_hint') },
      { value: 'icon', label: t('nav.display_icon'), hint: t('nav.display_icon_hint') },
      { value: 'text', label: t('nav.display_text'), hint: t('nav.display_text_hint') },
    ], corners ? nav.cornerDisplay() : prefs.nav_display_mode || 'both', function (v) {
      nav.setPref(corners ? 'corner_display_mode' : 'nav_display_mode', v);
      if (corners) { if (nav.refreshBar) nav.refreshBar(); } else if (nav.applyMode) nav.applyMode(v);
      after();
    });
    var sepNow = nav.separators.some(function (s) { return s.id === prefs.nav_separator; }) ? prefs.nav_separator : nav.crumb.sep;
    choice(container, 'nav_separator', 'nav.breadcrumb_separator', '', nav.separators.map(function (s) {
      return { value: s.id, label: t('nav.separator_choice', { name: nav.word(s), text: s.text }), hint: nav.hint(s) };
    }), sepNow, function (v) {
      nav.setPref('nav_separator', v);
      if (nav.refreshBar) nav.refreshBar();
      after();
    });
    // A to Z in the language shown. On a phone the corners are the realms on the Menu page and the
    // page's colour (13.6 keeps a phone's bar; 13.21), and say so. The corners are marked whenever the
    // realms show: chosen, or the website's own with nothing chosen.
    var bars = [
      { value: 'menu', label: t('nav.top_bar_menu'), hint: t('nav.top_bar_menu_hint') },
      { value: 'rows', label: t('nav.top_bar_rows'), hint: t('nav.top_bar_rows_hint') },
      { value: 'corners', label: t('nav.top_bar_corners'), hint: t(nav.isPhone() ? 'nav.top_bar_corners_phone_hint' : 'nav.top_bar_corners_hint') },
    ].sort(byWords);
    choice(container, 'nav_top_bar', 'nav.top_bar', '', bars, nav.realmsOn() ? 'corners' : nav.topBar(), function (v) {
      nav.setPref('nav_top_bar', v);
      if (nav.refreshBar) nav.refreshBar();
      after();
    });
  };

  // The places marked for them (Settings), once the page is read.
  function mount() {
    Array.prototype.forEach.call(document.querySelectorAll('[data-hos-bar-choices]'), function (box) {
      if (box.getAttribute('data-hos-bar-choices') === 'built') return;
      box.setAttribute('data-hos-bar-choices', 'built');
      window.hosBarChoices(box);
    });
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', mount);
  else mount();
})();
