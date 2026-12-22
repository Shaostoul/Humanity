// ── maps-panels.js ────────────────────────────────────────────────────────
//
// The Maps page's list of bodies and the chosen body's details: the web twin of the app's
// src/gui/pages/maps/body_list.rs (the same regions, order, facts and number formats), from the
// same file, data/star_systems/sol.json (/shared/sol-orbits.js loads it). maps-app.js draws the map
// between them and says what is chosen.
//
// `regions`, `details` and the formats are plain functions of the data, which
// scripts/tests/maps-look-web.test.js holds to the app's.

'use strict';
(function (root) {
  const t = (key, vars) => (root.i18n ? root.i18n.t(key, vars) : key);
  const num = (o, k) => (o && typeof o[k] === 'number' ? o[k] : 0);

  // ── Numbers, as src/gui/pages/maps/numbers.rs and body_list.rs write them ──
  const commas = (n) => String(Math.trunc(n)).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  function formatKm(km) {
    if (km >= 1e6) return t('maps.million_km', { n: (km / 1e6).toFixed(2) });
    if (km >= 1e3) return commas(km) + ' km';
    return km.toFixed(1) + ' km';
  }
  /** 5.972e24, not JavaScript's 5.972e+24. */
  const sci = (n) => n.toExponential(3).replace('e+', 'e');
  function formatMass(kg) {
    return kg >= 1e24 ? t('maps.detail.mass_earths', { kg: sci(kg), n: (kg / 5.972e24).toFixed(2) }) : sci(kg) + ' kg';
  }
  function formatTemperature(k) {
    const c = k - 273.15;
    return `${k.toFixed(0)} K  (${c.toFixed(0)} °C / ${(c * 9 / 5 + 32).toFixed(0)} °F)`;
  }
  function formatPeriod(days) {
    const d = Math.abs(days);
    if (d >= 365) return t('maps.detail.years_days', { years: (days / 365.25).toFixed(2), days: days.toFixed(0) });
    if (d >= 1) return t('maps.detail.days', { n: days.toFixed(2) });
    return t('maps.detail.hours', { n: (days * 24).toFixed(2) });
  }
  const titlecase = (s) => (s ? s[0].toUpperCase() + s.slice(1) : '');
  /** What a body is ("Gas giant"), numbers.rs body_type_word: a type a mod adds shows as it is written. */
  function bodyType(type) {
    const key = 'maps.body_type.' + type, said = t(key);
    return said === key ? titlecase(String(type || '').replace(/_/g, ' ')) : said;
  }

  /** The bodies by region, the nearest to the Sun first: body_list.rs body_regions. A near-Earth
   *  asteroid is one whose closest point to the Sun is inside 1.3 AU. */
  function regions(bodies) {
    const out = { star: [], inner: [], outer: [], dwarfs: [], near_earth: [], main_belt: [], trans_neptunian: [] };
    const au = (b) => num(b.orbit, 'semi_major_axis_au');
    for (const b of bodies) {
      if (b.type === 'star') out.star.push(b);
      else if (b.type === 'dwarf_planet') out.dwarfs.push(b);
      else if (b.parent !== 'sun') continue; // a moon is listed under its planet
      else if (b.type === 'terrestrial') out.inner.push(b);
      else if (b.type === 'gas_giant' || b.type === 'ice_giant') out.outer.push(b);
      else if (b.type === 'asteroid') {
        if (au(b) * (1 - num(b.orbit, 'eccentricity')) < 1.3) out.near_earth.push(b);
        else (au(b) < 4 ? out.main_belt : out.trans_neptunian).push(b);
      }
    }
    return Object.entries(out).filter(([, list]) => list.length)
      .map(([key, list]) => ({ key, bodies: key === 'star' ? list : list.slice().sort((a, b) => au(a) - au(b)) }));
  }

  /** The three commonest gases, the most of it first ("78.1% N2 · 21.0% O2 · 0.9% Ar"). */
  function atmosphere(b) {
    const mix = b.atmosphere && b.atmosphere.composition;
    if (!mix) return '';
    return Object.entries(mix).filter(([, v]) => typeof v === 'number').sort((x, y) => y[1] - x[1]).slice(0, 3)
      .map(([gas, v]) => v.toFixed(1) + '% ' + gas).join(' · ');
  }

  /** What the details say of a body from sol.json, in the app's order (body_list.rs
   *  draw_body_details): `find` gives a body by its id. */
  function details(b, find) {
    const p = b.physical || {}, o = b.orbit || {}, d = b.discovery || {}, sections = [];
    const facts = (key, rows) => { const some = rows.filter(Boolean); if (some.length) sections.push({ key, rows: some }); };
    facts('physical', [
      num(p, 'radius_km') > 0 && ['radius', formatKm(p.radius_km)],
      num(p, 'mass_kg') > 0 && ['mass', formatMass(p.mass_kg)],
      num(p, 'surface_gravity_ms2') > 0 && ['gravity', `${p.surface_gravity_ms2.toFixed(2)} m/s² (${(p.surface_gravity_ms2 / 9.81).toFixed(2)} g)`],
      num(p, 'mean_temperature_k') > 0 && ['temperature', formatTemperature(p.mean_temperature_k)],
    ]);
    facts('orbit', [
      num(o, 'semi_major_axis_au') > 0 ? ['semi_major', o.semi_major_axis_au.toFixed(3) + ' AU']
        : num(o, 'semi_major_axis_km') > 0 && ['semi_major', formatKm(o.semi_major_axis_km)],
      num(o, 'orbital_period_days') !== 0 && ['period', formatPeriod(o.orbital_period_days)],
    ]);
    const air = atmosphere(b);
    sections.push({ key: 'atmosphere', text: air || t('maps.body.none'), none: !air });
    facts('discovery', [num(d, 'year') > 0 && ['year', String(d.year)], d.discoverer && ['discoverer', d.discoverer]]);
    return {
      name: b.name,
      sub: bodyType(b.type) + ' · ' + (b.parent ? t('maps.body.orbits', { name: (find(b.parent) || {}).name || titlecase(b.parent) }) : '-'),
      sections,
      about: b.description || '',
      moons: (b.moons || []).map(find).filter(Boolean),
    };
  }

  // ── On the page ──────────────────────────────────────────────────────────

  function el(tag, cls, text) {
    const e = root.document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }
  /** A control with its plain-language hint. */
  function button(cls, text, hint, vars, press) {
    const b = el('button', cls, text);
    b.type = 'button';
    if (hint) b.dataset.tipDesc = t(hint, vars);
    b.addEventListener('click', press);
    return b;
  }

  /** The list on the left. `env`: { choose(body) }. Returns { fill(bodies, find), mark(id) }. */
  function list(box, env) {
    const open = new Set();
    let known = [], find = () => null, chosen = null;
    function row(b, depth) {
      const line = el('div', 'maps-body-row' + (depth ? ' moon' : ''));
      const moons = (b.moons || []).map(find).filter(Boolean);
      if (moons.length) {
        const isOpen = open.has(b.id);
        const fold = button('maps-body-fold', isOpen ? '▾' : '▸', isOpen ? 'maps.body.fold_hint' : 'maps.body.unfold_hint', { name: b.name }, () => {
          if (isOpen) open.delete(b.id); else open.add(b.id);
          draw();
          const again = box.querySelector(`[data-fold="${b.id}"]`);
          if (again) again.focus();
        });
        fold.dataset.fold = b.id;
        fold.setAttribute('aria-expanded', String(isOpen));
        fold.setAttribute('aria-label', t('maps.body.moons_of', { name: b.name }));
        line.appendChild(fold);
      } else line.appendChild(el('span', 'maps-body-fold'));
      const name = button('maps-body' + (b.id === chosen ? ' active' : ''), '', 'maps.body.choose_hint', { name: b.name }, () => env.choose(b));
      name.dataset.body = b.id;
      if (b.id === chosen) name.setAttribute('aria-current', 'true');
      const dot = el('span', 'maps-body-dot');
      dot.style.background = b.map_color || '';
      name.append(dot, el('span', '', b.name));
      line.appendChild(name);
      box.appendChild(line);
      if (open.has(b.id)) for (const m of moons) row(m, 1);
    }
    function draw() {
      box.replaceChildren();
      for (const r of known) {
        box.appendChild(el('div', 'maps-small-head', t('maps.region.' + r.key)));
        for (const b of r.bodies) row(b, 0);
      }
    }
    return {
      fill(bodies, by) { known = regions(bodies); find = by; draw(); },
      /** Mark `id` chosen, its planet's moons open when it is one of them. */
      mark(id) {
        chosen = id;
        const b = id && find(id);
        if (b && b.type === 'moon' && b.parent) open.add(b.parent);
        draw();
      },
    };
  }

  /** Fill the details at the right. `what`: null (nothing chosen) or what `details` gives, whose
   *  sections may also hold ready rows ([label, value]) with a `title` for a thing sol.json does not
   *  list (a star, a belt, a ship). `env`: { focus, surface, choose }, each left out when it does not
   *  apply. */
  function show(box, what, env) {
    box.replaceChildren();
    if (!what) {
      box.append(el('h2', 'maps-side-title quiet', t('maps.body.select')), el('p', 'maps-small', t('maps.body.select_lead')));
      return;
    }
    const head = el('div', 'maps-details-head');
    head.appendChild(el('h2', 'maps-details-name', what.name));
    if (env.focus) head.appendChild(button('hos-button secondary', t('maps.body.focus'), 'maps.body.focus_hint', { name: what.name }, env.focus));
    box.appendChild(head);
    if (what.sub) box.appendChild(el('p', 'maps-small accent', what.sub));
    if (env.surface) box.appendChild(button('hos-button secondary', t('maps.body.surface'), 'maps.body.surface_hint', null, env.surface));
    for (const s of what.sections) {
      if (s.key || s.title) box.appendChild(el('h3', 'maps-small-head', s.title || t('maps.body.' + s.key)));
      if (s.text) box.appendChild(el('p', 'maps-small' + (s.none ? '' : ' plain'), s.text));
      for (const [k, v] of s.rows || []) {
        const line = el('p', 'maps-small');
        line.append((s.key ? t('maps.body.' + k) : k) + ': ', el('span', 'maps-value', String(v)));
        box.appendChild(line);
      }
    }
    if (what.about) box.append(el('hr', 'maps-rule'), el('p', 'maps-small plain', what.about));
    if (what.moons && what.moons.length) {
      box.appendChild(el('h3', 'maps-small-head', t('maps.body.moons_n', { n: what.moons.length })));
      for (const m of what.moons) box.appendChild(button('maps-body maps-moon', '• ' + m.name, 'maps.body.choose_hint', { name: m.name }, () => env.choose(m)));
    }
  }

  const api = { regions, details, atmosphere, formatKm, formatMass, formatTemperature, formatPeriod, list, show };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HosMapsPanels = api;
})(typeof window !== 'undefined' ? window : globalThis);
