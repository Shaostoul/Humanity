// This account's other devices, for the words under Unfollow and Block (2026-11-29, BUG-437).
//
// Each device linked to a name by a link code has a key of its own and gives friendship passes of
// its own, and one device cannot yet take back a pass another gave: Unfollow and Block on this
// device take back only what THIS device gave. Until the person's devices tell each other (the
// device cards of docs/design/dm-forward-secrecy.md, rung 1), the apps say so where Unfollow and
// Block are, naming the other devices from the server's device list. The desktop's twin is
// src/gui/pages/own_profile.rs `other_devices_words`.
//
// A classic script in the browser (window.HosOtherDevices) and a CommonJS module under Node.

(function (root) {
  'use strict';

  /** The other devices of a device list (the relay's `device_list` entries), each named by its label,
   *  or by the start of its key when it has none. */
  function others(devices) {
    return (Array.isArray(devices) ? devices : [])
      .filter((d) => d && !d.is_current && typeof d.public_key === 'string' && d.public_key)
      .map((d) => (typeof d.label === 'string' && d.label.trim()) ? d.label.trim() : d.public_key.slice(0, 8));
  }

  /** The words for under Unfollow and Block when the account has other devices, else '' (`t` is
   *  i18n.t). */
  function note(devices, t) {
    const names = others(devices);
    if (!names.length || typeof t !== 'function') return '';
    return t('person.other_devices_note', { devices: names.join(', ') });
  }

  const api = { others, note };
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.HosOtherDevices = api;
})(typeof window !== 'undefined' ? window : null);
