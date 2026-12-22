// The Calculator (web/pages/calculator.html): the web mirror of the app's (src/gui/pages/calculator.rs),
// one pad with the functions over it and the history beside it. The unit converter and the currency
// are the website's own; the app's Pulleys is not here.

const CALC_HISTORY_KEY = 'hos_calc_history_v1';
let expression = '';
let lastResult = '0';
let history = [];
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

// ── Display helpers ──

function updateDisplay() {
  at('calc-expr').textContent = expression;
  at('calc-result').textContent = lastResult;
}

// ── Input ──

function inputNum(n) {
  expression += n;
  updateDisplay();
}

// The pi and e keys (their handlers named Math and String, which a data-on handler may not reach
// since BUG-331).
var CALC_CONSTANTS = { PI: Math.PI, E: Math.E };
function inputConst(name) {
  if (Object.prototype.hasOwnProperty.call(CALC_CONSTANTS, name)) inputNum(String(CALC_CONSTANTS[name]));
}

function inputOp(op) {
  expression += op;
  updateDisplay();
}

function inputFn(fn) {
  expression += fn;
  updateDisplay();
}

function backspace() {
  expression = expression.slice(0, -1);
  updateDisplay();
}

function clearCalc() {
  expression = '';
  lastResult = '0';
  updateDisplay();
}

// ── Evaluation ──

function factorial(n) {
  n = Math.round(n);
  if (n < 0) return NaN;
  if (n === 0 || n === 1) return 1;
  if (n > 170) return Infinity;
  let result = 1;
  for (let i = 2; i <= n; i++) result *= i;
  return result;
}

// Angles are in DEGREES, as on the desktop calculator (src/gui/pages/calculator.rs takes
// to_radians() before sin, cos and tan); the website worked in radians until 2026-10-24, so the
// same keys gave different answers on the two (sin 30 was -0.988 here and 0.5 there).
const DEG = Math.PI / 180;
function sinDeg(x) { return Math.sin(x * DEG); }
function cosDeg(x) { return Math.cos(x * DEG); }
function tanDeg(x) { return Math.tan(x * DEG); }

// The calculator's own reader of what was typed (2026-11-20). It replaced a `new Function` that the
// site's Content-Security-Policy has refused all along (it never allowed 'unsafe-eval'), so on the
// live site every sum answered Error; a string is never run as code here. It reads numbers, pi,
// + - * /, ^ (a power, right to left: 2^3^2 is 2^9; -2^2 is -4), % after a value (a hundredth of
// it: 50% is 0.5, 200*10% is 20), brackets, a value written against a bracket, a name or a number
// (2pi, 3(4+1), (2)3: times), and sin cos tan (in degrees), log, ln, sqrt, pow(a, b), fact.
// Anything else is NaN, which the page shows as its error word.
function safeEval(expr) {
  const src = String(expr);
  let i = 0;
  const FNS = {
    sin: sinDeg, cos: cosDeg, tan: tanDeg, log: Math.log10, ln: Math.log,
    sqrt: Math.sqrt, pow: Math.pow, fact: factorial,
  };
  const fail = () => { throw new SyntaxError('calc'); };
  const peek = () => { while (i < src.length && /\s/.test(src[i])) i++; return src[i] || ''; };
  // sum := term (('+' | '-') term)*
  function sum() {
    let v = term();
    for (;;) {
      const c = peek();
      if (c === '+') { i++; v += term(); }
      else if (c === '-') { i++; v -= term(); }
      else return v;
    }
  }
  // term := unary (('*' | '/') unary | unary written straight after)*
  function term() {
    let v = unary();
    for (;;) {
      const c = peek();
      if (c === '*') { i++; v *= unary(); }
      else if (c === '/') { i++; v /= unary(); }
      else if (c === '(' || /[a-z0-9.]/i.test(c)) v *= unary();
      else return v;
    }
  }
  // unary := ('-' | '+') unary | power
  function unary() {
    const c = peek();
    if (c === '-') { i++; return -unary(); }
    if (c === '+') { i++; return unary(); }
    return power();
  }
  // power := percent ('^' unary)?
  function power() {
    const base = percent();
    if (peek() === '^') { i++; return Math.pow(base, unary()); }
    return base;
  }
  // percent := primary '%'*
  function percent() {
    let v = primary();
    while (peek() === '%') { i++; v /= 100; }
    return v;
  }
  // primary := number | 'pi' | name '(' sum (',' sum)* ')' | '(' sum ')'
  function primary() {
    const c = peek();
    if (c === '(') {
      i++;
      const v = sum();
      if (peek() !== ')') fail();
      i++;
      return v;
    }
    const num = /^(\d+\.?\d*|\.\d+)(e[+-]?\d+)?/i.exec(src.slice(i));
    if (num) { i += num[0].length; return parseFloat(num[0]); }
    const word = /^[a-z]+/i.exec(src.slice(i));
    if (!word) return fail();
    const name = word[0].toLowerCase();
    i += word[0].length;
    if (name === 'pi') return Math.PI;
    const fn = Object.prototype.hasOwnProperty.call(FNS, name) ? FNS[name] : null;
    if (!fn || peek() !== '(') return fail();
    i++;
    const args = [];
    if (peek() !== ')') {
      args.push(sum());
      while (peek() === ',') { i++; args.push(sum()); }
    }
    if (peek() !== ')') fail();
    i++;
    return fn(...args);
  }
  try {
    const v = sum();
    return peek() === '' ? v : NaN;
  } catch (err) {
    return NaN;
  }
}

function evaluate() {
  if (!expression.trim()) return;
  const result = safeEval(expression);
  const resultStr = isNaN(result) ? i18n.t('calculator.error') : formatNumber(result);

  // Add to history
  if (!isNaN(result)) {
    addHistory(expression, resultStr);
  }

  at('calc-expr').textContent = expression + ' =';
  lastResult = resultStr;
  at('calc-result').textContent = resultStr;
  expression = isNaN(result) ? '' : String(result);
}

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

function loadHistory() {
  try { history = JSON.parse(localStorage.getItem(CALC_HISTORY_KEY)) || []; }
  catch (e) { history = []; }
}

function saveHistory() {
  localStorage.setItem(CALC_HISTORY_KEY, JSON.stringify(history));
}

function addHistory(expr, result) {
  history.unshift({ expr, result, time: Date.now() });
  if (history.length > 20) history = history.slice(0, 20);
  saveHistory();
  renderHistory();
}

function clearHistory() {
  history = [];
  saveHistory();
  renderHistory();
}

function renderHistory() {
  const list = at('hist-list');
  at('hist-clear').hidden = !history.length;
  if (!history.length) { list.replaceChildren(make('p', 'calc-small', i18n.t('calculator.no_history'))); return; }
  list.replaceChildren(...history.map((h, i) => {
    const row = make('button', 'calc-sum-row', i18n.t('calculator.answer_is', { sum: h.expr, answer: h.result }));
    row.type = 'button';
    i18n.hint(row, 'calculator.history_reuse_hint');
    row.addEventListener('click', () => useHistory(i));
    return row;
  }));
}

function useHistory(idx) {
  const h = history[idx];
  if (!h) return;
  expression = h.expr;
  lastResult = h.result;
  updateDisplay();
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

  const key = e.key;

  if ('0123456789'.includes(key)) {
    e.preventDefault();
    inputNum(key);
  } else if ('+-*/%'.includes(key)) {
    e.preventDefault();
    inputOp(key);
  } else if (key === '.') {
    e.preventDefault();
    inputNum('.');
  } else if (key === '(' || key === ')') {
    e.preventDefault();
    inputOp(key);
  } else if (key === 'Enter' || key === '=') {
    e.preventDefault();
    evaluate();
  } else if (key === 'Escape') {
    e.preventDefault();
    clearCalc();
  } else if (key === 'Backspace') {
    e.preventDefault();
    backspace();
  } else if (key === '^') {
    e.preventDefault();
    inputOp('^');
  }
});

// ── Init ──

loadHistory();
renderHistory();
buildConverterUI();
updateDisplay();
doCurrConvert();
