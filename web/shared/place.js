/**
 * Your place (web): the one saved place, for every page that depends on where a person lives. How-to
 * names the office to call there, and Laws shows its rules (docs/design/how-to.md, "Variants and
 * places"). The twin of the app's src/gui/widgets/place_picker.rs.
 *
 * Nothing is chosen until the person chooses, and then nothing of any place is shown as theirs: a page
 * says what holds everywhere (BUG-NEW: a guide once told every reader in the world they were in
 * Silverdale). The choice is a place's id from data/laws/laws.json, kept in this browser as
 * `humanity_place` and sent nowhere.
 *
 * `places` is that file's list ({ id, name, level, parent }); `offices` is data/how_to/index.json's,
 * a role's offices by the place each serves. Needs /shared/laws-logic.js (the chain of places).
 */
(function (root, factory) {
  'use strict';
  if (typeof module === 'object' && module.exports) module.exports = factory(require('./laws-logic.js'));
  else root.hosPlace = factory(root.hosLawsLogic);
}(typeof self !== 'undefined' ? self : this, function (logic) {
  'use strict';
  var KEY = 'humanity_place';

  /** The kept place's id, or '' when none was chosen, it has left the list, or the browser keeps nothing. */
  function read(storage, places) {
    var id = null;
    try { id = storage ? storage.getItem(KEY) : null; } catch (e) { /* a private window */ }
    return id && logic.findJurisdiction(places, id) ? id : '';
  }

  function save(storage, id) {
    try { if (storage) { if (id) storage.setItem(KEY, id); else storage.removeItem(KEY); } } catch (e) { /* this visit only */ }
  }

  /** Who fills `role` for somebody living in `id`: the office serving the nearest place around them, or
      null. An office of a smaller place inside theirs is never offered: it may not be the one they need. */
  function office(offices, role, places, id) {
    var by = (offices || {})[role] || {};
    var chain = logic.pathToRoot(places, id);
    for (var i = 0; i < chain.length; i++) if (Object.prototype.hasOwnProperty.call(by, chain[i])) return by[chain[i]];
    return null;
  }

  /** The picker: the list, "Not chosen" first, and what becomes of the choice. `o`: { document, i18n,
      places, value, choose(id) }. Everyone shares the root (Humanity), so it is not offered: that is what
      not choosing shows. */
  function picker(o) {
    var doc = o.document, t = function (key, vars) { return o.i18n ? o.i18n.t(key, vars) : key; };
    function make(tag, words) { var el = doc.createElement(tag); if (words) el.textContent = words; return el; }
    var box = make('div'), label = make('label', t('place.label')), list = make('select'), kept = make('p', t('place.kept'));
    box.className = 'hos-place';
    list.className = 'hos-select';
    list.id = 'your-place';
    label.setAttribute('for', list.id);
    if (o.i18n) o.i18n.hint(list, 'place.hint');
    [{ id: '' }].concat(o.places.filter(function (p) { return p.parent; })).forEach(function (p) {
      var one = make('option', p.id ? t('laws.location_option', { name: p.name, level: p.level }) : t('place.not_chosen'));
      one.value = p.id;
      one.selected = p.id === o.value;
      list.appendChild(one);
    });
    list.addEventListener('change', function () { o.choose(list.value); });
    [label, list, kept].forEach(function (el) { box.appendChild(el); });
    return box;
  }

  return { KEY: KEY, read: read, save: save, office: office, picker: picker };
}));
