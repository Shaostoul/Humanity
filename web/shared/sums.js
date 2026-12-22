/* The Calculator's sums: what each key does to the sum on the display, and the answer. The twin of the
   app's src/gui/pages/calculator/sums.rs, whose head says the order sums are worked out in; both must
   give every answer in tests/fixtures/calculator_sums.txt (scripts/tests/calculator-sums-web.test.js
   and the app's own test read it). A sum is read here a letter at a time and never run as code: the
   site's Content-Security-Policy would refuse that.

   Works as a browser script (window.Sums) and as a Node module. No words and no drawing. */
(function (root) {
  'use strict';

  var LONGEST = 200, KEPT = 20, SHOWN = 12, CARRIED = 15;
  /** Why there is no answer; the page has the words. */
  var UNREADABLE = 'unreadable', DIVIDE_BY_ZERO = 'divide_by_zero';
  var FUNCTIONS = ['sin', 'cos', 'tan', 'log', 'ln', 'sqrt', 'fact'];
  var NAMES = FUNCTIONS.concat(['pi', 'e']);

  function Fault(why) { this.fault = why; }
  function refuse(why) { throw new Fault(why || UNREADABLE); }
  /** A number the computer can hold, or a fault: never infinity, never "not a number". */
  function held(v) { return Number.isFinite(v) ? v : refuse(); }

  /** Plus: what is left when two numbers cancel but for the computer's own rounding is nothing. */
  function plus(a, b) {
    var v = held(a + b);
    return Math.abs(v) <= 5e-16 * Math.max(Math.abs(a), Math.abs(b)) ? 0 : v;
  }

  /** Sine and cosine of an angle in degrees, exact at each quarter turn (sin 180 is 0). */
  function sineCosine(degrees) {
    var turn = degrees % 360;
    if (turn < 0) turn += 360;
    if (turn % 90 === 0) return [[0, 1], [1, 0], [0, -1], [-1, 0]][(turn / 90) % 4];
    var r = turn * (Math.PI / 180);
    return [Math.sin(r), Math.cos(r)];
  }

  function factorial(n) {
    if (n < 0 || !Number.isInteger(n) || n > 170) refuse();
    var v = 1;
    for (var i = 2; i <= n; i++) v *= i;
    return v;
  }

  /** The answer to a sum as typed: { answer } or { fault }. */
  function workOut(text) {
    var at = 0;
    function next() { return text[at] || ''; }
    function take(c) { if (next() !== c) return false; at++; return true; }
    var digit = function (c) { return c >= '0' && c <= '9'; }, letter = function (c) { return c >= 'a' && c <= 'z'; };
    // sum := term (('+' | '-') term)*
    function sum() {
      var v = term();
      for (;;) {
        if (take('+')) v = plus(v, term());
        else if (take('-')) v = plus(v, -term());
        else return v;
      }
    }
    // term := signed (('*' | '/') signed | signed written straight after)*
    function term() {
      var v = signed(), by;
      for (;;) {
        if (take('*')) v = held(v * signed());
        else if (take('/')) { by = signed(); if (by === 0) refuse(DIVIDE_BY_ZERO); v = held(v / by); }
        else if (next() === '(' || letter(next())) v = held(v * signed());
        // A number straight after a bracket is times; after anything else (1.2.3) it is a slip.
        else if ((digit(next()) || next() === '.') && text[at - 1] === ')') v = held(v * signed());
        else return v;
      }
    }
    // signed := ('-' | '+') signed | power
    function signed() {
      if (take('-')) return -signed();
      if (take('+')) return signed();
      return power();
    }
    // power := value '%'* ('^' signed)?
    function power() {
      var v = value();
      while (take('%')) v /= 100;
      return take('^') ? held(Math.pow(v, signed())) : v;
    }
    // value := number | '(' sum ')' | a function '(' sum ')' | 'pi' | 'e'
    function value() {
      if (next() === '(') return bracket();
      if (letter(next())) return name();
      var from = at;
      while (digit(next())) at++;
      if (take('.')) while (digit(next())) at++;
      return /\d/.test(text.slice(from, at)) ? Number(text.slice(from, at)) : refuse();
    }
    function bracket() {
      if (!take('(')) refuse();
      var v = sum();
      return take(')') ? v : refuse();
    }
    function name() {
      var n = NAMES.filter(function (w) { return text.startsWith(w, at); })[0];
      if (!n) refuse();
      at += n.length;
      if (n === 'pi') return Math.PI;
      if (n === 'e') return Math.E;
      var v = bracket(), turn;
      if (n === 'sin' || n === 'cos' || n === 'tan') {
        turn = sineCosine(v);
        return n === 'sin' ? turn[0] : n === 'cos' ? turn[1] : held(turn[0] / turn[1]);
      }
      return n === 'fact' ? factorial(v) : held(n === 'log' ? Math.log10(v) : n === 'ln' ? Math.log(v) : Math.sqrt(v));
    }
    try {
      var v = sum();
      return at === text.length ? { answer: v } : { fault: UNREADABLE };
    } catch (e) {
      if (e instanceof Fault) return { fault: e.fault };
      throw e;
    }
  }

  /** A number in so many digits, as the pad could type it: whole numbers whole, very large and very
      small ones as 1.5*10^21. */
  function write(v, digits) {
    if (v === 0) return '0';
    if (Number.isInteger(v) && Math.abs(v) < 1e15) return String(v);
    var text = (v * (1 + Number.EPSILON)).toExponential(digits - 1), parts = text.split('e'), power = Number(parts[1]);
    return power >= -6 && power < 15 ? String(Number(text)) : Number(parts[0]) + '*10^' + power;
  }
  /** An answer as it is shown. */
  function shown(v) { return write(v, SHOWN); }

  /** The pad: the sum being typed, its answer once = is pressed, and the past ones, newest first. */
  function createPad(history) {
    var sum = '', done = null;
    var pad = { history: (history || []).slice(0, KEPT) };
    function count(c) { return sum.split(c).length - 1; }

    function equals() {
      if (done || !sum) return;
      sum += ')'.repeat(Math.max(0, count('(') - count(')')));
      done = workOut(sum);
      if (!done.fault) pad.history = [{ sum: sum, answer: done.answer }].concat(pad.history).slice(0, KEPT);
    }
    function type(key) {
      var goesOn = '+-*/^%'.indexOf(key[0]) >= 0;
      if (done && !done.fault && goesOn) {
        sum = write(done.answer, CARRIED);
        // -3 squared is 9, but -3^2 is -9.
        if ((key[0] === '^' || key[0] === '%') && !/^[\d.]+$/.test(sum)) sum = '(' + sum + ')';
      } else if (done) sum = '';
      done = null;
      if (!sum && goesOn && key !== '-') sum = '0';
      if (sum.length + key.length <= LONGEST) sum += key;
    }

    /** One key: 'C', 'DEL', '=', or what the key types ('7', '+', 'sin(', '^2', 'pi'). */
    pad.press = function (key) {
      if (key === 'C') { sum = ''; done = null; }
      // After = the last thing typed was the =, so the sum comes back to be changed.
      else if (key === 'DEL') { if (done) done = null; else sum = sum.replace(/(?:(?:sin|cos|tan|log|ln|sqrt|fact)\(|pi|.)$/, ''); }
      else if (key === '=') equals();
      else type(key);
    };
    /** Puts a past sum and its answer back, as they stood when it was worked out. */
    pad.putBack = function (which) {
      var past = pad.history[which];
      if (past) { sum = past.sum; done = { answer: past.answer }; }
    };
    /** The small line: the sum, once it has its answer under it. */
    pad.small = function () { return done ? sum + ' =' : ''; };
    /** The big line: { text } of the sum being typed or its answer, or { fault }. */
    pad.big = function () { return !done ? { text: sum || '0' } : done.fault ? { fault: done.fault } : { text: shown(done.answer) }; };
    return pad;
  }

  var api = { UNREADABLE: UNREADABLE, DIVIDE_BY_ZERO: DIVIDE_BY_ZERO, workOut: workOut, shown: shown, createPad: createPad };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.Sums = api;
})(typeof globalThis !== 'undefined' ? globalThis : this);
