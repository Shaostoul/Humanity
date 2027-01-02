// Moved out of web/pages/home.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
(async function () {
  function esc(s) {
    return String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  }
  const T = (key, vars) => i18n.html(key, vars);
  // Real homes, one large with its four tanks and its two presses (2027-01-01): the app's src/gui/pages/home_plans.rs, from
  // the same files. The tanks are what the game measured (data/homes/figures.json); a house without a figure has none.
  const json = (asked) => asked.then((r) => { if (!r.ok) throw new Error(r.url + ' ' + r.status); return r.json(); });
  const at = (id) => document.getElementById(id);
  const make = (tag, set) => Object.assign(document.createElement(tag), set);
  function homes({ plans, build }, figures) {
    // The pictures' folder stands whole in each address: scripts/tests/web-root-retired.test.js reads folder names from here.
    const TANKS = ['food', 'water', 'power', 'air'];
    // The smaller figures have a place after the point; nothing is a plain 0.
    const number = (n, places) => n.toLocaleString('en-US', { minimumFractionDigits: n ? places : 0, maximumFractionDigits: places });
    let now = plans[0], street = false;
    function tank(id, day) {
      const places = day.needs < 100 ? 1 : 0, row = make('div', { className: 'plan-tank' }), shape = make('span', { className: 'tank ' + id }), words = make('div');
      shape.style.setProperty('--full', day.needs > 0 ? Math.min(1, day.makes / day.needs) : 0);
      shape.append(make('i'));
      words.append(i18n.t('home_plans.' + id), make('span', { className: 'much', textContent: i18n.t('home_plans.' + id + '_of', { makes: number(day.makes, places), needs: number(day.needs, places) }) }));
      row.dataset.tipDesc = i18n.t('home_plans.' + id + '_hint');
      row.append(shape, words);
      return row;
    }
    function show() {
      const photo = street && now.street, picture = at('h-picture');
      picture.src = '/data/gui/pictures/' + 'home_' + now.design + (photo ? '_street.webp' : '.svg');
      picture.classList.toggle('photo', !!photo);
      at('h-views').hidden = !now.street;
      at('h-views').replaceChildren(...[['above', false], ['street', true]].map(([key, is]) => {
        const b = make('button', { type: 'button', className: 'hos-button ghost' + (street === is ? ' active' : ''), textContent: i18n.t('home_plans.' + key), onclick: () => { street = is; show(); } });
        b.setAttribute('aria-pressed', street === is);
        b.dataset.tipDesc = i18n.t('home_plans.' + key + '_hint');
        return b;
      }));
      at('h-name').textContent = i18n.t(now.name);
      at('h-line').textContent = i18n.t(now.line);
      at('h-people').textContent = i18n.tn('home_plans.people', now.people);
      const day = figures[now.design] || {};
      at('h-tanks').replaceChildren(...TANKS.filter((id) => day[id]).map((id) => tank(id, day[id])));
      for (const b of at('h-list').children) b.setAttribute('aria-pressed', b.dataset.design === now.design);
    }
    at('h-list').append(...plans.map((p) => {
      const b = make('button', { type: 'button', onclick: () => { now = p; show(); } });
      b.dataset.design = p.design;
      b.dataset.tipDesc = i18n.t('home_plans.pick_hint');
      b.append(make('img', { src: '/data/gui/pictures/' + 'home_' + p.design + '.svg', alt: '' }), i18n.t(p.name)); // the words say what it shows
      return b;
    }));
    at('h-real').onclick = () => {
      const open = at('h-books').hidden;
      at('h-books').hidden = !open;
      at('h-real').setAttribute('aria-expanded', open);
      at('h-real').classList.toggle('active', open);
      if (open && !at('h-book-list').children.length) books(build || []);
    };
    show();
    at('h-plans').hidden = false;
  }
  // The Library's own names for the books, by the slug of each one's file (web/pages/library-app.js slugOf).
  async function books(slugs) {
    const names = {};
    (function walk(x) {
      if (!x || typeof x !== 'object') return;
      if (x.file && x.title) names[String(x.file).replace(/\.md$/i, '').replace(/_/g, '-').toLowerCase()] = x.title;
      Object.values(x).forEach(walk);
    })(await json(fetch('/data/library/index.json')).then((l) => i18n.texts('library/index.json', l)).catch(() => null));
    at('h-book-list').append(...slugs.filter((s) => names[s]).map((slug) => {
      const li = make('li'), a = make('a', { href: '/library#' + slug, textContent: names[slug] });
      a.dataset.tipDesc = i18n.t('home_plans.book_hint');
      li.append(a);
      return li;
    }));
  }
  Promise.all([json(fetch('/data/homes/plans.json')), json(fetch('/data/homes/figures.json')).catch(() => ({}))])
    .then(([plans, figures]) => homes(plans, figures)).catch(() => {}); // the rest of the page stands without them
  let o;
  try {
    const res = await fetch('/data/home_outline.json');
    if (!res.ok) throw new Error(res.status);
    o = await i18n.texts('home_outline.json', await res.json()); // in the person's language
  } catch (e) {
    document.getElementById('o-loops').innerHTML = '<p class="words">' + T('home.load_error', { error: e.message }) + '</p>';
    return;
  }
  const loops = o.loops || [];
  if (o.title) document.getElementById('o-title').textContent = o.title;
  const closing = loops.filter(l => l.closes).length;
  document.getElementById('o-summary').innerHTML = T('home.outline_summary', { closed: closing, total: loops.length });
  document.getElementById('o-subtitle').textContent = o.subtitle || '';
  if (o.intro) {
    document.getElementById('o-intro').textContent = o.intro;
    document.getElementById('o-about').hidden = false;
  }

  // The two tiers of a loop (operator 2026-07-05): the bare minimum first, then the life-of-luxury
  // additions. An empty game_id is the honest "not in game yet" pill, so the luxury tier doubles
  // as the game-gap list.
  const tier = (l, t) => (l.requirements || []).filter(r => t === 'baseline' ? (!r.tier || r.tier === 'baseline') : r.tier === t);
  const missing = l => (l.requirements || []).filter(r => !r.game_id).length;
  const parts = n => esc(i18n.tn ? i18n.tn('home.parts', n) : (n + ''));
  const pill = l => l.closes
    ? '<span class="status-badge tone-success">' + T('home.outline_closes') + '</span>'
    : '<span class="status-badge tone-warning">' + T('home.outline_open') + '</span>';
  const list = lines => '<ul class="dashed">' + lines.map(s => '<li>' + esc(s) + '</li>').join('') + '</ul>';

  function reqRow(r) {
    return '<div class="req"><span class="qty">' + esc(r.qty) + ' ' + esc(r.item) + '</span> ' +
      (r.game_id ? '' : '<span class="status-badge tone-warning">' + T('home.not_in_game') + '</span>') +
      '<span class="why">' + esc(r.why) + '</span></div>';
  }

  // A loop's card, then its two detail panels (hidden until its fold buttons open them): each a
  // whole row of the grid, opening under the card's row (list-views.css, .card-detail).
  function card(l) {
    const id = esc(l.id);
    const base = tier(l, 'baseline');
    const lux = tier(l, 'luxury');
    const gap = missing(l);
    const heading = what => '<h3 class="detail-heading">' + esc(l.name) + '<span>' + T(what) + '</span></h3>';
    let takes = '';
    if (base.length) takes += '<div><div class="tier-label">' + T('home.bare_minimum') + '</div>' + base.map(reqRow).join('') + '</div>';
    if (lux.length) takes += '<div><div class="tier-label luxury">' + T('home.luxury') + '</div>' + lux.map(reqRow).join('') + '</div>';
    const how = '<div><h4>' + T('home.demand') + '</h4><p>' + esc(l.demand) + '</p><p>' + esc(l.closure_note) + '</p></div>' +
      ((l.balance || []).length ? '<div><h4>' + T('home.the_arithmetic') + '</h4>' + list(l.balance) + '</div>' : '') +
      ((l.assumptions || []).length ? '<div><h4>' + T('home.assumptions') + '</h4>' + list(l.assumptions) + '</div>' : '');
    return '<div class="card-cell" id="loop-' + id + '">' +
      '<div class="card-head"><span class="card-name">' + esc(l.name) + '</span>' + pill(l) + '</div>' +
      '<div class="card-meta">' + parts((l.requirements || []).length) +
        (gap ? ' <span class="missing">' + T('home.not_in_game_count', { n: gap }) + '</span>' : '') + '</div>' +
      '<div class="labelled"><span class="label">' + T('home.demand') + '</span><span class="clamp-3" title="' + esc(l.demand) + '">' + esc(l.demand) + '</span></div>' +
      '<button type="button" class="fold-btn" aria-expanded="false" aria-controls="how-' + id + '" data-i18n="home.how_worked_out" data-i18n-tip="home.how_worked_out_hint">' + T('home.how_worked_out') + '</button>' +
      (takes ? '<button type="button" class="fold-btn" aria-expanded="false" aria-controls="takes-' + id + '" data-i18n="home.what_it_takes" data-i18n-tip="home.what_it_takes_hint">' + T('home.what_it_takes') + '</button>' : '') +
    '</div>' +
    '<div class="card-detail" id="how-' + id + '" hidden>' + heading('home.how_worked_out') + '<div class="detail-cols">' + how + '</div></div>' +
    (takes ? '<div class="card-detail" id="takes-' + id + '" hidden>' + heading('home.what_it_takes') + '<div class="detail-cols">' + takes + '</div></div>' : '');
  }

  function table() {
    const head = ['home.col_loop', 'home.col_status', 'home.demand', 'home.bare_minimum', 'home.luxury', 'home.col_missing']
      .map(k => '<th>' + T(k) + '</th>').join('');
    const rows = loops.map(l => {
      const gap = missing(l);
      const tone = l.closes ? 'tone-success' : 'tone-warning';
      return '<tr><td class="name">' + esc(l.name) + '</td>' +
        '<td class="' + tone + '"><span class="dot"></span>' + T(l.closes ? 'home.outline_closes' : 'home.outline_open') + '</td>' +
        '<td title="' + esc(l.demand) + '">' + esc(l.demand) + '</td>' +
        '<td>' + parts(tier(l, 'baseline').length) + '</td>' +
        '<td class="tone-info">' + parts(tier(l, 'luxury').length) + '</td>' +
        '<td class="' + (gap ? 'tone-warning' : '') + '">' + gap + '</td></tr>';
    }).join('');
    return '<div class="data-table-wrap"><table class="data-table"><thead><tr>' + head + '</tr></thead><tbody>' + rows + '</tbody></table></div>';
  }

  const wrap = document.getElementById('o-loops');
  // A card's fold button opens or closes its detail panel.
  wrap.addEventListener('click', function (e) {
    const b = e.target.closest('.fold-btn');
    if (!b) return;
    const open = b.getAttribute('aria-expanded') !== 'true';
    b.setAttribute('aria-expanded', open ? 'true' : 'false');
    const panel = document.getElementById(b.getAttribute('aria-controls'));
    if (panel) panel.hidden = !open;
  });
  function draw(view) {
    wrap.innerHTML = view === 'table' ? table() : '<div class="card-grid" style="--card-min: 330px">' + loops.map(card).join('') + '</div>';
    // The summaries' words and hints are keys: fill them (and their hover hints) now.
    i18n.apply(wrap);
  }
  draw(HosViewToggle.render(document.getElementById('o-view'), 'home_outline', 'cards', draw));

  if (o.cannot_close && o.cannot_close.note) {
    document.getElementById('o-cannot-note').textContent = o.cannot_close.note;
    document.getElementById('o-cannot').hidden = false;
  }
  if (Array.isArray(o.in_game_next) && o.in_game_next.length) {
    document.getElementById('o-next-list').innerHTML = o.in_game_next.map(s => '<li>' + esc(s) + '</li>').join('');
    document.getElementById('o-next').hidden = false;
  }
  document.getElementById('o-footer').textContent = o.footer || '';
})();
