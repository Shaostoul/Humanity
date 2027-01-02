// HOW OLD ONE MUST BE to join, and to go into the shared world (2027-01-02, GitHub #285). The number is decided in
// data/rules/age.json; scripts/gen-rules-html.js writes it here and into the pages that say it. The sentence is
// rules.age_line: at the welcome window (/start), at the chat's entry form and among the rules. Joining under it is the yes.
// Whoever has an account without having said it in this browser is asked once, before the line for the shared world
// (world-line.js). Kept: the number they said yes to, in this browser only. No date of birth, and nothing is sent.
// The app does the same (src/gui/age.rs).
(function () {
  'use strict';
  const AGE = 18;
  const KEPT = 'humanity_old_enough';
  // Said here too, for a browser that keeps nothing.
  let now = 0;
  window.HosAge = {
    age: AGE,
    said: function () {
      try { return Math.max(now, Number(localStorage.getItem(KEPT)) || 0) >= AGE; } catch (e) { return now >= AGE; }
    },
    yes: function () {
      now = AGE;
      try { localStorage.setItem(KEPT, String(AGE)); } catch (e) { /* asked again next time */ }
    }
  };
})();
