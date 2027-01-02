#!/usr/bin/env node
// THE WEBSITE'S EXAMPLE OF THE GAME, from the game's own data (2026-12-19, for the example Play page;
// the example of Play's pages since 2026-12-20, top-menu-and-game-pages.md section 10).
//
// The operator, looking at united-humanity.us/play on his TV that day: "The play page on the web
// looks, weird. I see the four columns but, we don't really have any gear or inventory for the home.
// Let's fill things out. Furniture, cutlery, machines, etc. We can do an example version on the web
// since people can't really play through the web."
//
// So the website's pages of Play (Avatar: web/pages/avatar.html, avatar-app.js; Your home:
// web/pages/your-home.html, your-home-app.js; both drawn by web/shared/game-example.js) show the desktop's
// as an example: a new character of the default start, read here from the files the game reads, never a
// list copied by hand. This writes data/game_example.json (the deploy sends every *.json under
// data/ to the website's /data/):
//
//   avatar_layout     data/gui/avatar.ron: the columns, their sections and the least width of a
//              column, as the desktop lays out its Avatar page (src/gui/pages/avatar.rs)
//   your_home_layout  data/gui/your_home.ron: the widgets shown, in order, with their pictures, the
//              sections Your things holds and the least width of a card, as the desktop lays out its Home page
//              (src/gui/pages/your_home.rs)
//   colony_layout  data/gui/colony.json: the widgets shown, in order, with their pictures, and the
//              least width of a card, as the desktop lays out its Colony page (src/gui/pages/colony.rs)
//   colony_plant   data/ship_power.ron: what one of the colony's reactors is, its megawatts and the homes that share it
//   colonies   data/colonies/*.json (2026-12-21, docs/design/colonies.md): every colony in the
//              desktop switch's order, each with its name and line keys, its kind, whether it is
//              yours, the shown widgets that fit it, and a planet colony's facts read from its
//              planet file (data/planets/earth.ron for Earth)
//   start      data/homes/starts.ron, the default start: its name, its sentence, its household
//   vitals     a new body's needs (crates/humanity-core/src/ecs/components.rs, `Health` and
//              `Vitals` defaults: Rust, so read out of the source and refused loudly if not found)
//   carry      the start's kit weighed in data/items.csv against the backpack's 50 kg and 65 L
//              (crates/humanity-systems/src/inventory/mod.rs, the same way)
//   slots      data/inventory/equipment_slots.json
//   pack       the start's kit, each item named and weighed from data/items.csv, with its picture (`pic`, and `mark` for the
//              small one in the corner: file names under assets/emoji/, lib/item-pictures.js), as in storage
//   home       the start's household (data/machines/<file>, home_cell.ron for the homestead) over
//              the one catalog (data/machines/catalog.ron): every placed piece of furniture and
//              every machine, counted by the room it stands in (room names from the design,
//              data/homes/shipped/<design>.ron, and the pod, data/ship/home_pod.ron)
//   storage    the start's storage (data/places/seed.json): the home's rooms and what each keeps
//   garden     the household's growing machines (category Food) in its greenhouses
//   asteroids  data/asteroids/belt.ron, what a new world starts with to mine, each with its kind of rock
//              and the drone's one load of it (data/asteroids/rock.ron, data/mining/drones.ron)
//   vehicles   the storage file's vehicles
//   quest      the start's opening quest (data/quests/*.ron)
//   fleet      what the fleet's ledger counts (data/ship/fleet_ledger.ron)
//   skills     every skill of the base set by family, in the families' order (data/skills/families.json,
//              skills.csv): a new character has practised none, so each is Untrained
//
//   node scripts/gen-game-example.js           write data/game_example.json
//   node scripts/gen-game-example.js --check   exit 1 when it differs from what the data gives (CI)
//
// Tested in scripts/tests/game-example.test.js.
'use strict';

const fs = require('fs');
const path = require('path');
const { parseRon } = require('./lib/ron-read.js');
const HF = require('./lib/home-furniture.js');
const { rockBook, makes } = require('./lib/rock.js');
const { pictures: itemPictures } = require('./lib/item-pictures.js');

const ROOT = path.join(__dirname, '..');
const OUT = path.join('data', 'game_example.json');

const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');

/** data/items.csv: { id: { name, category, subcategory, kg, l } }. */
function readItems(text) {
  const rows = text.split(/\r?\n/).filter((l) => l.trim() && !l.startsWith('#'));
  const header = rows.shift().split(',');
  const at = (k) => header.indexOf(k);
  const [iId, iName, iCat, iSub, iKg, iL] = ['id', 'name', 'category', 'subcategory', 'weight_kg', 'volume_l'].map(at);
  const out = {};
  for (const line of rows) {
    const p = line.split(',');
    // The description may hold commas; volume_l is the last column.
    out[p[iId]] = { name: p[iName], category: p[iCat], subcategory: p[iSub], kg: Number(p[iKg]) || 0, l: Number(p[p.length - 1]) || 0 };
    if (iL !== header.length - 1) throw new Error('data/items.csv: volume_l is no longer the last column; read it by its place');
  }
  return out;
}

/** A number out of a Rust source by a pattern, or a loud refusal naming the file and the pattern. */
function rustNumber(file, re) {
  const m = re.exec(read(file));
  if (!m) throw new Error(`${file}: ${re} found nothing; the source moved, so update scripts/gen-game-example.js`);
  return Number(m[1]);
}

/** A field of a Rust `impl Default for <name>` block, as a number. */
function rustDefault(file, name, field) {
  const text = read(file);
  const at = text.indexOf(`impl Default for ${name} {`);
  if (at < 0) throw new Error(`${file}: no \`impl Default for ${name}\`; update scripts/gen-game-example.js`);
  const block = text.slice(at, text.indexOf('\n}', at));
  const m = new RegExp(`\\b${field}:\\s*([\\d.]+)`).exec(block);
  if (!m) throw new Error(`${file}: ${name}'s default has no ${field}; update scripts/gen-game-example.js`);
  return Number(m[1]);
}

const round = (v, places = 2) => Math.round(v * 10 ** places) / 10 ** places;

/** The room labels of a design or pod file: { id: { label, type } }. */
function roomsOf(text) {
  const out = {};
  const re = /\(id:\s*"([^"]+)",[^\n]*?label:\s*"([^"]+)"(?:,\s*room_type:\s*Some\("([^"]+)"\))?/g;
  let m;
  while ((m = re.exec(text))) out[m[1]] = { label: m[2], type: m[3] || '' };
  return out;
}

/** One storage place as the page shows it: its label, its items (named and weighed), its places. */
function place(node, items, pictures) {
  const out = { label: node.label, kind: node.kind };
  if (node.where_you_live) out.where_you_live = true;
  else if (node.location) out.location = node.location;
  const things = [];
  const kids = [];
  for (const c of node.children || []) {
    if (c.kind === 'item') {
      const def = c.item ? items[c.item] : null;
      if (c.item && !def) throw new Error(`the storage holds '${c.item}', which data/items.csv does not define`);
      const qty = c.qty || 1;
      const t = { name: def ? def.name : c.label, qty, ...pictures.of(c.item || c.label, def) };
      if (def) {
        t.id = c.item;
        t.kg = round(def.kg * qty);
      }
      things.push(t);
    } else {
      kids.push(place(c, items, pictures));
    }
  }
  if (things.length) out.items = things;
  if (kids.length) out.children = kids;
  return out;
}

function build() {
  const items = readItems(read('data', 'items.csv'));
  const pictures = itemPictures();

  // The desktop's Avatar columns, and Your home's widgets (the ones shown, in the file's order).
  const lay = parseRon(read('data', 'gui', 'avatar.ron'));
  // (Without the picture of you: the game draws it of a character in a world, and a browser has neither.)
  const avatarLayout = { column_width: lay.column_width, columns: lay.columns.map((c) => ({ title: c.title, hint: c.hint, sections: c.sections.filter((s) => s !== 'picture') })) };
  const homeLay = parseRon(read('data', 'gui', 'your_home.ron'));
  const shownHome = homeLay.widgets.filter((w) => w.show);
  const yourHomeLayout = {
    card_width: homeLay.card_width,
    widgets: shownHome.map((w) => w.id),
    // Each shown widget's picture, for its heading (the desktop's `Layout::icon`).
    icons: Object.fromEntries(shownHome.filter((w) => w.icon).map((w) => [w.id, w.icon])),
    things: homeLay.things,
  };

  // Colony's widgets (the ones shown, in the file's order) and the colony's power plant.
  const colonyLay = JSON.parse(read('data', 'gui', 'colony.json'));
  const shownColony = colonyLay.widgets.filter((w) => w.show !== false);
  const colonyLayout = {
    card_width: colonyLay.card_width,
    widgets: shownColony.map((w) => w.id),
    icons: Object.fromEntries(shownColony.filter((w) => w.icon).map((w) => [w.id, w.icon])),
  };
  const plant = parseRon(read('data', 'ship_power.ron'));
  if (typeof plant.reactor !== 'string' || !(plant.electric_watts > 0) || !(plant.homes_a_reactor >= 1)) throw new Error('data/ship_power.ron: no reactor name, electric_watts or homes_a_reactor');
  const colonyPlant = { reactor: plant.reactor, mw: Math.round(plant.electric_watts / 1e6), homes: plant.homes_a_reactor };
  colonyLayout.wide = shownColony.filter((w) => w.wide === true).map((w) => w.id);
  const colonies = colonyList(colonyLayout.widgets);

  // The default start.
  const starts = parseRon(read('data', 'homes', 'starts.ron'));
  const start = starts.starts.find((s) => s.id === starts.default);
  if (!start) throw new Error('data/homes/starts.ron names no default start among its starts');
  const household = start.households[0];

  // A new body's needs, and the backpack it carries.
  const comps = 'crates/humanity-core/src/ecs/components.rs';
  const need = (field) => ({ value: rustDefault(comps, 'Vitals', field), max: rustDefault(comps, 'Vitals', `${field}_max`) });
  const vitals = {
    health: { value: rustDefault(comps, 'Health', 'current'), max: rustDefault(comps, 'Health', 'max') },
    satiation: need('satiation'),
    hydration: need('hydration'),
    energy: need('energy'),
    oxygen: need('oxygen'),
  };
  const inv = 'crates/humanity-systems/src/inventory/mod.rs';
  const kgMax = rustNumber(inv, /\bweight_capacity:\s*([\d.]+)/);
  const lMax = rustNumber(inv, /fn default_volume_capacity\(\)\s*->\s*f32\s*\{\s*([\d.]+)/);
  const pack = start.kit.map(([id, qty]) => {
    const def = items[id];
    if (!def) throw new Error(`the ${start.id} start's kit holds '${id}', which data/items.csv does not define`);
    return { id, name: def.name, qty, kg: round(def.kg * qty), ...pictures.of(id, def) };
  });
  const carry = {
    kg: round(start.kit.reduce((a, [id, q]) => a + items[id].kg * q, 0), 1),
    kg_max: kgMax,
    l: round(start.kit.reduce((a, [id, q]) => a + items[id].l * q, 0), 1),
    l_max: lMax,
  };

  const slots = JSON.parse(read('data', 'inventory', 'equipment_slots.json')).slots.map((s) => ({ id: s.id, label: s.label, pic: pictures.file(pictures.book.slots[s.id]) }));

  // The household's furniture and machines, by room.
  const homeFile = path.join('data', 'machines', household.machines);
  const homeText = read(homeFile);
  const shipped = HF.readMachineHome(homeText, { catalog: HF.readCatalog(read('data', 'machines', 'catalog.ron')) });
  const kinds = { ...HF.readKinds(read('data', 'machines', 'catalog.ron'), [['machines', false], ['furniture', true]]), ...HF.readKinds(homeText, [['overrides', false]]) };
  const rooms = { ...roomsOf(read('data', 'homes', 'shipped', `${start.design}.ron`)), ...roomsOf(read('data', 'ship', 'home_pod.ron')) };
  const homeRooms = [];
  const garden = [];
  for (const p of shipped.placements) {
    const k = kinds[p.machine];
    if (!k) continue; // The game leaves out a row whose type the catalog lacks (MachineHome::placements).
    const room = rooms[p.room] || { label: p.room, type: '' };
    // The greenhouses' growing machines are the Garden's; everything else is the home's.
    if (room.type === 'hydroponics' && k.category === 'Food') {
      let g = garden.find((x) => x.room === room.label && x.label === k.label);
      if (!g) garden.push((g = { room: room.label, label: k.label, count: 0 }));
      g.count++;
      continue;
    }
    let r = homeRooms.find((x) => x.zone === p.zone && x.room === room.label);
    if (!r) homeRooms.push((r = { zone: p.zone, room: room.label, things: [] }));
    let t = r.things.find((x) => x.label === k.label);
    if (!t) r.things.push((t = { label: k.label, kind: k.furniture ? 'furniture' : 'machine', category: k.category, count: 0 }));
    t.count++;
  }
  // The house's rooms first, then the pod's and any other zone's, each in the file's order.
  homeRooms.sort((a, b) => (a.zone === 'home' ? 0 : 1) - (b.zone === 'home' ? 0 : 1));

  // The storage the start's home holds, and its vehicles.
  const seed = JSON.parse(read('data', start.storage));
  const homeEntity = seed.entities.find((e) => e.kind === 'building');
  if (!homeEntity) throw new Error(`${start.storage} has no building (the home) among its entities`);
  const storage = place(homeEntity, items, pictures);
  const vehicles = seed.entities.filter((e) => e.kind === 'vehicle').map((v) => place(v, items, pictures));

  // What a new world starts with to mine: the rock, and what one trip of the drone brings home as.
  const book = rockBook();
  const loadKg = parseRon(read('data', 'mining', 'drones.ron')).drones[0].payload_kg;
  const belt = parseRon(read('data', 'asteroids', 'belt.ron'));
  const asteroids = belt.asteroids.map((a) => {
    const kind = book.kinds.find((k) => k.id === a.kind);
    if (!kind) throw new Error(`${a.name} is of kind '${a.kind}', which data/asteroids/rock.ron does not have`);
    return {
      name: a.name,
      words: kind.words,
      across_m: a.diameter_m,
      load_kg: loadKg,
      makes: makes(book, kind, loadKg * 1000, (id) => (/_g$/.test(id) ? 1 : items[id].kg * 1000)).map(([id, qty]) => ({ id, name: items[id].name, qty })),
    };
  });

  // The opening quest.
  let quest = null;
  if (start.opening) {
    for (const f of fs.readdirSync(path.join(ROOT, 'data', 'quests')).filter((n) => n.endsWith('.ron')).sort()) {
      const q = parseRon(read('data', 'quests', f)).find((x) => x.id === start.opening);
      if (q) {
        const title = (id) => id.split('_').map((w) => w[0].toUpperCase() + w.slice(1)).join(' ');
        quest = {
          name: q.name,
          description: q.description,
          steps: q.steps.map((s) => s.description),
          rewards: (q.rewards || []).map(([id, n]) => ({ id, name: (items[id] || { name: id }).name, qty: n })),
          xp: (q.xp_rewards || []).map(([skill, n]) => ({ skill: title(skill), amount: n })),
        };
        break;
      }
    }
    if (!quest) throw new Error(`the ${start.id} start's opening '${start.opening}' is in no data/quests/*.ron`);
  }

  // What the fleet's ledger counts.
  const ledger = parseRon(read('data', 'ship', 'fleet_ledger.ron'));
  const fleet = ledger.kinds.map((k) => ({ label: k.label, used: k.direction === 'Used' }));

  // Every skill by family (the page sorts each family's skills by their names in its language).
  const families = JSON.parse(read('data', 'skills', 'families.json')).families.map((f) => f.id);
  const skillRows = read('data', 'skills', 'skills.csv').split(/\r?\n/).filter((l) => l.trim() && !l.startsWith('#'));
  const skillHeader = skillRows.shift().split(',');
  const [idAt, familyAt] = [skillHeader.indexOf('id'), skillHeader.indexOf('family')];
  if (idAt < 0 || familyAt < 0) throw new Error('data/skills/skills.csv: no id or family column');
  const skillList = skillRows.map((l) => l.split(',')).map((c) => ({ id: c[idAt], family: c[familyAt] }));
  for (const s of skillList) if (!families.includes(s.family)) throw new Error(`skill '${s.id}' names family '${s.family}', which data/skills/families.json does not list`);
  const skills = families.map((family) => ({ family, skills: skillList.filter((s) => s.family === family).map((s) => s.id) })).filter((f) => f.skills.length);

  return {
    _comment: 'GENERATED by scripts/gen-game-example.js from the game\'s data (the header there names each source). Do not edit: change the data and run it again. The website\'s pages of Play show it as an example (web/shared/game-example.js draws it for web/pages/avatar-app.js and your-home-app.js; colony-app.js draws Colony\'s).',
    avatar_layout: avatarLayout,
    your_home_layout: yourHomeLayout,
    colony_layout: colonyLayout,
    colony_plant: colonyPlant,
    colonies,
    start: { id: start.id, name: start.name, sentence: start.sentence, household: household.name },
    vitals,
    carry,
    slots,
    pack,
    home: homeRooms,
    storage,
    garden,
    asteroids,
    vehicles,
    quest,
    fleet,
    skills,
  };
}

// Whether a Colony widget fits a colony: the desktop's rule, `colony::fits` in
// src/gui/pages/colony.rs (what a widget can draw depends on what it reads). The engine test
// `the_website_example_fits_as_the_desktop_does` holds the two to the same answers.
function colonyFits(id, colony) {
  if (['power', 'air', 'yard', 'captain', 'crew', 'hangars'].includes(id)) return colony.kind === 'ship';
  if (id === 'planet') return colony.kind === 'planet';
  if (id === 'market') return Boolean(colony.market);
  return true;
}

// `12742` as `12,742`, as the desktop's `thousands`.
function thousands(n) {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
}

// Every colony in data/colonies/, in the desktop switch's order (`colony::ordered`): yours (the
// first file, A to Z, that new homes start in) first, then the rest A to Z by name. Each with the
// widgets of `shown` that fit it, and a planet colony's facts as its planet card words them
// (`colony::planet_lines`): across in km, gravity and its times Earth's, the day in hours.
function colonyList(shown) {
  const en = JSON.parse(read('data', 'i18n', 'en.json'));
  const word = (key) => key.split('.').reduce((o, k) => (o ? o[k] : undefined), en);
  const dir = path.join(ROOT, 'data', 'colonies');
  const files = fs.readdirSync(dir).filter((n) => n.endsWith('.json')).sort();
  const all = files.map((n) => {
    const c = JSON.parse(read('data', 'colonies', n));
    const id = n.replace(/\.json$/, '');
    if (!['ship', 'planet'].includes(c.kind)) throw new Error(`data/colonies/${n}: kind '${c.kind}' is neither ship nor planet`);
    for (const k of [c.name, c.about]) if (typeof word(k) !== 'string') throw new Error(`data/colonies/${n}: '${k}' has no words in data/i18n/en.json`);
    let planet = null;
    if (c.planet) {
      const def = parseRon(read('data', ...c.planet.split('/')));
      const hours = def.rotation_period / 3600;
      planet = {
        km: thousands(Math.round((def.radius * 2) / 1000)),
        g: def.gravity.toFixed(2),
        times: (def.gravity / 9.80665).toFixed(2),
        hours: Math.abs(hours - Math.round(hours)) < 0.05 ? hours.toFixed(0) : hours.toFixed(1),
      };
    }
    // The market file itself is on the website under /data/, so only its path goes in the example.
    if (c.market && !fs.existsSync(path.join(ROOT, 'data', ...c.market.split('/')))) throw new Error(`data/colonies/${n}: there is no data/${c.market}`);
    return { id, name: c.name, about: c.about, kind: c.kind, first_home: c.first_home === true, widgets: shown.filter((w) => colonyFits(w, c)), planet, market: c.market || null };
  });
  const yours = all.findIndex((c) => c.first_home);
  const rest = all.filter((_, i) => i !== yours).sort((a, b) => word(a.name).toLowerCase().localeCompare(word(b.name).toLowerCase()));
  const out = (yours >= 0 ? [all[yours]] : []).concat(rest);
  return out.map(({ first_home, ...c }, i) => ({ ...c, yours: i === 0 && yours >= 0 }));
}

function text() {
  return JSON.stringify(build(), null, 2) + '\n';
}

module.exports = { build, text, readItems, roomsOf };

if (require.main === module) {
  const want = text();
  const file = path.join(ROOT, OUT);
  if (process.argv.includes('--check')) {
    const have = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n') : '';
    if (have !== want) {
      console.error(`${OUT} is stale: run node scripts/gen-game-example.js and commit it with the data it reads`);
      process.exit(1);
    }
    console.log(`${OUT} matches the data`);
  } else {
    fs.writeFileSync(file, want);
    console.log(`wrote ${OUT}`);
  }
}
