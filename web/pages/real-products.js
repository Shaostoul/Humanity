// real-products.js: the Market's shelf of real makers' goods (2027-01-01, docs/design/real-products.md): a picture, the
// size, what fits and a button to the maker's own page. A shelf to look at, never a shop: nothing is bought here and no
// link pays us. The twin of src/gui/pages/real_products.rs: the same words by key, in the same order, from the same
// files (/data/products/). What else speaks of a product names it, "<maker>/<id>": the dream PC's cases do (`product`).
//
// Everything goes in as text; a link is opened only when it is https.

import { isLink } from '/shared/server-books.js';
import { dayWords } from '/shared/money-view.js';

const t = (key, vars) => window.i18n.t(key, vars);

function el(tag, cls, words) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words !== undefined && words !== null) e.textContent = words;
  return e;
}

/** Each file once a visit: { english, said }, the second in the person's language. */
const files = {};
function read(file) {
  files[file] = files[file] || (async () => {
    const resp = await fetch('/data/' + file, { cache: 'no-cache' });
    if (!resp.ok) throw new Error(file + ' ' + resp.status);
    const english = await resp.json();
    return window.i18n.texts(file, english);
  })();
  return files[file];
}

/** One maker's products, each with its maker's name. */
const makers = async (id) => {
  const file = await read('products/' + id + '.json');
  return file.products.map((p) => ({ ...p, maker: file.maker, key: id + '/' + p.id }));
};

/** A product by the name others call it by, "<maker>/<id>"; null where the shelf has none. */
export async function product(name) {
  const [maker, id] = name.split('/');
  return (await makers(maker).catch(() => [])).find((p) => p.id === id) || null;
}

/** A length in centimeters, to the millimeter: somebody may buy by it, so 185 mm never becomes 19 cm. */
const cm = (mm) => String(Math.round(mm) / 10);

function card(p) {
  const box = el('div', 'hos-card real-card');
  const img = el('img');
  img.src = '/data/gui/pictures/' + p.picture.file + '.svg';
  img.alt = ''; // the words under it say what it is
  const small = (words, cls = 'market-small') => box.append(el('p', cls, words));
  box.append(img);
  small(t('market.real.by', { maker: p.maker }));
  box.append(el('h2', 'real-name', p.name));
  small(p.line);
  small(t('market.real.size', { wide: cm(p.mm[1]), high: cm(p.mm[2]), deep: cm(p.mm[0]) }));
  if (p.grams) small(t('market.real.weight', { kg: (p.grams / 1000).toFixed(1) }));
  for (const f of p.facts || []) small(t('market.real.fact', { name: f.name, value: f.mm ? t('market.real.cm', { cm: cm(f.mm) }) : f.is }));
  if (p.picture.by !== 'HumanityOS') small(t('market.real.picture', { by: p.picture.by, license: p.picture.license }));
  small(t('market.real.read', { day: dayWords(p.read) }), 'market-small market-muted');
  if (isLink(p.link)) {
    const a = el('a', 'hos-button secondary', t('market.real.open', { maker: p.maker }));
    a.href = p.link;
    a.target = '_blank';
    a.rel = 'noopener';
    window.i18n.hint(a, 'market.real.open_hint');
    box.append(a);
  }
  const own = el('button', 'hos-button secondary', t('market.real.own'));
  own.type = 'button';
  window.i18n.hint(own, 'market.real.own_hint');
  own.addEventListener('click', () => { sessionStorage.setItem('hos_own', p.key); location.href = '/stuff'; });
  box.append(own);
  return box;
}

/** The shelf into `box`, of the group `category` (its id), or of every group. */
export async function drawShelf(box, category) {
  const grid = el('div', 'real-cards');
  let all = [];
  try {
    all = (await Promise.all((await read('products/makers.json')).makers.map(makers))).flat();
  } catch (e) {
    console.warn('The shelf of real products', e);
  }
  const here = all.filter((p) => !category || p.category === category);
  grid.append(...here.map(card));
  box.replaceChildren(el('h1', 'real-title', t('market.real.title')), el('p', 'real-line', t('market.real.line')), here.length ? grid : el('p', 'market-small', t('market.real.none')));
}

// The Market's tab: market-app.js says when it is opened and which group is chosen.
const section = document.getElementById('market-section-real');
if (section) {
  const draw = () => drawShelf(section, section.dataset.group || '');
  new MutationObserver(() => { if (!section.hidden) draw(); }).observe(section, { attributes: true, attributeFilter: ['hidden', 'data-group'] });
  if (!section.hidden) draw();
}
