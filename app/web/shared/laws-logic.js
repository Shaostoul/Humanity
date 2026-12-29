/**
 * HumanityOS Laws logic (pure functions, no DOM).
 *
 * Web mirror of the native jurisdiction-chain + filter logic in
 * src/gui/laws.rs (v0.496) and src/gui/pages/laws.rs. Keep the semantics
 * byte-for-byte compatible with the Rust side:
 *
 *   - pathToRoot walks location -> parent -> ... -> root (Humanity),
 *     guards against cycles (max 32 hops), unknown id yields [].
 *   - nest is the real laws in folders inside folders: Earth, the countries in
 *     it, down to a town, each with its own folders of rules and the count of
 *     everything inside it; openLevels and nearestWithLaws say which stand open.
 *   - locationBreadcrumb is most-local first, joined with ", ".
 *   - Filters: one category ("" = all), free-text search over "title summary category tags" lowercased.
 *
 * Loaded by web/pages/laws.html in the browser (window.hosLawsLogic) and by
 * node test scripts via require() so the logic is verifiable headlessly.
 */
(function (root, factory) {
  'use strict';
  if (typeof module === 'object' && module.exports) {
    module.exports = factory();
  } else {
    root.hosLawsLogic = factory();
  }
}(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  /**
   * Chain of jurisdiction ids from `location` up to the root (Humanity),
   * e.g. ["silverdale","kitsap","wa","usa","earth","humanity"].
   * Mirrors Laws::path_to_root: cycle guard at 32 hops, unknown id -> [].
   */
  function pathToRoot(jurisdictions, location) {
    var chain = [];
    var cur = String(location == null ? '' : location);
    for (var i = 0; i < 32; i++) {
      var j = findJurisdiction(jurisdictions, cur);
      if (!j) break;
      chain.push(j.id);
      if (j.parent != null && j.parent !== '') cur = j.parent;
      else break;
    }
    return chain;
  }

  function findJurisdiction(jurisdictions, id) {
    var list = jurisdictions || [];
    for (var i = 0; i < list.length; i++) {
      if (list[i] && list[i].id === id) return list[i];
    }
    return null;
  }

  /** Display name for a jurisdiction id; falls back to the id itself. */
  function jurisdictionName(jurisdictions, id) {
    var j = findJurisdiction(jurisdictions, id);
    return j ? j.name : String(id);
  }

  /**
   * Readable breadcrumb, most local first, e.g.
   * "Silverdale, Kitsap County, Washington, United States, Earth, Humanity".
   */
  function locationBreadcrumb(data, location) {
    var ids = pathToRoot(data.jurisdictions || [], location);
    var names = [];
    for (var i = 0; i < ids.length; i++) {
      names.push(jurisdictionName(data.jurisdictions || [], ids[i]));
    }
    return names.join(', ');
  }

  /** "base" (case-insensitive) = the HumanityOS base set. Mirrors Rule::is_base. */
  function isBase(rule) {
    return String(rule && rule.kind || '').toLowerCase() === 'base';
  }

  /**
   * One rule against the page filters. Mirrors the native draw loop:
   *   category: exact match against rule.category; "" = all categories.
   *   search: lowercased substring over "title summary category tags".
   */
  function matchesFilters(rule, opts) {
    var o = opts || {};
    var category = o.category || '';
    if (category !== '' && (rule.category || '') !== category) return false;
    var q = String(o.search || '').trim().toLowerCase();
    if (q !== '') {
      var hay = [
        rule.title || '',
        rule.summary || '',
        rule.category || '',
        (rule.tags || []).join(' ')
      ].join(' ').toLowerCase();
      if (hay.indexOf(q) === -1) return false;
    }
    return true;
  }

  /** The root (Humanity): our own base set is its rules, and Earth stands inside it. */
  function rootOf(places) {
    var root = (places || []).filter(function (j) { return !j.parent; })[0];
    return root ? root.id : '';
  }

  /** The places a person can choose: a country and everything inside it. Everyone is on Earth, so it is no
      choice: it is what not choosing shows. Mirrors Laws::choices. */
  function choices(places) {
    return (places || []).filter(function (j) { return pathToRoot(places, j.id).length > 2; });
  }

  /** The levels that stand open when the page does: Earth, or every level from the chosen place up. */
  function openLevels(data, place) {
    var places = data.jurisdictions || [];
    if (place) return pathToRoot(places, place);
    var root = rootOf(places);
    return places.filter(function (j) { return j.parent === root; }).map(function (j) { return j.id; });
  }

  /** The level whose folders stand open with it: the nearest to the person that has a law written down. */
  function nearestWithLaws(data, place) {
    var has = {};
    (data.rules || []).forEach(function (r) { if (!isBase(r)) has[r.jurisdiction] = true; });
    return openLevels(data, place).filter(function (id) { return has[id]; })[0] || '';
  }

  /**
   * The real laws `opts` lets through (matchesFilters), in folders inside folders. Mirrors Laws::nest and
   * Nest: `top` and each level's `inside` are levels { id, name, level, about, count, folders, inside },
   * places A to Z; `folders` are { name, about, rules }, the place's own in the file's order, then one for
   * each category in the file's order, none of them empty.
   */
  function nest(data, opts) {
    var places = data.jurisdictions || [], rules = {}, inside = {};
    places.forEach(function (j) { if (j.parent) (inside[j.parent] = inside[j.parent] || []).push(j); });
    (data.rules || []).forEach(function (r) {
      if (!isBase(r) && matchesFilters(r, opts)) (rules[r.jurisdiction] = rules[r.jurisdiction] || []).push(r);
    });
    function folders(j) {
      var own = (j.folders || []).map(function (f) { return { id: f.id, name: f.name, about: f.about || '', rules: [] }; });
      var out = own.concat((data.categories || []).map(function (c) { return { name: c, about: '', rules: [] }; }));
      (rules[j.id] || []).forEach(function (r) {
        var at = own.filter(function (f) { return r.folder && f.id === r.folder; })[0]
          || out.slice(own.length).filter(function (f) { return f.name === (r.category || ''); })[0];
        if (!at) out.push(at = { name: r.category || '', about: '', rules: [] });
        at.rules.push(r);
      });
      return out.filter(function (f) { return f.rules.length; });
    }
    function levels(id, deep) {
      return (deep > 32 ? [] : inside[id] || []).map(function (j) {
        var within = levels(j.id, deep + 1);
        var count = within.reduce(function (n, l) { return n + l.count; }, (rules[j.id] || []).length);
        return { id: j.id, name: j.name, level: j.level, about: j.about || '', count: count, folders: folders(j), inside: within };
      }).sort(function (a, b) { var x = a.name.toLowerCase(), y = b.name.toLowerCase(); return x < y ? -1 : x > y ? 1 : 0; });
    }
    return levels(rootOf(places), 0);
  }

  /** Our own base set, as far as `opts` lets it through: no law, so never in the nest. */
  function baseSet(data, opts) {
    return (data.rules || []).filter(function (r) { return isBase(r) && matchesFilters(r, opts); });
  }

  /** The file in the reader's language, as a promise (`lay` puts the translated words over it). A rule
      takes its category's word from the translated list, so that word is translated once and a law nobody
      has translated yet still stands under its button. */
  function inLanguage(data, lay) {
    var english = data.categories || [];
    var at = (data.rules || []).map(function (r) { return english.indexOf(r.category); });
    return Promise.resolve(lay(data)).then(function (shown) {
      (shown.rules || []).forEach(function (r, i) { if (at[i] >= 0) r.category = shown.categories[at[i]]; });
      return shown;
    });
  }

  return {
    inLanguage: inLanguage,
    pathToRoot: pathToRoot,
    findJurisdiction: findJurisdiction,
    jurisdictionName: jurisdictionName,
    locationBreadcrumb: locationBreadcrumb,
    isBase: isBase,
    matchesFilters: matchesFilters,
    choices: choices,
    openLevels: openLevels,
    nearestWithLaws: nearestWithLaws,
    nest: nest,
    baseSet: baseSet
  };
}));
