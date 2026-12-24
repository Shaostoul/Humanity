/**
 * HumanityOS Accessibility (a11y) Module
 *
 * Provides high-contrast mode and reduced motion. Colours for color-blind eyes are the Theme page's (Maps and
 * charts): until 2026-12-23 a mode here showed everyone the page as such eyes see it.
 * Persists preferences in localStorage and auto-applies on page load. The text
 * size is shared/settings.js's alone: until 2026-12-23 a font scale here, which
 * no control set, put every page back to 100% after the chosen size was applied.
 */
(function () {
  'use strict';

  var KEYS = {
    highContrast: 'a11y_high_contrast',
    reducedMotion: 'a11y_reduced_motion'
  };

  function getBool(key) {
    return localStorage.getItem(key) === 'true';
  }

  /** Whether the device itself is set to reduce motion. */
  function deviceReducesMotion() {
    return !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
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
     * @param {boolean|null} on  null: no choice, so what the device says
     */
    setReducedMotion: function (on) {
      if (on == null) localStorage.removeItem(KEYS.reducedMotion);
      else localStorage.setItem(KEYS.reducedMotion, String(!!on));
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
     * Apply all saved preferences. Called automatically on load.
     */
    apply: function () {
      this.setHighContrast(this.getHighContrast());
      // Shown and not kept: keeping "false" on the first visit was read as the person's choice, so a
      // device set to reduce motion was never followed (2026-12-23).
      this.showReducedMotion();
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
