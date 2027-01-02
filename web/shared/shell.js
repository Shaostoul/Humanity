/**
 * HumanityOS Shared Shell, Nav + Footer
 * Place as the FIRST child of <body> on any page.
 * Set data-active="<key>" on the <script> tag to highlight the matching nav tab.
 * If omitted, active tab is auto-detected from the current URL.
 *
 * Valid active keys: landing, chat, tasks, map, market, settings, download, mission
 *
 * Usage:
 *   <script src="/shared/shell.js" data-active="gear"></script>
 */
(function () {
  if (window.__HOS_SHELL_INIT__) return;
  window.__HOS_SHELL_INIT__ = true;

  // Inside the chat box (/chat/?box=1 in a frame of this site, "The chat button and the chat box"
  // below), and on whatever page of the site that frame goes on to (a visitor's /chat/read): the page
  // alone, its top menu, strip, footer and buttons hidden before the first paint (the CSS under
  // :root[data-in-chat-box]).
  var HOS_IN_CHAT_BOX = false;
  try {
    HOS_IN_CHAT_BOX = window.top !== window && (/(?:^|&)box=1(?:&|$)/.test(location.search.slice(1)) || !!(window.frameElement && window.frameElement.closest('#hos-chat-box')));
  } catch (e) { HOS_IN_CHAT_BOX = false; }
  if (HOS_IN_CHAT_BOX) document.documentElement.setAttribute('data-in-chat-box', '');

  // ── The front page's old parts ──
  // The search, "What brought you here?" (/#start) and the chat's welcome step (/?welcome=1) stood on the front
  // page until 2026-12-28; they are at /start. Links to them are out in the world, so the front page, a server's
  // own one too, sends them on.
  function toStartPage() {
    if (location.pathname !== '/' || !(location.hash === '#start' || /[?&]welcome=1(?:&|$)/.test(location.search))) return;
    location.replace('/start' + location.search + location.hash);
  }
  toStartPage();
  window.addEventListener('hashchange', toStartPage);

  // ── Mirror awareness (site-resilience layer, 2026-08-13) ──
  // The full site is auto-published to shaostoul.github.io so it stays
  // reachable when the primary server is down. On the mirror, live features
  // (chat, accounts, market API) cannot connect; say so once at the top
  // instead of letting each page fail mysteriously. Downloads and every
  // static page work normally here.
  if (/\.github\.io$/.test(location.hostname)) {
    document.addEventListener('DOMContentLoaded', function () {
      if (document.getElementById('hos-mirror-banner')) return;
      var b = document.createElement('div');
      b.id = 'hos-mirror-banner';
      b.style.cssText = 'background:#1e3a5f;color:#dbeafe;padding:8px 16px;font:13px/1.4 sans-serif;text-align:center;';
      b.setAttribute('data-i18n', 'nav.mirror_note');
      b.textContent = 'You are on the read-only mirror. Pages and downloads work; ' +
        'chat and live features need the primary site: united-humanity.us';
      document.body.insertBefore(b, document.body.firstChild);
    });
  }

  // ── Global error boundary, prevent white-screen-of-death ──
  // [error-banner] (scripts/tests/error-banner-web.test.js runs these lines on their own)
  // A throw nobody caught shows a note at the foot of the page instead of a dead page. Its words
  // are by key (error_banner.*, in NAV_WORDS too, so the note reads right before i18n.js loads).
  // In dev mode it also names WHAT failed, the error and the file and line, instead of hiding it
  // (the forever-dev rule; BUG-589, GitHub #52, where "Something went wrong" was all anyone saw of
  // a canvas IndexSizeError). Dev mode on the website: Show Expert Details on in Settings
  // (hos_show_expert, "Technical info for developers and power users"), or the page served from a
  // developer's own computer (localhost, 127.0.0.1, [::1], a .localhost or .test name).
  function errorDetailsShown() {
    try { if (localStorage.getItem('hos_show_expert') === '1') return true; } catch (e) { /* storage blocked */ }
    var host = (location.hostname || '').toLowerCase();
    return host === 'localhost' || host === '127.0.0.1' || host === '[::1]' || host === '::1' ||
      /\.localhost$/.test(host) || /\.test$/.test(host);
  }
  // What failed, in a line: "IndexSizeError: Failed to execute ..." and where, when known.
  function errorWhat(error, message) {
    if (error && (error.name || error.message)) return (error.name || 'Error') + ': ' + (error.message || '');
    return String(message === undefined ? '' : message);
  }
  function errorFile(source) {
    var s = String(source || '').split(/[?#]/)[0];
    return s.slice(s.lastIndexOf('/') + 1);
  }
  function showErrorBanner(what, source, lineno) {
    if (document.getElementById('hos-error-banner')) return;
    var banner = document.createElement('div');
    banner.id = 'hos-error-banner';
    banner.setAttribute('role', 'alert');
    banner.style.cssText = 'position:fixed;bottom:var(--hos-bottom-h, 0px);left:0;right:0;z-index:var(--z-urgent);background:#991b1b;color:#fff;padding:10px 16px;font:14px/1.4 sans-serif;display:flex;align-items:center;justify-content:space-between;gap:12px;';
    var words = document.createElement('div');
    var text = document.createElement('span');
    text.setAttribute('data-i18n', 'error_banner.line');
    text.textContent = navWord('error_banner.line');
    words.appendChild(text);
    if (what && errorDetailsShown()) {
      var file = errorFile(source);
      var detail = document.createElement('div');
      detail.className = 'hos-error-banner-detail';
      detail.style.cssText = 'font:12px/1.4 ui-monospace,monospace;opacity:0.9;margin-top:4px;word-break:break-word;';
      detail.textContent = file && lineno
        ? navWord('error_banner.what_failed_at', { what: what, file: file, line: String(lineno) })
        : navWord('error_banner.what_failed', { what: what });
      detail.setAttribute('data-tip-desc', navWord('error_banner.why_shown'));
      words.appendChild(detail);
    }
    var btn = document.createElement('button');
    btn.type = 'button';
    btn.setAttribute('data-i18n', 'error_banner.dismiss');
    btn.setAttribute('data-i18n-tip', 'error_banner.dismiss_hint');
    btn.setAttribute('data-tip-desc', navWord('error_banner.dismiss_hint'));
    btn.textContent = navWord('error_banner.dismiss');
    btn.style.cssText = 'background:#fff;color:#991b1b;border:none;padding:4px 12px;border-radius:4px;cursor:pointer;font:inherit;font-weight:600;flex:none;';
    btn.onclick = function() { banner.remove(); };
    banner.appendChild(words);
    banner.appendChild(btn);
    document.body.appendChild(banner);
  }
  window.onerror = function(message, source, lineno, colno, error) {
    // The browser's own note that it measures the rest in its next frame (the top bar and the strip at the
    // foot of a page as its words grow, 2026-12-25): nothing was thrown and nothing failed.
    if (!error && /^ResizeObserver loop/.test(String(message))) return true;
    console.error('[HOS] Uncaught error:', message, 'at', source, lineno + ':' + colno, error);
    showErrorBanner(errorWhat(error, message), source, lineno);
    return true; // Prevent default browser error handling
  };
  window.onunhandledrejection = function(event) {
    console.error('[HOS] Unhandled promise rejection:', event.reason);
    var reason = event && event.reason;
    showErrorBanner(errorWhat(reason && typeof reason === 'object' ? reason : null, reason));
  };
  // [/error-banner]

  // ── Universal help modal ──
  // Any page can call window.hosHelp.register(id, title, content) and
  // window.hosHelp.show(id). Buttons with [data-help-id] open the modal
  // automatically. Styling uses theme CSS vars so it themes with the rest.
  var helpRegistry = {};
  function showHelp(id) {
    var entry = helpRegistry[id];
    if (!entry) return console.warn('[HOS] No help registered for: ' + id);
    if (!document.getElementById('hos-help-styles')) {
      var st = document.createElement('style');
      st.id = 'hos-help-styles';
      st.textContent =
        '.hos-help-backdrop{position:fixed;inset:0;z-index:var(--z-shade);background:rgba(0,0,0,0.65);display:flex;align-items:center;justify-content:center;padding:20px;animation:hos-help-fade 0.15s ease-out;}' +
        '@keyframes hos-help-fade{from{opacity:0}to{opacity:1}}' +
        '.hos-help-modal{background:var(--bg-card,#161616);border:1px solid var(--border,#333);border-left:3px solid var(--accent,#ed8c24);border-radius:var(--radius,8px);max-width:480px;width:100%;max-height:100%;box-sizing:border-box;display:flex;flex-direction:column;padding:28px;color:var(--text,#e0e0e0);box-shadow:0 12px 40px rgba(0,0,0,0.5);font-family:inherit;}' +
        '.hos-help-modal h3{margin:0 0 14px;font-size:1.15rem;font-weight:700;color:var(--text,#fff);}' +
        '.hos-help-body{overflow-y:auto;min-height:0;padding-right:var(--space-lg);font-size:0.95rem;line-height:1.65;color:var(--text-muted,#bbb);margin-bottom:22px;}' +
        '.hos-help-body p{margin:0 0 12px;}' +
        '.hos-help-body p:last-child{margin-bottom:0;}' +
        '.hos-help-body strong{color:var(--text,#fff);}' +
        '.hos-help-close{flex:none;align-self:flex-start;background:var(--accent,#ed8c24);color:#000;border:none;padding:10px 22px;border-radius:var(--radius,6px);font-weight:600;cursor:pointer;font-family:inherit;font-size:0.92rem;transition:filter 0.15s;}' +
        '.hos-help-close:hover{filter:brightness(1.1);}' +
        '.hos-help-btn{display:inline-flex;align-items:center;justify-content:center;width:22px;height:22px;border-radius:50%;background:transparent;border:1px solid var(--border,#333);color:var(--text-muted,#888);font-size:0.72rem;font-weight:700;cursor:pointer;font-family:inherit;margin-left:8px;transition:all 0.15s;line-height:1;padding:0;flex-shrink:0;}' +
        '.hos-help-btn:hover{border-color:var(--accent,#ed8c24);color:var(--accent,#ed8c24);}';
      document.head.appendChild(st);
    }
    var existing = document.getElementById('hos-help-modal-root');
    if (existing) existing.remove();
    var root = document.createElement('div');
    root.id = 'hos-help-modal-root';
    root.className = 'hos-help-backdrop';
    root.innerHTML =
      '<div class="hos-help-modal" role="dialog" aria-modal="true">' +
        '<h3>' + entry.title + '</h3>' +
        '<div class="hos-help-body">' + entry.content + '</div>' +
        '<button class="hos-help-close" type="button">' + navWord('help.got_it') + '</button>' +
      '</div>';
    function closeHelp() {
      root.remove();
      document.removeEventListener('keydown', onHelpKey);
    }
    // The arrow and page keys move the words at once, whatever has the focus: no box to step into first, which
    // would need a hint, and a hint over the words covers what is being read (2027-01-02).
    var words = root.querySelector('.hos-help-body');
    function onHelpKey(e) {
      if (e.key === 'Escape') { closeHelp(); return; }
      var page = words.clientHeight * 0.9, all = words.scrollHeight;
      var by = { ArrowDown: 48, ArrowUp: -48, PageDown: page, PageUp: -page, End: all, Home: -all }[e.key];
      if (by) { words.scrollTop += by; e.preventDefault(); }
    }
    root.addEventListener('click', function(e) { if (e.target === root) closeHelp(); });
    root.querySelector('.hos-help-close').addEventListener('click', closeHelp);
    document.addEventListener('keydown', onHelpKey);
    document.body.appendChild(root);
  }
  window.hosHelp = {
    register: function(id, title, content) { helpRegistry[id] = { title: title, content: content }; },
    show: showHelp,
    // The help panel renders topics INLINE rather than opening the modal, so it
    // needs to read a topic instead of just showing one.
    get: function(id) { return helpRegistry[id]; },
    // page path -> [topic id], filled in by loadHelpTopics from the shared
    // data/help/topics.json "pages" map. Empty until that fetch lands.
    pages: {}
  };
  // Load help topics from data/help/topics.json (shared with native app).
  // This is the canonical source so both UIs show the same help content.
  (function loadHelpTopics() {
    fetch('/data/help/topics.json', { cache: 'no-cache' })
      .then(function (r) { return r.ok ? r.json() : Promise.reject('HTTP ' + r.status); })
      // In the reader's language where it is translated (web/shared/i18n.js `texts`).
      .then(function (data) { return window.i18n && window.i18n.texts ? window.i18n.texts('help/topics.json', data) : data; })
      .then(function (data) {
        if (!data || !data.topics) return;
        // Which topics belong to which page. Data, not code: a new page gets
        // help by editing data/help/topics.json, not by editing this file.
        if (data.pages) window.hosHelp.pages = data.pages;
        Object.keys(data.topics).forEach(function (id) {
          var entry = data.topics[id];
          var html = (entry.body || [])
            .map(function (p) { return '<p>' + p + '</p>'; })
            .join('');
          window.hosHelp.register(id, entry.title || id, html);
        });
      })
      .catch(function (err) {
        console.warn('[HOS] Could not load help topics:', err);
      });
  })();

  // ── Load shared icon system ──
  // Every page loads /shared/icons.js itself, just before this file, so hosIcon() is there for the
  // nav tabs (scripts/tests/inline-script-web.test.js checks it). This file used to fetch it with a
  // synchronous request and run the text as an inline script, which the site's policy refuses since
  // 2026-11-20 (no 'unsafe-inline'). A page that forgets still gets it, late, from a plain file.
  if (!window.hosIcon) {
    var iconsScript = document.createElement('script');
    iconsScript.src = '/shared/icons.js';
    document.head.appendChild(iconsScript);
  }

  // ── Load shared accessibility / i18n / glossary modules on EVERY page ──
  // These deliver the landing-page promises (high-contrast and
  // reduced-motion modes; multiple languages; a plain-language glossary) site
  // wide. Loading them here is the single wiring point: every page loads
  // shell.js first, so every page gets them for free.
  //
  //  - accessibility.js self-applies its saved prefs on DOMContentLoaded
  //    (a11y.apply), so simply loading it is enough to restore the user's
  //    high-contrast / reduced-motion choices.
  //  - glossary.js self-loads /data/glossary.json and scans the DOM for
  //    [data-term] elements (it also watches for later additions), so loading
  //    it is enough.
  //  - i18n.js does NOT say it is ready by itself (it exposes load()/setLanguage()), so we
  //    call i18n.load(), reading the saved `humanity_language`
  //    preference. This sets <html lang>/<dir> and fires `languagechange` early,
  //    before page content that listens for it renders.
  // What this file has to measure, it measures in one go just before the page is painted. Measured on the spot it made the browser lay
  // the whole page out four times while it started, 1.3 seconds on a slow phone (traced 2027-01-02, docs/design/words-i18n.md 13).
  var measures = [], measuring = false;
  function beforePaint(fn) {
    if (measures.indexOf(fn) < 0) measures.push(fn);
    if (measuring) return;
    measuring = true;
    requestAnimationFrame(function () {
      var now = measures;
      measures = [];
      measuring = false;
      now.forEach(function (measure) { measure(); });
    });
  }
  function loadSharedModule(src, onload) {
    var sc = document.createElement('script');
    sc.src = src;
    if (onload) sc.onload = onload;
    document.head.appendChild(sc);
  }
  if (!window.a11y) loadSharedModule('/shared/accessibility.js');
  if (!window.glossary) loadSharedModule('/shared/glossary.js');
  // A Show / Hide eye beside every passphrase, PIN and token box (2026-11-22; the desktop app's
  // twin is src/gui/widgets/secret_field.rs).
  if (!window.HosSecretField) loadSharedModule('/shared/secret-field.js');
  // Every page of ours loads its own words and i18n.js before this file (scripts/tests/i18n-before-page-web.test.js);
  // a front page an operator wrote may not, and gets them here. The language somebody chose is laid over the English,
  // which stays where that language's file cannot be read.
  var chosenLanguage = function () {
    if (window.i18n && typeof window.i18n.load === 'function') window.i18n.load().catch(function () {});
  };
  if (window.i18n) chosenLanguage(); else loadSharedModule('/shared/i18n.js', chosenLanguage);

  // ── Extra accessibility toggles applier (site-wide) ──
  // Two choices have no dedicated module: "Hold the changing colors still" (the Theme page) and
  // "Large Cursor Focus" (Settings > Accessibility). They are applied as data-* attributes on <html> with matching CSS in theme.css. Read them from
  // the shared `humanity_settings` blob and apply on every page load so the
  // choice persists across pages. Exposed globally so the Settings page can
  // re-run it instantly when a toggle changes.
  window.hosApplyA11yToggles = function () {
    var s = {};
    try { s = JSON.parse(localStorage.getItem('humanity_settings')) || {}; } catch (e) { s = {}; }
    var root = document.documentElement;
    function setAttr(name, on) {
      if (on) root.setAttribute(name, '');
      else root.removeAttribute(name);
    }
    setAttr('data-no-rgb', !!s['no-rgb']);
    setAttr('data-focus-ring', !!s['focus-ring']);
    // Space background (the faint galactic-core image behind every page).
    // ON by default; the attribute marks the OFF state so pages without
    // saved settings still get the galaxy.
    setAttr('data-space-bg-off', s['space-bg'] === false);
    // A setting's words (2027-01-01, the desktop app's HintDisplay): "asked" (one line a setting, its
    // words behind a small ?), "always" (under each setting), "off" (neither, and no hints).
    var hints = s.hint_display === 'always' || s.hint_display === 'off' ? s.hint_display : 'asked';
    root.setAttribute('data-hints', hints);
  };
  window.hosApplyA11yToggles();

  // If prior shell artifacts somehow exist, remove them before injecting once.
  // Also remove the old standalone #footer-toggle that existed before the toggle
  // was moved inside .site-footer.
  document.querySelectorAll('.hub-nav, .nav-separator, .site-footer, #webview-tabs-bar, #footer-toggle').forEach(function(el){
    if (el && el.parentNode) el.parentNode.removeChild(el);
  });

  // ── Space background: the faint galactic core behind every page ──
  // The image is a crop of OUR OWN Milky Way bake (data/galaxy_glow_ultra.png,
  // integrated from a real 25M-star catalog by scripts/build-galaxy-glow.js),
  // so the website background IS the same sky the game renders. Two layers:
  // the outer carries a very slow drift zoom (CSS transform, composited); the
  // inner carries scroll parallax (JS translate3d, composited, rAF-throttled).
  // Solid-background surfaces (cards, panels, chat) naturally cover it, which
  // is what keeps text readable. Guards: reduced motion stops all movement,
  // high contrast and the light theme hide it entirely, and Settings can turn
  // it off (data-space-bg-off, set in hosApplyA11yToggles above).
  //
  // It arrives as a LADDER of sizes (2026-12-08; the operator: "So people can
  // start with downloading the lowest to highest resolution gradually instead of
  // going to full resolution immediately"). A tiny copy, written into this file,
  // shows blurred at once with nothing to download; then the small 640-wide
  // step (about 12 KB); then the one step that fits this screen, each fading in
  // over the last once the browser has decoded it. A phone never fetches the
  // largest step, and a browser asking to save data stops at the small one.
  // scripts/gen-web-galaxy-bg.js makes the pictures and writes the lines below;
  // scripts/tests/space-bg-ladder-web.test.js runs them.
  // [space-ladder] Written by scripts/gen-web-galaxy-bg.js: run it again rather than edit these lines.
  var SPACE_LADDER = {
    tiny: 'data:image/jpeg;base64,/9j/2wBDAA0NDQ0ODQ4QEA4UFhMWFB4bGRkbHi0gIiAiIC1EKjIqKjIqRDxJOzc7STxsVUtLVWx9aWNpfZeHh5e+tb75+f//2wBDAQ0NDQ0ODQ4QEA4UFhMWFB4bGRkbHi0gIiAiIC1EKjIqKjIqRDxJOzc7STxsVUtLVWx9aWNpfZeHh5e+tb75+f//wgARCAAkAEADASIAAhEBAxEB/8QAGwAAAgMBAQEAAAAAAAAAAAAAAAQCAwUBBgf/xAAYAQEBAQEBAAAAAAAAAAAAAAADAgABBP/aAAwDAQACEAMQAAAA+YHTbrFenPZszVJM1W2lyla63PU9qpgVb8xoYtnRCUVn2HA8r2ZoKWeqCTVEO7//xAAjEAACAgEEAgIDAAAAAAAAAAABAgADEQQQEiEiMRNRMkFh/9oACAEBAAE/ANhK0yYjLUvrL46ELNXUS5827MufJMO6rNLpHtP1KNNxuJIUhff9mrYcjHOwWLWZVSCOziH46qalQ+bHqMiUafy/JuzNS4LHuNsumMq00FQZ+CLyx7IiL8Ts9h7x0Jq9Uz+zLGyYdj0Ex1kSypQEzk9/sxnNa8UAAltj/csJjQ7f/8QAGxEBAAICAwAAAAAAAAAAAAAAAQACEBIDITH/2gAIAQIBAT8AlkCDtbDYl3bqcdNTD4Smf//EABsRAAIDAQEBAAAAAAAAAAAAAAECABAREiEx/9oACAEDAQE/AIBsYcrlYYmJ7Hbo0v0xr//Z',
    widths: [640, 1280, 1920, 2560]
  };
  // [/space-ladder]

  /** Where one step of the ladder is served from. */
  function spaceLadderUrl(width) { return '/shared/bg/galaxy-core-' + width + '.jpg'; }

  /**
   * Which steps to fetch, in order: the small step always, then the smallest
   * step at least as wide as the screen in device pixels (the largest when none
   * is). Device pixels per CSS pixel count up to 2: the sky is a soft glow seen
   * through a 34% veil, nobody sees more detail than that, and it keeps a phone
   * held sideways off the largest step. Save-data stops at the small step.
   * Plain arithmetic with no page in it: the test runs it from this file.
   */
  function spaceLadderPlan(cssWidth, pixelRatio, saveData) {
    var widths = SPACE_LADDER.widths;
    var plan = [widths[0]];
    if (saveData) return plan;
    var need = (cssWidth || 0) * Math.min(pixelRatio || 1, 2);
    var fit = widths[widths.length - 1];
    for (var i = 0; i < widths.length; i++) {
      if (widths[i] >= need) { fit = widths[i]; break; }
    }
    if (fit !== widths[0]) plan.push(fit);
    return plan;
  }
  // [/space-ladder-plan]

  /** The addresses of the steps this screen should fetch, in order. The Maps page draws the same sky
   *  on its canvas and asks here too (web/pages/maps-app.js). Width: the larger of the window and
   *  the screen, so a window made bigger later is still sharp. */
  window.hosSpaceSteps = function () {
    var cssWidth = Math.max(window.innerWidth || 0, (window.screen && window.screen.width) || 0);
    var saveData = !!(window.navigator && navigator.connection && navigator.connection.saveData);
    return spaceLadderPlan(cssWidth, window.devicePixelRatio || 1, saveData).map(spaceLadderUrl);
  };

  (function injectSpaceBg() {
    if (document.getElementById('hos-space-bg')) return;
    var css = document.createElement('style');
    css.id = 'hos-space-bg-style';
    css.textContent =
      '.hos-space{position:absolute;top:0;left:0;right:0;bottom:0;overflow:hidden;pointer-events:none;}' +
      '#hos-space-bg{position:fixed;z-index:calc(var(--z-page) - 1);}' +
      // The image layer is 60vh taller than the viewport (30vh headroom above
      // and below) so the scroll parallax has real travel room.
      '.hos-space .hos-space-img{position:absolute;left:0;right:0;top:-30vh;height:160vh;' +
        'opacity:0.34;will-change:transform;}' +
      // Every picture of the ladder fills the layer the way the old CSS
      // background did (cover, centred, 35% down), stacked newest on top.
      '.hos-space img{position:absolute;top:0;left:0;width:100%;height:100%;' +
        'object-fit:cover;object-position:center 35%;}' +
      // The tiny copy is blurred so its few dozen pixels read as a soft glow,
      // and reaches past the edges so the blur does not darken them.
      '.hos-space .hos-space-tiny{top:-60px;left:-60px;width:calc(100% + 120px);height:calc(100% + 120px);filter:blur(24px);}' +
      // Pages that WANT the galaxy loud (the landing) set data-space-bright on
      // <html>; everything else stays faint for readability.
      '[data-space-bright] .hos-space .hos-space-img{opacity:0.6;}' +
      // Each sharper step fades in over the last; with reduced motion it just
      // appears (none under the attribute, below).
      '.hos-space{animation:hos-space-drift 240s ease-in-out infinite alternate;}' +
      '.hos-space .hos-space-step{animation:hos-space-in 0.8s ease-out both;}' +
      '@keyframes hos-space-drift{from{transform:scale(1);}to{transform:scale(1.06);}}' +
      '@keyframes hos-space-in{from{opacity:0;}to{opacity:1;}}' +
      '[data-reduced-motion] .hos-space,[data-reduced-motion] .hos-space *{animation:none !important;}' +
      '[data-high-contrast] .hos-space,' +
      '[data-space-bg-off] .hos-space,' +
      '[data-theme="light"] .hos-space{display:none;}';
    document.head.appendChild(css);

    var bg = document.createElement('div');
    bg.id = 'hos-space-bg';
    bg.className = 'hos-space';
    bg.setAttribute('aria-hidden', 'true');
    var img = document.createElement('div');
    img.className = 'hos-space-img';
    var tiny = document.createElement('img');
    tiny.alt = '';
    tiny.className = 'hos-space-tiny';
    tiny.src = SPACE_LADDER.tiny;
    img.appendChild(tiny);
    bg.appendChild(img);
    document.body.insertBefore(bg, document.body.firstChild);

    // THE SAME SKY IN THE BARS between the corners (13.34, 2026-12-28, the operator: "Those black bars shouldn't
    // be there. That area should be space/stars"). The bars cover what of the page has scrolled under them, so they
    // cannot simply be see-through: `host`, which stands over the page, gets a second pane of this sky, as large as
    // the window, on the same picture, drift and scroll, so its picture goes on into the page's with no seam.
    var panes = [img];
    window.hosSpacePane = function (host) {
      var pane = document.createElement('div');
      pane.className = 'hos-space';
      var layer = img.cloneNode(false);
      layer.appendChild(img.lastChild.cloneNode(false));
      pane.appendChild(layer);
      host.appendChild(pane);
      panes = panes.filter(function (p) { return p.isConnected; }).concat(layer);
      var drift = function (e) { return e.getAnimations ? e.getAnimations()[0] : null; };
      requestAnimationFrame(function () {
        var mine = drift(pane), its = drift(bg);
        // Once the page's has begun: until then it has no start to share (a first visit, its picture still on the way).
        if (mine && its) its.ready.then(function () { mine.startTime = its.startTime; }, function () {});
      });
    };

    // Climb the ladder: fetch a step only after the one before it has arrived,
    // so on a slow connection the small step never shares the line with a big
    // one; show it once decoded (so it never paints half-drawn), then drop the
    // pictures under it once its fade is over. A step that fails (offline)
    // leaves the last good picture showing.
    function climb(urls) {
      if (!urls.length) return;
      var pic = document.createElement('img');
      pic.alt = '';
      pic.className = 'hos-space-step';
      pic.src = urls[0];
      function show() {
        img.appendChild(pic);
        var shown = panes.slice(1).map(function (p) { return p.appendChild(pic.cloneNode(false)); }).concat(pic);
        function dropBelow() {
          shown.forEach(function (p) { while (p.previousSibling) p.parentNode.removeChild(p.previousSibling); });
        }
        // With no fade (reduced motion) the pictures beneath go at once; with
        // one, when it has finished. Not on a timer: a tab in the background
        // does not play the fade, and a timer would leave black beneath it.
        if (getComputedStyle(pic).animationName === 'none') dropBelow();
        else {
          pic.addEventListener('animationend', dropBelow);
          pic.addEventListener('animationcancel', dropBelow);
        }
        climb(urls.slice(1));
      }
      var decoded = pic.decode ? pic.decode() : new Promise(function (ok, fail) { pic.onload = ok; pic.onerror = fail; });
      decoded.then(show, function () { if (pic.naturalWidth) show(); });
    }
    // Start only once the sky is really on screen: the light theme, high
    // contrast and the Settings switch hide it, and a hidden sky should cost
    // nothing to download. If it is shown later, the climb starts then. A
    // browser too old to tell (no IntersectionObserver) climbs once the page
    // has loaded.
    if (window.IntersectionObserver) {
      var watch = new IntersectionObserver(function (seen) {
        if (!seen.some(function (e) { return e.isIntersecting; })) return;
        watch.disconnect();
        climb(window.hosSpaceSteps());
      });
      watch.observe(img);
    } else {
      window.addEventListener('load', function () { climb(window.hosSpaceSteps()); });
    }

    // Scroll parallax: the sky scrolls at 28% of content speed, clamped to the
    // layer's 28vh of headroom so long pages never run the image off its edge.
    // Skipped entirely when the user prefers reduced motion.
    var ticking = false;
    function reducedMotion() {
      return document.documentElement.hasAttribute('data-reduced-motion');
    }
    function onScroll() {
      if (ticking) return;
      ticking = true;
      requestAnimationFrame(function () {
        ticking = false;
        if (reducedMotion()) { panes.forEach(function (p) { p.style.transform = ''; }); return; }
        var max = window.innerHeight * 0.28;
        var y = Math.min(max, window.scrollY * 0.28);
        panes.forEach(function (p) { p.style.transform = 'translate3d(0,' + (-y) + 'px,0)'; });
      });
    }
    window.addEventListener('scroll', onScroll, { passive: true });
  })();

  // ── Detect active tab ──
  const scriptTag = document.currentScript;
  let active = scriptTag && scriptTag.getAttribute('data-active');
  if (!active) {
    const p = location.pathname;
    // Active keys mirror the native app's top-nav tabs (v0.469.1): the web header is an
    // exact mirror of the app header. Web-only pages still light up where sensible.
    if (p === '/' || p === '/start') active = 'humanity';
    else if (p.startsWith('/chat'))      active = 'chat';
    // Watch and Files have their own tabs beside Chat, as in the app (2026-10-12). Files was the
    // Media page at /media until 2026-10-19, when the data browser and Shared Files joined it.
    else if (p.startsWith('/files'))     active = 'files';
    else if (p.startsWith('/watch'))     active = 'watch';
    else if (p.startsWith('/profile'))   active = 'profile';
    else if (p.startsWith('/people'))     active = 'people';
    else if (p.startsWith('/votes')) active = 'votes';
    else if (p.startsWith('/laws'))       active = 'laws';
    // Recovery through trusted people is a part of Settings in the app (2026-10-20).
    else if (p.startsWith('/recovery'))   active = 'settings';
    else if (p.startsWith('/home'))      active = 'home';
    // The website's Avatar page (was Inventory until 2026-12-19, when the desktop's game pages folded into Play).
    else if (p.startsWith('/avatar'))      active = 'avatar';
    // The Game page (2026-12-31), which the corner named Game opens.
    else if (p === '/game')              active = 'play';
    else if (p.startsWith('/tasks'))     active = 'tasks';
    else if (p.startsWith('/calendar'))  active = 'calendar';
    else if (p.startsWith('/notes'))     active = 'notes';
    else if (p.startsWith('/systems'))   active = 'home';
    else if (p.startsWith('/maps'))      active = 'map';
    else if (p.startsWith('/market'))    active = 'market';
    // Apps (2026-10-20): HumanityOS's own tools, the external catalog's free programs and
    // real-world help, the website's mirror of the app's Apps page (was the Tools tab).
    else if (p.startsWith('/apps'))      active = 'apps';
    else if (p.startsWith('/websites'))  active = 'websites';
    else if (p.startsWith('/settings'))  active = 'settings';
    else if (p.startsWith('/ops') || p.startsWith('/pages/ops'))  active = 'ops';
    else if (p.startsWith('/download'))  active = 'play';
    else if (p.startsWith('/dev'))       active = 'dev';
    else if (p.startsWith('/roadmap'))   active = 'roadmap';
    else if (p.startsWith('/donate'))    active = 'donate';
    else if (p.startsWith('/mission'))   active = 'mission';
    // Library = everything you READ: the full document tree plus the dictionary.
    else if (p.startsWith('/library'))   active = 'library';
    // How-to (2026-10-23, docs/design/how-to.md): what you DO, beside the Library, what you read.
    else if (p.startsWith('/how-to'))    active = 'how_to';
    // Bugs is a section of the Dev tab in the app (2026-10-20), so its page lights up Dev.
    else if (p.startsWith('/bugs'))     active = 'dev';
    else active = '';
  }

  function cls(tab) { return tab === active ? 'tab active' : 'tab'; }

  // ── GitHub SVG icon ──
  const ghIcon = '<svg viewBox="0 0 16 16"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>';

  // ── Download SVG icon ──
  const dlIcon = '<svg viewBox="0 0 16 16"><path d="M8 12L3 7h3V1h4v6h3L8 12zm-6 2h12v1.5H2V14z"/></svg>';

  // ── Inject CSS ──
  const style = document.createElement('style');
  style.textContent = `
    /* ── Shell chrome colours (nav bar, footer, its toggle, the tab strip).
       Shell-only values with no theme.ron token, so each is defined here for
       BOTH themes: the dark ones are the look the shell always had, the light
       ones replace the old hard-coded [data-theme="light"] .hub-nav rules. ── */
    :root {
      --hos-chrome-bg: rgba(13, 13, 13, 0.95);
      --hos-toggle-bg: rgba(18, 18, 18, 0.97);
      --hos-toggle-hover-bg: rgba(30, 20, 10, 0.98);
      --hos-nav-divider: rgba(255, 255, 255, 0.15);
      --hos-ink-bright: #fff;
    }
    :root[data-theme="light"] {
      --hos-chrome-bg: rgba(244, 244, 244, 0.95);
      --hos-toggle-bg: rgba(255, 255, 255, 0.97);
      --hos-toggle-hover-bg: rgba(250, 236, 220, 0.98);
      --hos-nav-divider: #c8c8d0;
      --hos-ink-bright: #1a1a1a;
    }

    /* ── Hub Nav ── */
    .hub-nav {
      display: flex;
      align-items: center;
      background: var(--hos-chrome-bg);
      backdrop-filter: blur(12px);
      padding: 0 0.5rem;
      /* min-height (not height) so a wrapped multi-row nav grows instead of the
         extra rows overflowing below a fixed 40px box (v0.859 word-wrap). */
      min-height: 40px;
      align-content: center;
      gap: 0.2rem;
      flex-shrink: 0;
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      z-index: var(--z-menu-1);
      isolation: isolate;
      font-size: 15px !important; /* fixed so global font-size slider doesn't break nav */
      /* v0.859: WRAP overflowing buttons into a second row instead of hiding them
         behind a horizontal scroll (operator: "any that go off screen are made
         visible again"). The spacer height below is kept in sync with the actual
         (possibly multi-row) nav height by a ResizeObserver in JS. */
      flex-wrap: wrap;
      overflow: visible;
      row-gap: 2px;
    }
    /* Spacer pushes page content below the fixed nav. JS sets its height to the
       nav's real height so a wrapped 2-row nav never overlaps the page. */
    .hub-nav-spacer {
      height: 41px; /* default: 40px nav + 1px separator, overridden by JS */
      flex-shrink: 0;
      pointer-events: none;
    }
    /* ── Button presentation modes (v0.859), a user toggle for screenshots +
       accessibility. Default is icon+text; compact is icon-only; text-only drops
       the glyphs. The context toggle + help button stay visible in every mode. */
    .hub-nav[data-navmode="icon"] .tab .tab-label { display: none; }
    .hub-nav[data-navmode="text"] .tab .tab-icon { display: none; }
    /* The mode-cycle button itself. */
    .hub-nav .navmode-btn {
      display: inline-flex; align-items: center; justify-content: center;
      height: 28px; padding: 0 0.5rem; margin-left: 0.15rem;
      background: transparent; border: var(--line);
      border-radius: var(--radius); color: var(--text-muted);
      font-size: 0.7rem; font-weight: 600; cursor: pointer; flex-shrink: 0;
      white-space: nowrap; font-family: inherit;
    }
    .hub-nav .navmode-btn:hover { color: var(--text); border-color: var(--accent); }

    /* ── Tab (icon + label, native-parity pill: category-tinted fill +
       category border, exactly like nav_group() in escape_menu.rs:
       fill alpha 10/255 idle, 18/255 hover, 30/255 active; 1px border at
       60/255 idle; hover border = nav blue; active border = the channeling
       animation web already shares with native. ── */
    .hub-nav .tab {
      position: relative;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: auto;
      height: 28px;
      padding: 0 0.5rem;
      gap: 0.3rem;
      color: var(--text-muted);
      cursor: pointer;
      border-radius: 6px;
      background: rgba(var(--tab-cat-rgb, 148, 148, 159), 0.04);
      border: 1px solid rgba(var(--tab-cat-rgb, 148, 148, 159), 0.235);
      user-select: none;
      text-decoration: none;
      flex-shrink: 0;
      transition: color 0.1s, box-shadow 0.1s, background 0.1s, border-color 0.1s;
      overflow: visible;
    }
    .hub-nav .tab .tab-icon {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      flex-shrink: 0;
    }
    .hub-nav .tab .tab-icon img,
    .hub-nav .tab .tab-icon svg {
      width: var(--icon-size, 20px);
      height: var(--icon-size, 20px);
      max-width: 24px;
      max-height: 24px;
      object-fit: contain;
      display: block;
      opacity: 0.65;
      transition: opacity 0.1s, width 0.15s, height 0.15s;
    }

    /* Label always shown (native parity). color:inherit so inactive labels
       are muted like their icon + active labels go bright, preserving the
       active/inactive distinction without hiding the label. */
    .hub-nav .tab .tab-label {
      display: inline-flex;
      font-size: 0.76rem;
      font-weight: 600;
      white-space: nowrap;
      color: inherit;
    }

    /* ── Hover: brighter category tint + the nav blue border (native) ── */
    .hub-nav .tab:not(.active):hover {
      background: rgba(var(--tab-cat-rgb, 148, 148, 159), 0.07);
      border-color: var(--nav-blue);
      color: var(--text);
    }
    .hub-nav .tab:not(.active):hover .tab-icon img,
    .hub-nav .tab:not(.active):hover .tab-icon svg { opacity: 1; }

    /* ── Active: strongest category tint, white text, RGB channeling border ── */
    .hub-nav .tab.active {
      width: auto;
      padding: 0 0.5rem;
      gap: 0.3rem; /* match the base tab gap now that all tabs show icon+label */
      color: var(--hos-ink-bright);
      background: rgba(var(--tab-cat-rgb, 148, 148, 159), 0.12);
      animation: channeling 3s linear infinite;
    }
    .hub-nav .tab.active .tab-label { display: inline; }
    .hub-nav .tab.active .tab-icon img,
    .hub-nav .tab.active .tab-icon svg { opacity: 1; }

    /* ── Update-ready: RGB border on download button when a new version exists ── */
    .hub-nav .tab.tab-update-ready {
      animation: channeling 3s linear infinite;
    }
    .hub-nav .tab.tab-update-ready .tab-icon img,
    .hub-nav .tab.tab-update-ready .tab-icon svg {
      opacity: 1;
    }
    /* Notification badge on download tab when update is available */
    .hub-nav .tab .tab-update-badge {
      position: absolute; top: 2px; right: 2px;
      width: 14px; height: 14px; border-radius: 50%;
      background: #e33; color: #fff; font-size: 9px;
      font-weight: 700; line-height: 14px; text-align: center;
      pointer-events: none; z-index: calc(var(--z-page) + 2);
      animation: badgePulse 2s ease-in-out infinite;
    }
    @keyframes badgePulse {
      0%, 100% { transform: scale(1); }
      50% { transform: scale(1.2); }
    }

    [data-theme="light"] .hub-nav { border-bottom-color: var(--border); }

    /* ── Divider between nav groups, negative margin cancels the double flex-gap ── */
    /* Between groups, native's separator_dot (src/gui/pages/escape_menu.rs): a small "·" in
       a dim ink with about 6 px either side (Track W step 5, 2026-10-22; it was a 1 px line
       with no room around it, which read as no separation at all). */
    .hub-nav .nav-divider {
      width: 4px;
      height: 4px;
      border-radius: 50%;
      background: var(--hos-nav-divider);
      flex-shrink: 0;
      margin: 0 3px; /* plus the row's 0.2rem gap either side: about native's 6 px */
    }

    /* ── Spacer pushes right-side items to the right ── */
    /* min-width:0 ensures the spacer collapses before right-side tabs get pushed off-screen */
    .hub-nav .spacer { flex: 1; min-width: 0; }

    /* ── Mobile hamburger, hidden on desktop ── */
    .hub-nav .mobile-menu-btn {
      /* v0.699.2: shown on desktop too as a "More" overflow menu. The drawer
         holds every page that doesn't fit the 14-tab app-mirror row, so on
         desktop those pages (Organisations, Market, Votes,
         Calendar, Notes, ...) were unreachable by click -- exactly the
         "hidden pages I can't access" the 2026-07-04 audit surfaced. */
      display: inline-flex;
      align-items: center;
      justify-content: center;
      background: transparent;
      border: 1px solid #2a6;
      color: var(--text);
      padding: 0.24rem 0.55rem;
      border-radius: var(--radius);
      cursor: pointer;
      font-size: 0.82rem;
      line-height: 1;
      touch-action: manipulation;
      flex-shrink: 0;
    }
    .hub-nav .mobile-menu-btn:hover {
      box-shadow: inset 0 0 0 2px #48f, 0 0 8px rgba(68,136,255,0.3);
      color: var(--hos-ink-bright);
    }

    /* ── RGB animations ── */
    @keyframes channeling {
      0%   { box-shadow: inset 0 0 0 2px #f44, 0 0 10px rgba(255,68,68,0.4); }
      16%  { box-shadow: inset 0 0 0 2px #f80, 0 0 10px rgba(255,136,0,0.4); }
      33%  { box-shadow: inset 0 0 0 2px #ff0, 0 0 10px rgba(255,255,0,0.4); }
      50%  { box-shadow: inset 0 0 0 2px #0f4, 0 0 10px rgba(0,255,68,0.4); }
      66%  { box-shadow: inset 0 0 0 2px #08f, 0 0 10px rgba(0,136,255,0.4); }
      83%  { box-shadow: inset 0 0 0 2px #80f, 0 0 10px rgba(136,0,255,0.4); }
      100% { box-shadow: inset 0 0 0 2px #f44, 0 0 10px rgba(255,68,68,0.4); }
    }
    .nav-separator {
      height: 1px;
      width: 100%;
      animation: rgb-separator 3s linear infinite;
      flex-shrink: 0;
    }
    @keyframes rgb-separator {
      0%   { background: #ff0000; }
      16%  { background: #ff8800; }
      33%  { background: #ffff00; }
      50%  { background: #00ff44; }
      66%  { background: #0088ff; }
      83%  { background: #8800ff; }
      100% { background: #ff0000; }
    }

    /* ── Footer ── */
    .site-footer {
      position: fixed;
      /* Above the unfinished-software strip (wipStrip below keeps --hos-wip-h at its height). */
      bottom: var(--hos-wip-h, 0px);
      left: 0;
      right: 0;
      background: var(--hos-chrome-bg);
      backdrop-filter: blur(12px);
      border-top: var(--line);
      z-index: var(--z-footer);
      text-align: center;
      font-size: 0.8rem;
      color: var(--text-muted);
      transition: transform 0.3s ease;
    }
    /* Footer slides off-screen when collapsed instead of hiding content */
    .site-footer { transition: transform 0.25s ease; }
    .site-footer.collapsed { transform: translateY(100%); }
    .site-footer .footer-content { padding: 10px 16px; }
    .site-footer .footer-content a { color: var(--accent); text-decoration: none; }
    .site-footer .footer-content a:hover { color: var(--accent-hover); }
    .site-footer .footer-links {
      display: flex;
      gap: 16px;
      justify-content: center;
      flex-wrap: wrap;
      margin-top: 6px;
    }
    .site-footer .footer-links a { color: var(--text-muted); text-decoration: none; font-size: 0.8rem; display: inline-flex; align-items: center; gap: 4px; }
    .site-footer .footer-links a:hover { color: var(--accent); }
    .site-footer .footer-links svg { width: 14px; height: 14px; fill: currentColor; vertical-align: middle; }
    /* Toggle is its own fixed element, always visible above all content */
    /* Toggle lives INSIDE .site-footer so it slides with the panel.
       bottom:100% makes its bottom edge flush with the footer's top edge, no gap. */
    @keyframes footer-toggle-rgb {
      0%   { border-color: #f44; box-shadow: 0 -2px 6px rgba(255,68,68,0.25); }
      16%  { border-color: #f80; box-shadow: 0 -2px 6px rgba(255,136,0,0.25); }
      33%  { border-color: #ff0; box-shadow: 0 -2px 6px rgba(255,255,0,0.25); }
      50%  { border-color: #0f4; box-shadow: 0 -2px 6px rgba(0,255,68,0.25); }
      66%  { border-color: #08f; box-shadow: 0 -2px 6px rgba(0,136,255,0.25); }
      83%  { border-color: #80f; box-shadow: 0 -2px 6px rgba(136,0,255,0.25); }
      100% { border-color: #f44; box-shadow: 0 -2px 6px rgba(255,68,68,0.25); }
    }
    .footer-toggle {
      position: absolute;
      bottom: 100%; /* flush: toggle bottom = footer top, zero gap */
      top: auto;
      left: 50%;
      transform: translateX(-50%);
      background: var(--hos-toggle-bg);
      border: 1px solid #f44; /* start of RGB cycle */
      border-bottom-style: none;
      border-radius: var(--radius) var(--radius) 0 0;
      color: var(--accent);
      cursor: pointer;
      padding: 5px 28px;
      font-size: 0.78rem;
      font-weight: 700;
      line-height: 1;
      z-index: calc(var(--z-page) + 1);
      animation: footer-toggle-rgb 10s linear infinite; /* slow pulse when collapsed */
      transition: color 0.15s, background 0.15s;
      white-space: nowrap;
      letter-spacing: 0.05em;
    }
    /* Speed up RGB when footer is open */
    .site-footer:not(.collapsed) .footer-toggle {
      animation-duration: 3s;
    }
    .footer-toggle:hover { color: var(--hos-ink-bright); background: var(--hos-toggle-hover-bg); }

    /* ── The unfinished-software warning (wipStrip below; the desktop app's gui/bottom_strip.rs).
       Fixed to the very bottom of every page, over the footer's panel (z-index 2100) so the folded
       footer slides away behind it, under the menus, help and tooltips. One line on a wide window;
       on a narrow one the words wrap and the link and version go under them, never cut off. ── */
    .hos-wip-strip {
      position: fixed;
      left: 0;
      right: 0;
      bottom: 0;
      z-index: var(--z-warning);
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 2px var(--space-lg, 12px);
      padding: 3px var(--space-lg, 12px);
      background: var(--warning-bg);
      border-top: var(--line-edge) var(--line-style) var(--warning);
      color: var(--text);
      font-size: var(--text-sm);
      line-height: 1.35;
      line-height: round(up, 1.35em, 1px); /* whole pixels, so what stands on the strip leaves no slit of the page */
    }
    .hos-wip-strip .hos-wip-sign { color: var(--warning); }
    .hos-wip-strip .hos-wip-line { flex: 1 1 24em; min-width: 0; }
    .hos-wip-strip .hos-wip-more { color: var(--warning); text-decoration: underline; white-space: nowrap; }
    .hos-wip-strip .hos-wip-more:hover { color: var(--text-strong); }
    .hos-wip-strip .hos-wip-version { color: var(--text-muted); white-space: nowrap; }
    /* Muted (2026-11-02): gone, and --hos-wip-h is 0px, so nothing stands over a gap. */
    .hos-wip-strip[hidden] { display: none; }
    /* Mute: reads like the link beside it; its menu opens above the strip. */
    .hos-wip-strip .hos-wip-mute-wrap { position: relative; white-space: nowrap; }
    .hos-wip-strip .hos-wip-mute { font: inherit; color: var(--warning); text-decoration: underline; background: none; border: 0; padding: 0; cursor: pointer; }
    .hos-wip-strip .hos-wip-mute:hover { color: var(--text-strong); }
    .hos-wip-strip .hos-wip-menu { position: absolute; right: 0; bottom: calc(100% + 6px); min-width: 14em; display: flex; flex-direction: column; gap: 2px; padding: var(--space-sm, 6px); background: var(--bg-card); border: var(--line); border-radius: var(--radius); box-shadow: 0 4px 14px rgba(0,0,0,0.35); }
    .hos-wip-strip .hos-wip-menu[hidden] { display: none; }
    .hos-wip-strip .hos-wip-menu-item { font: inherit; text-align: left; color: var(--text); background: none; border: 0; border-radius: var(--radius); padding: 4px 8px; cursor: pointer; }
    .hos-wip-strip .hos-wip-menu-item:hover, .hos-wip-strip .hos-wip-menu-item:focus-visible { background: var(--bg-hover); }
    .hos-wip-strip .hos-wip-menu-note { color: var(--text-muted); padding: 4px 8px; white-space: normal; }
    /* On a phone the folded footer's tab stands in the warning strip's last row, at its right end, which that
       row keeps free, so it lies over none of the page (2026-12-22: in the middle, on top of the strip, it lay
       over two of the homepage's choices). With the strip muted that is the window's bottom right corner.
       Folded, the footer goes over the strip in the stack with only its tab showing.
       --hos-tab-over is how far the tab reaches up over the page: nothing in the strip, its own height with
       the strip muted or the footer open. The chat's Send button and Settings' bar keep that clear. */
    :root[data-topbar="menu"] { --hos-foot-tab: 24px; --hos-tab-over: max(0px, var(--hos-foot-tab) - var(--hos-wip-h, 0px)); }
    :root[data-topbar="menu"]:has(.site-footer:not(.collapsed)) { --hos-tab-over: var(--hos-foot-tab); }
    @media (pointer: coarse) { :root[data-topbar="menu"] { --hos-foot-tab: var(--touch-target); } }
    :root[data-topbar="menu"] .footer-toggle { left: auto; right: 0; transform: none; padding: 0; width: var(--hos-foot-tab); height: var(--hos-foot-tab); }
    :root[data-topbar="menu"] .site-footer.collapsed { visibility: hidden; backdrop-filter: none; z-index: calc(var(--z-warning) + 1); }
    :root[data-topbar="menu"] .site-footer.collapsed .footer-toggle { visibility: visible; bottom: auto; top: calc(var(--hos-wip-h, 0px) - var(--hos-foot-tab) - 1px); /* 1px: the footer's own border */ }
    :root[data-topbar="menu"] .hos-wip-strip .hos-wip-version { display: inline-flex; align-items: center; min-height: var(--hos-foot-tab); margin-right: calc(var(--hos-foot-tab) - var(--space-lg, 12px)); }
    /* The shell's whole room at the bottom (2026-12-20): the strip, or the corners' bottom bar, that the
       footer stands on (--hos-wip-h), and the footer while it is open (--hos-foot-h, its height; 0px
       folded; the footer's fold below keeps it). Every page's end, window-tall box and element
       standing at the bottom keeps this clear, so an open footer covers nothing
       (scripts/tests/wip-strip-room-web.test.js). */
    :root { --hos-bottom-h: calc(var(--hos-wip-h, 0px) + var(--hos-foot-h, 0px)); }
    /* Keeps the end of the page, and the chat's message box, clear of the strip and the open footer. */
    .hos-bottom-spacer { display: block; flex: 0 0 auto; height: var(--hos-bottom-h, 0px); }

    /* ── Mobile / More menu: clean FULL-SCREEN popup ──
       The hamburger opens this as a full-screen overlay that fully covers the page
       (opaque var(--bg)), giving a clean separation between menu and page. Layout is
       a flex column: a NON-scrolling header band that pins the RGB close control at
       top-center so it never scrolls away (the "like the footer menu" feel the
       operator asked for), and a scrolling body that holds the grouped page list. */
    #mobile-hub-backdrop {
      /* Opaque so the page is instantly blanked while the drawer slides up. */
      position: fixed;
      inset: 0;
      background: var(--bg);
      z-index: var(--z-menu-1-drop);
      display: none;
    }
    #mobile-hub-backdrop.open { display: block; }
    #mobile-hub-drawer {
      position: fixed;
      inset: 0;
      width: 100vw;
      height: 100vh;
      background: var(--bg);
      z-index: calc(var(--z-menu-1-drop) + 1);
      display: flex;
      flex-direction: column;
      transform: translateY(100%);
      transition: transform 0.22s ease;
      box-sizing: border-box;
    }
    #mobile-hub-drawer.open { transform: translateY(0); }
    /* Header band: flex-shrink:0 so it never scrolls, keeping the close button put. */
    .mobile-hub-header {
      flex-shrink: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: var(--space-lg) var(--space-md);
      border-bottom: var(--line);
    }
    /* Circular RGB "channeling" close control: accent glow, cycles the same 6-stop
       rainbow the nav brand + active tabs use, so it reads as the same accent family. */
    #mobile-hub-close {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 3.25rem;
      height: 3.25rem;
      border-radius: 50%;
      background: var(--bg-card);
      border: 2px solid var(--accent);
      color: var(--text);
      font-size: 1.5rem;
      font-weight: 800;
      line-height: 1;
      cursor: pointer;
      font-family: inherit;
      touch-action: manipulation;
      animation: mobile-hub-close-rgb 3s linear infinite;
      transition: transform 0.12s ease;
    }
    #mobile-hub-close:hover { transform: scale(1.06); }
    #mobile-hub-close:focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; }
    /* Theme > Movement > "Hold the changing colors still" (data-no-rgb on <html>).
       theme.css already covers the other RGB elements; this covers the new button. */
    [data-no-rgb] #mobile-hub-close { animation: none; border-color: var(--accent); }
    @keyframes mobile-hub-close-rgb {
      /* Literal rainbow stops are inherent to the RGB accent effect (same 6-stop
         cycle as @keyframes channeling above); theme vars cannot express a gradient. */
      0%   { border-color:#f44; box-shadow:0 0 14px rgba(255,68,68,0.55); }
      16%  { border-color:#f80; box-shadow:0 0 14px rgba(255,136,0,0.55); }
      33%  { border-color:#ff0; box-shadow:0 0 14px rgba(255,255,0,0.55); }
      50%  { border-color:#0f4; box-shadow:0 0 14px rgba(0,255,68,0.55); }
      66%  { border-color:#08f; box-shadow:0 0 14px rgba(0,136,255,0.55); }
      83%  { border-color:#80f; box-shadow:0 0 14px rgba(136,0,255,0.55); }
      100% { border-color:#f44; box-shadow:0 0 14px rgba(255,68,68,0.55); }
    }
    /* Scrolling body: holds the page list, comfortable large touch targets. */
    .mobile-hub-scroll {
      flex: 1 1 auto;
      overflow-y: auto;
      -webkit-overflow-scrolling: touch;
      padding: var(--space-lg) var(--space-md) 2rem;
      box-sizing: border-box;
    }
    .mobile-hub-group {
      margin: 0 auto var(--space-lg);
      max-width: 30rem;
      border: var(--line);
      border-radius: var(--radius);
      background: var(--bg-card);
      overflow: hidden;
    }
    .mobile-hub-group h4 {
      margin: 0;
      padding: var(--space-md) var(--space-lg);
      font-size: 0.72rem;
      color: var(--text-muted);
      border-bottom: var(--line);
      text-transform: uppercase;
      letter-spacing: 0.08em;
    }
    .mobile-hub-group a {
      display: flex;
      align-items: center;
      min-height: 3rem;
      color: var(--text);
      text-decoration: none;
      padding: var(--space-md) var(--space-lg);
      font-size: 1rem;
      border-bottom: var(--line);
    }
    .mobile-hub-group a:last-child { border-bottom: none; }
    .mobile-hub-group a:hover,
    .mobile-hub-group a:focus-visible {
      background: var(--bg-secondary);
      color: var(--accent-hover);
      outline: none;
    }
    .mobile-hub-group a.active {
      color: var(--text);
      background: var(--bg-secondary);
      animation: channeling 3s linear infinite;
    }

    /* Collapsed developer/operator group. Styled to read as the same card as
       the h4 groups above it, so the only difference a visitor notices is
       that this one is closed until they open it. */
    .mobile-hub-dev > summary {
      margin: 0;
      padding: var(--space-md) var(--space-lg);
      font-size: 0.72rem;
      color: var(--text-muted);
      text-transform: uppercase;
      letter-spacing: 0.08em;
      cursor: pointer;
      list-style: none;
      display: flex;
      align-items: center;
      justify-content: space-between;
      min-height: 3rem;
      box-sizing: border-box;
    }
    .mobile-hub-dev[open] > summary { border-bottom: var(--line); }
    .mobile-hub-dev > summary::-webkit-details-marker { display: none; }
    .mobile-hub-dev > summary > span:last-child {
      font-size: 0.7rem;
      color: var(--accent);
      text-transform: none;
      letter-spacing: 0;
    }
    .mobile-hub-dev:not([open]) .mobile-hub-dev-hide, .mobile-hub-dev[open] .mobile-hub-dev-show { display: none; }
    .mobile-hub-dev > summary:hover,
    .mobile-hub-dev > summary:focus-visible {
      background: var(--bg-secondary);
      color: var(--text);
      outline: none;
    }

    /* ── Nav group wrappers ──
       Each wrapper sets the category color its tabs tint from, mirroring the
       native nav_group() categories (escape_menu.rs): red = platform entry
       (Humanity, Chat, Studio, Library), green = you (Profile, Home),
       sim purple = the game (Play, Quests, Tasks, Inventory, Crafting, Map),
       blue = tools (Dev), gray = Settings. */
    .hub-nav .nav-group-red,
    .hub-nav .nav-group-green,
    .hub-nav .nav-group-blue,
    .hub-nav .nav-group-sim,
    .hub-nav .nav-group-settings {
      display: inline-flex;
      align-items: center;
      gap: 0.2rem;
    }
    .hub-nav .nav-group-red      { --tab-cat: var(--nav-red);      --tab-cat-rgb: var(--nav-red-rgb); }
    .hub-nav .nav-group-green    { --tab-cat: var(--nav-green);    --tab-cat-rgb: var(--nav-green-rgb); }
    .hub-nav .nav-group-blue     { --tab-cat: var(--nav-blue);     --tab-cat-rgb: var(--nav-blue-rgb); }
    .hub-nav .nav-group-sim      { --tab-cat: var(--nav-sim);      --tab-cat-rgb: var(--nav-sim-rgb); }
    .hub-nav .nav-group-settings { --tab-cat: var(--nav-settings); --tab-cat-rgb: var(--nav-settings-rgb); }

    /* ── Responsive: hide flat tabs on mobile, show hamburger ── */
    @media (max-width: 768px) {
      .hub-nav { padding: 0 0.4rem; gap: 0.15rem; min-height: 36px; }
      .hub-nav .tab { display: none !important; }
      .hub-nav .nav-divider { display: none !important; }
      .hub-nav .nav-group-red,
      .hub-nav .nav-group-green,
      .hub-nav .nav-group-blue,
      .hub-nav .nav-group-sim,
      .hub-nav .nav-group-settings { display: none !important; }
      .hub-nav .spacer { display: none !important; }
      .hub-nav .mobile-menu-btn { display: inline-flex; align-items:center; justify-content:center; margin-left:auto; }
      .hub-nav-spacer { height: 37px; }
    }
    /* ── The phone's one-row bar (docs/design/navigation-redesign.md sections 2 and 11, 2026-12-01):
       shown where <html data-topbar="menu"> (under 768 px, or the person's choice), in place of the
       whole row; today's row everywhere else. Every control a finger tall (--touch-target). ── */
    .hub-nav .hos-bar { display: none; }
    :root[data-topbar="menu"] .hub-nav { padding: 0 6px; gap: 0; }
    :root[data-topbar="menu"] .hub-nav > :not(.hos-bar) { display: none !important; }
    :root[data-topbar="menu"] .hub-nav .hos-bar { display: flex; align-items: center; gap: 4px; flex: 1; min-width: 0; min-height: calc(var(--touch-target) + 6px); }
    :root[data-topbar="menu"] #hos-help-toggle { display: none !important; }
    .hos-bar .hos-bar-btn {
      display: inline-flex; align-items: center; justify-content: center; gap: 6px; flex-shrink: 0;
      min-width: var(--touch-target); min-height: var(--touch-target); padding: 0 8px; box-sizing: border-box;
      background: var(--bg-secondary); color: var(--text); border: var(--line); border-radius: var(--radius);
      font: inherit; font-size: 0.95rem; cursor: pointer; touch-action: manipulation;
    }
    .hos-bar .hos-bar-btn:not(:disabled):hover { background: var(--bg-hover); }
    .hos-bar .hos-bar-btn:disabled { opacity: var(--off-solid); cursor: default; }
    .hos-bar .hos-bar-back, .hos-bar .hos-bar-forward { padding: 0; }
    .hos-bar .hos-bar-forward .hos-i { transform: scaleX(-1); }
    .hos-bar .hos-bar-menu { border: 2px solid var(--accent); font-weight: 600; margin: 0 2px; }
    /* The bottom corners and their bands stand outside the bar, and need it too: without it an icon sits
       on the line's baseline, 5 points low. */
    .hos-bar .hos-i, .hos-corner .hos-i, .hos-corner-page .hos-i, .hos-band .hos-i { display: inline-flex; align-items: center; justify-content: center; line-height: 1; }
    .hos-bar .hos-h { font-weight: 900; color: var(--accent); font-size: 17px; }
    .hos-crumbs { flex: 1; min-width: 0; }
    .hos-crumbs ol { list-style: none; margin: 0; padding: 0; display: flex; align-items: center; min-width: 0; overflow: hidden; }
    .hos-crumbs li { display: flex; align-items: center; flex-shrink: 0; min-width: 0; white-space: nowrap; }
    .hos-crumbs li[hidden] { display: none; }
    .hos-crumbs li.hos-crumb-current { flex-shrink: 1; overflow: hidden; }
    .hos-crumbs.hos-fit-measure li.hos-crumb-current { flex-shrink: 0; }
    .hos-crumb-sep { color: var(--text-muted); padding: 0 4px; flex-shrink: 0; }
    .hos-crumbs .hos-crumb-face {
      display: inline-flex; align-items: center; gap: 5px; min-width: 0; min-height: var(--touch-target); padding: 0 6px;
      color: var(--text); background: transparent; border: 0; border-radius: var(--radius); font: inherit; font-size: 0.95rem;
      text-decoration: none; cursor: pointer; box-sizing: border-box;
    }
    .hos-crumbs a.hos-crumb-face:hover, .hos-crumbs button.hos-crumb-face:hover { background: var(--bg-hover); }
    .hos-crumbs .hos-crumb-home .hos-crumb-face, .hos-crumbs .hos-crumb-more .hos-crumb-face { min-width: var(--touch-target); justify-content: center; }
    .hos-crumbs .hos-crumb-current .hos-crumb-face { cursor: default; font-weight: 600; overflow: hidden; }
    .hos-crumbs .hos-crumb-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
    /* How the one-row bar's buttons show (the Aa choice, nav_display_mode; the corners' columns: navColumn): the H is its icon alone wherever icons show. */
    .hos-bar .hos-w-home { display: none; }
    :root[data-topbar="menu"] .hub-nav[data-navmode="icon"] .hos-bar .hos-w:not(.hos-w-keep) { display: none; }
    :root[data-topbar="menu"] .hub-nav[data-navmode="text"] .hos-bar .hos-i { display: none; }
    .hub-nav[data-navmode="text"] .hos-bar .hos-w-home { display: inline; }
    /* ── The four corners (navCorners in the script below; docs/design/navigation-redesign.md 13.8,
       rung 8): <html data-topbar="corners">, a screen wider than a phone's. The bars are the page's
       own colour (the ground, under the tint) and hold each corner's section: a box in the card colour
       clipped to its shape, its realm's colour showing round the inner side and the slant, ended at
       45 degrees (H, the bar's height, longer along the window's edge; e, the edge's width). ── */
    :root[data-topbar="corners"] {
      --hos-cb-h: var(--nav-primary-height, 48px);
      --hos-cb-e: var(--nav-active-border-width, 2.65px);
      /* Each side of the window keeps a column of icons (13.25): as wide as a bar is tall, or as the
         names ask where they show; navLayoutCorners sets the two widths and an icon's height. */
      --hos-side-l: var(--hos-cb-h);
      --hos-side-r: var(--hos-cb-h);
      --hos-row-h: 44px;
      /* The bottom bar stands where the warning strip would: the footer and the page's end stand on it. */
      --hos-wip-h: var(--hos-cb-h) !important;
    }
    /* The page stands between the two columns, and so do the shell's own fixed strips. */
    :root[data-topbar="corners"] body { padding-left: var(--hos-side-l) !important; padding-right: var(--hos-side-r) !important; }
    :root[data-topbar="corners"] .hos-parts, :root[data-topbar="corners"] .site-footer { left: var(--hos-side-l); right: var(--hos-side-r); }
    :root[data-topbar="corners"] .hub-nav { padding: 0; gap: 0; min-height: var(--hos-cb-h); background: transparent; backdrop-filter: none; border-bottom: 0; }
    :root[data-topbar="corners"] .hub-nav > :not(.hos-bar) { display: none !important; }
    :root[data-topbar="corners"] .nav-separator, :root[data-topbar="corners"] .hos-wip-strip { display: none !important; }
    :root[data-topbar="corners"] #hos-help-toggle { display: none !important; }
    /* The site's footer stands on the bottom bar (bottom: --hos-wip-h, the bar's height here). Folded,
       the rows' opaque warning strip covers it; the corners' bar is see-through between Play and
       Society, so folded it goes down its own height AND the bar's, wholly off the window, while its
       fold tab stays (2026-12-18, seen live: its links showed in the gap, cut by the window's edge). */
    :root[data-topbar="corners"] .site-footer.collapsed { transform: translateY(calc(100% + var(--hos-wip-h, 0px))); }
    /* The tab stands in the middle of the bottom bar, between Play's section and Society's, folded and
       open alike, so it lies over none of the page (2026-12-23, the operator's picture of Mission: above
       the bar it lay over the words in the middle of the page's end). It holds still while the footer
       slides: both go by the same distance in the same time. 1px: the footer's own border. */
    :root[data-topbar="corners"] { --hos-foot-tab: 24px; }
    @media (pointer: coarse) { :root[data-topbar="corners"] { --hos-foot-tab: var(--touch-target); } }
    :root[data-topbar="corners"] .footer-toggle {
      height: var(--hos-foot-tab); border-bottom-style: solid; border-radius: var(--radius);
      bottom: calc(-0.5 * (var(--hos-wip-h) + var(--hos-foot-tab)));
      transition: color 0.15s, background 0.15s, bottom 0.25s ease;
    }
    :root[data-topbar="corners"] .site-footer.collapsed .footer-toggle { bottom: calc(100% + 1px + 0.5 * (var(--hos-wip-h) - var(--hos-foot-tab))); }
    :root[data-topbar="corners"] .hub-nav .hos-bar { display: flex; align-items: flex-start; gap: 0; flex: 1; min-width: 0; height: var(--hos-cb-h); }
    .hos-bar-gap { flex: 1 1 0; min-width: 0; }
    .hos-corners-ground, .hos-corners-tint { position: fixed; inset: 0; pointer-events: none; }
    /* The ground and the tint are the page layer's top: over the page, under everything that floats. */
    .hos-corners-ground {
      z-index: calc(var(--z-page) + 98); background: var(--bg);
      /* The window less the page's own part of it: the four bars, the sky going on in them (hosSpacePane). */
      --hos-in-r: calc(100% - var(--hos-side-r)); --hos-in-b: calc(100% - var(--hos-cb-h));
      clip-path: polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, var(--hos-side-l) var(--hos-cb-h), var(--hos-in-r) var(--hos-cb-h), var(--hos-in-r) var(--hos-in-b), var(--hos-side-l) var(--hos-in-b), var(--hos-side-l) var(--hos-cb-h));
    }
    /* The window's edges in the colour of the realm you are in (corners.rs vignette): strongest at
       the edge, gone a share of the window's shorter side in; under the sections, which hide it. */
    .hos-corners-tint {
      z-index: calc(var(--z-page) + 99);
      --hos-tint: color-mix(in srgb, var(--hos-lit, transparent) calc(var(--realm-area-alpha) * 100%), transparent);
      --hos-tint-d: calc(min(100vw, 100vh) * var(--realm-area-depth));
      background: linear-gradient(to bottom, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to top, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to right, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to left, var(--hos-tint), transparent var(--hos-tint-d));
    }
    .hos-corners-tint[hidden] { display: none; }
    /* A phone showing the realms (13.21, corners.rs phone_vignette): the tint kept off the one-row bar,
       running along its foot, and the line under the bar in the lit realm's colour (corners.rs line). */
    :root[data-topbar="menu"][data-realms] .hos-corners-tint { top: var(--hos-nav-h, 0px); }
    :root[data-topbar="menu"][data-realm-lit] .nav-separator { animation: none; background: var(--hos-lit); }
    .hos-corners-bottom {
      position: fixed; left: 0; right: 0; bottom: 0; height: var(--hos-cb-h); z-index: var(--z-menu-1);
      display: flex; align-items: flex-end; font-size: 15px; pointer-events: none;
    }
    .hos-corners-bottom > * { pointer-events: auto; }
    .hos-corners-bottom > .hos-bar-gap { pointer-events: none; }
    /* A section and the band on its end are the bar's height, their slants as long, so they end at 45
       degrees. */
    .hos-sec, .hos-band { --hos-sh: var(--hos-cb-h); }
    .hos-sec {
      position: relative; isolation: isolate; display: flex; align-items: center; gap: 4px; min-width: 0;
      flex: 0 1 auto; box-sizing: border-box; background: var(--realm); height: var(--hos-sh);
    }
    .hos-corners-bottom > .hos-sec, .hos-corners-bottom > .hos-band { align-self: flex-end; }
    /* Its ground, behind the section's own content (it isolates: the page under it is not reached): the
       deepest of its realm's three shades (13.26, 2026-12-22, the operator: "That way it's not just
       black?"), its column a step darker still (13.30); its corner's triangle is the brightest, the band on its end the one between. */
    .hos-sec::before { content: ''; position: absolute; inset: 0; z-index: calc(var(--z-page) - 1); background: var(--realm-deep); }
    .hos-sec[data-corner="top_left"] { flex: none; padding-right: var(--hos-sh); clip-path: polygon(0 0, 100% 0, calc(100% - var(--hos-sh)) 100%, 0 100%); }
    .hos-sec[data-corner="top_left"]::before { clip-path: polygon(0 0, calc(100% - var(--hos-cb-e) * 1.4142) 0, calc(100% - var(--hos-sh) - var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e)), 0 calc(100% - var(--hos-cb-e))); }
    .hos-sec[data-corner="top_right"] { flex: none; padding-left: var(--hos-sh); clip-path: polygon(0 0, 100% 0, 100% 100%, var(--hos-sh) 100%); }
    .hos-sec[data-corner="top_right"]::before { clip-path: polygon(calc(var(--hos-cb-e) * 1.4142) 0, 100% 0, 100% calc(100% - var(--hos-cb-e)), calc(var(--hos-sh) + var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e))); }
    .hos-sec[data-corner="bottom_left"] { flex: none; padding-right: var(--hos-sh); clip-path: polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, 0 100%); }
    .hos-sec[data-corner="bottom_left"]::before { clip-path: polygon(0 var(--hos-cb-e), calc(100% - var(--hos-sh) - var(--hos-cb-e) * 0.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-e) * 1.4142) 100%, 0 100%); }
    .hos-sec[data-corner="bottom_right"] { flex: none; padding-left: var(--hos-sh); clip-path: polygon(var(--hos-sh) 0, 100% 0, 100% 100%, 0 100%); }
    .hos-sec[data-corner="bottom_right"]::before { clip-path: polygon(calc(var(--hos-sh) + var(--hos-cb-e) * 0.4142) var(--hos-cb-e), 100% var(--hos-cb-e), 100% 100%, calc(var(--hos-cb-e) * 1.4142) 100%); }
    /* A corner: its triangle in the window's corner, the icon in the very corner in the corner ink,
       its word beside the slope (corners.rs cell and paint, level words). */
    .hos-corner {
      position: relative; flex: none; align-self: flex-start; height: var(--hos-cb-h); display: flex; align-items: center; box-sizing: border-box;
      padding: 0 12px 0 calc(var(--hos-cb-h) / 2 + 0.6em + 6px); color: var(--realm-quiet); text-decoration: none;
      font: inherit; white-space: nowrap;
    }
    .hos-corner[data-corner$="right"] { padding: 0 calc(var(--hos-cb-h) / 2 + 0.6em + 6px) 0 12px; }
    .hos-corner:hover, .hos-corner:focus-visible { background: var(--realm-under); color: var(--realm-on-under); }
    .hos-corner-tri {
      position: absolute; width: var(--hos-cb-h); height: var(--hos-cb-h); color: var(--realm-on-bright);
      background: var(--realm-bright);
    }
    .hos-corner:focus-visible .hos-corner-tri { box-shadow: inset 0 0 0 2px var(--realm-on-bright); }
    .hos-corner-tri .hos-i { position: absolute; width: 18px; height: 18px; }
    .hos-corner-tri .hos-i svg { width: 18px; height: 18px; }
    .hos-corner[data-corner="top_left"] > .hos-corner-tri { left: 0; top: 0; clip-path: polygon(0 0, 100% 0, 0 100%); }
    .hos-corner[data-corner="top_left"] > .hos-corner-tri .hos-i { left: 7%; top: 7%; }
    .hos-corner[data-corner="top_right"] > .hos-corner-tri { right: 0; top: 0; clip-path: polygon(0 0, 100% 0, 100% 100%); }
    .hos-corner[data-corner="top_right"] > .hos-corner-tri .hos-i { right: 7%; top: 7%; }
    .hos-corner[data-corner="bottom_left"] > .hos-corner-tri { left: 0; bottom: 0; clip-path: polygon(0 0, 100% 100%, 0 100%); }
    .hos-corner[data-corner="bottom_left"] > .hos-corner-tri .hos-i { left: 7%; bottom: 7%; }
    .hos-corner[data-corner="bottom_right"] > .hos-corner-tri { right: 0; bottom: 0; clip-path: polygon(100% 0, 100% 100%, 0 100%); }
    .hos-corner[data-corner="bottom_right"] > .hos-corner-tri .hos-i { right: 7%; bottom: 7%; }
    /* A round picture stands whole in the corner, as tall as the bar leaves it, in place of the triangle (13.40, corners.rs ROUND_ROOM). */
    .hos-corner[data-corner] > .hos-corner-tri:has(.hos-i-picture) { background: none; clip-path: none; }
    .hos-corner[data-corner] > .hos-corner-tri .hos-i-picture { inset: 4px; width: auto; height: auto; }
    .hos-corner[data-corner$="left"]:has(.hos-i-picture) { padding-left: calc(var(--hos-cb-h) + 4px); }
    .hos-corner[data-corner$="right"]:has(.hos-i-picture) { padding-right: calc(var(--hos-cb-h) + 4px); }
    .hos-corner:focus-visible .hos-corner-tri:has(.hos-i-picture) { box-shadow: none; }
    .hos-corner:focus-visible .hos-i-picture { border-radius: 50%; box-shadow: 0 0 0 2px var(--realm-on-under); }
    .hos-corner-tri .hos-i-picture svg { display: block; width: 100%; height: 100%; }
    /* EVERY REALM'S PAGES IN A COLUMN FROM ITS CORNER (realm_buttons.rs column; 13.25, 2026-12-22, the
       operator: "Icons go vertical from their corner icon with its label. Icons can be by themselves"):
       down the window's side from the top corners, up it from the bottom ones, the first page nearest
       the corner, a box a step darker than its corner's word (13.30, 2026-12-23, "the vertical section should be
       darker than the life button red") joined to its section and edged in its realm's colour, ended at 45 degrees (S, the slant: the bar's height, as the sections').
       The page on screen's is marked in the realm's colour with a bar of its bright shade at the
       window's side. Where not every icon fits, the
       last is More (navLayoutCorners). */
    .hos-col {
      --hos-col-s: var(--hos-slant, var(--hos-cb-h)); position: fixed; isolation: isolate; box-sizing: border-box; width: var(--hos-side); pointer-events: auto;
      display: flex; flex-direction: column; align-items: stretch; background: var(--realm); font-size: 15px; white-space: nowrap;
    }
    .hos-col::before { content: ''; position: absolute; inset: 0; z-index: calc(var(--z-page) - 1); background: var(--realm-column); }
    .hos-col[data-corner$="left"] { --hos-side: var(--hos-side-l); left: 0; }
    .hos-col[data-corner$="right"] { --hos-side: var(--hos-side-r); right: 0; }
    .hos-col[data-corner^="top"] { top: calc(var(--hos-cb-h) - var(--hos-cb-e)); padding: calc(var(--hos-cb-e) + var(--hos-air, 0px)) 0 var(--hos-col-s); }
    .hos-col[data-corner^="bottom"] { bottom: calc(var(--hos-cb-h) - var(--hos-cb-e)); padding: var(--hos-col-s) 0 calc(var(--hos-cb-e) + var(--hos-air, 0px)); flex-direction: column-reverse; }
    .hos-col[data-corner="top_left"] { clip-path: polygon(0 0, 100% 0, 100% calc(100% - var(--hos-col-s)), calc(100% - var(--hos-col-s)) 100%, 0 100%); }
    .hos-col[data-corner="top_left"]::before { clip-path: polygon(0 0, calc(100% - var(--hos-cb-e)) 0, calc(100% - var(--hos-cb-e)) calc(100% - var(--hos-col-s) - var(--hos-cb-e) * 0.4142), calc(100% - var(--hos-col-s) - var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e)), 0 calc(100% - var(--hos-cb-e))); }
    .hos-col[data-corner="top_right"] { clip-path: polygon(0 0, 100% 0, 100% 100%, var(--hos-col-s) 100%, 0 calc(100% - var(--hos-col-s))); }
    .hos-col[data-corner="top_right"]::before { clip-path: polygon(var(--hos-cb-e) 0, 100% 0, 100% calc(100% - var(--hos-cb-e)), calc(var(--hos-col-s) + var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e)), var(--hos-cb-e) calc(100% - var(--hos-col-s) - var(--hos-cb-e) * 0.4142)); }
    .hos-col[data-corner="bottom_left"] { clip-path: polygon(0 0, calc(100% - var(--hos-col-s)) 0, 100% var(--hos-col-s), 100% 100%, 0 100%); }
    .hos-col[data-corner="bottom_left"]::before { clip-path: polygon(0 var(--hos-cb-e), calc(100% - var(--hos-col-s) - var(--hos-cb-e) * 0.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-e)) calc(var(--hos-col-s) + var(--hos-cb-e) * 0.4142), calc(100% - var(--hos-cb-e)) 100%, 0 100%); }
    .hos-col[data-corner="bottom_right"] { clip-path: polygon(var(--hos-col-s) 0, 100% 0, 100% 100%, 0 100%, 0 var(--hos-col-s)); }
    .hos-col[data-corner="bottom_right"]::before { clip-path: polygon(calc(var(--hos-col-s) + var(--hos-cb-e) * 0.4142) var(--hos-cb-e), 100% var(--hos-cb-e), 100% 100%, var(--hos-cb-e) 100%, var(--hos-cb-e) calc(var(--hos-col-s) + var(--hos-cb-e) * 0.4142)); }
    .hos-corner-page {
      display: flex; align-items: center; justify-content: center; gap: 10px; flex: none; box-sizing: border-box; height: var(--hos-row-h); min-height: 0; min-width: 0;
      padding: 0 10px; border: 0; border-radius: 5px; background: transparent; color: var(--realm-quiet-column); text-decoration: none; font: inherit; cursor: pointer;
    }
    .hos-corner-page .hos-i, .hos-corner-page .hos-i svg { width: 20px; height: 20px; flex: none; }
    .hos-corner-page:hover { background: var(--realm-under); color: var(--realm-on-under); outline: var(--hover-outline-width, 1px) solid var(--realm-on-under); outline-offset: -1px; }
    .hos-corner-page:focus-visible { background: var(--realm-under); color: var(--realm-on-under); outline: 2px solid var(--realm-on-under); outline-offset: -2px; }
    .hos-corner-page[aria-current], .hos-corner-page[aria-pressed="true"] { background: var(--realm); box-shadow: inset 4px 0 0 var(--realm-bright); color: var(--realm-on); }
    .hos-corner-page[aria-current]:focus-visible, .hos-corner-page[aria-pressed="true"]:focus-visible { outline-color: var(--realm-on); }
    .hos-col[data-corner$="right"] .hos-corner-page[aria-current], .hos-col[data-corner$="right"] .hos-corner-page[aria-pressed="true"] { box-shadow: inset -4px 0 0 var(--realm-bright); }
    /* The question mark ends its column on a darker part of it, the slanted end with it (13.33, 2026-12-28, the
       operator: "a darker gray section in the vertical area"; realm_shades.rs end). */
    .hos-col-names { --hos-col-end: color-mix(in srgb, var(--realm-column) 60%, black) calc(var(--hos-col-s) + var(--hos-row-h)), var(--realm-column) 0; } /* theme-exempt: the corners' shades are the same in both themes */
    .hos-col-names[data-corner^="top"]::before { background: linear-gradient(to top, var(--hos-col-end)); }
    .hos-col-names[data-corner^="bottom"]::before { background: linear-gradient(to bottom, var(--hos-col-end)); }
    /* The question mark calls for the eye (13.34, 2026-12-28): the menu's moving colours on its icon and in a ring
       round it, the ones an active button and the lit corner's word take; under the pointer or the keyboard it is a
       button like the others. Held still ([data-no-rgb], Reduce Motion) it keeps its ink and a quiet ring. */
    .hos-corner-names { box-shadow: inset 0 0 0 2px currentColor; }
    .hos-corner-names:not(:hover):not(:focus-visible):not([aria-pressed="true"]) { animation: hos-lit-word 3s linear infinite; }
    [data-no-rgb] .hos-corner-names, [data-reduced-motion] .hos-corner-names { animation: none !important; }
    .hos-corner-under { display: none; }
    /* EACH NAME UNDER ITS ICON (13.36, 2026-12-28, the operator: "Like profile button icon with profile text below it",
       "Yes, make it normal"; realm_buttons.rs word_under), and with the icons alone the question mark's word (13.34).
       navLayoutCorners gives the sizes, and a long word its smaller one. */
    .hos-col.hos-named .hos-corner-page, .hos-col.hos-icons.hos-tall .hos-corner-names { flex-direction: column; justify-content: center; gap: 0; padding: 0 5px; }
    .hos-col.hos-named .hos-corner-page-word, .hos-col.hos-named .hos-corner-under, .hos-col.hos-icons.hos-tall .hos-corner-under { display: block; font-size: var(--hos-under-f); line-height: var(--hos-under-l); white-space: nowrap; }
    .hos-col.hos-named .hos-corner-names .hos-corner-page-word { display: none; }
    /* In a tight button its word stands clear of its frame. */
    .hos-col.hos-named.hos-tight .hos-corner-names { padding-bottom: 3px; }
    .hos-col.hos-named.hos-tight .hos-corner-names .hos-i, .hos-col.hos-named.hos-tight .hos-corner-names .hos-i svg { width: calc(var(--hos-under-i) - 4px); height: calc(var(--hos-under-i) - 4px); }
    .hos-col.hos-named .hos-corner-page .hos-i, .hos-col.hos-named .hos-corner-page .hos-i svg { width: var(--hos-under-i); height: var(--hos-under-i); }
    .hos-corner-page[hidden] { display: none; }
    .hos-col.hos-icons .hos-corner-page-word { display: none; }
    /* The names alone ("How buttons show"), from the window's side inward. */
    .hos-col.hos-texts .hos-corner-page { justify-content: flex-start; }
    .hos-col[data-corner$="right"].hos-texts .hos-corner-page { flex-direction: row-reverse; }
    .hos-col.hos-texts .hos-corner-page .hos-i { display: none; }
    /* What a column's icon is, beside it (cornerLine; widgets/hint.rs line): its name in bold, then
       what it does, as one line with it; on the right the same from the right, the name nearest its
       icon. The bars' own open so past the bar's edge. */
    .hos-tip-line { position: fixed; z-index: var(--z-tooltip); pointer-events: none; box-sizing: border-box; display: flex; align-items: center; gap: 14px; width: max-content; padding: 6px 14px; font-size: 13px; line-height: 1.35; background: rgba(8,8,10,0.97); border: 1px solid rgba(130,130,140,0.35); border-radius: var(--radius); box-shadow: 0 8px 24px rgba(0,0,0,0.55); } /* theme-exempt: a hint is dark in both themes */
    #hos-corner-tip[hidden] { display: none; }
    .hos-tip-line.hos-tip-right { flex-direction: row-reverse; text-align: right; }
    .hos-tip-line.hos-tip-col { min-height: var(--hos-row-h); box-shadow: none; border-radius: 0 var(--radius) var(--radius) 0; }
    .hos-tip-line.hos-tip-col.hos-tip-right { border-radius: var(--radius) 0 0 var(--radius); }
    .hos-tip-line b { flex: none; font-size: 15px; font-weight: 700; color: #fff; white-space: nowrap; } /* theme-exempt: the always-dark hint */
    .hos-tip-line span { max-width: min(880px, 45vw); color: #b9c2d0; } /* theme-exempt: the always-dark hint */
    /* EVERY BUTTON'S NAME AT ONCE (web/shared/every-name.js; 13.33): the same lines, each inside its icon's own row,
       two rows of words at most; a name alone for an icon in a bar or on the page, with a thin line to one a row away. */
    .hos-every-name { --hos-tip-reach: max(33.33vw, min(460px, calc((100vw - 260px) / 2))); position: static; pointer-events: none; }
    .hos-every-name .hos-tip-line { height: var(--hos-row-h); min-height: 0; padding: 0 14px; overflow: hidden; }
    .hos-every-name .hos-tip-line span { flex: 0 1 auto; min-width: 0; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: hidden; font-size: min(13px, calc((var(--hos-row-h) - 2px) / 2.5)); line-height: 1.25; text-align: left; }
    .hos-tip-name { position: fixed; z-index: var(--z-tooltip); pointer-events: none; box-sizing: border-box; display: flex; align-items: center; gap: 8px; max-width: 240px; padding: 3px 8px; font-size: 14px; font-weight: 700; line-height: 1.3; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; background: rgba(8,8,10,0.97); border: 1px solid rgba(130,130,140,0.35); border-radius: var(--radius-sm); color: #fff; } /* theme-exempt: the always-dark hint */
    .hos-tip-name .hos-i, .hos-tip-name .hos-i svg { width: 16px; height: 16px; flex: none; }
    .hos-tip-lead { position: fixed; z-index: var(--z-tooltip); pointer-events: none; width: 1px; background: #fff; } /* theme-exempt: the always-dark hint */
    /* THE PAGES FOLDED TOGETHER (13.23, 2026-12-21; the app's src/gui/pages/menu/parts_strip.rs), a link
       for each, the one on screen marked in the realm's colour. With the four corners they are slanted
       tabs in the top bar, right of Back and Forward (.hos-bar-tabs, 13.28, the operator, 2026-12-23: "Let's
       move the other pages to the top to the right of the back/forward arrows. Make sure to put a diagnol
       border between those."): they lean as the clock does, the realm's own colour showing as a line on
       every slant (--l, the edge's width along the bar) and along the foot; the grounds go on where Forward's left
       off, each a step darker than the one before (--fade, navPartsStrip; 13.29, the operator: "We should have
       this fade with red like the yellow of the top right corner"), and the open one has a bright foot. The names give way to the icons where they do not fit
       before the bell. Where not even those do, and on a phone, the strip under the bar (.hos-parts), in
       the same fixed nav: there each is a finger tall and the names slide sideways (navPartsFit). */
    .hos-bar-tabs { --l: calc(var(--hos-cb-e) * 1.4142); display: flex; flex: none; height: var(--hos-cb-h); margin-left: calc(-1 * var(--hos-cb-h)); padding: 0 var(--l); box-sizing: border-box; background: var(--realm); clip-path: polygon(var(--hos-cb-h) 0, 100% 0, calc(100% - var(--hos-cb-h)) 100%, 0 100%); }
    .hos-bar-tabs[hidden] { display: none; }
    .hos-bar-tabs .hos-part {
      --tab: color-mix(in srgb, black var(--fade), var(--realm)); /* theme-exempt: the corners' shades are the same in both themes */
      --foot: linear-gradient(to top, var(--realm) var(--hos-cb-e), transparent 0);
      position: relative; isolation: isolate; height: 100%; box-sizing: border-box; padding: 0 calc(var(--hos-cb-h) / 2 + 20px); margin-left: calc(var(--l) - var(--hos-cb-h)); border-radius: 0;
      background: var(--tab); color: var(--realm-quiet-forward); outline: none; white-space: nowrap;
      clip-path: polygon(var(--hos-cb-h) 0, 100% 0, calc(100% - var(--hos-cb-h)) 100%, 0 100%);
    }
    .hos-bar-tabs .hos-part:first-child { margin-left: 0; }
    .hos-bar-tabs .hos-part::before { content: ''; position: absolute; inset: 0; z-index: calc(var(--z-page) - 1); background: var(--foot), var(--tab); }
    .hos-bar-tabs .hos-part[aria-current] { --foot: linear-gradient(to top, var(--realm-bright) 4px, transparent 0); box-shadow: none; color: var(--realm-on-forward); }
    .hos-bar-tabs .hos-part:not([aria-current]):hover, .hos-bar-tabs .hos-part:not([aria-current]):focus-visible { --tab: var(--realm-under); color: var(--realm-on-under); }
    .hos-bar-tabs .hos-part:hover, .hos-bar-tabs .hos-part:focus-visible { background: var(--text-strong); outline: none; }
    .hos-bar-tabs .hos-part:hover::before, .hos-bar-tabs .hos-part:focus-visible::before { clip-path: polygon(calc(var(--hos-cb-h) + var(--hos-cb-e) * 0.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-e) * 2.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-h) - var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e)), calc(var(--hos-cb-e) * 2.4142) calc(100% - var(--hos-cb-e))); }
    .hos-bar-tabs.hos-icons .hos-w { display: none; }
    .hos-parts { position: fixed; left: 0; right: 0; z-index: calc(var(--z-page) + 10); box-sizing: border-box; display: flex; align-items: stretch; height: 40px; background: var(--bg-secondary); border-bottom: var(--line); overflow-x: auto; overflow-y: hidden; scrollbar-width: none; white-space: nowrap; }
    .hos-parts[hidden] { display: none; }
    .hos-part { display: flex; align-items: center; gap: 10px; padding: 0 10px; border-radius: 5px; color: var(--text-secondary); text-decoration: none; font: inherit; flex: none; }
    .hos-part .hos-i { display: inline-flex; align-items: center; justify-content: center; line-height: 1; }
    .hos-part .hos-i, .hos-part .hos-i svg { width: 18px; height: 18px; flex: none; }
    .hos-part:hover { background: var(--hover-fill); color: var(--text-strong); outline: var(--hover-outline-width, 1px) solid var(--hover-outline); outline-offset: -1px; }
    .hos-part:focus-visible { background: var(--hover-fill); color: var(--text-strong); outline: 2px solid var(--border-focus); outline-offset: -2px; }
    .hos-part[aria-current] { background: color-mix(in srgb-linear, var(--realm) 16%, var(--bg-card)); box-shadow: inset 4px 0 0 var(--realm); color: var(--text-strong); }
    .hos-part-desktop .hos-w { color: var(--text-muted); }
    .hos-parts.hos-icons .hos-w { display: none; }
    @media (max-width: 768px), (pointer: coarse) { .hos-parts { height: calc(var(--touch-target) + 1px); } .hos-part { min-width: var(--touch-target); justify-content: center; } }
    /* With the keyboard up a phone held sideways keeps 190 of its 412: what is left is the page's, not
       the strip's or the warning's, both back when the keyboard goes (2026-12-22). */
    @media (max-height: 260px) { .hos-parts, .hos-wip-strip { display: none !important; } }
    /* The realm you are in: its word in the menu's cycling colours (the two rows' active button's),
       underlined in its realm's bright shade so it is said without colour too; its ink where motion is off. */
    .hos-corner.hos-lit .hos-corner-word { text-decoration: underline 2px var(--realm-bright); text-underline-offset: 3px; animation: hos-lit-word 6s linear infinite; }
    @keyframes hos-lit-word {
      0%, 100% { color: #ff9a9a; } 16% { color: #ffc98a; } 33% { color: #fff38a; }
      50% { color: #9affb0; } 66% { color: #9acbff; } 83% { color: #d29aff; }
    }
    [data-reduced-motion] .hos-corner.hos-lit .hos-corner-word { animation: none; color: var(--realm-on-deep); }
    /* A band on a slanted end (corners.rs sliver): a parallelogram in its corner's own colour, the shade
       between the triangle's and the column's (the WIP badge in the warning's), H wider than its middle
       and overlapping the section's slant by H; edged in the strong text colour
       under the pointer, holding the keyboard, or while what it opens is open (corners.rs band_shape). */
    .hos-band {
      position: relative; isolation: isolate; flex: none; display: flex; align-items: center; justify-content: center;
      box-sizing: border-box; height: var(--hos-sh); color: var(--text-on-accent); background: var(--hos-band);
      border: 0; font: inherit; text-decoration: none; cursor: pointer; outline: none;
    }
    .hos-band::before { content: ''; position: absolute; inset: 0; z-index: calc(var(--z-page) - 1); background: var(--hos-band); }
    .hos-band:hover, .hos-band:focus-visible, .hos-band[aria-expanded="true"] { background: var(--text-strong); }
    .hos-band-clock, .hos-band-back, .hos-band-forward { clip-path: polygon(var(--hos-sh) 0, 100% 0, calc(100% - var(--hos-sh)) 100%, 0 100%); }
    .hos-band-clock::before, .hos-band-back::before, .hos-band-forward::before { clip-path: polygon(calc(var(--hos-sh) + var(--hos-cb-e) * 0.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-e) * 2.4142) var(--hos-cb-e), calc(100% - var(--hos-sh) - var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e)), calc(var(--hos-cb-e) * 2.4142) calc(100% - var(--hos-cb-e))); }
    /* The WIP badge, the size, the language and the bell after it, and Download lean the other way ("\\"),
       each on a section or a band that ends that way: System's start and Play's end (corners.rs sliver takes its section's slant; 2026-12-20, the
       operator: "the go into world being download is good but, it's flipped wrong"). */
    .hos-band-wip, .hos-band-size, .hos-band-lang, .hos-band-bell, .hos-band-download { clip-path: polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, var(--hos-sh) 100%); }
    .hos-band-wip::before, .hos-band-size::before, .hos-band-lang::before, .hos-band-bell::before, .hos-band-download::before { clip-path: polygon(calc(var(--hos-cb-e) * 2.4142) var(--hos-cb-e), calc(100% - var(--hos-sh) - var(--hos-cb-e) * 0.4142) var(--hos-cb-e), calc(100% - var(--hos-cb-e) * 2.4142) calc(100% - var(--hos-cb-e)), calc(var(--hos-sh) + var(--hos-cb-e) * 0.4142) calc(100% - var(--hos-cb-e))); }
    .hos-band-clock, .hos-band-download { --hos-band: var(--realm); color: var(--realm-on); }
    .hos-band-clock { margin-left: calc(-1 * var(--hos-sh)); padding: 0 calc(var(--hos-sh) / 2 + 0.6em + 4px); }
    .hos-band-clock[hidden] { display: none; }
    /* Back and Forward after it, each a step darker (13.29, 2026-12-23, the operator: "We should have this fade
       with red like the yellow of the top right corner"; realm_shades.rs BACK, FORWARD), as wide as the bell;
       an arrow with nowhere to go sinks into its band. */
    .hos-band-back, .hos-band-forward { margin-left: calc(-1 * var(--hos-sh)); width: calc(var(--hos-sh) + 64px); }
    .hos-band-back { --hos-band: var(--realm-back); color: var(--realm-on-back); }
    .hos-band-forward { --hos-band: var(--realm-forward); color: var(--realm-on-forward); }
    .hos-band:disabled { background: var(--hos-band); cursor: default; }
    .hos-band:disabled .hos-i { opacity: 0.4; }
    .hos-band-clock time { font-family: var(--font-mono, ui-monospace, Consolas, monospace); font-variant-numeric: tabular-nums; white-space: nowrap; }
    /* The four bands past System's corner (corners.rs narrow_band_width, paint_along; 13.32, 2026-12-25, the
       operator: "Can we angle the percentage like WIP?", "Let's do the bell and language one too"): as wide as a
       line of words lying along the slant needs, and what stands on each lies along it. */
    .hos-band-wip, .hos-band-size, .hos-band-lang, .hos-band-bell { margin-right: calc(-1 * var(--hos-sh)); width: calc(var(--hos-sh) + 1.4142 * (1.2em + 8px)); padding: 0; }
    .hos-band-wip { --hos-band: var(--warning); }
    .hos-slant { transform: rotate(45deg); font-weight: 700; white-space: nowrap; }
    .hos-band-download { margin-left: calc(-1 * var(--hos-sh)); gap: 8px; padding: 0 calc(var(--hos-sh) / 2 + 16px); white-space: nowrap; }
    .hos-band-download .hos-i, .hos-band-download .hos-i svg, .hos-band-bell .hos-i svg { width: 20px; height: 20px; }
    /* Past the WIP badge (13.28, 2026-12-23, the operator: "add the language selector to the left of the
       WIP button with a darker yellow background. Then to the left of that the notifcation bell with an
       even dark yellow background while there's a new notification. Black background while no new
       notification."; 13.32, "add the UI scale button to the right of the language button ... to the left
       of wip"): the size on a gold half a step down from the badge's yellow, the language a step down, the
       bell on the lowest while a notice waits, else on the bar's own ground, both inside a line of the
       yellow between. */
    .hos-band-size { --hos-band: var(--warning-gold); color: var(--warning-gold-on); }
    .hos-band-lang { --hos-band: var(--warning-dark); color: var(--warning-dark-on); }
    .hos-band-bell { --hos-band: var(--bg); color: var(--text); }
    .hos-band-bell:not(:hover):not(:focus-visible):not([aria-expanded="true"]) { background: var(--warning-deep); }
    .hos-band-bell.hos-chat-waiting { --hos-band: var(--warning-low); color: var(--warning-low-on); }
    .hos-band-bell .hos-chat-mark { position: relative; display: inline-flex; transform: rotate(45deg); }
    /* Its two numbers along the slant, each in the middle of what is left between the bell and the band's end
       (bell.rs): from people above it, from the game below it. */
    .hos-bell-n {
      --n: 0.85em; position: absolute; left: 50%; top: 50%; font-size: var(--n); font-weight: 700; line-height: 1; white-space: nowrap; pointer-events: none;
      --d: calc((11px + (var(--hos-sh) / 2 - var(--hos-cb-e)) * 1.4142 - 0.36em) / 2);
    }
    .hos-bell-n[data-place="above"] { transform: translate(-50%, -50%) rotate(45deg) translateX(calc(-1 * var(--d))); }
    .hos-bell-n[data-place="below"] { transform: translate(-50%, -50%) rotate(45deg) translateX(var(--d)); }
    /* THE LANGUAGE AND THE SIZE (the app's src/gui/pages/menu/word_button.rs; 13.24, 13.32) in the two
       rows and on the Menu page (with the corners they are the bands above): what each shows is its own
       choice. The language's list holds the picture for translation and every language's own name in its own
       script, so nobody needs to read the page to use it. */
    .hos-lang, .hos-size {
      display: inline-flex; align-items: center; justify-content: center; flex: none; box-sizing: border-box; cursor: pointer;
      min-width: 38px; min-height: 28px; padding: 0 5px; border: 0; border-radius: 5px; background: transparent; color: var(--text-secondary); font: inherit; white-space: nowrap;
    }
    /* Room for three digits whatever it says, so nothing beside it moves. */
    .hos-size { min-width: calc(5ch + 10px); font-variant-numeric: tabular-nums; }
    .hos-lang:hover, .hos-size:hover { background: var(--hover-fill); color: var(--text-strong); outline: var(--hover-outline-width, 1px) solid var(--hover-outline); outline-offset: -1px; }
    .hos-lang:focus-visible, .hos-size:focus-visible { background: var(--hover-fill); color: var(--text-strong); outline: 2px solid var(--border-focus); outline-offset: -2px; }
    .hos-lang[aria-expanded="true"], .hos-size[aria-expanded="true"] { background: color-mix(in srgb-linear, var(--accent) 16%, var(--bg-card)); box-shadow: inset 4px 0 0 var(--accent); color: var(--text-strong); }
    @media (max-width: 768px), (pointer: coarse) { .hos-lang { min-width: var(--touch-target); } .hos-size { min-width: max(var(--touch-target), calc(5ch + 10px)); } .hos-lang, .hos-size { min-height: var(--touch-target); } }
    /* THE SIZE OF EVERYTHING, open under its button (size_button.rs; 13.32). Every length is a number of
       pixels times --k, worked out as it opens (navSizePlace) and held until it closes, so nothing in it moves
       under the pointer while everything else changes its size. */
    .hos-size-pop {
      --k: 1; position: fixed; z-index: var(--z-menu-1-drop); box-sizing: border-box; width: calc(264px * var(--k)); max-width: calc(100vw - 8px); padding: calc(12px * var(--k));
      display: flex; flex-direction: column; gap: calc(6px * var(--k)); font-size: calc(15px * var(--k)); line-height: 1.35;
      background: var(--bg-card); color: var(--text); border: max(1px, calc(1px * var(--k))) solid var(--warning-gold); border-radius: calc(var(--radius) * var(--k)); box-shadow: 0 4px 14px rgba(0,0,0,0.35);
    }
    .hos-size-pop[hidden] { display: none; }
    /* Its point at the button. */
    .hos-size-pop::before {
      content: ''; position: absolute; left: calc(var(--at, 50%) - 5px * var(--k)); top: 0; width: calc(10px * var(--k)); height: calc(10px * var(--k)); transform: translateY(-50%) rotate(45deg);
      background: var(--bg-card); border: solid var(--warning-gold); border-width: max(1px, calc(1px * var(--k))) 0 0 max(1px, calc(1px * var(--k)));
    }
    .hos-size-pop strong { color: var(--text-strong); font-weight: 600; }
    .hos-size-pop p { margin: 0; color: var(--text-secondary); font-size: 0.87em; }
    .hos-size-steps { display: flex; align-items: center; justify-content: space-between; }
    .hos-size-steps output { color: var(--text-strong); font-size: 1.5em; font-variant-numeric: tabular-nums; }
    .hos-size-pop button { display: flex; align-items: center; justify-content: center; box-sizing: border-box; padding: 0; border: 0; border-radius: calc(var(--radius) * var(--k)); font: inherit; cursor: pointer; }
    .hos-size-steps button { position: relative; width: calc(44px * var(--k)); height: calc(36px * var(--k)); background: var(--bg-tertiary); color: var(--text); }
    .hos-size-steps button::before, .hos-size-steps .hos-size-more::after { content: ''; position: absolute; width: calc(12px * var(--k)); height: calc(2px * var(--k)); background: currentColor; }
    .hos-size-steps .hos-size-more::after { transform: rotate(90deg); }
    .hos-size-steps .hos-size-more { background: var(--accent); color: var(--text-on-accent); }
    .hos-size-steps button[aria-disabled="true"] { background: var(--bg-tertiary); color: var(--text-muted); cursor: default; }
    .hos-size-picks { display: flex; gap: calc(6px * var(--k)); }
    .hos-size-picks button { flex: 1; min-width: 0; height: calc(58px * var(--k)); flex-direction: column; justify-content: flex-end; padding-bottom: calc(3px * var(--k)); background: var(--bg-secondary); color: var(--text-secondary); border: var(--line); font-size: 0.87em; line-height: 1.35; }
    .hos-size-picks b { color: var(--text-strong); font-weight: 400; line-height: 1.1; }
    .hos-size-picks button[aria-pressed="true"] { background: color-mix(in srgb-linear, var(--accent) 24%, var(--bg-secondary)); border-color: var(--accent); box-shadow: inset 0 0 0 calc(1.5px * var(--k)) var(--accent); }
    .hos-size-pop button:not([aria-disabled="true"]):hover { outline: var(--hover-outline-width, 1px) solid var(--hover-outline); outline-offset: -1px; }
    .hos-size-pop button:focus-visible { outline: 2px solid var(--border-focus); outline-offset: -2px; }
    .hos-size-pop .hos-size-more:focus-visible { outline-color: var(--text-on-accent); }
    @media (max-width: 768px), (pointer: coarse) { .hos-size-pop button { min-width: var(--touch-target); min-height: var(--touch-target); } }
    .hos-lang-list {
      position: fixed; z-index: var(--z-menu-1-drop); min-width: 160px; box-sizing: border-box; padding: 6px; display: flex; flex-direction: column;
      max-height: calc(100vh - 80px); overflow-y: auto; background: var(--bg-card); color: var(--text); border: var(--line);
      border-radius: var(--radius); box-shadow: 0 4px 14px rgba(0,0,0,0.35);
    }
    .hos-lang-list[hidden] { display: none; }
    .hos-lang-list > .hos-i { display: flex; justify-content: center; padding: 6px 0; color: var(--text-secondary); }
    .hos-lang-list button {
      display: flex; align-items: center; min-height: var(--touch-target); padding: 0 10px; border: 0; border-radius: 5px;
      background: transparent; color: var(--text-secondary); font: inherit; text-align: start; cursor: pointer; white-space: nowrap;
    }
    .hos-lang-list button:hover { background: var(--hover-fill); color: var(--text-strong); }
    .hos-lang-list button:focus-visible { background: var(--hover-fill); color: var(--text-strong); outline: 2px solid var(--border-focus); outline-offset: -2px; }
    .hos-lang-list button[aria-checked="true"] { background: color-mix(in srgb-linear, var(--accent) 16%, var(--bg-card)); box-shadow: inset 4px 0 0 var(--accent); color: var(--text-strong); }
    /* The WIP warning, open under its badge (wip_badge.rs popup). */
    .hos-wip-pop {
      position: fixed; z-index: var(--z-menu-1-drop); width: min(420px, calc(100vw - 8px)); box-sizing: border-box;
      padding: var(--space-md, 10px); background: var(--bg-card); color: var(--text); border: var(--line-edge) var(--line-style) var(--warning);
      border-radius: var(--radius); box-shadow: 0 4px 14px rgba(0,0,0,0.35); font-size: 0.9rem;
    }
    .hos-wip-pop[hidden] { display: none; }
    .hos-wip-pop-title { display: block; color: var(--warning); margin-bottom: 6px; }
    .hos-wip-pop-line { margin: 0 0 8px; }
    .hos-wip-pop-foot { display: flex; justify-content: space-between; gap: 12px; align-items: baseline; }
    .hos-wip-pop-version { color: var(--text-muted); }
    .hos-wip-pop-more { color: var(--warning); text-decoration: underline; }
    /* ── The chat button and the chat box (navigation-redesign.md 13.17, 2026-12-18; the desktop's
       gui/chat_box.rs and widgets/chat_button.rs). The button: the corner buttons' square, the chat
       icon, the pill of notices not opened in the unread colour (with the four corners the bell has
       it), else the accent dot for a conversation unread. In the two rows it stands under the nav beside the help button (placed by
       JS); on a phone's one-row bar at the bar's end; with the four corners on its band (below). ── */
    .hos-chat-btn {
      position: relative; display: inline-flex; align-items: center; justify-content: center; flex: none;
      width: 38px; height: 38px; padding: 0; box-sizing: border-box; cursor: pointer; font: inherit;
      background: var(--bg-secondary); color: var(--text-muted); border: var(--line); border-radius: var(--radius);
    }
    .hos-chat-btn .hos-i, .hos-chat-btn .hos-i svg { width: 20px; height: 20px; }
    .hos-chat-btn.hos-chat-waiting { color: var(--text); }
    .hos-chat-btn:hover, .hos-chat-btn:focus-visible { background: var(--bg-hover); color: var(--text); border-color: var(--border-focus); outline: none; }
    .hos-chat-btn[aria-expanded="true"] { background: var(--accent); color: var(--text-on-accent); border-color: var(--accent); }
    .hos-chat-pill {
      position: absolute; top: -5px; right: -6px; min-width: 15px; height: 15px; padding: 0 4px; box-sizing: border-box;
      border-radius: 8px; background: var(--danger); color: var(--text-on-accent);
      font-size: 0.62rem; font-weight: 700; line-height: 15px; text-align: center; pointer-events: none;
    }
    .hos-chat-dot {
      position: absolute; top: -4px; right: -4px; width: 10px; height: 10px; border-radius: 50%;
      background: var(--accent); box-shadow: 0 0 0 1.5px var(--bg); pointer-events: none;
    }
    #hos-chat-button { position: fixed; z-index: calc(var(--z-menu-1) + 1); }
    :root[data-topbar="menu"] #hos-chat-button, :root[data-topbar="corners"] #hos-chat-button { display: none !important; }
    .hos-bar .hos-chat-btn { margin-left: auto; width: var(--touch-target); height: var(--touch-target); }
    /* With the four corners it is the bottom right corner itself (13.38, corners.rs corner), its dot at the
       word's start, ringed in the ground the word stands on. */
    button.hos-corner { border: 0; background: none; cursor: pointer; outline: none; }
    .hos-corner .hos-chat-mark { position: relative; }
    .hos-corner .hos-chat-dot { top: -1px; right: auto; left: -8px; box-shadow: 0 0 0 1.5px var(--realm-deep); }
    /* The box: at the bottom right, standing on the strip (or the corners' bottom bar), its size from
       JS (--hos-box-w and -h, held between the top menu and the strip as chat_box.rs place does); the
       footer's layer, over the page and its footer panel, under the menus and popups. Inside, the
       grips and the tint are raised within the box's own stacking. */
    .hos-chat-box {
      position: fixed; right: var(--hos-side-r, 0px); bottom: var(--hos-wip-h, 0px); z-index: calc(var(--z-footer) + 1);
      width: var(--hos-box-w, 440px); height: var(--hos-box-h, 480px); box-sizing: border-box;
      display: flex; flex-direction: column; background: var(--bg); border: var(--line); border-right: 0;
    }
    .hos-chat-box[hidden] { display: none; }
    :root[data-topbar="corners"] .hos-chat-box { border: var(--nav-active-border-width, 2.65px) solid var(--hos-chat-realm, var(--border)); border-right: 0; border-bottom: 0; }
    .hos-chat-box-head { display: flex; align-items: center; gap: 8px; flex: none; padding: 4px 8px 4px 4px; background: var(--bg-card); border-bottom: var(--line); }
    .hos-chat-box-open { color: var(--text); text-decoration: none; padding: 6px 8px; border-radius: var(--radius-sm); font-size: 0.9rem; }
    .hos-chat-box-open:hover, .hos-chat-box-open:focus-visible { background: var(--bg-hover); outline: none; }
    .hos-chat-box-unread { color: var(--text-muted); font-size: 0.85rem; white-space: nowrap; }
    .hos-chat-box-unread[hidden] { display: none; }
    .hos-chat-box-frame { flex: 1; min-height: 0; width: 100%; border: 0; display: block; background: var(--bg); }
    .hos-chat-resizing .hos-chat-box-frame { pointer-events: none; }
    .hos-chat-grip { position: absolute; z-index: calc(var(--z-page) + 2); }
    .hos-chat-grip-top { left: 0; right: 0; top: -3px; height: 6px; cursor: ns-resize; }
    .hos-chat-grip-left { top: 0; bottom: 0; left: -3px; width: 6px; cursor: ew-resize; }
    /* With the four corners, the chat's realm colour (Society's blue, --hos-chat-realm, set with the
       corners) faces inward from the box's edges over what is in it, as strong as the page's tint and as deep as the box's shorter side
       times the theme's depth (corners.rs vignette); taking no clicks. */
    .hos-chat-box-tint { display: none; position: absolute; inset: 0; pointer-events: none; z-index: calc(var(--z-page) + 1); }
    :root[data-topbar="corners"] .hos-chat-box-tint {
      display: block;
      --hos-ctint: color-mix(in srgb, var(--hos-chat-realm, transparent) calc(var(--realm-area-alpha) * 100%), transparent);
      --hos-ctint-d: calc(min(var(--hos-box-w, 440px), var(--hos-box-h, 480px)) * var(--realm-area-depth));
      background: linear-gradient(to bottom, var(--hos-ctint), transparent var(--hos-ctint-d)),
                  linear-gradient(to top, var(--hos-ctint), transparent var(--hos-ctint-d)),
                  linear-gradient(to right, var(--hos-ctint), transparent var(--hos-ctint-d)),
                  linear-gradient(to left, var(--hos-ctint), transparent var(--hos-ctint-d));
    }
    /* And the page's tint keeps off the box and runs along its top and left edges, its top-left
       corner rounded (the box one more shape the vignette fades from). */
    :root[data-chat-box-open] .hos-corners-tint {
      --hos-box-r: var(--hos-side-r, 0px);
      --hos-box-x: calc(100% - var(--hos-box-r) - var(--hos-box-w));
      --hos-box-y: calc(100% - var(--hos-wip-h, 0px) - var(--hos-box-h));
      clip-path: polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, var(--hos-box-x) var(--hos-box-y), calc(100% - var(--hos-box-r)) var(--hos-box-y), calc(100% - var(--hos-box-r)) calc(100% - var(--hos-wip-h, 0px)), var(--hos-box-x) calc(100% - var(--hos-wip-h, 0px)), var(--hos-box-x) var(--hos-box-y));
      background: linear-gradient(to bottom, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to top, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to right, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to left, var(--hos-tint), transparent var(--hos-tint-d)),
                  linear-gradient(to left, var(--hos-tint), transparent) right calc(var(--hos-box-r) + var(--hos-box-w)) bottom var(--hos-wip-h, 0px) / var(--hos-tint-d) var(--hos-box-h) no-repeat,
                  linear-gradient(to top, var(--hos-tint), transparent) right var(--hos-box-r) bottom calc(var(--hos-wip-h, 0px) + var(--hos-box-h)) / var(--hos-box-w) var(--hos-tint-d) no-repeat,
                  radial-gradient(circle farthest-side at 100% 100%, var(--hos-tint), transparent) right calc(var(--hos-box-r) + var(--hos-box-w)) bottom calc(var(--hos-wip-h, 0px) + var(--hos-box-h)) / var(--hos-tint-d) var(--hos-tint-d) no-repeat;
    }
    /* Inside the box (/chat/?box=1): the Chat page alone, the shell's own parts hidden. */
    :root[data-in-chat-box] { --hos-wip-h: 0px !important; --hos-foot-h: 0px !important; --hos-side-l: 0px !important; --hos-side-r: 0px !important; }
    :root[data-in-chat-box] .hub-nav, :root[data-in-chat-box] .hub-nav-spacer, :root[data-in-chat-box] .site-footer,
    :root[data-in-chat-box] .hos-wip-strip, :root[data-in-chat-box] .hos-bottom-spacer, :root[data-in-chat-box] .hos-skip-link,
    :root[data-in-chat-box] #hos-help-toggle, :root[data-in-chat-box] #hos-help-panel, :root[data-in-chat-box] #mobile-hub-drawer,
    :root[data-in-chat-box] .hos-chat-btn, :root[data-in-chat-box] .hos-chat-box { display: none !important; }
    /* ONE LINE A SETTING (2027-01-01, docs/design/settings-page.md; the app's widgets/setting_more.rs): its words
       open under it when somebody presses the small ? at the end of its line; with "Always" they are there from
       the start, with "Off" there is no ? either. A line that says how something stands (role=status) stays. */
    :root[data-hints="asked"] .setting-row:not(.s-open) .setting-label > :is(strong, label) ~ span:not([role="status"]),
    :root[data-hints="off"] .setting-label > :is(strong, label) ~ span:not([role="status"]) { display: none; }
    :root[data-hints="asked"] .s-titled:not(.s-open) + .settings-group > p.section-desc,
    :root[data-hints="off"] .s-titled + .settings-group > p.section-desc { display: none; }
    :root:not([data-hints="asked"]) :is(.setting-row, .s-titled) > .s-more { display: none; }
    :root[data-hints="asked"] .setting-row.s-open .setting-label > span { margin-left: var(--space-xs); padding-left: var(--space-md); border-left: 2px solid var(--accent); }
    .s-more { display: inline-grid; place-items: center; flex: none; width: 24px; height: 24px; min-height: 0; margin: 0; padding: 0; border: 0; background: none; color: var(--text-muted); cursor: pointer; }
    .s-more > i { display: grid; place-items: center; width: 18px; height: 18px; box-sizing: border-box; border: 1px solid currentColor; border-radius: 50%; font: 12px/1 inherit; font-family: inherit; font-style: normal; transition: background-color .2s; }
    .s-more:is(:hover, :focus-visible, [aria-expanded="true"]) { color: var(--accent); }
    .s-more:is(:hover, :focus-visible, [aria-expanded="true"]) > i { background: color-mix(in srgb, var(--accent) 18%, transparent); }
    @media (pointer: coarse) { .s-more { width: var(--touch-target); height: var(--touch-target); margin-block: calc((28px - var(--touch-target)) / 2); } }
  `;
  document.head.appendChild(style);

  // ── The top menu's row, from data/gui/navigation.json (docs/design/navigation.md, rung 1) ──
  // The one menu for both apps: the desktop app reads the file itself (src/gui/navigation.rs); the
  // website's part is written in here by scripts/gen-navigation.js, the words from data/i18n/en.json
  // (shell.js builds the menu as the page loads, before a fetch could answer). Never edit between the
  // BEGIN and END lines: edit the data file, or the words, and run `node scripts/gen-navigation.js`;
  // scripts/tests/navigation-web.test.js fails while the two differ. Until rung 5 the row is the
  // file's today_row.web: each group's class and its tabs (address, icon, words, the key the page
  // lights it by).
  // BEGIN GENERATED NAVIGATION (scripts/gen-navigation.js, from data/gui/navigation.json and data/i18n/en.json: do not edit)
  var NAV_SOURCE = 'data/gui/navigation.json'; // the file this is written from (tests/page_parity_lint.rs looks for this line)
  var NAV_ROW = [
    { cls: "nav-group-sim", tabs: [
      { id: "play", href: "/game", icon: "games", label: "Game", key: "nav.game", active: "play" }, // i18n-exempt: en.json's words for its key
      { id: "apps", href: "/apps", icon: "apps", label: "Apps", key: "nav.apps", active: "apps" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-red", tabs: [
      { id: "humanity", href: "/humanity", icon: "humanity", label: "Humanity", key: "nav.humanity", active: "humanity" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-red", tabs: [
      { id: "chat", href: "/chat", icon: "chat", label: "Chat", key: "nav.chat", active: "chat" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-red", tabs: [
      { id: "watch", href: "/watch", icon: "video", label: "Watch", key: "nav.watch", active: "watch" }, // i18n-exempt: en.json's words for its key
      { id: "files", href: "/files", icon: "image", label: "Files", key: "nav.files", active: "files" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-green", tabs: [
      { id: "profile", href: "/profile", icon: "profile", label: "Profile", key: "nav.profile", active: "profile" }, // i18n-exempt: en.json's words for its key
      { id: "own_life", href: "/home", icon: "home", label: "Home", key: "nav.home", active: "home" }, // i18n-exempt: en.json's words for its key
      { id: "stuff", href: "/stuff", icon: "box", label: "Stuff", key: "nav.stuff", active: "stuff" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-sim", tabs: [
      { id: "tasks", href: "/tasks", icon: "tasklist", label: "Tasks", key: "nav.tasks", active: "tasks" }, // i18n-exempt: en.json's words for its key
      { id: "maps", href: "/maps", icon: "map", label: "Maps", key: "nav.maps", active: "map" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-blue", tabs: [
      { id: "dev", href: "/dev", icon: "wrench", label: "Dev", key: "nav.dev", active: "dev" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-red", tabs: [
      { id: "library", href: "/library", icon: "journal", label: "Library", key: "nav.library", active: "library" }, // i18n-exempt: en.json's words for its key
      { id: "how_to", href: "/how-to", icon: "steps", label: "How-to", key: "nav.how_to", active: "how_to" } // i18n-exempt: en.json's words for its key
    ] },
    { cls: "nav-group-settings", tabs: [
      { id: "settings", href: "/settings", icon: "settings", label: "Settings", key: "nav.settings", active: "settings" } // i18n-exempt: en.json's words for its key
    ] }
  ];
  // The breadcrumb and the Menu page (docs/design/navigation-redesign.md section 11): every page with a website address.
  var NAV_TREE = [
    { id: "own_life", href: "/home", icon: "home", label: "Life", key: "nav.own_life", hint: "Your own life: your home, your profile, your tasks and your maps.", hintKey: "nav.home_hint", colour: "--nav-cat-own-life", items: [ // i18n-exempt: en.json's words for its key
      { id: "profile", href: "/profile", icon: "profile", label: "Profile", key: "nav.profile", hint: "You: your body and measurements, your identity, your interests and skills, and what others can see.", hintKey: "nav.profile_hint" }, // i18n-exempt: en.json's words for its key
      { id: "tasks", href: "/tasks", icon: "tasklist", label: "Tasks", key: "nav.tasks", hint: "Your own tasks on a board: to do, in progress, done.", hintKey: "nav.tasks_hint" }, // i18n-exempt: en.json's words for its key
      { id: "maps", href: "/maps", icon: "map", label: "Maps", key: "nav.maps", hint: "Every map in one place, from the solar system down to the ground.", hintKey: "nav.maps_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "stuff", href: "/stuff", icon: "box", label: "Stuff", key: "nav.stuff", hint: "Your stuff: what you own and where each thing is kept, your files, your money and the market.", hintKey: "nav.stuff_hint", colour: "--nav-cat-stuff", items: [ // i18n-exempt: en.json's words for its key
      { id: "files", href: "/files", icon: "image", label: "Files", key: "nav.files", hint: "What people share on this server, the app's own folder, and your folders.", hintKey: "nav.files_hint" }, // i18n-exempt: en.json's words for its key
      { id: "earnings", href: "/earnings", icon: "wallet", label: "Earnings", key: "nav.earnings", hint: "What you earned, paid and sold, kept on your own device.", hintKey: "nav.earnings_hint" }, // i18n-exempt: en.json's words for its key
      { id: "market", href: "/market", icon: "market", label: "Market", key: "nav.market", hint: "Buy, sell or give away real things: look through what people have listed, and message the seller.", hintKey: "nav.market_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "chat", href: "/chat", icon: "chat", label: "Chat", key: "nav.chat", hint: "Messages with people, groups and servers, and what people share and stream.", hintKey: "nav.chat_hint", colour: "--nav-cat-chat", items: [ // i18n-exempt: en.json's words for its key
      { id: "watch", href: "/watch", icon: "video", label: "Watch", key: "nav.watch", hint: "Live streams on a server, to watch here.", hintKey: "nav.watch_hint" }, // i18n-exempt: en.json's words for its key
      { id: "orgs", href: "/orgs", icon: "building", label: "Orgs", key: "nav.orgs", hint: "Organisations you run or belong to: their members, roles, invitations and a record of every change.", hintKey: "nav.orgs_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "humanity", href: "/humanity", icon: "humanity", label: "Humanity", key: "nav.humanity", hint: "The overview: you, your character and the people here, and what HumanityOS is.", hintKey: "nav.humanity_hint", colour: "--nav-cat-humanity", items: [ // i18n-exempt: en.json's words for its key
      { id: "mission", href: "/mission", icon: "star", label: "Mission", key: "nav.mission", hint: "Why HumanityOS exists, how it protects you, and how the work is going.", hintKey: "nav.mission_hint" }, // i18n-exempt: en.json's words for its key
      { id: "people", href: "/people", icon: "users", label: "People", key: "nav.people", hint: "The people on this server, who looks after it, and the people who build HumanityOS.", hintKey: "nav.people_hint" }, // i18n-exempt: en.json's words for its key
      { id: "votes", href: "/votes", icon: "check", label: "Votes", key: "nav.votes", hint: "What people propose, and where you vote on it.", hintKey: "humanity.nav_votes_hint" }, // i18n-exempt: en.json's words for its key
      { id: "laws", href: "/laws", icon: "shield", label: "Laws", key: "nav.laws", hint: "Shows the rules that apply where you live, from the whole Earth down to your town.", hintKey: "humanity.nav_laws_hint" }, // i18n-exempt: en.json's words for its key
      { id: "rules", href: "/rules", icon: "info", label: "Rules", key: "nav.rules", hint: "This server's rules, who moderates it, and how to report a problem or appeal a decision.", hintKey: "nav.rules_hint" }, // i18n-exempt: en.json's words for its key
      { id: "donate", href: "/donate", icon: "heart", label: "Donate", key: "nav.donate", hint: "Shows the ways to support HumanityOS: with money, or with something you made.", hintKey: "humanity.nav_donate_hint" }, // i18n-exempt: en.json's words for its key
      { id: "roadmap", href: "/roadmap", icon: "rocket", label: "Roadmap", key: "nav.roadmap", hint: "What is being built next, and what changed lately.", hintKey: "nav.roadmap_hint" }, // i18n-exempt: en.json's words for its key
      { id: "devlog", href: "/devlog", icon: "refresh", label: "Devlog", key: "nav.devlog", hint: "Every update to HumanityOS, newest first, with what changed in each.", hintKey: "nav.devlog_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "apps", href: "/apps", icon: "apps", label: "Apps", key: "nav.apps", hint: "Every program in one place: HumanityOS's own tools, the games on this computer and other free programs.", hintKey: "nav.apps_hint", colour: "--nav-cat-apps", items: [ // i18n-exempt: en.json's words for its key
      { id: "notes", href: "/notes", icon: "edit", label: "Notes", key: "nav.notes", hint: "Notes, written and kept here.", hintKey: "nav.notes_hint" }, // i18n-exempt: en.json's words for its key
      { id: "calendar", href: "/calendar", icon: "calendar", label: "Calendar", key: "nav.calendar", hint: "A month at a glance, with your events.", hintKey: "nav.calendar_hint" }, // i18n-exempt: en.json's words for its key
      { id: "calculator", href: "/calculator", icon: "grid", label: "Calculator", key: "nav.calculator", hint: "A calculator, with scientific functions and a history.", hintKey: "nav.calculator_hint" }, // i18n-exempt: en.json's words for its key
      { id: "music", href: "/music", icon: "music", label: "Music", key: "nav.music", hint: "Explore the game's music: endless pieces in each genre, tune them, keep the ones you love and save them as audio files.", hintKey: "nav.music_hint" }, // i18n-exempt: en.json's words for its key
      { id: "websites", href: "/websites", icon: "website", label: "Websites", key: "nav.websites", hint: "Websites, read here or opened in your browser.", hintKey: "nav.websites_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "library", href: "/library", icon: "journal", label: "Library", key: "nav.library", hint: "Everything to read, and the step-by-step how-tos: the Humanity Accord, guides and the dictionary.", hintKey: "nav.library_hint", colour: "--nav-cat-library", items: [ // i18n-exempt: en.json's words for its key
      { id: "how_to", href: "/how-to", icon: "steps", label: "How-to", key: "nav.how_to", hint: "Step-by-step how-tos to follow and tick off, for real life and for this app.", hintKey: "nav.how_to_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "play", href: "/game", icon: "games", label: "Game", key: "nav.game", hint: "The worlds you can play in: the one you were in last, your own, and the servers. Nothing starts until you press a button.", hintKey: "nav.game_hint", colour: "--nav-cat-play", items: [ // i18n-exempt: en.json's words for its key
      { id: "avatar", href: "/avatar", icon: "games", label: "Avatar", key: "nav.avatar", hint: "You in the game: your characters, what you wear and carry, your quests and skills.", hintKey: "nav.avatar_hint" }, // i18n-exempt: en.json's words for its key
      { id: "your_home", href: "/your-home", icon: "home", label: "Home", key: "nav.your_home", hint: "Your home in the game, all on one page: crops, animals, water, power, air, machines and your things.", hintKey: "nav.your_home_hint" }, // i18n-exempt: en.json's words for its key
      { id: "workshop", href: "/workshop", icon: "crafting", label: "Workshop", key: "nav.workshop", hint: "Make things: every recipe, your home's benches and printers, and the big machines the whole colony shares.", hintKey: "nav.workshop_hint" }, // i18n-exempt: en.json's words for its key
      { id: "colony", href: "/colony", icon: "mappin", label: "Colony", key: "nav.colony", hint: "The colonies: the mothership, where your home stands, and Earth, with what things really cost there.", hintKey: "nav.colony_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "dev", href: "/dev", icon: "wrench", label: "Dev", key: "nav.dev", hint: "The developer's tools: bugs, testing, performance, and what Claude is doing.", hintKey: "nav.dev_hint", colour: "--nav-cat-dev", items: [ // i18n-exempt: en.json's words for its key
      { id: "bugs", href: "/bugs", icon: "bug", label: "Bugs", key: "nav.bugs", hint: "Report a problem, and see the problems already reported.", hintKey: "nav.bugs_hint" }, // i18n-exempt: en.json's words for its key
      { id: "claude", href: "/dev#claude", icon: "robot", label: "Claude", key: "nav.claude", hint: "What the AI agents building HumanityOS are doing, read from this computer's files.", hintKey: "nav.claude_hint" }, // i18n-exempt: en.json's words for its key
      { id: "ops", href: "/ops", icon: "ops", label: "Ops", key: "nav.ops", hint: "How the servers are running, and the operator's tools for them.", hintKey: "nav.ops_hint" }, // i18n-exempt: en.json's words for its key
      { id: "widgets", href: "/widgets", icon: "cube", label: "Widget Playground", key: "nav.widgets", hint: "Every widget the website uses, on one page, to try and compare.", hintKey: "nav.widgets_hint" } // i18n-exempt: en.json's words for its key
    ] },
    { id: "cheats", href: "/download", icon: "unlock", label: "Cheats", key: "nav.cheats", hint: "Every cheat in one place: creatures, travel, flight and stock. They work in the Dev play mode with cheats switched on.", hintKey: "nav.cheats_hint", desktop: true, colour: "--nav-cat-cheats", items: [ // i18n-exempt: en.json's words for its key
    ] },
    { id: "settings", href: "/settings", icon: "settings", label: "Settings", key: "nav.settings", hint: "Everything you can change about this app, and the settings of a server you are on.", hintKey: "nav.settings_hint", colour: "--nav-cat-settings", items: [ // i18n-exempt: en.json's words for its key
      { id: "server_settings", href: "/server-settings", icon: "lock", label: "Server settings", key: "nav.server_settings", hint: "The settings of a server you are on: a member's, a moderator's and an admin's.", hintKey: "nav.server_settings_hint" }, // i18n-exempt: en.json's words for its key
      { id: "theme", href: "/theme", icon: "palette", label: "Theme", key: "nav.theme", hint: "How the whole app looks: its colors, icons, sizes, the four corners and what moves.", hintKey: "nav.theme_hint" } // i18n-exempt: en.json's words for its key
    ] }
  ];
  var NAV_OUTSIDE = [
    { id: "menu", href: "/menu", icon: "", label: "Menu", key: "nav.menu", hint: "Opens the list of every page, with help for this page and how the buttons show.", hintKey: "nav.menu_hint" }, // i18n-exempt: en.json's words for its key
    { id: "download", href: "/download", icon: "download", label: "Download", key: "nav.download", hint: "Opens the Download page: the HumanityOS app for a computer or an Android phone, where the game and every tool work.", hintKey: "nav.download_hint" } // i18n-exempt: en.json's words for its key
  ];
  var NAV_CRUMB = { home: "humanity", sep: "middle_dot" };
  var NAV_SEPARATORS = [
    { id: "middle_dot", text: "·", label: "Middle dot", key: "nav.separator_middle_dot", hint: "The narrowest. Screen readers read it as a short pause.", hintKey: "nav.separator_middle_dot_hint" }, // i18n-exempt: en.json's words for its key
    { id: "right_arrow", text: "→", label: "Right arrow", key: "nav.separator_right_arrow", hint: "Points from where the app starts to the page you are on.", hintKey: "nav.separator_right_arrow_hint" }, // i18n-exempt: en.json's words for its key
    { id: "right_bullet", text: "‣", label: "Right bullet", key: "nav.separator_right_bullet", hint: "A small pointed bullet, between the other two in width.", hintKey: "nav.separator_right_bullet_hint" } // i18n-exempt: en.json's words for its key
  ];
  var NAV_CHAPTERS = [
    { id: "help", kind: "help", label: "Help", key: "menu.help", hint: "Guidance for the page you were on, and how to tell us about a problem.", hintKey: "menu.help_hint", realm: "system" }, // i18n-exempt: en.json's words for its key
    { id: "how_buttons_show", kind: "bar_choices", label: "How buttons show", key: "menu.how_buttons_show", hint: "Pictures, names or both on the buttons, what goes between the parts of the path, and which top bar.", hintKey: "menu.how_buttons_show_hint", realm: "system" } // i18n-exempt: en.json's words for its key
  ];
  var NAV_WORDS = {
    "nav.back": "Back", // i18n-exempt: en.json's words for its key
    "nav.back_hint": "Goes back to where you were before this. The mouse's back button and Alt+Left do the same.", // i18n-exempt: en.json's words for its key
    "nav.back_none_hint": "Nothing to go back to yet.", // i18n-exempt: en.json's words for its key
    "nav.forward": "Forward", // i18n-exempt: en.json's words for its key
    "nav.forward_hint": "Goes forward again, to where you went back from. The mouse's forward button and Alt+Right do the same.", // i18n-exempt: en.json's words for its key
    "nav.forward_none_hint": "Nothing to go forward to: you have not gone back.", // i18n-exempt: en.json's words for its key
    "nav.menu": "Menu", // i18n-exempt: en.json's words for its key
    "nav.menu_name": "Menu, opens the list of every page", // i18n-exempt: en.json's words for its key
    "nav.menu_hint": "Opens the list of every page, with help for this page and how the buttons show.", // i18n-exempt: en.json's words for its key
    "nav.leave_voice": "You are in a voice channel. Leaving this page will disconnect you. Continue?", // i18n-exempt: en.json's words for its key
    "nav.settings": "Settings", // i18n-exempt: en.json's words for its key
    "tour.settings_start": "Take the tour", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_name": "Where you are", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_home": "Home", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_home_hint": "Goes to the Humanity page, where the app starts.", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_parent_hint": "Goes to the page this one sits under.", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_more": "The rest of the path", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_more_hint": "Part of the path is hidden to fit the screen. Opens the Menu, which shows all of it.", // i18n-exempt: en.json's words for its key
    "nav.breadcrumb_current": "{{page}}, current page ({{path}})", // i18n-exempt: en.json's words for its key
    "nav.in_desktop_app": "In the desktop app", // i18n-exempt: en.json's words for its key
    "nav.in_desktop_app_hint": "This page is in the HumanityOS desktop app, where the game runs. Opens the Download page.", // i18n-exempt: en.json's words for its key
    "settings.more.about_this": "What this does", // i18n-exempt: en.json's words for its key
    "nav.language": "Language", // i18n-exempt: en.json's words for its key
    "nav.language_hint": "Changes the language of the words here. Every language is listed by its own name.", // i18n-exempt: en.json's words for its key
    "common.label_value": "{{label}}: {{value}}", // i18n-exempt: en.json's words for its key
    "common.clause_separator": ", ", // i18n-exempt: en.json's words for its key
    "nav.download": "Download", // i18n-exempt: en.json's words for its key
    "nav.download_hint": "Opens the Download page: the HumanityOS app for a computer or an Android phone, where the game and every tool work.", // i18n-exempt: en.json's words for its key
    "nav.show_names": "Show every name", // i18n-exempt: en.json's words for its key
    "nav.show_names_hint": "Shows every button's name at once. A press anywhere takes them away.", // i18n-exempt: en.json's words for its key
    "menu.help": "Help", // i18n-exempt: en.json's words for its key
    "nav.orgs": "Orgs", // i18n-exempt: en.json's words for its key
    "settings.font_size": "Size of everything", // i18n-exempt: en.json's words for its key
    "size_button.hint": "Makes everything larger or smaller: the words, the buttons and the pictures. The number is the size now, the same one as in Settings.", // i18n-exempt: en.json's words for its key
    "size_button.smaller": "Smaller", // i18n-exempt: en.json's words for its key
    "size_button.smaller_hint": "Makes everything a step smaller, so more fits on the screen.", // i18n-exempt: en.json's words for its key
    "size_button.larger": "Larger", // i18n-exempt: en.json's words for its key
    "size_button.larger_hint": "Makes everything a step larger, so it is easier to read.", // i18n-exempt: en.json's words for its key
    "size_button.size_hint": "Makes everything this size, on every page.", // i18n-exempt: en.json's words for its key
    "size_button.at_once": "Changes at once, on every page.", // i18n-exempt: en.json's words for its key
    "size_button.sample": "Aa", // i18n-exempt: en.json's words for its key
    "realm.clock_format": "{{year}}:{{month}}:{{day}}:{{hour}}:{{minute}}:{{second}}", // i18n-exempt: en.json's words for its key
    "realm.clock_utc": "{{time}} UTC", // i18n-exempt: en.json's words for its key
    "realm.clock_label": "The date and time, {{time}}", // i18n-exempt: en.json's words for its key
    "realm.clock_hint": "The date and time: year, month, day, hour, minute and second, on a 24-hour clock, in the time zone chosen under Settings > Look and language > Time zone (UTC after the time when that is the zone). Press it to open the Calendar on that day.", // i18n-exempt: en.json's words for its key
    "realm.bottom_bar_name": "Game and Chat corners", // i18n-exempt: en.json's words for its key
    "realm.view_note": "Everything in {{realm}}, A to Z. The four corners take you to the others.", // i18n-exempt: en.json's words for its key
    "realm.all_note": "Every page, in the four corners' groups, A to Z.", // i18n-exempt: en.json's words for its key
    "keymap.close_help": "Close help", // i18n-exempt: en.json's words for its key
    "help.got_it": "Got it", // i18n-exempt: en.json's words for its key
    "help.keyboard": "Keyboard", // i18n-exempt: en.json's words for its key
    "help.key_close": "Close this panel", // i18n-exempt: en.json's words for its key
    "help.look_up_word": "Look up a word", // i18n-exempt: en.json's words for its key
    "help.no_guide": "There is no written guide for this screen yet. The tour below is a good place to start.", // i18n-exempt: en.json's words for its key
    "help.no_shortcuts": "No page shortcuts are set yet. You can choose your own under Keyboard Shortcuts in Settings.", // i18n-exempt: en.json's words for its key
    "help.open": "Open help", // i18n-exempt: en.json's words for its key
    "help.button_hint": "Help and shortcuts for this page", // i18n-exempt: en.json's words for its key
    "help.page_title": "Help for this page", // i18n-exempt: en.json's words for its key
    "nav.button_style_both": "Header buttons: icon and text", // i18n-exempt: en.json's words for its key
    "nav.button_style_icon": "Header buttons: icon only", // i18n-exempt: en.json's words for its key
    "nav.button_style_text": "Header buttons: text only", // i18n-exempt: en.json's words for its key
    "nav.more": "More", // i18n-exempt: en.json's words for its key
    "realm.more_hint": "Opens this corner's table of contents: every page in it, A to Z, with anything else it holds.", // i18n-exempt: en.json's words for its key
    "realm.parts_label": "The parts of this page", // i18n-exempt: en.json's words for its key
    "wip.badge": "WIP", // i18n-exempt: en.json's words for its key
    "wip.label": "Unfinished software warning", // i18n-exempt: en.json's words for its key
    "wip.badge_hint": "Unfinished software: it can be wrong, break, or lose your work. Do not rely on it for health, safety, food or water. It comes as is, with no warranty. Press it to read the warning and what it means.", // i18n-exempt: en.json's words for its key
    "wip.badge_heading": "WIP: work in progress", // i18n-exempt: en.json's words for its key
    "wip.line": "Unfinished software: it can be wrong, break, or lose your work. Do not rely on it for health, safety, food or water. It comes as is, with no [[warranty]].", // i18n-exempt: en.json's words for its key
    "wip.more": "What this means", // i18n-exempt: en.json's words for its key
    "wip.more_hint": "Opens a page in the Library about what unfinished means here, why this bar is here, what the software does not promise, and how to report a problem.", // i18n-exempt: en.json's words for its key
    "wip.version": "Version {{version}}", // i18n-exempt: en.json's words for its key
    "wip.mute": "Mute", // i18n-exempt: en.json's words for its key
    "wip.mute_hint": "Hides this bar for a while: for this session, one day or one week. It comes back on its own when the time is up, and with every new version.", // i18n-exempt: en.json's words for its key
    "wip.muted": "Muted", // i18n-exempt: en.json's words for its key
    "wip.muted_hint": "This bar is muted on other pages, but this one always shows it. Open this to see until when, or to show it again.", // i18n-exempt: en.json's words for its key
    "wip.muted_session": "Muted until HumanityOS is closed", // i18n-exempt: en.json's words for its key
    "wip.muted_until": "Muted until {{time}}", // i18n-exempt: en.json's words for its key
    "wip.show_again": "Show it again", // i18n-exempt: en.json's words for its key
    "wip.show_again_hint": "Brings the warning bar back on every page now.", // i18n-exempt: en.json's words for its key
    "wip.mute_unavailable": "The choices could not be loaded. Try again in a moment.", // i18n-exempt: en.json's words for its key
    "chat_box.button": "Chat", // i18n-exempt: en.json's words for its key
    "chat_box.button_hint": "Opens the chat in a box at the bottom right of this page, and closes it again. The red number is how many notices you have not opened yet: they wait in Notices, at the top of the chat's list. A dot with no number: a conversation has messages you have not read.", // i18n-exempt: en.json's words for its key
    "chat_box.button_hint_chat": "You are in Chat. Takes you back to the page you were on, where this button opens the chat in a box.", // i18n-exempt: en.json's words for its key
    "chat_box.button_hint_phone": "Opens Chat. The red number is how many notices you have not opened yet: they wait in Notices, at the top of the chat's list. A dot with no number: a conversation has messages you have not read.", // i18n-exempt: en.json's words for its key
    "chat_box.button_hint_corners": "Opens the chat in a box at the bottom right of this page, and closes it again. A dot means a conversation has messages you have not read. New notices show on the bell, at the top right.", // i18n-exempt: en.json's words for its key
    "notifications.channel": "Notices", // i18n-exempt: en.json's words for its key
    "notifications.bell_hint": "Opens your notices in the chat. The number above the bell is what came from people and your real life: messages, mentions, replies, calls, tasks and reminders. The number below it is what came from the game. Yellow while something waits, black when nothing does.", // i18n-exempt: en.json's words for its key
    "chat_box.button_notices": "{{count}} notices not opened yet", // i18n-exempt: en.json's words for its key
    "chat_box.unread_conversations": "unread conversations: {{count}}", // i18n-exempt: en.json's words for its key
    "chat_box.close_hint": "Closes the chat box. The chat button opens it again, as it was.", // i18n-exempt: en.json's words for its key
    "chat_box.open_in_chat": "Open in Chat", // i18n-exempt: en.json's words for its key
    "chat_box.open_in_chat_hint": "Opens the whole Chat page on this conversation, with the people in it. The box is not shown there.", // i18n-exempt: en.json's words for its key
    "chat_box.resize_left_hint": "Drag this edge left or right to make the chat box wider or narrower. Wide enough, your rooms stand beside the conversation. The size is remembered.", // i18n-exempt: en.json's words for its key
    "chat_box.resize_top_hint": "Drag this edge up or down to make the chat box taller or shorter. The size is remembered.", // i18n-exempt: en.json's words for its key
    "chat_box.unread": "{{count}} unread", // i18n-exempt: en.json's words for its key
    "chat_box.unread_hint": "Conversations with messages you have not read yet. Rooms shows which ones.", // i18n-exempt: en.json's words for its key
    "error_banner.line": "Something went wrong. Try refreshing.", // i18n-exempt: en.json's words for its key
    "error_banner.dismiss": "Dismiss", // i18n-exempt: en.json's words for its key
    "error_banner.dismiss_hint": "Hides this note. The page may not work properly again until you refresh it.", // i18n-exempt: en.json's words for its key
    "error_banner.what_failed": "What failed: {{what}}", // i18n-exempt: en.json's words for its key
    "error_banner.what_failed_at": "What failed: {{what}}, in {{file}} at line {{line}}", // i18n-exempt: en.json's words for its key
    "error_banner.why_shown": "You see what failed because Show Expert Details is on in Settings, or because this page runs from a developer's computer.", // i18n-exempt: en.json's words for its key
    "notifications.count_people": "{{count}} from people", // i18n-exempt: en.json's words for its key
    "notifications.count_game": "{{count}} from the game" // i18n-exempt: en.json's words for its key
  };
  // The size button's panel and the bell's two numbers (docs/design/navigation-redesign.md 13.32).
  var NAV_SIZES = [100,125,150,200];
  var NAV_NOTICE_GROUPS = [{ id: "people", colour: "--realm-life", count: "notifications.count_people" }, { id: "game", colour: "--realm-play", count: "notifications.count_game" }];
  // The four corners (docs/design/navigation-redesign.md 13.8, rung 8): each realm, its corner, colour and groups.
  var NAV_REALM_STYLE = "level";
  var NAV_REALM_ICON_HEIGHT = 60; // how tall a page's icon stands in its corner's column, where there is room (13.25)
  var NAV_REALM_NAMES_WIDTH = 84; // the widest a corner's column stands with each name under its icon (13.36)
  var NAV_REALM_NAMES_FROM = 1000; // the narrowest window whose columns have the names
  var NAV_REALMS = [
    { id: "life", label: "Life", key: "realm.life", hint: "Your real life: your things and money, your home plans, notes, calendar and what you are learning. Opens everything in Life.", hintKey: "realm.life_hint", cornerHint: "Opens your Profile: who you are, your market and your organisations. Life's pages are the icons below it.", cornerHintKey: "realm.life_corner_hint", page: "profile", icon: "sunflower-ship", corner: "top_left", colour: "--realm-life", groups: [ // i18n-exempt: en.json's words for its key
      { id: "belongings", label: "Belongings", key: "realm.group_belongings", items: [ // i18n-exempt: en.json's words for its key
        { id: "earnings", href: "/earnings", icon: "wallet", label: "Earnings", key: "nav.earnings", hint: "What you earned, paid and sold, kept on your own device.", hintKey: "nav.earnings_hint" }, // i18n-exempt: en.json's words for its key
        { id: "files", href: "/files", icon: "image", label: "Files", key: "nav.files", hint: "What people share on this server, the app's own folder, and your folders.", hintKey: "nav.files_hint" }, // i18n-exempt: en.json's words for its key
        { id: "market", href: "/market", icon: "market", label: "Market", key: "nav.market", hint: "Buy, sell or give away real things: look through what people have listed, and message the seller.", hintKey: "nav.market_hint" }, // i18n-exempt: en.json's words for its key
        { id: "stuff", href: "/stuff", icon: "box", label: "Stuff", key: "nav.stuff", hint: "Your stuff: what you own and where each thing is kept, your files, your money and the market.", hintKey: "nav.stuff_hint" } // i18n-exempt: en.json's words for its key
      ] },
      { id: "learning", label: "Learning", key: "realm.group_learning", items: [ // i18n-exempt: en.json's words for its key
        { id: "library", href: "/library", icon: "journal", label: "Library", key: "nav.library", hint: "Everything to read, and the step-by-step how-tos: the Humanity Accord, guides and the dictionary.", hintKey: "nav.library_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "library", href: "/library", icon: "journal", label: "Library", key: "nav.library", hint: "Everything to read, and the step-by-step how-tos: the Humanity Accord, guides and the dictionary.", hintKey: "nav.library_hint" }, // i18n-exempt: en.json's words for its key
          { id: "how_to", href: "/how-to", icon: "steps", label: "How-to", key: "nav.how_to", hint: "Step-by-step how-tos to follow and tick off, for real life and for this app.", hintKey: "nav.how_to_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "place", label: "Place", key: "realm.group_place", items: [ // i18n-exempt: en.json's words for its key
        { id: "own_life", href: "/home", icon: "plan", label: "Home plans", key: "realm.home_plans", hint: "Plan a real home, for one person or a whole colony: rooms, power, water, parts and what makes it self-sufficient.", hintKey: "realm.home_plans_hint" }, // i18n-exempt: en.json's words for its key
        { id: "maps", href: "/maps", icon: "map", label: "Maps", key: "nav.maps", hint: "Every map in one place, from the solar system down to the ground.", hintKey: "nav.maps_hint" } // i18n-exempt: en.json's words for its key
      ] },
      { id: "tools", label: "Tools", key: "realm.group_tools", items: [ // i18n-exempt: en.json's words for its key
        { id: "apps", href: "/apps", icon: "apps", label: "Apps", key: "nav.apps", hint: "Every program in one place, with the calculator, the music and the websites.", hintKey: "realm.apps_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "apps", href: "/apps", icon: "apps", label: "Apps", key: "nav.apps", hint: "Every program in one place: HumanityOS's own tools, the games on this computer and other free programs.", hintKey: "nav.apps_hint" }, // i18n-exempt: en.json's words for its key
          { id: "calculator", href: "/calculator", icon: "grid", label: "Calculator", key: "nav.calculator", hint: "A calculator, with scientific functions and a history.", hintKey: "nav.calculator_hint" }, // i18n-exempt: en.json's words for its key
          { id: "music", href: "/music", icon: "music", label: "Music", key: "nav.music", hint: "Explore the game's music: endless pieces in each genre, tune them, keep the ones you love and save them as audio files.", hintKey: "nav.music_hint" }, // i18n-exempt: en.json's words for its key
          { id: "websites", href: "/websites", icon: "website", label: "Websites", key: "nav.websites", hint: "Websites, read here or opened in your browser.", hintKey: "nav.websites_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "you", label: "You", key: "realm.group_you", items: [ // i18n-exempt: en.json's words for its key
        { id: "tasks", href: "/tasks", icon: "calendar", label: "Planner", key: "realm.planner", hint: "Your tasks, your calendar and your notes. The row across the top switches between them.", hintKey: "realm.planner_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "tasks", href: "/tasks", icon: "tasklist", label: "Tasks", key: "nav.tasks", hint: "Your own tasks on a board: to do, in progress, done.", hintKey: "nav.tasks_hint" }, // i18n-exempt: en.json's words for its key
          { id: "calendar", href: "/calendar", icon: "calendar", label: "Calendar", key: "nav.calendar", hint: "A month at a glance, with your events.", hintKey: "nav.calendar_hint" }, // i18n-exempt: en.json's words for its key
          { id: "notes", href: "/notes", icon: "edit", label: "Notes", key: "nav.notes", hint: "Notes, written and kept here.", hintKey: "nav.notes_hint" } // i18n-exempt: en.json's words for its key
        ] }, // i18n-exempt: en.json's words for its key
        { id: "profile", href: "/profile", icon: "profile", label: "Profile", key: "nav.profile", hint: "You: your body and measurements, your identity, your interests and skills, and what others can see.", hintKey: "realm.profile_hint" } // i18n-exempt: en.json's words for its key
      ] }
    ] },
    { id: "system", label: "System", key: "realm.system", hint: "How the app itself works: its settings, the servers you run, the developer's tools and cheats, help for the page you were on, and how buttons show. Opens everything in System.", hintKey: "realm.system_hint", cornerHint: "Opens Settings. System's pages are the icons below it: how the app looks, the servers you run, the developer's tools, cheats and help.", cornerHintKey: "realm.system_corner_hint", page: "settings", icon: "settings", corner: "top_right", colour: "--realm-system", first: [{ id: "front_door", href: "/", icon: "humanity", label: "Front page", key: "nav.front_page", hint: "The website's first screen: what HumanityOS is, in a few words and pictures.", hintKey: "nav.front_page_hint" }], groups: [ // i18n-exempt: en.json's words for its key
      { id: "cheats", label: "Cheats", key: "realm.group_cheats", items: [ // i18n-exempt: en.json's words for its key
        { id: "cheats", href: "/download", icon: "unlock", label: "Cheats", key: "nav.cheats", hint: "Every cheat in one place: creatures, travel, flight and stock. They work in the Dev play mode with cheats switched on.", hintKey: "nav.cheats_hint", desktop: true } // i18n-exempt: en.json's words for its key
      ] },
      { id: "dev", label: "Dev", key: "realm.group_dev", items: [ // i18n-exempt: en.json's words for its key
        { id: "bugs", href: "/bugs", icon: "bug", label: "Bugs", key: "nav.bugs", hint: "Report a problem, and see the problems already reported.", hintKey: "nav.bugs_hint" }, // i18n-exempt: en.json's words for its key
        { id: "dev", href: "/dev", icon: "wrench", label: "Dev", key: "nav.dev", hint: "The developer's tools: AI, Claude, the journal, performance, the planet tuner and testing.", hintKey: "realm.dev_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "dev", href: "/dev", icon: "wrench", label: "Dev", key: "nav.dev", hint: "The developer's tools: bugs, testing, performance, and what Claude is doing.", hintKey: "nav.dev_hint" }, // i18n-exempt: en.json's words for its key
          { id: "ai", href: "/download", icon: "robot", label: "AI", key: "nav.ai", hint: "The AI engine: its state, start and stop it against the fake engine, and pretend less memory to see every notice.", hintKey: "nav.ai_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "claude", href: "/dev#claude", icon: "robot", label: "Claude", key: "nav.claude", hint: "What the AI agents building HumanityOS are doing, read from this computer's files.", hintKey: "nav.claude_hint" }, // i18n-exempt: en.json's words for its key
          { id: "journal", href: "/download", icon: "journal", label: "Journal", key: "nav.journal", hint: "The play journal: what the game recorded, and the moments you marked.", hintKey: "nav.journal_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "performance", href: "/download", icon: "search", label: "Performance", key: "nav.performance", hint: "Where this computer's graphics card, processor and memory go while the app runs.", hintKey: "nav.performance_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "planet_tuner", href: "/download", icon: "weather", label: "Planet Tuner", key: "nav.planet_tuner", hint: "Change how a planet is made, live, and save it to its file.", hintKey: "nav.planet_tuner_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "testing", href: "/download", icon: "clipboard", label: "Testing", key: "nav.testing", hint: "The checklist of features to try by hand, each one marked passed or reported.", hintKey: "nav.testing_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "widgets", href: "/widgets", icon: "cube", label: "Widget Playground", key: "nav.widgets", hint: "Every widget the website uses, on one page, to try and compare.", hintKey: "nav.widgets_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "server", label: "Server", key: "realm.group_server", items: [ // i18n-exempt: en.json's words for its key
        { id: "relay_control", href: "/server-settings", icon: "server", label: "Servers", key: "realm.servers", hint: "The servers you run on this computer, and the settings of the server you are on.", hintKey: "realm.servers_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "relay_control", href: "/download", icon: "server", label: "Servers you run", key: "nav.relay_control", hint: "The servers running on this computer: start them, stop them and look after them.", hintKey: "nav.relay_control_hint", desktop: true }, // i18n-exempt: en.json's words for its key
          { id: "server_settings", href: "/server-settings", icon: "lock", label: "Server settings", key: "nav.server_settings", hint: "The settings of a server you are on: a member's, a moderator's and an admin's.", hintKey: "nav.server_settings_hint" }, // i18n-exempt: en.json's words for its key
          { id: "ops", href: "/ops", icon: "ops", label: "Ops", key: "nav.ops", hint: "How the servers are running, and the operator's tools for them.", hintKey: "nav.ops_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "settings", label: "Settings", key: "realm.group_settings", items: [ // i18n-exempt: en.json's words for its key
        { id: "settings", href: "/settings", icon: "settings", label: "Settings", key: "nav.settings", hint: "Everything you can change about this app, and the settings of a server you are on.", hintKey: "nav.settings_hint" }, // i18n-exempt: en.json's words for its key
        { id: "theme", href: "/theme", icon: "palette", label: "Theme", key: "nav.theme", hint: "How the whole app looks: its colors, icons, sizes, the four corners and what moves.", hintKey: "nav.theme_hint" } // i18n-exempt: en.json's words for its key
      ] }
    ] },
    { id: "play", label: "Game", key: "realm.play", hint: "The game: the worlds you can play in, Avatar (you, what you wear and carry, your quests and skills), Home, the Workshop and Colony. Opens everything in Game.", hintKey: "realm.play_hint", cornerHint: "Opens the worlds you can play in: the one you were in last, your own, and the servers. The game's other pages are the icons above it.", cornerHintKey: "realm.play_corner_hint", page: "play", icon: "helmet-seal", corner: "bottom_left", colour: "--realm-play", first: [{ id: "play", href: "/game", icon: "games", label: "Game", key: "nav.game", hint: "The worlds you can play in: the one you were in last, your own, and the servers. Nothing starts until you press a button.", hintKey: "nav.game_hint" }], groups: [ // i18n-exempt: en.json's words for its key
      { id: "start", label: "Start", key: "realm.group_start", items: [ // i18n-exempt: en.json's words for its key
        { id: "avatar", href: "/avatar", icon: "games", label: "Avatar", key: "nav.avatar", hint: "You in the game: your characters, what you wear and carry, your quests and skills.", hintKey: "nav.avatar_hint" } // i18n-exempt: en.json's words for its key
      ] },
      { id: "your_place", label: "Your place", key: "realm.group_your_place", items: [ // i18n-exempt: en.json's words for its key
        { id: "your_home", href: "/your-home", icon: "home", label: "Home", key: "nav.your_home", hint: "Your home in the game, all on one page: crops, animals, water, power, air, machines and your things.", hintKey: "nav.your_home_hint" }, // i18n-exempt: en.json's words for its key
        { id: "workshop", href: "/workshop", icon: "crafting", label: "Workshop", key: "nav.workshop", hint: "Make things: every recipe, your home's benches and printers, and the big machines the whole colony shares.", hintKey: "nav.workshop_hint" }, // i18n-exempt: en.json's words for its key
        { id: "colony", href: "/colony", icon: "mappin", label: "Colony", key: "nav.colony", hint: "The colonies: the mothership, where your home stands, and Earth, with what things really cost there.", hintKey: "nav.colony_hint" } // i18n-exempt: en.json's words for its key
      ] }
    ] },
    { id: "society", label: "Society", key: "realm.society", hint: "You and other people: chat, groups and organisations, rules and votes, and HumanityOS itself. Opens everything in Society.", hintKey: "realm.society_hint", cornerHint: "Opens Humanity, with a card for each of Society's pages.", cornerHintKey: "realm.society_corner_hint", page: "humanity", chat: true, icon: "users", corner: "bottom_right", colour: "--realm-society", groups: [ // i18n-exempt: en.json's words for its key
      { id: "groups", label: "Groups", key: "realm.group_groups", items: [ // i18n-exempt: en.json's words for its key
        { id: "orgs", href: "/orgs", icon: "building", label: "Orgs", key: "nav.orgs", hint: "Organisations you run or belong to: their members, roles, invitations and a record of every change.", hintKey: "nav.orgs_hint" }, // i18n-exempt: en.json's words for its key
        { id: "people", href: "/people", icon: "users", label: "People", key: "nav.people", hint: "The people on this server, who looks after it, and the people who build HumanityOS.", hintKey: "nav.people_hint" } // i18n-exempt: en.json's words for its key
      ] },
      { id: "humanityos", label: "HumanityOS itself", key: "realm.group_humanityos", items: [ // i18n-exempt: en.json's words for its key
        { id: "donate", href: "/donate", icon: "heart", label: "Donate", key: "nav.donate", hint: "Shows the ways to support HumanityOS: with money, or with something you made.", hintKey: "humanity.nav_donate_hint" }, // i18n-exempt: en.json's words for its key
        { id: "humanity", href: "/humanity", icon: "humanity", label: "Humanity", key: "nav.humanity", hint: "What HumanityOS is, with a card for each of its pages, and its mission.", hintKey: "realm.humanity_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "humanity", href: "/humanity", icon: "humanity", label: "Humanity", key: "nav.humanity", hint: "The overview: you, your character and the people here, and what HumanityOS is.", hintKey: "nav.humanity_hint" }, // i18n-exempt: en.json's words for its key
          { id: "mission", href: "/mission", icon: "star", label: "Mission", key: "nav.mission", hint: "Why HumanityOS exists, how it protects you, and how the work is going.", hintKey: "nav.mission_hint" } // i18n-exempt: en.json's words for its key
        ] }, // i18n-exempt: en.json's words for its key
        { id: "roadmap", href: "/roadmap", icon: "rocket", label: "Roadmap", key: "nav.roadmap", hint: "What is being built next, and every update so far, newest first.", hintKey: "realm.roadmap_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "roadmap", href: "/roadmap", icon: "rocket", label: "Roadmap", key: "nav.roadmap", hint: "What is being built next, and what changed lately.", hintKey: "nav.roadmap_hint" }, // i18n-exempt: en.json's words for its key
          { id: "devlog", href: "/devlog", icon: "refresh", label: "Devlog", key: "nav.devlog", hint: "Every update to HumanityOS, newest first, with what changed in each.", hintKey: "nav.devlog_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "rules", label: "Rules", key: "realm.group_rules", items: [ // i18n-exempt: en.json's words for its key
        { id: "votes", href: "/votes", icon: "check", label: "Votes", key: "nav.votes", hint: "What people propose, and where you vote on it.", hintKey: "humanity.nav_votes_hint" }, // i18n-exempt: en.json's words for its key
        { id: "rules", href: "/rules", icon: "info", label: "Rules", key: "nav.rules", hint: "This server's rules and how to report a problem, and the laws that apply where you live.", hintKey: "realm.rules_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "rules", href: "/rules", icon: "info", label: "Rules", key: "nav.rules", hint: "This server's rules, who moderates it, and how to report a problem or appeal a decision.", hintKey: "nav.rules_hint" }, // i18n-exempt: en.json's words for its key
          { id: "laws", href: "/laws", icon: "shield", label: "Laws", key: "nav.laws", hint: "Shows the rules that apply where you live, from the whole Earth down to your town.", hintKey: "humanity.nav_laws_hint" } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "share", label: "Share", key: "realm.group_share", items: [ // i18n-exempt: en.json's words for its key
        { id: "watch", href: "/watch", icon: "video", label: "Watch", key: "nav.watch", hint: "Live streams on a server to watch, and the Studio to stream your own.", hintKey: "realm.watch_hint", parts: [ // i18n-exempt: en.json's words for its key
          { id: "watch", href: "/watch", icon: "video", label: "Watch", key: "nav.watch", hint: "Live streams on a server, to watch here.", hintKey: "nav.watch_hint" }, // i18n-exempt: en.json's words for its key
          { id: "studio", href: "/download", icon: "monitor", label: "Studio", key: "nav.studio", hint: "Stream live from this computer.", hintKey: "nav.studio_hint", desktop: true } // i18n-exempt: en.json's words for its key
        ] } // i18n-exempt: en.json's words for its key
      ] },
      { id: "talk", label: "Talk", key: "realm.group_talk", items: [ // i18n-exempt: en.json's words for its key
        { id: "chat", href: "/chat", icon: "chat", label: "Chat", key: "nav.chat", hint: "Messages with people, groups and servers, and what people share and stream.", hintKey: "nav.chat_hint" } // i18n-exempt: en.json's words for its key
      ] }
    ] }
  ];
  // END GENERATED NAVIGATION

  // Helper: build a nav tab anchor.
  // icon is a hosIcon name (e.g. 'network') rendered as inline SVG.
  function navTab(href, icon, label, activeKey) {
    var isActive = active === activeKey;
    var cls = 'tab' + (isActive ? ' active' : '');
    var iconHtml = '<span class="tab-icon">' + (window.hosIcon ? hosIcon(icon, 15) : '') + '</span>';
    return '<a href="' + href + '" class="' + cls + '" data-tip="' + label + '">' +
      iconHtml +
      '<span class="tab-label">' + label + '</span>' +
    '</a>';
  }

  // The words as markup: a word with < or & or a quote in it (a translation one day) stays words.
  function navEsc(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  // One tab of the file's row. Humanity's icon is the brand H, as in the desktop app.
  function navRowTab(tab) {
    var label = navEsc(tab.label);
    if (tab.icon === 'humanity') {
      return '<a href="' + tab.href + '" class="tab' + (active === tab.active ? ' active' : '') + '" data-tip="' + label + '">' +
        '<span class="tab-icon" style="font-weight:900;color:var(--accent);font-size:15px;line-height:1;">H</span>' +
        '<span class="tab-label">' + label + '</span>' +
      '</a>';
    }
    return navTab(tab.href, tab.icon, label, tab.active);
  }

  // The row: each of the file's groups in its class, a divider between two.
  function navRowHtml() {
    return NAV_ROW.map(function (group) {
      return '<span class="' + group.cls + '">' + group.tabs.map(navRowTab).join('') + '</span>';
    }).join('<div class="nav-divider"></div>');
  }

  // ── The phone's one-row bar and the Menu page's data (docs/design/navigation-redesign.md
  // sections 2, 4 and 11; the website's mirror of src/gui/pages/menu/, 2026-12-01) ──
  // Under the phone width this site already uses for its menu (768 px), or wherever the person
  // chose it (the Menu page's "Top bar"), one row: Back, Forward, the Menu button (opens /menu) and
  // the breadcrumb, H then the parent then the page. Above it today's row stays. The notices bell
  // is not drawn here: on the website it lives in the chat page's own header, because the notices
  // come only from an open chat tab and a bell on other pages could never fill
  // (docs/design/notifications.md, "Where the bell sits").
  var NAV_PHONE_WIDTH = 768;
  // The choices, in the website's settings store under the app's config names (section 11.5).
  function navPrefs() {
    try { return JSON.parse(localStorage.getItem(window.HOS_STORAGE_KEY || 'humanity_settings')) || {}; } catch (e) { return {}; }
  }
  function navSetPref(name, value) {
    try {
      var key = window.HOS_STORAGE_KEY || 'humanity_settings';
      var s = JSON.parse(localStorage.getItem(key)) || {};
      if (value === null || value === undefined) delete s[name]; else s[name] = value;
      localStorage.setItem(key, JSON.stringify(s));
    } catch (e) { /* storage blocked: this page only */ }
  }
  // A word by key: the person's language once i18n.js has loaded, else the English written above.
  function navWord(key, vars) {
    var w = (window.i18n && typeof window.i18n.t === 'function') ? window.i18n.t(key, vars) : '';
    if (!w || w === key) {
      w = NAV_WORDS[key] || key;
      if (vars) Object.keys(vars).forEach(function (k) { w = w.split('{{' + k + '}}').join(vars[k]); });
    }
    return w;
  }
  // An entry's words by its key, so a translation reaches it too.
  function navEntryWord(e) { var w = navWord(e.key); return w === e.key ? e.label : w; }
  function navEntryHint(e) { if (!e.hintKey) return ''; var w = navWord(e.hintKey); return w === e.hintKey ? e.hint : w; }
  function navSeparator(id) {
    var chosen = id || navPrefs().nav_separator;
    var s = NAV_SEPARATORS.filter(function (x) { return x.id === chosen; })[0] ||
      NAV_SEPARATORS.filter(function (x) { return x.id === NAV_CRUMB.sep; })[0];
    return s ? s.text : '·';
  }
  // An address as the path the menu file names: /pages/notes.html and /notes.html are /notes.
  function navNormPath(p) {
    p = String(p || '/').replace(/^\/pages\//, '/').replace(/\/index\.html$/, '/').replace(/\.html$/, '');
    if (p.length > 1 && p.charAt(p.length - 1) === '/') p = p.slice(0, -1);
    return p || '/';
  }
  // The path to a page, Home first (src/gui/pages/menu/crumbs.rs, the same rules): Home alone on
  // Home; H and the page for a category's page; H, the category and the page for an item; under
  // Home's own category the parent IS Home, so H and the page; a page outside the rows with words
  // of its own (the Menu page): H and the page. Each level: { role: 'home'|'parent'|'current', e }.
  function navCrumbs(path, hash) {
    path = navNormPath(path);
    var full = path + (hash || '');
    var home = NAV_TREE.filter(function (c) { return c.id === NAV_CRUMB.home; })[0] || NAV_TREE[0];
    if (!home) return [];
    // How well an address names this page: with its #part exactly, the page exactly, or a page under it.
    function match(href) {
      if (href === full) return 3;
      if (href === path) return 2;
      return (href.indexOf('#') < 0 && href !== '/' && path.indexOf(href + '/') === 0) ? 1 : 0;
    }
    var best = null, score = 0;
    NAV_TREE.forEach(function (c) {
      // A desktop-only category (Cheats) opens /download here: never a place in a path.
      if (c.desktop) return;
      var s = match(c.href);
      if (s > score) { score = s; best = { c: c, i: null }; }
      c.items.forEach(function (i) {
        var t = match(i.href);
        if (t > score) { score = t; best = { c: c, i: i }; }
      });
    });
    var out = [{ role: 'home', e: home }];
    if (best) {
      if (best.c !== home && best.i) out.push({ role: 'parent', e: best.c });
      if (best.i) out.push({ role: 'current', e: best.i });
      else if (best.c !== home) out.push({ role: 'current', e: best.c });
      else out[0].role = 'current-home';
      return out;
    }
    var o = NAV_OUTSIDE.filter(function (x) { return match(x.href) >= 2; })[0];
    if (o) out.push({ role: 'current', e: o });
    return out;
  }
  // The whole path in words, levels joined by the separator ("Home · Apps · Notes").
  function navPathWords(levels, sep) {
    return levels.map(function (l) { return l.role === 'home' || l.role === 'current-home' ? navWord('nav.breadcrumb_home') : navEntryWord(l.e); })
      .join(' ' + (sep || navSeparator()) + ' ');
  }
  // Which top bar is in force: the person's choice, else the website's own, the four corners
  // (navigation-redesign.md 13.21, the operator, 2026-12-19: "The app is how the web should look with
  // its widgets, styling, elements, etc."). A phone keeps the one-row bar (13.6), so under the phone
  // width the corners draw the bar with the realms in their colours (navRealmsOn), as the desktop
  // app's prefs.rs `top_bar` and `realms_on` do on a phone. The desktop app saves the choice
  // capitalised ("Corners"); either reads.
  function navTopBar() {
    // Inside the chat box the page has no top menu of its own (CSS above); the rows' choice keeps the
    // corners' bars and tint from being made there.
    if (HOS_IN_CHAT_BOX) return 'rows';
    var c = String(navPrefs().nav_top_bar || '').toLowerCase();
    if (c === 'menu' || c === 'rows') return c;
    return navIsPhone() ? 'menu' : 'corners';
  }
  // A phone: a screen as narrow as one, or a finger's screen whose shorter side is (a phone held
  // sideways: 412 tall has no room for a column of icons a finger can press, 13.25; the desktop app's
  // bar on a phone does not change as it turns either). The whole screen's sides, not the window's: a
  // tablet's keyboard, opening, turns nothing round.
  var NAV_PHONE_SHORT = 500;
  function navIsPhone() {
    var says = function (q) { return !!(window.matchMedia && window.matchMedia(q).matches); };
    return says('(max-width: ' + NAV_PHONE_WIDTH + 'px)') || says('(pointer: coarse)') && Math.min(screen.width, screen.height) < NAV_PHONE_SHORT;
  }
  // Whether the four realms wear their colours: the corners, chosen or the website's own, on any
  // screen (prefs.rs `realms_on`). On a phone: the Menu page opens on the four realms as buttons in
  // the corners' order (menu-app.js), the page's realm colour runs along the screen's edges and under
  // the bar (navCornersApply, the CSS above).
  function navRealmsOn() {
    if (HOS_IN_CHAT_BOX) return false;
    var c = String(navPrefs().nav_top_bar || '').toLowerCase();
    return c !== 'menu' && c !== 'rows';
  }
  // How the buttons show, in every bar and the corners' columns (prefs.rs `display`): `both`, `icon` or `text`, kept under
  // the app's config name.
  function navDisplay() {
    var m = String(navPrefs().nav_display_mode || '');
    return m === 'icon' || m === 'text' ? m : 'both';
  }
  // What the Menu page reads (web/pages/menu-app.js): the same data and rules, never a second copy.
  window.hosNav = {
    tree: NAV_TREE, outside: NAV_OUTSIDE, separators: NAV_SEPARATORS, crumb: NAV_CRUMB, chapters: NAV_CHAPTERS,
    crumbs: navCrumbs, pathWords: navPathWords, separator: navSeparator, normPath: navNormPath,
    prefs: navPrefs, setPref: navSetPref, topBar: navTopBar, realmsOn: navRealmsOn, isPhone: navIsPhone, display: navDisplay, layout: function () { navLayoutCorners(); }, buttonOf: navButtonOfPath, word: navEntryWord, hint: navEntryHint,
    phoneWidth: NAV_PHONE_WIDTH, realms: NAV_REALMS, realmStyle: NAV_REALM_STYLE, inColumn: function (r) { return navInColumn(r); }, paintRealm: navPaintRealm,
  };

  // An element with a class and its words or attributes.
  function navEl(tag, cls, attrs) {
    var el = document.createElement(tag);
    if (cls) el.className = cls;
    Object.keys(attrs || {}).forEach(function (k) { if (attrs[k] !== '' && attrs[k] !== null) el.setAttribute(k, attrs[k]); });
    return el;
  }
  // A picture from web/shared/icons.js (the brand H for `humanity`), hidden from screen readers.
  function navIcon(name, size) {
    var span = navEl('span', 'hos-i', { 'aria-hidden': 'true' });
    if (name === 'humanity') { span.className = 'hos-i hos-h'; span.textContent = 'H'; } // i18n-exempt: the brand mark, not a word
    else if (name && window.hosIcon) span.innerHTML = hosIcon(name, size || 16);
    // A picture, in its own colours (Life's sunflower ship): a corner shows it larger.
    if (span.querySelector && span.querySelector('image')) span.className += ' hos-i-picture';
    return span;
  }
  function navWords(text, cls) { var s = navEl('span', 'hos-w' + (cls ? ' ' + cls : '')); s.textContent = text; return s; }
  // Going to the Menu page remembers the page it was opened over (its Help chapter and its Back).
  function navOpenMenu() {
    if (navNormPath(location.pathname) === '/menu') { navMenuBack(); return; }
    try { sessionStorage.setItem('hos_menu_from', location.pathname + location.search + location.hash); } catch (e) { /* the referrer then */ }
    // Showing the realms, the Menu opens on the realm of the page under it (13.21; mod.rs `open`).
    var realm = navRealmsOn() ? navRealmOfPath(navNormPath(location.pathname), String(location.hash || '')) : '';
    location.href = '/menu' + (realm ? '#' + realm : '');
  }
  // Leave the Menu page: back where it was opened from (history), else to that page, else Home.
  function navMenuBack() {
    var from = '';
    try { from = sessionStorage.getItem('hos_menu_from') || ''; } catch (e) { /* none */ }
    var sameSite = document.referrer && document.referrer.indexOf(location.origin + '/') === 0;
    if (sameSite && history.length > 1) { history.back(); return; }
    location.href = from || (NAV_TREE.filter(function (c) { return c.id === NAV_CRUMB.home; })[0] || { href: '/' }).href;
  }
  window.hosNav.openMenu = navOpenMenu;
  window.hosNav.menuBack = navMenuBack;

  // The bar's contents, built again when the language, the separator or the address changes. With
  // the four corners (navCorners below): Life's corner, the clock, Back and Forward, the tabs of the
  // pages folded together, the bell, the language button, the WIP badge and System's corner.
  function navBarFill(bar) {
    bar.textContent = '';
    var outer = bar;
    var corners = navTopBar() === 'corners';
    var lit = navRealmsOn() ? navLitRealm() : '';
    if (corners) {
      var life = navRealmAt('top_left');
      if (life) {
        navCornerParts(bar, life, lit);
        bar.appendChild(navClockBand());
      }
    }
    var hasNavApi = !!(window.navigation && 'canGoBack' in window.navigation);
    [['back', 'nav.back', 'nav.back_hint', 'nav.back_none_hint'], ['forward', 'nav.forward', 'nav.forward_hint', 'nav.forward_none_hint']].forEach(function (a) {
      var is = { type: 'button', 'aria-label': navWord(a[1]), 'data-tip': navWord(a[1]) };
      // With the corners a band after the clock (13.29), else a square.
      var btn = corners ? navBand('button', a[0], is) : navEl('button', 'hos-bar-btn', is);
      btn.className += ' hos-bar-' + a[0];
      btn.appendChild(navIcon('arrow-left', 18));
      // Where the browser says there is nothing to go to (its Navigation API), the arrow rests;
      // without it (Safari today) the arrow stays and the browser does nothing at the end.
      var none = hasNavApi && !(a[0] === 'back' ? window.navigation.canGoBack : window.navigation.canGoForward);
      if (none) btn.disabled = true;
      btn.setAttribute('data-tip-desc', navWord(none ? a[3] : a[2]));
      btn.addEventListener('click', function () { if (a[0] === 'back') history.back(); else history.forward(); });
      bar.appendChild(btn);
    });
    // With the corners, the bar holds Back and Forward alone of these (13.19, the operator, 2026-12-18:
    // "the life menu is still showing redundant buttons"): Life's corner says where you are and opens
    // Life's pages, the page names itself, and the Menu's Help and display choices close System's
    // table of contents.
    if (!corners) navMenuAndPath(bar);
    if (corners) navCornersTop(outer, lit);
    // The phone's one-row bar ends with the chat button (bar.rs BUTTON_ROOM): it opens the Chat page.
    else if (navTopBar() === 'menu' && !HOS_IN_CHAT_BOX) outer.appendChild(chatButtonEl('bar'));
    beforePaint(navFitNow);
    navCornersApply(lit);
    navPartsStrip();
  }
  // The Menu button and the path (sections 2 and 3: the one-row bar, and the two rows' words), in
  // `bar` after Back and Forward. Not with the corners (13.19).
  function navMenuAndPath(bar) {
    var menuBtn = navEl('button', 'hos-bar-btn hos-bar-menu', {
      type: 'button', 'aria-label': navWord('nav.menu_name'), 'data-tip': navWord('nav.menu'), 'data-tip-desc': navWord('nav.menu_hint'),
    });
    menuBtn.appendChild(navIcon('menu', 18));
    menuBtn.appendChild(navWords(navWord('nav.menu')));
    menuBtn.addEventListener('click', navOpenMenu);
    bar.appendChild(menuBtn);

    var levels = navCrumbs(location.pathname, location.hash);
    var sep = navSeparator();
    var crumbs = navEl('nav', 'hos-crumbs', { 'aria-label': navWord('nav.breadcrumb_name') });
    var ol = navEl('ol');
    function sepSpan() { var s = navEl('span', 'hos-crumb-sep', { 'aria-hidden': 'true' }); s.textContent = sep; return s; }
    levels.forEach(function (l, n) {
      var li = navEl('li', 'hos-crumb-' + (l.role === 'current-home' ? 'home hos-crumb-current' : l.role));
      if (n > 0) li.appendChild(sepSpan());
      var name = (l.role === 'home' || l.role === 'current-home') ? navWord('nav.breadcrumb_home') : navEntryWord(l.e);
      var face;
      if (l.role === 'current' || l.role === 'current-home') {
        face = navEl('span', 'hos-crumb-face', { 'aria-current': 'page', 'aria-label': navWord('nav.breadcrumb_current', { page: name, path: navPathWords(levels, sep) }) });
      } else {
        face = navEl('a', 'hos-crumb-face', {
          href: l.e.href, 'aria-label': name, 'data-tip': name,
          'data-tip-desc': navWord(l.role === 'home' ? 'nav.breadcrumb_home_hint' : 'nav.breadcrumb_parent_hint'),
        });
      }
      face.appendChild(navIcon(l.e.icon, 16));
      // A level with no picture keeps its words in "Icon only": a level is never blank.
      face.appendChild(navWords(name, (l.role === 'home' || l.role === 'current-home') ? 'hos-w-home' : 'hos-crumb-name' + (l.e.icon ? '' : ' hos-w-keep')));
      li.appendChild(face);
      ol.appendChild(li);
      // Where the parent does not fit, a "..." button that opens the Menu stands in its place.
      if (l.role === 'parent') {
        var more = navEl('li', 'hos-crumb-more');
        more.hidden = true;
        more.appendChild(sepSpan());
        var mb = navEl('button', 'hos-crumb-face', {
          type: 'button', 'aria-label': navWord('nav.breadcrumb_more'), 'data-tip': navWord('nav.breadcrumb_more'), 'data-tip-desc': navWord('nav.breadcrumb_more_hint'),
        });
        mb.textContent = '...'; // i18n-exempt: an ellipsis, named by its aria-label
        mb.addEventListener('click', navOpenMenu);
        more.appendChild(mb);
        ol.appendChild(more);
      }
    });
    crumbs.appendChild(ol);
    bar.appendChild(crumbs);
  }
  // The fitting (section 2, as bar.rs `fit`): everything; else the parent becomes "..."; else the
  // "..." goes too; then the page's name ends in an ellipsis (CSS). The H always stays.
  function navBarFit(bar) {
    var crumbs = bar.querySelector('.hos-crumbs');
    var ol = crumbs && crumbs.querySelector('ol');
    if (!ol || !bar.offsetWidth) return;
    var parent = ol.querySelector('.hos-crumb-parent');
    var more = ol.querySelector('.hos-crumb-more');
    crumbs.classList.add('hos-fit-measure');
    function over() { return ol.scrollWidth > ol.clientWidth + 1; }
    if (parent) { parent.hidden = false; more.hidden = true; }
    if (parent && over()) {
      parent.hidden = true; more.hidden = false;
      if (over()) more.hidden = true;
    }
    crumbs.classList.remove('hos-fit-measure');
  }
  // Which bar shows: `data-topbar` on <html> ("menu", "rows" or "corners"); the CSS below does the rest.
  function navApplyTopBar() {
    document.documentElement.setAttribute('data-topbar', navTopBar());
    if (navRealmsOn()) document.documentElement.setAttribute('data-realms', 'on');
    else document.documentElement.removeAttribute('data-realms');
    beforePaint(navFitNow);
  }
  function navFitNow() {
    var bar = document.querySelector('.hub-nav .hos-bar');
    if (bar) navBarFit(bar);
  }
  window.hosNav.applyTopBar = navApplyTopBar;

  // ── The four corners (docs/design/navigation-redesign.md 13.8, rung 8, 2026-12-17) ──
  // The website's mirror of the desktop app's src/gui/pages/menu/corners.rs, chosen under the Menu
  // page's "Top bar" on a screen wider than a phone's (navTopBar): Life top left, System top right,
  // Play bottom left, Society bottom right, each a triangle in its realm's colour in the window's
  // corner, its icon in the very corner and its word beside it, opening the realm's table of
  // contents (/menu#life). Each corner holds its part of a bar, its section, edged in its colour and
  // ended at 45 degrees: Life's holds Back and Forward (navBarFill; the Menu button and the path are
  // not drawn with the corners, 13.19), and ends just after Forward. On the slanted ends: the clock on Life's (opens the Calendar), the WIP
  // badge on System's (in place of the warning strip; opens the warning), then the size, the language and
  // the bell (13.28, 13.32; opens the chat at the Notices), Download on Play's (where the desktop app has
  // its door into the world, 13.33), the chat button on Society's. The
  // window takes the colour of the realm you are in at its edges (the tint), and that realm's corner
  // is lit, its word underlined and cycling through the menu's colours (still under reduced motion).
  // The data is NAV_REALMS (scripts/gen-navigation.js, from data/gui/navigation.json), the colours
  // theme.css's --realm-* (scripts/gen-theme-css.js, from data/gui/theme.ron).
  // Its colour on an element, with its brighter and deeper shades and the ink on each (13.26).
  function navPaintRealm(el, r) {
    el.style.setProperty('--realm', 'var(' + r.colour + ')');
    el.style.setProperty('--realm-bright', 'var(' + r.colour + '-bright)');
    el.style.setProperty('--realm-deep', 'var(' + r.colour + '-deep)');
    el.style.setProperty('--realm-under', 'var(' + r.colour + '-under)');
    el.style.setProperty('--realm-on', 'var(' + r.colour + '-on)');
    el.style.setProperty('--realm-on-bright', 'var(' + r.colour + '-on-bright)');
    el.style.setProperty('--realm-on-deep', 'var(' + r.colour + '-on-deep)');
    el.style.setProperty('--realm-on-under', 'var(' + r.colour + '-on-under)');
    el.style.setProperty('--realm-quiet', 'var(' + r.colour + '-quiet)');
    el.style.setProperty('--realm-column', 'var(' + r.colour + '-column)');
    el.style.setProperty('--realm-quiet-column', 'var(' + r.colour + '-quiet-column)');
    el.style.setProperty('--realm-back', 'var(' + r.colour + '-back)');
    el.style.setProperty('--realm-on-back', 'var(' + r.colour + '-on-back)');
    el.style.setProperty('--realm-forward', 'var(' + r.colour + '-forward)');
    el.style.setProperty('--realm-on-forward', 'var(' + r.colour + '-on-forward)');
    el.style.setProperty('--realm-quiet-forward', 'var(' + r.colour + '-quiet-forward)');
  }
  function navRealmAt(corner) { return NAV_REALMS.filter(function (r) { return r.corner === corner; })[0] || null; }
  // The realm lit: on the Menu page the one its #part names (none with every page listed); else the
  // realm whose groups hold the page on screen (an address with its #part exactly, the page exactly,
  // or a page under it, as navCrumbs matches).
  function navLitRealm() {
    var path = navNormPath(location.pathname);
    var hash = String(location.hash || '');
    if (path === '/menu') {
      var r = NAV_REALMS.filter(function (x) { return '#' + x.id === hash; })[0];
      return r ? r.id : '';
    }
    return navRealmOfPath(path, hash);
  }
  // The realm whose groups hold a page (an address with its #part exactly, the page exactly, or a
  // page under it); '' when none does.
  function navRealmOfPath(path, hash) {
    var at = navButtonOfPath(path, hash);
    return at ? at.realm.id : '';
  }
  // The realm's button a page belongs to, and which of the pages folded into it (13.23, `part`, its
  // own first) it is: { realm, item, part }; null for a page in no realm (navigation.rs realm_button).
  function navButtonOfPath(path, hash) {
    var full = path + hash, best = null, score = 0;
    NAV_REALMS.forEach(function (r) {
      r.groups.forEach(function (g) {
        g.items.forEach(function (item) {
          (item.parts || [item]).forEach(function (i) {
            if (i.desktop) return;
            var s = i.href === full ? 3 : i.href === path ? 2 : (i.href.indexOf('#') < 0 && i.href !== '/' && path.indexOf(i.href + '/') === 0) ? 1 : 0;
            if (s > score) { score = s; best = { realm: r, item: item, part: i }; }
          });
        });
      });
      // Its own page where its corner is that page's one button (the file's `first`): the Game page.
      var own = navCornerPage(r);
      if (own && own.href === path && score < 2) { score = 2; best = { realm: r, item: own, part: own }; }
    });
    return best;
  }
  // A realm's own page where no group holds it: its corner is its one button, and its table of contents opens with it.
  function navCornerPage(r) {
    return (r.first || []).filter(function (p) { return p.id === r.page; })[0] || null;
  }
  // The pages folded together with the one on screen (13.23): filled again with the bar, shown while
  // the realms are how the pages are reached: with the corners tabs in the top bar (13.28, .hos-bar-tabs),
  // else, or where the bar has no room for them, the strip under it (a phone showing the realms).
  var NAV_PARTS_EL = null; // the strip's element, made with the bar (mountPhoneBar below)
  function navPartsTabs() { return document.querySelector('.hub-nav .hos-bar .hos-bar-tabs'); }
  // How far toward black tab `k` (from 0) of `n` is, in the top bar: on from Forward's 40%, a fifth a step,
  // smaller where many share the way to 80% (13.29; theme-values.js `tab`, realm_shades.rs `tab`).
  function navTabFade(k, n) { return +(40 + Math.min(20, 40 / n) * (k + 1)).toFixed(2) + '%'; }
  function navPartsStrip() {
    var strip = NAV_PARTS_EL;
    if (!strip) return;
    var tabs = navPartsTabs();
    var at = navRealmsOn() ? navButtonOfPath(navNormPath(location.pathname), String(location.hash || '')) : null;
    strip.textContent = '';
    strip.hidden = !(at && at.item.parts && at.item.parts.length > 1);
    // For a page whose own row of links the strip repeats (dev.html hides it while this is set).
    if (strip.hidden) document.documentElement.removeAttribute('data-parts');
    else document.documentElement.setAttribute('data-parts', at.item.id);
    if (!strip.hidden) {
      [strip, tabs].filter(Boolean).forEach(function (el) {
        el.setAttribute('aria-label', navWord('realm.parts_label'));
        navPaintRealm(el, at.realm);
      });
      at.item.parts.forEach(function (e, k) {
        var name = navEntryWord(e);
        var a = navEl('a', 'hos-part' + (e.desktop ? ' hos-part-desktop' : ''), {
          href: e.href, 'data-part': e.id, 'data-tip': name, 'data-tip-desc': e.desktop ? navWord('nav.in_desktop_app_hint') : navEntryHint(e),
          'aria-label': e.desktop ? name + ', ' + navWord('nav.in_desktop_app') : name,
        });
        if (e === at.part) a.setAttribute('aria-current', 'page');
        a.style.setProperty('--fade', navTabFade(k, at.item.parts.length));
        if (e.icon) a.appendChild(navIcon(e.icon, 18));
        a.appendChild(navWords(name));
        strip.appendChild(a);
      });
      navPartsPlace();
    }
    if (window.hosNav.syncSpacer) window.hosNav.syncSpacer();
  }
  // In the top bar while they fit there before the bell, by name, else by icon; else in the strip under
  // it (parts_strip.rs `tabs`). They never cost the clock its room: that is measured without them
  // (navLayoutCorners), so the bar does not change from page to page.
  function navPartsPlace() {
    var strip = NAV_PARTS_EL, tabs = navPartsTabs();
    if (!strip) return;
    var links = Array.prototype.slice.call(document.querySelectorAll('.hos-part'));
    if (!tabs || !links.length) { if (tabs) tabs.hidden = true; navPartsFit(); return; }
    var bar = tabs.parentNode;
    var over = function () { return bar.scrollWidth > bar.clientWidth + 1; };
    var held = document.activeElement, had = links.indexOf(held) >= 0;
    if (links[0].parentNode !== tabs) links.forEach(function (a) { tabs.appendChild(a); });
    tabs.classList.remove('hos-icons');
    tabs.hidden = false;
    strip.hidden = true;
    if (over()) tabs.classList.add('hos-icons');
    if (over()) {
      links.forEach(function (a) { strip.appendChild(a); });
      tabs.hidden = true;
      strip.hidden = false;
      navPartsFit();
    }
    if (had && document.activeElement !== held) held.focus();
    if (window.hosNav.syncSpacer) window.hosNav.syncSpacer();
  }
  // The strip: the names while they fit across the window, else the icons alone; on a phone, where
  // nothing can rest on an icon to read its hint, the names stay and the strip slides sideways, the page
  // on screen in its middle.
  function navPartsFit() {
    var strip = NAV_PARTS_EL;
    if (!strip || strip.hidden) return;
    strip.classList.remove('hos-icons');
    if (!(strip.scrollWidth > strip.clientWidth)) return;
    if (!navIsPhone()) { strip.classList.add('hos-icons'); return; }
    var here = strip.querySelector('[aria-current]');
    if (here) strip.scrollLeft = here.offsetLeft - (strip.clientWidth - here.offsetWidth) / 2;
  }
  // A corner's section: a box clipped to its shape (theme.css-style rules below, .hos-sec), edged in
  // its realm's colour along the bar's inner side and its slant.
  function navSection(corner) {
    var r = navRealmAt(corner);
    var sec = navEl('div', 'hos-sec', { 'data-corner': corner });
    if (r) navPaintRealm(sec, r);
    return sec;
  }
  // A corner: its triangle with the icon in the very corner, its word beside it; opens the realm's
  // own page (13.22: Life's Profile, System's Settings, Game's own page, Society's Humanity), or with the
  // words slanted its table of contents (navRealmOpens).
  function navCornerEl(r, lit) {
    var word = navEntryWord(r);
    var opens = navRealmOpens(r);
    var own = opens.kind === 'page' ? opens.pages[0] : null;
    var a = navEl('a', 'hos-corner' + (lit ? ' hos-lit' : ''), {
      href: own ? own.href : '/menu#' + r.id, 'data-corner': r.corner, 'aria-label': word, 'data-tip': word,
      'data-tip-desc': own && r.cornerHintKey ? navWord(r.cornerHintKey) : navEntryHint(r),
      'aria-current': lit ? 'true' : '',
    });
    navPaintRealm(a, r);
    var tri = navEl('span', 'hos-corner-tri', { 'aria-hidden': 'true' });
    tri.appendChild(navIcon(r.icon, 18));
    a.appendChild(tri);
    a.appendChild(navWords(word, 'hos-corner-word hos-w-keep'));
    // Over a page, the Menu remembers it (its Back and Help); on the Menu, a corner switches the
    // realm in place, so Back still returns to the page the first corner was pressed over.
    a.addEventListener('click', function (ev) {
      if (ev.button !== 0 || ev.ctrlKey || ev.metaKey || ev.shiftKey || ev.altKey) return;
      // Its own page: the link itself (realm_buttons.rs opens).
      if (own) return;
      ev.preventDefault();
      navOpenContents(r);
    });
    return a;
  }
  // A realm's table of contents (/menu#life): over a page, the Menu remembers it (its Back and Help);
  // on the Menu, the realm switches in place, so Back still returns to the page it was opened over.
  function navOpenContents(r) {
    if (navNormPath(location.pathname) === '/menu') { location.replace('/menu#' + r.id); return; }
    try { sessionStorage.setItem('hos_menu_from', location.pathname + location.search + location.hash); } catch (e) { /* the referrer then */ }
    location.href = '/menu#' + r.id;
  }
  // EVERY REALM'S PAGES IN A COLUMN FROM ITS CORNER (realm_buttons.rs; 13.22, 2026-12-21, the
  // operator: "Instead of clicking on life and going to a submenu, just go to the life page"; in
  // columns since 13.25, 2026-12-22: "Same 4 corners. Icons go vertical from their corner icon with
  // its label. Icons can be by themselves, mouse over shows horizontal text then description continue
  // right. Easier on the eyes."). With the words level, a realm holding two pages or more has them
  // so; with the words slanted, none: the corner opens its table of contents.
  function navInColumn(r) {
    if (NAV_REALM_STYLE !== 'level') return null;
    var pages = navRealmPages(r);
    return pages.length >= 2 ? pages : null;
  }
  // Realm `r`'s column: a link for each of its pages in the file's order, the first nearest its
  // corner, and More (its table of contents) after them where the realm holds the Menu's chapters
  // (System's Help and How buttons show) or not every page fits (navLayoutCorners). Null for a realm
  // without one.
  function navColumn(r) {
    var pages = navInColumn(r);
    NAV_COLUMNS[r.corner] = null;
    if (!pages) return null;
    // How the buttons show: each name under its icon where the window has the room (13.36, navLayoutCorners).
    var show = navDisplay();
    var col = navEl('div', 'hos-col' + { both: ' hos-named', icon: ' hos-icons', text: ' hos-texts' }[show], { 'data-corner': r.corner, 'data-realm': r.id, role: 'group', 'aria-label': navEntryWord(r) });
    navPaintRealm(col, r);
    var at = navButtonOfPath(navNormPath(location.pathname), String(location.hash || ''));
    var links = pages.map(function (e) {
      var name = navEntryWord(e);
      var a = navEl('a', 'hos-corner-page' + (e.desktop ? ' hos-corner-page-desktop' : ''), {
        href: e.href, 'data-page': e.id, 'data-tip': name, 'data-tip-desc': e.desktop ? navWord('nav.in_desktop_app_hint') : navEntryHint(e),
        // Its name always, the words being hidden where the icons stand alone; a page on the desktop only says so.
        'aria-label': e.desktop ? name + ', ' + navWord('nav.in_desktop_app') : name,
      });
      // The page on screen's, itself or folded into it (13.23).
      if (at && at.item === e) a.setAttribute('aria-current', 'page');
      if (e.icon) a.appendChild(navIcon(e.icon, 20));
      a.appendChild(navWords(name, 'hos-corner-page-word'));
      return a;
    });
    var more = navEl('a', 'hos-corner-page hos-corner-more', {
      href: '/menu#' + r.id, 'aria-label': navWord('nav.more'), 'data-tip': navWord('nav.more'), 'data-tip-desc': navWord('realm.more_hint'),
    });
    more.appendChild(navIcon('menu', 20));
    more.appendChild(navWords(navWord('nav.more'), 'hos-corner-page-word'));
    more.addEventListener('click', function (ev) {
      if (ev.button !== 0 || ev.ctrlKey || ev.metaKey || ev.shiftKey || ev.altKey) return;
      ev.preventDefault();
      navOpenContents(r);
    });
    links.forEach(function (a) { col.appendChild(a); });
    more.hidden = !navHoldsChapters(r);
    col.appendChild(more);
    if (navHoldsChapters(r)) {
      // Every button's name at once, at the end of System's column (13.33; every-name.js).
      var every = navEl('button', 'hos-corner-page hos-corner-names', {
        type: 'button', 'aria-pressed': 'false', 'aria-label': navWord('nav.show_names'), 'data-tip': navWord('nav.show_names'), 'data-tip-desc': navWord('nav.show_names_hint'),
      });
      every.appendChild(navIcon('question', 20));
      every.appendChild(navWords(navWord('nav.show_names'), 'hos-corner-page-word'));
      // What it is for stands under it, with the icons alone too where a button is tall enough (13.34).
      every.appendChild(navWords(navWord('menu.help'), 'hos-corner-under'));
      every.addEventListener('click', navEveryName);
      col.className += ' hos-col-names';
      col.appendChild(every);
    }
    NAV_COLUMNS[r.corner] = { el: col, links: links, more: more, chapters: !more.hidden, show: show };
    return col;
  }
  // A key as a person calls it, from the browser's codes ("Alt+KeyC" is "Alt + C", "Shift+Slash" "?"): the help panel's and
  // Settings' (issue 213).
  var KEY_SIGNS = { Slash: '/', Backslash: '\\', Comma: ',', Period: '.', Minus: '-', Equal: '=', Semicolon: ';', Quote: "'", Backquote: '`', BracketLeft: '[', BracketRight: ']' };
  function hosKeyName(combo) {
    if (combo === 'Shift+Slash') return '?';
    return String(combo).split('+').map(function (k) { return KEY_SIGNS[k] || k.replace(/^(?:Key|Digit)(?=.$)/, '').replace(/^Control$/, 'Ctrl'); }).join(' + ');
  }
  window.hosKeyName = hosKeyName;
  // Show every button's name, or take the names away (web/shared/every-name.js, loaded on the first press).
  function navEveryName() {
    if (window.HosEveryName) { window.HosEveryName.toggle(); return; }
    if (navTopBar() !== 'corners') return;
    var names = function () { loadSharedModule('/shared/every-name.js', function () { window.HosEveryName.toggle(); }); };
    if (window.HosLabels) names(); else loadSharedModule('/shared/label-placer.js', names);
  }
  // HOW TALL AN ICON STANDS AND HOW MANY FIT (realm_buttons.rs `columns`): one side's two columns, the
  // top corner's and the bottom one's, each `{ pages, chapters }` or null, share `room` (the
  // window between the bars, less both slants and the gap between them). Every button as tall as usual
  // (NAV_COL.usual) where they fit, less as the window asks, down to NAV_COL.least (a
  // finger's on a touch screen); where even that is too tall, each column has its share by its count of buttons and its
  // last place is More (System's, which holds the chapters, ends in More and the question mark). Returns the height and how many pages each shows.
  // With each name under its icon a button grows past `usual`, to the file's height, in a window wide enough for it (`share`
  // of its width, 13.40), its icon and its name with it.
  var NAV_COL = { least: 28, touch: 44, gap: 8, word: 40, usual: 44, share: 0.03 };
  // ROOM FOR EACH NAME UNDER ITS ICON (13.36; realm_buttons.rs `named`): `sides` are `{ buttons, columns, room }`, the room
  // with the slanted ends in it. On a lower window the buttons stand less tall, down to `least`, then the ends (`slant`)
  // shorter, down to NAV_UNDER.slant. Null where not even that leaves room for every button. From NAV_COL.word up the first
  // button stands clear of its corner's bar by a seventh of its height (`air`, 13.40), as clear as the names are of the next icon.
  var NAV_UNDER = { font: 12, low: 11, line: 1.1, icon: 20, iconLeast: 15, free: 2, frame: 7, pad: 5, slant: 12, end: 24, air: 1 / 7 };
  function navNamed(sides, slant, least, most) {
    var held = sides.filter(function (s) { return s.buttons > 0; });
    var end = held.reduce(function (e, s) { return Math.min(e, Math.floor((s.room - s.buttons * least) / s.columns)); }, slant);
    if (end < Math.min(NAV_UNDER.slant, slant)) return null;
    var row = function (air, most) { return held.reduce(function (r, s) { return Math.min(r, Math.floor((s.room - s.columns * end) / (s.buttons + s.columns * air))); }, most); };
    var clear = row(NAV_UNDER.air, most);
    if (clear >= Math.max(NAV_COL.word, least)) return { slant: end, row: clear, air: Math.floor(clear * NAV_UNDER.air) };
    return { slant: end, row: row(0, Math.min(most, Math.max(NAV_COL.word - 1, least))), air: 0 };
  }
  function navColumns(top, bottom, room, least) {
    var both = [top, bottom];
    var count = function (c) { return c ? c.pages + (c.chapters ? 2 : 0) : 0; };
    var all = count(top) + count(bottom);
    var usual = Math.min(NAV_COL.usual, NAV_REALM_ICON_HEIGHT), row = all ? Math.min(usual, Math.floor(room / all)) : usual;
    if (row >= least) return { row: row, shown: both.map(function (c) { return c ? c.pages : 0; }) };
    var fit = Math.max(0, Math.floor(room / least));
    // The top corner's share, rounded; both keep at least More, and one with room to spare leaves it.
    var a = Math.min(count(top), Math.round(fit * count(top) / Math.max(1, all)));
    var share = [a, Math.min(count(bottom), fit - a)];
    share[0] = Math.min(count(top), fit - share[1]);
    return { row: least, shown: both.map(function (c, k) {
      if (!c) return 0;
      return share[k] >= count(c) ? c.pages : Math.max(0, share[k] - (c.chapters ? 2 : 1));
    }) };
  }
  // The words under a column's icons, the shown ones, as they come; and the width they ask for so, their room beside them.
  function navUnders(col) {
    return Array.prototype.filter.call(col.querySelectorAll('.hos-corner-page-word, .hos-corner-under'), function (e) {
      e.style.cssText = '';
      e.parentNode.style.removeProperty('--hos-under-i');
      return e.offsetWidth > 0;
    });
  }
  function navUnderWidth(col) {
    return navUnders(col).reduce(function (w, e) { return Math.max(w, Math.ceil(e.getBoundingClientRect().width) + 2 * NAV_UNDER.pad); }, 0);
  }
  // Each name longer than `room` made to fit, never cut (realm_buttons.rs word_under): one of several words on two rows
  // where the icon keeps `icon` points beside them, 0 where a button is too low for two; else one row, drawn smaller.
  function navUnderFit(col, room, font, line, icon) {
    navUnders(col).forEach(function (e) {
      var w = e.getBoundingClientRect().width;
      if (w <= room) return;
      if (!icon || !/\S\s+\S/.test(e.textContent)) { e.style.fontSize = font * room / w + 'px'; return; }
      e.style.cssText = 'white-space: normal; text-wrap: balance; text-align: center; max-width: ' + room + 'px';
      e.parentNode.style.setProperty('--hos-under-i', icon + 'px');
      for (var f = font; f > font / 2 && (e.scrollWidth > e.clientWidth || e.offsetHeight > 2 * line + 1); f -= 0.5) e.style.fontSize = f + 'px';
    });
  }
  // The columns laid out (built by navColumn). The harness lays nothing out: every height reads 0,
  // so every page stands in its column.
  var NAV_COLUMNS = {};
  function navLayoutCorners() {
    if (navTopBar() !== 'corners') return;
    var root = document.documentElement.style, bar = document.querySelector('.hub-nav .hos-bar');
    var tall = bar && bar.offsetHeight;
    if (!(tall > 0)) return;
    var touch = window.matchMedia && window.matchMedia('(pointer: coarse)').matches, least = touch ? NAV_COL.touch : NAV_COL.least;
    var sides = [['top_left', 'bottom_left', '--hos-side-l'], ['top_right', 'bottom_right', '--hos-side-r']].map(function (s) {
      var cols = [NAV_COLUMNS[s[0]], NAV_COLUMNS[s[1]]].map(function (c) { return c && c.el.isConnected ? c : null; });
      var ends = cols.filter(Boolean).length, room = window.innerHeight - 2 * tall - (ends === 2 ? NAV_COL.gap : 0);
      var fit = navColumns.apply(null, cols.map(function (c) { return c && { pages: c.links.length, chapters: c.chapters }; })
        .concat([room - ends * tall, least]));
      var buttons = cols.reduce(function (n, c) { return n + (c ? c.links.length + (c.chapters ? 2 : 0) : 0); }, 0);
      return { cols: cols, fit: fit, width: s[2], buttons: buttons, columns: ends, room: room };
    });
    // One height for both sides, so their icons stand level.
    var row = Math.min(sides[0].fit.row, sides[1].fit.row), slant = tall;
    // Each name under its icon (13.36), its words as large as the reader's text size asks. On a touch screen a finger's
    // button has room for its name however few of them fit, and nothing else says what an icon is; else a narrow window
    // keeps the room for its page.
    var names = navDisplay() === 'both' && (touch || window.innerWidth >= NAV_REALM_NAMES_FROM);
    var u = (parseFloat(getComputedStyle(document.documentElement).fontSize) || 16) / 16, W = NAV_UNDER;
    var low = Math.max(least, Math.ceil(W.iconLeast + W.low * W.line * u) + 1);
    var most = Math.min(NAV_REALM_ICON_HEIGHT, Math.max(NAV_COL.usual, Math.floor(window.innerWidth * NAV_COL.share)));
    var named = names && navNamed(sides, Math.min(tall, W.end), low, most), air = 0;
    if (named) {
      row = named.row;
      slant = named.slant;
      air = named.air;
      sides.forEach(function (s) { s.fit = { row: row, shown: s.cols.map(function (c) { return c ? c.links.length : 0; }) }; });
    }
    var under = !!named || names && row >= low;
    // How much larger than usual a button's icon and name are: as much as it is taller, at the reader's text size.
    var big = under ? Math.max(1, row / (NAV_COL.usual * u)) : 1;
    var font = (row >= NAV_COL.word ? W.font : W.low) * u * big, line = Math.round(font * W.line);
    root.setProperty('--hos-row-h', row + 'px');
    root.setProperty('--hos-slant', slant + 'px');
    root.setProperty('--hos-air', air + 'px');
    root.setProperty('--hos-under-f', font + 'px');
    root.setProperty('--hos-under-l', line + 'px');
    root.setProperty('--hos-under-i', Math.min(Math.round(W.icon * big), row - line - W.free) + 'px');
    var two = row - 2 * line - W.free; // the icon's height over a name on two rows
    sides.forEach(function (s) {
      var wide = 0;
      s.cols.forEach(function (c, k) {
        if (!c) return;
        c.links.forEach(function (a, i) { a.hidden = i >= s.fit.shown[k]; });
        c.more.hidden = !c.chapters && s.fit.shown[k] >= c.links.length;
        c.el.classList.toggle('hos-tall', row >= NAV_COL.word); // room for the word under the question mark
        c.el.classList.toggle('hos-named', under);
        c.el.classList.toggle('hos-tight', row - line < W.icon + W.frame);
        c.el.classList.toggle('hos-icons', !under && c.show !== 'text');
        wide = Math.max(wide, tall);
        if (under) wide = Math.max(wide, Math.min(NAV_REALM_NAMES_WIDTH * u * big, navUnderWidth(c.el)));
        if (c.show !== 'text') return;
        // The names alone: as wide as the longest.
        c.el.style.width = 'max-content';
        wide = Math.max(wide, Math.ceil(c.el.getBoundingClientRect().width));
        c.el.style.width = '';
      });
      s.wide = wide;
    });
    // Both as wide as the wider one, so the page between them stands in the middle of the window (corners.rs `widths`).
    var both = sides[0].wide && sides[1].wide ? Math.max(sides[0].wide, sides[1].wide) : 0;
    sides.forEach(function (s) {
      var wide = both || s.wide;
      root.setProperty(s.width, wide + 'px');
      s.cols.forEach(function (c) { if (c && (under || c.chapters)) navUnderFit(c.el, wide - 2 * W.pad, font, line, two >= W.iconLeast ? two : 0); });
    });
    // The clock gives way where the bar has no room for it (clock.rs `fits`), the tabs left out.
    var clock = bar.querySelector('.hos-band-clock'), tabs = navPartsTabs();
    if (tabs) tabs.hidden = true;
    if (clock) {
      clock.hidden = false;
      clock.hidden = bar.scrollWidth > bar.clientWidth + 1;
    }
    navPartsPlace();
    if (window.hosNav.syncSpacer) window.hosNav.syncSpacer();
  }
  // A REALM'S PAGES, AND WHAT ITS CORNER OPENS (the desktop's src/gui/pages/menu/realm_buttons.rs,
  // 13.22). Its pages in the file's order (2026-12-20: the operator's order for Play's, "Avatar ·
  // Home · Colony · Market", is no alphabet's), counted from the pages this website lists for it.
  function navRealmPages(r) {
    var all = [];
    r.groups.forEach(function (g) { g.items.forEach(function (i) { all.push(i); }); });
    return all;
  }
  // A realm whose table of contents ends in the Menu's chapters (Help, How buttons show: 13.19): its
  // pages end in More, which opens it.
  function navHoldsChapters(r) {
    return NAV_CHAPTERS.some(function (c) { return c.realm === r.id; });
  }
  // The realm's own page (the file's `page`: one of its pages, or the one its corner alone opens), if this website lists it.
  function navOwnPage(r) {
    return r.page ? navRealmPages(r).filter(function (p) { return p.id === r.page; })[0] || navCornerPage(r) : null;
  }
  // What a press on a realm's corner opens: with the words level its own page (13.22); else its one
  // page at once (2026-12-19), or its table of contents.
  function navRealmOpens(r) {
    var pages = navRealmPages(r);
    var own = NAV_REALM_STYLE === 'level' ? navOwnPage(r) : null;
    if (own) return { kind: 'page', pages: [own] };
    if (pages.length === 1 && !navHoldsChapters(r)) return { kind: 'page', pages: pages };
    return { kind: 'contents', pages: pages };
  }
  // A band on a slanted end: `kind` is clock, back, forward, wip, lang, bell or download (.hos-band rules below).
  function navBand(tag, kind, attrs) {
    var band = navEl(tag, 'hos-band hos-band-' + kind, attrs);
    var r = navRealmAt({ clock: 'top_left', back: 'top_left', forward: 'top_left', download: 'bottom_left' }[kind]);
    if (r) navPaintRealm(band, r);
    return band;
  }
  // The clock's words at `d` in the time zone the times beside messages use (Settings > Look and language >
  // Time zone: this computer's or UTC), the language's form (realm.clock_format: in English the
  // operator's YYYY:MM:DD:HH:MM:SS), every number its full figures; UTC after them when that is the
  // zone (realm.clock_utc, as the desktop's clock.rs `shown`).
  function navClockWords(d) {
    var utc = String(navPrefs().timestamp_zone || 'local').toLowerCase() === 'utc';
    var two = function (n) { return (n < 10 ? '0' : '') + n; };
    var y = utc ? d.getUTCFullYear() : d.getFullYear();
    var parts = utc
      ? [d.getUTCMonth() + 1, d.getUTCDate(), d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds()]
      : [d.getMonth() + 1, d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()];
    var w = navWord('realm.clock_format', { year: String(y), month: two(parts[0]), day: two(parts[1]), hour: two(parts[2]), minute: two(parts[3]), second: two(parts[4]) });
    return utc ? navWord('realm.clock_utc', { time: w }) : w;
  }
  var navClockTimer = 0;
  function navClockBand() {
    var a = navBand('a', 'clock', { href: '/calendar', 'data-tip-desc': navWord('realm.clock_hint') });
    var time = navEl('time');
    a.appendChild(time);
    function tick() {
      if (!a.isConnected) return;
      var d = new Date();
      var words = navClockWords(d);
      time.textContent = words;
      time.setAttribute('datetime', d.toISOString());
      a.setAttribute('aria-label', navWord('realm.clock_label', { time: words }));
      a.setAttribute('data-tip', words);
      clearTimeout(navClockTimer);
      // The next second's figures, at its start: one change a second, none sooner.
      navClockTimer = setTimeout(tick, 1000 - (Date.now() % 1000) + 5);
    }
    setTimeout(tick, 0);
    time.textContent = navClockWords(new Date());
    return a;
  }
  // The WIP badge (the desktop's menu/wip_badge.rs): the warning's sentence as its hint, a press opens
  // the warning under it with What this means (the Library's page on it); Escape or a click outside
  // closes it. Shown on every version before 1.0, as the strip is (hosWipShown, below).
  function navWipBand() {
    var b = navBand('button', 'wip', {
      type: 'button', 'aria-label': navWord('wip.label'), 'aria-expanded': 'false', 'aria-controls': 'hos-wip-pop',
      'data-tip-title': navWord('wip.label'), 'data-tip-desc': navWord('wip.badge_hint'),
    });
    b.appendChild(navWords(navWord('wip.badge'), 'hos-slant hos-w-keep'));
    b.addEventListener('click', function (ev) { ev.stopPropagation(); navWipPop(b, !navWipPopOpen()); });
    return b;
  }
  function navWipPopOpen() { var p = document.getElementById('hos-wip-pop'); return !!(p && !p.hidden); }
  function navWipPop(anchor, open) {
    var pop = document.getElementById('hos-wip-pop');
    if (!pop) {
      pop = navEl('div', 'hos-wip-pop', { id: 'hos-wip-pop', role: 'dialog', 'aria-labelledby': 'hos-wip-pop-title' });
      var h = navEl('strong', 'hos-wip-pop-title', { id: 'hos-wip-pop-title', 'data-i18n': 'wip.badge_heading' });
      h.textContent = navWord('wip.badge_heading');
      var line = navEl('p', 'hos-wip-pop-line', { 'data-i18n': 'wip.line' });
      // The strip's own words, its glossary mark on "warranty" a span the glossary finds (i18n.js turns a
      // translation's marks the same way). Built as nodes, so no word is ever read as markup.
      String(navWord('wip.line')).split(/\[\[([^\]]+)\]\]/).forEach(function (part, i) {
        if (i % 2) line.appendChild(navEl('span', '', { 'data-term': part })).textContent = part;
        else if (part) line.appendChild(document.createTextNode(part));
      });
      var foot = navEl('div', 'hos-wip-pop-foot');
      var ver = navEl('span', 'hos-wip-pop-version');
      ver.textContent = navWord('wip.version', { version: window.__HOS_WEB_VERSION || '' });
      var more = navEl('a', 'hos-wip-pop-more', { href: '/library#unfinished-software', 'data-i18n': 'wip.more', 'data-tip-desc': navWord('wip.more_hint') });
      more.textContent = navWord('wip.more');
      foot.appendChild(ver);
      foot.appendChild(more);
      pop.appendChild(h);
      pop.appendChild(line);
      pop.appendChild(foot);
      pop.hidden = true;
      document.body.appendChild(pop);
      document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && navWipPopOpen()) navWipPop(null, false); });
      document.addEventListener('click', function (e) { if (navWipPopOpen() && !pop.contains(e.target)) navWipPop(null, false); });
    }
    if (open && anchor) {
      var r = anchor.getBoundingClientRect();
      pop.style.top = Math.round(r.bottom + 4) + 'px';
      pop.style.right = Math.max(4, Math.round(window.innerWidth - r.right)) + 'px';
    }
    pop.hidden = !open;
    var badge = document.querySelector('.hos-band-wip');
    if (badge) badge.setAttribute('aria-expanded', open ? 'true' : 'false');
  }
  // THE LANGUAGE BUTTON (the app's src/gui/pages/menu/language_button.rs, whose notes hold why; the
  // operator, 2026-12-22: "How is someone supposed to change the language on the web presently? We
  // should add it to the settings bar to the right of the WIP bar and left of the lock."; and on
  // 2026-12-23: "add the language selector to the left of the WIP button with a darker yellow
  // background"): a band beside the size with the corners (`band`, 13.28), beside the button style in the two rows, and in the Menu page's
  // header, a phone's place for it. It shows the language in use by its short name, a field of the language's
  // own file (13.32, 2026-12-25, the operator: "Let's go with the code like en"). A choice does what Settings >
  // App > Language does: kept, and the same page drawn again in it.
  function navLanguageButton(band) {
    var b = navWordButton('lang', band, { 'aria-haspopup': 'menu', 'data-tip-desc': navWord('nav.language_hint') });
    navLanguagePaint(b);
    b.addEventListener('click', function (ev) {
      ev.stopPropagation();
      // Opened from the keyboard (a click with no pointer: detail 0), the list takes it.
      navLanguageList(b, !navLanguageOpen(), ev.detail === 0);
    });
    return b;
  }
  // The language and the size: their own choice as a short word, along the slant of a band with the corners
  // (`band`), level in the other bars (word_button.rs).
  function navWordButton(kind, band, attrs) {
    var is = Object.assign({ type: 'button', 'aria-expanded': 'false' }, attrs);
    var b = band ? navBand('button', kind, is) : navEl('button', 'hos-' + kind, is);
    b.appendChild(navWords('', (band ? 'hos-slant ' : '') + 'hos-w-keep'));
    return b;
  }
  function navWordSay(b, word, name) {
    b.querySelector('.hos-w').textContent = word;
    b.setAttribute('aria-label', name);
    b.setAttribute('data-tip', name);
  }
  // The language in use, "EN", called "Language: English".
  function navLanguagePaint(b) {
    var all = window.i18n ? window.i18n.languages() : [], now = window.i18n ? window.i18n.getStoredLanguage() : 'en';
    var l = all.filter(function (l) { return l.code === now; })[0] || { name: 'English', short: 'EN' }; // i18n-exempt: until i18n.js has loaded
    navWordSay(b, l.short, navWord('common.label_value', { label: navWord('nav.language'), value: l.name }));
  }
  // The words have loaded or changed: what the two rows' and the Menu page's buttons say (the bar's own are
  // made again, navBarFill).
  window.addEventListener('languagechange', function () {
    document.querySelectorAll('.hos-lang').forEach(navLanguagePaint);
    navSizePaint();
  });
  function navLanguageOpen() { var l = document.getElementById('hos-lang-list'); return !!(l && !l.hidden); }
  function navLanguageList(anchor, open, keys) {
    var list = document.getElementById('hos-lang-list');
    if (!list) {
      list = navEl('div', 'hos-lang-list', { id: 'hos-lang-list', role: 'menu' });
      list.hidden = true;
      document.body.appendChild(list);
      document.addEventListener('click', function (e) { if (navLanguageOpen() && !list.contains(e.target)) navLanguageList(null, false); });
      list.addEventListener('keydown', function (e) {
        var rows = Array.from(list.querySelectorAll('button')), at = rows.indexOf(document.activeElement);
        var to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: rows.length - 1 }[e.key];
        if (to !== undefined) { e.preventDefault(); rows[(to + rows.length) % rows.length].focus(); }
        else if (e.key === 'Tab') navLanguageList(null, false, true);
      });
      document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && navLanguageOpen()) navLanguageList(null, false, list.contains(document.activeElement)); });
    }
    list.setAttribute('aria-label', navWord('nav.language'));
    if (open && anchor) {
      var now = window.i18n ? window.i18n.getStoredLanguage() : 'en';
      list.textContent = '';
      list.appendChild(navIcon('translate', 28));
      (window.i18n ? window.i18n.languages() : []).forEach(function (l) {
        var row = navEl('button', '', { type: 'button', role: 'menuitemradio', lang: l.code, 'aria-checked': l.code === now ? 'true' : 'false', 'data-no-tip': '' });
        row.textContent = l.name;
        row.addEventListener('click', function () {
          navLanguageList(null, false, true);
          if (l.code !== now) window.i18n.setLanguage(l.code).then(function () { location.reload(); });
        });
        list.appendChild(row);
      });
      navLanguageAnchor = anchor;
      list.hidden = false;
      // Under its bar, its right end in line with the button's, on the window.
      var r = anchor.getBoundingClientRect(), bar = anchor.closest('.hub-nav');
      list.style.top = Math.round((bar ? bar.getBoundingClientRect().bottom : r.bottom) + 4) + 'px';
      list.style.left = Math.round(Math.max(4, Math.min(r.left, window.innerWidth - 4 - list.offsetWidth))) + 'px';
      if (keys) (list.querySelector('[aria-checked="true"]') || list.querySelector('button')).focus();
    } else {
      list.hidden = true;
      if (keys && navLanguageAnchor && navLanguageAnchor.isConnected) navLanguageAnchor.focus();
    }
    document.querySelectorAll('.hos-lang, .hos-band-lang').forEach(function (b) { b.setAttribute('aria-expanded', String(!!open && b === navLanguageAnchor)); });
  }
  var navLanguageAnchor = null;
  window.hosNav.languageButton = function () { return navLanguageButton(); };
  // THE SIZE OF EVERYTHING (the app's src/gui/pages/menu/size_button.rs, whose notes hold why; 13.32, the
  // operator, 2026-12-25: "Let's add the UI scale button to the right of the language button at the to right to
  // the left of wip"; "We can just show a percentage number"): the button shows the size, a press opens a small
  // panel with smaller, larger and the sizes offered. It is the size of Settings > Look and language and the Theme page
  // (`sizePercent`, settings.js), taken at once. The panel is placed as it opens and stays there.
  function navSize() { var p = Number(navPrefs().sizePercent); return p >= NAV_SIZE_LEAST && p <= NAV_SIZE_MOST ? p : 100; }
  var NAV_SIZE_LEAST = 100, NAV_SIZE_MOST = 200, NAV_SIZE_STEP = 10; // the app's font_size.rs
  function navSizeButton(band) {
    var b = navWordButton('size', band, { 'aria-haspopup': 'dialog', 'data-tip-desc': navWord('size_button.hint') });
    navSizePaint(b);
    b.addEventListener('click', function (ev) {
      ev.stopPropagation();
      navSizePop(b, !navSizeOpen(), ev.detail === 0);
    });
    return b;
  }
  window.hosNav.sizeButton = function () { return navSizeButton(); };
  // Every button and the open panel say the size there is; `one` alone where it is given.
  function navSizePaint(one) {
    var now = navSize(), pop = document.getElementById('hos-size-pop');
    (one ? [one] : Array.from(document.querySelectorAll('.hos-size, .hos-band-size'))).forEach(function (b) {
      navWordSay(b, now + '%', navWord('common.label_value', { label: navWord('settings.font_size'), value: now + '%' }));
    });
    if (one || !pop) return;
    pop.querySelector('output').textContent = now + '%';
    pop.querySelector('.hos-size-less').setAttribute('aria-disabled', String(now <= NAV_SIZE_LEAST));
    pop.querySelector('.hos-size-more').setAttribute('aria-disabled', String(now >= NAV_SIZE_MOST));
    pop.querySelectorAll('.hos-size-picks button').forEach(function (b) { b.setAttribute('aria-pressed', String(Number(b.value) === now)); });
  }
  function navSizeChoose(p) {
    p = Math.max(NAV_SIZE_LEAST, Math.min(NAV_SIZE_MOST, p));
    if (p === navSize()) return;
    if (window.hosSettings) window.hosSettings.change('sizePercent', p === 100 ? undefined : p); // told back by hos-size
    else { navSetPref('sizePercent', p === 100 ? null : p); navSizePaint(); }
  }
  window.addEventListener('hos-size', function () { navSizePaint(); });
  function navSizeOpen() { var p = document.getElementById('hos-size-pop'); return !!(p && !p.hidden); }
  var navSizeAnchor = null;
  function navSizeMake() {
    var pop = navEl('div', 'hos-size-pop', { id: 'hos-size-pop', role: 'dialog', 'data-tip-under': '' });
    var title = navEl('strong', '', {}), steps = navEl('div', 'hos-size-steps', {}), picks = navEl('div', 'hos-size-picks', {}), line = navEl('p', '', {});
    title.textContent = navWord('settings.font_size');
    line.textContent = navWord('size_button.at_once');
    pop.setAttribute('aria-label', navWord('settings.font_size'));
    [['less', 'smaller', -1], ['more', 'larger', 1]].forEach(function (s) {
      var name = navWord('size_button.' + s[1]);
      var b = navEl('button', 'hos-size-' + s[0], { type: 'button', 'aria-label': name, 'data-tip': name, 'data-tip-desc': navWord('size_button.' + s[1] + '_hint') });
      // To the next ten, as the app's keys go (font_size.rs larger, smaller).
      b.addEventListener('click', function () { navSizeChoose((s[2] > 0 ? Math.floor(navSize() / NAV_SIZE_STEP) + 1 : Math.ceil(navSize() / NAV_SIZE_STEP) - 1) * NAV_SIZE_STEP); });
      steps.appendChild(b);
    });
    steps.insertBefore(navEl('output', '', { 'aria-live': 'polite' }), steps.lastChild);
    NAV_SIZES.forEach(function (p) {
      var b = navEl('button', '', { type: 'button', value: String(p), 'aria-label': p + '%', 'data-tip': p + '%', 'data-tip-desc': navWord('size_button.size_hint') });
      var aa = navEl('b', '', { 'aria-hidden': 'true' });
      aa.textContent = navWord('size_button.sample');
      aa.style.fontSize = 'calc(' + (15 * p / 100) + 'px * var(--fit))';
      b.appendChild(aa);
      b.appendChild(document.createTextNode(p + '%'));
      b.addEventListener('click', function () { navSizeChoose(p); });
      picks.appendChild(b);
    });
    [title, steps, picks, line].forEach(function (e) { pop.appendChild(e); });
    pop.hidden = true;
    pop.addEventListener('click', function (e) { e.stopPropagation(); });
    pop.addEventListener('keydown', function (e) {
      // Past its last control, or back past its first, the keyboard is on the button again.
      var all = pop.querySelectorAll('button'), end = e.shiftKey ? all[0] : all[all.length - 1];
      if (e.key === 'Tab' && document.activeElement === end) { e.preventDefault(); navSizePop(null, false, true); }
    });
    document.body.appendChild(pop);
    return pop;
  }
  // A press outside or Escape shuts it; a window of another size holds it whole again.
  document.addEventListener('click', function (e) { if (navSizeOpen() && !document.getElementById('hos-size-pop').contains(e.target)) navSizePop(null, false); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && navSizeOpen()) navSizePop(null, false, document.getElementById('hos-size-pop').contains(document.activeElement)); });
  window.addEventListener('resize', function () { if (navSizeOpen()) navSizePlace(document.getElementById('hos-size-pop')); });
  // Where it stands: under its bar, its middle under its button's, whole on the window beside System's column;
  // as large as everything is as it opens, or as much smaller as the window asks.
  function navSizePlace(pop) {
    var a = navSizeAnchor && navSizeAnchor.isConnected ? navSizeAnchor : document.querySelector('.hos-band-size, .hos-size');
    if (!a) return;
    var k = navSize() / 100, bar = a.closest('.hub-nav'), at = a.getBoundingClientRect(), col = document.querySelector('.hos-col[data-corner="top_right"]');
    var top = (bar ? bar.getBoundingClientRect().bottom : at.bottom) + 11, right = window.innerWidth - 4;
    if (bar && col && col.offsetWidth) right = Math.min(right, col.getBoundingClientRect().left - 4);
    var set = function (v) { pop.style.setProperty('--k', v.toFixed(3)); pop.style.setProperty('--fit', (v / k).toFixed(3)); };
    set(k);
    // Twice: a finger's size does not shrink with the rest.
    for (var i = 0; i < 2; i++) {
      var over = Math.max(pop.offsetHeight / (window.innerHeight - 8), 264 * parseFloat(pop.style.getPropertyValue('--k')) / (right - 4));
      if (over > 1) set(parseFloat(pop.style.getPropertyValue('--k')) / over);
    }
    var mid = at.left + at.width / 2, w = pop.offsetWidth, left = Math.max(4, Math.min(mid - w / 2, right - w));
    top = Math.max(4, Math.min(top, window.innerHeight - 4 - pop.offsetHeight));
    pop.style.left = Math.round(left) + 'px';
    pop.style.top = Math.round(top) + 'px';
    pop.style.setProperty('--at', Math.round(Math.max(14, Math.min(mid - left, w - 14))) + 'px');
  }
  function navSizePop(anchor, open, keys) {
    var pop = document.getElementById('hos-size-pop');
    if (open && anchor) {
      // Made again each time, in the words there are now.
      if (pop) pop.remove();
      pop = navSizeMake();
      navSizeAnchor = anchor;
      pop.hidden = false;
      navSizePaint();
      navSizePlace(pop);
      if (keys) pop.querySelector('button').focus();
    } else if (pop) {
      pop.hidden = true;
      if (keys && navSizeAnchor && navSizeAnchor.isConnected) navSizeAnchor.focus();
    }
    document.querySelectorAll('.hos-size, .hos-band-size').forEach(function (b) { b.setAttribute('aria-expanded', String(!!open && b === navSizeAnchor)); });
  }
  // A corner in its section and, after it (Tab goes on into it), its column (13.25).
  function navCornerParts(host, r, lit) {
    var sec = navSection(r.corner);
    // The chat's corner (13.38) while its realm's pages stand in a column (realm_buttons.rs is_chat).
    sec.appendChild(r.chat && navInColumn(r) ? chatButtonEl('corner', r) : navCornerEl(r, lit === r.id));
    host.appendChild(sec);
    var col = navColumn(r);
    if (col) host.appendChild(col);
  }
  // After Life's corner, the clock and the arrows (navBarFill): the tabs of the pages folded together
  // (navPartsStrip fills them), the bar's free middle, which the pop-up notices use (notices.js), then
  // the bell, the language, the size and the WIP badge on the slanted end of System's corner.
  function navCornersTop(bar, lit) {
    var tabs = navEl('nav', 'hos-bar-tabs');
    tabs.hidden = true;
    bar.appendChild(tabs);
    bar.appendChild(navEl('span', 'hos-bar-gap', { 'aria-hidden': 'true' }));
    bar.appendChild(chatButtonEl('bell'));
    bar.appendChild(navLanguageButton(true));
    bar.appendChild(navSizeButton(true));
    var wip = typeof hosWipShown === 'function' ? hosWipShown(window.__HOS_WEB_VERSION || '') : false;
    if (wip) bar.appendChild(navWipBand());
    var sys = navRealmAt('top_right');
    if (sys) navCornerParts(bar, sys, lit);
  }
  // The bar along the bottom, the tint and the bars' own ground: made, updated or taken away for the
  // top bar in force. The bottom bar: Play's section and Download on its end, the free middle (the
  // game's hotkeys, in the desktop app's world), the chat's corner with Society's pages.
  window.hosNav.litRealm = navLitRealm;
  window.hosNav.realmOpens = navRealmOpens;
  window.hosNav.columns = navColumns;
  window.hosNav.named = navNamed;
  window.hosNav.clockWords = navClockWords;
  function navCornersApply(lit) {
    var on = navTopBar() === 'corners';
    var realms = navRealmsOn();
    // A phone showing the realms (13.21) keeps the tint alone: no corners, so no ground and no bottom bar.
    var ids = realms && !on ? ['hos-corners-bottom', 'hos-corners-ground'] : ['hos-corners-bottom', 'hos-corners-tint', 'hos-corners-ground'];
    var realm = realms ? NAV_REALMS.filter(function (r) { return r.id === lit; })[0] : null;
    // The realm lit, for the line under a phone's bar (the CSS above) and the tint.
    if (realm) {
      document.documentElement.style.setProperty('--hos-lit', 'var(' + realm.colour + ')');
      document.documentElement.setAttribute('data-realm-lit', realm.id);
    } else {
      document.documentElement.removeAttribute('data-realm-lit');
    }
    if (!on) {
      ids.forEach(function (id) { var el = document.getElementById(id); if (el) el.remove(); });
    }
    if (on || realms) {
      var tint = document.getElementById('hos-corners-tint');
      if (!tint) {
        tint = navEl('div', 'hos-corners-tint', { id: 'hos-corners-tint', 'aria-hidden': 'true' });
        document.body.appendChild(tint);
      }
      tint.hidden = !realm;
    }
    if (!on) return;
    var ground = document.getElementById('hos-corners-ground');
    if (!ground) {
      ground = navEl('div', 'hos-corners-ground', { id: 'hos-corners-ground', 'aria-hidden': 'true' });
      document.body.appendChild(ground);
      if (window.hosSpacePane) window.hosSpacePane(ground);
    }
    // The chat's own realm colour (Society's blue): the chat box's edge and its inward tint
    // (corners.rs chat_colour).
    var chatRealm = NAV_REALMS.filter(function (r) { return r.id === navRealmOfPath('/chat', ''); })[0];
    if (chatRealm) document.documentElement.style.setProperty('--hos-chat-realm', 'var(' + chatRealm.colour + ')');
    var bottom = document.getElementById('hos-corners-bottom');
    if (!bottom) {
      bottom = navEl('nav', 'hos-corners-bottom', { id: 'hos-corners-bottom', 'aria-label': navWord('realm.bottom_bar_name') });
      document.body.appendChild(bottom);
    }
    bottom.setAttribute('aria-label', navWord('realm.bottom_bar_name'));
    bottom.textContent = '';
    var play = navRealmAt('bottom_left');
    if (play) {
      navCornerParts(bottom, play, lit);
      // Where the app has its door into the world, the website has the way to the app, its word on it (13.33).
      var download = navBand('a', 'download', { href: '/download', 'aria-label': navWord('nav.download'), 'data-tip': navWord('nav.download'), 'data-tip-desc': navWord('nav.download_hint') });
      download.appendChild(navIcon('download', 20));
      download.appendChild(navWords(navWord('nav.download'), 'hos-corner-word'));
      bottom.appendChild(download);
    }
    bottom.appendChild(navEl('span', 'hos-bar-gap', { 'aria-hidden': 'true' }));
    var soc = navRealmAt('bottom_right');
    if (soc) navCornerParts(bottom, soc, lit);
    navLayoutCorners();
    chatRender();
  }

  // ── The chat button and the chat box (docs/design/navigation-redesign.md 13.17, 2026-12-18) ──
  // The website's mirror of the desktop app's gui/chat_box.rs and widgets/chat_button.rs. The
  // operator, 2026-12-18: "I think the bell should just open chat. ... Then we could just have a
  // resizable box appear for the chat at the bottom right. Like the button expands. The top left of
  // the box remains the chat icon but when expanded it collapses the chat window. This way the chat
  // window can look the same in the society window too and all other pages."
  // - The bell's two numbers since 13.32: from people above it, from the game below it, each group a row of
  //   data/notifications/notifications.json (NAV_NOTICE_GROUPS).
  // - The button (chatButtonEl): in the two rows, under the nav at the top right, left of the help
  //   button; at the end of a phone's one-row bar; with the four corners, the bottom right corner
  //   itself (13.38, 2026-12-24, the operator: "What if we make the only button on the bottom right the
  //   chat button?"). Its pill: the notices not opened yet; with none, a dot while
  //   a conversation has messages not read (both told by the chat's chat-notify.js renderCounts). With
  //   the four corners the pill is the bell's, beside the language button (13.28, pages/menu/bell.rs):
  //   yellow while a notice waits; pressed (chatPressBell), it opens the chat at the Notices, in the box
  //   or, on the Chat page, in the page, and pressed again closes it, or goes back.
  // - Pressed (chatPress): on a computer's page it opens the box, and closes it again; on a phone it
  //   opens the Chat page; on the Chat page it goes back to where you were. Alt+C does the same
  //   (data/keybindings/web.json, rebindable under Settings > Keybindings).
  // - The box (chatBoxShow): at the bottom right, standing on the bottom strip (or the corners'
  //   bottom bar), under the top menu, resized from its top and left edges; whether it is open and
  //   its size are kept in this browser (hos_chat_box). In it the Chat page itself, /chat/?box=1:
  //   one chat, not a second one, its own menu, strip and footer hidden. Its top-left corner is the
  //   chat button again, which closes it. Closed, it is only hidden, so the chat in it stays
  //   connected and the counts go on. A page whose box was never opened in this tab has no chat
  //   connected, so its button shows no counts until it is (the desktop app is always connected).
  // - With the four corners, the edges' tint keeps off the box and runs along it, and inside it the
  //   chat's realm colour faces inward (the CSS above, corners.rs vignette).
  var CHAT_BOX_KEY = 'hos_chat_box';
  var CHAT_FROM_KEY = 'hos_chat_from';
  // As chat_box.rs: the size it opens at, the least it shrinks to, the most of the window's width it
  // takes, and the gap under the top menu.
  var CHAT_BOX = { width: 440, height: 480, minWidth: 320, minHeight: 240, maxWidthShare: 0.9, topGap: 8 };
  // The chat's own word on it: notices not opened, conversations unread, and whether the Notices show.
  var chatCounts = { unseen: 0, groups: [0, 0], chats: 0, notices: false };
  var chatBoxEl = null;
  // The bell was pressed and the chat has not said it is there yet: the Notices when it does.
  var chatWantsNotices = false;

  function chatOnChatPage() { return navNormPath(location.pathname) === '/chat'; }
  // A count's words: none, the number, then 99+ (chat_button.rs count_text).
  function chatCountText(n) { return n <= 0 ? '' : n > 99 ? '99+' : String(n); }
  // The kept record, read leniently (chat_box.rs read_kept): a missing or odd field is its default.
  function chatBoxKept() {
    var k = {};
    try { k = JSON.parse(localStorage.getItem(CHAT_BOX_KEY) || '{}') || {}; } catch (e) { k = {}; }
    var num = function (v, d) { return typeof v === 'number' && isFinite(v) && v > 0 ? v : d; };
    return { open: k.open === true, width: num(k.width, CHAT_BOX.width), height: num(k.height, CHAT_BOX.height) };
  }
  function chatBoxKeep(k) {
    try { localStorage.setItem(CHAT_BOX_KEY, JSON.stringify({ open: !!k.open, width: Math.round(k.width), height: Math.round(k.height) })); } catch (e) { /* private mode: this page only */ }
  }
  // The box's size in its room (chat_box.rs place): its kept size, never smaller than the least
  // unless the room is, never wider than the share of the window, never taller than the room.
  function chatBoxPlace(room, width, height) {
    var clamp = function (v, lo, hi) { return Math.min(Math.max(v, lo), hi); };
    var maxW = Math.max(room.width * CHAT_BOX.maxWidthShare, Math.min(CHAT_BOX.minWidth, room.width));
    var maxH = Math.max(room.height, 0);
    return { width: clamp(width, Math.min(CHAT_BOX.minWidth, maxW), maxW), height: clamp(height, Math.min(CHAT_BOX.minHeight, maxH), maxH) };
  }
  // The room between the top menu (and, in the rows, the help and chat buttons under it) and the
  // bottom strip or bar.
  function chatBoxRoom() {
    var bottom = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--hos-wip-h')) || 0;
    var top = 0;
    var bar = document.getElementById('hos-server-strip') || document.querySelector('.hub-nav');
    if (bar) top = bar.getBoundingClientRect().bottom;
    var btn = document.getElementById('hos-chat-button');
    if (btn && btn.offsetParent !== null) top = Math.max(top, btn.getBoundingClientRect().bottom);
    return { width: document.documentElement.clientWidth, height: window.innerHeight - bottom - top - CHAT_BOX.topGap, bottom: bottom };
  }

  // The words a screen reader gets (chat_button.rs label_with) and the hint for where it is.
  function chatButtonWords(kind) {
    var w = navWord('chat_box.button');
    var n = chatCountText(chatCounted(kind));
    if (kind === 'bell') {
      var each = NAV_NOTICE_GROUPS.map(function (g, i) { return chatCounts.groups[i] > 0 ? navWord(g.count, { count: chatCounts.groups[i] }) : ''; }).filter(Boolean);
      return each.length ? navWord('common.label_value', { label: navWord('notifications.channel'), value: each.join(navWord('common.clause_separator')) }) : navWord('notifications.channel');
    }
    if (n) w += ', ' + navWord('chat_box.button_notices', { count: n });
    if (chatCounts.chats > 0) w += ', ' + navWord('chat_box.unread_conversations', { count: String(chatCounts.chats) });
    return w;
  }
  function chatButtonHint(kind) {
    if (kind === 'bell') return navWord('notifications.bell_hint');
    if (kind === 'box') return navWord('chat_box.close_hint');
    return navWord(chatOnChatPage() ? 'chat_box.button_hint_chat' : navIsPhone() ? 'chat_box.button_hint_phone' : navTopBar() === 'corners' ? 'chat_box.button_hint_corners' : 'chat_box.button_hint');
  }
  // The notices one button counts: with the corners the bell alone, so no number is said twice.
  function chatCounted(kind) { return kind === 'bell' || navTopBar() !== 'corners' ? chatCounts.unseen : 0; }
  // A chat button: 'rows' (fixed under the nav), 'bar' (the phone's one-row bar), 'corner' (the bottom
  // right corner, with realm `r`'s colours), 'box' (the box's top-left corner, which closes it) or 'bell' (the corners'
  // top bar: the chat at its Notices).
  function chatButtonEl(kind, r) {
    var el = kind === 'bell' ? navBand('button', 'bell', { type: 'button' }) : navEl('button', kind === 'corner' ? 'hos-corner' : 'hos-chat-btn', { type: 'button' });
    el.className += ' hos-chat-any';
    el.setAttribute('data-chat-kind', kind);
    var mark;
    if (kind === 'corner') {
      el.setAttribute('data-corner', r.corner);
      navPaintRealm(el, r);
      var tri = navEl('span', 'hos-corner-tri', { 'aria-hidden': 'true' });
      tri.appendChild(navIcon('chat', 18));
      el.appendChild(tri);
      mark = navWords(navWord('chat_box.button'), 'hos-corner-word hos-w-keep hos-chat-mark');
    } else {
      mark = navEl('span', 'hos-chat-mark');
      mark.appendChild(navIcon(kind === 'bell' ? 'bell' : 'chat', 20));
    }
    el.appendChild(mark);
    el.addEventListener('click', function (e) { e.preventDefault(); if (kind === 'bell') chatPressBell(); else chatPress(); });
    chatPaint(el);
    return el;
  }
  // One button drawn for the counts and the box's state.
  function chatPaint(el) {
    var kind = el.getAttribute('data-chat-kind');
    var words = chatButtonWords(kind);
    var hint = chatButtonHint(kind);
    el.setAttribute('aria-label', words);
    el.setAttribute('data-tip', words);
    el.setAttribute('data-tip-desc', hint);
    var shows = kind === 'box' || chatOnChatPage() || (chatBoxEl && !chatBoxEl.hidden);
    var chats = kind === 'bell' ? 0 : chatCounts.chats;
    el.setAttribute('aria-expanded', shows && (kind !== 'bell' || chatCounts.notices) ? 'true' : 'false');
    if (kind === 'corner') el.classList.toggle('hos-lit', !!shows);
    el.classList.toggle('hos-chat-waiting', chatCounted(kind) + chats > 0);
    if (kind === 'bell') {
      el.querySelectorAll('.hos-bell-n').forEach(function (e) { e.remove(); });
      NAV_NOTICE_GROUPS.forEach(function (g, i) {
        var many = chatCounts.groups[i];
        if (!many) return;
        var of = navEl('span', 'hos-bell-n', { 'data-place': i ? 'below' : 'above', 'aria-hidden': 'true' });
        of.textContent = many > 9 ? '9+' : String(many);
        of.style.color = 'var(' + g.colour + '-number)';
        el.appendChild(of);
      });
      return;
    }
    var mark = el.querySelector('.hos-chat-mark') || el;
    var old = mark.querySelector('.hos-chat-pill, .hos-chat-dot');
    if (old) old.remove();
    var n = chatCountText(chatCounted(kind));
    if (n) { var pill = navEl('span', 'hos-chat-pill', { 'aria-hidden': 'true' }); pill.textContent = n; mark.appendChild(pill); }
    else if (chats > 0) mark.appendChild(navEl('span', 'hos-chat-dot', { 'aria-hidden': 'true' }));
  }
  function chatRender() {
    if (HOS_IN_CHAT_BOX) return;
    Array.prototype.forEach.call(document.querySelectorAll('.hos-chat-any'), chatPaint);
    var unread = chatBoxEl && chatBoxEl.querySelector('.hos-chat-box-unread');
    if (unread) {
      unread.hidden = chatCounts.chats <= 0;
      unread.textContent = navWord('chat_box.unread', { count: String(chatCounts.chats) });
    }
  }

  function chatPress() {
    // Inside the box: the page around it closes it.
    if (HOS_IN_CHAT_BOX) {
      try { window.parent.postMessage({ type: 'hos-chat-box-close' }, location.origin); } catch (e) { /* no page around it */ }
      return;
    }
    if (chatOnChatPage()) { chatGoBack(); return; }
    if (navIsPhone()) { chatGoToChat(); return; }
    chatWantsNotices = false;
    var k = chatBoxKept();
    k.open = !k.open;
    chatBoxKeep(k);
    chatBoxShow();
  }
  // The bell (gui/chat_box.rs press_bell): the chat at the Notices, in the box on any page but Chat and in
  // the page itself there; with them on screen, the box closed, or back from Chat.
  function chatPressBell() {
    if (chatOnChatPage()) {
      if (chatCounts.notices) { chatGoBack(); return; }
      // The chat may still be loading: asked again when it says it is there (chatTakeCounts).
      chatWantsNotices = true;
      chatTell('hos-open-notices');
      return;
    }
    var shown = chatBoxEl && !chatBoxEl.hidden;
    // On screen, or asked for and not there (a visitor's chat has none): closed.
    if (shown && (chatCounts.notices || chatWantsNotices)) { chatPress(); return; }
    if (!shown) chatPress();
    // A box made now has its chat still to load: asked again when it says it is there (chatTakeCounts).
    chatWantsNotices = true;
    chatTell('hos-open-notices');
  }
  // To the chat (chat-notify.js), in the box, or on the Chat page in this page: 'hos-open-notices', or
  // 'hos-chat-box-shown' as the box opens again.
  function chatTell(type) {
    if (chatOnChatPage()) { window.dispatchEvent(new CustomEvent(type)); return; }
    var frame = chatBoxEl && chatBoxEl.querySelector('iframe');
    try { if (frame && frame.contentWindow) frame.contentWindow.postMessage({ type: type }, location.origin); } catch (e) { /* none there yet: it loads */ }
  }
  function chatRemember() {
    try { sessionStorage.setItem(CHAT_FROM_KEY, location.pathname + location.search + location.hash); } catch (e) { /* the referrer then */ }
  }
  function chatGoToChat() { chatRemember(); location.href = '/chat'; }
  // Back from the Chat page (chat_box.rs press: state.back()): the page before it in this tab, else
  // the page it was opened from, else Home. Only an address of this site.
  function chatGoBack() {
    var from = '';
    try { from = sessionStorage.getItem(CHAT_FROM_KEY) || ''; } catch (e) { /* none */ }
    var sameSite = false;
    try { sameSite = !!document.referrer && new URL(document.referrer).origin === location.origin; } catch (e) { sameSite = false; }
    if (sameSite && history.length > 1) { history.back(); return; }
    location.href = from.charAt(0) === '/' && from.charAt(1) !== '/' ? from : '/';
  }

  function chatBoxBuild() {
    var box = navEl('section', 'hos-chat-box', { id: 'hos-chat-box', 'aria-label': navWord('chat_box.button') });
    var head = navEl('div', 'hos-chat-box-head');
    head.appendChild(chatButtonEl('box'));
    var open = navEl('a', 'hos-chat-box-open', { href: '/chat', 'data-tip': navWord('chat_box.open_in_chat'), 'data-tip-desc': navWord('chat_box.open_in_chat_hint') });
    open.textContent = navWord('chat_box.open_in_chat');
    open.addEventListener('click', chatRemember);
    head.appendChild(open);
    var unread = navEl('span', 'hos-chat-box-unread', { 'data-tip': navWord('chat_box.unread_hint'), 'data-tip-desc': navWord('chat_box.unread_hint') });
    unread.hidden = true;
    head.appendChild(unread);
    box.appendChild(head);
    box.appendChild(navEl('iframe', 'hos-chat-box-frame', { src: '/chat/?box=1', title: navWord('chat_box.button') }));
    box.appendChild(navEl('div', 'hos-chat-box-tint', { 'aria-hidden': 'true' }));
    var top = navEl('div', 'hos-chat-grip hos-chat-grip-top', { 'data-tip-desc': navWord('chat_box.resize_top_hint'), 'aria-hidden': 'true' });
    var left = navEl('div', 'hos-chat-grip hos-chat-grip-left', { 'data-tip-desc': navWord('chat_box.resize_left_hint'), 'aria-hidden': 'true' });
    chatGrip(top, 'y');
    chatGrip(left, 'x');
    box.appendChild(top);
    box.appendChild(left);
    document.body.appendChild(box);
    return box;
  }
  // Its size for the room this moment, written where the box and the tint read it.
  function chatBoxSize(k) {
    var room = chatBoxRoom();
    var p = chatBoxPlace(room, k.width, k.height);
    var st = document.documentElement.style;
    st.setProperty('--hos-box-w', p.width + 'px');
    st.setProperty('--hos-box-h', p.height + 'px');
    return p;
  }
  // Shown while it is open, on any page but Chat, on a computer (chat_box.rs shows).
  function chatBoxShow() {
    if (HOS_IN_CHAT_BOX) return;
    var k = chatBoxKept();
    var shows = k.open && !chatOnChatPage() && !navIsPhone();
    var root = document.documentElement;
    if (shows) {
      if (!chatBoxEl) chatBoxEl = chatBoxBuild();
      var closed = chatBoxEl.hidden;
      chatBoxEl.hidden = false;
      if (closed) chatTell('hos-chat-box-shown');
      chatBoxSize(k);
      root.setAttribute('data-chat-box-open', '');
    } else {
      if (chatBoxEl) chatBoxEl.hidden = true;
      root.removeAttribute('data-chat-box-open');
    }
    chatRender();
  }
  // A drag on its top edge (axis y) or left edge (axis x): the box grows away from its corner, held
  // in its room; the size is kept when the drag ends.
  function chatGrip(el, axis) {
    el.addEventListener('pointerdown', function (e) {
      if (e.button !== 0 || !chatBoxEl) return;
      e.preventDefault();
      var k = chatBoxKept();
      var from = chatBoxPlace(chatBoxRoom(), k.width, k.height);
      var sx = e.clientX;
      var sy = e.clientY;
      chatBoxEl.classList.add('hos-chat-resizing');
      try { el.setPointerCapture(e.pointerId); } catch (err) { /* the window then */ }
      var move = function (ev) {
        if (axis === 'x') k.width = from.width + (sx - ev.clientX);
        else k.height = from.height + (sy - ev.clientY);
        var p = chatBoxSize(k);
        k.width = p.width;
        k.height = p.height;
      };
      var up = function () {
        el.removeEventListener('pointermove', move);
        el.removeEventListener('pointerup', up);
        el.removeEventListener('pointercancel', up);
        chatBoxEl.classList.remove('hos-chat-resizing');
        chatBoxKeep(k);
      };
      el.addEventListener('pointermove', move);
      el.addEventListener('pointerup', up);
      el.addEventListener('pointercancel', up);
    });
  }

  // The counts: the Chat page's own (on /chat), or the box's chat's (its frame tells this page).
  function chatTakeCounts(d) {
    var n = function (v) { return Math.max(0, Math.floor(Number(v) || 0)); };
    var groups = NAV_NOTICE_GROUPS.map(function (g, i) { return n(d && d.groups && d.groups[i]); });
    chatCounts = { unseen: n(d && d.unseen), groups: groups, chats: n(d && d.chats), notices: !!(d && d.notices) };
    if (chatCounts.notices) chatWantsNotices = false;
    else if (chatWantsNotices) chatTell('hos-open-notices');
    chatRender();
  }
  window.addEventListener('hos-chat-counts', function (e) { chatTakeCounts(e.detail); });
  window.addEventListener('message', function (e) {
    if (e.origin !== location.origin || !e.data || typeof e.data !== 'object' || !chatBoxEl) return;
    var frame = chatBoxEl.querySelector('iframe');
    if (!frame || e.source !== frame.contentWindow) return;
    if (e.data.type === 'hos-chat-counts') chatTakeCounts(e.data);
    else if (e.data.type === 'hos-chat-box-close') { var k = chatBoxKept(); k.open = false; chatBoxKeep(k); chatBoxShow(); }
  });

  // The rows' button, fixed under the nav left of the help button (placed with it, chatPlaceRows).
  function chatPlaceRows() {
    var btn = document.getElementById('hos-chat-button');
    if (!btn) return;
    var bar = document.getElementById('hos-server-strip') || document.querySelector('.hub-nav');
    var top = bar ? Math.round(bar.getBoundingClientRect().bottom) + 8 : 12;
    var help = document.getElementById('hos-help-toggle');
    var helpW = help && help.offsetParent !== null ? help.offsetWidth : 38;
    btn.style.top = top + 'px';
    btn.style.right = (10 + helpW + 6) + 'px';
  }
  window.hosChatBox = { press: chatPress, show: chatBoxShow, counts: function () { return { unseen: chatCounts.unseen, chats: chatCounts.chats }; }, place: chatBoxPlace };
  if (!HOS_IN_CHAT_BOX) {
    var chatRowsBtn = chatButtonEl('rows');
    chatRowsBtn.id = 'hos-chat-button';
    document.body.appendChild(chatRowsBtn);
    var chatAgain = function () { chatPlaceRows(); chatBoxShow(); };
    window.addEventListener('resize', chatAgain);
    document.addEventListener('DOMContentLoaded', chatAgain);
    window.addEventListener('load', chatAgain);
    window.addEventListener('storage', function (e) { if (e.key === CHAT_BOX_KEY) chatBoxShow(); });
  }

  // ── The app commits to one reality: your real life. ──
  // There is NO Real/Sim toggle (removed from native in v0.197.0; the web
  // machinery was excised for parity 2026-07-16). App pages are always your
  // real life; game systems live inside the 3D world, entered via Play. The
  // two realities are separated by navigation, not a mode switch. See
  // docs/design/two-realities.md.

  // ── Inject Nav ──
  const nav = document.createElement('div');
  nav.innerHTML =
    '<nav class="hub-nav">' +
      /* ── The row mirrors the desktop app's (v0.469.3): both are drawn from
         data/gui/navigation.json since 2026-11-03 (navigation rung 1), whose today_row says
         each app's groups, their colours and their tabs, and the older key a page lights each
         tab by. The app has no separate logo, so neither do we: the Humanity tab carries the H.
         Desktop-only pages are not in the website's row (Characters, Studio, Quests): Studio
         left it on 2026-08-17 (operator: a desktop feature, and two tabs opening /download read
         as a bug), and since the Quests/Tasks split (2026-08-16) the website shows Onboarding,
         named for what it opens, where the desktop shows Quests. The web utility pages (Market, Donate, Ops, Bugs, ...) are in the phone menu below. ── */
      /* Front door: with the Humanity tab now opening /humanity (v0.1147),
       * this is the one reliable way back to the node's own homepage. Icon
       * only; the tooltip names THIS node's domain, honest on every server. */
      '<a href="/" class="tab" data-i18n-aria-label="nav.front_door" aria-label="Front door" data-tip="' + location.host + '" data-i18n-tip="nav.front_door_hint" data-tip-desc="Goes to this server\'s own front page." style="padding-left:7px;padding-right:7px;">' +
        '<span class="tab-icon" aria-hidden="true"><span class="pg-ico" data-icon="home" data-size="16"></span></span>' +
      '</a>' +

      '<div class="nav-divider"></div>' +

      /* The row: the groups and tabs of data/gui/navigation.json (navRowHtml above). */
      navRowHtml() +

      /* Spacer pushes hamburger to the right */
      '<div class="spacer"></div>' +

      /* Button-presentation cycle: icon+text -> icon -> text (v0.859). */
      '<button class="navmode-btn" id="hos-navmode-btn" type="button" data-i18n-aria-label="nav.button_style_name" aria-label="Change how header buttons are shown">Aa</button>' +

      /* Mobile hamburger, only visible on small screens */
      '<button class="mobile-menu-btn" id="mobile-hub-menu-btn" type="button" data-i18n-aria-label="nav.more_pages" aria-label="More pages" data-i18n-tip="nav.more_pages_hint" data-tip-desc="Opens a list of every page.">' + (window.hosIcon ? hosIcon('menu', 18) : '☰') + '</button>' +
    '</nav>' +
    '<div id="webview-tabs-bar" style="display:none;height:32px;background:var(--hos-chrome-bg);border-bottom:var(--line);align-items:center;padding:0 var(--space-xl);gap:var(--space-sm);overflow-x:auto;"></div>' +
    '<div class="nav-separator"></div>';
  document.body.prepend(nav);

  // The phone's one-row bar, inside the same fixed nav so the spacer under it follows its height
  // (navBarFill above; which bar shows is `data-topbar`, set before the first paint).
  (function mountPhoneBar() {
    var navEl = nav.querySelector('.hub-nav');
    if (!navEl) return;
    var bar = document.createElement('div');
    bar.className = 'hos-bar';
    navEl.insertBefore(bar, navEl.firstChild);
    // The strip across a folded page (navPartsStrip), after the bar in the same fixed nav.
    if (!HOS_IN_CHAT_BOX) {
      var parts = document.createElement('nav');
      parts.className = 'hos-parts';
      parts.id = 'hos-parts';
      parts.hidden = true;
      navEl.parentNode.insertBefore(parts, navEl.nextSibling);
      NAV_PARTS_EL = parts;
    }
    navApplyTopBar();
    navBarFill(bar);
    window.hosNav.refreshBar = function () { navApplyTopBar(); navBarFill(bar); chatPlaceRows(); chatBoxShow(); };
    if (window.matchMedia) {
      // Across the phone's width the bar itself changes (the corners on a computer, the one-row bar
      // with the realms on a phone): built again, not only marked.
      var mq = window.matchMedia('(max-width: ' + NAV_PHONE_WIDTH + 'px)');
      if (mq.addEventListener) mq.addEventListener('change', function () { window.hosNav.refreshBar(); });
    }
    window.addEventListener('resize', function () { navBarFit(bar); navLayoutCorners(); navPartsFit(); });
    window.addEventListener('hashchange', function () { navBarFill(bar); });
    window.addEventListener('languagechange', function () { navBarFill(bar); });
    document.addEventListener('languagechange', function () { navBarFill(bar); });
    window.addEventListener('storage', function (e) { if (!e.key || e.key === (window.HOS_STORAGE_KEY || 'humanity_settings')) window.hosNav.refreshBar(); });
    // Fonts and icons settle after the first layout: fit once more.
    var settled = function () { navBarFit(bar); navLayoutCorners(); navPartsFit(); };
    setTimeout(settled, 80);
    if (document.fonts && document.fonts.ready && document.fonts.ready.then) document.fonts.ready.then(settled);
  })();

  // ── Skip to the page (WCAG 2.4.1; the accessibility audit, docs/design/wcag-audit-2026-10-23.md) ──
  // The keyboard's first stop: it jumps past the top menu and the footer bar to the page's
  // own content, so a Tab user does not walk the whole menu on every page. Out of sight
  // until it has focus (theme.css .hos-skip-link).
  var skipWrap = document.createElement('div');
  skipWrap.innerHTML = '<a class="hos-skip-link" href="#" data-i18n="nav.skip_to_page" data-i18n-tip="nav.skip_to_page_hint" data-tip-desc="Jumps past the menu at the top to the content of this page.">Skip to the page</a>';
  var skipLink = skipWrap.firstChild;
  skipLink.addEventListener('click', function (e) {
    e.preventDefault();
    // The page's <main> or its heading when it has one; otherwise its first control
    // outside the shell's own menu, footer bar and help button.
    var target = document.querySelector('main, [role="main"]') || document.querySelector('h1');
    if (target) {
      if (!target.hasAttribute('tabindex')) target.setAttribute('tabindex', '-1');
    } else {
      var shellParts = '.hos-skip-link, .hub-nav, .site-footer, #mobile-hub-drawer, #webview-tabs-bar, #hos-help-toggle, .hos-chat-any, #hos-chat-box, #hos-corners-bottom';
      var all = document.querySelectorAll('a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"])');
      for (var i = 0; i < all.length && !target; i++) {
        if (!all[i].closest(shellParts) && all[i].offsetParent !== null && !all[i].disabled) target = all[i];
      }
    }
    if (!target) return;
    target.focus();
    target.scrollIntoView({ block: 'start' });
  });
  document.body.prepend(skipLink);
  // Spacer so fixed nav doesn't overlap page content
  var navSpacer = document.createElement('div');
  navSpacer.className = 'hub-nav-spacer';
  nav.insertAdjacentElement('afterend', navSpacer);

  // ── Header button-presentation mode (v0.859) ──
  // icon+text (default) / icon-only / text-only. Persisted so it holds across
  // pages; the spacer tracks the nav's real height so a wrapped row never hides
  // page content.
  (function setupNavMode() {
    var navEl = nav.querySelector('.hub-nav');
    if (!navEl) return;
    var MODES = ['both', 'icon', 'text'];
    var GLYPH = { both: 'Aa', icon: 'A', text: 'aa' };
    function applyMode(m) {
      if (MODES.indexOf(m) === -1) m = 'both';
      navEl.setAttribute('data-navmode', m);
      var btn = document.getElementById('hos-navmode-btn');
      if (btn) { btn.textContent = GLYPH[m]; btn.setAttribute('data-i18n-tip', 'nav.button_style_' + m); btn.setAttribute('data-tip-desc', navWord('nav.button_style_' + m)); }
      syncSpacer();
    }
    function syncSpacer() {
      // A wrapped nav can be taller than one row; keep the spacer matched (+1px
      // separator) so nothing slides under the fixed nav.
      // The strip across a folded page stands under it in the same fixed nav (navPartsStrip).
      var parts = NAV_PARTS_EL;
      if (parts) parts.style.top = navEl.getBoundingClientRect().height + 'px';
      var h = Math.ceil(navEl.getBoundingClientRect().height + (parts && !parts.hidden ? parts.getBoundingClientRect().height : 0)) + 1;
      navSpacer.style.height = h + 'px';
      // The same height for whatever sticks under the nav (/shared/server-strip.js: top: var(--hos-nav-h)).
      document.documentElement.style.setProperty('--hos-nav-h', h + 'px');
    }
    // Kept as `nav_display_mode` in the settings store, the app's config name (2026-12-01): the
    // Menu page's "Button style" sets the same choice, and the phone bar follows it too.
    var btn = document.getElementById('hos-navmode-btn');
    if (btn) {
      // The language and the size before it, as the app's two rows have them (escape_menu.rs).
      btn.parentNode.insertBefore(navLanguageButton(), btn);
      btn.parentNode.insertBefore(navSizeButton(), btn);
      btn.addEventListener('click', function() {
        var cur = navPrefs().nav_display_mode || 'both';
        var next = MODES[(MODES.indexOf(cur) + 1) % MODES.length];
        navSetPref('nav_display_mode', next);
        applyMode(next);
      });
    }
    window.hosNav.applyMode = applyMode;
    window.hosNav.syncSpacer = syncSpacer;
    // React to a resize (viewport width change re-wraps the row).
    if (window.ResizeObserver) {
      new ResizeObserver(syncSpacer).observe(navEl);
    } else {
      window.addEventListener('resize', syncSpacer);
    }
    // A blocked storage (a private window, site data turned off) throws here; it must not stop the
    // rest of the shell, the unfinished-software warning included (2026-11-02).
    applyMode(navPrefs().nav_display_mode || 'both');
    // One more sync after layout/fonts settle.
    setTimeout(syncSpacer, 60);
  })();

  // Mobile drawer fallback menu (for reliable touch nav)
  var mobileBackdrop = document.createElement('div');
  mobileBackdrop.id = 'mobile-hub-backdrop';
  var mobileDrawer = document.createElement('aside');
  mobileDrawer.id = 'mobile-hub-drawer';
  // `label` is the English of `key`, there until the reader's language is laid over it.
  function mobileLink(path, label, key) {
    var current = location.pathname;
    var isActive = current === path || (path !== '/' && current.startsWith(path + '/'));
    return '<a href="' + path + '"' + (isActive ? ' class="active"' : '') + '><span data-i18n="' + key + '">' + label + '</span></a>';
  }

  // Mobile drawer holds EVERYTHING: the app-mirrored main tabs PLUS the web-only
  // utility pages that dropped off the desktop row, so nothing is unreachable. (v0.469.1)
  // Full-screen popup: role=dialog + aria-modal for assistive tech; aria-hidden is
  // toggled in open/close so it is not announced while closed.
  mobileDrawer.setAttribute('role', 'dialog');
  mobileDrawer.setAttribute('aria-modal', 'true');
  mobileDrawer.setAttribute('data-i18n-aria-label', 'nav.site_menu');
  mobileDrawer.setAttribute('aria-label', 'Site menu');
  mobileDrawer.setAttribute('aria-hidden', 'true');
  // inert while closed (2026-10-23, the accessibility audit): aria-hidden alone left every
  // link of the closed drawer in the Tab order, so a keyboard user went through ~40
  // hidden page links before reaching the page itself.
  mobileDrawer.setAttribute('inert', '');
  // Whether the developer/operator group starts expanded. Remembered per
  // browser, so someone who works on this project opens it once; a visitor
  // who never touches it never sees eleven dev pages in their menu.
  var devOpen = false;
  try { devOpen = localStorage.getItem('hos_nav_dev_open') === '1'; } catch (e) {}
  mobileDrawer.innerHTML =
    // Header band pins the always-reachable RGB close button at top-center.
    '<div class="mobile-hub-header">' +
      '<button id="mobile-hub-close" type="button" data-i18n-aria-label="nav.close_menu" aria-label="Close menu">X</button>' +
    '</div>' +
    // Scrolling body holds the full grouped page list beneath the fixed close button.
    '<div class="mobile-hub-scroll">' +
    '<div class="mobile-hub-group group-red"><h4 data-i18n="nav.menu_group_main">Main (mirrors the app)</h4>' +
      mobileLink('/',          'Front door', 'nav.front_door').replace('</a>', ' (' + location.host + ')</a>') +
      mobileLink('/humanity',  'Humanity', 'nav.humanity') +
      mobileLink('/chat',      'Chat', 'nav.chat') +
      mobileLink('/game',        'Game', 'nav.game') +
      // Apps: HumanityOS's own tools, free programs and real-world help (2026-10-20).
      mobileLink('/apps',      'Apps', 'nav.apps') +
      mobileLink('/profile',   'Profile', 'nav.profile') +
      mobileLink('/home',      'Home', 'nav.home') +
      mobileLink('/tasks',     'Tasks', 'nav.tasks') +
      mobileLink('/maps',      'Maps', 'nav.maps') +
      mobileLink('/dev',       'Dev', 'nav.dev') +
      mobileLink('/library',   'Library', 'nav.library') +
      mobileLink('/how-to',    'How-to', 'nav.how_to') +
      mobileLink('/library#humanity-accord', 'Humanity Accord', 'humanity.card_accord') +
      mobileLink('/settings',  'Settings', 'nav.settings') +
    '</div>' +
    '<div class="mobile-hub-group group-green"><h4 data-i18n="nav.menu_group_community">Community and trade</h4>' +
      // Live streams broadcast from the desktop app's Studio page, fanned out by our
      // own relay. No third-party platform, and no sign-up needed to watch. (v0.855)
      mobileLink('/watch',   'Watch', 'nav.watch') +
      // The Files page (2026-10-11; the Media page at /media until 2026-10-19, when the data
      // browser and Shared Files joined it as its places): pictures, videos, 3D models, sounds and
      // any other files people on this server chose to share, the server's shared files and its
      // data folder; beside Watch, as on the desktop app.
      mobileLink('/files',   'Files', 'nav.files') +
      mobileLink('/market',    'Market', 'nav.market') +
      // Organisations (2026-11-14; Guilds retired into them on 2026-11-15, and /guilds now leads here).
      mobileLink('/orgs',      'Orgs',        'nav.orgs') +
      mobileLink('/donate',    'Donate', 'nav.donate') +
      // Mission (2026-12-17): the Mission Dashboard, which took in the old /civilization numbers.
      mobileLink('/mission',   'Mission', 'nav.mission') +
      mobileLink('/votes', 'Votes', 'nav.votes') +
      mobileLink('/rules',     'Rules', 'nav.rules') +
      mobileLink('/laws',      'Laws', 'nav.laws') +
      // People (2026-12-19): the counts, who looks after the server, the member directory, Look
      // someone up (the Identity page until then) and who builds HumanityOS.
      mobileLink('/people',    'People', 'nav.people') +
      mobileLink('/roadmap',   'Roadmap', 'nav.roadmap') +
    '</div>' +
    '<div class="mobile-hub-group group-blue"><h4 data-i18n="nav.menu_group_tools">Tools and system</h4>' +
      mobileLink('/calculator','Calculator', 'nav.calculator') +
      mobileLink('/calendar',  'Calendar', 'nav.calendar') +
      mobileLink('/notes',     'Notes', 'nav.notes') +
      mobileLink('/websites',  'Websites', 'nav.websites') +
      mobileLink('/devlog',    'Devlog', 'nav.devlog') +
    '</div>' +
    // Developer and operator surfaces: PERMANENT infrastructure (this project
    // is in perpetual development and these are load-bearing), but collapsed
    // by default (2026-09-06) so a first-time visitor's menu is not eleven
    // pages of Ops/Admin/Dev. One click opens it, and the open state
    // sticks, so anyone who works here opens it once and never again.
    '<details class="mobile-hub-group group-blue mobile-hub-dev"' + (devOpen ? ' open' : '') + '>' +
      '<summary><span data-i18n="nav.menu_group_dev">Developer and operator</span><span><span class="mobile-hub-dev-show" data-i18n="secret_field.show">Show</span><span class="mobile-hub-dev-hide" data-i18n="secret_field.hide">Hide</span></span></summary>' +
      mobileLink('/ops',       'Ops', 'nav.ops') +
      mobileLink('/bugs',      'Bugs', 'nav.bugs') +
      mobileLink('/dev',       'Dev', 'nav.dev') +
      mobileLink('/server-settings', 'Server settings', 'nav.server_settings') +
    '</details>' +
    '</div>'; // close .mobile-hub-scroll
  document.body.appendChild(mobileBackdrop);
  document.body.appendChild(mobileDrawer);

  // Remember whether the developer/operator group is expanded.
  var devDetails = mobileDrawer.querySelector('.mobile-hub-dev');
  if (devDetails) {
    devDetails.addEventListener('toggle', function () {
      try { localStorage.setItem('hos_nav_dev_open', devDetails.open ? '1' : '0'); } catch (e) {}
    });
  }

  var mobileMenuBtn = document.getElementById('mobile-hub-menu-btn');
  var mobileCloseBtn = document.getElementById('mobile-hub-close');
  // Escape closes the full-screen overlay. Declared as a hoisted function so
  // closeMobileDrawer (below) can removeEventListener it.
  function onMobileDrawerKey(e) {
    if (e.key === 'Escape') closeMobileDrawer();
  }
  function closeMobileDrawer() {
    mobileBackdrop.classList.remove('open');
    mobileDrawer.classList.remove('open');
    // Drive the slide via inline style with !important, not the .open class: some
    // webviews do not reliably apply the higher-specificity `.open` transform (or
    // even a plain inline transform) over the base rule, leaving the menu stuck
    // off-screen. An !important inline style wins in every engine.
    mobileDrawer.style.setProperty('transform', 'translateY(100%)', 'important');
    mobileDrawer.setAttribute('aria-hidden', 'true');
    mobileDrawer.setAttribute('inert', '');
    // Restore the page's body scroll (locked while the overlay was open).
    document.body.style.overflow = mobileDrawer._prevBodyOverflow || '';
    document.removeEventListener('keydown', onMobileDrawerKey);
  }
  function openMobileDrawer() {
    mobileBackdrop.classList.add('open');
    mobileDrawer.classList.add('open');
    mobileDrawer.style.setProperty('transform', 'translateY(0)', 'important'); // see closeMobileDrawer note
    mobileDrawer.setAttribute('aria-hidden', 'false');
    mobileDrawer.removeAttribute('inert');
    // Lock body scroll so the page behind cannot scroll under the full-screen menu.
    mobileDrawer._prevBodyOverflow = document.body.style.overflow || '';
    document.body.style.overflow = 'hidden';
    document.addEventListener('keydown', onMobileDrawerKey);
    // Move focus to the close button for keyboard / screen-reader users.
    if (mobileCloseBtn) { try { mobileCloseBtn.focus(); } catch (err) {} }
  }
  if (mobileMenuBtn) {
    mobileMenuBtn.addEventListener('click', function(e) {
      e.preventDefault();
      e.stopPropagation();
      if (mobileDrawer.classList.contains('open')) closeMobileDrawer();
      else openMobileDrawer();
    });
    mobileMenuBtn.addEventListener('touchend', function(e) {
      e.preventDefault();
      e.stopPropagation();
      if (mobileDrawer.classList.contains('open')) closeMobileDrawer();
      else openMobileDrawer();
    }, { passive: false });
  }
  if (mobileCloseBtn) {
    mobileCloseBtn.addEventListener('click', function(e) {
      e.preventDefault();
      e.stopPropagation();
      closeMobileDrawer();
    });
    mobileCloseBtn.addEventListener('touchend', function(e) {
      e.preventDefault();
      e.stopPropagation();
      closeMobileDrawer();
    }, { passive: false });
  }
  mobileBackdrop.addEventListener('click', closeMobileDrawer);
  mobileDrawer.addEventListener('click', function(e) {
    const link = e.target.closest('a[href]');
    if (link) closeMobileDrawer();
  });

  // ── Help button click handler ──
  document.addEventListener('click', function(e) {
    var helpBtn = e.target.closest('.hos-help-btn[data-help-id]');
    if (!helpBtn) return;
    e.preventDefault();
    e.stopPropagation();
    window.hosHelp.show(helpBtn.dataset.helpId);
  });

  // Rich tooltips (label + short explanation)
  function defaultTooltipDescription(label) {
    var l = (label || '').toLowerCase();
    if (l.includes('mute')) return 'Silences your microphone so others cannot hear you.';
    if (l.includes('disconnect') || l.includes('leave')) return 'Immediately exits the current voice/chat session.';
    if (l.includes('volume')) return 'Adjusts how loud incoming audio is for you.';
    if (l.includes('camera')) return 'Turns your camera stream on or off for others.';
    if (l.includes('screen')) return 'Shares your screen so others can watch your display.';
    if (l.includes('search')) return 'Finds messages or content in the current context.';
    if (l.includes('users') || l.includes('people')) return 'Opens the people panel with presence and stream controls.';
    if (l.includes('send')) return 'Sends your current message to the active channel.';
    if (l.includes('attach') || l.includes('file')) return 'Adds a file to your message or upload flow.';
    if (l.includes('commands')) return 'Opens command tools and quick actions.';
    if (l.includes('help')) return 'Shows guidance, docs, and available actions.';
    if (l.includes('chat') || l.includes('network')) return 'Chat, voice, and collaboration hub.';
    if (l.includes('games')) return 'Launch the 3D game and explore the universe.';
    if (l.includes('garden')) return 'Tend your garden: plant, water, and harvest crops.';
    if (l.includes('donate')) return 'Support the project with donations and funding.';
    if (l.includes('inventory')) return 'Your items, equipment, and resource storage.';
    if (l.includes('crafting')) return 'Combine materials to create tools and equipment.';
    if (l.includes('profile')) return 'Your identity, skills, and social links.';
    if (l.includes('gear')) return 'Your inventory and equipment loadouts.';
    if (l.includes('tasks')) return 'Kanban board, quests, and project planning.';
    if (l.includes('journal')) return 'Encrypted notes and timestamped log entries.';
    if (l.includes('web')) return 'Browse curated websites and bookmarks.';
    if (l.includes('systems')) return 'Game systems and infrastructure overview.';
    if (l.includes('maps')) return 'Interactive maps from local to galactic scale.';
    if (l.includes('market')) return 'Buy, sell, and trade with other users.';
    if (l.includes('calendar')) return 'Events, schedules, and recurring plans.';
    if (l.includes('home')) return 'Manage your homes, rooms, and property.';
    // No made-up sentence for anything else (2026-10-22): "Tap or click to use
    // this control" told nobody anything. A control's own hint is its
    // data-tip-desc (data-i18n-tip), counted by scripts/tests/hints-web.test.js.
    return '';
  }

  function initRichTooltips() {
    if (window.__HOS_RICH_TOOLTIPS__) return;
    window.__HOS_RICH_TOOLTIPS__ = true;

    var tip = document.createElement('div');
    tip.id = 'hos-rich-tooltip';
    tip.style.cssText = 'position:fixed;z-index:var(--z-tooltip);pointer-events:none;max-width:300px;background:rgba(8,8,10,0.97);border:1px solid rgba(130,130,140,0.35);border-radius:var(--radius);padding:8px 11px;color:#e8e8ea;font-size:12px;line-height:1.4;box-shadow:0 8px 24px rgba(0,0,0,0.55);display:none;'; // theme-exempt: the hover tooltip is dark in both themes, as on most light sites; its inks are set for that ground
    document.body.appendChild(tip);

    /** Strip native title to prevent browser double-tooltip. */
    function stripTitle(el) {
      var t = el.getAttribute && el.getAttribute('title');
      if (t && !el.getAttribute('data-native-title')) {
        el.setAttribute('data-native-title', t);
        el.removeAttribute('title');
      }
    }

    function esc(s) { return String(s || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;'); }

    // THE FOUR CORNERS' HINTS, ON ONE LINE (docs/design/navigation-redesign.md 13.25; the desktop's
    // widgets/hint.rs `line`): the control's name in bold, unless it shows it, then what it does. One in
    // a column goes on into the page from its icon, as if the icon's own row went on; on the right side
    // of the window the same leftward, the name still next to its icon. One in a bar opens past the bar's
    // edge, between the columns, over neither. Whether `el` is one of theirs, `off` with hints off.
    var line = null;
    function cornerLine(el, off) {
      var col = el.closest('.hos-col'), bar = el.closest('.hos-corners-bottom') || el.closest('.hos-bar');
      if (!col && !bar || document.documentElement.getAttribute('data-topbar') !== 'corners') return false;
      var name = el.getAttribute('data-tip') || '', desc = off ? '' : el.getAttribute('data-tip-desc') || '';
      var word = el.querySelector('.hos-corner-page-word, .hos-corner-word');
      if (word && word.offsetWidth > 1) name = '';
      // Nothing to say, or the button's own list is open where the line would lie.
      if (!name && !desc || el.getAttribute('aria-expanded') === 'true') return true;
      if (!line) line = document.body.appendChild(navEl('div', '', { id: 'hos-corner-tip' }));
      line.textContent = '';
      [['b', name], ['span', desc]].forEach(function (p) { if (p[1]) line.appendChild(navEl(p[0])).textContent = p[1]; });
      line.hidden = false;
      var at = el.getBoundingClientRect(), wide = document.documentElement.clientWidth, high = window.innerHeight, root = getComputedStyle(document.documentElement);
      var side = function (v) { return parseFloat(root.getPropertyValue(v)) || 0; };
      var right = col ? /right$/.test(col.getAttribute('data-corner')) : at.left + at.width / 2 > wide / 2;
      line.className = 'hos-tip-line' + (right ? ' hos-tip-right' : '') + (col ? ' hos-tip-col' : '');
      var tall = line.offsetHeight, edge = bar && bar.getBoundingClientRect();
      var top = col ? Math.max(4, Math.min(at.top + (at.height - tall) / 2, high - 4 - tall)) : edge.top > high / 2 ? edge.top - 4 - tall : edge.bottom + 4;
      line.style.left = right ? 'auto' : Math.round(col ? col.getBoundingClientRect().right : Math.max(at.left, side('--hos-side-l'))) + 'px';
      line.style.right = right ? Math.round(col ? wide - col.getBoundingClientRect().left : Math.max(wide - at.right, side('--hos-side-r'))) + 'px' : 'auto';
      line.style.top = Math.round(top) + 'px';
      return true;
    }

    function showFor(el, x, y) {
      if (!el) return;
      hideTip();
      if (el.closest && cornerLine(el, document.documentElement.getAttribute('data-hints') === 'off')) return;
      // A control's own words: a box's placeholder, a list's chosen option (a
      // <select>'s text is every option run together), anything else's text.
      var tag = (el.tagName || '').toLowerCase();
      var own;
      if (tag === 'select') {
        own = el.options && el.selectedIndex >= 0 && el.options[el.selectedIndex] ? el.options[el.selectedIndex].text : '';
      } else if (tag === 'input' || tag === 'textarea') {
        own = el.getAttribute('placeholder') || '';
      } else {
        // A card's first line with a word in it: textContent runs its lines together ("Grow foodOn a
        // balcony"), innerText breaks them where the screen does (2026-12-22).
        own = ((el.innerText || '').split('\n').filter(function(line) { return /[\p{L}\p{N}]/u.test(line); })[0] || el.textContent || '').trim().slice(0, 48);
      }
      var name = el.getAttribute('data-tip-title') || el.getAttribute('data-native-title') ||
                 el.getAttribute('aria-label') || el.getAttribute('data-tip') || own;
      var hotkey = el.getAttribute('data-tip-hotkey') || '';
      var desc   = el.getAttribute('data-tip-desc')   || defaultTooltipDescription(name);
      // A hint with no name above it still shows (a text box, a clickable card).
      if (!name && !desc) return;
      var detail = el.getAttribute('data-tip-detail')  || '';
      // The hint mode (Settings > Look and language > Hints, like the desktop
      // app's): Off keeps only what names a control that has no words of its
      // own (an icon), and shows nothing at all for one that does.
      var root = document.documentElement;
      var hintMode = (root && root.getAttribute && root.getAttribute('data-hints')) || 'asked';
      if (hintMode === 'off') {
        if ((el.textContent || '').trim()) { hideTip(); return; }
        desc = '';
        detail = '';
      }
      if (!name && !desc) { hideTip(); return; }

      var html = '';
      if (name || hotkey) {
        html += '<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:' + (desc ? '4' : '0') + 'px;">' +
          '<span style="font-weight:600;color:#fff;font-size:12.5px;">' + esc(name) + '</span>';
        if (hotkey) {
          html += '<kbd style="font-size:10px;background:#0e2010;border:1px solid #2a4a2a;border-radius:var(--radius-sm);padding:1px 6px;color:#5d5;white-space:nowrap;flex-shrink:0;">' + esc(hotkey) + '</kbd>'; // theme-exempt: inside the always-dark tooltip
        }
        html += '</div>';
      }
      if (desc) {
        html += '<div style="color:#b9c2d0;margin-bottom:' + (detail ? '4' : '0') + 'px;">' + esc(desc) + '</div>';
      }
      if (detail) {
        html += '<div style="color:#687888;font-size:10.5px;border-top:1px solid rgba(100,110,120,0.2);padding-top:3px;margin-top:1px;">' + esc(detail) + '</div>';
      }

      tip.innerHTML = html;
      tip.style.display = 'block';
      // A control inside a bar marked data-tip-above (the chat composer) opens its hint above the
      // whole bar, held there, never over the text being typed (operator, 2026-10-11: the attach
      // hint, shown again when focus came back from the file picker, covered the chat bar).
      var bar = el.closest ? el.closest('[data-tip-above]') : null;
      if (bar) {
        var b = bar.getBoundingClientRect(), r = el.getBoundingClientRect();
        var bw = Math.min(320, tip.offsetWidth || 320), bh = tip.offsetHeight || 80;
        tip.style.left = Math.max(8, Math.min(r.left, window.innerWidth - bw - 8)) + 'px';
        tip.style.top = Math.max(8, b.top - bh - 8) + 'px';
        tip.setAttribute('data-held', '1');
        return;
      }
      // A control in a panel marked data-tip-under (the size's) opens its hint under the whole panel, over
      // none of it, or above it where there is no room.
      var under = el.closest ? el.closest('[data-tip-under]') : null;
      if (under) {
        var u = under.getBoundingClientRect(), uh = tip.offsetHeight || 80;
        tip.style.left = Math.max(8, Math.min(u.left, window.innerWidth - Math.min(320, tip.offsetWidth || 320) - 8)) + 'px';
        tip.style.top = (u.bottom + 4 + uh <= window.innerHeight ? u.bottom + 4 : Math.max(8, u.top - uh - 4)) + 'px';
        tip.setAttribute('data-held', '1');
        return;
      }
      tip.removeAttribute('data-held');
      // Keep tooltip inside viewport, prefer below-right of cursor
      var tw = 320, th = tip.offsetHeight || 80;
      var tx = x + 14;
      var ty = y + 14;
      if (tx + tw > window.innerWidth  - 8) tx = x - tw - 8;
      if (ty + th > window.innerHeight - 8) ty = y - th - 8;
      tip.style.left = Math.max(8, tx) + 'px';
      tip.style.top  = Math.max(8, ty) + 'px';
    }

    function hideTip() { tip.style.display = 'none'; if (line) line.hidden = true; }

    // Strip all existing title attributes at init time
    document.querySelectorAll('[title]').forEach(stripTitle);

    // Watch for dynamically-added elements (dynamic UI, voice bar shown/hidden, modals)
    // so they never show a native browser tooltip alongside the rich one.
    var obs = new MutationObserver(function(mutations) {
      mutations.forEach(function(m) {
        if (m.type === 'attributes') { stripTitle(m.target); return; }
        m.addedNodes.forEach(function(node) {
          if (node.nodeType !== 1) return;
          stripTitle(node);
          node.querySelectorAll('[title]').forEach(stripTitle);
        });
      });
    });
    obs.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['title'] });

    // [data-tip-desc] and the form controls too (2026-10-23): a text box, a list or
    // a clickable card that carries only its hint showed nothing on hover or focus.
    var SELECTOR = '[data-native-title],[data-tip-title],[data-tip],[data-tip-desc],[aria-label],button,a,[role="button"],input:not([type="hidden"]),select,textarea';
    // A control marked data-no-tip (or inside one) explains itself and shows no hint: the chat's
    // Þ, whose hover opens the expanded pill at once, and the reactions (2026-10-22, native shows
    // none on either), where a hint would only cover what just opened.
    // A hint opens where the pointer rests or where the keyboard lands (docs/design/ui-system.md
    // "Hints"), never from a press (GitHub issue 57: on /chat/read the click on a channel tab
    // focused it, the focus opened the tab's hint under it, and the hint stayed over the posts).
    // A press closes the hint; the focus a press gives (a click or a tap) opens none, the pointer
    // having had its hint while it rested there, until a key is pressed again; and a finger rests
    // nowhere, so the mouse events a phone makes up after a tap open none either.
    // It starts true: a box the page itself puts the cursor in opens none either, before any key
    // (2026-12-22: on a phone the welcome step's name box covered its own Join button).
    var pressed = true, touched = false;
    document.addEventListener('pointerdown', function(e) {
      pressed = true;
      touched = e.pointerType === 'touch' || e.pointerType === 'pen';
      hideTip();
    }, true);
    document.addEventListener('keydown', function() { pressed = false; }, true);
    // A real mouse moving again (a laptop with a touch screen) has its hints back; the mouse events
    // a phone makes up after a tap come with no pointer events of their own.
    document.addEventListener('pointermove', function(e) { if (e.pointerType === 'mouse') touched = false; }, true);
    document.addEventListener('mouseover', function(e) {
      if (touched) return;
      var el = e.target.closest(SELECTOR);
      if (!el) return;
      if (el.closest('[data-no-tip]')) { hideTip(); return; }
      // A dialog's dark backdrop says what pressing IT does, so its hint shows on
      // the backdrop itself, never over the dialog it holds (2026-10-23: hovering
      // empty space inside the Market's form showed "press outside to close").
      var cls = (el.getAttribute && el.getAttribute('class')) || '';
      if (el !== e.target && /overlay|backdrop/i.test((el.id || '') + ' ' + cls)) { hideTip(); return; }
      showFor(el, e.clientX || 8, e.clientY || 8);
    });
    document.addEventListener('mousemove', function(e) {
      if (tip.style.display !== 'block') return;
      if (tip.getAttribute('data-held') === '1') return; // a hint above a bar stays put
      var tw = 320, th = tip.offsetHeight || 80;
      var tx = (e.clientX || 8) + 14, ty = (e.clientY || 8) + 14;
      if (tx + tw > window.innerWidth  - 8) tx = (e.clientX || 8) - tw - 8;
      if (ty + th > window.innerHeight - 8) ty = (e.clientY || 8) - th - 8;
      tip.style.left = Math.max(8, tx) + 'px';
      tip.style.top  = Math.max(8, ty) + 'px';
    });
    document.addEventListener('mouseout', function(e) {
      if (e.target && e.target.closest && e.target.closest(SELECTOR)) hideTip();
    });
    document.addEventListener('focusin', function(e) {
      if (pressed) return; // the focus a press gave (GitHub issue 57)
      var el = e.target.closest(SELECTOR);
      if (!el) return;
      if (el.closest('[data-no-tip]')) { hideTip(); return; }
      var r = el.getBoundingClientRect();
      showFor(el, r.left + 8, r.bottom + 8);
    });
    document.addEventListener('focusout', hideTip);
    document.addEventListener('scroll', hideTip, true);
  }

  setTimeout(initRichTooltips, 0);

  // ── Setting descriptions follow the hint mode (2026-10-22) ──
  // A Settings row (.setting-row) carries its plain-language description under
  // its name (.setting-label span), as the desktop app's Settings page does.
  // That description is also the hover hint of the row's controls and of its
  // name, so it shows wherever the pointer rests. It opens under the row with
  // the small ? at the end of its line (`.s-more`, CSS in the shell styles).
  function openWords(e) {
    var b = e.currentTarget, open = b.parentNode.classList.toggle('s-open');
    b.setAttribute('aria-expanded', String(open));
  }
  var named = 0;
  function addMore(row, name, title, words) {
    if (!name || row.querySelector(':scope > .s-more')) return;
    var b = document.createElement('button'), mark = document.createElement('i');
    b.type = 'button';
    b.className = 's-more';
    b.setAttribute('aria-expanded', 'false');
    b.setAttribute('aria-label', navWord('settings.more.about_this'));
    b.setAttribute('data-i18n-aria-label', 'settings.more.about_this');
    // Read out with the setting's own name, in whatever language both are in now.
    if (!name.id) name.id = 's-name-' + (++named);
    b.id = name.id + '-more';
    b.setAttribute('aria-labelledby', b.id + ' ' + name.id);
    b.setAttribute('data-tip-title', title);
    b.setAttribute('data-tip-desc', words);
    mark.textContent = '?';
    b.appendChild(mark);
    b.addEventListener('click', openWords);
    row.appendChild(b);
  }
  function initSettingHints(root) {
    (root || document).querySelectorAll('.setting-row').forEach(function (row) {
      var label = row.querySelector('.setting-label');
      if (!label) return;
      // Its name: the words, or a switch's words that are its label (2026-12-20).
      var name = label.querySelector('strong, label');
      var desc = label.querySelector(':scope > span:not([role="status"])');
      var words = desc ? (desc.textContent || '').trim() : '';
      if (!words) return;
      var title = name ? (name.textContent || '').trim() : '';
      addMore(row, name, title, words);
      if (name && !name.hasAttribute('data-tip-desc')) {
        name.setAttribute('data-tip-title', title);
        name.setAttribute('data-tip-desc', words);
      }
      row.querySelectorAll('input:not([type="hidden"]), select, textarea, button').forEach(function (c) {
        if (c.hasAttribute('data-tip-desc') || c.hasAttribute('data-no-tip')) return;
        if (title && !c.hasAttribute('aria-label') && !c.hasAttribute('data-tip-title')) c.setAttribute('data-tip-title', title);
        c.setAttribute('data-tip-desc', words);
      });
    });
  }
  // Rows a page's script writes later have their ? too.
  function watchRows() {
    var page = document.querySelector('.s-main'), due = false;
    if (!page || !window.MutationObserver) return;
    new MutationObserver(function () {
      if (due) return;
      due = true;
      setTimeout(function () { due = false; initSettingHints(page); }, 0);
    }).observe(page, { childList: true, subtree: true });
  }

  /** A group's notes (the paragraphs in its card) behind a ? beside its title, as a setting's words are. */
  function initGroupNotes() {
    document.querySelectorAll('.settings-group-title').forEach(function (title) {
      var group = title.nextElementSibling;
      if (!group || !group.classList.contains('settings-group')) return;
      var notes = group.querySelectorAll(':scope > p.section-desc');
      if (!notes.length) return;
      var head = document.createElement('div');
      head.className = 's-titled';
      title.parentNode.insertBefore(head, title);
      head.appendChild(title);
      addMore(head, title, title.textContent.trim(), notes[0].textContent.trim());
    });
  }
  window.hosApplySettingHints = initSettingHints;
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', function () { initSettingHints(); initGroupNotes(); watchRows(); });
  else setTimeout(function () { initSettingHints(); initGroupNotes(); watchRows(); }, 0);

  // ── Fix external links for Tauri desktop app ──
  // target="_blank" doesn't work in Tauri's single webview; window.open() opens system browser
  document.body.addEventListener('click', function(e) {
    var link = e.target.closest('a[href]');
    if (!link) return;
    var href = link.getAttribute('href');
    if (href && (href.startsWith('http://') || href.startsWith('https://')) && link.target === '_blank') {
      e.preventDefault();
      window.open(href, '_blank');
    }
  });

  function isInActiveVoiceRoom() {
    return !!(window._currentRoomId && window._roomLocalStream);
  }

  // ── Voice Room Navigation Guard ──
  // Navigating away from /chat while in a voice channel would destroy WebSocket
  // and WebRTC connections. Warn the user or open in a webview tab instead.
  document.querySelector('.hub-nav').addEventListener('click', function(e) {
    if (e.target.closest('.mobile-menu-btn')) return;

    const link = e.target.closest('a[href]');
    if (!link) return;
    const href = link.getAttribute('href');

    if (location.pathname === '/chat' && isInActiveVoiceRoom() && href !== '/chat') {
      e.preventDefault();
      var title = (link.getAttribute('data-tip-title') || link.textContent || href).trim();
      if (typeof openWebviewTab === 'function') {
        openWebviewTab(href, title);
      } else {
        if (confirm(navWord('nav.leave_voice'))) location.href = href;
      }
    }
    // All other nav clicks: let the browser do a normal full-page navigation.
    // Every page is a standalone HTML file, no SPA routing needed.
  });

  // ── Inject Footer ──
  // The toggle button lives INSIDE the footer so it slides with the panel
  // (position:absolute, top:-28px). This fixes the gap between the tab and
  // the panel that appeared when the footer was open in the old design.
  //
  // FOLDED OR OPEN AS IT WAS LEFT, FROM THE START (2026-12-20): a new visitor's footer is built
  // folded and one the person opened is built open, so it never stands over the page while the page
  // loads. It was built open and folded a moment later, on a timer, and on a phone its band (151 px at
  // 412 wide) lay over the bottom of the page until then, longest where the page had most to do.
  var footerFolded = true;
  try { var keptFold = localStorage.getItem('footer_collapsed'); if (keptFold !== null) footerFolded = keptFold === 'true'; } catch (e) { /* storage blocked: folded */ }
  var footerEl = document.createElement('footer');
  footerEl.className = footerFolded ? 'site-footer collapsed' : 'site-footer';
  footerEl.id = 'site-footer';
  // footer needs overflow:visible so the absolute toggle can peek above it
  footerEl.style.overflow = 'visible';
  footerEl.innerHTML =
    '<button class="footer-toggle" id="footer-toggle" data-i18n-aria-label="footer.toggle" aria-label="Links and version" data-i18n-tip="footer.toggle_hint" data-tip-desc="Shows or hides the links at the foot of the page, and the app\'s version." aria-expanded="' + !footerFolded + '">' + (footerFolded ? '▲' : '▼') + '</button>' +
    '<div class="footer-content" id="footer-content">' +
      // The licence (2026-11-14, LICENSING.md): the code AGPL-3.0-or-later, the Library and docs CC BY-SA
      // 4.0, the data CC0 (it was CC0 for everything before). The name span is what the desktop app
      // rewrites with its version below, so the licence link keeps its words and its hint.
      '<span id="hos-footer-label"><span id="hos-footer-name">HumanityOS</span><span data-i18n="common.clause_separator">, </span><a href="https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md" target="_blank" data-i18n="footer.licence" data-i18n-tip="footer.licence_hint" data-tip-desc="Opens LICENSING.md on GitHub: the code is under the GNU AGPL 3.0, the Library and docs under CC BY-SA 4.0, and the data under CC0.">free and open source</a></span>' +
      '<div class="footer-links">' +
        '<a href="https://github.com/Shaostoul/Humanity" target="_blank">' + ghIcon + ' GitHub</a>' +
        // The project's own copy of the code, a pull mirror of GitHub (2026-09-29).
        '<a href="https://git.united-humanity.us/shaostoul/Humanity" target="_blank" data-i18n="footer.mirror" data-i18n-tip="footer.mirror_hint" data-tip-desc="Our own copy of the code, on our own server." style="margin-left:var(--space-lg, 12px);">Mirror</a>' +
        // What this server keeps about a visitor (2026-11-07, docs/design/privacy-notice.md): on
        // every page, because a privacy policy has to be easy to find from wherever someone is.
        '<a href="/privacy" data-i18n="footer.privacy" data-i18n-tip="footer.privacy_hint" data-tip-desc="Opens the privacy page: what this server keeps about you, for how long, and how to erase it." style="margin-left:var(--space-lg, 12px);">Privacy</a>' +
        // What is never allowed and how to report it (2026-11-20, docs/legal/content-policy.md, in the
        // Library): beside Privacy and for the same reason, a policy has to be one press away from
        // wherever someone is when they need it; the footer is on every page, the privacy page is one.
        '<a href="/library#content-policy" data-i18n="footer.content_policy" data-i18n-tip="footer.content_policy_hint" data-tip-desc="Opens the content policy in the Library: what is never allowed on HumanityOS servers, how to report it, and what a server\'s operator does about a report." style="margin-left:var(--space-lg, 12px);">Content policy</a>' +
        '<a href="#" id="hos-take-tour" data-i18n="tour.settings_start" data-i18n-tip="tour.settings_tour_hint" style="margin-left:var(--space-lg, 12px);font-size:0.72rem;">Take the tour</a>' +
      '</div>' +
    '</div>';
  document.body.appendChild(footerEl);

  // ── Webview Tab System ──
  // Desktop app: uses native Tauri webview panels (real browser, no iframe restrictions)
  // Web browser: opens external links in new tabs (iframes blocked by most sites)
  var webviewTabs = {};
  var webviewCounter = 0;
  var activeWebviewTab = null;
  var NAV_HEIGHT = 42; // px, height of the hub-nav bar

  /** Check if Tauri native webview API is available. */
  function hasTauriWebview() {
    return !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
  }

  window.openWebviewTab = function(url, title) {
    // Check if already open with this URL
    for (var id in webviewTabs) {
      if (webviewTabs[id].url === url) { switchWebviewTab(id); return; }
    }

    // Web browser fallback: open in new tab
    if (!hasTauriWebview()) {
      window.open(url, '_blank');
      return;
    }

    var tabId = 'browser-' + (++webviewCounter);
    webviewTabs[tabId] = { url: url, title: title || new URL(url).hostname || url };

    // Create the native webview via Tauri command
    var w = window.innerWidth;
    var h = window.innerHeight - NAV_HEIGHT;

    window.__TAURI__.core.invoke('open_browser_webview', {
      label: tabId,
      url: url,
      x: 0,
      y: NAV_HEIGHT,
      width: w,
      height: h
    }).then(function() {
      activeWebviewTab = tabId;
      // Hide the main page content so the webview is visible
      var pageApp = document.getElementById('page-app') || document.getElementById('chat-screen');
      if (pageApp) pageApp.style.display = 'none';
      renderWebviewTabBar();
    }).catch(function(err) {
      console.error('Failed to open browser webview:', err);
      delete webviewTabs[tabId];
      // Fallback: open in system browser
      window.__TAURI__.core.invoke('open_external_url', { url: url }).catch(function() {});
    });
  };

  function switchWebviewTab(tabId) {
    if (!hasTauriWebview()) return;
    // For native webviews, we just track which is active, Tauri handles visibility
    // TODO: when multi-tab is fully supported, hide/show webviews here
    activeWebviewTab = tabId;
    renderWebviewTabBar();
  }

  window.closeWebviewTab = function(tabId) {
    if (hasTauriWebview()) {
      window.__TAURI__.core.invoke('close_browser_webview', { label: tabId }).catch(function(err) {
        console.warn('close_browser_webview failed:', err);
      });
    }
    delete webviewTabs[tabId];
    if (activeWebviewTab === tabId) {
      var keys = Object.keys(webviewTabs);
      activeWebviewTab = keys.length > 0 ? keys[keys.length - 1] : null;
    }
    // If no more tabs, show the main content again
    if (Object.keys(webviewTabs).length === 0) {
      var pageApp = document.getElementById('page-app') || document.getElementById('chat-screen');
      if (pageApp) pageApp.style.display = '';
    }
    renderWebviewTabBar();
  };

  window.webviewNavigate = function(tabId, url) {
    if (!hasTauriWebview()) return;
    webviewTabs[tabId].url = url;
    window.__TAURI__.core.invoke('navigate_browser_webview', { label: tabId, url: url }).catch(function(err) {
      console.error('navigate failed:', err);
    });
    renderWebviewTabBar();
  };

  // Resize browser webviews when window resizes
  window.addEventListener('resize', function() {
    if (!hasTauriWebview()) return;
    var w = window.innerWidth;
    var h = window.innerHeight - NAV_HEIGHT;
    for (var id in webviewTabs) {
      window.__TAURI__.core.invoke('resize_browser_webview', {
        label: id, x: 0, y: NAV_HEIGHT, width: w, height: h
      }).catch(function() {});
    }
  });

  function renderWebviewTabBar() {
    var bar = document.getElementById('webview-tabs-bar');
    if (!bar) return;
    var keys = Object.keys(webviewTabs);
    if (keys.length === 0) { bar.style.display = 'none'; return; }
    bar.style.display = 'flex';
    bar.innerHTML = '';
    keys.forEach(function(id) {
      var tab = webviewTabs[id];
      var btn = document.createElement('button');
      btn.style.cssText = 'display:flex;align-items:center;gap:var(--space-sm);padding:var(--space-xs) var(--space-lg);border-radius:var(--radius-sm);border:1px solid ' + (id===activeWebviewTab?'var(--accent)':'var(--border)') + ';background:' + (id===activeWebviewTab?'var(--accent-dim)':'transparent') + ';color:' + (id===activeWebviewTab?'var(--accent)':'var(--text-muted)') + ';font-size:0.72rem;cursor:pointer;white-space:nowrap;font-family:inherit;';
      var titleText = (tab.title||'Tab');
      if (titleText.length > 24) titleText = titleText.substring(0, 24) + '…';
      btn.innerHTML = '<span>' + titleText + '</span><span ' + hosOn.attr('click', 'event.stopPropagation();closeWebviewTab(' + hosArg(id) + ')') + ' style="margin-left:var(--space-sm);color:var(--danger,#e55);font-weight:700;cursor:pointer;">✕</span>';
      btn.onclick = function() { switchWebviewTab(id); };
      bar.appendChild(btn);
    });
  }

  // ── Clickable cards answer the keyboard ──
  // A card or a row that is not a <button> but says role="button" with a tabindex
  // (a note in the list, a quest, a validator) opens with Enter or Space, as a
  // button does (WCAG 2.1.1; the accessibility audit, docs/design/wcag-audit-2026-10-23.md).
  // One that answers its own keys (a data-on-keydown, a glossary word) is left to them.
  document.addEventListener('keydown', function (e) {
    if (e.defaultPrevented || (e.key !== 'Enter' && e.key !== ' ')) return;
    var el = e.target;
    if (!el || !el.getAttribute || el.getAttribute('role') !== 'button') return;
    if (/^(BUTTON|A|INPUT|SELECT|TEXTAREA|SUMMARY)$/.test(el.tagName)) return;
    if (el.hasAttribute('data-on-keydown') || el.hasAttribute('data-term')) return;
    e.preventDefault();
    el.click();
  });

  // ── The footer's fold, and the room the page keeps for it (2026-12-20) ──
  // Its tab folds and opens it, and the choice is kept (footer_collapsed). While it is open the page
  // keeps room for it as it does for the strip: --hos-foot-h is its height (0px folded), part of
  // --hos-bottom-h (the CSS above), which every page's end, window-tall box and element standing at
  // the bottom keeps clear. The height follows the footer's own (its links wrap on a narrow window).
  (function footerFold() {
    var btn = footerEl.querySelector('#footer-toggle');
    function keepRoom() {
      var h = footerFolded ? 0 : Math.ceil(footerEl.getBoundingClientRect().height);
      document.documentElement.style.setProperty('--hos-foot-h', h + 'px');
    }
    function setFolded(folded) {
      footerFolded = folded;
      footerEl.classList.toggle('collapsed', folded);
      btn.textContent = folded ? '▲' : '▼'; // up: open it; down: fold it
      btn.setAttribute('aria-expanded', String(!folded));
      try { localStorage.setItem('footer_collapsed', String(folded)); } catch (e) { /* storage blocked */ }
      keepRoom();
    }
    btn.addEventListener('click', function () { setFolded(!footerFolded); });
    keepRoom();
    if (window.ResizeObserver) new ResizeObserver(keepRoom).observe(footerEl);
    else window.addEventListener('resize', keepRoom);
  })();

  // ── The service worker (skip in Tauri, local files, no caching) ──
  // The only registration on the site (BUG-545): /sw.js, at the root, so its scope covers every
  // page (web/sw.js says why). Once it is in charge it is told the website's reuse switch
  // (localStorage humanity_no_reuse = "1"), which a worker cannot read, so it keeps nothing while
  // the switch is on.
  if ('serviceWorker' in navigator && !window.__TAURI__) {
    window.addEventListener('load', function () {
      navigator.serviceWorker.register('/sw.js').then(function (reg) {
        console.log('[SW] Registered, scope:', reg.scope);
        return navigator.serviceWorker.ready;
      }).then(function (reg) {
        var off = false;
        try { off = localStorage.getItem('humanity_no_reuse') === '1'; } catch (e) { /* storage blocked: reuse stays on */ }
        if (reg.active) reg.active.postMessage({ type: 'reuse', off: off });
      }).catch(function (e) {
        console.warn('[SW] Registration failed:', e);
      });
    });
  }

  // ── Help button and panel: the single tutorial entry point ──
  // Anchored to the top right of every page. It reads "?" when closed and "X"
  // when open, inside a fixed-size box, so the button never moves between
  // states: you close it with the exact pixel you opened it with.
  //
  // This REPLACES the old shortcut overlay, which carried a literal array of
  // shortcuts inside this file (against the infinite-of-x rule) and advertised
  // a Ctrl+K command palette that data/keybindings/web.json records as never
  // implemented. Everything here is data driven instead: the prose comes from
  // data/help/topics.json (shared with the native app) and the keys come from
  // data/keybindings/web.json (the same registry Settings > Keybindings edits),
  // so neither can drift from what the app actually does.
  //
  // It is also where the onboarding tour now lives. The tour used to start
  // itself two seconds after load, and its full-viewport overlay swallowed the
  // first click anywhere on the page. Nothing opens now unless someone asks.
  //
  // Deliberately NOT a modal: no backdrop and no click blocking, so the page
  // stays usable with the panel open. That is the whole difference between a
  // helper and a popup.
  (function initHelpPanel() {
    var isOpen = false;
    var btn = null;
    var panel = null;
    var keybindGroups = [];

    var CSS =
      '#hos-help-toggle{position:fixed;z-index:calc(var(--z-menu-1) + 1);width:38px;height:38px;' +
        'border-radius:50%;display:flex;align-items:center;justify-content:center;' +
        'background:var(--bg-card,#161616);border:1px solid var(--border,#333);' +
        'color:var(--text-muted,#999);font-size:1rem;font-weight:700;line-height:1;' +
        'cursor:pointer;font-family:inherit;padding:0;' +
        'transition:color .15s,border-color .15s;}' +
      '#hos-help-toggle:hover,#hos-help-toggle[aria-expanded="true"]' +
        '{border-color:var(--accent,#ed8c24);color:var(--accent,#ed8c24);}' +
      '#hos-help-panel{position:fixed;z-index:var(--z-menu-1-drop);width:min(360px,calc(100vw - 20px));' +
        'max-height:min(70vh,620px);overflow-y:auto;background:var(--bg-card,#161616);' +
        'border:1px solid var(--border,#333);border-left:3px solid var(--accent,#ed8c24);' +
        'border-radius:var(--radius-lg,10px);box-shadow:0 12px 40px rgba(0,0,0,.5);' +
        'padding:18px;color:var(--text,#e0e0e0);font-family:inherit;}' +
      '#hos-help-panel h2{font-size:.7rem;font-weight:700;letter-spacing:.1em;' +
        'text-transform:uppercase;color:var(--text-muted,#888);margin:0 0 14px;}' +
      '#hos-help-panel h3{font-size:.92rem;font-weight:700;color:var(--text,#fff);' +
        'margin:0 0 6px;}' +
      '#hos-help-panel .hos-help-sec{margin-bottom:18px;}' +
      '#hos-help-panel p{font-size:.85rem;line-height:1.6;color:var(--text-muted,#bbb);' +
        'margin:0 0 8px;}' +
      '#hos-help-panel strong{color:var(--text,#fff);}' +
      '#hos-help-panel table{width:100%;border-collapse:collapse;}' +
      '#hos-help-panel td{padding:4px 0;font-size:.78rem;vertical-align:top;}' +
      '#hos-help-panel td.k{font-family:monospace;color:var(--accent,#ed8c24);' +
        'white-space:nowrap;padding-right:12px;}' +
      '#hos-help-panel td.d{color:var(--text-muted,#bbb);}' +
      '#hos-help-panel .hos-help-act{display:block;width:100%;text-align:left;' +
        'background:transparent;border:1px solid var(--border,#333);' +
        'border-radius:var(--radius,6px);color:var(--text,#e0e0e0);padding:9px 12px;' +
        'font-size:.82rem;font-family:inherit;cursor:pointer;margin-top:8px;' +
        'transition:border-color .15s;}' +
      '#hos-help-panel .hos-help-act:hover{border-color:var(--accent,#ed8c24);}' +
      '@media (max-width:600px){#hos-help-panel{width:calc(100vw - 20px);}' +
        // 44px is the iOS/Android minimum touch target. The desktop 38px box
        // is comfortable with a mouse but too small for a thumb, and this is
        // the control someone reaches for precisely when they are stuck.
        '#hos-help-toggle{width:44px;height:44px;}}';

    // The nav is fixed and its height changes between mobile and desktop, so
    // measure it rather than guessing an offset that would overlap on one of
    // them. Called on open and on resize.
    function place() {
      // Under the server strip on the pages that have one (/shared/server-strip.js), else under the nav.
      var nav = document.getElementById('hos-server-strip') || document.querySelector('.hub-nav');
      var top = nav ? Math.round(nav.getBoundingClientRect().bottom) + 8 : 12;
      if (btn) btn.style.top = top + 'px';
      if (btn) btn.style.right = '10px';
      if (panel) {
        panel.style.top = (top + 46) + 'px';
        panel.style.right = '10px';
      }
    }

    function normalisedPath() {
      var path = location.pathname.replace(/\/index\.html$/, '/').replace(/\.html$/, '');
      if (path.length > 1 && path.charAt(path.length - 1) === '/') path = path.slice(0, -1);
      return path === '' ? '/' : path;
    }

    // "Ctrl+KeyK" is the capture format Settings writes. Humans read "Ctrl + K".
    // What a shortcut does, by the key Settings names it with, else the registry's English.
    function bindName(bind) {
      var key = 'settings.web.shortcuts.bind.' + bind.id, w = navWord(key);
      return w === key ? (bind.label || bind.id) : w;
    }

    // Only list keys that ACTUALLY do something: a registry default, or the
    // user's own rebind. Listing keys that do nothing is the exact drift the
    // keybindings registry was created to end, so do not reintroduce it here.
    function liveShortcuts() {
      var stored = {};
      try { stored = JSON.parse(localStorage.getItem('hos_keybinds_v1')) || {}; }
      catch (e) { stored = {}; }
      var rows = [];
      keybindGroups.forEach(function (group) {
        (group.binds || []).forEach(function (bind) {
          var combo = stored[bind.id] !== undefined ? stored[bind.id] : bind.default;
          if (combo) rows.push([hosKeyName(combo), bindName(bind)]);
        });
      });
      return rows;
    }

    function keyTable(rows) {
      var html = '<table>';
      rows.forEach(function (r) {
        html += '<tr><td class="k">' + r[0] + '</td><td class="d">' + r[1] + '</td></tr>';
      });
      return html + '</table>';
    }

    function render() {
      var path = normalisedPath();
      var pages = (window.hosHelp && window.hosHelp.pages) || {};
      var ids = pages[path] || [];
      var html = '<h2>' + navWord('help.page_title') + '</h2>';

      var shown = 0;
      ids.forEach(function (id) {
        var topic = window.hosHelp.get && window.hosHelp.get(id);
        if (!topic) return;
        shown++;
        html += '<div class="hos-help-sec"><h3>' + topic.title + '</h3>' + topic.content + '</div>';
      });
      if (!shown) {
        html += '<div class="hos-help-sec"><p>' + navWord('help.no_guide') + '</p></div>';
      }

      // Escape is stated here: it is implemented a few lines below, and cannot be changed. The panel's own key is in
      // the registry with the others ("page-help").
      var rows = [['Esc', navWord('help.key_close')]];
      var live = liveShortcuts();
      html += '<div class="hos-help-sec"><h3>' + navWord('help.keyboard') + '</h3>' +
        keyTable(rows.concat(live));
      if (!live.length) {
        html += '<p style="margin-top:8px">' + navWord('help.no_shortcuts') +
          ' <a href="/settings" style="color:var(--accent)">' + navWord('nav.settings') + '</a></p>';
      }
      html += '</div>';

      html += '<div class="hos-help-sec">' +
        '<button class="hos-help-act" type="button" id="hos-help-tour">' + navWord('tour.settings_start') + '</button>' +
        '<button class="hos-help-act" type="button" id="hos-help-glossary">' + navWord('help.look_up_word') + '</button>' +
        '</div>';

      panel.innerHTML = html;

      var tourBtn = panel.querySelector('#hos-help-tour');
      if (tourBtn) {
        tourBtn.addEventListener('click', function () {
          setOpen(false);
          if (typeof window.startOnboardingTour === 'function') window.startOnboardingTour();
        });
      }
      var glossBtn = panel.querySelector('#hos-help-glossary');
      if (glossBtn) {
        glossBtn.addEventListener('click', function () {
          setOpen(false);
          if (window.hosGlossary && typeof window.hosGlossary.open === 'function') {
            window.hosGlossary.open();
          } else {
            window.location.href = '/library';
          }
        });
      }
    }

    // The button's name and hint, each with its key, so choosing a language changes them too.
    function nameButton() {
      var name = isOpen ? 'keymap.close_help' : 'help.open';
      btn.setAttribute('data-i18n-aria-label', name);
      btn.setAttribute('aria-label', navWord(name));
      btn.setAttribute('data-i18n-tip', 'help.button_hint');
      btn.setAttribute('data-tip-desc', navWord('help.button_hint'));
    }

    function setOpen(next) {
      isOpen = next;
      btn.textContent = isOpen ? 'X' : '?';
      btn.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
      nameButton();
      if (isOpen) {
        render();
        place();
        panel.style.display = 'block';
      } else {
        panel.style.display = 'none';
      }
    }

    function build() {
      var st = document.createElement('style');
      st.id = 'hos-help-panel-styles';
      st.textContent = CSS;
      document.head.appendChild(st);

      btn = document.createElement('button');
      btn.id = 'hos-help-toggle';
      btn.type = 'button';
      btn.textContent = '?';
      btn.setAttribute('aria-expanded', 'false');
      btn.setAttribute('aria-controls', 'hos-help-panel');
      nameButton();
      btn.addEventListener('click', function () { setOpen(!isOpen); });
      document.body.appendChild(btn);

      panel = document.createElement('div');
      panel.id = 'hos-help-panel';
      panel.style.display = 'none';
      panel.setAttribute('role', 'dialog');
      panel.setAttribute('data-i18n-aria-label', 'help.page_title');
      panel.setAttribute('aria-label', navWord('help.page_title'));
      document.body.appendChild(panel);

      beforePaint(place);
      window.addEventListener('resize', place);
      // Again once the page is read: the server strip, a script after this one, is on it by then.
      document.addEventListener('DOMContentLoaded', place);

      // The registry the Keyboard section reads. Offline just means the
      // universal keys are listed and nothing else, which is still correct.
      fetch('/data/keybindings/web.json')
        .then(function (r) { return r.ok ? r.json() : null; })
        .then(function (d) { if (d && Array.isArray(d.groups)) keybindGroups = d.groups; })
        .catch(function () { /* offline: universal keys only, no harm */ });

      document.addEventListener('keydown', function (e) {
        if (e.key === 'Escape' && isOpen) setOpen(false);
      });

      // Click outside closes it. The panel is not modal, so this is the only
      // dismissal besides the button and Esc, and it must never swallow the
      // click it acts on: no preventDefault here.
      document.addEventListener('click', function (e) {
        if (!isOpen) return;
        if (panel.contains(e.target) || btn.contains(e.target)) return;
        setOpen(false);
      });
    }

    if (document.body) build();
    else document.addEventListener('DOMContentLoaded', build);
  })();

  // ── Debug Overlay ──
  // Shows when Settings > Advanced > "Show Debug Panel" is enabled.
  // Displays page path, WebSocket state, identity key prefix, and SW cache version.
  (function () {
    function debugEnabled() {
      try { var s = JSON.parse(localStorage.getItem('hos_settings_v1')); return !!(s && s['debug-panel']); }
      catch (_) { return false; }
    }
    if (!debugEnabled()) return;

    var dbg = document.createElement('div');
    dbg.id = 'hos-debug-overlay';
    dbg.style.cssText = 'position:fixed;bottom:calc(48px + var(--hos-bottom-h, 0px));right:10px;z-index:var(--z-tooltip);background:rgba(0,4,0,0.93);border:1px solid #1a4a1a;border-radius:var(--radius);padding:6px 10px;font-size:11px;font-family:monospace;color:#3d3;line-height:1.6;pointer-events:none;width:210px;box-shadow:0 4px 14px rgba(0,0,0,0.5);white-space:nowrap;overflow:hidden;'; // theme-exempt: the debug overlay is a green-on-black terminal readout in both themes
    document.body.appendChild(dbg);

    var WS_LABELS = ['CONNECTING','OPEN','CLOSING','CLOSED'];
    function wsLabel(state) { return WS_LABELS[state] || '-'; }
    function wsColor(state) { return state === 1 ? '#3d3' : state === 0 ? '#fa0' : '#f55'; }
    function keyPrefix() {
      // Chat's own (chat/app.js), so on the pages that load it; '-' on the others.
      var id = typeof myIdentity !== 'undefined' ? myIdentity : null;
      return id && id.publicKeyHex ? id.publicKeyHex.slice(0, 10) + '…' : '-';
    }

    function update() {
      var ws = window.App && window.App.ws;
      var state = ws ? ws.readyState : null;
      dbg.innerHTML =
        '<b style="color:#6f6">🐛 Debug</b><br>' +
        '<span style="color:var(--text-muted)">Page: </span>' + location.pathname + '<br>' +
        '<span style="color:var(--text-muted)">WS: </span><span style="color:' + (state !== null ? wsColor(state) : 'var(--text-muted)') + '">' + (state !== null ? wsLabel(state) : '-') + '</span><br>' +
        '<span style="color:var(--text-muted)">Key: </span>' + keyPrefix() + '<br>' +
        '<span style="color:var(--text-muted)">SW: </span>humanity-v9';
    }
    update();
    setInterval(update, 2000);
  })();

  // ── Reduce motion, before the first picture ──
  // The person's choice, or the device's own while none is made (accessibility.js getReducedMotion,
  // which keeps it so after a change). ONE attribute on <html> says it to every page: no page asks the
  // device itself, or a person who chose to see things move would find half of them still (2026-12-23).
  (function () {
    var still = null;
    try { still = localStorage.getItem('a11y_reduced_motion'); } catch (e) { /* no store: the device's */ }
    if (still === 'true' || (still === null && window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches)) document.documentElement.setAttribute('data-reduced-motion', '');
  })();

  // ── Theme (light / dark) ──
  // ONE choice, the `theme` field of the humanity_settings blob, which the
  // Theme page's Color Scheme select writes:
  // dark (the default), light, or system (follow the device). Light sets
  // data-theme="light" on <html>, and theme.css's light palette does the rest.
  // Until 2026-10-19 this read a second key (hos_theme) that no control wrote
  // and the Settings select never reached, so the two disagreed.
  (function () {
    var root = document.documentElement;
    var KEY = window.HOS_STORAGE_KEY || 'humanity_settings';

    function storedTheme() {
      try {
        var s = JSON.parse(localStorage.getItem(KEY) || '{}');
        return (s && s.theme) || 'dark';
      } catch (e) { return 'dark'; }
    }
    function systemLight() {
      return !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches);
    }
    // High contrast (accessibility.js, on <body>) is a palette of its own:
    // black ground, white ink, yellow accent. It redefines only those, so under
    // the light theme the white cards would carry its white ink. While it is on,
    // it wins and the page stays dark.
    function highContrast() {
      try { return localStorage.getItem('a11y_high_contrast') === 'true'; } catch (e) { return false; }
    }

    // Apply a theme choice (or the stored one) and return what it resolved
    // to, 'light' or 'dark'. settings.js calls this from applySettings.
    window.hosApplyTheme = function (theme) {
      var t = theme || storedTheme();
      var light = t === 'light' || (t === 'system' && systemLight());
      var resolved = light && !highContrast() ? 'light' : 'dark';
      if (resolved === 'light') root.setAttribute('data-theme', 'light');
      else root.removeAttribute('data-theme');
      return resolved;
    };

    // Flip between light and dark and remember it.
    window.hosToggleTheme = function () {
      var next = root.getAttribute('data-theme') === 'light' ? 'dark' : 'light';
      try {
        var s = JSON.parse(localStorage.getItem(KEY) || '{}') || {};
        s.theme = next;
        localStorage.setItem(KEY, JSON.stringify(s));
      } catch (e) {}
      reapply();
    };

    // Re-run the whole appearance pass when settings.js is on the page (dark
    // pages and light ones have colours of their own), else just the theme.
    function reapply() {
      if (typeof window.hosApplySettings === 'function') window.hosApplySettings();
      else window.hosApplyTheme();
    }

    window.hosApplyTheme();
    // Follow the device when the choice is "system", and follow a change made
    // in another tab.
    if (window.matchMedia) {
      var mq = window.matchMedia('(prefers-color-scheme: light)');
      var onChange = function () { if (storedTheme() === 'system') reapply(); };
      if (mq.addEventListener) mq.addEventListener('change', onChange);
      else if (mq.addListener) mq.addListener(onChange);
    }
    window.addEventListener('storage', function (e) { if (e.key === KEY) reapply(); });
  })();

  // ── Update Checker ─────────────────────────────────────────────────────────
  // WHY: Light up the download button with RGB when a new version is available
  // so the user knows at a glance. Checks GitHub releases once per session.
  (function updateChecker() {
    var CURRENT_VERSION = '0.1601.0';
    var CACHE_KEY = 'hos_latest_version';
    var CACHE_TS_KEY = 'hos_latest_version_ts';
    var CHECK_INTERVAL = 30 * 60 * 1000; // 30 min

    // The unfinished-software strip reads the version from here (wipStrip below).
    window.__HOS_WEB_VERSION = CURRENT_VERSION;
    function compareVersions(a, b) {
      var pa = a.replace(/^v/, '').split('.').map(Number);
      var pb = b.replace(/^v/, '').split('.').map(Number);
      for (var i = 0; i < 3; i++) {
        if ((pa[i] || 0) < (pb[i] || 0)) return -1;
        if ((pa[i] || 0) > (pb[i] || 0)) return 1;
      }
      return 0;
    }

    function markUpdateReady(latestTag) {
      var dlTab = document.querySelector('a.tab[href="/download"]');
      if (!dlTab) return;
      dlTab.classList.add('tab-update-ready');
      dlTab.setAttribute('data-tip', 'Update Available! v' + latestTag.replace(/^v/, ''));

      // Override click: navigate to download page where the update flow lives.
      dlTab.addEventListener('click', function(e) {
        e.preventDefault();
        window.location.href = '/download';
      });
    }

    function checkUpdate() {
      // Use cached result if fresh enough.
      var cached = null, cachedTs = 0;
      try {
        cached = localStorage.getItem(CACHE_KEY);
        cachedTs = parseInt(localStorage.getItem(CACHE_TS_KEY) || '0', 10);
      } catch (e) { /* storage blocked: ask again */ }
      if (cached && (Date.now() - cachedTs) < CHECK_INTERVAL) {
        if (compareVersions(CURRENT_VERSION, cached) < 0) markUpdateReady(cached);
        return;
      }

      // This server's own list of the releases it holds (written by scripts/vps/regen-releases-manifest
      // when a release lands), never GitHub's API: that sent every visitor's address to GitHub on
      // every page (BUG-281, 2026-11-07). A server without the list simply shows no update mark.
      fetch('/releases/manifest.json')
        .then(function(r) { return r.json(); })
        .then(function(d) {
          var tag = d && d.releases && d.releases[0] && d.releases[0].tag;
          if (tag) {
            try {
              localStorage.setItem(CACHE_KEY, tag);
              localStorage.setItem(CACHE_TS_KEY, String(Date.now()));
            } catch (e) { /* storage blocked */ }
            if (compareVersions(CURRENT_VERSION, tag) < 0) {
              markUpdateReady(tag);
            }
          }
        })
        .catch(function() { /* offline or rate-limited, skip silently */ });
    }

    // Desktop app: Tauri injects __HOS_UPDATE_READY after its background check.
    // When detected, override the download button to invoke the Tauri install command
    // directly from the nav bar (no navigation to /download needed).
    function markDesktopUpdate(version) {
      var dlTab = document.querySelector('a.tab[href="/download"]');
      if (!dlTab || dlTab.classList.contains('tab-update-ready')) return;
      dlTab.classList.add('tab-update-ready');
      dlTab.setAttribute('data-tip', 'Update available, v' + version + ' (click to install)');

      // Add notification badge dot
      var badge = document.createElement('span');
      badge.className = 'tab-update-badge';
      badge.textContent = '!';
      dlTab.style.position = 'relative';
      dlTab.appendChild(badge);

      dlTab.addEventListener('click', function(e) {
        e.preventDefault();
        if (!window.__TAURI__?.core?.invoke) {
          window.location.href = '/download';
          return;
        }
        dlTab.setAttribute('data-tip', 'Downloading v' + version + '...');
        // Remove badge during install
        var b = dlTab.querySelector('.tab-update-badge');
        if (b) b.remove();

        window.__TAURI__.core.invoke('install_update')
          .then(function(v) {
            dlTab.setAttribute('data-tip', 'Installed v' + v + '! Restarting...');
            dlTab.classList.remove('tab-update-ready');
          })
          .catch(function(err) {
            dlTab.setAttribute('data-tip', 'Update failed, click to retry');
            console.error('Update install failed:', err);
          });
      });
    }

    // Show version info in footer when running in desktop app
    var footerName = document.getElementById('hos-footer-name');
    if (footerName && window.__HOS_APP_VERSION) {
      footerName.textContent = 'HumanityOS, App v' + window.__HOS_APP_VERSION +
        ' · Web v' + CURRENT_VERSION;
    }

    // Delay the check so it doesn't compete with page load.
    setTimeout(function() {
      if (window.__HOS_UPDATE_READY) {
        markDesktopUpdate(window.__HOS_UPDATE_VERSION);
      } else {
        checkUpdate(); // Web: this server's release list (BUG-281)
      }
    }, 3000);

    // Poll for late Tauri signal (its 5s check fires after our 3s timeout).
    var _hosUpdatePoll = setInterval(function() {
      if (window.__HOS_UPDATE_READY) {
        clearInterval(_hosUpdatePoll);
        markDesktopUpdate(window.__HOS_UPDATE_VERSION);
      }
    }, 2000);
    setTimeout(function() { clearInterval(_hosUpdatePoll); }, 30000);
  })();

  // ── The unfinished-software warning (2026-10-30, docs/design/app-bottom-strip.md) ──
  // The desktop app's gui/bottom_strip.rs, mirrored: one amber line fixed to the bottom of every
  // page until version 1.0, decided by the version alone (hosWipShown, the same rule as the app's
  // wip_shown; scripts/tests/wip-strip-web.test.js runs both on one list of versions). The words
  // are data/i18n/en.json's wip.* keys, the English already in the markup so the page reads before
  // any other script finishes (another language replaces it through i18n.js). The footer sits on
  // top of it through --hos-wip-h, and the spacer at the end of the page (bottomSpacer, below) keeps
  // the page's last line, and the chat's message box, clear of it. Nothing runs after it is built but
  // a resize watch.
  //
  // MUTED FOR A WHILE (2026-11-02, the desktop's gui/bottom_strip/mute.rs mirrored; the operator:
  // "mute for this session, one day, one week"): its Mute offers the choices of
  // data/gui/wip_mute.json, fetched when the menu opens. A mute holds only on the version it was
  // made on and before its time (hosWipMuted, the app's rule, both run on
  // scripts/tests/fixtures/wip-mute-cases.json). This session's is kept in sessionStorage (gone when
  // the tab closes), a day's or a week's in localStorage under hos_wip_mute, every read and write in
  // try/catch, so a blocked storage just means the bar shows. Muted, the strip is hidden and
  // --hos-wip-h is 0px, so nothing standing on it is left over a gap. The front page and the
  // warning's own Library page show it whatever the mute (the desktop's title screen and its page).
  // window.hosWipMute is how Settings > Notifications > Muted reads and changes it.
  function hosWipShown(version) {
    var v = String(version == null ? '' : version).trim().replace(/^v+/, '').split('+')[0];
    var dash = v.indexOf('-');
    var core = dash >= 0 ? v.slice(0, dash) : v;
    var preRelease = dash >= 0 && v.slice(dash + 1) !== '';
    var major = core.split('.')[0];
    // A version it cannot read shows the warning: failing toward the warning is the safe way.
    if (!/^[0-9]+$/.test(major)) return true;
    return Number(major) < 1 || preRelease;
  }
  window.hosWipShown = hosWipShown;
  // Does this kept mute hide the warning on `version` at `now` (seconds since 1970)? Only on the
  // version it was made on, and only before its whole-second `until` (a session's has none). A
  // record it cannot read is no mute.
  function hosWipMuted(mute, version, now) {
    if (!mute || typeof mute !== 'object' || Array.isArray(mute)) return false;
    if (typeof mute.version !== 'string' || mute.version === '' || mute.version !== String(version)) return false;
    if (mute.until === undefined || mute.until === null) return true;
    return Number.isInteger(mute.until) && now < mute.until;
  }
  window.hosWipMuted = hosWipMuted;
  var WIP_MUTE_KEY = 'hos_wip_mute';
  // The warning's own page in the Library (the link below goes there; the desktop's DETAILS_SLUG).
  var WIP_DETAILS_SLUG = 'unfinished-software';
  (function wipStrip() {
    var version = window.__HOS_WEB_VERSION || '';
    if (!hosWipShown(version) || document.getElementById('hos-wip-strip')) return;
    var holder = document.createElement('div');
    holder.innerHTML =
      '<div id="hos-wip-strip" class="hos-wip-strip" role="note" data-i18n-aria-label="wip.label" aria-label="Unfinished software warning">' +
        '<span class="hos-wip-sign" aria-hidden="true">\u26A0</span>' +
        '<span class="hos-wip-line" data-i18n="wip.line">Unfinished software: it can be wrong, break, or lose your work. Do not rely on it for health, safety, food or water. It comes as is, with no <span data-term="warranty">warranty</span>.</span>' +
        '<a class="hos-wip-more" href="/library#unfinished-software" data-i18n="wip.more" data-i18n-tip="wip.more_hint" data-tip-desc="Opens a page in the Library about what unfinished means here, why this bar is here, what the software does not promise, and how to report a problem.">What this means</a>' +
        '<span class="hos-wip-mute-wrap">' +
          '<button type="button" class="hos-wip-mute" aria-haspopup="menu" aria-expanded="false" aria-controls="hos-wip-menu" data-i18n="wip.mute" data-i18n-tip="wip.mute_hint" data-tip-desc="Hides this bar for a while: for this session, one day or one week. It comes back on its own when the time is up, and with every new version.">Mute</button>' +
          '<span id="hos-wip-menu" class="hos-wip-menu" role="menu" hidden></span>' +
        '</span>' +
        '<span class="hos-wip-version"></span>' +
      '</div>';
    var strip = holder.firstChild;
    var versionEl = strip.querySelector('.hos-wip-version');
    // The number alone until the words for "Version {{version}}" are here, then those words.
    function showVersion() {
      versionEl.textContent = (window.i18n && typeof window.i18n.t === 'function')
        ? window.i18n.t('wip.version', { version: version })
        : version;
    }
    showVersion();
    window.addEventListener('languagechange', showVersion);
    document.body.appendChild(strip);

    // The footer and the spacer follow the strip's real height (two lines on a narrow window), and
    // none at all while it is muted, so nothing is left standing on a stale height.
    function syncHeight() {
      var h = strip.hidden ? 0 : Math.ceil(strip.getBoundingClientRect().height);
      document.documentElement.style.setProperty('--hos-wip-h', h + 'px');
    }

    // ── Its mute ──
    var muteBtn = strip.querySelector('.hos-wip-mute');
    var menu = strip.querySelector('.hos-wip-menu');
    var expiry = 0;
    // A word by key, the shell's own English before i18n.js has run (GitHub issue 56). A mute choice's
    // words come from data (lengths()), so they have none: the menu they are in opens on a press.
    function word(key, vars) { return navWord(key, vars); }
    function wipEsc(s) {
      return String(s == null ? '' : s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
    }
    function stored(store) {
      try {
        var raw = window[store].getItem(WIP_MUTE_KEY);
        return raw ? JSON.parse(raw) : null;
      } catch (e) { return null; }
    }
    function keep(store, value) {
      try {
        if (value === null) window[store].removeItem(WIP_MUTE_KEY);
        else window[store].setItem(WIP_MUTE_KEY, JSON.stringify(value));
      } catch (e) { /* storage blocked: nothing is kept, so the bar shows */ }
    }
    // The mute in force, or null: this tab's session mute, else a day's or a week's. A record in
    // the lasting store without a time is not taken (the desktop's `kept`), so a session mute can
    // never outlive the tab.
    function inForce(now) {
      var s = stored('sessionStorage');
      if (s && typeof s === 'object' && !Array.isArray(s)) s = { version: s.version };
      if (hosWipMuted(s, version, now)) return s;
      var l = stored('localStorage');
      if (l && typeof l === 'object' && (l.until === undefined || l.until === null)) l = null;
      return hosWipMuted(l, version, now) ? l : null;
    }
    // The front page and the warning's own Library page show the bar whatever the mute.
    function alwaysHere() {
      var p = String(location.pathname || '/').replace(/\/+$/, '');
      if (p === '' || /^\/index(\.html)?$/.test(p) || /\/pages\/index\.html$/.test(p)) return true;
      if (!/(^|\/)library(\.html)?$/.test(p)) return false;
      return String(location.hash || '').replace(/^#/, '').split('/')[0] === WIP_DETAILS_SLUG;
    }
    function mutedWords(mute) {
      if (!mute) return '';
      if (!Number.isInteger(mute.until)) return word('wip.muted_session');
      var d = new Date(mute.until * 1000);
      var pad = function (n) { return (n < 10 ? '0' : '') + n; };
      var time = d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + ' ' + pad(d.getHours()) + ':' + pad(d.getMinutes());
      return word('wip.muted_until', { time: time });
    }
    // The choices, from the data file the desktop reads (each time the menu opens: nothing kept).
    // A file with a choice that is neither this session nor a time above zero offers none.
    function lengths() {
      if (typeof fetch !== 'function') return Promise.resolve([]);
      return fetch('/data/gui/wip_mute.json', { cache: 'no-cache' })
        .then(function (r) { return r.ok ? r.json() : null; })
        .then(function (j) {
          var rows = j && Array.isArray(j.mute_for) ? j.mute_for : [];
          var good = rows.every(function (c) {
            var timed = Number.isInteger(c && c.seconds) && c.seconds > 0;
            return c && typeof c.id === 'string' && typeof c.label === 'string' && typeof c.hint === 'string' && (c.session === true) !== timed;
          });
          return good ? rows : [];
        })
        .catch(function () { return []; });
    }
    // Show or hide the strip for the mute in force and this page, and say so on its Mute.
    function applyMute() {
      var now = Math.floor(Date.now() / 1000);
      var mute = inForce(now);
      strip.hidden = !!mute && !alwaysHere();
      var key = mute ? 'wip.muted' : 'wip.mute';
      var hint = mute ? 'wip.muted_hint' : 'wip.mute_hint';
      muteBtn.setAttribute('data-i18n', key);
      muteBtn.setAttribute('data-i18n-tip', hint);
      if (window.i18n && typeof window.i18n.t === 'function') {
        muteBtn.textContent = word(key);
        muteBtn.setAttribute('data-tip-desc', word(hint));
      }
      beforePaint(syncHeight);
      clearTimeout(expiry);
      if (mute && Number.isInteger(mute.until)) expiry = setTimeout(applyMute, Math.min((mute.until - now) * 1000 + 500, 2147483647));
      if (strip.hidden) closeMenu();
      try { window.dispatchEvent(new Event('hos-wip-mute')); } catch (e) { /* an old browser: Settings reads it on its own */ }
    }
    function choose(row) {
      if (!row) return;
      var now = Math.floor(Date.now() / 1000);
      if (row.session === true) {
        keep('sessionStorage', { version: version });
        keep('localStorage', null);
      } else if (Number.isInteger(row.seconds) && row.seconds > 0) {
        keep('localStorage', { until: now + row.seconds, version: version });
        keep('sessionStorage', null);
      }
      applyMute();
    }
    function showAgain() {
      keep('sessionStorage', null);
      keep('localStorage', null);
      applyMute();
    }
    function closeMenu() {
      if (menu.hidden) return;
      menu.hidden = true;
      menu.innerHTML = '';
      muteBtn.setAttribute('aria-expanded', 'false');
    }
    function openMenu() {
      lengths().then(function (rows) {
        var mute = inForce(Math.floor(Date.now() / 1000));
        var html = '';
        if (mute) {
          html += '<span class="hos-wip-menu-note">' + wipEsc(mutedWords(mute)) + '</span>' +
            '<button type="button" role="menuitem" class="hos-wip-menu-item" data-wip-again="1" data-i18n-tip="wip.show_again_hint" data-tip-desc="' + wipEsc(word('wip.show_again_hint')) + '">' + wipEsc(word('wip.show_again')) + '</button>';
        }
        rows.forEach(function (c) {
          html += '<button type="button" role="menuitem" class="hos-wip-menu-item" data-wip-choice="' + wipEsc(c.id) + '"' +
            (c.session === true ? ' data-wip-session="1"' : ' data-wip-seconds="' + c.seconds + '"') +
            ' data-i18n-tip="' + wipEsc(c.hint) + '" data-tip-desc="' + wipEsc(word(c.hint)) + '">' + wipEsc(word(c.label)) + '</button>';
        });
        if (!rows.length) html += '<span class="hos-wip-menu-note">' + wipEsc(word('wip.mute_unavailable')) + '</span>';
        menu.innerHTML = html;
        menu.hidden = false;
        // It opens leftward from Mute; on a narrow window, where the strip wraps and Mute sits near
        // the left edge, that would run off the screen, so it opens rightward there instead.
        menu.style.left = '';
        menu.style.right = '';
        if (menu.getBoundingClientRect().left < 8) {
          menu.style.right = 'auto';
          menu.style.left = '0';
        }
        muteBtn.setAttribute('aria-expanded', 'true');
        var first = menu.querySelector('button');
        if (first && typeof first.focus === 'function') first.focus();
      });
    }
    muteBtn.addEventListener('click', function () {
      if (menu.hidden) openMenu();
      else closeMenu();
    });
    menu.addEventListener('click', function (e) {
      var item = e.target && e.target.closest ? e.target.closest('[data-wip-choice], [data-wip-again]') : null;
      if (!item) return;
      if (item.hasAttribute('data-wip-again')) showAgain();
      else choose({ session: item.hasAttribute('data-wip-session'), seconds: parseInt(item.getAttribute('data-wip-seconds'), 10) });
      closeMenu();
      if (!strip.hidden && typeof muteBtn.focus === 'function') muteBtn.focus();
    });
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && !menu.hidden) {
        closeMenu();
        if (typeof muteBtn.focus === 'function') muteBtn.focus();
      }
    });
    document.addEventListener('click', function (e) {
      if (!menu.hidden && e.target && !strip.contains(e.target)) closeMenu();
    });
    // Another tab muted or unmuted it, the Library opened another document, or the words arrived.
    window.addEventListener('storage', function (e) { if (!e || e.key === null || e.key === WIP_MUTE_KEY) applyMute(); });
    window.addEventListener('hashchange', applyMute);
    window.addEventListener('popstate', applyMute);
    window.addEventListener('hos-library-doc', applyMute);
    window.addEventListener('languagechange', applyMute);
    window.hosWipMute = { inForce: function () { return inForce(Math.floor(Date.now() / 1000)); }, words: mutedWords, lengths: lengths, choose: choose, showAgain: showAgain };

    applyMute();
    if (window.ResizeObserver) new ResizeObserver(syncHeight).observe(strip);
    else window.addEventListener('resize', syncHeight);
  })();

  // ── The spacer at the end of every page ──
  // As tall as the shell's room at the bottom (--hos-bottom-h: the strip or the corners' bar, and the
  // open footer), so the page's last line, and the chat's message box, stand clear of them. On every
  // page, the warning strip or not: a finished site still has the footer (2026-12-20; it was the
  // strip's own before). It goes LAST in the page, so it waits for the page to be read: shell.js
  // runs at the top of <body>, before the page's own content exists.
  (function bottomSpacer() {
    function addSpacer() {
      if (document.querySelector('.hos-bottom-spacer')) return;
      var spacer = document.createElement('div');
      spacer.className = 'hos-bottom-spacer';
      spacer.setAttribute('aria-hidden', 'true');
      document.body.appendChild(spacer);
    }
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', addSpacer);
    else addSpacer();
  })();

  // ── Onboarding Tour ──
  // Load the tour script; it auto-starts for first-time users.
  // The page's guide, on the page (page-guide.js, docs/design/page-guides.md).
  var guideLook = document.createElement('link');
  guideLook.rel = 'stylesheet';
  guideLook.href = '/shared/page-guide.css';
  document.head.appendChild(guideLook);
  var guideScript = document.createElement('script');
  guideScript.src = '/shared/page-guide.js';
  document.head.appendChild(guideScript);

  var tourScript = document.createElement('script');
  tourScript.src = '/shared/onboarding-tour.js';
  document.head.appendChild(tourScript);

  // "Take the tour" footer link
  var takeTourLink = document.getElementById('hos-take-tour');
  if (takeTourLink) {
    takeTourLink.addEventListener('click', function(e) {
      e.preventDefault();
      if (typeof window.startOnboardingTour === 'function') {
        window.startOnboardingTour();
      }
    });
  }

  // ── Keybinding dispatcher (v0.937.2) ──
  // Executes the user's page shortcuts everywhere. The registry is
  // data/keybindings/web.json (defaults + hrefs); per-browser rebinds live in
  // localStorage hos_keybinds_v1 (written by Settings > Keybindings). Before
  // this existed the settings panel captured bindings NOTHING ran. Combo
  // format matches the capture: modifiers + e.code, e.g. "Ctrl+KeyK".
  (function initKeybinds() {
    var actions = {}; // combo -> href
    var acts = {}; // combo -> what it does on this page ("chat_box": the chat button, 13.17)
    var ACTS = { chat_box: function () { if (window.hosChatBox) window.hosChatBox.press(); }, show_names: press('.hos-corner-names'), page_help: press('#hos-help-toggle') };
    // What a key opens, its button opens: a press on one closes the other (issue 212: ? opened the names and the help).
    function press(which) { return function () { var b = document.querySelector(which); if (b) b.click(); }; }
    function rebuild(groups) {
      var stored = {};
      try { stored = JSON.parse(localStorage.getItem('hos_keybinds_v1')) || {}; } catch (e) { stored = {}; }
      actions = {};
      acts = {};
      groups.forEach(function (g) {
        (g.binds || []).forEach(function (b) {
          var combo = stored[b.id] !== undefined ? stored[b.id] : b.default;
          if (combo && b.href) actions[combo] = b.href;
          if (combo && b.act && ACTS[b.act]) acts[combo] = ACTS[b.act];
        });
      });
    }
    fetch('/data/keybindings/web.json')
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) { if (d && Array.isArray(d.groups)) rebuild(d.groups); })
      .catch(function () { /* offline: no shortcuts, no harm */ });

    document.addEventListener('keydown', function (e) {
      // Never steal keys from typing surfaces or bare keys without a target.
      var t = e.target;
      if (t && (t.closest && t.closest('input, textarea, select, [contenteditable="true"]'))) return;
      if (['Control', 'Alt', 'Shift', 'Meta'].indexOf(e.key) >= 0) return;
      var combo = '';
      if (e.ctrlKey) combo += 'Ctrl+';
      if (e.altKey) combo += 'Alt+';
      if (e.shiftKey) combo += 'Shift+';
      if (e.metaKey) combo += 'Meta+';
      combo += e.code;
      // ? is on another key on many keyboards (Shift and the key beside 0 on a German one).
      var act = acts[combo] || (e.key === '?' && acts['Shift+Slash']);
      if (act) {
        e.preventDefault();
        act();
        return;
      }
      var href = actions[combo];
      if (href) {
        e.preventDefault();
        window.location.href = href;
      }
    });
  })();

})();
