#!/usr/bin/env node
// Generate data/recipes.json from data/recipes.csv so the website's Workshop can
// render a read-only recipe browser (sync-web only deploys *.json under data/,
// not the CSV). recipes.csv stays the single source of truth (native reads it), and the refinery's
// recipes come out of data/asteroids/rock.ron as they do in the app (scripts/lib/rock.js);
// this is a generated artifact -- re-run after editing either:
//   node scripts/gen-recipes-json.js
'use strict';
const fs = require('fs');
const path = require('path');
const { parseRon } = require('./lib/ron-read.js');
const { rockBook, makes } = require('./lib/rock.js');
const { printBook, prints, rolled, kits, shapedFirst } = require('./lib/print.js');

const CSV = path.join('data', 'recipes.csv');
const OUT = path.join('data', 'recipes.json');

const raw = fs.readFileSync(CSV, 'utf8');
const lines = raw.split(/\r?\n/).filter((l) => l.trim() && !l.trim().startsWith('#'));
const header = lines.shift().split(',').map((h) => h.trim());
const col = Object.fromEntries(header.map((h, i) => [h, i]));

// Each item's own name (data/items.csv), as the desktop shows it: "Raw Clay", not "Clay Raw".
const itemNames = Object.fromEntries(fs.readFileSync(path.join('data', 'items.csv'), 'utf8').split(/\r?\n/)
  .filter((l) => l && !l.startsWith('#')).map((l) => l.split(',').map((c) => c.trim())));
const nameOf = (id) => itemNames[id] || pretty(id);
// A station's name as the desktop says it (src/gui/names.rs `station`): the item it is carried as, else
// its machine's label (data/machines/catalog.ron), as the vehicle assembler has.
const machines = parseRon(fs.readFileSync(path.join('data', 'machines', 'catalog.ron'), 'utf8')).machines;
const stationName = (id) => {
  const machine = id.replace(/_0$/, '');
  return itemNames[machine + '_0'] || (machines[machine] || {}).label || pretty(id);
};

// Where a recipe is made: the bench's name, and its id as the recipes name it ("none" by hand).
const atStation = (id) => ({ station: id ? stationName(id) : '', station_id: id || 'none' });

// Prettify an item id like "iron_ore_0" -> "Iron Ore" for display ("steel_beads_g", a material
// counted in grams, -> "Steel Beads").
function pretty(id) {
  return id
    .replace(/_(\d+|g)$/, '')
    .split('_')
    .filter(Boolean)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(' ');
}

// Parse "iron_ore_0:2|coal_0:1" -> [{id,label,qty}, ...].
function parseItems(s) {
  if (!s) return [];
  return s.split('|').map((part) => {
    const [id, qty] = part.split(':');
    return { id, label: nameOf(id), qty: Number(qty) || 1 };
  });
}

// Split a CSV row keeping everything after the 9th comma as the description
// (the last column may contain commas).
function splitRow(line) {
  const parts = line.split(',');
  if (parts.length <= header.length) return parts;
  const head = parts.slice(0, header.length - 1);
  head.push(parts.slice(header.length - 1).join(','));
  return head;
}

// Hand tools each recipe needs (data/crafting/tools.ron, 2026-09-26). The
// file's shape is fixed and simple, so it is read with two patterns; the
// resolution mirrors ToolRules::tools_for in crates/humanity-systems/src/crafting/tools.rs:
// a per-recipe list overrides the rules, the first rule matching the station
// (and the category, when it names one) applies, a recipe made by hand
// matches no rule, and a recipe never needs a tool it makes.
const TOOLS_RON = fs.readFileSync(path.join('data', 'crafting', 'tools.ron'), 'utf8')
  .split(/\r?\n/).map((l) => l.replace(/\/\/.*$/, '')).join('\n');
const listOf = (s) => (s.match(/"([^"]+)"/g) || []).map((q) => q.slice(1, -1));
const toolRules = [...TOOLS_RON.matchAll(/\(station:\s*"([^"]*)",\s*category:\s*"([^"]*)",\s*tools:\s*\[([^\]]*)\]\)/g)]
  .map((m) => ({ station: m[1], category: m[2], tools: listOf(m[3]) }));
const recipesPart = TOOLS_RON.slice(TOOLS_RON.indexOf('recipes:'));
const toolOverrides = Object.fromEntries(
  [...recipesPart.matchAll(/"([^"]+)":\s*\[([^\]]*)\]/g)].map((m) => [m[1], listOf(m[2])]),
);
if (!toolRules.length) throw new Error('tools.ron: no rules parsed');
// Tools kept at home (the canners, 2026-11-21, tools.ron `at_home`): a craft at home takes them
// from the home's storage, so the website says "kept at home" beside them.
const atHomeMatch = TOOLS_RON.match(/at_home:\s*\[([^\]]*)\]/);
const toolsAtHome = atHomeMatch ? listOf(atHomeMatch[1]) : [];
function toolsFor(id, station, category, outputs) {
  let list = toolOverrides[id];
  if (!list) {
    const rule = station && toolRules.find((r) => r.station === station && (!r.category || r.category === category));
    list = rule ? rule.tools : [];
  }
  return list.filter((t) => !outputs.some((o) => o.id === t)).map((t) => (toolsAtHome.includes(t) ? { id: t, label: nameOf(t), at_home: true } : { id: t, label: nameOf(t) }));
}

// Dishes (cooking rung 1, 2026-11-21, docs/design/cooking.md): each hand-cooked recipe's method
// and its food class's safety line, from data/food_system.ron, so the website's recipe card says
// what the desktop's cooking card says (src/gui/pages/cooking_panel.rs, the same en.json keys).
const FOOD_RON = fs.readFileSync(path.join('data', 'food_system.ron'), 'utf8');
const classSafe = {};
const classesBlock = FOOD_RON.slice(FOOD_RON.indexOf('food_classes: ['), FOOD_RON.indexOf('dishes: ['));
for (const m of classesBlock.matchAll(/id: "([a-z_]+)",[\s\S]*?safe: (None|Some\(\((.*)\)\)),/g)) {
  if (m[2] === 'None') { classSafe[m[1]] = null; continue; }
  const f = m[3];
  const num = (k) => { const x = f.match(new RegExp(k + ': Some\\(([0-9.]+)\\)')); return x ? Number(x[1]) : null; };
  const say = f.match(/say: Some\("([a-z_.]+)"\)/);
  classSafe[m[1]] = { core_c: num('core_c'), boil_min: num('boil_min'), say: say ? say[1] : null };
}
const dishes = {};
for (const m of FOOD_RON.matchAll(/\(recipe: "([a-z_0-9]+)", makes: "[a-z_0-9]+", method: "([a-z]+)", class: "([a-z_]+)"/g)) {
  dishes[m[1]] = { method: m[2], safe: classSafe[m[3]] || null };
}
if (!Object.keys(dishes).length) throw new Error('food_system.ron: no dishes parsed');

// Preserving procedures (preserving rung 1, 2026-11-21, docs/design/preserving.md): each drying or
// canning recipe's kind, its food's acidity and its tested canning rows, from data/food_system.ron,
// so the website's recipe card says what the desktop's preserving card says
// (src/gui/pages/preserving_panel.rs, the same en.json keys).
const presBlock = FOOD_RON.slice(FOOD_RON.indexOf('procedures: ['), FOOD_RON.indexOf('not_procedures: ['));
const procedures = {};
const bandsOf = (s) => [...(s || '').matchAll(/\(up_to_ft: (None|Some\(([0-9.]+)\)), value: ([0-9.]+)\)/g)]
  .map((b) => ({ up_to_ft: b[2] ? Number(b[2]) : null, value: Number(b[3]) }));
for (const chunk of presBlock.split('(recipe: "').slice(1)) {
  const id = chunk.slice(0, chunk.indexOf('"'));
  const cls = chunk.match(/class: Some\("([a-z_]+)"\)/);
  const tested = [...chunk.matchAll(/\(canner: "([a-z_]+)",\s*pints: \[([^\]]*)\](?:,\s*quarts: \[([^\]]*)\])?(?:,\s*psi: \[([^\]]*)\])?/g)]
    .map((t) => ({ canner: t[1], pints: bandsOf(t[2]), quarts: bandsOf(t[3]), psi: bandsOf(t[4]) }));
  procedures[id] = { kind: /kind: Dry/.test(chunk) ? 'dry' : 'can', acid: /acid: true/.test(chunk), class: cls ? cls[1] : null, tested };
}
if (!Object.keys(procedures).length) throw new Error('food_system.ron: no preserving procedures parsed');

const recipes = lines.map((line) => {
  const f = splitRow(line);
  const outputs = parseItems(f[col.outputs]);
  return {
    id: f[col.id],
    name: f[col.name],
    category: f[col.category] || 'misc',
    inputs: parseItems(f[col.inputs]),
    outputs: parseItems(f[col.outputs]),
    craft_time_sec: Number(f[col.craft_time_sec]) || 0,
    ...atStation(f[col.station_required]),
    skill: f[col.skill_required] ? pretty(f[col.skill_required]) : '',
    skill_level: Number(f[col.skill_level]) || 1,
    description: (f[col.description] || '').trim(),
    tools: toolsFor(f[col.id], (f[col.station_required] || '').trim(), f[col.category] || '', outputs),
    dish: dishes[f[col.id]] || null,
    preserve: procedures[f[col.id]] || null,
  };
}).filter((r) => r.id);

// The refinery's recipes: one batch of each kind of rock. `kept` says some amounts are under a whole
// one, which the game keeps until they add up (the card's note).
const weights = Object.fromEntries(fs.readFileSync(path.join('data', 'items.csv'), 'utf8').split(/\r?\n/)
  .filter((l) => l.trim() && !l.startsWith('#')).map((l) => l.split(',')).map((f, i, all) => [f[0], Number(f[all[0].indexOf('weight_kg')]) * 1000]));
const book = rockBook();
for (const k of book.kinds) {
  const r = book.refinery;
  const outputs = makes(book, k, r.batch_kg * 1000, (id) => (/_g$/.test(id) ? 1 : weights[id])).map(([id, qty]) => ({ id, label: nameOf(id), qty }));
  recipes.push({
    id: k.recipe[0],
    name: k.recipe[1],
    category: 'refining',
    inputs: [{ id: k.item, label: nameOf(k.item), qty: r.batch_kg * 1000 }],
    outputs,
    craft_time_sec: Math.round((r.batch_kg / r.kg_an_hour) * 3600 / book.faster),
    ...atStation(r.station),
    skill: pretty(r.skill),
    skill_level: r.skill_level,
    description: r.about,
    tools: [],
    dish: null,
    preserve: null,
    kept: true,
  });
}

// What the home's printers can print, each from its own weight of beads or pellets, and the wire its rolling
// mill draws.
const itemRows = fs.readFileSync(path.join('data', 'items.csv'), 'utf8').split(/\r?\n/).filter((l) => l.trim() && !l.startsWith('#')).map((l) => l.split(','));
const itemObjects = itemRows.slice(1).map((f) => Object.fromEntries(itemRows[0].map((name, i) => [name, f[i]])));
const tables = printBook();
const machineMade = [...prints(tables, itemObjects).map((p) => ['printing', p]), ...rolled(tables, itemObjects).map((p) => ['rolling', p])];
for (const [category, p] of machineMade) {
  recipes.push({
    id: p.id,
    name: p.name,
    // The website names it in the reader's language from these words and what it makes.
    named: p.template,
    category,
    inputs: [{ id: p.feed, label: nameOf(p.feed), qty: p.grams }],
    outputs: [{ id: p.item, label: nameOf(p.item), qty: p.qty }],
    craft_time_sec: Math.max(1, Math.round((p.hours * 3600) / book.faster)),
    ...atStation(p.station),
    by_machine: true,
    skill: '',
    skill_level: 1,
    description: p.about,
    tools: [],
    dish: null,
    preserve: null,
  });
}

// What a person puts together, for everything recipes.csv has no recipe for, but at a station a new home has not.
const kitAt = {};
const atHome = lines.map(splitRow).filter((f) => !tables.kits.not_at_home.includes(f[col.station_required]));
for (const k of kits(tables, itemObjects, new Set(atHome.map((f) => f[col.outputs].split(/[|:]/)[0])))) {
  const goods = (list) => list.map(([id, qty]) => ({ id, label: nameOf(id), qty }));
  kitAt[k.id] = k.station;
  recipes.push({
    id: k.id,
    name: k.name,
    named: k.template,
    category: k.category,
    inputs: goods(k.inputs),
    outputs: goods(k.outputs),
    craft_time_sec: k.seconds,
    ...atStation(k.station),
    skill: pretty(k.skill),
    skill_level: 1,
    description: k.about,
    tools: [],
    dish: null,
    preserve: null,
    kept: k.outputs.some(([, n]) => n % 1 > 0),
  });
}

// What the dock's printer builds: recipes.csv's own rows, by the machine alone and at its speed
// (crates/humanity-systems/src/printing.rs `take_on`).
const stationOf = Object.fromEntries(lines.map((line) => { const f = splitRow(line); return [f[col.id], f[col.station_required]]; }));
for (const r of recipes) {
  const p = tables.printers.find((q) => q.station === stationOf[r.id]);
  if (!p) continue;
  const kg = r.outputs.reduce((sum, o) => sum + (weights[o.id] / 1000) * o.qty, 0);
  r.by_machine = true;
  r.skill = '';
  r.craft_time_sec = Math.max(1, Math.round((kg / p.kg_an_hour) * 3600 / book.faster));
}

// The lines a card shows under what the recipe makes: the bar a smith makes of the beads first
// (data/feedstock/forms.ron), and where the weight it loses goes (data/recipe_mass_notes.ron).
const losses = parseRon(fs.readFileSync(path.join('data', 'recipe_mass_notes.ron'), 'utf8')).lost;
// And the kinds its thing is of, so that a search for "armor" finds every piece.
for (const r of recipes) {
  const made = itemObjects.find((i) => i.id === (r.outputs[0] || {}).id);
  if (made) r.kinds = [made.category, made.subcategory].filter(Boolean);
  const form = shapedFirst(tables.forms, r.id, kitAt[r.id] || stationOf[r.id], r.inputs.map((i) => i.id), made);
  const notes = [...(form ? [`crafting.first.${form}`] : []), ...losses.filter((l) => l.recipes.includes(r.id)).map((l) => l.words)];
  if (notes.length) r.notes = notes;
}

const categories = [...new Set(recipes.map((r) => r.category))].sort();

// The benches the ship shares, which the Workshop page shows as the colony's laboratory.
const shared = [...new Set(recipes.map((r) => r.station_id))].filter((id) => (machines[id.replace(/_0$/, '')] || {}).shared);

fs.writeFileSync(OUT, JSON.stringify({ count: recipes.length, categories, shared, recipes }, null, 2) + '\n');
console.log(`Wrote ${OUT}: ${recipes.length} recipes, ${categories.length} categories`);
