/* shared/defaults.js, Single source of truth for all settings defaults.
   Loaded before settings.js and settings-app.js via <script> tag. */
(function () {
  'use strict';
  window.HOS_STORAGE_KEY = 'humanity_settings';
  window.HOS_DEFAULTS = {
    // Core UI
    // Dark pages, light ones, or 'system': as the device is set.
    theme: 'dark',
    // The size of everything, in percent of the browser's own text size, 100 to 200, as the app's (the top
    // bar's size button, shell.js; Settings > Basics; the Theme page).
    sizePercent: 100,
    // The Theme page (/theme)
    menuIconSize: 20,
    // How the icons are drawn (icon_line, icon_border, ...) starts from the look they come with, which
    // shared/icons.js holds.
    // The theme's own values, every colour and size, have no default here: they are theme.css's
    // (generated from theme.ron), over which a person's own go (settings.js).
    contentWidth: 0,
    spacingScale: 100,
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
    // A setting's words (2027-01-01): 'asked' (behind its ?) | 'always' | 'off', as the desktop app's
    // Settings > Look and language; shell.js applies it as <html data-hints>.
    hint_display: 'asked',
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
    'debug-panel': false,
    'verbose-log': false,
    // Accessibility
    'reduce-motion': false,
    'no-rgb': false,
    'press-once': false,
    'high-contrast': false,
    'focus-ring': false,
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
