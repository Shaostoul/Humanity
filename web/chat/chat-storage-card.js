// ── chat-storage-card.js ──────────────────────────────────────────────────
// When the browser will not promise to keep this site's data (2026-12-08; gap
// C11 (b) of docs/design/mobile-pilot.md, "Losing a phone").
//
// The website keeps the account's key and the direct messages in this browser
// (IndexedDB). A browser may clear a site's data to free space or after weeks
// without a visit unless it has promised not to, which is what
// navigator.storage.persist() asks for (web/chat/crypto.js
// requestPersistentStorage). Until now its answer went only to the console, so
// a person whose browser said no was never told. Now, on the chat page, a small
// card above the messages says in plain words what that means and what to do:
// keep the recovery phrase written down; adding the site to the home screen,
// bookmarking it or using it often makes a browser more likely to keep it.
// "Got it" hides it for good in this browser (hos_storage_card), and it comes
// back only if the browser's data for the site is cleared, which is exactly
// when it is worth saying again.
//
// A browser with no way to ask (no navigator.storage.persist) has not promised
// either, so it gets the card too. The words are data/i18n/en.json's
// storage_card keys; the look is the chat's note card (layout.css, shared with
// the iPhone Home Screen card).
// ──────────────────────────────────────────────────────────────────────────
(function () {
  'use strict';

  var CARD_KEY = 'hos_storage_card';

  function T(key) {
    return window.i18n ? window.i18n.t(key) : key;
  }

  /** Whether the card is wanted: the browser did not promise (`granted` not true) and the person
   *  has not dismissed it in this browser. `store`: localStorage, or null. */
  function storageCardWanted(granted, store) {
    if (granted === true) return false;
    try {
      return !(store && store.getItem(CARD_KEY) === '1');
    } catch (e) {
      return true;
    }
  }

  /** Show the card above the chat's messages when `granted` (persist()'s answer) is not true. */
  function showStorageCard(granted) {
    var store = null;
    try { store = window.localStorage; } catch (e) { store = null; }
    if (!storageCardWanted(granted, store)) return;
    // Until the 24 words are saved, the line over the message box says the same (chat-save-words.js).
    if (window.HosKey && !window.HosKey.backups().length) return;
    var messages = document.getElementById('messages');
    if (!messages || !messages.parentNode || document.getElementById('storage-card')) return;
    var card = document.createElement('div');
    card.id = 'storage-card';
    card.className = 'storage-card';
    card.setAttribute('role', 'note');
    var title = document.createElement('p');
    title.className = 'storage-card-title';
    title.textContent = T('storage_card.title');
    var body = document.createElement('p');
    body.className = 'storage-card-body';
    body.textContent = T('storage_card.body');
    var help = document.createElement('p');
    help.className = 'storage-card-help';
    help.textContent = T('storage_card.help');
    var close = document.createElement('button');
    close.type = 'button';
    close.className = 'storage-card-close';
    close.textContent = T('storage_card.dismiss');
    close.setAttribute('data-i18n', 'storage_card.dismiss');
    close.setAttribute('data-i18n-tip', 'storage_card.dismiss_hint');
    close.setAttribute('data-tip-desc', T('storage_card.dismiss_hint'));
    close.addEventListener('click', function () {
      try { if (store) store.setItem(CARD_KEY, '1'); } catch (e) { /* private window: hidden for this visit */ }
      card.remove();
    });
    card.appendChild(title);
    card.appendChild(body);
    card.appendChild(help);
    card.appendChild(close);
    messages.parentNode.insertBefore(card, messages);
  }

  window.HosStorageCard = {
    wanted: storageCardWanted,
    show: showStorageCard
  };
})();
