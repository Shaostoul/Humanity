// Moved out of web/pages/laws.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
    'use strict';
    (function () {
      var logic = window.hosLawsLogic;
      var place = window.hosPlace;
      var storage = null;
      try { storage = localStorage; } catch (e) { /* a browser that keeps nothing */ }
      var lawsData = null;
      var state = {
        location: '', // the place chosen, or '' for none (web/shared/place.js)
        kindTab: 0,
        category: '',
        search: ''
      };
      // Rules and folders a person opened or closed stay so when the list is drawn again. A folder's is
      // forgotten with the place or the filter it was drawn for: those open their own (laws.rs).
      var expanded = {};
      var folders = {};

      var listEl = document.getElementById('laws-list');
      var placeEl = document.getElementById('laws-place');
      var breadcrumbEl = document.getElementById('laws-breadcrumb');
      var disclaimerEl = document.getElementById('laws-disclaimer');
      var categoriesEl = document.getElementById('laws-categories');
      var whereEl = document.getElementById('laws-where');
      var filtersEl = document.getElementById('laws-filters'), filterEl = document.getElementById('laws-filter'), showAllEl = document.getElementById('laws-show-all');
      var searchEl = document.getElementById('laws-search');

      function make(tag, cls, words) {
        var e = document.createElement(tag);
        if (cls) e.className = cls;
        if (words != null) e.textContent = words;
        return e;
      }

      function renderPlace() {
        placeEl.replaceChildren(place.picker({ document: document, i18n: window.i18n, places: lawsData.jurisdictions || [], value: state.location, choose: function (id) {
          state.location = id;
          place.save(storage, id);
          renderAll();
        } }));
      }

      function renderBreadcrumb() {
        whereEl.className = 'hos-card laws-where' + (state.location ? ' chosen' : ''); // and no longer `loading`
        breadcrumbEl.textContent = state.location ? logic.locationBreadcrumb(lawsData, state.location) : i18n.t('laws.place_none');
      }

      /** Mark the one tab of `bar` that `isOn` picks (theme.css .hos-tabs reads aria-selected). */
      function markTabs(bar, isOn) {
        bar.querySelectorAll('[role="tab"]').forEach(function (b) { b.setAttribute('aria-selected', isOn(b) ? 'true' : 'false'); });
      }

      /** The filters wait behind one button that names the one that is on (laws.rs `find`); choosing one closes them. */
      function openFilters(open) {
        filtersEl.hidden = !open;
        filterEl.setAttribute('aria-expanded', String(open));
        var on = (state.kindTab ? [i18n.t(state.kindTab === 1 ? 'laws.kind_base' : 'laws.kind_real')] : []).concat(state.category || []);
        filterEl.textContent = on.length ? i18n.t('laws.filter_on', { what: on.join(i18n.t('common.list_separator')) }) : i18n.t('laws.filter');
        showAllEl.hidden = !on.length;
      }
      function chose(tab) {
        var held = tab.contains(document.activeElement);
        openFilters(false);
        if (held) filterEl.focus();
      }

      /** The categories, made once. */
      function renderCategories() {
        var cats = lawsData.categories || [];
        categoriesEl.hidden = !cats.length;
        if (!cats.length) return;
        if (!categoriesEl.children.length) {
          [''].concat(cats).forEach(function (cat) {
            var tab = make('button', 'hos-button ghost', cat || i18n.t('laws.all_categories'));
            tab.type = 'button';
            tab.setAttribute('role', 'tab');
            tab.dataset.category = cat;
            window.i18n.hint(tab, cat ? 'laws.category_hint' : 'laws.all_categories_hint');
            categoriesEl.appendChild(tab);
          });
        }
        markTabs(categoriesEl, function (b) { return b.dataset.category === state.category; });
      }

      /** One rule (laws.rs): its kind, its category where no folder has said it, its title and the start of its summary on one line, which
          opens in place into the whole summary, its source, when it was checked and its tags. */
      function lawRow(r, withCategory) {
        var base = logic.isBase(r);
        var checked = r.verified && r.verified.on;
        // The gate. For rules whose failure mode is prison, deportation or
        // death (use of force, weapons carry and discharge, protection
        // orders, mandatory reporting, immigration), a SUMMARY IS THE DEFECT:
        // the compression is exactly what removes the condition that would
        // have saved the reader. If nobody has checked it, do not show it in
        // the answer position at all. Show the citation and a human to ask.
        var gated = r.risk_class === 'liberty_or_life' && !checked;
        var row = make('details', 'hos-fold law-row');
        row.open = !!expanded[r.id];
        row.addEventListener('toggle', function () { expanded[r.id] = row.open; });
        var head = make('summary');
        window.i18n.hint(head, 'laws.row_hint');
        head.appendChild(make('span', 'kind-chip ' + (base ? 'base' : 'real'), i18n.t(base ? 'laws.badge_base' : 'laws.badge_real')));
        if (withCategory && r.category) head.appendChild(make('span', 'law-cat', r.category));
        head.appendChild(make('span', 'law-title', r.title));
        head.appendChild(make('span', 'law-preview', gated ? i18n.t('laws.gated_preview') : r.summary));
        row.appendChild(head);

        var detail = make('div', 'law-detail');
        detail.appendChild(gated
          ? make('p', 'law-gated', i18n.t('laws.gated_lead') + ' ' + i18n.t('laws.gated_rest'))
          : make('p', '', r.summary));
        if (r.source) detail.appendChild(make('p', 'law-small', i18n.t('laws.source', { source: r.source })));
        // Provenance travels WITH the entry, because the entry is what
        // travels: people screenshot one row, or open a deep link to it, and
        // a caveat that lives at the top of the page does not go with it.
        detail.appendChild(make('p', 'law-small', checked
          ? i18n.t(r.verified.human_reviewed ? 'laws.checked_reviewed' : 'laws.checked_not_reviewed', { date: r.verified.on })
          : i18n.t('laws.never_checked')));
        if (r.tags && r.tags.length) detail.appendChild(make('p', 'law-small', i18n.t('laws.tags', { tags: r.tags.join(i18n.t('common.list_separator')) })));
        row.appendChild(detail);
        return row;
      }

      /** A folder: its name and how many rules it holds, and what `fill` puts in it. */
      function fold(id, cls, title, hint, open, fill) {
        var box = make('details', 'hos-fold ' + cls), head = make('summary'), body = make('div');
        box.open = id in folders ? folders[id] : open;
        box.addEventListener('toggle', function () { folders[id] = box.open; });
        window.i18n.hint(head, hint);
        head.appendChild(make('span', 'fold-name', title));
        fill(body);
        box.appendChild(head);
        box.appendChild(body);
        return box;
      }

      /** One place (laws.rs, level): its sentence, its folders of rules, then the places inside it. */
      function level(l, o) {
        if (o.filtering && !l.count) return null;
        var title = i18n.t('laws.place_count', { name: l.name, level: l.level, count: l.count });
        return fold(o.salt + l.id, 'law-level', title, 'laws.level_hint', o.path.indexOf(l.id) >= 0 || (o.filtering && !state.location), function (body) {
          if (l.about) body.appendChild(make('p', 'law-about', l.about));
          if (!l.folders.length && !o.filtering) body.appendChild(make('p', 'law-note', i18n.t('laws.level_empty')));
          l.folders.forEach(function (f) {
            var name = i18n.t('laws.folder_count', { name: f.name, count: f.rules.length });
            body.appendChild(fold(o.salt + l.id + '/' + f.name, 'law-folder', name, 'laws.folder_hint', o.filtering || o.nearest === l.id, function (inner) {
              if (f.about) inner.appendChild(make('p', 'law-about', f.about));
              f.rules.forEach(function (r) { inner.appendChild(lawRow(r, false)); });
            }));
          });
          l.inside.forEach(function (one) { var box = level(one, o); if (box) body.appendChild(box); });
        });
      }

      /** Where we are, the real laws from Earth down, and apart from it where we want to go, our own base
          set, which is no law. */
      function renderRules() {
        var opts = { category: state.category, search: state.search };
        var filtering = !!(state.category || state.search.trim());
        var levels = state.kindTab === 1 ? [] : logic.nest(lawsData, opts);
        var real = levels.reduce(function (n, l) { return n + l.count; }, 0);
        var base = state.kindTab === 2 ? [] : logic.baseSet(lawsData, opts);
        listEl.replaceChildren();
        if (levels.length && (real || !filtering)) {
          var o = { salt: state.location + (filtering ? '?' : '!'), path: logic.openLevels(lawsData, state.location), nearest: logic.nearestWithLaws(lawsData, state.location), filtering: filtering };
          var part = make('section', 'laws-real');
          part.appendChild(make('h2', 'jur-header', i18n.t('laws.real_title')));
          levels.forEach(function (l) { var box = level(l, o); if (box) part.appendChild(box); });
          if (!filtering) part.appendChild(make('p', 'law-note', i18n.t('laws.more_places')));
          listEl.appendChild(part);
        }
        if (base.length) {
          var ours = make('section', 'hos-card laws-base');
          ours.appendChild(make('h2', 'jur-header', i18n.t('laws.base_title')));
          ours.appendChild(make('p', 'law-about', i18n.t('laws.base_about')));
          base.forEach(function (r) { ours.appendChild(lawRow(r, true)); });
          listEl.appendChild(ours);
        }
        if (!listEl.children.length) listEl.appendChild(make('p', 'laws-empty', i18n.t((lawsData.rules || []).length ? 'laws.no_match' : 'laws.no_data')));
      }

      function renderAll() {
        renderBreadcrumb();
        renderCategories();
        renderRules();
      }

      // ── Event wiring ──
      var kindsEl = document.getElementById('laws-kind-tabs');
      kindsEl.addEventListener('click', function (e) {
        var btn = e.target.closest('[role="tab"]');
        if (!btn) return;
        state.kindTab = parseInt(btn.dataset.kind, 10) || 0;
        markTabs(kindsEl, function (b) { return b === btn; });
        chose(btn);
        if (lawsData) renderRules();
      });

      categoriesEl.addEventListener('click', function (e) {
        var btn = e.target.closest('[role="tab"]');
        if (!btn) return;
        // Click the active category again to clear it (native chip behavior).
        state.category = state.category === btn.dataset.category ? '' : btn.dataset.category;
        renderCategories();
        chose(btn);
        renderRules();
      });

      filterEl.addEventListener('click', function () { openFilters(filtersEl.hidden); });
      showAllEl.addEventListener('click', function () {
        state.kindTab = 0;
        state.category = '';
        markTabs(kindsEl, function (b) { return b.dataset.kind === '0'; });
        openFilters(false);
        filterEl.focus();
        if (lawsData) { renderCategories(); renderRules(); }
      });

      searchEl.addEventListener('input', function () {
        state.search = searchEl.value;
        if (lawsData) renderRules();
      });

      // ── Load the shared data file (same JSON the native app reads) ──
      fetch('/data/laws/laws.json', { cache: 'no-cache' })
        .then(function (r) { return r.ok ? r.json() : Promise.reject('HTTP ' + r.status); })
        .then(function (data) { return logic.inLanguage(data, function (d) { return i18n.texts('laws/laws.json', d); }); })
        .then(function (data) {
          lawsData = data || {};
          disclaimerEl.textContent = data.disclaimer || '';
          document.getElementById('laws-more').hidden = !data.disclaimer;
          openFilters(false);
          state.location = place.read(storage, data.jurisdictions || []);
          renderPlace();
          renderAll();
        })
        .catch(function (err) {
          console.warn('[HOS] Could not load laws data:', err);
          listEl.replaceChildren(make('p', 'laws-empty', i18n.t('laws.load_failed')));
        });
    })();
