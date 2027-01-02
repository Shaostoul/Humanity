// WHERE YOU LIVE, on the website's Home page (2026-12-23): the map of the ship's homes
// (/shared/home-map.js) with everything round it that a person needs to pick one without the map: a street
// and a house number, the free homes on a street as a list, the home picked with its walk to the town
// square, and "Live here". The app's twin is src/gui/pages/home_map.rs on its Home page.
//
// It works without the game: this page signs in with the key Chat keeps in this browser
// (/shared/relay-session.js), as the Market does. Without a key the map still shows where the homes are, from
// what the server tells anybody, and the page says in a sentence how to get one.
//
// A PLACE FOR EVERYBODY (the operator, 2026-12-23): with no home free the page offers a bunk in the barracks, and
// with those full a place on the emergency transport list for the next mothership (`M.offer`). The totals say
// how many homes, bunks and people waiting there are and how fast they fill, and never a name.
//
// NOT YET OPEN (the operator, 2026-12-24): until Flood Day nobody can choose a home. While the server says so
// (`open` is not true) the map may be looked at, and the hens' sign stands where the offers would (`sign`).
// Whoever a home is held for (`held_for_you`) is told so under it, and may move there all the same.
//
// THE WIRE. Anybody may read `GET /api/ship/homes?ring=0`: the map, the barracks and the list, once a minute
// at most; a server without it has no map, and the page shows none. Signed in, the page asks `game_home_request` with the ring, and again once a minute while somebody
// looks at it (the server tells all changes together, once a minute); the server answers this person alone
// with `game_home` (crates/humanity-ship/src/starts.rs HomeAnswer). "Live here" is `game_move_home`.
//
// WHAT IT NEVER SHOWS: who lives in a home. The server says that a home is taken and not by whom
// (docs/design/ship-homes-and-logistics.md, P7), and only the fields `take` names are read.
//
// WITHOUT THE MAP. The map is a picture: a screen reader is told what is picked in a line that speaks up, and
// the street, the number, the list and the buttons do everything the map does. With the keyboard on
// the map, the arrow keys go from home to home.
(function () {
  'use strict';

  const M = window.HosHomeMap;
  const T = (key, vars) => i18n.t('home_map.' + key, vars);
  /** How many free homes the list shows at a time. */
  const LISTED = 6;
  /** How long the map takes from one stop to the next, milliseconds (none with Reduce motion on). */
  const GLIDE_MS = 420;
  /** The ring shown, by the number in a plot's id. */
  const RING = 0;
  /** How often the map is asked for again, and how long an answer may take, milliseconds. */
  const AGAIN_MS = 60000, ANSWER_MS = 10000;

  const box = document.getElementById('home-map');
  if (!box) return;

  let plan = null, st = null, mine = -1, chosen = -1, under = -1, view = null, glide = 0;
  let busy = false, waitUntil = 0, ticker = 0;
  /** What the server says of the barracks and the list, and this person's place on either; null without them. */
  let room = null;
  /** Whether the last thing asked for was a home; the answer shows beside the button pressed. */
  let askedHome = true;
  /** What was taken in the last seven days. */
  let grown = {};
  /** The home held for this person, which they do not live in, or -1. */
  let held = -1;
  /** Whether homes can be chosen at all: only once the server says so. */
  let homesOpen = false;
  /** Homes may be reset later, as the server's owner says (data/server/homes.ron may_reset): said where one is picked. */
  let mayReset = false;
  /** Whether the server has said which home is this person's, and whether they have picked one on the map. */
  let own = false, picked = false;
  /** The signed-in socket (/shared/relay-session.js), and when the map was last asked for. */
  let session = null, askedAt = 0, noAnswer = 0;
  const at = {};

  // ── The parts ───────────────────────────────────────────────────────────────

  function el(tag, cls, words) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words !== undefined) e.textContent = words;
    return e;
  }
  function button(key, cls, press, words) {
    const b = el('button', 'hos-button ' + cls, words === undefined ? T(key) : words);
    b.type = 'button';
    i18n.hint(b, 'home_map.' + key + '_hint');
    b.addEventListener('click', press);
    return b;
  }

  function build() {
    box.textContent = '';
    at.heading = el('h2', 'game-widget-title', i18n.t('where_you_live.heading'));
    box.appendChild(at.heading);
    at.sign = sign();
    box.append(at.sign, placePart());

    const bar = el('div', 'home-map-bar');
    const stops = el('div', 'view-toggle');
    stops.setAttribute('role', 'group');
    at.stops = ['stop_whole', 'stop_streets', 'stop_home'].map((key, z) => {
      const b = el('button', 'view-toggle-seg', T(key));
      b.type = 'button';
      i18n.hint(b, 'home_map.' + key + '_hint');
      b.addEventListener('click', () => goTo(z));
      stops.appendChild(b);
      return b;
    });
    bar.appendChild(stops);
    const near = button('closer', 'secondary home-map-sign', () => zoomBy(0.5), '+');
    near.setAttribute('aria-label', T('closer'));
    const far = button('further', 'secondary home-map-sign', () => zoomBy(-0.5), '\u2212');
    far.setAttribute('aria-label', T('further'));
    bar.append(far, near);
    at.home = button('find_mine', 'secondary', () => { if (mine >= 0) { choose(mine); goTo(Math.max(M.STREETS, Math.round(view.z))); } });
    bar.appendChild(at.home);
    at.totals = el('ul', 'home-map-totals');
    bar.appendChild(at.totals);
    box.appendChild(bar);

    at.growth = el('p', 'game-note home-map-growth');
    box.appendChild(at.growth);

    at.map = el('canvas', 'home-map-canvas');
    at.map.tabIndex = 0;
    at.map.setAttribute('role', 'application');
    at.map.setAttribute('aria-describedby', 'home-map-keys');
    box.appendChild(at.map);

    const cards = el('div', 'home-map-cards');
    cards.append(chosenCard(), findCard(), keyCard());
    box.appendChild(cards);
    listen();
  }

  /** The hens' sign, while homes cannot be chosen yet. Its words are words, so they translate and grow with the text. */
  function sign() {
    const c = el('div', 'home-map-closed'), board = el('div', 'home-map-board'), hens = el('img', 'home-map-hens');
    ['title', 'when', 'hens', 'snacks'].forEach((k) => board.appendChild(el('p', 'home-map-board-' + k, i18n.t('flood_day.' + k))));
    hens.src = '/data/gui/pictures/flood_day_hens.svg';
    hens.alt = i18n.t('flood_day.picture');
    c.append(board, hens);
    return c;
  }

  /** Where this person lives or waits, and what the page offers them when no home is free. */
  function placePart() {
    const c = el('div', 'home-map-place'), said = el('div');
    said.setAttribute('aria-live', 'polite');
    at.where = el('p', 'home-map-where');
    at.better = el('p', 'home-map-better');
    said.append(at.where, at.better);
    at.can = {
      take_bunk: button('take_bunk', 'primary', () => ask({ type: 'game_take_bunk' })),
      join_list: button('join_list', 'primary', () => ask({ type: 'game_transport_list', join: true })),
      leave_list: button('leave_list', 'secondary', () => ask({ type: 'game_transport_list', join: false })),
    };
    const row = el('div', 'home-map-steps');
    row.append(...Object.values(at.can));
    at.offers = row;
    at.placeSay = el('p', 'home-map-say');
    at.placeSay.setAttribute('role', 'status');
    at.placeNote = el('p', 'game-note');
    at.placeKey = noKeyPart();
    at.toHeld = button('find_held', 'secondary', () => { if (held >= 0) { choose(held); goTo(Math.max(M.STREETS, Math.round(view.z))); } });
    c.append(said, at.toHeld, at.placeNote, row, at.placeSay, at.placeKey);
    return c;
  }

  /** Without a key in this browser: how to get one, and a link to where it is made. */
  function noKeyPart() {
    const p = el('p', 'home-map-nokey'), a = el('a', 'hos-button primary', T('no_key_link'));
    a.href = '/chat';
    i18n.hint(a, 'home_map.no_key_link_hint');
    p.append(el('span', '', T('no_key')), a);
    return p;
  }

  function chosenCard() {
    const c = el('section', 'home-map-card home-map-chosen');
    at.address = el('h3', 'home-map-address');
    at.nthWords = el('p', 'home-map-line');
    at.nthWords.title = T('home_n_hint');
    at.nthNote = el('p', 'game-note', T('numbers_may_change'));
    at.state = el('p', 'home-map-state');
    at.walk = el('p', 'home-map-line');
    at.closed = el('p', 'home-map-line', i18n.t('flood_day.when'));
    // Said before "Live here" is pressed, and of a home they have (the app's chosen_card).
    at.reset = el('p', 'home-map-line home-map-reset', T('may_reset'));
    at.live = button('live_here', 'primary', liveHere);
    at.say = el('p', 'home-map-say');
    at.say.setAttribute('role', 'status');
    at.note = el('p', 'game-note', T('move_note'));
    // How long any home is kept: the rule alone, never that somebody is away (the app's chosen_card).
    at.held = el('p', 'game-note', T('held'));
    at.nokey = noKeyPart();
    c.append(at.address, at.nthWords, at.nthNote, at.state, at.walk, at.closed, at.reset, at.live, at.say, at.note, at.held, at.nokey);
    // What is picked, said aloud as it changes.
    at.aloud = el('p', 'home-map-aloud');
    at.aloud.setAttribute('aria-live', 'polite');
    c.appendChild(at.aloud);
    return c;
  }

  function field(key, id, hint) {
    const l = el('label', 'home-map-field');
    l.appendChild(i18n.hint(el('span', '', T(key)), 'home_map.' + (hint || key + '_hint')));
    const i = el('input');
    i.type = 'number'; i.min = 1; i.id = id; i.inputMode = 'numeric';
    l.appendChild(i);
    return [l, i];
  }

  function findCard() {
    const c = el('section', 'home-map-card');
    c.appendChild(el('h3', 'game-card-title', T('find')));
    const row = el('div', 'home-map-fields');
    let l;
    [l, at.street] = field('street', 'home-map-street'); row.appendChild(l);
    [l, at.number] = field('house', 'home-map-number'); row.appendChild(l);
    [l, at.nth] = field('home_number', 'home-map-nth', 'home_n_hint'); row.appendChild(l);
    at.nth.title = T('home_n_hint');
    c.appendChild(row);
    const show = (i) => { if (i >= 0) { choose(i, true); goTo(Math.max(M.STREETS, Math.round(view.z))); } };
    const go = () => show(plan ? M.plotAt(plan, Math.round(+at.street.value), Math.round(+at.number.value)) : -1);
    at.nth.addEventListener('change', () => show(plan ? M.homeNumbered(plan, Math.round(+at.nth.value)) : -1));
    at.street.addEventListener('change', go);
    at.number.addEventListener('change', go);
    // Whoever asks for a number that is not to be had is shown it all the same, and the free one nearest to it.
    at.instead = button('nearest_number', 'secondary', () => show(plan ? nearNumber() : -1), '');
    c.appendChild(at.instead);
    const step = el('div', 'home-map-steps');
    at.steps = [button('prev_free', 'secondary', () => nextFree(-1)), button('next_free', 'secondary', () => nextFree(1))];
    step.append(...at.steps);
    c.appendChild(step);
    at.listName = el('h4', 'game-sub');
    at.listName.id = 'home-map-list-name';
    at.list = el('ul', 'home-map-list');
    at.list.setAttribute('aria-labelledby', 'home-map-list-name');
    c.append(at.listName, at.list);
    return c;
  }

  /** A shared place's name, by its letter: the ship's own words for it. */
  const kind = (k) => (k === 'a' || k === 'm' ? T('kind_' + M.KINDS[k]) : i18n.t('ship_gen.shared.' + M.KINDS[k]));

  function keyCard() {
    const c = el('section', 'home-map-card home-map-key');
    c.appendChild(el('h3', 'game-card-title', T('key')));
    const list = el('ul');
    const places = { park: 'p', commons: 'c', way: 's' };
    ['free', 'taken', 'mine', 'park', 'commons', 'way', 'line', 'prize', 'shut'].forEach((k) => {
      const li = el('li', 'key-' + k, places[k] ? kind(places[k]) : T('key_' + k));
      list.appendChild(li);
      if (k === 'shut') at.keyShut = li;
      if (k === 'prize') at.keyPrize = li;
    });
    c.append(list, el('p', 'game-note', T('private')));
    const keys = el('p', 'game-note home-map-keys', T('keyboard'));
    keys.id = 'home-map-keys';
    c.appendChild(keys);
    return c;
  }

  // ── What is picked ──────────────────────────────────────────────────────────

  const addressWords = (i) => T('address', M.address(plan, i));
  /** The same with its number: "2 Street 18, home 1". */
  const homeWords = (i) => T(plan.ring ? 'address_ring_home' : 'address_home', { address: addressWords(i), ring: plan.ring + 1, n: M.homeNumber(plan, i) });
  const stateKey = (i) => ({ [M.FREE]: 'state_free', [M.TAKEN]: 'state_taken', [M.MINE]: 'state_mine', [M.SHUT]: 'state_shut', [M.PRIZE]: 'state_prize', [M.NEVER]: 'state_never' })[st[i]];
  /** Whether this person may move to home `i`: a free one, and while homes are not open only the one held for them. */
  const canHave = (i) => st[i] === M.FREE && (homesOpen || i === held);
  /** The free home whose number is nearest to the picked one's, or -1. */
  const nearNumber = () => M.nearestFreeNumber(plan, st, M.homeNumber(plan, chosen));

  /** Pick home `i`; `stay` leaves the view where it is unless the home is out of it. */
  function choose(i) {
    if (!plan || i < 0 || st[i] === M.SHARED) return;
    chosen = i;
    picked = true;
    say('');
    const m = M.middle(plan, i);
    if (view.z > 0.02) {
      const k = M.scales(plan, view), p = M.toBox(plan, view, k, m.s, m.x), edge = 40;
      if (p[0] < edge || p[1] < edge || p[0] > view.w - edge || p[1] > view.h - edge) fly({ s: m.s, x: m.x, z: view.z });
    }
    paintWords();
    paint();
    at.aloud.textContent = [addressWords(i), T('home_n', { n: M.homeNumber(plan, i) }), T(stateKey(i)), i18n.tn('home_map.walk', M.walkMinutes(plan, i))].join('. ');
  }

  function nextFree(dir) {
    const from = chosen >= 0 ? M.address(plan, chosen) : { street: 1, number: 1 };
    const i = M.nextFree(plan, st, from.street, from.number, dir);
    if (i >= 0) choose(i);
  }

  /** The answer to what was asked last, beside the button that asked. */
  function say(words, kind) {
    const [here, other] = askedHome ? [at.say, at.placeSay] : [at.placeSay, at.say];
    here.textContent = words;
    here.dataset.kind = kind || '';
    other.textContent = '';
  }
  /** Words that are read aloud when they change, and only then. */
  const put = (e, words) => { if (e.textContent !== words) e.textContent = words; };

  const many = (n) => n.toLocaleString(i18n.getLanguage());
  const waitSeconds = () => Math.max(0, Math.ceil((waitUntil - Date.now()) / 1000));

  function paintWords() {
    if (!plan) return;
    const free = M.count(st, M.FREE), homes = free + M.count(st, M.TAKEN) + M.count(st, M.MINE);
    const signed = !!session && session.state.status === 'bound', noKey = !session || session.state.status === 'no_identity';
    // Until the server has said which home is theirs, somebody signing in is told nothing of where they live.
    // While homes are not open, only what is this person's own is spoken of: the home they have and the one held for them.
    const o = (own || noKey) && (homesOpen || mine >= 0 || held >= 0) ? M.offer(room, mine >= 0, free, held >= 0) : { says: null, can: [] };
    const words = (key) => (key ? T(key, { address: mine >= 0 ? homeWords(mine) : '', held: held >= 0 ? homeWords(held) : '', n: many(room ? room.number : 0) }) : '');
    at.sign.hidden = homesOpen;
    i18n.hint(at.heading, homesOpen ? 'home_map.hint' : 'flood_day.hint');
    put(at.where, words(o.says));
    put(at.better, words(o.better));
    at.toHeld.hidden = held < 0;
    put(at.placeNote, o.note ? T(o.note) : '');
    for (const [key, b] of Object.entries(at.can)) { b.hidden = !o.can.includes(key); b.disabled = busy || !signed; }
    at.offers.hidden = noKey || !o.can.length;
    at.placeKey.hidden = !noKey || !o.can.length;
    at.home.hidden = mine < 0;
    const totals = [T('total_homes', { free: many(free), all: many(homes) })];
    if (room && room.bunks > 0) totals.push(T('total_bunks', { free: many(room.bunks_free), all: many(room.bunks) }));
    if (room && room.waiting > 0) totals.push(i18n.tn('home_map.total_waiting', room.waiting, { count: many(room.waiting) }));
    at.totals.replaceChildren(...totals.map((words) => el('li', '', words)));
    const fresh = ['homes', 'bunks', 'waiting'].filter((k) => grown[k] > 0).map((k) => i18n.tn('home_map.new_' + k, grown[k], { count: many(grown[k]) }));
    put(at.growth, fresh.length ? T('growth', { what: fresh.join(' \u00b7 ') }) : '');
    at.steps.forEach((b) => { b.disabled = free === 0; });
    at.keyShut.hidden = M.count(st, M.SHUT) === 0;
    at.keyPrize.hidden = M.count(st, M.PRIZE) === 0;
    if (chosen < 0) return;
    const a = M.address(plan, chosen), wait = waitSeconds(), is = st[chosen], can = canHave(chosen);
    const instead = is === M.FREE || is === M.MINE ? -1 : nearNumber();
    at.instead.hidden = instead < 0;
    if (instead >= 0) at.instead.textContent = T('nearest_number', { n: M.homeNumber(plan, instead) });
    at.nthNote.hidden = homesOpen || plan.fixed;
    at.address.textContent = addressWords(chosen);
    at.nthWords.textContent = T('home_n', { n: M.homeNumber(plan, chosen) });
    at.state.textContent = T(stateKey(chosen));
    at.state.dataset.state = stateKey(chosen).slice(6);
    at.walk.textContent = i18n.tn('home_map.walk', M.walkMinutes(plan, chosen));
    at.reset.hidden = !mayReset || !(can || is === M.MINE);
    at.live.hidden = !can || noKey;
    at.live.disabled = busy || wait > 0 || !signed;
    at.note.textContent = wait > 0 ? i18n.tn('home_map.wait', wait) : T(mine >= 0 ? 'move_note' : 'first_note');
    // Moving is only spoken of where it can be done, and how long a home is kept where one is held or offered.
    at.held.hidden = noKey || !(can || is === M.MINE);
    at.note.hidden = at.held.hidden || !(homesOpen || wait > 0);
    at.closed.hidden = homesOpen || can || is !== M.FREE;
    at.nokey.hidden = !noKey || !can;
    at.street.max = plan.streets; at.number.max = plan.numbers;
    at.street.value = a.street; at.number.value = a.number; at.nth.value = M.homeNumber(plan, chosen);
    const listed = M.freeOnStreet(plan, st, a.street, a.number, LISTED);
    at.listName.textContent = T(listed.length ? 'free_on' : 'none_free_on', { n: a.street });
    at.list.textContent = '';
    listed.forEach((i) => {
      const b = el('button', 'home-map-row');
      b.type = 'button';
      b.setAttribute('aria-pressed', i === chosen ? 'true' : 'false');
      b.append(el('b', '', addressWords(i)), el('span', '', i18n.tn('home_map.walk', M.walkMinutes(plan, i))));
      b.addEventListener('click', () => choose(i));
      const li = el('li');
      li.appendChild(b);
      at.list.appendChild(li);
    });
    const label = T('map_label', { free: many(free), all: many(homes), where: at.where.textContent || (homesOpen ? '' : i18n.t('flood_day.when')) });
    at.map.setAttribute('aria-label', label);
  }

  // ── The map ─────────────────────────────────────────────────────────────────

  let look = null;
  function colours() {
    const css = getComputedStyle(document.documentElement), get = (n) => css.getPropertyValue(n).trim();
    const rgb = (n) => { const c = document.createElement('canvas').getContext('2d'); c.fillStyle = get(n); c.fillRect(0, 0, 1, 1); return c.getImageData(0, 0, 1, 1).data; };
    return {
      space: get('--map-space'), free: get('--map-home-free'), taken: get('--map-home-taken'), mine: get('--map-home-yours'), green: get('--map-home-park'),
      commons: get('--map-home-shared'), way: get('--map-reference'), line: get('--map-home-street'), quiet: get('--map-label-minor'), label: get('--map-label'),
      halo: get('--map-label-halo'), cloudA: rgb('--map-home-cloud'), cloudB: rgb('--map-home-cloud-2'), font: getComputedStyle(document.body).fontFamily,
    };
  }
  /** Reduce motion, the person's own switch or their device's (shared/accessibility.js puts either on the page). */
  const still = () => document.documentElement.hasAttribute('data-reduced-motion');

  function size() {
    const w = Math.max(240, box.clientWidth), narrow = w < 620;
    const h = narrow ? Math.round(Math.min(620, Math.max(380, innerHeight * 0.62))) : Math.round(Math.min(620, Math.max(340, w * 0.31)));
    const keep = view;
    view = M.makeView(plan, w, h);
    if (keep) { view.s = keep.s; view.x = keep.x; view.z = keep.z; }
    M.settle(plan, view);
    const d = window.devicePixelRatio || 1;
    at.map.style.height = h + 'px';
    at.map.width = Math.round(w * d); at.map.height = Math.round(h * d);
  }

  let due = 0;
  function paint() {
    if (due || !plan) return;
    due = requestAnimationFrame(() => {
      due = 0;
      const d = window.devicePixelRatio || 1, g = at.map.getContext('2d');
      g.setTransform(d, 0, 0, d, 0, 0);
      M.draw(g, plan, st, view, look, { main: i18n.t('ship_zones.spine'), square: T('square'), mine: T('find_mine'), front: T('front'), street: (n) => i18n.t('ship_zones.street_n', { n }), kind }, { mine, chosen, under });
      // One finger moves the map once it is closer; on the whole ring it still moves the page.
      at.map.style.touchAction = view.z > 0.02 ? 'none' : 'pan-y';
      at.stops.forEach((b, z) => b.setAttribute('aria-pressed', Math.round(view.z) === z ? 'true' : 'false'));
    });
  }

  function fly(to) {
    cancelAnimationFrame(glide);
    if (still()) { Object.assign(view, to); M.settle(plan, view); paint(); return; }
    const from = { s: view.s, x: view.x, z: view.z }, ds = M.round(plan, to.s - from.s), t0 = performance.now();
    const tick = (now) => {
      const t = Math.min(1, (now - t0) / GLIDE_MS), e = t * t * (3 - 2 * t);
      view.s = from.s + ds * e; view.x = from.x + (to.x - from.x) * e; view.z = from.z + (to.z - from.z) * e;
      const z = view.z;
      if (z <= 0.001 && t < 1) view.z = 0.002;
      M.settle(plan, view);
      paint();
      if (t < 1) glide = requestAnimationFrame(tick);
    };
    glide = requestAnimationFrame(tick);
  }

  /** Go to one of the map's three stops, round the home picked. */
  function goTo(z) {
    if (!plan) return;
    if (z === M.WHOLE) { fly({ s: 0, x: plan.L / 2, z: 0 }); return; }
    const m = chosen >= 0 ? M.middle(plan, chosen) : { s: view.s, x: view.x };
    fly({ s: m.s, x: m.x, z });
  }

  /** Closer or further by `dz`, keeping the point `px`,`py` of the map where it is (the home picked without one). */
  function zoomBy(dz, px, py) {
    if (!plan) return;
    const z = Math.min(M.ONE, Math.max(M.WHOLE, view.z + dz));
    if (px === undefined) {
      const m = chosen >= 0 && view.z < 0.02 ? M.middle(plan, chosen) : { s: view.s, x: view.x };
      fly({ s: z === 0 ? 0 : m.s, x: m.x, z });
      return;
    }
    const was = M.toRing(plan, view, px, py);
    view.z = z;
    const now = M.toRing(plan, view, px, py);
    view.s += M.round(plan, was.s - now.s); view.x += was.x - now.x;
    M.settle(plan, view);
    paint();
  }

  function listen() {
    const c = at.map, down = new Map();
    let moved = 0, pinch = 0;
    const where = (e) => { const r = c.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
    c.addEventListener('pointerdown', (e) => {
      if (!plan) return;
      down.set(e.pointerId, where(e));
      moved = 0;
      if (down.size === 2) { const [a, b] = Array.from(down.values()); pinch = Math.hypot(a[0] - b[0], a[1] - b[1]); }
    });
    c.addEventListener('pointermove', (e) => {
      if (!plan) return;
      const p = where(e), was = down.get(e.pointerId);
      if (!was) {
        const u = M.plotUnder(plan, view, p[0], p[1]), now = u >= 0 && st[u] !== M.SHARED ? u : -1;
        if (now !== under) { under = now; paint(); }
        c.style.cursor = view.z < 0.5 ? 'zoom-in' : now >= 0 ? 'pointer' : 'grab';
        return;
      }
      down.set(e.pointerId, p);
      if (down.size === 2) {
        const [a, b] = Array.from(down.values()), d = Math.hypot(a[0] - b[0], a[1] - b[1]);
        if (pinch > 0 && d > 0) zoomBy(Math.log2(d / pinch) * 0.55, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
        pinch = d; moved = 99;
        return;
      }
      moved += Math.hypot(p[0] - was[0], p[1] - was[1]);
      if (view.z <= 0.02 || moved < 4) return;
      try { c.setPointerCapture(e.pointerId); } catch (x) { /* the finger has gone */ }
      const a = M.toRing(plan, view, was[0], was[1]), b = M.toRing(plan, view, p[0], p[1]);
      view.s += M.round(plan, a.s - b.s); view.x += a.x - b.x;
      M.settle(plan, view);
      paint();
    });
    const up = (e) => {
      const p = down.get(e.pointerId);
      down.delete(e.pointerId);
      if (!p || !plan || e.type === 'pointercancel' || moved >= 6) return;
      press(p[0], p[1]);
    };
    c.addEventListener('pointerup', up);
    c.addEventListener('pointercancel', up);
    c.addEventListener('pointerleave', () => { if (under >= 0) { under = -1; paint(); } });
    // The wheel moves the page, unless the map has the keyboard or Ctrl is held (a trackpad's pinch).
    c.addEventListener('wheel', (e) => {
      if (!plan || !(e.ctrlKey || document.activeElement === c)) return;
      e.preventDefault();
      const p = where(e);
      zoomBy(-Math.sign(e.deltaY) * 0.15, p[0], p[1]);
    }, { passive: false });
    c.addEventListener('keydown', key);
    new ResizeObserver(() => { if (plan) { size(); paint(); } }).observe(box);
  }

  /** A click or a tap: far off, the streets there and the free home nearest it; closer, the home itself. */
  function press(px, py) {
    if (view.z < 0.5) {
      const r = M.toRing(plan, view, px, py), i = M.nearestFree(plan, st, r.s, r.x);
      if (i >= 0) { choose(i); const m = M.middle(plan, i); fly({ s: m.s, x: m.x, z: M.STREETS }); }
      return;
    }
    const i = M.plotUnder(plan, view, px, py);
    if (i >= 0) choose(i);
  }

  function key(e) {
    if (!plan || e.ctrlKey || e.altKey || e.metaKey) return;
    // On the whole ring a press goes a neighbourhood at a time, closer one home.
    const far = view.z < 0.5, round_ = far ? 12 : 1, along = far ? 8 : 1, tall = view.tall;
    const from = chosen >= 0 ? chosen : M.nearestSquare(plan, st);
    const walk = { ArrowLeft: tall ? [0, -along] : [-round_, 0], ArrowRight: tall ? [0, along] : [round_, 0], ArrowUp: tall ? [-round_, 0] : [0, -along], ArrowDown: tall ? [round_, 0] : [0, along] }[e.key];
    if (walk) choose(M.step(plan, st, from, walk[0], walk[1]));
    else if (e.key === '+' || e.key === '=') zoomBy(0.5);
    else if (e.key === '-') zoomBy(-0.5);
    else if (e.key === 'Enter') goTo(Math.min(M.ONE, Math.round(view.z) + 1));
    else if (e.key === 'Escape' && view.z > 0.02) goTo(Math.max(M.WHOLE, Math.round(view.z) - 1));
    else if (e.key === 'n' || e.key === 'N') nextFree(1);
    else return;
    e.preventDefault();
  }

  // ── The server ──────────────────────────────────────────────────────────────


  /** The ring's plan as the server says it, or null when it is not one. */
  function readMap(m) {
    if (!m || typeof m !== 'object' || typeof m.kinds !== 'string' || !Array.isArray(m.squares) || !m.squares.length) return null;
    const over = ['rows', 'cols', 'block', 'along_m', 'around_m', 'path_m'].every((k) => Number.isFinite(m[k]) && m[k] > 0);
    const hall = Array.isArray(m.hall_m) && m.hall_m.length === 2 && m.hall_m.every(Number.isFinite);
    const written = m.written === undefined || (Array.isArray(m.written) && m.written.length === m.kinds.length && m.written.every((v) => Number.isInteger(v) && v >= 0));
    return over && hall && written && Number.isFinite(m.cross_m) && m.kinds.length === m.rows * m.cols && m.squares.every((q) => Array.isArray(q) && q[0] >= 0 && q[0] < m.rows && q[1] >= 0 && q[1] < m.cols) ? m : null;
  }

  /** A whole number of the server's, or 0. */
  const n = (v) => (Number.isInteger(v) && v > 0 ? v : 0);
  /** The barracks and the transport list as the server says them, or null on a server with neither. */
  function readRoom(r) {
    if (!r || typeof r !== 'object') return null;
    return { bunks: n(r.bunks), bunks_free: n(r.bunks_free), waiting: n(r.waiting), bunk: r.bunk === true, number: n(r.number) };
  }

  /**
   * The server's answer: the map when it was asked for, this person's home, and what the last ask came to.
   * `anybody`: it is what anybody may read, so it knows nothing of this person.
   */
  function take(msg, anybody) {
    const m = readMap(msg.map), first = !plan;
    if (m) plan = M.makePlan(m);
    if (!plan) return;
    // Two refusals say nothing of a home, so what is shown stays (home_plots.rs refused_alone).
    if (msg.refused !== 'again' && msg.refused !== 'no_ship') {
      mine = msg.plot ? M.plotOfId(plan, msg.plot.id) : -1;
      held = M.plotOfId(plan, msg.held_for_you);
      room = readRoom(msg.room);
      waitUntil = Date.now() + (msg.wait_s > 0 ? msg.wait_s : 0) * 1000;
      grown = Object.fromEntries(['homes', 'bunks', 'waiting'].map((k) => [k, n((msg.new_7_days || {})[k])]));
    }
    // An answer that says nothing of homes does not say this either (starts.rs HomeAnswer `open`).
    if (typeof msg.open === 'boolean') { homesOpen = msg.open; mayReset = msg.may_reset === true; }
    own = own || !anybody;
    st = M.states(plan, mine);
    // The map comes by itself once a minute; a move's answer says that it moved, or why not.
    if (busy && (msg.moved === true || msg.refused || !askedHome)) {
      answered();
      // The seconds left count down in the card's note, and the sign says that homes are not open: those are only spoken.
      if (['too_soon', 'not_open'].includes(msg.refused)) { say(''); at.aloud.textContent = refusedWords(msg); }
      else if (msg.refused) say(refusedWords(msg), 'no');
      else if (!askedHome) say('', 'yes');
      else {
        const words = [T('moved', { address: homeWords(mine) })], went = msg.went;
        // Said this once: somebody whose old home went while they were away has their things back (the app's `went_words`).
        if (went && typeof went === 'object') words.push(i18n.t('where_you_live.' + (went.days ? 'went' : 'moved') + '_new' + (went.kept ? '_kept' : ''), { days: Number(went.days) || 0 }));
        if (mayReset) words.push(T('may_reset_short'));
        say(words.reduce((first, second) => i18n.t('common.two_sentences', { first, second })), 'yes');
      }
    }
    if (chosen < 0 || (!picked && Math.max(mine, held) >= 0)) chosen = mine >= 0 ? mine : held >= 0 ? held : M.nearestSquare(plan, st);
    box.hidden = false;
    if (first) { look = colours(); size(); }
    tip();
    paintWords();
    paint();
    tickWait();
  }

  /** The page's tip speaks of the map only once there is one, and of picking a home once that is open. */
  function tip() {
    const e = document.querySelector('.eli5-simple');
    if (!e) return;
    const key = homesOpen ? 'home_map.tip' : 'flood_day.tip';
    e.setAttribute('data-i18n', key);
    put(e, i18n.t(key));
  }

  /** Why the server did not do it, in this site's words; one it has no words for as the server says it. */
  function refusedWords(msg) {
    if (msg.refused === 'not_open') return i18n.t('flood_day.when');
    if (msg.refused === 'too_soon') return i18n.tn('where_you_live.refused_too_soon', Math.max(1, waitSeconds()));
    if (['not_a_home', 'taken', 'no_ship', 'full', 'home_free', 'no_bunk', 'bunk_free'].includes(msg.refused)) return i18n.t('where_you_live.refused_' + msg.refused);
    return msg.refused !== 'again' && typeof msg.message === 'string' && msg.message ? msg.message : i18n.t('where_you_live.refused_again');
  }

  /** The wait counts down on the screen, and is not read out each second. */
  function tickWait() {
    clearInterval(ticker);
    if (waitSeconds() <= 0) return;
    ticker = setInterval(() => { if (waitSeconds() <= 0) clearInterval(ticker); paintWords(); }, 1000);
  }

  function liveHere() {
    if (chosen < 0 || !canHave(chosen)) return;
    ask({ type: 'game_move_home', plot: M.idOf(plan, chosen) });
  }

  /** Ask the server for a home, a bunk or a place on the list, one at a time. */
  function ask(frame) {
    if (busy || !session) return;
    askedHome = frame.type === 'game_move_home';
    busy = true;
    say(T('asking'));
    paintWords();
    session.send(frame);
    noAnswer = setTimeout(() => { answered(); say(i18n.t('where_you_live.refused_again'), 'no'); paintWords(); }, ANSWER_MS);
  }
  function answered() {
    busy = false;
    clearTimeout(noAnswer);
  }

  // ── The server ──────────────────────────────────────────────────────────────

  /** Ask for the map, at most once a minute and only while somebody looks at the page. */
  function askMap() {
    if (document.hidden || Date.now() - askedAt < AGAIN_MS - 1000) return;
    askedAt = Date.now();
    if (session && session.state.status === 'bound') session.send({ type: 'game_home_request', ring: RING });
    else if (!own) readOpen();
  }

  /** What anybody may read without signing in. No such page on the server (404) means it has no map. */
  async function readOpen() {
    let said = null;
    try {
      const r = await fetch('/api/ship/homes?ring=' + RING);
      if (r.ok) said = await r.json();
    } catch (e) { /* asked again in a minute */ }
    if (said && typeof said === 'object' && !own) take(said, true);
  }

  function frame(m) {
    // The game's private answers come inside a system message, as in Chat.
    if (!m || m.type !== 'system' || typeof m.message !== 'string' || !m.message.startsWith('__game__:')) return;
    let game;
    try { game = JSON.parse(m.message.slice('__game__:'.length)); } catch (e) { return; }
    if (!game || typeof game !== 'object') return;
    if (game.type === 'game_home') take(game);
    else if (game.type === 'game_join_denied' && busy) {
      answered();
      say(typeof game.message === 'string' ? game.message : i18n.t('where_you_live.refused_again'), 'no');
      paintWords();
    }
  }

  /** Sign in with the key Chat keeps in this browser. */
  function signIn() {
    if (typeof window.createRelaySession !== 'function') return;
    session = window.createRelaySession({
      getIdentity: async () => { try { return await window.getPqIdentity(); } catch (e) { return null; } },
      signBytes: (secret, bytes) => window.pqSignMessage(secret, bytes),
      WebSocket: window.WebSocket, location: window.location, storage: window.localStorage,
    });
    let was = '';
    session.subscribe((ev, state) => {
      if (ev.type === 'frame') { frame(ev.msg); return; }
      if (state.status === was) return;
      was = state.status;
      if (was === 'bound') { askedAt = 0; askMap(); }
      if (was === 'refused') say(state.refusal, 'no');
      paintWords();
    });
    session.start();
  }

  build();
  // Nothing to see until the server has said where the homes are.
  box.hidden = true;
  // For the tests and the pictures: an answer as the server sends it.
  window.YourHomeMap = { take, goTo, choose: (street, number) => choose(M.plotAt(plan, street, number)), signedIn(yes, send) { session = yes ? { state: { status: 'bound' }, send: send || (() => {}) } : null; paintWords(); }, get view() { return view; } };
  signIn();
  askMap();
  setInterval(askMap, AGAIN_MS);
  document.addEventListener('visibilitychange', askMap);
})();
