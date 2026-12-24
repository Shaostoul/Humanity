/**
 * HumanityOS Accessibility (a11y) Module
 *
 * Provides high-contrast mode, reduced motion and colorblind mode filters.
 * Persists preferences in localStorage and auto-applies on page load. The text
 * size is shared/settings.js's alone: until 2026-12-23 a font scale here, which
 * no control set, put every page back to 100% after the chosen size was applied.
 */
(function () {
  'use strict';

  var KEYS = {
    highContrast: 'a11y_high_contrast',
    reducedMotion: 'a11y_reduced_motion',
    colorblindMode: 'a11y_colorblind_mode'
  };

  function getBool(key) {
    return localStorage.getItem(key) === 'true';
  }

  function getString(key, fb) {
    return localStorage.getItem(key) || fb;
  }

  /** Whether the device itself is set to reduce motion. */
  function deviceReducesMotion() {
    return !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
  }

  /**
   * Inject SVG color-blindness filter definitions into the page.
   * Referenced by CSS filter: url(#protanopia), etc.
   */
  function ensureFilters() {
    if (document.getElementById('a11y-cb-filters')) return;
    var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('id', 'a11y-cb-filters');
    svg.setAttribute('aria-hidden', 'true');
    svg.style.position = 'absolute';
    svg.style.width = '0';
    svg.style.height = '0';
    svg.style.overflow = 'hidden';
    svg.innerHTML = [
      '<defs>',
      '  <filter id="protanopia">',
      '    <feColorMatrix type="matrix" values="',
      '      0.567, 0.433, 0,     0, 0',
      '      0.558, 0.442, 0,     0, 0',
      '      0,     0.242, 0.758, 0, 0',
      '      0,     0,     0,     1, 0"/>',
      '  </filter>',
      '  <filter id="deuteranopia">',
      '    <feColorMatrix type="matrix" values="',
      '      0.625, 0.375, 0,     0, 0',
      '      0.7,   0.3,   0,     0, 0',
      '      0,     0.3,   0.7,   0, 0',
      '      0,     0,     0,     1, 0"/>',
      '  </filter>',
      '  <filter id="tritanopia">',
      '    <feColorMatrix type="matrix" values="',
      '      0.95, 0.05,  0,     0, 0',
      '      0,    0.433, 0.567, 0, 0',
      '      0,    0.475, 0.525, 0, 0',
      '      0,    0,     0,     1, 0"/>',
      '  </filter>',
      '</defs>'
    ].join('\n');
    document.body.appendChild(svg);
  }

  var a11y = {
    /**
     * Toggle high-contrast mode.
     * @param {boolean} on
     */
    setHighContrast: function (on) {
      on = !!on;
      localStorage.setItem(KEYS.highContrast, String(on));
      if (on) {
        document.body.setAttribute('data-high-contrast', '');
      } else {
        document.body.removeAttribute('data-high-contrast');
      }
      // High contrast wins over the light theme while it is on (shell.js), so
      // re-apply the theme now rather than at the next page load.
      if (typeof window.hosApplySettings === 'function') window.hosApplySettings();
      else if (typeof window.hosApplyTheme === 'function') window.hosApplyTheme();
    },

    /** @returns {boolean} */
    getHighContrast: function () {
      return getBool(KEYS.highContrast);
    },

    /**
     * Toggle reduced-motion mode.
     * @param {boolean} on
     */
    setReducedMotion: function (on) {
      localStorage.setItem(KEYS.reducedMotion, String(!!on));
      this.showReducedMotion();
    },

    /** The person's choice, or the device's own while none is made. @returns {boolean} */
    getReducedMotion: function () {
      return localStorage.getItem(KEYS.reducedMotion) === null ? deviceReducesMotion() : getBool(KEYS.reducedMotion);
    },

    /** Put it on the page, keeping nothing: data-reduced-motion on <html>, the one thing every page and
     *  script goes by (theme.css stills all of it). shell.js sets it before the first picture. */
    showReducedMotion: function () {
      if (this.getReducedMotion()) document.documentElement.setAttribute('data-reduced-motion', '');
      else document.documentElement.removeAttribute('data-reduced-motion');
    },

    /**
     * Set colorblind simulation filter.
     * @param {'none'|'protanopia'|'deuteranopia'|'tritanopia'} mode
     */
    setColorblindMode: function (mode) {
      var valid = ['none', 'protanopia', 'deuteranopia', 'tritanopia'];
      if (valid.indexOf(mode) === -1) mode = 'none';
      localStorage.setItem(KEYS.colorblindMode, mode);

      // On <html>, not <body> (2026-09-25). A CSS filter on any element except
      // the root makes that element the containing block for position:fixed
      // descendants, so with the filter on <body> the "fixed" top bar and
      // footer scrolled away with the page. The spec exempts the root element.
      // The attribute is also cleared from <body> for pages loaded before this.
      document.body.removeAttribute('data-colorblind');
      if (mode === 'none') {
        document.documentElement.removeAttribute('data-colorblind');
      } else {
        ensureFilters();
        document.documentElement.setAttribute('data-colorblind', mode);
      }
    },

    /** @returns {string} */
    getColorblindMode: function () {
      return getString(KEYS.colorblindMode, 'none');
    },

    /**
     * Apply all saved preferences. Called automatically on load.
     */
    apply: function () {
      this.setHighContrast(this.getHighContrast());
      // Shown and not kept: keeping "false" on the first visit was read as the person's choice, so a
      // device set to reduce motion was never followed (2026-12-23).
      this.showReducedMotion();
      this.setColorblindMode(this.getColorblindMode());
    }
  };

  window.a11y = a11y;

  // Auto-apply when DOM is ready
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function () { a11y.apply(); });
  } else {
    a11y.apply();
  }
})();
