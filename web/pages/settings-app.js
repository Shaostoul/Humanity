// The web Settings page's script (pages/settings.html): preferences, theme, accessibility, keybinds, devices, notifications, wallet, Vault and backup.
// Preferences live in localStorage; the Vault (once vault.html) encrypts in the page and syncs through /api/vault/sync.
// The version in its footer line is stamped by scripts/bump-version.js.
const DEFAULTS = window.HOS_DEFAULTS || {};
const STORAGE_KEY = window.HOS_STORAGE_KEY || 'humanity_settings';

let prefs = Object.assign({}, DEFAULTS);

// crypto.js functions reference myIdentity/myName globals (set by app.js on the chat page).
// Settings loads crypto.js but not app.js, so we initialize them here from stored keys.
var myIdentity = null;
var myName = localStorage.getItem('humanity_name') || 'identity';
// Kept so settingsOpenSeed() can wait for the identity to finish loading: a
// click right after the page opens would otherwise find myIdentity still null.
var settingsIdentityReady = (async function initSettingsIdentity() {
  if (typeof getOrCreateIdentity === 'function') {
    try {
      myIdentity = await getOrCreateIdentity();
    } catch(e) {
      console.warn('Settings: could not load identity:', e);
    }
  }
})();

function loadPrefs() {
  try {
    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY));
    if (stored) Object.assign(prefs, stored);
  } catch(e) {}
}

function saveEli5Pref() {
  var s = document.getElementById('pref-show-simple');
  var e = document.getElementById('pref-show-expert');
  localStorage.setItem('hos_show_simple', s && s.checked ? '1' : '0');
  localStorage.setItem('hos_show_expert', e && e.checked ? '1' : '0');
  if (window.__hos_eli5_update) window.__hos_eli5_update();
}

function savePref() {
  // Read all inputs
  Object.keys(DEFAULTS).forEach(k => {
    const el = document.getElementById('pref-' + k);
    if (!el) return;
    if (el.type === 'checkbox') prefs[k] = el.checked;
    else prefs[k] = el.value;
  });
  localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  // Apply the colour scheme now, on this page (shell.js owns it; every other
  // page reads the same stored choice when it opens).
  if (typeof window.hosApplySettings === 'function') window.hosApplySettings();
  else if (typeof window.hosApplyTheme === 'function') window.hosApplyTheme(prefs.theme);
  // Reflect debug-panel toggle: remove instantly; enable after brief delay (shell.js needs reload to inject)
  const dbgExisting = document.getElementById('hos-debug-overlay');
  if (!prefs['debug-panel'] && dbgExisting) dbgExisting.remove();
  else if (prefs['debug-panel'] && !dbgExisting) setTimeout(() => location.reload(), 400);
}

function applyPrefs() {
  Object.keys(DEFAULTS).forEach(k => {
    const el = document.getElementById('pref-' + k);
    if (!el) return;
    if (el.type === 'checkbox') el.checked = !!prefs[k];
    else el.value = prefs[k] !== undefined ? prefs[k] : DEFAULTS[k];
  });
  // My own key's fingerprint (2026-11-21, the owner branch's fifth review, H1): the groups an owner
  // who names me asks me to read out, from here (/shared/own-fingerprint.js).
  if (window.HosOwnFingerprint) window.HosOwnFingerprint.showOnSettings();
  // Show public key if available
  try {
    const id = JSON.parse(localStorage.getItem('hos_identity'));
    if (id && id.publicKeyHex) {
      document.getElementById('pubkey-display').textContent = id.publicKeyHex.slice(0, 16) + '…' + id.publicKeyHex.slice(-8);
    }
  } catch(e) {}
  // Load ELI5 prefs
  var es = document.getElementById('pref-show-simple');
  var ee = document.getElementById('pref-show-expert');
  if (es) es.checked = localStorage.getItem('hos_show_simple') !== '0';
  if (ee) ee.checked = localStorage.getItem('hos_show_expert') === '1';
  // Load customizer values from the unified prefs store
  try {
    var iwSlider = document.getElementById('pref-icon-weight');
    if (iwSlider) {
      var iw = prefs.iconWeight != null ? prefs.iconWeight : (window.hosGetIconWeight ? hosGetIconWeight() : 3);
      iwSlider.value = iw;
      document.getElementById('icon-weight-val').textContent = iw;
    }
    var isSlider = document.getElementById('pref-icon-size');
    if (isSlider) {
      var is = prefs.iconSize != null ? prefs.iconSize : 20;
      isSlider.value = is;
      document.getElementById('icon-size-val').textContent = is + 'px'; // i18n-exempt: a unit
    }
    var fsSlider = document.getElementById('pref-font-size-slider');
    if (fsSlider) {
      var fs = prefs.fontSizePx != null ? prefs.fontSizePx : 16;
      fsSlider.value = fs;
      document.getElementById('font-size-val').textContent = fs + 'px'; // i18n-exempt: a unit
    }
    var brSlider = document.getElementById('pref-border-radius');
    if (brSlider) {
      var br = prefs.cornerRadius != null ? prefs.cornerRadius : themeNumber('--radius');
      brSlider.value = br;
      document.getElementById('border-radius-val').textContent = br + 'px'; // i18n-exempt: a unit
    }
    var cwSlider = document.getElementById('pref-content-width');
    if (cwSlider) {
      var cw = prefs.contentWidth != null ? prefs.contentWidth : 0;
      cwSlider.value = cw;
      document.getElementById('content-width-val').textContent = cw === 0 ? i18n.t('settings.web.look.width_full') : cw + 'px'; // i18n-exempt: 'px' is a unit
    }
    var lhSlider = document.getElementById('pref-line-height');
    if (lhSlider) {
      var lh = prefs.lineSpacing != null ? prefs.lineSpacing : themeNumber('--line-height');
      lhSlider.value = lh;
      document.getElementById('line-height-val').textContent = parseFloat(lh).toFixed(1);
    }
    var compactCb = document.getElementById('pref-compact');
    if (compactCb) compactCb.checked = !!prefs.compact;
    var ssSlider = document.getElementById('pref-spacing-scale');
    if (ssSlider) {
      var ss = prefs.spacingScale != null ? prefs.spacingScale : 100;
      ssSlider.value = ss;
      document.getElementById('spacing-scale-val').textContent = ss + '%';
    }
    document.getElementById('pref-success-color').value = prefs.successColour || themeValue('--success');
    document.getElementById('pref-danger-color').value = prefs.dangerColour || themeValue('--danger');
    document.getElementById('pref-warning-color').value = prefs.warningColour || themeValue('--warning');
  } catch(e) {}
  // Update accent hex display
  var accentEl = document.getElementById('pref-accent');
  var accentHex = document.getElementById('accent-hex');
  if (accentEl && accentHex) accentHex.textContent = accentEl.value;
  renderIconPreview();
}

function showSection(id) {
  document.querySelectorAll('.settings-section').forEach(el => el.classList.remove('active'));
  document.querySelectorAll('.s-nav').forEach(el => el.classList.toggle('active', el.dataset.sec === id));
  const sec = document.getElementById('sec-' + id);
  if (sec) sec.classList.add('active');
}

// The section an address names (2026-12-19): /settings#privacy opens Privacy, as the People page's
// "Your listing" and the chat's notifications link (/settings#notifications) mean it to. Until then
// the page always opened on Appearance whatever the address said. A name that is not a section is
// left alone.
function showSectionFromAddress() {
  const id = String(location.hash || '').replace(/^#/, '');
  if (/^[a-z-]+$/.test(id) && document.getElementById('sec-' + id)) showSection(id);
}
showSectionFromAddress();
window.addEventListener('hashchange', showSectionFromAddress);

// ── Accessibility bridge ──────────────────────────────────────────────────
// The Accessibility toggles used to only write into the `humanity_settings`
// blob, which NOTHING read, so they were inert. The real engine is
// shared/accessibility.js (window.a11y), loaded site-wide by shell.js. It owns
// its own localStorage keys (a11y_high_contrast / a11y_reduced_motion /
// a11y_colorblind_mode) and applies modes by toggling data-* attributes on
// <body> (theme.css has the matching rules). These bridges push the control
// state THROUGH the module so the setting both persists in the module's keys
// and takes effect instantly on this page and every other page.
function applyA11yPrefs() {
  if (!window.a11y) return;
  var hc = document.getElementById('pref-high-contrast');
  var rm = document.getElementById('pref-reduce-motion');
  var cb = document.getElementById('pref-colorblind');
  if (hc) window.a11y.setHighContrast(hc.checked);
  if (rm) window.a11y.setReducedMotion(rm.checked);
  if (cb) window.a11y.setColorblindMode(cb.value);
}

// Mirror the module's persisted state back into the controls on load, so the
// switches reflect what is actually applied (a value may have been set on a
// different page before the settings blob knew about it). Module keys are the
// source of truth for the three a11y modes.
function reflectA11yPrefs() {
  if (!window.a11y) return;
  var hc = document.getElementById('pref-high-contrast');
  var rm = document.getElementById('pref-reduce-motion');
  var cb = document.getElementById('pref-colorblind');
  if (hc) hc.checked = window.a11y.getHighContrast();
  if (rm) rm.checked = window.a11y.getReducedMotion();
  if (cb) cb.value = window.a11y.getColorblindMode();
}

// ── Language bridge ───────────────────────────────────────────────────────
// shared/i18n.js (window.i18n) is loaded site-wide by shell.js. setLanguage()
// persists the choice to `humanity_language`, sets <html lang>/<dir>, and fires
// a `languagechange` event so any i18n-aware UI re-renders. The settings blob
// also keeps a copy under `language`, but i18n's key is the one the module
// reads on every page load.
function applyLanguagePref() {
  var sel = document.getElementById('pref-language');
  if (!sel || !window.i18n || typeof window.i18n.setLanguage !== 'function') return;
  // The page is drawn again whole: much of it is built by its scripts as it loads, and those
  // words would otherwise stay in the language they were built in.
  window.i18n.setLanguage(sel.value).then(function () { window.location.reload(); }, function (e) {
    console.warn('Language switch failed:', e);
  });
}

// Reflect the stored language into the control on load. Its choices are the language files
// themselves, each by its own name (i18n.languages(), 2026-12-08), never a list written here: the
// markup holds English alone, so a new data/i18n/<code>.json appears with no change to this page.
function reflectLanguagePref() {
  var sel = document.getElementById('pref-language');
  if (!sel || !window.i18n) return;
  if (typeof window.i18n.languages === 'function') {
    window.i18n.languages().forEach(function (l) {
      if ([].some.call(sel.options, function (o) { return o.value === l.code; })) return;
      var opt = document.createElement('option');
      opt.value = l.code;
      opt.textContent = l.name;
      opt.lang = l.code;
      sel.appendChild(opt);
    });
  }
  var lang = window.i18n.getStoredLanguage();
  // Only override the control if the stored language is one of its options.
  if (lang && [].some.call(sel.options, function (o) { return o.value === lang; })) {
    sel.value = lang;
  }
  var note = document.getElementById('language-by-ai');
  if (note) note.hidden = window.i18n.madeBy() !== 'ai';
}

// ── Extra accessibility toggles (no dedicated module) ─────────────────────
// Disable RGB Effects, Large Cursor Focus, and Dyslexia-Friendly Font are
// driven by data-* attributes on <html> with CSS backing in theme.css. The
// site-wide applier lives in shell.js (window.hosApplyA11yToggles) so the
// choice takes effect on every page; here we just persist via savePref() (the
// inline handler already did) and re-run the applier so it updates instantly.
function applyExtraA11yToggles() {
  if (typeof window.hosApplyA11yToggles === 'function') window.hosApplyA11yToggles();
}

// ── Theme Customizer live updates ──
/** The shared sliders' filled part follows a value this page sets in code (theme.css .hos-slider,
 *  /shared/widgets.js; rung 4 of "The website looks like the app", 2026-12-20). */
function fillSliders() { if (window.HosWidgets) window.HosWidgets.fillAll(); }

function applyCustomizerLive() {
  fillSliders();
  var doc = document.documentElement;
  // Icon weight
  var iw = parseFloat(document.getElementById('pref-icon-weight').value);
  document.getElementById('icon-weight-val').textContent = iw;
  doc.style.setProperty('--icon-weight', iw);
  if (window.hosSetIconWeight) window.hosSetIconWeight(iw);
  // Icon size
  var is = parseInt(document.getElementById('pref-icon-size').value);
  document.getElementById('icon-size-val').textContent = is + 'px'; // i18n-exempt: a unit
  doc.style.setProperty('--icon-size', is + 'px');
  // Font size
  var fs = parseInt(document.getElementById('pref-font-size-slider').value);
  document.getElementById('font-size-val').textContent = fs + 'px'; // i18n-exempt: a unit
  doc.style.setProperty('--font-size-base', fs + 'px');
  doc.style.setProperty('font-size', fs + 'px');
  // Border radius, update all scale levels proportionally
  var br = parseInt(document.getElementById('pref-border-radius').value);
  document.getElementById('border-radius-val').textContent = br + 'px'; // i18n-exempt: a unit
  if (br === themeNumber('--radius')) {
    ['--radius', '--radius-sm', '--radius-lg'].forEach(function (v) { doc.style.removeProperty(v); });
  } else {
    doc.style.setProperty('--radius', br + 'px');
    doc.style.setProperty('--radius-sm', Math.max(1, Math.round(br * 0.5)) + 'px');
    doc.style.setProperty('--radius-lg', Math.round(br * 1.5) + 'px');
  }
  // Content width
  var cw = parseInt(document.getElementById('pref-content-width').value);
  document.getElementById('content-width-val').textContent = cw === 0 ? i18n.t('settings.web.look.width_full') : cw + 'px'; // i18n-exempt: 'px' is a unit
  doc.style.setProperty('--content-width', cw === 0 ? 'none' : cw + 'px');
  // Line height
  var lh = parseFloat(document.getElementById('pref-line-height').value);
  document.getElementById('line-height-val').textContent = lh.toFixed(1);
  if (lh === themeNumber('--line-height')) {
    doc.style.removeProperty('--line-height');
    doc.style.removeProperty('line-height');
  } else {
    doc.style.setProperty('--line-height', lh);
    doc.style.setProperty('line-height', lh);
  }
  // UI Spacing scale
  var ss = parseInt(document.getElementById('pref-spacing-scale').value);
  document.getElementById('spacing-scale-val').textContent = ss + '%';
  var scale = ss / 100;
  doc.style.setProperty('--space-xs', (0.15 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-sm', (0.3 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-md', (0.5 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-lg', (0.75 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-xl', (1.0 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-2xl', (1.5 * scale).toFixed(3) + 'rem');
  doc.style.setProperty('--space-3xl', (2.0 * scale).toFixed(3) + 'rem');
  // Compact mode
  var compact = document.getElementById('pref-compact').checked;
  if (compact) doc.setAttribute('data-compact', '');
  else doc.removeAttribute('data-compact');
  // Semantic colors
  var sc = document.getElementById('pref-success-color').value;
  var dc = document.getElementById('pref-danger-color').value;
  var wc = document.getElementById('pref-warning-color').value;
  [['--success', sc], ['--danger', dc], ['--warning', wc]].forEach(function (p) {
    if (sameColour(p[1], themeValue(p[0]))) doc.style.removeProperty(p[0]);
    else doc.style.setProperty(p[0], p[1]);
  });
  renderIconPreview();
  saveCustomizer();
}

function saveCustomizer() {
  // Persist customizer values into the unified prefs store
  prefs.iconWeight = parseFloat(document.getElementById('pref-icon-weight').value);
  prefs.iconSize = parseInt(document.getElementById('pref-icon-size').value);
  prefs.fontSizePx = parseInt(document.getElementById('pref-font-size-slider').value);
  keepIfChanged('cornerRadius', parseInt(document.getElementById('pref-border-radius').value), themeNumber('--radius'));
  prefs.contentWidth = parseInt(document.getElementById('pref-content-width').value);
  keepIfChanged('lineSpacing', parseFloat(document.getElementById('pref-line-height').value), themeNumber('--line-height'));
  prefs.compact = document.getElementById('pref-compact').checked;
  prefs.spacingScale = parseInt(document.getElementById('pref-spacing-scale').value);
  [['successColour', 'pref-success-color', '--success'], ['dangerColour', 'pref-danger-color', '--danger'], ['warningColour', 'pref-warning-color', '--warning']].forEach(function (c) {
    var v = document.getElementById(c[1]).value;
    if (sameColour(v, themeValue(c[2]))) delete prefs[c[0]]; else prefs[c[0]] = v;
  });
  localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
}

// ── The theme's own values (2026-12-19, the website looks like the app) ──
// The corners, the line spacing and the three state colours start as the theme's (theme.css, made
// from theme.ron by gen-theme-css.js), the same as the app's; a person's choice is kept only while
// it differs from the theme. Until then this page wrote its own numbers (8 px corners, 1.6 lines,
// #44aa99 and two more colours) over the theme whenever any slider here moved.

/** A variable as theme.css itself sets it (the light theme's block first while it is on), whatever
 *  a person's choices put over it. */
function themeValue(name) {
  var light = document.documentElement.getAttribute('data-theme') === 'light';
  var found = '';
  for (var i = 0; i < document.styleSheets.length; i++) {
    var sheet = document.styleSheets[i];
    if (!sheet.href || !/\/shared\/theme\.css/.test(sheet.href)) continue;
    var rules;
    try { rules = sheet.cssRules; } catch (e) { continue; }
    for (var j = 0; j < rules.length; j++) {
      var sel = rules[j].selectorText;
      if (sel !== ':root' && sel !== ':root[data-theme="light"]') continue;
      if (sel !== ':root' && !light) continue;
      var v = rules[j].style.getPropertyValue(name).trim();
      if (v && (sel !== ':root' || !found)) found = v;
    }
  }
  return found;
}
function themeNumber(name) { return parseFloat(themeValue(name)); }
function sameColour(a, b) { return String(a || '').toLowerCase() === String(b || '').toLowerCase(); }
/** Keep a choice only while it differs from the theme's. */
function keepIfChanged(key, value, theme) {
  if (value === theme || isNaN(value)) delete prefs[key]; else prefs[key] = value;
}

/** A state colour's Reset: back to the theme's (`success-color` is --success). */
function resetColor(id) {
  var el = document.getElementById('pref-' + id);
  if (el) { el.value = themeValue('--' + id.replace(/-color$/, '')); applyCustomizerLive(); }
}

function resetThemeDefaults() {
  document.getElementById('pref-icon-weight').value = 3;
  document.getElementById('pref-icon-size').value = 20;
  document.getElementById('pref-font-size-slider').value = 16;
  document.getElementById('pref-border-radius').value = themeNumber('--radius');
  document.getElementById('pref-content-width').value = 0;
  document.getElementById('pref-line-height').value = themeNumber('--line-height');
  document.getElementById('pref-spacing-scale').value = 100;
  document.getElementById('pref-success-color').value = themeValue('--success');
  document.getElementById('pref-danger-color').value = themeValue('--danger');
  document.getElementById('pref-warning-color').value = themeValue('--warning');
  document.getElementById('pref-accent').value = themeValue('--accent');
  applyCustomizerLive();
  savePref();
}

function renderIconPreview() {
  var el = document.getElementById('icon-weight-preview');
  if (!el || !window.hosIcon) return;
  var sz = parseInt(document.getElementById('pref-icon-size').value) || 20;
  var names = ['home', 'chat', 'settings', 'lock', 'bell', 'search', 'star', 'user'];
  el.innerHTML = names.map(function(n) { return hosIcon(n, sz); }).join('');
  // Update top preview strip
  var tp = document.getElementById('tp-icons');
  if (tp) tp.innerHTML = ['network','games','profile','tasklist','calendar','map'].map(function(n){ return hosIcon(n, sz); }).join(''); // i18n-exempt: icon names
}

/** The words of a sentence with an element inside it (a command in code, a phrase in bold): one key,
 *  whose {{name}} is where the element's own [data-word="name"] goes, so each language puts it
 *  where its own word order wants it. */
function putWords(id, words) {
  const el = document.getElementById(id);
  if (!el) return;
  el.replaceChildren(...words.split(/\{\{(\w+)\}\}/).map((piece, i) =>
    (i % 2 ? el.querySelector('[data-word="' + piece + '"]') || '' : piece)));
}
putWords('words-only-here', i18n.t('settings.web.security.only_here'));
putWords('words-follow', i18n.t('settings.web.server.follow_about'));
putWords('words-block', i18n.t('settings.web.server.block_about'));
putWords('words-never-see', i18n.t('settings.web.vault.never_see'));
putWords('words-back-it-up', i18n.t('settings.web.vault.how_backup'));
putWords('words-import-file', i18n.t('settings.web.vault.import_intro'));

function showSaved() {
  const btn = document.getElementById('settings-save');
  var saveIcon = window.hosIcon ? hosIcon('check', 16) : '✓';
  btn.innerHTML = saveIcon + ' ' + i18n.html('settings.web.page.saved');
  btn.style.background = 'var(--set-saved-bg)';
  setTimeout(() => {
    var icon = window.hosIcon ? hosIcon('save', 16) : '';
    btn.innerHTML = icon + ' ' + i18n.html('settings.web.page.save');
    btn.style.background = '';
  }, 1800);
  savePref();
}

async function clearAppCache() {
  // Wipe all service-worker caches and force a full network reload.
  // Fixes stale JS/HTML after a deploy, same as Ctrl+Shift+Delete.
  try {
    const names = await caches.keys();
    await Promise.all(names.map(n => caches.delete(n)));
    const regs = await navigator.serviceWorker.getRegistrations();
    await Promise.all(regs.map(r => r.unregister()));
  } catch (_) {}
  location.reload(true);
}

function loadVoicePrefs() {
  const mode = localStorage.getItem('humanity-vc-input-mode') || 'open';
  const keyCode = localStorage.getItem('humanity-vc-ptt-key') || 'KeyV';
  const sel = document.getElementById('vc-input-mode-select');
  if (sel) sel.value = mode;
  updatePttKeyDisplay(keyCode);
  togglePttKeyRow(mode);
}

function saveVoicePref() {
  const sel = document.getElementById('vc-input-mode-select');
  if (!sel) return;
  const mode = sel.value;
  localStorage.setItem('humanity-vc-input-mode', mode);
  // Sync to live voice module if open
  if (typeof window.setVcInputMode === 'function') window.setVcInputMode(mode);
  togglePttKeyRow(mode);
}

function togglePttKeyRow(mode) {
  const row = document.getElementById('ptt-key-row');
  if (row) row.style.display = mode === 'ptt' ? '' : 'none';
}

function updatePttKeyDisplay(code) {
  const disp = document.getElementById('ptt-key-display');
  if (disp) disp.textContent = (code || 'KeyV').replace(/^Key/, '').replace(/^Digit/, ''); // i18n-exempt: a key's code
}

function beginPttRebind() {
  const btn = document.getElementById('ptt-rebind-btn');
  const disp = document.getElementById('ptt-key-display');
  if (btn) { btn.textContent = i18n.t('settings.web.chat.press_key'); btn.disabled = true; }
  if (disp) disp.textContent = '?';
  function capture(e) {
    if (['Escape','Tab'].includes(e.key)) {
      document.removeEventListener('keydown', capture, true);
      loadVoicePrefs();
      if (btn) { btn.textContent = i18n.t('settings.web.chat.rebind'); btn.disabled = false; }
      return;
    }
    e.preventDefault(); e.stopPropagation();
    document.removeEventListener('keydown', capture, true);
    localStorage.setItem('humanity-vc-ptt-key', e.code);
    if (typeof window.setVcInputMode === 'function') {
      // Trigger reload of key in the voice module via a temporary hack
      // (the module reads the key on next keydown, just update display here)
    }
    updatePttKeyDisplay(e.code);
    if (btn) { btn.textContent = i18n.t('settings.web.chat.rebind'); btn.disabled = false; }
  }
  document.addEventListener('keydown', capture, true);
}

async function clearAllData() {
  if (!await holdConfirm(i18n.t('settings.web.account.clear_confirm'), { seconds: 5 })) return;
  const keys = ['hos_skills_v1','hos_quests_v1'];
  keys.forEach(k => localStorage.removeItem(k));
  // The Notes page's notes and log, sealed in their own database since BUG-534 (/shared/notes-store.js).
  try { indexedDB.deleteDatabase('humanity_notes'); } catch (e) { /* no IndexedDB here: nothing kept */ }
  alert(i18n.t('settings.web.account.cleared'));
}

function resetSettings() {
  if (!confirm(i18n.t('settings.web.account.reset_confirm'))) return;
  prefs = Object.assign({}, DEFAULTS);
  localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  applyPrefs();
}

async function exportData() {
  const keys = [
    'hos_skills_v1','hos_quests_v1',
    'hos_homes_v2','hos_home_todos','hos_home_notes',
    'humanity_settings','hos_identity','hos_profile_v1',
    'map_pins_v1','map_polygons_v1','map_home_location',
    'humanity_name','hos_dm_recent',
  ];
  const out = {};
  keys.forEach(k => {
    try { out[k] = JSON.parse(localStorage.getItem(k)); } catch(e) {}
  });
  try {
    const sealed = window.HosNotes && window.indexedDB ? await window.HosNotes.exportAllSealed(window.indexedDB) : [];
    if (sealed.length) out[NOTES_BACKUP_KEY] = sealed;
  } catch (e) { console.warn('[backup] your notes could not be read for the backup:', e); }
  const blob = new Blob([JSON.stringify(out, null, 2)], {type: 'application/json'});
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = 'humanityos-backup-' + new Date().toISOString().slice(0,10) + '.json';
  a.click();
}

// Keys an imported backup never writes (see importData). Must name the same key
// as /shared/protected.js PROTECTED_STORAGE_KEY (scripts/tests/protected-web.test.js checks).
const IMPORT_NEVER_KEYS = ['humanity_protected_setup'];

// YOUR NOTES AND LOG IN THE BACKUP, STILL SEALED (2026-12-18): since BUG-534 they are one record per
// identity in IndexedDB (/shared/notes-store.js), and that fix took them out of this backup with their
// old plain keys, so a cleared browser lost them. The backup carries every sealed record this browser
// keeps, as it is (no key is needed to copy it); an import puts them back into their own sealed store,
// never into localStorage, merging the open identity's into its own and keeping another identity's
// still sealed (HosNotes.importSealed). scripts/tests/notes-web.test.js.
const NOTES_BACKUP_KEY = 'hos_notes_sealed';

/** A backup's sealed notes taken in (HosNotes.importSealed), and the words that say what became of them. */
async function importBackupNotes(sealed) {
  if (!Array.isArray(sealed) || !sealed.length) return [];
  if (!window.HosNotes || !window.indexedDB) return [notifT('settings.backup.notes_failed')];
  const { me, key } = await window.HosNotes.here();
  const seen = new Set();
  for (const s of sealed) seen.add(await window.HosNotes.importSealed(me, key, window.indexedDB, s));
  if (seen.has('bad')) seen.add('failed'); // a record the file holds that is not one: said as not kept
  return ['merged', 'kept', 'closed', 'failed'].filter((r) => seen.has(r)).map((r) => notifT('settings.backup.notes_' + r));
}

function importData(e) {
  const file = e.target.files[0];
  if (!file) return;
  const reader = new FileReader();
  reader.onload = async function(ev) {
    try {
      const data = JSON.parse(ev.target.result);
      if (!await holdConfirm(i18n.t('settings.web.advanced.import_confirm'), { seconds: 3 })) return;
      Object.keys(data).forEach(k => {
        // The protected setup (docs/design/blocking-and-safe-mode.md 10h) is kept
        // on this device only and never exported, so a backup file can never turn
        // it off or replace its PIN: an import skips it, whatever the file says.
        if (IMPORT_NEVER_KEYS.includes(k) || k === NOTES_BACKUP_KEY) return;
        if (data[k] !== null) localStorage.setItem(k, JSON.stringify(data[k]));
      });
      const notes = await importBackupNotes(data[NOTES_BACKUP_KEY]);
      alert([i18n.t('settings.web.advanced.imported')].concat(notes).join('\n\n'));
      loadPrefs(); applyPrefs(); fillSliders();
    } catch(err) { alert(i18n.t('settings.web.advanced.import_failed')); }
  };
  reader.readAsText(file);
}

// ── Keyboard Shortcuts ──
const KEYBIND_STORAGE = 'hos_keybinds_v1';
// Keybinding registry lives in data/keybindings/web.json (infinite-of-x);
// shell.js dispatches the stored bindings globally. The literal below is only
// the offline fallback. Rebinds persist per-browser in hos_keybinds_v1.
let KEYBIND_DEFS = [
  { group: 'Navigation', binds: [
    { id: 'nav-settings', label: 'Go to Settings', default: '', href: '/settings' }, // i18n-exempt: the registry's own words, shown by key (keybindName)
  ]},
];
// The registry's words, by key: a group by its name, a shortcut by its id. One added to the file
// that has no key shows the words the file gives it.
const KEYBIND_GROUP_KEYS = { Navigation: 'settings.web.shortcuts.navigation', Chat: 'nav.chat' };
function keybindGroup(g) { const k = KEYBIND_GROUP_KEYS[g.group]; return k ? i18n.t(k) : g.group; }
function keybindName(b) { const k = 'settings.web.shortcuts.bind.' + b.id; return i18n.has(k) ? i18n.t(k) : b.label; }
fetch('/data/keybindings/web.json')
  .then(function (r) { return r.ok ? r.json() : null; })
  .then(function (d) {
    if (d && Array.isArray(d.groups) && d.groups.length) {
      KEYBIND_DEFS = d.groups;
      renderKeybinds();
    }
  })
  .catch(function () { /* offline: keep the fallback */ });

let keybinds = {};

function loadKeybinds() {
  try { keybinds = JSON.parse(localStorage.getItem(KEYBIND_STORAGE)) || {}; } catch { keybinds = {}; }
}

function saveKeybinds() {
  localStorage.setItem(KEYBIND_STORAGE, JSON.stringify(keybinds));
}

function getKeybind(id, def) { return keybinds[id] !== undefined ? keybinds[id] : def; }

function formatKey(code) {
  if (!code) return i18n.t('settings.web.shortcuts.not_set');
  return code.replace(/^Key/, '').replace(/^Digit/, '').replace(/Control/,'Ctrl');
}

function renderKeybinds() {
  const container = document.getElementById('keybind-groups');
  if (!container) return;
  container.innerHTML = KEYBIND_DEFS.map(g => `
    <h2 class="settings-group-title">${hosEsc(keybindGroup(g))}</h2>
    <div class="settings-group hos-card">
      ${g.binds.map(b => {
        const val = getKeybind(b.id, b.default);
        return `<div class="setting-row">
          <div class="setting-label">
            <strong>${hosEsc(keybindName(b))}</strong>
          </div>
          <div style="display:flex;align-items:center;gap:var(--space-md);">
            <kbd id="kb-${b.id}" style="background:var(--set-field-bg);border:1px solid var(--set-ops-border);color:var(--set-key-ink);padding:0.22rem var(--space-lg);border-radius:5px;font-family:monospace;font-size:0.82rem;min-width:60px;text-align:center;cursor:pointer;"
              ${hosOn.attr('click', `captureKeybind(${hosArg(b.id)})`)}>${hosEsc(formatKey(val))}</kbd>
            <button ${hosOn.attr('click', `clearKeybind(${hosArg(b.id)})`)} style="background:transparent;border:1px solid var(--set-line-mid);color:var(--set-quiet-ink);padding:var(--space-xs) var(--space-md);border-radius:4px;cursor:pointer;font-size:0.7rem;" title="${hosEsc(i18n.t('maps.find.clear'))}">✕</button>
          </div>
        </div>`;
      }).join('')}
    </div>
  `).join('');
}

function captureKeybind(id) {
  const kbd = document.getElementById('kb-' + id);
  if (!kbd) return;
  kbd.textContent = i18n.t('settings.web.shortcuts.press');
  kbd.style.borderColor = '#f80';
  function capture(e) {
    if (['Escape','Tab'].includes(e.key)) {
      document.removeEventListener('keydown', capture, true);
      renderKeybinds();
      return;
    }
    e.preventDefault(); e.stopPropagation();
    document.removeEventListener('keydown', capture, true);
    let combo = '';
    if (e.ctrlKey) combo += 'Ctrl+';
    if (e.altKey) combo += 'Alt+';
    if (e.shiftKey) combo += 'Shift+';
    if (e.metaKey) combo += 'Meta+';
    if (!['Control','Alt','Shift','Meta'].includes(e.key)) combo += e.code;
    keybinds[id] = combo;
    saveKeybinds();
    renderKeybinds();
  }
  document.addEventListener('keydown', capture, true);
}

function clearKeybind(id) {
  keybinds[id] = '';
  saveKeybinds();
  renderKeybinds();
}

// ── Audio & Video ──
let micTestStream = null;
let micTestAnalyser = null;
let micTestRaf = null;

// Lists the devices WITHOUT asking for the camera or microphone (2026-10-12: opening Settings
// used to ask for both at once, just to put names in these lists). Until the person allows a
// device, the browser gives no names, so each is numbered and a hint says how names appear;
// Test Mic and Preview ask for their own device and refresh the lists once allowed.
async function populateDeviceLists() {
  if (!navigator.mediaDevices || !navigator.mediaDevices.enumerateDevices) return;
  try {
    const devices = await navigator.mediaDevices.enumerateDevices();
    const hint = document.getElementById('av-names-hint');
    if (hint) hint.style.display = devices.some(d => !d.label) ? 'block' : 'none';
    // Numbers for unnamed devices, 1, 2, ... in the browser's order.
    const counter = () => { let n = 0; return () => ++n; };
    const micN = counter(), spkN = counter(), camN = counter();
    const micSel = document.getElementById('pref-mic-device');
    const spkSel = document.getElementById('pref-speaker-device');
    const camSel = document.getElementById('pref-camera-device');
    if (micSel) {
      const mics = devices.filter(d => d.kind === 'audioinput');
      micSel.innerHTML = '<option value="">' + i18n.html('settings.web.av.system_default') + '</option>' + mics.map(d =>
        `<option value="${d.deviceId}">${hosEsc(d.label || i18n.t('settings.web.av.mic_n', { n: micN() }))}</option>`
      ).join('');
      micSel.value = prefs['mic-device'] || '';
    }
    if (spkSel) {
      const spks = devices.filter(d => d.kind === 'audiooutput');
      spkSel.innerHTML = '<option value="">' + i18n.html('settings.web.av.system_default') + '</option>' + spks.map(d =>
        `<option value="${d.deviceId}">${hosEsc(d.label || i18n.t('settings.web.av.speaker_n', { n: spkN() }))}</option>`
      ).join('');
      spkSel.value = prefs['speaker-device'] || '';
    }
    if (camSel) {
      const cams = devices.filter(d => d.kind === 'videoinput');
      camSel.innerHTML = '<option value="">' + i18n.html('settings.web.av.system_default') + '</option>' + cams.map(d =>
        `<option value="${d.deviceId}">${hosEsc(d.label || i18n.t('settings.web.av.camera_n', { n: camN() }))}</option>`
      ).join('');
      camSel.value = prefs['camera-device'] || '';
    }
  } catch {}
}

async function testMic() {
  const btn = document.getElementById('mic-test-btn');
  if (micTestStream) {
    micTestStream.getTracks().forEach(t => t.stop());
    micTestStream = null;
    if (micTestRaf) cancelAnimationFrame(micTestRaf);
    document.getElementById('mic-level-bar').style.width = '0%';
    if (btn) btn.textContent = i18n.t('settings.web.av.mic_test');
    return;
  }
  try {
    const deviceId = prefs['mic-device'] || undefined;
    micTestStream = await navigator.mediaDevices.getUserMedia({
      audio: deviceId ? { deviceId: { exact: deviceId } } : true
    });
    populateDeviceLists(); // allowed now, so the browser gives the names
    const ctx = new AudioContext();
    const src = ctx.createMediaStreamSource(micTestStream);
    micTestAnalyser = ctx.createAnalyser();
    micTestAnalyser.fftSize = 256;
    src.connect(micTestAnalyser);
    const data = new Uint8Array(micTestAnalyser.frequencyBinCount);
    if (btn) btn.textContent = i18n.t('settings.web.av.mic_test_stop');
    function draw() {
      if (!micTestStream) return;
      micTestAnalyser.getByteFrequencyData(data);
      const avg = data.reduce((a, b) => a + b, 0) / data.length;
      document.getElementById('mic-level-bar').style.width = Math.min(100, avg * 1.5) + '%';
      micTestRaf = requestAnimationFrame(draw);
    }
    draw();
  } catch (e) {
    alert(i18n.t('settings.web.av.mic_failed', { error: e.message }));
  }
}

let camPreviewStream = null;
async function toggleCameraPreview() {
  const video = document.getElementById('settings-cam-preview');
  const btn = document.getElementById('cam-preview-btn');
  if (camPreviewStream) {
    camPreviewStream.getTracks().forEach(t => t.stop());
    camPreviewStream = null;
    video.style.display = 'none';
    if (btn) btn.textContent = i18n.t('notes.preview');
    return;
  }
  try {
    const deviceId = prefs['camera-device'] || undefined;
    const quality = parseInt(prefs['video-quality'] || '720');
    camPreviewStream = await navigator.mediaDevices.getUserMedia({
      video: { deviceId: deviceId ? { exact: deviceId } : undefined, height: { ideal: quality } }
    });
    populateDeviceLists(); // allowed now, so the browser gives the names
    video.srcObject = camPreviewStream;
    video.style.display = 'block';
    if (btn) btn.textContent = i18n.t('music_page.listen_stop');
  } catch (e) {
    alert(i18n.t('settings.web.av.camera_failed', { error: e.message }));
  }
}

// ── Security ──
function checkKeyProtection() {
  const el = document.getElementById('key-protection-status');
  if (!el) return;
  const hasProtected = !!localStorage.getItem('hos_key_protected');
  el.textContent = hasProtected ? '🟢 ' + i18n.t('settings.web.security.protected') : '🔴 ' + i18n.t('settings.web.security.not_protected');
  el.style.color = hasProtected ? 'var(--set-prot-ink)' : 'var(--set-err-ink-2)';
}

function checkBackupStatus() {
  // Check signals that user has backed up their identity
  var hasPassphrase = !!localStorage.getItem('hos_key_protected');
  var hasVault = !!localStorage.getItem('hos_vault_v1');
  var hasSeedDismissed = !!localStorage.getItem('hos_vault_seed_nudge_dismissed');
  var hasOnboarded = !!localStorage.getItem('humanity_onboarding_done');
  // If they completed onboarding AND have passphrase protection or vault, assume backed up
  var isBackedUp = hasPassphrase || hasVault || hasSeedDismissed;
  var warn = document.getElementById('backup-warning');
  var ok = document.getElementById('backup-ok');
  if (warn) warn.style.display = isBackedUp ? 'none' : 'block';
  if (ok) ok.style.display = isBackedUp ? 'block' : 'none';
}

// ── Storage ──
function calculateStorage() {
  const container = document.getElementById('storage-breakdown');
  if (!container) return;
  const modules = [
    { key: 'humanity_settings', label: i18n.t('nav.settings') },
    { key: 'hos_identity', label: i18n.t('settings.account.identity') },
    { key: 'hos_profile_v1', label: i18n.t('nav.profile') },
    { key: 'hos_skills_v1', label: i18n.t('skills_page.title') },
    { key: 'hos_quests_v1', label: i18n.t('quests.title') },
    { key: 'hos_homes_v2', label: i18n.t('settings.web.storage.homes') },
    { key: 'hos_keybinds_v1', label: i18n.t('settings.web.storage.keybinds') },
    { key: 'hos_system_profile', label: i18n.t('settings.web.storage.system_profile') },
    { key: 'hos_dm_recent', label: i18n.t('settings.web.storage.dm_history') },
  ];
  let totalBytes = 0;
  const rows = modules.map(m => {
    const val = localStorage.getItem(m.key);
    const bytes = val ? new Blob([val]).size : 0;
    totalBytes += bytes;
    const sizeStr = bytes < 1024 ? bytes + ' B' : (bytes / 1024).toFixed(1) + ' KB';
    return `<div style="display:flex;justify-content:space-between;padding:var(--space-sm) 0;border-bottom:1px solid var(--set-divider);font-size:0.82rem;">
      <span style="color:var(--set-soft-ink)">${hosEsc(m.label)}</span>
      <span style="color:var(--set-dim-ink-2);font-family:monospace;">${sizeStr}</span>
    </div>`;
  });
  const totalStr = totalBytes < 1024 ? totalBytes + ' B' : (totalBytes / 1024).toFixed(1) + ' KB';
  rows.push(`<div style="display:flex;justify-content:space-between;padding:var(--space-md) 0 0;font-size:0.85rem;font-weight:700;">
    <span style="color:var(--set-ink)">${i18n.html('settings.web.storage.total')}</span>
    <span style="color:var(--set-good-ink);font-family:monospace;">${totalStr}</span>
  </div>`);
  container.innerHTML = rows.join('');
}

// ── Files kept from messages (2026-10-11, docs/design/files-showcase.md, "Files on the sender's
// device and in messages, exact", part 4) ──
// The chat keeps an encrypted copy of each private file opened (/shared/kept-files.js), so it
// still opens after the server lets it go. Here: how much is kept, the cap, and Clear kept files.
function mountKeptFiles() {
  const box = document.getElementById('kept-files-box');
  if (!box || !window.HosKeptFiles) return;
  let storage = null;
  try { storage = localStorage; } catch (e) { storage = null; }
  let idb = null;
  try { idb = window.indexedDB; } catch (e) { idb = null; }
  box.replaceChildren();
  HosKeptFiles.mountControls(box, {
    document, storage, indexedDB: idb,
    confirm: (words) => (typeof holdConfirm === 'function' ? holdConfirm(words, { seconds: 2 }) : Promise.resolve(confirm(words))),
  });
}

// ── Gain/volume label updates ──
function updateRangeLabels() {
  const gainEl = document.getElementById('pref-mic-gain');
  const gainLabel = document.getElementById('mic-gain-label');
  if (gainEl && gainLabel) gainLabel.textContent = gainEl.value + '%';
  const volEl = document.getElementById('pref-speaker-vol');
  const volLabel = document.getElementById('speaker-vol-label');
  if (volEl && volLabel) volLabel.textContent = volEl.value + '%';
  // Videos (2026-11-06): the set volume shows its percent, and only with "A set volume" chosen.
  const startEl = document.getElementById('pref-video-start');
  const pctEl = document.getElementById('pref-video-start-pct');
  const pctLabel = document.getElementById('video-start-pct-label');
  const pctRow = document.getElementById('video-start-pct-row');
  if (pctEl && pctLabel) pctLabel.textContent = pctEl.value + '%';
  if (startEl && pctRow) pctRow.style.display = startEl.value === 'set' ? '' : 'none';
}

// Patch savePref to also update range labels
const _origSavePref = savePref;
savePref = function() { _origSavePref(); updateRangeLabels(); };

// Version tag
try {
  const vEl = document.getElementById('version-tag');
  if (vEl) vEl.textContent = 'HumanityOS, v0.1595.0 · ' + new Date().getFullYear(); // i18n-exempt: the name and the version, which scripts/bump-version.js stamps here
} catch(e) {}

// Inject hosIcon SVGs into action bar buttons
if (window.hosIcon) {
  document.getElementById('save-icon').innerHTML = hosIcon('save', 16);
  document.getElementById('reset-icon').innerHTML = hosIcon('refresh', 14);
} else {
  document.getElementById('settings-save').textContent = i18n.t('settings.web.page.save');
}

// ── Migration: merge old hos_settings_v1 into humanity_settings ──
(function migrateOldSettingsStore() {
  try {
    var old = localStorage.getItem('hos_settings_v1');
    if (!old) return; // nothing to migrate
    var oldData = JSON.parse(old);
    var current = JSON.parse(localStorage.getItem('humanity_settings') || '{}');
    // Merge old keys into current, old values fill gaps, don't overwrite existing
    Object.keys(oldData).forEach(function(k) {
      if (current[k] === undefined) current[k] = oldData[k];
    });
    localStorage.setItem('humanity_settings', JSON.stringify(current));
    localStorage.removeItem('hos_settings_v1');
  } catch(e) {}
})();

// ── Push Notification Preferences ──

/** Populate DND hour dropdowns with 12-hour labels */
function initDndDropdowns() {
  var startSel = document.getElementById('pref-dnd-start');
  var endSel = document.getElementById('pref-dnd-end');
  if (!startSel || !endSel) return;
  var hours = [];
  for (var h = 0; h < 24; h++) {
    var label = h === 0 ? i18n.t('settings.web.notif.hour_midnight') : h < 12 ? i18n.t('settings.web.notif.hour_am', { n: h })
      : h === 12 ? i18n.t('settings.web.notif.hour_noon') : i18n.t('settings.web.notif.hour_pm', { n: h - 12 });
    hours.push('<option value="' + h + '">' + hosEsc(label) + '</option>');
  }
  startSel.innerHTML = hours.join('');
  endSel.innerHTML = hours.join('');
}

/** Read push prefs from localStorage and apply to UI */
function loadPushPrefs() {
  var enabled = localStorage.getItem('hos_notify_enabled') === 'true';
  var dms = localStorage.getItem('hos_notify_dms') !== 'false'; // default true
  var mentions = localStorage.getItem('hos_notify_mentions') !== 'false';
  var tasks = localStorage.getItem('hos_notify_tasks') !== 'false';
  var dndEnabled = localStorage.getItem('hos_dnd_start') !== null && localStorage.getItem('hos_dnd_end') !== null;
  // The hour of "22:00" (or the older "22"); midnight is 0, not "unset".
  var hourOf = function (key, dflt) { var h = parseInt(localStorage.getItem(key), 10); return isNaN(h) ? dflt : h; };
  var dndStart = hourOf('hos_dnd_start', 22);
  var dndEnd = hourOf('hos_dnd_end', 7);

  var elEnabled = document.getElementById('pref-push-enabled');
  var elDms = document.getElementById('pref-push-dms');
  var elMentions = document.getElementById('pref-push-mentions');
  var elTasks = document.getElementById('pref-push-tasks');
  var elDnd = document.getElementById('pref-push-dnd');
  var elDndStart = document.getElementById('pref-dnd-start');
  var elDndEnd = document.getElementById('pref-dnd-end');
  // The quiet-hours exceptions (notifications rung 2): off unless the server said on.
  var elQuietFriends = document.getElementById('pref-push-quiet-friends');
  var elQuietMentions = document.getElementById('pref-push-quiet-mentions');

  if (elEnabled) elEnabled.checked = enabled;
  if (elDms) elDms.checked = dms;
  if (elMentions) elMentions.checked = mentions;
  if (elTasks) elTasks.checked = tasks;
  if (elDnd) elDnd.checked = dndEnabled;
  if (elDndStart) elDndStart.value = dndStart;
  if (elDndEnd) elDndEnd.value = dndEnd;
  if (elQuietFriends) elQuietFriends.checked = localStorage.getItem('hos_quiet_friends') === 'true';
  if (elQuietMentions) elQuietMentions.checked = localStorage.getItem('hos_quiet_mentions') === 'true';

  updatePushSubToggles(enabled);
  updateDndTimes(dndEnabled);
}

/** Enable/disable sub-toggles based on master toggle state */
function updatePushSubToggles(enabled) {
  var container = document.getElementById('push-sub-toggles');
  if (!container) return;
  var inputs = container.querySelectorAll('input[type="checkbox"]');
  inputs.forEach(function(inp) { inp.disabled = !enabled; });
  container.style.opacity = enabled ? '1' : '0.4';
  container.style.pointerEvents = enabled ? 'auto' : 'none';
}

/** Show/hide DND time selectors */
function updateDndTimes(enabled) {
  var container = document.getElementById('push-dnd-times');
  if (!container) return;
  container.style.opacity = enabled ? '1' : '0.4';
  container.style.pointerEvents = enabled ? 'auto' : 'none';
}

/** Forget this browser's push subscription, in the browser and on the server (BUG-255). The
 *  server removes it only for a request signed by the identity it belongs to, over
 *  `push_unsubscribe\n{endpoint}` then `\n{timestamp}` (getPqSignedAuth; the words are pinned in
 *  scripts/tests/fixtures/push-signing-v1.json, scripts/tests/push-subscribe-web.test.js). With no
 *  identity readable on this page nothing is sent: the server forgets the subscription by itself
 *  the first time its push service answers that it is gone. */
async function unsubscribeFromPush(sub) {
  var endpoint = sub.endpoint;
  await sub.unsubscribe();
  var auth = typeof window.getPqSignedAuth === 'function'
    ? await window.getPqSignedAuth('push_unsubscribe\n' + endpoint) : null;
  if (!auth) return;
  await fetch('/api/push/unsubscribe', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ key: auth.key, endpoint: endpoint, timestamp: auth.timestamp, sig: auth.sig })
  }).catch(function() {});
}

/** Master push toggle, subscribe or unsubscribe */
async function togglePushNotifications(enabled) {
  var statusEl = document.getElementById('push-status-msg');
  localStorage.setItem('hos_notify_enabled', enabled ? 'true' : 'false');
  updatePushSubToggles(enabled);

  if (enabled) {
    // Request notification permission
    if ('Notification' in window && Notification.permission === 'default') {
      var perm = await Notification.requestPermission();
      if (perm !== 'granted') {
        localStorage.setItem('hos_notify_enabled', 'false');
        var el = document.getElementById('pref-push-enabled');
        if (el) el.checked = false;
        updatePushSubToggles(false);
        if (statusEl) {
          statusEl.style.display = 'block';
          statusEl.textContent = i18n.t('settings.web.notif.push_denied');
          statusEl.style.color = 'var(--danger)';
        }
        return;
      }
    }
    if ('Notification' in window && Notification.permission === 'denied') {
      localStorage.setItem('hos_notify_enabled', 'false');
      var el2 = document.getElementById('pref-push-enabled');
      if (el2) el2.checked = false;
      updatePushSubToggles(false);
      if (statusEl) {
        statusEl.style.display = 'block';
        statusEl.textContent = i18n.t('settings.web.notif.push_blocked');
        statusEl.style.color = 'var(--danger)';
      }
      return;
    }

    // Try subscribing via chat-ui.js helper or direct push manager
    if (typeof window.subscribeToPush === 'function') {
      try {
        await window.subscribeToPush();
        if (statusEl) {
          statusEl.style.display = 'block';
          statusEl.textContent = i18n.t('settings.web.notif.push_on');
          statusEl.style.color = 'var(--success)';
        }
      } catch (e) {
        console.warn('Push subscribe failed:', e);
        if (statusEl) {
          statusEl.style.display = 'block';
          statusEl.textContent = i18n.t('settings.web.notif.push_failed', { error: e.message || e });
          statusEl.style.color = 'var(--warning)';
        }
      }
    } else {
      if (statusEl) {
        statusEl.style.display = 'block';
        statusEl.textContent = i18n.t('settings.web.notif.push_finish_in_chat');
        statusEl.style.color = 'var(--text-muted)';
      }
    }
  } else {
    // Unsubscribe
    try {
      if ('serviceWorker' in navigator) {
        var reg = await navigator.serviceWorker.ready;
        var sub = await reg.pushManager.getSubscription();
        if (sub) await unsubscribeFromPush(sub);
      }
    } catch (e) {
      console.warn('Push unsubscribe error:', e);
    }
    if (statusEl) {
      statusEl.style.display = 'block';
      statusEl.textContent = i18n.t('settings.web.notif.push_off');
      statusEl.style.color = 'var(--text-muted)';
    }
  }
}

/** Queue a change to the person's synced switches for their server (2026-10-30). This page has
 *  no connection of its own, so the change waits in localStorage (hos_notify_pending) and the
 *  chat sends it once its socket is accepted (chat-notify.js flushPending), as just the switches
 *  that changed: the relay keeps every switch a message leaves out. A whole set written from this
 *  page's checkboxes, which may never have heard from the server, would undo choices made on
 *  another device. */
function queueNotifChange(change) {
  var pending = {};
  try { pending = JSON.parse(localStorage.getItem('hos_notify_pending')) || {}; } catch (e) { pending = {}; }
  Object.keys(change).forEach(function (k) { pending[k] = change[k]; });
  localStorage.setItem('hos_notify_pending', JSON.stringify(pending));
  syncNotifPrefsToServer();
}

/** One of the synced switches changed (`el` names which: the three kinds, or since rung 2 the two
 *  quiet-hours exceptions): shown here, queued for the server as that switch alone. */
function savePushPref(el) {
  var field = {
    'pref-push-dms': ['dm', 'hos_notify_dms'],
    'pref-push-mentions': ['mentions', 'hos_notify_mentions'],
    'pref-push-tasks': ['tasks', 'hos_notify_tasks'],
    'pref-push-quiet-friends': ['quiet_friends', 'hos_quiet_friends'],
    'pref-push-quiet-mentions': ['quiet_mentions', 'hos_quiet_mentions']
  }[el && el.id];
  if (!field) return;
  localStorage.setItem(field[1], el.checked ? 'true' : 'false');
  var change = {};
  change[field[0]] = !!el.checked;
  queueNotifChange(change);
}

/** Save DND schedule to localStorage and sync to server */
function savePushDnd() {
  var elDnd = document.getElementById('pref-push-dnd');
  var elStart = document.getElementById('pref-dnd-start');
  var elEnd = document.getElementById('pref-dnd-end');
  var enabled = elDnd && elDnd.checked;
  updateDndTimes(enabled);

  if (enabled) {
    // "22:00", the shape the desktop writes too (2026-10-30; this page wrote "22" before, which
    // both apps still read: web/shared/notify-rules.js parseClock, src/notifications/quiet.rs).
    var hhmm = function (h) { h = parseInt(h, 10) || 0; return (h < 10 ? '0' : '') + h + ':00'; };
    localStorage.setItem('hos_dnd_start', hhmm(elStart ? elStart.value : 22));
    localStorage.setItem('hos_dnd_end', hhmm(elEnd ? elEnd.value : 7));
  } else {
    localStorage.removeItem('hos_dnd_start');
    localStorage.removeItem('hos_dnd_end');
  }
  // Both ends together, or null for none (which the relay reads as "clear the quiet hours").
  queueNotifChange({ dnd_start: localStorage.getItem('hos_dnd_start'), dnd_end: localStorage.getItem('hos_dnd_end') });
}

/** Send the queued change now when this page shares a socket that is open (window._humanityWs);
 *  otherwise the chat sends it once its socket is accepted. */
function syncNotifPrefsToServer() {
  var ws = window._humanityWs;
  if (!ws || ws.readyState !== 1) return;
  var pending = null;
  try { pending = JSON.parse(localStorage.getItem('hos_notify_pending')); } catch (e) { pending = null; }
  if (!pending || typeof pending !== 'object') return;
  var msg = { type: 'update_notification_prefs' };
  Object.keys(pending).forEach(function (k) { msg[k] = pending[k]; });
  localStorage.removeItem('hos_notify_pending');
  ws.send(JSON.stringify(msg));
}

/** Request notification preferences from the server */
function requestNotifPrefsFromServer() {
  var ws = window._humanityWs;
  if (!ws || ws.readyState !== 1) return;
  ws.send(JSON.stringify({ type: 'get_notification_prefs' }));
}

/** Handle incoming notification_prefs_data from server, update UI and localStorage */
function handleNotifPrefsData(msg) {
  if (msg.dm !== undefined) localStorage.setItem('hos_notify_dms', msg.dm ? 'true' : 'false');
  if (msg.mentions !== undefined) localStorage.setItem('hos_notify_mentions', msg.mentions ? 'true' : 'false');
  if (msg.tasks !== undefined) localStorage.setItem('hos_notify_tasks', msg.tasks ? 'true' : 'false');
  if (msg.dnd_start !== undefined && msg.dnd_start !== null) {
    localStorage.setItem('hos_dnd_start', msg.dnd_start);
  }
  if (msg.dnd_end !== undefined && msg.dnd_end !== null) {
    localStorage.setItem('hos_dnd_end', msg.dnd_end);
  }
  if (msg.dnd_start === null && msg.dnd_end === null) {
    localStorage.removeItem('hos_dnd_start');
    localStorage.removeItem('hos_dnd_end');
  }
  localStorage.setItem('hos_quiet_friends', msg.quiet_friends === true ? 'true' : 'false');
  localStorage.setItem('hos_quiet_mentions', msg.quiet_mentions === true ? 'true' : 'false');
  loadPushPrefs();
}

// ── Muted (notifications rung 2): the desktop's Settings > Notifications > Muted, mirrored ──
// What the chat keeps in this browser (chat-notify.js): hos_notify_mutes {everything, servers,
// rooms, people} (a time: the Unix second it ends, 0 until unmuted) and hos_notify_levels
// (`<server>|<room>` -> 'all' | 'nothing'). Every word by key; the lengths are the data file's.
var notifFile = null;

function notifT(key, vars) {
  return window.i18n ? window.i18n.t(key, vars) : key;
}

function notifLoad(key) {
  try { var v = JSON.parse(localStorage.getItem(key)); return v && typeof v === 'object' ? v : null; } catch (e) { return null; }
}

function notifMutes() {
  var m = notifLoad('hos_notify_mutes') || {};
  return { everything: m.everything === undefined ? null : m.everything, servers: m.servers || {}, rooms: m.rooms || {}, people: m.people || {} };
}

function notifActive(until, now) {
  return until !== null && until !== undefined && (until === 0 || until > now);
}

function notifUntil(until) {
  if (until === 0) return notifT('notifications.muted_until_unmuted');
  var d = new Date(until * 1000);
  var pad = function (n) { return (n < 10 ? '0' : '') + n; };
  return notifT('notifications.muted_until', { time: pad(d.getHours()) + ':' + pad(d.getMinutes()) });
}

/** A muted conversation's name, as the chat kept it when it was muted (hos_notify_names), else the
 *  start of the key. */
function notifPersonName(conversation) {
  var names = notifLoad('hos_notify_names') || {};
  return names[conversation] || conversation.replace(/^dm:/, '').slice(0, 8);
}

/** One row: its words, until when, and its button. */
function notifRow(list, words, until, buttonKey, hintKey, onClick) {
  var row = document.createElement('div');
  row.className = 'setting-row';
  var label = document.createElement('div');
  label.className = 'setting-label';
  var strong = document.createElement('strong');
  strong.textContent = words;
  label.appendChild(strong);
  if (until !== null) {
    var span = document.createElement('span');
    span.textContent = notifUntil(until);
    label.appendChild(span);
  }
  row.appendChild(label);
  var b = document.createElement('button');
  b.type = 'button';
  b.className = 'btn btn-secondary';
  b.textContent = notifT(buttonKey);
  if (window.i18n) window.i18n.hint(b, hintKey);
  b.addEventListener('click', onClick);
  row.appendChild(b);
  list.appendChild(row);
}

function notifSaveMutes(m) {
  localStorage.setItem('hos_notify_mutes', JSON.stringify(m));
  renderMutedList();
}

function renderMutedList() {
  var list = document.getElementById('notif-muted-list');
  if (!list) return;
  list.innerHTML = '';
  var now = Math.floor(Date.now() / 1000);
  var m = notifMutes();
  // Mute everything, or what it is muted until.
  if (notifActive(m.everything, now)) {
    notifRow(list, notifT('notifications.muted_everything'), m.everything, 'notifications.unmute', 'notifications.unmute_hint', function () { m.everything = null; notifSaveMutes(m); });
  } else {
    var row = document.createElement('div');
    row.className = 'setting-row';
    var label = document.createElement('div');
    label.className = 'setting-label';
    var strong = document.createElement('strong');
    strong.textContent = notifT('notifications.mute_everything');
    label.appendChild(strong);
    var span = document.createElement('span');
    span.textContent = notifT('notifications.mute_everything_web_hint');
    label.appendChild(span);
    row.appendChild(label);
    var sel = document.createElement('select');
    sel.className = 'setting-select';
    sel.setAttribute('aria-label', notifT('notifications.mute_everything'));
    var none = document.createElement('option');
    none.value = '';
    none.textContent = notifT('notifications.mute_everything');
    sel.appendChild(none);
    ((notifFile && notifFile.mute_for) || []).forEach(function (len) {
      var o = document.createElement('option');
      o.value = String(len.seconds);
      o.textContent = notifT(len.label);
      sel.appendChild(o);
    });
    sel.addEventListener('change', function () {
      if (sel.value === '') return;
      var s = parseInt(sel.value, 10);
      m.everything = s === 0 ? 0 : now + s;
      notifSaveMutes(m);
    });
    row.appendChild(sel);
    list.appendChild(row);
  }
  var any = false;
  var origin = location.origin;
  Object.keys(m.servers).forEach(function (srv) {
    if (!notifActive(m.servers[srv], now)) return;
    any = true;
    notifRow(list, srv === origin ? location.host : srv, m.servers[srv], 'notifications.unmute', 'notifications.unmute_hint', function () { delete m.servers[srv]; notifSaveMutes(m); });
  });
  Object.keys(m.rooms).forEach(function (key) {
    if (!notifActive(m.rooms[key], now)) return;
    any = true;
    var parts = key.split('|');
    var words = notifT('notifications.muted_room', { room: parts[1] || '', server: parts[0] === origin ? location.host : parts[0] });
    notifRow(list, words, m.rooms[key], 'notifications.unmute', 'notifications.unmute_hint', function () { delete m.rooms[key]; notifSaveMutes(m); });
  });
  Object.keys(m.people).forEach(function (conv) {
    if (!notifActive(m.people[conv], now)) return;
    any = true;
    var words = notifT('notifications.muted_person', { name: notifPersonName(conv) });
    notifRow(list, words, m.people[conv], 'notifications.unmute', 'notifications.unmute_hint', function () { delete m.people[conv]; notifSaveMutes(m); });
  });
  // The rooms set to every line or nothing, each with Back to mentions.
  var levels = notifLoad('hos_notify_levels') || {};
  Object.keys(levels).forEach(function (key) {
    var choice = ((notifFile && notifFile.levels) || []).find(function (l) { return l.id === levels[key]; });
    if (!choice) return;
    any = true;
    var parts = key.split('|');
    var words = notifT('notifications.room_level_row', { room: parts[1] || '', server: parts[0] === origin ? location.host : parts[0], level: notifT(choice.label) });
    notifRow(list, words, null, 'notifications.level_reset', 'notifications.level_reset_hint', function () {
      delete levels[key];
      localStorage.setItem('hos_notify_levels', JSON.stringify(levels));
      renderMutedList();
    });
  });
  if (!any) {
    var p = document.createElement('p');
    p.className = 'section-desc';
    p.textContent = notifT('notifications.muted_none');
    list.appendChild(p);
  }
}

// ── Each kind's sound (notifications rung 3; the desktop's Settings > Notifications > Sounds) ──
// One row per kind that notifies: the data file's sounds or None, with Play. Kept in
// hos_notify_sounds (kind -> sound id or 'none'; the kind's own default is no entry), which the chat
// reads (chat-notify.js); the files are the ones the desktop plays, from /assets/.
function renderSoundRows() {
  var box = document.getElementById('notif-sounds');
  if (!box || !notifFile) return;
  box.innerHTML = '';
  var chosen = notifLoad('hos_notify_sounds') || {};
  // Every kind that notifies here: the website has no game, so not the game's.
  (notifFile.kinds || []).filter(function (k) { return k.built && k.scope !== 'game'; }).forEach(function (k) {
    var current = typeof chosen[k.id] === 'string' ? chosen[k.id] : k.sound;
    var row = document.createElement('div');
    row.className = 'setting-row';
    var label = document.createElement('div');
    label.className = 'setting-label';
    var strong = document.createElement('strong');
    strong.textContent = notifT(k.label);
    label.appendChild(strong);
    row.appendChild(label);
    var sel = document.createElement('select');
    sel.className = 'setting-select';
    sel.setAttribute('aria-label', notifT(k.label));
    if (window.i18n) window.i18n.hint(sel, 'notifications.sound_kind_hint');
    (notifFile.sounds || []).concat([{ id: 'none', label: 'notifications.sound_none' }]).forEach(function (s) {
      var o = document.createElement('option');
      o.value = s.id;
      o.textContent = notifT(s.label);
      if (s.id === current) o.selected = true;
      sel.appendChild(o);
    });
    sel.addEventListener('change', function () {
      var all = notifLoad('hos_notify_sounds') || {};
      if (sel.value === k.sound) delete all[k.id];
      else all[k.id] = sel.value;
      localStorage.setItem('hos_notify_sounds', JSON.stringify(all));
      renderSoundRows();
    });
    row.appendChild(sel);
    var play = document.createElement('button');
    play.type = 'button';
    play.className = 'btn btn-secondary';
    play.textContent = notifT('notifications.sound_play');
    if (window.i18n) window.i18n.hint(play, 'notifications.sound_play_hint');
    play.disabled = current === 'none';
    play.addEventListener('click', function () {
      var s = (notifFile.sounds || []).find(function (x) { return x.id === current; });
      if (!s || typeof Audio !== 'function') return;
      // At its level (Audio & Video > Sound levels), as the chat plays it.
      if (window.HosSoundLevels) { window.HosSoundLevels.play(s.path, s.id); return; }
      try { var a = new Audio('/assets/' + s.path); a.volume = 0.6; var p = a.play(); if (p && p.catch) p.catch(function () {}); } catch (e) { /* this browser cannot play it */ }
    });
    row.appendChild(play);
    box.appendChild(row);
  });
}

// ── The always-allow list (notifications rung 3; the desktop's notifications::allow) ──
// Everyone on it, each with Remove. Adding is in a conversation's menu in Chat. This page has no
// socket, so a removal's note to my other devices waits in hos_quiet_allow_unsent for the chat to
// send (chat-notify.js flushAllowNotes).
function renderAllowList() {
  var box = document.getElementById('quiet-allow-list');
  if (!box) return;
  box.innerHTML = '';
  var all = notifLoad('hos_quiet_allow') || {};
  var names = notifLoad('hos_quiet_allow_names') || {};
  var any = false;
  Object.keys(all).forEach(function (owner) {
    var people = all[owner] || {};
    Object.keys(people).forEach(function (key) {
      if (!people[key] || !people[key][0]) return;
      any = true;
      notifRow(box, names[key] || key.slice(0, 8), null, 'notifications.quiet_allow_remove', 'notifications.quiet_allow_remove_hint', function () {
        var R = window.HosNotifyRules;
        if (!R) return;
        var at = Date.now();
        R.allowApply(people, key, false, at);
        all[owner] = people;
        localStorage.setItem('hos_quiet_allow', JSON.stringify(all));
        var waiting = notifLoad('hos_quiet_allow_unsent');
        waiting = Array.isArray(waiting) ? waiting : [];
        waiting.push({ owner: owner, text: R.allowNoteText(key, false), at: at });
        localStorage.setItem('hos_quiet_allow_unsent', JSON.stringify(waiting));
        renderAllowList();
      });
    });
  });
  if (!any) {
    var p = document.createElement('p');
    p.className = 'section-desc';
    p.textContent = notifT('notifications.quiet_allow_empty');
    box.appendChild(p);
  }
}

/** The unfinished-software warning bar's row (2026-11-02, the desktop's Settings > Notifications >
 *  Muted row, gui/bottom_strip/mute.rs settings_row): muted until when with Show it again, or Mute
 *  with the bar's own choices. Through shell.js's window.hosWipMute, which keeps the mute and hides
 *  or shows the bar at once; nothing on 1.0, where there is no warning. */
function renderWipMuteRow() {
  var box = document.getElementById('wip-mute-row');
  var api = window.hosWipMute;
  if (!box) return;
  box.innerHTML = '';
  if (!api) return;
  var row = document.createElement('div');
  row.className = 'setting-row';
  var label = document.createElement('div');
  label.className = 'setting-label';
  var strong = document.createElement('strong');
  strong.textContent = notifT('wip.settings_label');
  label.appendChild(strong);
  var mute = api.inForce();
  var status = document.createElement('span');
  status.textContent = mute ? api.words(mute) : notifT('wip.settings_showing');
  label.appendChild(status);
  var about = document.createElement('span');
  about.textContent = notifT('wip.settings_web_hint');
  label.appendChild(about);
  row.appendChild(label);
  if (mute) {
    var again = document.createElement('button');
    again.type = 'button';
    again.className = 'btn btn-secondary';
    again.id = 'wip-show-again';
    again.textContent = notifT('wip.show_again');
    if (window.i18n) window.i18n.hint(again, 'wip.show_again_hint');
    again.addEventListener('click', function () { api.showAgain(); });
    row.appendChild(again);
    box.appendChild(row);
    return;
  }
  var sel = document.createElement('select');
  sel.className = 'setting-select';
  sel.id = 'wip-mute-select';
  sel.setAttribute('aria-label', notifT('wip.mute'));
  if (window.i18n) window.i18n.hint(sel, 'wip.mute_hint');
  row.appendChild(sel);
  var none = document.createElement('option');
  none.value = '';
  none.textContent = notifT('wip.mute');
  sel.appendChild(none);
  box.appendChild(row);
  api.lengths().then(function (rows) {
    rows.forEach(function (c) {
      var o = document.createElement('option');
      o.value = c.id;
      o.textContent = notifT(c.label);
      sel.appendChild(o);
    });
    sel.addEventListener('change', function () {
      var pick = rows.filter(function (c) { return c.id === sel.value; })[0];
      if (pick) api.choose(pick);
    });
  });
}
renderWipMuteRow();
// The bar's own Mute (or another tab) muted or unmuted it: show it here too.
window.addEventListener('hos-wip-mute', renderWipMuteRow);

if (typeof fetch === 'function') {
  fetch('/data/notifications/notifications.json', { cache: 'no-cache' })
    .then(function (r) { return r.ok ? r.json() : null; })
    .then(function (j) { notifFile = j; if (j && window.HosNotifyRules) window.HosNotifyRules.use(j); renderMutedList(); renderSoundRows(); renderSoundLevels(); })
    .catch(function () { renderMutedList(); });
}

// ── Audio & Video > Sound levels (2026-11-06; the desktop's Settings > Audio > Sound levels) ──
// The website plays only the notification sounds, so those are the rows: notifications.json's
// `sounds`, each with its level, Play and Reset (/shared/sound-levels.js draws them and keeps the
// levels in this browser, where the chat's chat-notify.js reads them). Reset all under them.
var redrawSoundLevels = null;
function renderSoundLevels() {
  var box = document.getElementById('sound-levels-list');
  if (!box || !window.HosSoundLevels || !notifFile) return;
  redrawSoundLevels = window.HosSoundLevels.render(box, notifFile.sounds || [], notifT);
}
(function () {
  var all = document.getElementById('sound-levels-reset-all');
  if (!all) return;
  all.addEventListener('click', function () {
    if (!window.HosSoundLevels) return;
    window.HosSoundLevels.resetAll(localStorage);
    if (redrawSoundLevels) redrawSoundLevels();
  });
})();
renderAllowList();
// The chat in another tab muted or unmuted something, or changed the always-allow list: show it.
window.addEventListener('storage', function (e) {
  if (e && (e.key === 'hos_notify_mutes' || e.key === 'hos_notify_levels')) renderMutedList();
  if (e && (e.key === 'hos_quiet_allow' || e.key === 'hos_quiet_allow_names')) renderAllowList();
});

// Listen for notification_prefs_data from the server via global WS
(function() {
  function hookWs(ws) {
    if (!ws || ws._notifPrefsHooked) return;
    ws._notifPrefsHooked = true;
    ws.addEventListener('message', function(e) {
      try {
        var msg = JSON.parse(e.data);
        if (msg.type === 'notification_prefs_data') handleNotifPrefsData(msg);
      } catch(ex) {}
    });
  }
  // Hook the existing WS if available
  if (window._humanityWs) hookWs(window._humanityWs);
  // Watch for new WS connections (set by chat or market pages)
  var origDescriptor = Object.getOwnPropertyDescriptor(window, '_humanityWs');
  if (!origDescriptor || !origDescriptor.set) {
    var _wsVal = window._humanityWs;
    Object.defineProperty(window, '_humanityWs', {
      get: function() { return _wsVal; },
      set: function(v) { _wsVal = v; hookWs(v); },
      configurable: true
    });
  }
  // Request prefs from server after a brief delay to let WS connect
  setTimeout(requestNotifPrefsFromServer, 1500);
})();

loadPrefs();
applyPrefs();
loadVoicePrefs();
loadKeybinds();
renderKeybinds();
populateDeviceLists();
fillSliders();
// A device plugged in or removed, or a permission given in another tab, refreshes the lists.
if (navigator.mediaDevices && navigator.mediaDevices.addEventListener) {
  navigator.mediaDevices.addEventListener('devicechange', populateDeviceLists);
}
checkKeyProtection();
checkBackupStatus();
calculateStorage();
mountKeptFiles();
updateRangeLabels();
initDndDropdowns();
loadPushPrefs();

// ── Sync accessibility + language controls with their shared modules ──
// shell.js loads accessibility.js / i18n.js asynchronously, so window.a11y and
// window.i18n may not exist yet at this point. Poll briefly until they are, then
// reflect the modules' persisted state into the controls. We also push the
// settings blob's saved values INTO the modules on first sight, so a value the
// user set here (before the modules existed) takes effect, the modules' own keys
// stay authoritative thereafter.
(function syncA11yAndLanguage() {
  var tries = 0;
  function tick() {
    tries++;
    if (window.a11y) {
      // If the module has no stored high-contrast key yet but the settings blob
      // does, seed the module from the blob (one-time bridge for legacy prefs).
      if (localStorage.getItem('a11y_high_contrast') === null && prefs['high-contrast']) {
        window.a11y.setHighContrast(true);
      }
      if (localStorage.getItem('a11y_reduced_motion') === null && prefs['reduce-motion']) {
        window.a11y.setReducedMotion(true);
      }
      if (localStorage.getItem('a11y_colorblind_mode') === null && prefs['colorblind'] && prefs['colorblind'] !== 'none') {
        window.a11y.setColorblindMode(prefs['colorblind']);
      }
      reflectA11yPrefs();
    }
    if (window.i18n) reflectLanguagePref();
    if ((window.a11y && window.i18n) || tries > 40) return; // ~4s max
    setTimeout(tick, 100);
  }
  tick();
})();

// ══════════════════════════════════════════════════════════════════════════════
// ── Wallet Settings ──
// ══════════════════════════════════════════════════════════════════════════════

/** Initialize wallet settings from localStorage and identity */
(function initWalletSettings() {
  // Load saved network preference
  var network = localStorage.getItem('hos_solana_network') || 'mainnet';
  var networkEl = document.getElementById('wallet-network');
  if (networkEl) networkEl.value = network;

  // Show/hide custom RPC row
  var customRow = document.getElementById('wallet-custom-rpc-row');
  if (customRow) customRow.style.display = network === 'custom' ? '' : 'none';

  // Load custom RPC URL
  var rpcEl = document.getElementById('wallet-custom-rpc');
  if (rpcEl) rpcEl.value = localStorage.getItem('hos_solana_rpc') || '';

  // Load nav balance toggle
  var navBalEl = document.getElementById('wallet-show-nav-balance');
  if (navBalEl) navBalEl.checked = localStorage.getItem('hos_wallet_show_nav_balance') === 'true';

  // Derive and display Solana address from identity
  walletDisplayAddress();
})();

/**
 * Show the wallet's Solana address: the wallet's OWN key, derived from the identity seed under
 * its own label (HosWallet.walletKeyFromSeed, 2026-11-19). Before, this showed an address made
 * from myIdentity.publicKeyHex, which is the Dilithium3 identity key once the chat identity is
 * attached (never an address) and, before that, the Ed25519 key of the seed itself, the old wallet.
 */
async function walletDisplayAddress() {
  var addrEl = document.getElementById('wallet-sol-address');
  var copyBtn = document.getElementById('wallet-copy-btn');
  if (!addrEl) return;

  var wallet = null;
  try {
    var seed = (typeof window.getPqRecoverySeed === 'function') ? await window.getPqRecoverySeed() : null;
    if (seed && window.HosWallet) wallet = await HosWallet.walletKeyFromSeed(seed);
  } catch (e) {
    console.warn('The wallet key could not be made here:', e);
  }
  if (!wallet) {
    addrEl.textContent = i18n.t('settings.web.wallet.no_identity');
    addrEl.title = '';
    return;
  }
  var fullAddr = wallet.address;
  var shortAddr = fullAddr.length > 8 ? fullAddr.substring(0, 4) + '...' + fullAddr.substring(fullAddr.length - 4) : fullAddr;
  addrEl.textContent = shortAddr;
  addrEl.title = fullAddr;
  if (copyBtn) {
    copyBtn.addEventListener('click', function() {
      navigator.clipboard.writeText(fullAddr).then(function() {
        copyBtn.textContent = i18n.t('wallet.copied');
        setTimeout(function() { copyBtn.textContent = i18n.t('common.copy'); }, 2000);
      });
    });
  }
}

/** Handle network dropdown change */
function walletNetworkChanged() {
  var networkEl = document.getElementById('wallet-network');
  if (!networkEl) return;
  var network = networkEl.value;
  localStorage.setItem('hos_solana_network', network);

  var customRow = document.getElementById('wallet-custom-rpc-row');
  if (customRow) customRow.style.display = network === 'custom' ? '' : 'none';
}

/** Save custom RPC URL */
function walletSaveRpc() {
  var rpcEl = document.getElementById('wallet-custom-rpc');
  if (rpcEl) localStorage.setItem('hos_solana_rpc', rpcEl.value.trim());
}

/** Save nav balance toggle */
function walletSaveNavBalance() {
  var navBalEl = document.getElementById('wallet-show-nav-balance');
  if (navBalEl) localStorage.setItem('hos_wallet_show_nav_balance', navBalEl.checked ? 'true' : 'false');
}

// ══════════════════════════════════════════════════════════════════════════════
// ── Merge A: Server Info (from knowledge.html) ──
// ══════════════════════════════════════════════════════════════════════════════

// Collapsible info sections
document.querySelectorAll('#sec-server-info .info-section h2').forEach(h2 => {
  h2.addEventListener('click', () => {
    h2.parentElement.classList.toggle('collapsed');
  });
});

// Fetch server stats (ki_ prefix to avoid conflicts)
(async function ki_loadInfoStats() {
  try {
    const [statsRes, infoRes] = await Promise.all([
      fetch('/api/stats').then(r => r.ok ? r.json() : null).catch(() => null),
      fetch('/api/server-info').then(r => r.ok ? r.json() : null).catch(() => null)
    ]);
    if (statsRes) {
      if (statsRes.online !== undefined) document.getElementById('ki-info-online').textContent = statsRes.online;
      if (statsRes.registered !== undefined) document.getElementById('ki-info-registered').textContent = statsRes.registered;
      if (statsRes.uptime) {
        const s = statsRes.uptime;
        const h = Math.floor(s / 3600);
        const m = Math.floor((s % 3600) / 60);
        document.getElementById('ki-info-uptime').textContent = h + 'h ' + m + 'm';
      }
    }
    if (infoRes) {
      if (infoRes.version) document.getElementById('ki-info-version').textContent = infoRes.version;
      else if (infoRes.name) document.getElementById('ki-info-version').textContent = infoRes.name;
    }
  } catch(e) { console.warn('Server info stats fetch failed:', e); }
})();

// ══════════════════════════════════════════════════════════════════════════════
// ── Merge B: Vault (from vault.html) ──
// All vault functions prefixed with vault_ to avoid conflicts with settings.
// ══════════════════════════════════════════════════════════════════════════════

(function() {
  'use strict';

  const VAULT_LS_KEY = 'hos_vault_v1';

  // In-memory state, cleared on lock
  let vaultKey     = null;
  let vault        = null;
  let activeId     = null;
  let editingId    = null;
  let selectedType = 'seed_phrase';

  // ── Crypto helpers ──

  const venc = new TextEncoder();
  const vdec = new TextDecoder();

  function vb64(buf) { return btoa(String.fromCharCode(...new Uint8Array(buf))); }
  function vunb64(s) { return Uint8Array.from(atob(s), c => c.charCodeAt(0)); }

  async function vault_deriveKey(passphrase, salt) {
    const raw = await crypto.subtle.importKey('raw', venc.encode(passphrase), 'PBKDF2', false, ['deriveKey']);
    return crypto.subtle.deriveKey(
      { name: 'PBKDF2', hash: 'SHA-256', salt, iterations: 600_000 },
      raw,
      { name: 'AES-GCM', length: 256 },
      false,
      ['encrypt', 'decrypt']
    );
  }

  async function vault_encrypt(vaultObj, key, salt) {
    const iv = crypto.getRandomValues(new Uint8Array(12));
    const ct = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, venc.encode(JSON.stringify(vaultObj)));
    return JSON.stringify({ v: 1, salt: vb64(salt), iv: vb64(iv), enc: vb64(ct) });
  }

  async function vault_decryptBlob(blob, key) {
    let pt;
    try {
      pt = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: vunb64(blob.iv) }, key, vunb64(blob.enc));
    } catch {
      throw new Error(i18n.t('settings.web.vault.passphrase_wrong'));
    }
    return JSON.parse(vdec.decode(pt));
  }

  // ── Screen management ──

  function vault_showScreen(name) {
    document.querySelectorAll('#sec-vault .vault-screen').forEach(s => s.classList.remove('active'));
    const el = document.getElementById('vault-sec-' + name);
    if (el) el.classList.add('active');
  }
  window.vault_showScreen = vault_showScreen;

  function vault_determineInitialScreen() {
    const stored = localStorage.getItem(VAULT_LS_KEY);
    if (!stored) { vault_showScreen('setup'); return; }
    vault_showScreen('lock');
    setTimeout(() => { const lp = document.getElementById('vault-sec-lock-pass'); if (lp) lp.focus(); }, 80);
  }

  // ── Setup (create vault) ──

  async function vault_doSetup() {
    const p1  = document.getElementById('vault-sec-setup-pass1').value;
    const p2  = document.getElementById('vault-sec-setup-pass2').value;
    const msg = document.getElementById('vault-sec-setup-msg');
    const btn = document.getElementById('vault-sec-setup-btn');

    if (p1.length < 8) { vault_showMsg(msg, i18n.t('settings.web.vault.passphrase_short'), 'red'); return; }
    if (p1 !== p2)     { vault_showMsg(msg, i18n.t('passphrase.no_match'), 'red'); return; }

    btn.disabled = true; btn.textContent = i18n.t('settings.web.vault.creating');
    vault_showMsg(msg, '', '');

    try {
      const salt = crypto.getRandomValues(new Uint8Array(16));
      const key  = await vault_deriveKey(p1, salt);
      vault = { version: 1, entries: [], created_at: Date.now() };
      const blob = await vault_encrypt(vault, key, salt);
      localStorage.setItem(VAULT_LS_KEY, blob);
      vaultKey = key;
      vault_showUnlocked();
    } catch(e) {
      vault_showMsg(msg, i18n.t('settings.web.vault.error', { error: e.message }), 'red');
      btn.disabled = false; btn.textContent = i18n.t('settings.web.vault.create');
    }
  }
  window.vault_doSetup = vault_doSetup;

  // ── Unlock ──

  async function vault_doUnlock() {
    const pass = document.getElementById('vault-sec-lock-pass').value;
    const msg  = document.getElementById('vault-sec-lock-msg');
    const btn  = document.getElementById('vault-sec-lock-btn');

    if (!pass) { vault_showMsg(msg, i18n.t('settings.web.vault.passphrase_missing'), 'red'); return; }

    btn.disabled = true; btn.textContent = i18n.t('passphrase.unlocking');
    vault_showMsg(msg, '', '');

    try {
      const stored = localStorage.getItem(VAULT_LS_KEY);
      if (!stored) { vault_showScreen('setup'); return; }
      const blob = JSON.parse(stored);
      const salt = vunb64(blob.salt);
      const key  = await vault_deriveKey(pass, salt);
      vault      = await vault_decryptBlob(blob, key);
      vaultKey   = key;
      document.getElementById('vault-sec-lock-pass').value = '';
      vault_showUnlocked();
    } catch(e) {
      vault_showMsg(msg, e.message, 'red');
      btn.disabled = false; btn.textContent = i18n.t('settings.web.vault.unlock');
    }
  }
  window.vault_doUnlock = vault_doUnlock;

  // ── Lock ──

  function vault_lock() {
    clearTimeout(lockTimer);
    lockTimer = null; lockAt = null;
    vaultKey = null;
    vault    = null;
    activeId = null;
    document.getElementById('vault-sec-blur-overlay').style.display = 'none';
    vault_showScreen('lock');
    setTimeout(() => {
      const lp = document.getElementById('vault-sec-lock-pass');
      if (lp) { lp.value = ''; lp.focus(); }
    }, 80);
  }
  window.vault_lock = vault_lock;

  // ── Show vault (unlocked) ──

  function vault_showUnlocked() {
    vault_showScreen('main-screen');
    vault_renderEntryList();
    vault_showWelcome();
    vault_resetLockTimer();
  }

  // ── Persist vault to localStorage ──

  async function vault_persist() {
    if (!vaultKey || !vault) return;
    const stored = localStorage.getItem(VAULT_LS_KEY);
    const blob   = JSON.parse(stored);
    const salt   = vunb64(blob.salt);
    const newBlob = await vault_encrypt(vault, vaultKey, salt);
    localStorage.setItem(VAULT_LS_KEY, newBlob);
  }

  // ── Entry list ──

  function vault_renderEntryList() {
    const list  = document.getElementById('vault-sec-entry-list');
    const query = (document.getElementById('vault-sec-search-input').value || '').toLowerCase();
    const entries = (vault && vault.entries || [])
      .filter(e => !query || e.title.toLowerCase().includes(query) || e.type.includes(query));

    const count = document.getElementById('vault-sec-entry-count');
    if (count) count.textContent = i18n.tn('settings.web.vault.entries', vault && vault.entries.length || 0);

    if (!entries.length) {
      if (list) list.innerHTML = `<div class="no-entries">${query ? i18n.html('settings.web.vault.no_matches') : i18n.html('settings.web.vault.no_entries')}</div>`;
      return;
    }

    if (list) list.innerHTML = entries.map(e => `
      <div class="entry-item ${e.id === activeId ? 'active' : '' /* i18n-exempt: a CSS class */}" ${hosOn.attr('click', `vault_selectEntry(${hosArg(e.id)})`)}>
        <span class="entry-item-icon">${vault_entryIcon(e.type)}</span>
        <div class="entry-item-info">
          <div class="entry-item-title">${vault_esc(e.title)}</div>
          <div class="entry-item-type">${vault_esc(vault_typeLabel(e.type))}</div>
        </div>
      </div>
    `).join('');
  }
  window.vault_renderEntryList = vault_renderEntryList;

  // ── Entry selection / detail ──

  function vault_selectEntry(id) {
    activeId = id;
    vault_renderEntryList();
    vault_showEntryDetail(id);
  }
  window.vault_selectEntry = vault_selectEntry;

  function vault_showWelcome() {
    activeId = null;
    const w = document.getElementById('vault-sec-welcome');
    if (w) w.style.display = '';
    const d = document.getElementById('vault-sec-detail');
    if (d) d.classList.remove('visible');
    const qa = document.getElementById('vault-sec-quick-add-grid');
    if (qa) qa.style.display = vault && vault.entries.length ? 'none' : '';
    vault_renderEntryList();
    vault_checkSeedPhraseBanner();
  }

  function vault_checkSeedPhraseBanner() {
    const banner = document.getElementById('vault-sec-seed-nudge-banner');
    if (!banner) return;
    if (localStorage.getItem('hos_vault_seed_nudge_dismissed')) { banner.style.display = 'none'; return; }
    if (!localStorage.getItem('humanity_key')) { banner.style.display = 'none'; return; }
    const hasSeed = vault && vault.entries.some(e => e.type === 'seed_phrase');
    if (hasSeed) { banner.style.display = 'none'; return; }
    banner.style.display = 'flex';
  }

  function vault_dismissSeedNudge() {
    localStorage.setItem('hos_vault_seed_nudge_dismissed', '1');
    const b = document.getElementById('vault-sec-seed-nudge-banner');
    if (b) b.style.display = 'none';
  }
  window.vault_dismissSeedNudge = vault_dismissSeedNudge;

  function vault_showEntryDetail(id) {
    const entry = vault && vault.entries.find(e => e.id === id);
    if (!entry) { vault_showWelcome(); return; }

    const w = document.getElementById('vault-sec-welcome');
    if (w) w.style.display = 'none';
    const detail = document.getElementById('vault-sec-detail');
    if (detail) detail.classList.add('visible');

    document.getElementById('vault-sec-detail-icon').textContent  = vault_entryIcon(entry.type);
    document.getElementById('vault-sec-detail-title').textContent = entry.title;
    document.getElementById('vault-sec-detail-type').textContent  = vault_typeLabel(entry.type);

    const fieldsEl = document.getElementById('vault-sec-detail-fields');
    fieldsEl.innerHTML = entry.fields.map((f, i) => {
      const fid = 'vault-fv-' + i;
      if (f.secret) {
        return `
          <div class="field-display">
            <div class="field-display-label">${vault_esc(vault_fieldName(entry.type, f.label))}</div>
            <div class="field-display-value secret" id="${fid}" ${hosOn.attr('click', `vault_toggleReveal(${hosArg(fid)})`)}
                 title="${hosEsc(i18n.t('settings.web.vault.reveal_title'))}">${vault_esc(f.value)}</div>
            <div class="field-copy-row">
              <button class="btn-reveal" ${hosOn.attr('click', `vault_toggleReveal(${hosArg(fid)})`)}>👁 ${i18n.html('settings.web.vault.reveal')}</button>
              <button class="btn-copy-field" ${hosOn.attr('click', `vault_copyField(${hosArg(fid)}, ${hosArg(f.value)}, this)`)}>📋 ${i18n.html('common.copy')}</button>
              <span class="copy-confirm" id="${fid}-cc"></span>
            </div>
          </div>`;
      }
      return `
        <div class="field-display">
          <div class="field-display-label">${vault_esc(vault_fieldName(entry.type, f.label))}</div>
          <div class="field-display-value" id="${fid}">${vault_esc(f.value)}</div>
          <div class="field-copy-row">
            <button class="btn-copy-field" ${hosOn.attr('click', `vault_copyField(${hosArg(fid)}, ${hosArg(f.value)}, this)`)}>📋 ${i18n.html('common.copy')}</button>
            <span class="copy-confirm" id="${fid}-cc"></span>
          </div>
        </div>`;
    }).join('');

    const ts = new Date(entry.updated_at || entry.created_at);
    const dateEl = document.createElement('p');
    dateEl.style.cssText = 'font-size:.66rem;color:#3a3a3a;margin-top:var(--space-xl)';
    dateEl.textContent = i18n.t('settings.web.vault.updated', { date: ts.toLocaleDateString(), time: ts.toLocaleTimeString() });
    fieldsEl.appendChild(dateEl);
  }

  function vault_toggleReveal(fid) {
    const el = document.getElementById(fid);
    if (!el) return;
    el.classList.toggle('revealed');
    const btn = el.nextElementSibling && el.nextElementSibling.querySelector('.btn-reveal');
    if (btn) btn.textContent = el.classList.contains('revealed') ? '🙈 ' + i18n.t('secret_field.hide') : '👁 ' + i18n.t('settings.web.vault.reveal');
  }
  window.vault_toggleReveal = vault_toggleReveal;

  function vault_copyField(fid, value, btn) {
    navigator.clipboard.writeText(value).then(() => {
      const cc   = document.getElementById(fid + '-cc');
      const orig = btn.textContent;
      btn.textContent = i18n.t('wallet.copied');

      const fieldIndex = parseInt(fid.replace('vault-fv-', ''), 10);
      const entry = vault && vault.entries.find(e => e.id === activeId);
      const isSecret = entry && entry.fields[fieldIndex] && entry.fields[fieldIndex].secret;

      if (isSecret) {
        let remaining = 30;
        if (cc) cc.textContent = '✓ ' + i18n.t('settings.web.vault.clipboard_clears', { n: remaining });
        const iv = setInterval(() => {
          remaining--;
          if (remaining <= 0) {
            clearInterval(iv);
            navigator.clipboard.writeText('').catch(() => {});
            if (cc) { cc.textContent = '🧹 ' + i18n.t('settings.web.vault.clipboard_cleared'); setTimeout(() => { cc.textContent = ''; }, 2000); }
            btn.textContent = orig;
          } else {
            if (cc) cc.textContent = '✓ ' + i18n.t('settings.web.vault.clipboard_clears', { n: remaining });
          }
        }, 1000);
      } else {
        if (cc) { cc.textContent = '✓ ' + i18n.t('chat.code_copied'); setTimeout(() => { cc.textContent = ''; }, 2500); }
        setTimeout(() => { btn.textContent = orig; }, 2500);
      }
    }).catch(() => {});
  }
  window.vault_copyField = vault_copyField;

  // ── Delete entry ──

  async function vault_deleteEntry() {
    if (!activeId || !vault) return;
    const entry = vault.entries.find(e => e.id === activeId);
    if (!entry) return;
    if (!await holdConfirm(i18n.t('settings.web.vault.delete_confirm', { title: entry.title }), { seconds: 3 })) return;
    vault.entries = vault.entries.filter(e => e.id !== activeId);
    await vault_persist();
    activeId = null;
    vault_renderEntryList();
    vault_showWelcome();
  }
  window.vault_deleteEntry = vault_deleteEntry;

  // ── Entry modal ──

  // What each type and field is called is by key (`name`, `hint`, `note`). A field's `label` is not
  // for reading: it is saved with the entry (vault_saveEntry) and finds the field's value again when
  // the entry is edited, so it never changes with the language.
  const VAULT_TYPE_TEMPLATES = {
    seed_phrase: {
      name: 'settings.web.vault.type.seed_phrase', icon: '🔑',
      fields: [
        { label: 'Recovery Phrase (24 words)', name: 'settings.web.vault.field.phrase', key: 'phrase', hint: 'settings.web.vault.field.phrase_placeholder', multiline: true, secret: true } // i18n-exempt: the label saved with the entry
      ],
      note: 'settings.web.vault.field.phrase_note'
    },
    password: {
      name: 'settings.web.vault.type.password', icon: '🔒',
      fields: [
        { label: 'Username or Email', name: 'settings.web.vault.field.username_email', key: 'username', placeholder: 'you@example.com', secret: false }, // i18n-exempt: the label saved with the entry; an example address
        { label: 'Password',          name: 'settings.web.vault.type.password', key: 'password', placeholder: '••••••••',         secret: true }, // i18n-exempt: the label saved with the entry
        { label: 'Notes (optional)',  name: 'settings.web.vault.field.notes', key: 'notes', hint: 'settings.web.vault.field.notes_placeholder', multiline: true, secret: false, optional: true } // i18n-exempt: the label saved with the entry
      ]
    },
    note: {
      name: 'settings.web.vault.type.note', icon: '📝',
      fields: [
        { label: 'Note', name: 'settings.web.vault.field.note', key: 'content', hint: 'settings.web.vault.field.note_placeholder', multiline: true, secret: true } // i18n-exempt: the label saved with the entry
      ]
    },
    login: {
      name: 'settings.web.vault.type.login', icon: '🔗',
      fields: [
        { label: 'Website',  name: 'profile.website_label', key: 'url', placeholder: 'https://example.com', secret: false }, // i18n-exempt: the label saved with the entry
        { label: 'Username', name: 'settings.web.vault.field.username', key: 'username', hint: 'settings.web.vault.field.username_placeholder', secret: false }, // i18n-exempt: the label saved with the entry
        { label: 'Password', name: 'settings.web.vault.type.password', key: 'password', placeholder: '••••••••',             secret: true } // i18n-exempt: the label saved with the entry
      ]
    },
    custom: {
      name: 'gameplay.preset.custom', icon: '🪙',
      fields: [
        { label: 'Field 1', name: 'settings.web.vault.field.custom', key: 'f1', hint: 'settings.web.vault.field.custom_placeholder', multiline: true, secret: false } // i18n-exempt: the label saved with the entry
      ],
      note: 'settings.web.vault.field.custom_note'
    }
  };

  /** What a saved field is called on the screen: its template's name, or the label saved with it
   *  when no template knows it. */
  function vault_fieldName(type, label) {
    const tmpl = VAULT_TYPE_TEMPLATES[type];
    const f = tmpl && (tmpl.fields || []).find(x => x.label === label);
    return f ? i18n.t(f.name) : label;
  }

  function vault_selectEntryType(type) {
    selectedType = type;
    document.querySelectorAll('#vault-sec-entry-modal .type-chip').forEach(c => c.classList.toggle('selected', c.dataset.type === type));
    vault_renderModalFields(type);
  }
  window.vault_selectEntryType = vault_selectEntryType;

  function vault_renderModalFields(type, existingFields) {
    const tmpl = VAULT_TYPE_TEMPLATES[type] || VAULT_TYPE_TEMPLATES.custom;
    const container = document.getElementById('vault-sec-modal-dynamic-fields');
    let html = '';

    if (tmpl.note) {
      html += `<div style="background:var(--set-well-bg);border:1px solid var(--set-well-line);border-radius:7px;padding:var(--space-lg) var(--space-xl);margin-bottom:var(--space-xl);font-size:.76rem;color:var(--set-dim-ink-2);line-height:1.5">${vault_esc(i18n.t(tmpl.note))}</div>`;
    }

    tmpl.fields.forEach(f => {
      const existing = existingFields && existingFields.find(ef => ef.label === f.label);
      const val = existing ? existing.value : '';
      const hint = f.hint ? i18n.t(f.hint) : f.placeholder;
      const input = f.multiline
        ? `<textarea id="vault-mf-${f.key}" placeholder="${vault_esc(hint)}" rows="3">${vault_esc(val)}</textarea>`
        : `<input type="${f.secret ? 'password' : 'text'}" id="vault-mf-${f.key}" placeholder="${vault_esc(hint)}" value="${vault_escAttr(val)}" autocomplete="off">`;
      html += `<div class="modal-field"><label>${vault_esc(i18n.t(f.name))}</label>${input}</div>`;
    });

    container.innerHTML = html;
  }

  function vault_openNewEntryModal(type) {
    type = type || 'seed_phrase';
    selectedType  = type;
    editingId     = null;

    document.getElementById('vault-sec-modal-title').textContent = i18n.t('settings.web.vault.entry_new');
    document.getElementById('vault-sec-modal-entry-title').value = '';
    document.getElementById('vault-sec-modal-msg').textContent   = '';
    document.getElementById('vault-sec-modal-save-btn').disabled = false;
    document.getElementById('vault-sec-modal-save-btn').textContent = i18n.t('common.save');
    document.getElementById('vault-sec-type-selector-row').style.display = '';

    document.querySelectorAll('#vault-sec-entry-modal .type-chip').forEach(c => c.classList.toggle('selected', c.dataset.type === type));
    vault_renderModalFields(type);
    document.getElementById('vault-sec-entry-modal-overlay').classList.add('open');
    document.getElementById('vault-sec-modal-entry-title').focus();
  }
  window.vault_openNewEntryModal = vault_openNewEntryModal;

  function vault_openEditEntryModal() {
    if (!activeId) return;
    const entry = vault && vault.entries.find(e => e.id === activeId);
    if (!entry) return;

    editingId    = activeId;
    selectedType = entry.type;

    document.getElementById('vault-sec-modal-title').textContent = i18n.t('settings.web.vault.entry_edit');
    document.getElementById('vault-sec-modal-entry-title').value = entry.title;
    document.getElementById('vault-sec-modal-msg').textContent   = '';
    document.getElementById('vault-sec-modal-save-btn').disabled = false;
    document.getElementById('vault-sec-modal-save-btn').textContent = i18n.t('common.save');
    document.getElementById('vault-sec-type-selector-row').style.display = 'none';

    vault_renderModalFields(entry.type, entry.fields);

    const tmpl = VAULT_TYPE_TEMPLATES[entry.type] || VAULT_TYPE_TEMPLATES.custom;
    tmpl.fields.forEach(f => {
      const el = document.getElementById('vault-mf-' + f.key);
      if (el && el.type === 'password') el.type = 'text';
    });

    document.getElementById('vault-sec-entry-modal-overlay').classList.add('open');
    document.getElementById('vault-sec-modal-entry-title').focus();
  }
  window.vault_openEditEntryModal = vault_openEditEntryModal;

  function vault_closeEntryModal() {
    document.getElementById('vault-sec-entry-modal-overlay').classList.remove('open');
    editingId = null;
  }
  window.vault_closeEntryModal = vault_closeEntryModal;

  async function vault_saveEntry() {
    const title = document.getElementById('vault-sec-modal-entry-title').value.trim();
    const msg   = document.getElementById('vault-sec-modal-msg');
    const btn   = document.getElementById('vault-sec-modal-save-btn');

    if (!title) { vault_showMsg(msg, i18n.t('settings.web.vault.entry_title_missing'), 'red'); return; }

    const tmpl = VAULT_TYPE_TEMPLATES[selectedType] || VAULT_TYPE_TEMPLATES.custom;
    const fields = tmpl.fields.map(f => ({
      label:  f.label,
      value:  (document.getElementById('vault-mf-' + f.key) || {}).value || '',
      secret: f.secret || false
    }));

    if (fields.every(f => !f.value.trim())) {
      vault_showMsg(msg, i18n.t('settings.web.vault.entry_empty'), 'red'); return;
    }

    btn.disabled = true; btn.textContent = i18n.t('chat.attach_view.saving');
    vault_showMsg(msg, '', '');

    try {
      if (editingId) {
        const idx = vault.entries.findIndex(e => e.id === editingId);
        if (idx !== -1) {
          vault.entries[idx] = { ...vault.entries[idx], title, fields, updated_at: Date.now() };
        }
      } else {
        vault.entries.push({
          id: vault_uid(),
          type: selectedType,
          title,
          fields,
          created_at: Date.now(),
          updated_at: Date.now()
        });
      }

      await vault_persist();
      vault_closeEntryModal();
      vault_renderEntryList();

      const savedId = editingId || vault.entries[vault.entries.length - 1].id;
      activeId = savedId;
      vault_renderEntryList();
      vault_showEntryDetail(savedId);
    } catch(e) {
      vault_showMsg(msg, i18n.t('settings.web.vault.entry_save_failed', { error: e.message }), 'red');
      btn.disabled = false; btn.textContent = i18n.t('common.save');
    }
  }
  window.vault_saveEntry = vault_saveEntry;

  // ── Export vault (encrypted) ──

  function vault_export() {
    const stored = localStorage.getItem(VAULT_LS_KEY);
    if (!stored) { alert(i18n.t('settings.web.vault.export_none')); return; }
    const a = document.createElement('a');
    a.href = 'data:application/json;charset=utf-8,' + encodeURIComponent(stored);
    a.download = 'humanity-vault-backup.json';
    a.click();
  }
  window.vault_export = vault_export;

  async function vault_importData(file, passphrase) {
    const text = await file.text();
    const blob = JSON.parse(text);
    const salt = vunb64(blob.salt);
    const key  = await vault_deriveKey(passphrase, salt);
    const vaultObj = await vault_decryptBlob(blob, key);
    if (vault) {
      const existingIds = new Set(vault.entries.map(e => e.id));
      vaultObj.entries.forEach(e => { if (!existingIds.has(e.id)) vault.entries.push(e); });
      await vault_persist();
    } else {
      vault = vaultObj;
      vaultKey = key;
      localStorage.setItem(VAULT_LS_KEY, text);
    }
    vault_renderEntryList();
    vault_showWelcome();
  }

  // ── Import UI ──

  function vault_openImportUI() {
    document.getElementById('vault-sec-import-overlay').style.display = 'flex';
    setTimeout(() => document.getElementById('vault-sec-import-pass').focus(), 80);
  }
  window.vault_openImportUI = vault_openImportUI;

  async function vault_doImport() {
    const fileInput = document.getElementById('vault-sec-import-file');
    const pass      = document.getElementById('vault-sec-import-pass').value;
    const msg       = document.getElementById('vault-sec-import-msg');
    const btn       = document.getElementById('vault-sec-import-btn');

    if (!fileInput.files.length) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.file_missing') + '</span>'; return; }
    if (!pass)                   { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.vault.import_passphrase_missing') + '</span>'; return; }

    btn.disabled = true; btn.textContent = i18n.t('settings.web.vault.importing'); msg.textContent = '';

    try {
      await vault_importData(fileInput.files[0], pass);
      msg.innerHTML = '<span style="color:var(--set-ok-ink)">✓ ' + i18n.html('settings.web.vault.imported') + '</span>';
      btn.textContent = i18n.t('chat.modals.done');
      setTimeout(() => { document.getElementById('vault-sec-import-overlay').style.display = 'none'; }, 2000);
    } catch(e) {
      msg.innerHTML = `<span style="color:var(--set-err-ink)">⚠ ${i18n.html('settings.web.vault.import_failed', { error: e.message })}</span>`;
      btn.disabled = false; btn.textContent = i18n.t('settings.web.vault.import_button');
    }
  }
  window.vault_doImport = vault_doImport;

  // ── Utility ──

  function vault_uid() {
    return ([1e7]+-1e3+-4e3+-8e3+-1e11).replace(/[018]/g,
      c => (c ^ crypto.getRandomValues(new Uint8Array(1))[0] & 15 >> c / 4).toString(16));
  }

  function vault_esc(str) {
    return (str || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  }
  function vault_escAttr(str) {
    return (str || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
  }

  function vault_showMsg(el, text, type) {
    if (!el) return;
    el.textContent = text;
    el.style.color = type === 'red' ? 'var(--set-err-ink)' : type === 'green' ? 'var(--set-ok-ink)' : 'var(--set-quiet-ink)';
  }

  function vault_entryIcon(type) {
    return { seed_phrase: '🔑', password: '🔒', note: '📝', login: '🔗', custom: '🪙' }[type] || '📄';
  }

  function vault_typeLabel(type) {
    return VAULT_TYPE_TEMPLATES[type] ? i18n.t(VAULT_TYPE_TEMPLATES[type].name) : type;
  }

  // ── Auto-lock inactivity timer ──

  const VAULT_LOCK_TIMEOUT_MS = 5 * 60 * 1000;
  let lockTimer = null;
  let lockAt    = null;

  function vault_resetLockTimer() {
    if (!vault) return;
    clearTimeout(lockTimer);
    lockAt    = Date.now() + VAULT_LOCK_TIMEOUT_MS;
    lockTimer = setTimeout(vault_lock, VAULT_LOCK_TIMEOUT_MS);
  }

  function vault_updateLockCountdown() {
    const el = document.getElementById('vault-sec-lock-countdown');
    if (!el) return;
    if (!vault || !lockAt) { el.textContent = ''; return; }
    const rem = Math.max(0, lockAt - Date.now());
    const m   = Math.floor(rem / 60000);
    const s   = Math.floor((rem % 60000) / 1000);
    el.textContent = i18n.t('settings.web.vault.auto_locks', { time: `${m}:${String(s).padStart(2, '0')}` });
  }

  setInterval(() => { if (vault) vault_updateLockCountdown(); }, 1000);

  ['mousemove', 'keydown', 'click', 'touchstart', 'scroll'].forEach(ev =>
    document.addEventListener(ev, () => { if (vault) vault_resetLockTimer(); }, { passive: true })
  );

  // ── Tab-hide blur overlay ──

  document.addEventListener('visibilitychange', () => {
    const overlay = document.getElementById('vault-sec-blur-overlay');
    if (!overlay || !vault) return;
    overlay.style.display = document.visibilityState === 'hidden' ? 'flex' : 'none';
  });

  // ── Cloud vault sync (relay-backed) ──

  // Vault-sync auth, Dilithium3-signed (was Ed25519 pre-v0.266.0; the relay's
  // identity-keyed endpoints all verify Dilithium now). Delegates to the
  // shared helper installed by `/shared/pq-relay-auth.js`, which in turn
  // depends on `/chat/pq.js`; both must be loaded before this script.
  // Returns null when there's no plaintext identity backup in localStorage
  // (wrapped-only users have to sync via the chat client). Inc5c-tail.
  // The relay's method_purpose (2026-11-21): the method, and for a PUT a BLAKE3 hash of the blob,
  // so a signed read is never a write and a signed write stores only this blob.
  async function vault_signSyncRequest(method, blob) {
    if (typeof window.getPqSignedAuth !== 'function') {
      console.warn('Vault sync: pq-relay-auth.js not loaded');
      return null;
    }
    let purpose = 'vault_sync\n' + method;
    if (typeof blob === 'string') {
      const h = typeof window.pqBlake3 === 'function' ? await window.pqBlake3(new TextEncoder().encode(blob)) : null;
      if (!h) return null;
      purpose += '\n' + Array.from(h, (b) => b.toString(16).padStart(2, '0')).join('');
    }
    return await window.getPqSignedAuth(purpose);
  }

  async function vault_syncToCloud() {
    const stored = localStorage.getItem(VAULT_LS_KEY);
    if (!stored) { alert(i18n.t('settings.web.vault.sync_none')); return; }
    const auth = await vault_signSyncRequest('PUT', stored);
    if (!auth) { alert(i18n.t('settings.web.vault.sync_no_identity')); return; }
    const btn = document.getElementById('vault-sec-cloud-sync-btn');
    if (btn) { btn.disabled = true; btn.textContent = i18n.t('settings.web.vault.syncing'); }
    try {
      const res = await fetch('/api/vault/sync', {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ ...auth, blob: stored })
      });
      if (!res.ok) { const t = await res.text(); throw new Error(t); }
      if (btn) { btn.textContent = '☁ ' + i18n.t('settings.web.vault.synced') + ' ✓'; setTimeout(() => { btn.disabled = false; btn.textContent = '☁ ' + i18n.t('chat.p2p_sync_button'); }, 3000); }
    } catch(e) {
      alert(i18n.t('settings.web.vault.sync_failed', { error: e.message }));
      if (btn) { btn.disabled = false; btn.textContent = '☁ ' + i18n.t('chat.p2p_sync_button'); }
    }
  }
  window.vault_syncToCloud = vault_syncToCloud;

  async function vault_restoreFromCloud() {
    const auth = await vault_signSyncRequest('POST');
    if (!auth) { alert(i18n.t('settings.web.vault.sync_no_identity')); return; }
    if (!await holdConfirm(i18n.t('settings.web.vault.cloud_confirm'), { seconds: 5 })) return;
    try {
      // A POST with the signed fields in the body: in the address they make about 10 KB, which nginx
      // refuses with 414 (BUG-518).
      const res = await fetch('/api/vault/sync', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(auth)
      });
      if (res.status === 404) { alert(i18n.t('settings.web.vault.cloud_none')); return; }
      if (!res.ok) { const t = await res.text(); throw new Error(t); }
      const { blob, updated_at } = await res.json();
      const date = new Date(updated_at).toLocaleString();
      if (!await holdConfirm(i18n.t('settings.web.vault.cloud_found', { date }), { seconds: 5 })) return;
      localStorage.setItem(VAULT_LS_KEY, blob);
      location.reload();
    } catch(e) {
      alert(i18n.t('settings.web.vault.cloud_failed', { error: e.message }));
    }
  }
  window.vault_restoreFromCloud = vault_restoreFromCloud;

  // ── Keyboard shortcuts ──

  document.addEventListener('keydown', e => {
    if (e.key === 'Escape') {
      if (document.getElementById('vault-sec-entry-modal-overlay').classList.contains('open')) {
        vault_closeEntryModal();
      }
    }
    if ((e.ctrlKey || e.metaKey) && e.key === 'l' && vault) {
      e.preventDefault();
      vault_lock();
    }
    if ((e.ctrlKey || e.metaKey) && e.key === 'n' && vault) {
      // Only intercept if vault section is active
      const sec = document.getElementById('sec-vault');
      if (sec && sec.classList.contains('active')) {
        e.preventDefault();
        vault_openNewEntryModal();
      }
    }
  });

  // ── Enter key on setup/lock fields ──
  const sp1 = document.getElementById('vault-sec-setup-pass1');
  if (sp1) sp1.addEventListener('keydown', e => { if (e.key === 'Enter') document.getElementById('vault-sec-setup-pass2').focus(); });
  const sp2 = document.getElementById('vault-sec-setup-pass2');
  if (sp2) sp2.addEventListener('keydown', e => { if (e.key === 'Enter') vault_doSetup(); });

  // ── Boot vault ──
  vault_determineInitialScreen();
})();

// ══════════════════════════════════════════════════════════════════════════════
// ── Settings-specific backup/recovery-phrase modals ──
// These are standalone versions that do not depend on chat app functions.
// Requires crypto.js to be loaded first.
// ══════════════════════════════════════════════════════════════════════════════

// ── Settings-specific backup/recovery-phrase modals ──
// These are standalone versions that don't depend on chat app functions.

// The protected setup (step G, docs/design/blocking-and-safe-mode.md 10h).
// While it is on, showing the recovery phrase, or saving a backup of the
// identity it comes from, needs the setup's PIN: whoever has the phrase can set
// a new PIN through "Forgot the PIN?". This page does not load the chat scripts
// that ask for the PIN, so here both are refused, with a line saying where the
// PIN opens them (the chat's Safety page). The setup is read the way
// /shared/protected.js protectedStateRead reads it: nothing kept, or a setup
// that says it is off, is off; anything else kept counts as on (fail closed).
// The three names below must match /shared/protected.js PROTECTED_STORAGE_KEY,
// PROTECTED_LABELS.phrase_needs_pin and PROTECTED_PRESETS_URL
// (scripts/tests/protected-web.test.js checks).
var SETTINGS_PROTECTED_KEY = 'humanity_protected_setup';
var SETTINGS_PHRASE_NEEDS_PIN = 'While the protected setup is on, showing the recovery phrase or saving a backup of this identity needs the PIN. In the chat, open Safety and choose Show the recovery phrase.';
var SETTINGS_PRESETS_URL = '/data/gui/safety_presets.json';

/** Is the protected setup on, on this device? */
function settingsProtectedOn() {
  var raw = null;
  try { raw = localStorage.getItem(SETTINGS_PROTECTED_KEY); } catch (e) { return false; }
  if (raw == null || raw === '') return false;
  var v = null;
  try { v = JSON.parse(raw); } catch (e) { v = null; }
  return !(v && typeof v === 'object' && v.on === false);
}

/** The line saying where the PIN opens the phrase: the preset's own label when the file has one, else this page's copy. */
async function settingsPhraseNeedsPinLine() {
  try {
    var r = await fetch(SETTINGS_PRESETS_URL, { cache: 'no-cache' });
    var j = r && r.ok ? await r.json() : null;
    if (window.i18n && window.i18n.texts) j = await window.i18n.texts('gui/safety_presets.json', j);
    var list = j && Array.isArray(j.presets) ? j.presets : [];
    var p = list.find(function (x) { return x && x.id === 'protected'; });
    var own = p && p.labels ? p.labels.phrase_needs_pin : null;
    if (typeof own === 'string' && own) return own;
  } catch (e) { /* the file could not be read: this page's copy */ }
  return SETTINGS_PHRASE_NEEDS_PIN;
}

/** With the protected setup on: say so and answer true (the caller shows nothing). Off: false. */
async function settingsRefusedWhileProtected() {
  if (!settingsProtectedOn()) return false;
  // Two sentences: kept up longer than the usual five seconds, so they can be read.
  settingsAlert(await settingsPhraseNeedsPinLine(), 12000);
  return true;
}

function settingsAlert(msg, ms) {
  var d = document.createElement('div');
  d.style.cssText = 'position:fixed;top:var(--space-xl);right:var(--space-xl);z-index:var(--z-tooltip);background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:8px;padding:var(--space-lg) var(--space-2xl);color:var(--set-card-ink);font-size:0.85rem;max-width:400px;box-shadow:0 8px 24px rgba(0,0,0,0.5);';
  d.textContent = msg;
  document.body.appendChild(d);
  setTimeout(function() { d.remove(); }, ms || 5000);
}

async function settingsOpenBackup() {
  // The file holds the identity the recovery phrase comes from (see above).
  if (await settingsRefusedWhileProtected()) return;
  var overlay = document.createElement('div');
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = '<div style="background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:14px;padding:1.75rem;width:100%;max-width:480px;color:var(--set-card-ink);">' +
    '<h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-md)">🔐 ' + i18n.html('settings.web.security.backup') + '</h2>' +
    '<p style="font-size:.8rem;color:var(--set-quiet-ink);line-height:1.5;margin:0 0 var(--space-xl)">' + i18n.html('settings.web.backup.save_intro') + '</p>' +
    '<input id="set-bkp-pass" type="password" placeholder="' + hosEsc(i18n.t('settings.web.backup.passphrase_new')) + '" autocomplete="new-password" style="width:100%;background:var(--set-field-bg);border:1px solid var(--set-line);border-radius:6px;padding:var(--space-md) var(--space-lg);color:var(--set-card-ink);font-size:.85rem;outline:none;box-sizing:border-box;margin-bottom:var(--space-md);">' +
    '<div style="display:flex;gap:var(--space-md);justify-content:flex-end;margin-top:var(--space-lg);">' +
    '<button id="set-bkp-cancel" style="background:none;border:1px solid var(--set-line-quiet);color:var(--set-quiet-ink);border-radius:7px;padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer">' + i18n.html('common.cancel') + '</button>' +
    '<button id="set-bkp-go" style="background:var(--accent);color:var(--set-on-accent);border:none;border-radius:7px;padding:var(--space-md) 1.2rem;font-size:.82rem;font-weight:700;cursor:pointer">' + i18n.html('files.item_view.download') + '</button>' +
    '</div>' +
    '<div id="set-bkp-msg" style="font-size:.75rem;margin-top:var(--space-md);min-height:1em;"></div>' +
    '</div>';
  document.body.appendChild(overlay);
  overlay.addEventListener('click', function(e) { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('#set-bkp-cancel').addEventListener('click', function() { overlay.remove(); });
  overlay.querySelector('#set-bkp-go').addEventListener('click', async function() {
    var pass = overlay.querySelector('#set-bkp-pass').value.trim();
    var msg = overlay.querySelector('#set-bkp-msg');
    if (pass.length < 8) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.vault.passphrase_short') + '</span>'; return; }
    this.disabled = true; this.textContent = i18n.t('settings.web.backup.encrypting');
    try {
      await exportEncryptedIdentityBackup(pass);
      msg.innerHTML = '<span style="color:var(--set-ok-ink)">✓ ' + i18n.html('settings.web.backup.downloaded') + '</span>';
      this.textContent = i18n.t('settings.web.backup.downloaded_button');
      localStorage.setItem('hos_key_protected', '1');
      checkBackupStatus();
    } catch(e) {
      msg.innerHTML = '<span style="color:var(--set-err-ink)">' + hosEsc(e.message) + '</span>';
      this.disabled = false; this.textContent = i18n.t('files.item_view.download');
    }
  });
  overlay.querySelector('#set-bkp-pass').addEventListener('keydown', function(e) { if (e.key === 'Enter') overlay.querySelector('#set-bkp-go').click(); });
}

function settingsOpenRestore() {
  var overlay = document.createElement('div');
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = '<div style="background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:14px;padding:1.75rem;width:100%;max-width:480px;color:var(--set-card-ink);">' +
    '<h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-md)">📥 ' + i18n.html('settings.web.security.restore_file') + '</h2>' +
    '<p style="font-size:.8rem;color:var(--set-err-ink);line-height:1.5;margin:0 0 var(--space-md)"><strong>' + i18n.html('settings.web.backup.restore_warning') + '</strong></p>' +
    '<p style="font-size:.8rem;color:var(--set-quiet-ink);line-height:1.5;margin:0 0 var(--space-xl)">' + i18n.html('settings.web.backup.restore_intro') + '</p>' +
    '<input id="set-rst-file" type="file" accept=".json,.bak" style="margin-bottom:var(--space-md);font-size:.82rem;color:var(--set-quiet-ink);">' +
    '<input id="set-rst-pass" type="password" placeholder="' + hosEsc(i18n.t('settings.web.backup.passphrase')) + '" style="width:100%;background:var(--set-field-bg);border:1px solid var(--set-line);border-radius:6px;padding:var(--space-md) var(--space-lg);color:var(--set-card-ink);font-size:.85rem;outline:none;box-sizing:border-box;margin-bottom:var(--space-md);">' +
    '<div style="display:flex;gap:var(--space-md);justify-content:flex-end;margin-top:var(--space-lg);">' +
    '<button id="set-rst-cancel" style="background:none;border:1px solid var(--set-line-quiet);color:var(--set-quiet-ink);border-radius:7px;padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer">' + i18n.html('common.cancel') + '</button>' +
    '<button id="set-rst-go" style="background:#e55;color:#fff;border:none;border-radius:7px;padding:var(--space-md) 1.2rem;font-size:.82rem;font-weight:700;cursor:pointer">' + i18n.html('settings.data.restore') + '</button>' +
    '</div>' +
    '<div id="set-rst-msg" style="font-size:.75rem;margin-top:var(--space-md);min-height:1em;"></div>' +
    '</div>';
  document.body.appendChild(overlay);
  overlay.addEventListener('click', function(e) { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('#set-rst-cancel').addEventListener('click', function() { overlay.remove(); });
  overlay.querySelector('#set-rst-go').addEventListener('click', async function() {
    var file = overlay.querySelector('#set-rst-file').files[0];
    var pass = overlay.querySelector('#set-rst-pass').value.trim();
    var msg = overlay.querySelector('#set-rst-msg');
    if (!file) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.file_missing') + '</span>'; return; }
    this.disabled = true; this.textContent = i18n.t('settings.web.backup.restoring');
    try {
      var text = await file.text();
      var data = JSON.parse(text);
      if (data.encrypted && !pass) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.passphrase_needed') + '</span>'; this.disabled = false; this.textContent = i18n.t('settings.data.restore'); return; }
      if (typeof importIdentityBackup === 'function') {
        var result = await importIdentityBackup(data, pass || undefined);
        localStorage.setItem('humanity_name', result.name);
        localStorage.setItem('humanity_pubkey', result.publicKeyHex);
        msg.innerHTML = '<span style="color:var(--set-ok-ink)">✓ ' + i18n.html('settings.web.backup.restored_name', { name: result.name }) + '</span>';
        setTimeout(function() { location.reload(); }, 1500);
      } else {
        msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.restore_missing_page') + '</span>';
        this.disabled = false; this.textContent = i18n.t('settings.data.restore');
      }
    } catch(e) {
      msg.innerHTML = '<span style="color:var(--set-err-ink)">' + hosEsc(e.message || i18n.t('settings.web.backup.decrypt_failed')) + '</span>';
      this.disabled = false; this.textContent = i18n.t('settings.data.restore');
    }
  });
}

async function settingsOpenSeed() {
  // With the protected setup on, the phrase is shown only in the chat, after the PIN (see above).
  if (await settingsRefusedWhileProtected()) return;
  try { await settingsIdentityReady; } catch(e) {}
  var mnemonic;
  try { mnemonic = await generateMnemonic(); } catch(e) { mnemonic = null; }
  if (!mnemonic) {
    // Say why, and change nothing. (A "Rotate Key" button used to sit here: it
    // replaced the identity with a fresh random key that no longer matched the
    // person's recovery phrase, while claiming a certificate would carry their
    // profile over. Nothing does: the relay's key-rotation route was deleted in
    // v0.265.0. Removed 2026-10-02.)
    settingsShowPhraseUnavailable();
    return;
  }
  var words = mnemonic.trim().split(/\s+/);
  var overlay = document.createElement('div');
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = '<div style="background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:14px;padding:1.75rem;width:100%;max-width:600px;color:var(--set-card-ink);max-height:90vh;overflow-y:auto;">' +
    '<h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ' + i18n.html('settings.web.backup.phrase_title') + '</h2>' +
    '<p style="font-size:.78rem;color:var(--set-err-ink);line-height:1.5;margin:0 0 var(--space-md)"><strong>' + i18n.html('settings.web.backup.phrase_warning') + '</strong></p>' +
    // The words go here covered, until Show the words (/shared/phrase-cover.js, 2026-10-16).
    '<div id="set-seed-cover" style="margin-bottom:var(--space-xl)"></div>' +
    '<div style="display:flex;gap:var(--space-md);flex-wrap:wrap;margin-bottom:var(--space-xl);">' +
    '<button id="set-seed-copy" style="background:none;border:1px solid var(--set-line-quiet);color:var(--set-soft-ink);border-radius:6px;padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer">📋 ' + i18n.html('settings.web.backup.phrase_copy') + '</button>' +
    '<span id="set-seed-msg" style="font-size:.7rem;color:var(--set-ok-ink);align-self:center;"></span>' +
    '</div>' +
    '<div style="display:flex;justify-content:flex-end"><button id="set-seed-done" style="background:var(--accent);color:var(--set-on-accent);border:none;border-radius:7px;padding:var(--space-md) 1.4rem;font-size:.82rem;font-weight:700;cursor:pointer">' + i18n.html('chat.modals.done') + '</button></div>' +
    '</div>';
  document.body.appendChild(overlay);
  if (typeof HosPhraseCover !== 'undefined') HosPhraseCover.words(overlay.querySelector('#set-seed-cover'), words.join(' '));
  overlay.addEventListener('click', function(e) { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('#set-seed-done').addEventListener('click', function() { overlay.remove(); localStorage.setItem('hos_vault_seed_nudge_dismissed', '1'); checkBackupStatus(); });
  overlay.querySelector('#set-seed-copy').addEventListener('click', function() {
    navigator.clipboard.writeText(mnemonic).then(function() {
      overlay.querySelector('#set-seed-msg').textContent = '✓ ' + i18n.t('settings.web.backup.phrase_copied');
      overlay.querySelector('#set-seed-copy').textContent = i18n.t('wallet.copied');
    });
  });
}

/**
 * Shown when View Recovery Phrase cannot produce the 24 words. It says why in
 * plain words and changes nothing on this device. For an identity this browser
 * holds no phrase for, it points to the page's two existing restore actions
 * (settingsOpenRestoreSeed / settingsOpenRestore); it never offers to make a
 * new identity, because a new key would not match the person's phrase.
 */
function settingsShowPhraseUnavailable() {
  // Same test crypto.js's bip39Words() applies before it will encode a phrase.
  var wordListLoaded = Array.isArray(window.BIP39_ENGLISH) && window.BIP39_ENGLISH.length === 2048;
  var toolsLoaded = typeof generateMnemonic === 'function';
  var pageDidNotLoad = !toolsLoaded || !wordListLoaded;

  var reason;
  if (!toolsLoaded) {
    reason = i18n.html('settings.web.backup.phrase_no_tools');
  } else if (!wordListLoaded) {
    reason = i18n.html('settings.web.backup.phrase_no_list');
  } else {
    reason = i18n.html('settings.web.backup.phrase_not_held');
  }

  var btnQuiet = 'background:none;border:1px solid var(--set-line-quiet);color:var(--set-quiet-ink);border-radius:7px;padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer';
  var btnMain = 'background:var(--accent);color:var(--set-on-accent);border:none;border-radius:7px;padding:var(--space-md) 1.4rem;font-size:.82rem;font-weight:700;cursor:pointer';
  var btnRestore = 'background:var(--set-info-bg);border:1px solid var(--set-info-border);color:var(--set-info-ink);border-radius:7px;padding:var(--space-md) var(--space-xl);font-size:.82rem;font-weight:600;cursor:pointer';

  var body = '<p style="font-size:.85rem;color:var(--set-card-ink);line-height:1.6;margin:0 0 var(--space-md)">' + reason + '</p>' +
    '<p style="font-size:.8rem;color:var(--set-quiet-ink);line-height:1.6;margin:0 0 var(--space-xl)">' + i18n.html('settings.web.backup.unchanged') + '</p>';
  var buttons;
  if (pageDidNotLoad) {
    buttons = '<button id="pu-close" style="' + btnQuiet + '">' + i18n.html('common.close') + '</button>' +
      '<button id="pu-reload" style="' + btnMain + '">' + i18n.html('settings.web.backup.reload') + '</button>';
  } else {
    body += '<p style="font-size:.8rem;color:var(--set-ink-2);line-height:1.6;margin:0 0 var(--space-md)">' +
        // The two rows of this page it sends the person to, by their own names, in bold.
        i18n.html('settings.web.backup.bring_back')
          .replace('{{words}}', () => '<strong>' + i18n.html('settings.account.restore_open') + '</strong>')
          .replace('{{file}}', () => '<strong>' + i18n.html('settings.web.security.restore_file') + '</strong>') +
      '</p>' +
      '<p style="font-size:.8rem;color:var(--set-quiet-ink);line-height:1.6;margin:0 0 var(--space-xl)">' +
        i18n.html('settings.web.backup.bring_back_replaces') +
      '</p>';
    buttons = '<button id="pu-close" style="' + btnQuiet + '">' + i18n.html('common.close') + '</button>' +
      '<button id="pu-restore-file" style="' + btnRestore + '">' + i18n.html('settings.web.security.restore_file') + '</button>' +
      '<button id="pu-restore-words" style="' + btnRestore + '">' + i18n.html('settings.account.restore_open') + '</button>';
  }

  var overlay = document.createElement('div');
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = '<div style="background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:14px;padding:1.75rem;width:100%;max-width:540px;color:var(--set-card-ink);max-height:90vh;overflow-y:auto;">' +
    '<h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-md)">' + i18n.html('settings.web.backup.phrase_unavailable') + '</h2>' +
    body +
    '<div style="display:flex;gap:var(--space-md);justify-content:flex-end;flex-wrap:wrap">' + buttons + '</div>' +
  '</div>';
  document.body.appendChild(overlay);
  overlay.addEventListener('click', function(e) { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('#pu-close').addEventListener('click', function() { overlay.remove(); });
  var reloadBtn = overlay.querySelector('#pu-reload');
  if (reloadBtn) reloadBtn.addEventListener('click', function() { location.reload(); });
  var wordsBtn = overlay.querySelector('#pu-restore-words');
  if (wordsBtn) wordsBtn.addEventListener('click', function() { overlay.remove(); settingsOpenRestoreSeed(); });
  var fileBtn = overlay.querySelector('#pu-restore-file');
  if (fileBtn) fileBtn.addEventListener('click', function() { overlay.remove(); settingsOpenRestore(); });
}

function settingsOpenRestoreSeed() {
  var overlay = document.createElement('div');
  overlay.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.85);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;padding:var(--space-xl);box-sizing:border-box;';
  overlay.innerHTML = '<div style="background:var(--set-card-bg);border:1px solid var(--set-line);border-radius:14px;padding:1.75rem;width:100%;max-width:540px;color:var(--set-card-ink);max-height:90vh;overflow-y:auto;">' +
    '<h2 style="font-size:1rem;font-weight:700;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ' + i18n.html('settings.account.restore_open') + '</h2>' +
    '<p style="font-size:.8rem;color:var(--set-err-ink);line-height:1.5;margin:0 0 var(--space-md)"><strong>' + i18n.html('settings.web.backup.words_warning') + '</strong></p>' +
    '<p style="font-size:.8rem;color:var(--set-quiet-ink);line-height:1.5;margin:0 0 var(--space-xl)">' + i18n.html('settings.web.backup.words_enter') + '</p>' +
    '<textarea id="set-rseed-words" rows="4" placeholder="' + hosEsc(i18n.t('settings.web.backup.words_placeholder')) + '" style="width:100%;background:var(--set-field-bg);border:1px solid var(--set-line);border-radius:6px;padding:var(--space-md) var(--space-lg);color:var(--set-card-ink);font-size:.85rem;outline:none;box-sizing:border-box;resize:vertical;font-family:monospace;"></textarea>' +
    '<div style="display:flex;gap:var(--space-md);justify-content:flex-end;margin-top:var(--space-lg);">' +
    '<button id="set-rseed-cancel" style="background:none;border:1px solid var(--set-line-quiet);color:var(--set-quiet-ink);border-radius:7px;padding:var(--space-md) var(--space-xl);font-size:.82rem;cursor:pointer">' + i18n.html('common.cancel') + '</button>' +
    '<button id="set-rseed-go" style="background:#e55;color:#fff;border:none;border-radius:7px;padding:var(--space-md) 1.2rem;font-size:.82rem;font-weight:700;cursor:pointer">' + i18n.html('settings.web.backup.words_button') + '</button>' +
    '</div>' +
    '<div id="set-rseed-msg" style="font-size:.75rem;margin-top:var(--space-md);min-height:1em;"></div>' +
    '</div>';
  document.body.appendChild(overlay);
  overlay.addEventListener('click', function(e) { if (e.target === overlay) overlay.remove(); });
  overlay.querySelector('#set-rseed-cancel').addEventListener('click', function() { overlay.remove(); });
  overlay.querySelector('#set-rseed-go').addEventListener('click', async function() {
    var words = overlay.querySelector('#set-rseed-words').value.trim();
    var msg = overlay.querySelector('#set-rseed-msg');
    if (!words) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.words_missing') + '</span>'; return; }
    var arr = words.split(/\s+/);
    if (arr.length !== 24) { msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.words_count', { n: arr.length }) + '</span>'; return; }
    this.disabled = true; this.textContent = i18n.t('settings.web.backup.restoring');
    try {
      if (typeof restoreIdentityFromMnemonic === 'function') {
        await restoreIdentityFromMnemonic(words);
        msg.innerHTML = '<span style="color:var(--set-ok-ink)">✓ ' + i18n.html('settings.web.backup.restored') + '</span>';
        setTimeout(function() { location.reload(); }, 1500);
      } else {
        msg.innerHTML = '<span style="color:var(--set-err-ink)">' + i18n.html('settings.web.backup.restore_missing') + '</span>';
        this.disabled = false; this.textContent = i18n.t('settings.web.backup.words_button');
      }
    } catch(e) {
      msg.innerHTML = '<span style="color:var(--set-err-ink)">' + hosEsc(e.message || i18n.t('settings.web.backup.words_invalid')) + '</span>';
      this.disabled = false; this.textContent = i18n.t('settings.web.backup.words_button');
    }
  });
}
