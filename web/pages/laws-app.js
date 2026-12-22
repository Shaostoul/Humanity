// Moved out of web/pages/laws.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
    'use strict';
    (function () {
      var logic = window.hosLawsLogic;
      var lawsData = null;
      var state = {
        location: '',
        kindTab: 0,
        category: '',
        search: ''
      };
      // Expanded rule ids survive re-renders (filter/search changes).
      var expanded = {};

      var listEl = document.getElementById('laws-list');
      var selectEl = document.getElementById('laws-location');
      var breadcrumbEl = document.getElementById('laws-breadcrumb');
      var disclaimerEl = document.getElementById('laws-disclaimer');
      var categoriesEl = document.getElementById('laws-categories');
      var searchEl = document.getElementById('laws-search');

      function make(tag, cls, words) {
        var e = document.createElement(tag);
        if (cls) e.className = cls;
        if (words != null) e.textContent = words;
        return e;
      }

      function renderJurisdictionSelect() {
        selectEl.replaceChildren();
        (lawsData.jurisdictions || []).forEach(function (j) {
          var o = make('option', '', j.level ? i18n.t('laws.location_option', { name: j.name, level: j.level }) : j.name);
          o.value = j.id;
          o.selected = j.id === state.location;
          selectEl.appendChild(o);
        });
      }

      function renderBreadcrumb() {
        breadcrumbEl.textContent = logic.locationBreadcrumb(lawsData, state.location);
      }

      /** Mark the one tab of `bar` that `isOn` picks (theme.css .hos-tabs reads aria-selected). */
      function markTabs(bar, isOn) {
        bar.querySelectorAll('[role="tab"]').forEach(function (b) { b.setAttribute('aria-selected', isOn(b) ? 'true' : 'false'); });
      }

      /** The categories, made once so the keyboard stays on the one pressed. */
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

      /** One rule (laws.rs): its kind, category, title and the start of its summary on one line, which
          opens in place into the whole summary, its source, when it was checked and its tags. */
      function lawRow(r) {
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
        if (r.category) head.appendChild(make('span', 'law-cat', r.category));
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

      function renderRules() {
        var rules = logic.filterRules(lawsData, state.location, {
          kindTab: state.kindTab,
          category: state.category,
          search: state.search
        });
        if (!rules.length) {
          listEl.replaceChildren(make('p', 'laws-empty', i18n.t((lawsData.rules || []).length ? 'laws.no_match' : 'laws.no_data')));
          return;
        }
        // Grouped under jurisdiction headers, broadest (Humanity) first,
        // exactly like the native page.
        var lastJur = null;
        listEl.replaceChildren();
        rules.forEach(function (r) {
          if (r.jurisdiction !== lastJur) {
            lastJur = r.jurisdiction;
            listEl.appendChild(make('h2', 'jur-header', logic.jurisdictionName(lawsData.jurisdictions, r.jurisdiction)));
          }
          listEl.appendChild(lawRow(r));
        });
      }

      function renderAll() {
        renderBreadcrumb();
        renderCategories();
        renderRules();
      }

      // ── Event wiring ──
      selectEl.addEventListener('change', function () {
        state.location = selectEl.value;
        try { localStorage.setItem('humanity_laws_location', state.location); } catch (e) { /* private mode */ }
        renderAll();
      });

      var kindsEl = document.getElementById('laws-kind-tabs');
      kindsEl.addEventListener('click', function (e) {
        var btn = e.target.closest('[role="tab"]');
        if (!btn) return;
        state.kindTab = parseInt(btn.dataset.kind, 10) || 0;
        markTabs(kindsEl, function (b) { return b === btn; });
        if (lawsData) renderRules();
      });

      categoriesEl.addEventListener('click', function (e) {
        var btn = e.target.closest('[role="tab"]');
        if (!btn) return;
        // Click the active category again to clear it (native chip behavior).
        state.category = state.category === btn.dataset.category ? '' : btn.dataset.category;
        renderCategories();
        renderRules();
      });

      searchEl.addEventListener('input', function () {
        state.search = searchEl.value;
        if (lawsData) renderRules();
      });

      // ── Load the shared data file (same JSON the native app reads) ──
      fetch('/data/laws/laws.json', { cache: 'no-cache' })
        .then(function (r) { return r.ok ? r.json() : Promise.reject('HTTP ' + r.status); })
        .then(function (data) { return i18n.texts('laws/laws.json', data); })
        .then(function (data) {
          lawsData = data || {};
          if (data.disclaimer) {
            // The file's own words now; a later language switch must not put
            // the fallback back over them.
            disclaimerEl.removeAttribute('data-i18n');
            disclaimerEl.textContent = data.disclaimer;
            disclaimerEl.hidden = false;
          }
          // Default: most local entry (last in the file), like the native page.
          // Restore a previously chosen jurisdiction when it still exists.
          var saved = null;
          try { saved = localStorage.getItem('humanity_laws_location'); } catch (e) { /* private mode */ }
          state.location = (saved && logic.findJurisdiction(data.jurisdictions, saved))
            ? saved
            : logic.defaultLocation(data);
          renderJurisdictionSelect();
          renderAll();
        })
        .catch(function (err) {
          console.warn('[HOS] Could not load laws data:', err);
          listEl.replaceChildren(make('p', 'laws-empty', i18n.t('laws.load_failed')));
        });
    })();
