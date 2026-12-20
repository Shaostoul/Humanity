/* shared/defaults.js, Single source of truth for all settings defaults.
   Loaded before settings.js and settings-app.js via <script> tag. */
(function () {
  'use strict';
  window.HOS_STORAGE_KEY = 'humanity_settings';
  window.HOS_DEFAULTS = {
    // Core UI
    // Mirrors the native accent token in data/gui/theme.ron (--accent in the
    // generated theme.css). Keep in sync if theme.ron's accent changes.
    accent: '#ed8c24',
    theme: 'dark',
    fontSize: 'medium',
    fontSizePx: 16,
    // Theme customizer
    iconWeight: 3,
    iconSize: 20,
    // The corners and the line spacing have no default here: they are the theme's (theme.css,
    // generated from theme.ron), which Settings change only when a person moves their slider.
    contentWidth: 0,
    spacingScale: 100,
    // A person's own state colours over the theme's (empty: the theme's). The stored names changed on
    // 2026-12-19 with their meaning (kept only while they differ from the theme), as did the corners'
    // and the line spacing's, because the old page saved its own numbers whether or not anyone chose.
    successColour: '',
    dangerColour: '',
    warningColour: '',
    // Space background (faint galactic-core image behind every page)
    'space-bg': true,
    // Audio/chat
    soundEnabled: true,
    timestampMode: 'relative',
    // How the time beside a message is written, and in which zone (2026-10-24): the desktop
    // app's Settings > Timestamp format and Time zone (src/gui/pages/chat/timestamps.rs), whose
    // config strings these are. Read by chat/view/timestampPill.js.
    timestamp_format: 'hour_min',
    timestamp_zone: 'local',
    // Layout
    compact: false,
    'font-size': 'medium',
    // Navigation
    'rgb-nav': true,
    'nav-tips': true,
    // The hint mode (2026-10-22): 'full' | 'hover' | 'off', as the desktop app's
    // Settings > Appearance; shell.js applies it as <html data-hints>.
    hint_display: 'full',
    // Notifications
    'notif-dm': true,
    'notif-group': true,
    'notif-mention': true,
    'notif-quests': true,
    'notif-cal': true,
    // What a notice shows (2026-10-30, docs/design/notifications.md): 'nothing' | 'name' |
    // 'name_and_text', as the desktop's Settings > Notifications. Who it is from by default.
    'notif-show': 'name',
    // Privacy (BUG-235, 2026-11-03: 'who-dm', 'show-online', 'read-receipts', 'discoverable' and
    // 'local-only' were removed with the Settings switches that wrote them; nothing read them.)
    analytics: false,
    // Chat
    'enter-send': true,
    timestamps: 'hover',
    'msg-group': true,
    'relay-url': '',
    // App
    language: 'en',
    'date-fmt': 'mdy',
    'time-fmt': '12h',
    'launch-chat': false,
    autosave: '60',
    // Account
    'display-name': '',
    'debug-panel': false,
    'verbose-log': false,
    // Accessibility
    'reduce-motion': false,
    'no-rgb': false,
    'high-contrast': false,
    'colorblind': 'none',
    'focus-ring': false,
    'dyslexia-font': false,
    'aria-enhanced': false,
    // Audio/Video devices
    'mic-device': '',
    'mic-gain': '100',
    'speaker-device': '',
    'speaker-vol': '100',
    'camera-device': '',
    'video-quality': '720',
    // What volume a video starts at (2026-11-06; web/shared/video-volume.js): 'last' or 'set', and
    // the set volume in percent, as the desktop app's Settings > Audio > Videos.
    'video-start': 'last',
    'video-start-pct': '100',
    // Security
    'auto-lock': '30',
    // (The Do Not Disturb section's presence, status, quiet hours and exceptions, and the
    // "Notification Sound" switch, were removed with notifications rung 2, 2026-10-31: nothing read
    // them. Quiet hours and their exceptions are the person's synced notification_prefs, kept on
    // their server; docs/design/notifications.md.)
  };
})();
