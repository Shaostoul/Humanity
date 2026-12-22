// The Calculator (web/pages/calculator.html): the web mirror of the app's (src/gui/pages/calculator.rs),
// one pad with the functions over it and the history beside it. What a key does to the sum, and the
// answer, are web/shared/sums.js's, the same as the app's. The unit converter and the currency are the
// website's own; the app's Pulleys is not here.

const CALC_HISTORY_KEY = 'hos_calc_history_v1';
const pad = Sums.createPad(pastSums());
let currentMode = 'arithmetic';
const at = (id) => document.getElementById(id);
/** An element with its class and its words, as text. */
function make(tag, cls, words) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (words != null) e.textContent = words;
  return e;
}

// ── Mode switching ──

function setMode(mode) {
  currentMode = mode;
  document.querySelectorAll('[data-mode]').forEach((t) => t.setAttribute('aria-selected', String(t.dataset.mode === mode)));
  document.querySelectorAll('.calc-mode').forEach((p) => { p.hidden = p.id !== 'panel-' + mode; });
}

// ── The pad ──

/** One key of the pad, or its like on the keyboard: 'C', 'DEL', '=', or what it types into the sum. */
function press(key) {
  const kept = pad.history;
  pad.press(key);
  showPad();
  if (pad.history !== kept) { keepHistory(); renderHistory(); }
}

/** The small line, and the big one: the sum being typed, its answer, or why it has none. */
function showPad() {
  const big = pad.big(), small = pad.small(), line = at('calc-result');
  at('calc-expr').textContent = small;
  // A screen reader says the answer, not the whole sum again at every key.
  line.setAttribute('aria-live', small ? 'polite' : 'off');
  line.textContent = big.fault ? i18n.t(big.fault === Sums.DIVIDE_BY_ZERO ? 'calculator.error_div_zero' : 'calculator.error') : big.text;
  // A long sum is smaller, and goes on under itself.
  line.classList.toggle('long', line.textContent.length > 16);
}

// ── The units' and the money's answers ──

function formatNumber(n) {
  if (Number.isInteger(n) && Math.abs(n) < 1e15) return n.toString();
  if (Math.abs(n) < 1e-10 && n !== 0) return n.toExponential(6);
  if (Math.abs(n) >= 1e15) return n.toExponential(6);
  // Round to avoid floating point display issues
  const s = parseFloat(n.toPrecision(12));
  return s.toString();
}

// ── Copy ──

function copyResult() {
  const btn = at('calc-copy');
  navigator.clipboard.writeText(at('calc-result').textContent).then(() => {
    btn.textContent = i18n.t('calculator.copied');
    setTimeout(() => { btn.textContent = i18n.t('calculator.copy'); }, 1200);
  }).catch(() => {});
}

// ── History ──

/** The past sums kept in this browser: [{ sum, answer }], newest first. */
function pastSums() {
  try { return (JSON.parse(localStorage.getItem(CALC_HISTORY_KEY)) || []).filter((h) => typeof h.sum === 'string' && Number.isFinite(h.answer)); }
  catch (e) { return []; }
}

function keepHistory() {
  localStorage.setItem(CALC_HISTORY_KEY, JSON.stringify(pad.history));
}

function clearHistory() {
  pad.history = [];
  keepHistory();
  renderHistory();
}

function renderHistory() {
  const list = at('hist-list');
  at('hist-clear').hidden = !pad.history.length;
  if (!pad.history.length) { list.replaceChildren(make('p', 'calc-small', i18n.t('calculator.no_history'))); return; }
  list.replaceChildren(...pad.history.map((h, i) => {
    const row = make('button', 'calc-sum-row', i18n.t('calculator.answer_is', { sum: h.sum, answer: Sums.shown(h.answer) }));
    row.type = 'button';
    i18n.hint(row, 'calculator.history_reuse_hint');
    row.addEventListener('click', () => { pad.putBack(i); showPad(); });
    return row;
  }));
}

// ── Unit Converter ──

// The unit names are words, by key from data/i18n/ (the symbols m, km, ft ...
// are the same in every language and stay as they are).
const UNITS = {
  length: {
    label: i18n.t('calculator.cat_length'),
    units: {
      m: { name: i18n.t('calculator.unit_meters'), toBase: 1 },
      km: { name: i18n.t('calculator.unit_kilometers'), toBase: 1000 },
      cm: { name: i18n.t('calculator.unit_centimeters'), toBase: 0.01 },
      mm: { name: i18n.t('calculator.unit_millimeters'), toBase: 0.001 },
      ft: { name: i18n.t('calculator.unit_feet'), toBase: 0.3048 },
      in: { name: i18n.t('calculator.unit_inches'), toBase: 0.0254 },
      mi: { name: i18n.t('calculator.unit_miles'), toBase: 1609.344 },
      yd: { name: i18n.t('calculator.unit_yards'), toBase: 0.9144 },
    }
  },
  weight: {
    label: i18n.t('calculator.cat_weight'),
    units: {
      kg: { name: i18n.t('calculator.unit_kilograms'), toBase: 1 },
      g: { name: i18n.t('calculator.unit_grams'), toBase: 0.001 },
      mg: { name: i18n.t('calculator.unit_milligrams'), toBase: 0.000001 },
      lb: { name: i18n.t('calculator.unit_pounds'), toBase: 0.453592 },
      oz: { name: i18n.t('calculator.unit_ounces'), toBase: 0.0283495 },
      t: { name: i18n.t('calculator.unit_metric_tons'), toBase: 1000 },
    }
  },
  temperature: {
    label: i18n.t('calculator.cat_temperature'),
    units: {
      C: { name: i18n.t('calculator.unit_celsius') },
      F: { name: i18n.t('calculator.unit_fahrenheit') },
      K: { name: i18n.t('calculator.unit_kelvin') },
    },
    custom: true
  },
  volume: {
    label: i18n.t('calculator.cat_volume'),
    units: {
      L: { name: i18n.t('calculator.unit_liters'), toBase: 1 },
      mL: { name: i18n.t('calculator.unit_milliliters'), toBase: 0.001 },
      gal: { name: i18n.t('calculator.unit_gallons_us'), toBase: 3.78541 },
      qt: { name: i18n.t('calculator.unit_quarts_us'), toBase: 0.946353 },
      cup: { name: i18n.t('calculator.unit_cups_us'), toBase: 0.236588 },
      floz: { name: i18n.t('calculator.unit_fluid_oz_us'), toBase: 0.0295735 },
    }
  },
  area: {
    label: i18n.t('calculator.cat_area'),
    units: {
      sqm: { name: i18n.t('calculator.unit_square_meters'), toBase: 1 },
      sqkm: { name: i18n.t('calculator.unit_square_km'), toBase: 1e6 },
      sqft: { name: i18n.t('calculator.unit_square_feet'), toBase: 0.092903 },
      sqmi: { name: i18n.t('calculator.unit_square_miles'), toBase: 2.59e6 },
      acre: { name: i18n.t('calculator.unit_acres'), toBase: 4046.86 },
      ha: { name: i18n.t('calculator.unit_hectares'), toBase: 10000 },
    }
  },
  speed: {
    label: i18n.t('calculator.cat_speed'),
    units: {
      'km/h': { name: 'km/h', toBase: 1 }, // i18n-exempt: a unit symbol
      'mph': { name: 'mph', toBase: 1.60934 }, // i18n-exempt: a unit symbol
      'm/s': { name: 'm/s', toBase: 3.6 }, // i18n-exempt: a unit symbol
      'kn': { name: i18n.t('calculator.unit_knots'), toBase: 1.852 },
    }
  }
};

let convCategory = 'length';

function buildConverterUI() {
  at('conv-cats').replaceChildren(...Object.entries(UNITS).map(([key, cat]) => {
    const b = make('button', 'hos-button ghost sm', cat.label);
    b.type = 'button'; b.dataset.cat = key;
    b.setAttribute('role', 'tab');
    b.setAttribute('aria-selected', String(key === convCategory));
    i18n.hint(b, 'calculator.category_hint');
    b.addEventListener('click', () => setConvCategory(key));
    return b;
  }));
  populateUnitSelects();
  doConvert();
}

function setConvCategory(cat) {
  convCategory = cat;
  document.querySelectorAll('[data-cat]').forEach((b) => b.setAttribute('aria-selected', String(b.dataset.cat === cat)));
  populateUnitSelects();
  doConvert();
}

/** The two unit lists, the second unit chosen in the second. */
function populateUnitSelects() {
  const units = UNITS[convCategory].units, keys = Object.keys(units);
  for (const id of ['conv-from-unit', 'conv-to-unit']) {
    at(id).replaceChildren(...keys.map((k) => { const o = make('option', '', units[k].name === k ? k : i18n.t('common.aside', { words: k, aside: units[k].name })); o.value = k; return o; }));
  }
  if (keys.length > 1) at('conv-to-unit').value = keys[1];
}

function convertTemperature(val, from, to) {
  // Convert to Celsius first
  let c;
  if (from === 'C') c = val;
  else if (from === 'F') c = (val - 32) * 5 / 9;
  else if (from === 'K') c = val - 273.15;
  else return NaN;

  // Convert from Celsius to target
  if (to === 'C') return c;
  if (to === 'F') return c * 9 / 5 + 32;
  if (to === 'K') return c + 273.15;
  return NaN;
}

function doConvert() {
  const val = parseFloat(at('conv-from-val').value);
  if (isNaN(val)) {
    at('conv-to-val').value = '';
    at('conv-formula').textContent = '';
    return;
  }

  const fromUnit = at('conv-from-unit').value;
  const toUnit = at('conv-to-unit').value;
  const cat = UNITS[convCategory];

  let result;
  if (cat.custom && convCategory === 'temperature') {
    result = convertTemperature(val, fromUnit, toUnit);
  } else {
    const fromBase = cat.units[fromUnit].toBase;
    const toBase = cat.units[toUnit].toBase;
    result = val * fromBase / toBase;
  }

  at('conv-to-val').value = formatNumber(result);
  at('conv-formula').textContent =
    `1 ${fromUnit} = ${formatNumber(cat.custom ? convertTemperature(1, fromUnit, toUnit) : cat.units[fromUnit].toBase / cat.units[toUnit].toBase)} ${toUnit}`;
}

function swapUnits() {
  const fromSel = at('conv-from-unit');
  const toSel = at('conv-to-unit');
  const tmp = fromSel.value;
  fromSel.value = toSel.value;
  toSel.value = tmp;
  doConvert();
}

// ── Currency converter ──

function doCurrConvert() {
  const amount = parseFloat(at('cur-amount').value) || 0;
  const rate = parseFloat(at('cur-rate').value) || 0;
  const from = at('cur-from').value.toUpperCase() || at('cur-from').placeholder;
  const to = at('cur-to').value.toUpperCase() || at('cur-to').placeholder;
  at('cur-rate-line').textContent = i18n.t('calculator.rate_line', { from: from, to: to });
  at('cur-result').value = formatNumber(amount * rate) + ' ' + to;
}

// ── Keyboard support ──

document.addEventListener('keydown', function(e) {
  // The pad's keys, only while the pad shows; never a shortcut of the browser's.
  if (currentMode !== 'arithmetic' || e.ctrlKey || e.metaKey || e.altKey) return;

  // Don't capture if user is in an input/textarea
  if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA' || e.target.tagName === 'SELECT') return;
  // Enter on a button other than a pad key presses that button (a past sum, Copy, a tab).
  if (e.key === 'Enter' && e.target.closest('button, a') && !e.target.closest('.calc-key')) return;

  const key = { Enter: '=', Backspace: 'DEL', Delete: 'C', Escape: 'C' }[e.key] || (e.key.length === 1 && '0123456789.+-*/()^%='.includes(e.key) ? e.key : '');
  if (!key) return;
  e.preventDefault();
  press(key);
});

// ── Init ──

renderHistory();
buildConverterUI();
showPad();
doCurrConvert();
