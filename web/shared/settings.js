/**
 * Humanity Settings Panel
 * Auto-initializes. Stores preferences in localStorage as `humanity_settings`.
 * Applies CSS variable overrides on load.
 */
(function () {
  const DEFAULTS = window.HOS_DEFAULTS || {};
  const STORAGE_KEY = window.HOS_STORAGE_KEY || 'humanity_settings';

  // AUTO-GENERATED FROM data/themes/presets.json, do not edit by hand.
  // AUTO-GENERATED FROM data/themes/presets.json — do not edit by hand.
  const ACCENT_PRESETS = [
    { name: "Orange", color: "#ed8c24" },
    { name: "Blue", color: "#4488ff" },
    { name: "Green", color: "#44cc66" },
    { name: "Purple", color: "#9944ff" },
    { name: "Red", color: "#ee4444" },
    { name: "Pink", color: "#ee44aa" }
  ];

  const FONT_SIZES = [
    { label: "Small", value: "small", size: "14px" }, // i18n-exempt: shown by key (SIZE_KEYS below)
    { label: "Medium", value: "medium", size: "16px" }, // i18n-exempt: shown by key (SIZE_KEYS below)
    { label: "Large", value: "large", size: "18px" }, // i18n-exempt: shown by key (SIZE_KEYS below)
    { label: "XL", value: "xl", size: "20px" } // i18n-exempt: shown by key (SIZE_KEYS below)
  ];

  const THEMES = {
    dark: {
      "--bg": "#000000",
      "--bg-secondary": "#010101",
      "--bg-card": "#040404",
      "--bg-input": "#010101",
      "--text": "#e8e8ea",
      "--text-muted": "#94949f",
      "--border": "#2a2a35"
    },
    midnight: {
      "--bg": "#080812",
      "--bg-secondary": "#10101e",
      "--bg-card": "#0c0c18",
      "--bg-input": "#16162a",
      "--text": "#d0d0e0",
      "--text-muted": "#777",
      "--border": "#252540"
    },
    oled: {
      "--bg": "#000000",
      "--bg-secondary": "#0a0a0a",
      "--bg-card": "#050505",
      "--bg-input": "#111111",
      "--text": "#e0e0e0",
      "--text-muted": "#777",
      "--border": "#222222"
    }
  };
  // END AUTO-GENERATED.
  // END AUTO-GENERATED.

  // Every variable a preset can paint inline, so switching away from one
  // clears all of it (applySettings).
  const PRESET_VARS = Array.from(new Set(
    Object.values(THEMES).reduce((all, t) => all.concat(Object.keys(t)), [])
  ));

  function load() {
    try { return Object.assign({}, DEFAULTS, JSON.parse(localStorage.getItem(STORAGE_KEY))); }
    catch { return Object.assign({}, DEFAULTS); }
  }

  function save(settings) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }

  function hexToRgb(hex) {
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return { r, g, b };
  }

  function darken(hex, amount) {
    const { r, g, b } = hexToRgb(hex);
    const d = (v) => Math.max(0, Math.round(v * (1 - amount)));
    return '#' + [d(r), d(g), d(b)].map(v => v.toString(16).padStart(2, '0')).join('');
  }

  function applySettings(settings) {
    const doc = document.documentElement;

    // Theme. One choice, settings.theme: dark (the default), light, system,
    // or the dark presets midnight and oled. shell.js owns light and dark
    // (data-theme="light" on <html>, and theme.css's light palette); the
    // presets are painted here as inline variables.
    //
    // NEVER write the base palette inline for dark or light. An inline
    // variable on <html> outranks every stylesheet rule, and until 2026-10-19
    // this function wrote the dark palette inline on every page load, so
    // choosing the light theme recoloured only the top menu (whose light rules
    // used literal colours) while every page stayed dark. Dark needs nothing
    // inline: theme.css's :root already holds exactly these values.
    const resolved = typeof window.hosApplyTheme === 'function'
      ? window.hosApplyTheme(settings.theme)
      : (settings.theme === 'light' ? 'light' : 'dark');
    PRESET_VARS.forEach(k => doc.style.removeProperty(k));
    if (settings.theme !== 'dark' && THEMES[settings.theme]) {
      Object.entries(THEMES[settings.theme]).forEach(([k, v]) => doc.style.setProperty(k, v));
    }

    // Accent. The default accent in the light theme is left to theme.css,
    // whose light palette darkens it so links read on a light page (#ed8c24
    // there is 2.4:1). A chosen accent is the person's own and applies in both.
    const accent = settings.accent || DEFAULTS.accent;
    if (resolved === 'light' && String(accent).toLowerCase() === String(DEFAULTS.accent).toLowerCase()) {
      ['--accent', '--accent-hover', '--accent-dim'].forEach(k => doc.style.removeProperty(k));
    } else {
      const { r, g, b } = hexToRgb(accent);
      doc.style.setProperty('--accent', accent);
      doc.style.setProperty('--accent-hover', darken(accent, 0.15));
      doc.style.setProperty('--accent-dim', `rgba(${r},${g},${b},0.15)`);
    }

    // Text size, in pixels, only where the person chose one: a browser set to larger text keeps it. This is
    // the one script that sets it (2026-12-23); theme.css gives every size as a share of it.
    const named = FONT_SIZES.find(f => f.value === settings.fontSize && f.value !== DEFAULTS.fontSize);
    const px = settings.fontSizePx;
    const size = px && px !== DEFAULTS.fontSizePx ? px + 'px' : named && named.size;
    if (size) doc.style.setProperty('font-size', size); else doc.style.removeProperty('font-size');

    // Icon weight + size
    const iw = settings.iconWeight ?? DEFAULTS.iconWeight;
    doc.style.setProperty('--icon-weight', iw);
    localStorage.setItem('hos_icon_weight', iw);
    if (window.hosSetIconWeight) window.hosSetIconWeight(iw);

    const is = settings.iconSize ?? DEFAULTS.iconSize;
    doc.style.setProperty('--icon-size', is + 'px');

    // Corners: the theme's (theme.css, from theme.ron) unless the person chose their own, then
    // sm and lg in proportion.
    const br = settings.cornerRadius;
    if (typeof br === 'number') {
      doc.style.setProperty('--radius', br + 'px');
      doc.style.setProperty('--radius-sm', Math.max(1, Math.round(br * 0.5)) + 'px');
      doc.style.setProperty('--radius-lg', Math.round(br * 1.5) + 'px');
    } else {
      ['--radius', '--radius-sm', '--radius-lg'].forEach((v) => doc.style.removeProperty(v));
    }

    // Content width
    const cw = settings.contentWidth ?? 0;
    doc.style.setProperty('--content-width', cw === 0 ? 'none' : cw + 'px');

    // Line height
    // Line spacing: the theme's (1.6, docs/design/typography.md) unless the person chose their own.
    const lh = settings.lineSpacing;
    if (typeof lh === 'number') {
      doc.style.setProperty('--line-height', lh);
      doc.style.setProperty('line-height', lh);
    } else {
      doc.style.removeProperty('--line-height');
      doc.style.removeProperty('line-height');
    }

    // UI Spacing scale, multiply base spacing values
    const ss = settings.spacingScale ?? 100;
    if (ss !== 100) {
      const scale = ss / 100;
      doc.style.setProperty('--space-xs', (0.15 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-sm', (0.3 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-md', (0.5 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-lg', (0.75 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-xl', (1.0 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-2xl', (1.5 * scale).toFixed(3) + 'rem');
      doc.style.setProperty('--space-3xl', (2.0 * scale).toFixed(3) + 'rem');
    }

    // Compact mode
    if (settings.compact) doc.setAttribute('data-compact', '');
    else doc.removeAttribute('data-compact');

    // Semantic color overrides
    if (settings.successColour) doc.style.setProperty('--success', settings.successColour);
    if (settings.dangerColour) doc.style.setProperty('--danger', settings.dangerColour);
    if (settings.warningColour) doc.style.setProperty('--warning', settings.warningColour);

    // Expose settings globally for other scripts
    window.humanitySettings = settings;
  }

  function isOnChat() {
    return location.pathname.startsWith('/chat');
  }

  // ── Inject gear icon into nav ──
  function injectGearButton() {
    const nav = document.querySelector('.hub-nav');
    if (!nav) return;
    // shell.js already renders a /settings nav tab, don't add a second one
    if (nav.querySelector('a[href="/settings"]')) return;
    const spacer = nav.querySelector('.spacer');
    if (!spacer) return;

    const gear = document.createElement('button');
    gear.className = 'tab';
    gear.textContent = '⚙️';
    gear.title = 'Settings'; // i18n-exempt: nav.settings in English, on a page whose words load after this
    gear.setAttribute('data-i18n-title', 'nav.settings');
    if (window.i18n) gear.title = i18n.t('nav.settings');
    gear.style.cssText = 'font-size:1rem;padding:var(--space-sm) var(--space-xl);border:none;background:transparent;cursor:pointer;';
    gear.addEventListener('click', togglePanel);
    spacer.parentNode.insertBefore(gear, spacer);
  }

  // ── Settings Panel ──
  let panelEl = null;

  // The presets' colours and sizes by key (their words above are the presets file's own). One the
  // file adds that has no key yet shows the file's word.
  const COLOR_KEYS = {
    Orange: 'settings.web.panel.color.orange', Blue: 'settings.web.panel.color.blue', Green: 'settings.web.panel.color.green',
    Purple: 'settings.web.panel.color.purple', Red: 'settings.web.panel.color.red', Pink: 'settings.web.panel.color.pink'
  };
  const SIZE_KEYS = {
    small: 'widgets_page.radio_small', medium: 'widgets_page.radio_medium',
    large: 'widgets_page.radio_large', xl: 'settings.web.panel.size_xl'
  };
  const wordOf = (keys, id, word) => (keys[id] ? i18n.t(keys[id]) : word);

  function togglePanel() {
    if (panelEl) { closePanel(); return; }
    openPanel();
  }

  function closePanel() {
    if (panelEl) { panelEl.remove(); panelEl = null; }
  }

  function openPanel() {
    if (panelEl) return;
    const settings = load();

    const overlay = document.createElement('div');
    overlay.id = 'humanity-settings-overlay';
    overlay.style.cssText = 'position:fixed;top:0;left:0;right:0;bottom:0;background:rgba(0,0,0,0.6);z-index:var(--z-shade);display:flex;align-items:center;justify-content:center;';
    overlay.addEventListener('click', (e) => { if (e.target === overlay) closePanel(); });

    const modal = document.createElement('div');
    modal.style.cssText = 'background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius-lg);max-width:480px;width:90%;max-height:85vh;overflow-y:auto;padding:var(--space-2xl);position:relative;';

    const closeBtn = document.createElement('button');
    closeBtn.textContent = '✕';
    closeBtn.style.cssText = 'position:absolute;top:0.6rem;right:0.8rem;background:none;border:none;color:var(--text-muted);font-size:1.1rem;cursor:pointer;';
    closeBtn.onclick = closePanel;

    const title = document.createElement('h2');
    title.textContent = '⚙️ ' + i18n.t('nav.settings');
    title.style.cssText = 'font-size:1.1rem;color:var(--accent);margin-bottom:1rem;';

    modal.appendChild(closeBtn);
    modal.appendChild(title);

    // ── Accent Color ──
    const accentSection = section('🎨 ' + i18n.t('settings.web.look.accent'));
    const presetRow = document.createElement('div');
    presetRow.style.cssText = 'display:flex;gap:var(--space-xl);flex-wrap:wrap;margin-bottom:var(--space-xl);';
    ACCENT_PRESETS.forEach(p => {
      const btn = document.createElement('button');
      btn.style.cssText = `width:32px;height:32px;border-radius:50%;border:2px solid ${settings.accent === p.color ? '#fff' : 'transparent'};background:${p.color};cursor:pointer;transition:border-color 0.15s;`;
      btn.title = wordOf(COLOR_KEYS, p.name, p.name);
      btn.onclick = () => {
        settings.accent = p.color;
        save(settings);
        applySettings(settings);
        closePanel();
        openPanel();
      };
      presetRow.appendChild(btn);
    });
    accentSection.appendChild(presetRow);

    const customRow = document.createElement('div');
    customRow.style.cssText = 'display:flex;align-items:center;gap:var(--space-xl);';
    const colorInput = document.createElement('input');
    colorInput.type = 'color';
    colorInput.value = settings.accent;
    colorInput.style.cssText = 'width:36px;height:28px;border:none;background:none;cursor:pointer;';
    const colorLabel = document.createElement('span');
    colorLabel.style.cssText = 'font-size:0.8rem;color:var(--text-muted);';
    colorLabel.textContent = i18n.t('settings.web.panel.custom_color', { color: settings.accent });
    colorInput.oninput = () => {
      settings.accent = colorInput.value;
      colorLabel.textContent = i18n.t('settings.web.panel.custom_color', { color: colorInput.value });
      save(settings);
      applySettings(settings);
    };
    customRow.appendChild(colorInput);
    customRow.appendChild(colorLabel);
    accentSection.appendChild(customRow);
    modal.appendChild(accentSection);

    // ── Font Size ──
    const fsSection = section('🔤 ' + i18n.t('settings.font_size'));
    const fsRow = document.createElement('div');
    fsRow.style.cssText = 'display:flex;gap:var(--space-md);';
    FONT_SIZES.forEach(f => {
      const btn = pill(wordOf(SIZE_KEYS, f.value, f.label), settings.fontSize === f.value);
      btn.onclick = () => {
        settings.fontSize = f.value;
        save(settings);
        applySettings(settings);
        closePanel();
        openPanel();
      };
      fsRow.appendChild(btn);
    });
    fsSection.appendChild(fsRow);
    modal.appendChild(fsSection);

    // ── Theme ──
    const themeSection = section('🌙 ' + i18n.t('settings.theme'));
    const themeRow = document.createElement('div');
    themeRow.style.cssText = 'display:flex;flex-wrap:wrap;gap:var(--space-md);';
    // The same choices as the Settings page's Color Scheme select.
    [[i18n.t('settings.web.look.theme_dark'), 'dark'], [i18n.t('settings.web.look.theme_light'), 'light'],
      [i18n.t('settings.web.look.theme_system'), 'system'], [i18n.t('settings.web.look.theme_midnight'), 'midnight'],
      [i18n.t('settings.web.look.theme_oled'), 'oled']].forEach(([label, val]) => {
      const btn = pill(label, (settings.theme || 'dark') === val);
      btn.onclick = () => {
        settings.theme = val;
        save(settings);
        applySettings(settings);
        closePanel();
        openPanel();
      };
      themeRow.appendChild(btn);
    });
    themeSection.appendChild(themeRow);
    modal.appendChild(themeSection);

    // ── Chat-specific ──
    if (isOnChat()) {
      const chatSection = section('💬 ' + i18n.t('settings.web.panel.chat'));

      // Timestamp mode
      const tsLabel = document.createElement('div');
      tsLabel.style.cssText = 'font-size:0.8rem;color:var(--text-muted);margin-bottom:var(--space-sm);';
      tsLabel.textContent = i18n.t('settings.web.panel.timestamps');
      chatSection.appendChild(tsLabel);
      const tsRow = document.createElement('div');
      tsRow.style.cssText = 'display:flex;gap:var(--space-md);margin-bottom:var(--space-xl);';
      [[i18n.t('settings.web.panel.timestamps_relative'), 'relative'],
        [i18n.t('settings.web.panel.timestamps_absolute'), 'absolute']].forEach(([label, val]) => {
        const btn = pill(label, settings.timestampMode === val);
        btn.onclick = () => {
          settings.timestampMode = val;
          save(settings);
          applySettings(settings);
          closePanel();
          openPanel();
        };
        tsRow.appendChild(btn);
      });
      chatSection.appendChild(tsRow);

      // Sound toggle, syncs with chat's 🔔 menu
      const soundRow = document.createElement('label');
      soundRow.style.cssText = 'display:flex;align-items:center;gap:var(--space-xl);font-size:0.8rem;color:var(--text);cursor:pointer;margin-bottom:var(--space-md);';
      const soundCb = document.createElement('input');
      soundCb.type = 'checkbox';
      // Read from chat's own localStorage key for truth
      const chatSoundEnabled = localStorage.getItem('humanity_sound_enabled') !== 'false';
      soundCb.checked = chatSoundEnabled;
      soundCb.style.accentColor = 'var(--accent)';
      soundCb.onchange = () => {
        settings.soundEnabled = soundCb.checked;
        save(settings);
        applySettings(settings);
        // Sync with chat's sound-enabled checkbox
        const existing = document.getElementById('sound-enabled');
        if (existing && existing.checked !== soundCb.checked) {
          existing.checked = soundCb.checked;
          existing.dispatchEvent(new Event('change'));
        }
        // Also update chat's localStorage directly
        localStorage.setItem('humanity_sound_enabled', soundCb.checked);
        // Update the chat header speaker icon
        const toggle = document.getElementById('sound-toggle');
        if (toggle) toggle.textContent = soundCb.checked ? '🔊' : '🔇';
      };
      soundRow.appendChild(soundCb);
      soundRow.appendChild(document.createTextNode('🔔 ' + i18n.t('chat.phone.sounds')));
      chatSection.appendChild(soundRow);

      // "Open sound picker" button, opens the chat's existing sound menu
      const soundPickerBtn = document.createElement('button');
      soundPickerBtn.textContent = '🎵 ' + i18n.t('settings.web.panel.choose_sound');
      soundPickerBtn.style.cssText = 'background:var(--bg-input);border:1px solid var(--border);color:var(--text-muted);padding:var(--space-md) var(--space-lg);border-radius:var(--radius);font-size:0.78rem;cursor:pointer;font-family:inherit;display:block;';
      soundPickerBtn.onmouseenter = () => { soundPickerBtn.style.borderColor = 'var(--accent)'; };
      soundPickerBtn.onmouseleave = () => { soundPickerBtn.style.borderColor = 'var(--border)'; };
      soundPickerBtn.onclick = () => {
        closePanel();
        // Open the chat's existing sound menu
        if (typeof toggleSoundMenu === 'function') toggleSoundMenu();
      };
      chatSection.appendChild(soundPickerBtn);

      modal.appendChild(chatSection);
    }

    // ── Export/Import Data ──
    const dataSection = section('💾 ' + i18n.t('settings.web.panel.data'));

    const exportBtn = document.createElement('button');
    exportBtn.textContent = '📤 ' + i18n.t('settings.web.advanced.export');
    exportBtn.style.cssText = 'background:var(--bg-input);border:1px solid var(--border);color:var(--text);padding:var(--space-md) var(--space-xl);border-radius:var(--radius);font-size:0.8rem;cursor:pointer;width:100%;margin-bottom:var(--space-md);font-family:inherit;';
    exportBtn.onmouseenter = () => { exportBtn.style.borderColor = 'var(--accent)'; };
    exportBtn.onmouseleave = () => { exportBtn.style.borderColor = 'var(--border)'; };
    exportBtn.onclick = () => {
      const data = {
        identity: {
          name: localStorage.getItem('humanity_name') || 'Unknown',
          publicKey: window.myKey || ''
        },
        settings: (() => { try { return JSON.parse(localStorage.getItem('humanity_settings') || '{}'); } catch { return {}; } })(),
        notes: (() => { try { return JSON.parse(localStorage.getItem('humanity_notes') || '[]'); } catch { return []; } })(),
        todos: (() => { try { return JSON.parse(localStorage.getItem('humanity_todos') || '[]'); } catch { return []; } })(),
        garden: (() => { try { return JSON.parse(localStorage.getItem('humanity_garden') || '{}'); } catch { return {}; } })(),
        pins: (() => { try { return JSON.parse(localStorage.getItem('humanity_pins') || '[]'); } catch { return []; } })(),
        exportedAt: new Date().toISOString()
      };
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      const name = data.identity.name.replace(/[^a-zA-Z0-9_-]/g, '');
      const date = new Date().toISOString().slice(0, 10);
      a.href = url;
      a.download = `humanity-backup-${name}-${date}.json`;
      a.click();
      URL.revokeObjectURL(url);
    };
    dataSection.appendChild(exportBtn);

    const importBtn = document.createElement('button');
    importBtn.textContent = '📥 ' + i18n.t('settings.web.advanced.import');
    importBtn.style.cssText = 'background:var(--bg-input);border:1px solid var(--border);color:var(--text);padding:var(--space-md) var(--space-xl);border-radius:var(--radius);font-size:0.8rem;cursor:pointer;width:100%;font-family:inherit;';
    importBtn.onmouseenter = () => { importBtn.style.borderColor = 'var(--accent)'; };
    importBtn.onmouseleave = () => { importBtn.style.borderColor = 'var(--border)'; };
    importBtn.onclick = () => {
      const input = document.createElement('input');
      input.type = 'file';
      input.accept = '.json';
      input.onchange = (e) => {
        const file = e.target.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = (ev) => {
          try {
            const data = JSON.parse(ev.target.result);
            // Validate
            if (!data.exportedAt) {
              alert(i18n.t('settings.web.panel.import_not_a_backup'));
              return;
            }
            // Merge into localStorage
            if (data.settings) localStorage.setItem('humanity_settings', JSON.stringify(data.settings));
            if (data.notes) localStorage.setItem('humanity_notes', JSON.stringify(data.notes));
            if (data.todos) localStorage.setItem('humanity_todos', JSON.stringify(data.todos));
            if (data.garden) localStorage.setItem('humanity_garden', JSON.stringify(data.garden));
            if (data.pins) localStorage.setItem('humanity_pins', JSON.stringify(data.pins));
            // Re-apply settings
            if (data.settings) {
              applySettings(Object.assign({}, DEFAULTS, data.settings));
            }
            alert(i18n.t('settings.web.panel.imported'));
            closePanel();
          } catch (err) {
            alert(i18n.t('settings.web.panel.import_failed', { error: err.message }));
          }
        };
        reader.readAsText(file);
      };
      input.click();
    };
    dataSection.appendChild(importBtn);
    modal.appendChild(dataSection);

    // ── Reset ──
    const resetBtn = document.createElement('button');
    resetBtn.textContent = '↺ ' + i18n.t('settings.widgets.reset');
    resetBtn.style.cssText = 'margin-top:var(--space-xl);background:var(--bg-input);border:1px solid var(--border);color:var(--text-muted);padding:var(--space-md) var(--space-xl);border-radius:var(--radius);font-size:0.8rem;cursor:pointer;width:100%;';
    resetBtn.onmouseenter = () => { resetBtn.style.borderColor = 'var(--danger, #c44)'; resetBtn.style.color = 'var(--danger, #c44)'; };
    resetBtn.onmouseleave = () => { resetBtn.style.borderColor = 'var(--border)'; resetBtn.style.color = 'var(--text-muted)'; };
    resetBtn.onclick = () => {
      localStorage.removeItem(STORAGE_KEY);
      applySettings(DEFAULTS);
      closePanel();
      // Remove inline styles to restore CSS defaults
      const doc = document.documentElement;
      [...doc.style].forEach(p => doc.style.removeProperty(p));
      applySettings(DEFAULTS);
    };
    modal.appendChild(resetBtn);

    overlay.appendChild(modal);
    document.body.appendChild(overlay);
    panelEl = overlay;
  }

  // Helpers
  function section(label) {
    const div = document.createElement('div');
    div.style.cssText = 'margin-bottom:var(--space-xl);';
    const h = document.createElement('div');
    h.style.cssText = 'font-size:0.85rem;font-weight:600;color:var(--text);margin-bottom:var(--space-md);';
    h.textContent = label;
    div.appendChild(h);
    return div;
  }

  function pill(text, active) {
    const btn = document.createElement('button');
    btn.textContent = text;
    btn.style.cssText = `padding:var(--space-sm) var(--space-lg);border-radius:var(--radius-lg);font-size:0.78rem;cursor:pointer;border:1px solid ${active ? 'var(--accent)' : 'var(--border)'};background:${active ? 'var(--accent-dim)' : 'var(--bg-input)'};color:${active ? 'var(--accent)' : 'var(--text-muted)'};font-family:inherit;`;
    return btn;
  }

  // ── Sync: listen for chat's sound toggle changes ──
  function observeChatSoundToggle() {
    const chatCb = document.getElementById('sound-enabled');
    if (!chatCb || chatCb._settingsObserved) return;
    chatCb._settingsObserved = true;
    chatCb.addEventListener('change', () => {
      const settings = load();
      settings.soundEnabled = chatCb.checked;
      save(settings);
    });
  }
  // Check periodically since chat elements load dynamically
  const _syncInterval = setInterval(() => {
    observeChatSoundToggle();
    if (document.getElementById('sound-enabled')) clearInterval(_syncInterval);
  }, 2000);

  // ── Migration: merge old hos_settings_v1 into humanity_settings ──
  (function() {
    try {
      var old = localStorage.getItem('hos_settings_v1');
      if (!old) return;
      var oldData = JSON.parse(old);
      var current = JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}');
      Object.keys(oldData).forEach(function(k) {
        if (current[k] === undefined) current[k] = oldData[k];
      });
      localStorage.setItem(STORAGE_KEY, JSON.stringify(current));
      localStorage.removeItem('hos_settings_v1');
    } catch(e) {}
  })();

  // ── Init ──
  // shell.js calls this when the theme changes in another tab or on the device.
  window.hosApplySettings = () => applySettings(load());
  applySettings(load());
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => { injectGearButton(); observeChatSoundToggle(); });
  } else {
    injectGearButton();
    observeChatSoundToggle();
  }
})();
