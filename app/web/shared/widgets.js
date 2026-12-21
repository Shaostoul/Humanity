/* shared/widgets.js: the behaviour of the shared widgets in theme.css that CSS alone cannot give
   (2026-12-19, docs/design/web-native-parity.md rung 3). A page that uses .hos-slider or .hos-tabs
   loads it; it wires every one on the page, now and as they are added, through two listeners on the
   document.

   - .hos-slider: the part of the track before the knob is the accent, as the app's styled_slider
     draws it (settings.rs). Firefox draws that part itself (::-moz-range-progress); the others
     paint it from --p, which this keeps at the value's place. A page that sets a slider's value in
     code calls HosWidgets.sliderFill(el) after.
   - .hos-tabs: a tab chosen becomes the current one (aria-selected="true"), and the others not, as
     widgets::tab_bar moves its active index; the tab bar then sends "change" with the tab's index
     in event.detail. */
(function () {
  'use strict';

  function sliderFill(el) {
    var min = parseFloat(el.min) || 0;
    var max = parseFloat(el.max);
    if (isNaN(max)) max = 100;
    var v = parseFloat(el.value);
    var t = max > min ? (v - min) / (max - min) : 0.5;
    el.style.setProperty('--p', (Math.min(1, Math.max(0, t)) * 100) + '%');
  }

  function fillAll(root) {
    var all = (root || document).querySelectorAll('.hos-slider');
    for (var i = 0; i < all.length; i++) sliderFill(all[i]);
  }

  function chooseTab(tab) {
    var bar = tab.parentElement;
    var tabs = bar.querySelectorAll(':scope > [role="tab"]');
    var index = -1;
    for (var i = 0; i < tabs.length; i++) {
      var on = tabs[i] === tab;
      tabs[i].setAttribute('aria-selected', on ? 'true' : 'false');
      if (on) index = i;
    }
    bar.dispatchEvent(new CustomEvent('change', { detail: index }));
  }

  document.addEventListener('input', function (e) {
    var el = e.target;
    if (el && el.classList && el.classList.contains('hos-slider')) sliderFill(el);
  });
  document.addEventListener('click', function (e) {
    var tab = e.target && e.target.closest ? e.target.closest('.hos-tabs > [role="tab"]') : null;
    if (tab && tab.getAttribute('aria-selected') !== 'true') chooseTab(tab);
  });

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', function () { fillAll(); });
  else fillAll();

  window.HosWidgets = { sliderFill: sliderFill, fillAll: fillAll, chooseTab: chooseTab };
})();
