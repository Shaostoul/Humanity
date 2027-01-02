// ══════════════════════════════════════════════
// Tab switching
// ══════════════════════════════════════════════

function switchTab(tab) {
  const isNotes = tab === 'notes';
  document.getElementById('notes-content').style.display = isNotes ? 'flex' : 'none';
  document.getElementById('log-content').style.display   = isNotes ? 'none' : 'flex';
  // The shared tab row (theme.css .hos-tabs) draws the open tab from aria-selected.
  document.getElementById('tab-notes').setAttribute('aria-selected', isNotes ? 'true' : 'false');
  document.getElementById('tab-log').setAttribute('aria-selected', isNotes ? 'false' : 'true');
  document.getElementById('hint-notes').style.display = isNotes ? '' : 'none';
  document.getElementById('hint-log').style.display   = isNotes ? 'none' : '';
}

// ══════════════════════════════════════════════
// Notes, Personal encrypted data store
// ══════════════════════════════════════════════
// Kept encrypted in this browser under your key (2026-12-17, BUG-534): notes and log entries are
// one record per identity in IndexedDB, sealed by /shared/notes-store.js (window.HosNotes) under
// getPqNotesKey; until then both sat in plain text in localStorage (hos_notes_v1, hos_logbook_v1),
// which is no longer read (no migration before v1.0). A note can also be locked with a passphrase
// of its own on top (below): its content is then a passphrase bundle inside the record.
// Locked (no key opened in this browser), the page says so and shows nothing.

// The encrypted record, once open: `store.notes` and `store.log` are the lists the page shows and
// changes (always read through `store`: a save that merges another tab's changes replaces them).
let store = null;
let activeId = null; // ID of the currently open note
let saveTimer = null;
let pendingUnlockId = null; // Note ID waiting for passphrase unlock

// ── Crypto helpers (stand-alone, no dependency on chat crypto.js) ──

// PBKDF2-SHA-256 rounds by the bundle's version. Version 2 (2026-10-24) is the 600,000 every other
// passphrase in the app and on the website uses (docs/reference/cryptography.md); version 1 was
// 300,000, below that promise. A version-1 note still opens and is sealed again as version 2 the
// next time it is saved (the same pattern as the vault's 100k-to-600k move).
const NOTE_ROUNDS = { 1: 300000, 2: 600000 };
const NOTE_VERSION = 2;

async function aesEncrypt(plaintext, passphrase) {
  const enc = new TextEncoder();
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const iv   = crypto.getRandomValues(new Uint8Array(12));
  const keyMat = await crypto.subtle.importKey('raw', enc.encode(passphrase), 'PBKDF2', false, ['deriveKey']);
  const key = await crypto.subtle.deriveKey(
    { name: 'PBKDF2', salt, iterations: NOTE_ROUNDS[NOTE_VERSION], hash: 'SHA-256' },
    keyMat, { name: 'AES-GCM', length: 256 }, false, ['encrypt']
  );
  const ct = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, enc.encode(plaintext));
  return {
    v: NOTE_VERSION,
    salt: btoa(String.fromCharCode(...salt)),
    iv:   btoa(String.fromCharCode(...iv)),
    ct:   btoa(String.fromCharCode(...new Uint8Array(ct))),
  };
}

async function aesDecrypt(bundle, passphrase) {
  const salt = Uint8Array.from(atob(bundle.salt), c => c.charCodeAt(0));
  const iv   = Uint8Array.from(atob(bundle.iv),   c => c.charCodeAt(0));
  const ct   = Uint8Array.from(atob(bundle.ct),   c => c.charCodeAt(0));
  const enc  = new TextEncoder();
  const rounds = NOTE_ROUNDS[bundle.v];
  if (!rounds) throw new Error('This note was sealed in a format this page does not know (version ' + bundle.v + ').');
  const keyMat = await crypto.subtle.importKey('raw', enc.encode(passphrase), 'PBKDF2', false, ['deriveKey']);
  const key = await crypto.subtle.deriveKey(
    { name: 'PBKDF2', salt, iterations: rounds, hash: 'SHA-256' },
    keyMat, { name: 'AES-GCM', length: 256 }, false, ['decrypt']
  );
  const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, key, ct);
  return new TextDecoder().decode(plain);
}

// ── Data helpers ──

/** Save both lists (the store merges what other tabs wrote first), then say any trouble. */
function saveNotes() {
  if (!store) return Promise.resolve(false);
  return store.save().then((ok) => { showStoreProblem(); return ok; });
}

/** What went wrong with the record, said above the page: kept aside, unreadable, or not saved. */
function showStoreProblem() {
  const box = document.getElementById('notes-problem');
  if (!box || !store) return;
  const p = store.problem();
  const failed = store.failed();
  let words = '';
  if (p && p.kind === 'kept') words = i18n.t('notes.kept_aside', { path: p.key });
  else if (p && p.kind === 'unreadable') words = i18n.t('notes.unreadable', { why: 'IndexedDB' });
  else if (failed) words = i18n.t('notes.not_saved', { why: failed });
  box.textContent = words;
  box.hidden = !words;
}

function uid() {
  return Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}

function getNote(id) { return store.notes.find(n => n.id === id) || null; }

/** When a note changed, in the app's words (notes.rs format_timestamp): "Just now", "5m ago". */
function whenChanged(ms) {
  if (!ms) return i18n.t('notes.never');
  const secs = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  if (secs < 60) return i18n.t('notes.just_now');
  if (secs < 3600) return i18n.t('notes.minutes_ago', { n: Math.floor(secs / 60) });
  if (secs < 86400) return i18n.t('notes.hours_ago', { n: Math.floor(secs / 3600) });
  return i18n.t('notes.days_ago', { n: Math.floor(secs / 86400) });
}

// ── Rendering ──

function renderList() {
  const q = document.getElementById('search-input').value.toLowerCase();
  const list = document.getElementById('note-list');
  const sortMode = document.getElementById('sort-select') ? document.getElementById('sort-select').value : 'modified';
  const filtered = store.notes.filter(n =>
    !q ||
    (n.title || '').toLowerCase().includes(q) ||
    (!n.encrypted && (n.content || '').toLowerCase().includes(q))
  ).sort((a, b) => {
    if (sortMode === 'created') return (b.createdAt || 0) - (a.createdAt || 0);
    if (sortMode === 'alpha') return (a.title || '').localeCompare(b.title || '');
    return (b.updatedAt || 0) - (a.updatedAt || 0);
  });

  // The count under the list, of every note, as the app's (tn("notes.count")).
  document.getElementById('note-count').textContent = i18n.tn('notes.count', store.notes.length);
  if (!filtered.length) {
    list.innerHTML = '<div class="side-empty">' + esc(i18n.t('notes.no_notes')) + '</div>';
    return;
  }

  const encryptedWord = i18n.t('notes.encrypted_lower');
  const lockedWords = i18n.t('notes.locked_preview');
  const openHint = esc(i18n.t('notes.open_hint'));
  list.innerHTML = filtered.map(n => {
    const title = n.title || i18n.t('notes.untitled');
    // A locked note shows a lock and plain words, never its sealed bundle. The lock is markup
    // (web/shared/icons.js, our own drawing), so it goes in as it is and only the words are
    // escaped: escaped together, the page printed the icon's SVG as text (BUG-588, GitHub #55).
    // As the app's card: its first line, up to 40 characters, and none when it has no words.
    const previewHtml = n.encrypted
      ? (typeof hosIcon === 'function' ? hosIcon('lock', 12) + ' ' : '') + esc(lockedWords)
      : esc(Array.from((n.content || '').split('\n')[0]).slice(0, 40).join(''));
    const activeClass = n.id === activeId ? ' active' : ''; // i18n-exempt: a class name
    // The app's order: the title, when it changed, the first line.
    return `<div role="button" tabindex="0" class="note-item${activeClass}" ${hosOn.attr('click', `openNote(${hosArg(n.id)})`)} data-i18n-tip="notes.open_hint" data-tip-desc="${openHint}">
      <div class="note-item-title">${esc(title)}</div>
      <div class="note-item-date">${esc(whenChanged(n.updatedAt))}${n.encrypted ? ' <span class="note-item-encrypted">' + esc(encryptedWord) + '</span>' : ''}</div>
      ${previewHtml ? `<div class="note-item-preview">${previewHtml}</div>` : ''}
    </div>`;
  }).join('');
}

/** The editor's rows when a note is open, or the words that say none is. */
function showNotePanel(show) {
  for (const id of ['note-head', 'note-toolbar', 'note-body', 'note-delete']) {
    document.getElementById(id).style.display = show ? 'flex' : 'none';
  }
  document.getElementById('empty-state').style.display = show ? 'none' : 'flex';
  showDeleteQuestion(false);
}

/** The formatting row's counts and when the note changed, in the app's words. */
function updateWordCount() {
  const text = document.getElementById('note-content').value;
  const words = i18n.wordCount(text);
  document.getElementById('word-count').textContent = i18n.t('notes.word_char_count', { words: words, chars: text.length });
  const note = activeId ? getNote(activeId) : null;
  document.getElementById('note-modified').textContent = i18n.t('notes.modified', { when: whenChanged(note && note.updatedAt) });
}

/** Saved or Unsaved changes at the title's right, in their colours, as the app's (notes.rs). */
function setSaved(saved) {
  const el = document.getElementById('status-msg');
  el.textContent = i18n.t(saved ? 'notes.saved' : 'notes.unsaved');
  el.classList.toggle('note-saved', saved);
  el.classList.toggle('note-unsaved', !saved);
  el.classList.remove('note-said');
}

/** What just happened (the lock put on or taken off) in the same place, muted, then Saved again. */
function sayStatus(msg) {
  const el = document.getElementById('status-msg');
  el.textContent = msg;
  el.classList.remove('note-saved');
  el.classList.remove('note-unsaved');
  el.classList.add('note-said');
  setTimeout(() => { if (el.textContent === msg) setSaved(true); }, 3000);
}

/** B and I, as the app's: their mark added at the end of the note (notes.bold_hint says so). */
function addMark(mark) {
  const box = document.getElementById('note-content');
  if (!activeId || box.readOnly) return;
  box.value += mark;
  box.focus();
  box.setSelectionRange(box.value.length, box.value.length);
  scheduleAutoSave();
}

/** The encryption button's face: its lock icon and the words for the state. */
function setEncryptButton(encBtn, encrypted) {
  const icon = typeof hosIcon === 'function' ? hosIcon(encrypted ? 'lock' : 'unlock', 14) : '';
  encBtn.innerHTML = icon + ' ' + esc(encrypted ? i18n.t('notes.encrypted_state') : i18n.t('notes.plain'));
}

// ── Note operations ──

function newNote() {
  const note = {
    id: uid(),
    title: '',
    content: '',
    encrypted: false,
    createdAt: Date.now(),
    updatedAt: Date.now(),
  };
  store.notes.unshift(note);
  saveNotes();
  openNote(note.id);
}

function openNote(id) {
  const note = getNote(id);
  if (!note) return;

  if (note.encrypted && typeof note.content === 'object') {
    // Need passphrase to unlock
    pendingUnlockId = id;
    document.getElementById('unlock-overlay').classList.add('open');
    document.getElementById('unlock-err').textContent = '';
    document.getElementById('unlock-pass').value = '';
    showNotePanel(true);
    document.getElementById('note-title-input').value = note.title || '';
    document.getElementById('note-content').value = '';
    document.getElementById('note-content').placeholder = i18n.t('notes.passphrase_to_view');
    document.getElementById('note-content').readOnly = true;
    setTimeout(() => document.getElementById('unlock-pass').focus(), 100);
  } else {
    pendingUnlockId = null;
    document.getElementById('unlock-overlay').classList.remove('open');
    activeId = id;
    showNotePanel(true);
    document.getElementById('note-title-input').value = note.title || '';
    document.getElementById('note-content').value = note.content || '';
    document.getElementById('note-content').placeholder = i18n.t('notes.start_writing');
    document.getElementById('note-content').readOnly = false;
    const encBtn = document.getElementById('btn-encrypt-toggle');
    setEncryptButton(encBtn, note.encrypted);
    encBtn.classList.toggle('active', note.encrypted);
    // Reset markdown preview to edit mode
    if (mdPreviewOn) {
      mdPreviewOn = false;
      document.getElementById('md-preview').style.display = 'none';
      document.getElementById('note-content').style.display = '';
      document.getElementById('btn-md-toggle').classList.remove('active');
      document.getElementById('btn-md-toggle').textContent = i18n.t('notes.preview');
    }
    updateWordCount();
    setSaved(true);
    renderList();
    document.getElementById('note-content').focus();
  }
}

async function doUnlock() {
  const passphrase = document.getElementById('unlock-pass').value;
  const note = getNote(pendingUnlockId);
  if (!note || !passphrase) return;

  try {
    const plain = await aesDecrypt(note.content, passphrase);
    note._unlockPassphrase = passphrase; // keep for re-encrypting on save
    activeId = pendingUnlockId;
    pendingUnlockId = null;
    document.getElementById('unlock-overlay').classList.remove('open');
    document.getElementById('note-content').value = plain;
    document.getElementById('note-content').placeholder = i18n.t('notes.start_writing');
    document.getElementById('note-content').readOnly = false;
    const encBtn = document.getElementById('btn-encrypt-toggle');
    setEncryptButton(encBtn, true);
    encBtn.classList.add('active');
    updateWordCount();
    setSaved(true);
    renderList();
    document.getElementById('note-content').focus();
  } catch (e) {
    document.getElementById('unlock-err').textContent = i18n.t('notes.wrong_passphrase');
  }
}

function scheduleAutoSave() {
  if (!activeId) return;
  updateWordCount();
  setSaved(false);
  clearTimeout(saveTimer);
  saveTimer = setTimeout(autoSave, 800);
}

async function autoSave() {
  const note = getNote(activeId);
  if (!note) return;
  const title   = document.getElementById('note-title-input').value;
  const content = document.getElementById('note-content').value;
  note.title     = title;
  note.updatedAt = Date.now();

  if (note.encrypted && note._unlockPassphrase) {
    note.content = await aesEncrypt(content, note._unlockPassphrase);
  } else {
    note.content = content;
  }

  saveNotes();
  renderList();
  setSaved(true);
  updateWordCount(); // when it changed: "Just now"
}

async function toggleEncrypt() {
  const note = getNote(activeId);
  if (!note) return;

  if (!note.encrypted) {
    // Enable encryption, prompt for passphrase
    const pass = prompt(i18n.t('notes.choose_passphrase'));
    if (!pass || pass.length < 4) { hosNotice(i18n.t('notes.passphrase_too_short'), 'error'); return; }
    note.encrypted = true;
    note._unlockPassphrase = pass;
    const encBtn = document.getElementById('btn-encrypt-toggle');
    setEncryptButton(encBtn, true);
    encBtn.classList.add('active');
    scheduleAutoSave(); // triggers aesEncrypt on the content
    sayStatus(i18n.t('notes.will_encrypt'));
  } else {
    // Disable encryption
    if (!await holdConfirm(i18n.t('notes.remove_encryption_confirm'), { seconds: 3 })) return;
    note.encrypted = false;
    note._unlockPassphrase = null;
    note.content = document.getElementById('note-content').value;
    note.updatedAt = Date.now();
    saveNotes();
    const encBtn = document.getElementById('btn-encrypt-toggle');
    setEncryptButton(encBtn, false);
    encBtn.classList.remove('active');
    renderList();
    sayStatus(i18n.t('notes.encryption_removed'));
  }
}

// Delete Note asks in its own row, as the app's (notes.rs): "Delete this note?", Yes, Delete and
// Cancel in the button's place.
function showDeleteQuestion(ask) {
  document.getElementById('delete-confirm').hidden = !ask;
  document.getElementById('btn-delete-note').hidden = ask;
}
function askDeleteNote() { if (activeId) showDeleteQuestion(true); }
function cancelDeleteNote() { showDeleteQuestion(false); }

function deleteActiveNote() {
  if (!activeId) return;
  showDeleteQuestion(false);
  store.notes = store.notes.filter(n => n.id !== activeId);
  activeId = null;
  saveNotes();
  showNotePanel(false);
  renderList();
}

function esc(s) {
  return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

// ── Markdown preview ──

let mdPreviewOn = false;

function toggleMarkdownPreview() {
  mdPreviewOn = !mdPreviewOn;
  const textarea = document.getElementById('note-content');
  const preview = document.getElementById('md-preview');
  const btn = document.getElementById('btn-md-toggle');
  if (mdPreviewOn) {
    preview.innerHTML = renderMarkdown(textarea.value);
    preview.style.display = 'block';
    textarea.style.display = 'none';
    btn.classList.add('active');
    btn.textContent = i18n.t('common.edit');
  } else {
    preview.style.display = 'none';
    textarea.style.display = '';
    btn.classList.remove('active');
    btn.textContent = i18n.t('notes.preview');
  }
}

function renderMarkdown(text) {
  if (!text) return '<p class="preview-empty">' + esc(i18n.t('notes.nothing_to_preview')) + '</p>';
  let html = esc(text);
  // Code blocks (fenced)
  html = html.replace(/```([\s\S]*?)```/g, function(_, code) {
    return '<pre><code>' + code.trim() + '</code></pre>';
  });
  // Inline code
  html = html.replace(/`([^`]+)`/g, '<code>$1</code>');
  // Headers
  html = html.replace(/^### (.+)$/gm, '<h3>$1</h3>');
  html = html.replace(/^## (.+)$/gm, '<h2>$1</h2>');
  html = html.replace(/^# (.+)$/gm, '<h1>$1</h1>');
  // Bold and italic
  html = html.replace(/\*\*\*(.+?)\*\*\*/g, '<strong><em>$1</em></strong>');
  html = html.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
  html = html.replace(/\*(.+?)\*/g, '<em>$1</em>');
  // Blockquotes
  html = html.replace(/^&gt; (.+)$/gm, '<blockquote>$1</blockquote>');
  // Horizontal rules
  html = html.replace(/^---$/gm, '<hr>');
  // Unordered lists
  html = html.replace(/^[*-] (.+)$/gm, '<li>$1</li>');
  html = html.replace(/(<li>.*<\/li>\n?)+/g, '<ul>$&</ul>');
  // Links
  const linkHint = esc(i18n.t('notes.md_link_hint'));
  html = html.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener" data-i18n-tip="notes.md_link_hint" data-tip-desc="' + linkHint + '">$1</a>');
  // Line breaks (double newline = paragraph, single = br)
  html = html.replace(/\n\n/g, '</p><p>');
  html = html.replace(/\n/g, '<br>');
  html = '<p>' + html + '</p>';
  // Clean up empty paragraphs around block elements
  html = html.replace(/<p><(h[1-3]|pre|blockquote|ul|hr)/g, '<$1');
  html = html.replace(/<\/(h[1-3]|pre|blockquote|ul|hr)><\/p>/g, '</$1>');
  return html;
}

// ── Export ──

function toggleExportMenu() {
  document.getElementById('export-menu').classList.toggle('open');
}

function exportNote(format) {
  document.getElementById('export-menu').classList.remove('open');
  const note = getNote(activeId);
  if (!note) return;
  const title = (note.title || i18n.t('notes.untitled')).replace(/[^a-zA-Z0-9_\- ]/g, '');
  const content = document.getElementById('note-content').value;
  const ext = format === 'md' ? '.md' : '.txt';
  const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a'); // hint-exempt: a hidden download link, clicked by script and removed at once
  a.href = url;
  a.download = title + ext;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

// Close export menu on click outside
document.addEventListener('click', function(e) {
  const menu = document.getElementById('export-menu');
  if (menu && !e.target.closest('.export-drop')) {
    menu.classList.remove('open');
  }
});

// ── Notes Init: in openNotesStore() at the end of this file, once the record is open ──


// ══════════════════════════════════════════════
// Log, Personal logbook (namespaced with log_ prefix)
// ══════════════════════════════════════════════

// The log's entries are `store.log` (the record above, opened by openNotesStore()).
let log_activeId = null;
let log_saveTimer = null;

// A tag's colour: one of six theme colours, picked from its words (notes.html .log-tag[data-hue]).
const LOG_TAG_HUES = 6;

function log_save() {
  saveNotes().then((ok) => {
    if (!ok) return;
    const ind = document.getElementById('log-save-indicator');
    ind.classList.add('visible');
    setTimeout(() => ind.classList.remove('visible'), 1500);
  });
}

function log_uid() {
  return Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
}

function log_esc(s) {
  return (s || '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');
}

function log_newEntry() {
  const now = new Date();
  const e = {
    id: log_uid(),
    title: i18n.t('notes.log_entry_title', { date: now.toLocaleDateString('en-US', {month:'short', day:'numeric', year:'numeric'}) }),
    body: '',
    tags: [],
    created: now.toISOString(),
    updated: now.toISOString()
  };
  store.log.unshift(e);
  log_save();
  log_renderSidebar();
  log_openEntry(e.id);
}

function log_openEntry(id) {
  log_activeId = id;
  const e = store.log.find(x => x.id === id);
  if (!e) return;

  document.getElementById('log-empty').style.display = 'none';
  // Shown as the page's style draws them (the shared text box and button).
  for (const id of ['log-textarea', 'log-footer-bar', 'log-entry-title-input', 'log-tag-input', 'log-delete-btn']) {
    document.getElementById(id).style.display = '';
  }

  document.getElementById('log-entry-title-input').value = e.title;
  document.getElementById('log-textarea').value = e.body;
  document.getElementById('log-tag-input').value = (e.tags || []).join(', ');
  document.getElementById('log-date-display').textContent = new Date(e.created).toLocaleString('en-US', {
    month:'short', day:'numeric', year:'numeric', hour:'2-digit', minute:'2-digit'
  });

  log_updateWordCount();
  log_renderSidebar();
  document.getElementById('log-textarea').focus();
}

async function log_deleteCurrentEntry() {
  if (!log_activeId) return;
  if (!await holdConfirm(i18n.t('notes.log_delete_confirm'), { seconds: 3 })) return;
  store.log = store.log.filter(x => x.id !== log_activeId);
  log_activeId = null;
  log_save();

  // Show empty or open next
  if (store.log.length) {
    log_openEntry(store.log[0].id);
  } else {
    document.getElementById('log-empty').style.display = 'flex';
    document.getElementById('log-textarea').style.display = 'none';
    document.getElementById('log-footer-bar').style.display = 'none';
    document.getElementById('log-entry-title-input').style.display = 'none';
    document.getElementById('log-tag-input').style.display = 'none';
    document.getElementById('log-delete-btn').style.display = 'none';
    document.getElementById('log-entry-title-input').value = '';
    document.getElementById('log-textarea').value = '';
    document.getElementById('log-date-display').textContent = '';
    log_renderSidebar();
  }
}

function log_onTitleInput() {
  const e = store.log.find(x => x.id === log_activeId);
  if (!e) return;
  e.title = document.getElementById('log-entry-title-input').value;
  e.updated = new Date().toISOString();
  log_scheduleSave();
  log_renderSidebar();
}

function log_onTextInput() {
  const e = store.log.find(x => x.id === log_activeId);
  if (!e) return;
  e.body = document.getElementById('log-textarea').value;
  e.updated = new Date().toISOString();
  log_updateWordCount();
  log_scheduleSave();
  log_renderSidebar();
}

function log_onTagInput() {
  const e = store.log.find(x => x.id === log_activeId);
  if (!e) return;
  e.tags = document.getElementById('log-tag-input').value
    // The comma of an English keyboard, and the two of a Chinese or Japanese one.
    .split(/[,\uFF0C\u3001]/).map(tag => tag.trim()).filter(Boolean);
  // A changed entry's time moves, so another open tab's save keeps this change (notes-store.js merged).
  e.updated = new Date().toISOString();
  log_scheduleSave();
  log_renderSidebar();
}

function log_scheduleSave() {
  clearTimeout(log_saveTimer);
  log_saveTimer = setTimeout(log_save, 800);
}

function log_updateWordCount() {
  const txt = document.getElementById('log-textarea').value;
  const words = i18n.wordCount(txt);
  const chars = txt.length;
  const lines = txt ? txt.split('\n').length : 0;
  document.getElementById('wc-words').textContent = i18n.tn('notes.words', words);
  document.getElementById('wc-chars').textContent = i18n.tn('notes.chars', chars);
  document.getElementById('wc-lines').textContent = i18n.tn('notes.lines', lines);
}

function log_tagHue(tag) {
  let h = 0;
  for (let i = 0; i < tag.length; i++) h = (h * 31 + tag.charCodeAt(i)) | 0;
  return Math.abs(h) % LOG_TAG_HUES;
}

function log_renderSidebar() {
  const search = (document.getElementById('log-search').value || '').toLowerCase();
  let visible = store.log;
  if (search) {
    visible = store.log.filter(e =>
      e.title.toLowerCase().includes(search) ||
      (e.body || '').toLowerCase().includes(search) ||
      (e.tags || []).some(tag => tag.toLowerCase().includes(search))
    );
  }
  const list = document.getElementById('log-entry-list');
  if (!visible.length) {
    list.innerHTML = '<div class="side-empty">' +
      log_esc(search ? i18n.t('notes.log_no_match') : i18n.t('notes.log_no_entries')) + '</div>';
    return;
  }
  const openHint = esc(i18n.t('notes.log_open_hint'));
  list.innerHTML = visible.map(e => {
    const isActive = e.id === log_activeId;
    const preview = (e.body || '').replace(/\n/g, ' ').trim().slice(0, 60);
    const tags = (e.tags || []).slice(0, 3).map(tag =>
      `<span class="log-tag" data-hue="${log_tagHue(tag)}">${log_esc(tag)}</span>`
    ).join('');
    const activeClass = isActive ? ' active' : ''; // i18n-exempt: a class name
    return `<div role="button" tabindex="0" class="log-entry-item${activeClass}" ${hosOn.attr('click', `log_openEntry(${hosArg(e.id)})`)} data-i18n-tip="notes.log_open_hint" data-tip-desc="${openHint}">
      <div class="log-item-title">${log_esc(e.title)}</div>
      <div class="log-item-date">${new Date(e.created).toLocaleDateString('en-US',{month:'short',day:'numeric',year:'numeric'})}</div>
      ${preview ? `<div class="log-item-preview">${log_esc(preview)}</div>` : ''}
      ${tags ? `<div>${tags}</div>` : ''}
    </div>`;
  }).join('');
}

document.addEventListener('keydown', function(e) {
  if (!store) return; // locked: nothing to make or save
  // Ctrl+N / Ctrl+S, route to correct tab
  if ((e.ctrlKey || e.metaKey) && e.key === 'n') {
    e.preventDefault();
    if (document.getElementById('log-content').style.display !== 'none') {
      log_newEntry();
    } else {
      newNote();
    }
  }
  if ((e.ctrlKey || e.metaKey) && e.key === 's') {
    e.preventDefault();
    if (document.getElementById('log-content').style.display !== 'none') {
      log_save();
    } else {
      autoSave();
    }
  }
});

// ── Open the record, then draw both tabs ──

/** The page's parts (the tabs, a line about each and each tab's content), hidden until the record is open. */
function showNotesParts(show) {
  for (const id of ['journal-tabs', 'notes-content', 'log-content', 'hint-notes', 'hint-log']) {
    const el = document.getElementById(id);
    if (el) el.style.display = show ? '' : 'none';
  }
}

/**
 * Open your notes: the identity this browser keeps, and the key they are kept under. Locked (no
 * identity opened here), the page shows the way to sign in (/shared/sign-in.js) and nothing to type
 * into, so nothing is written where it could not be kept.
 */
async function openNotesStore() {
  showNotesParts(false);
  try {
    if (!window.HosNotes || typeof window.getPqIdentity !== 'function' || typeof window.getPqNotesKey !== 'function' || !window.indexedDB) throw new Error('not on this page');
    const id = await window.getPqIdentity();
    const key = id && await window.getPqNotesKey();
    if (!id || !key) throw new Error('no identity this page can open');
    store = await window.HosNotes.openStore(id.dilithiumPublicHex, key, window.indexedDB);
    await store.load();
  } catch (e) {
    console.info('[notes] your notes are not open here:', e && e.message);
    store = null;
    window.HosSignIn.show(document.getElementById('notes-locked'), { title: i18n.t('notes.title'), words: i18n.t('notes.signed_out'), picture: 'choice_write', page: 'nav.notes', open: openNotesStore });
    return;
  }
  showNotesParts(true);
  switchTab('notes');
  showStoreProblem();
  renderList();
  showNotePanel(false);
  log_renderSidebar();
  if (store.log.length) log_openEntry(store.log[0].id);
  // Back to this tab: take in what another tab wrote meanwhile (each save merges too, so nothing is
  // lost either way; this keeps what is shown current). Not while something is being typed.
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState !== 'visible' || !store) return;
    const typing = document.activeElement && ['note-content', 'note-title-input', 'log-textarea', 'log-entry-title-input', 'log-tag-input'].includes(document.activeElement.id);
    if (typing) return;
    store.refresh().then(() => { showStoreProblem(); renderList(); log_renderSidebar(); });
  });
}

openNotesStore();

// ── Replace data-icon placeholders with SVG icons ──
document.querySelectorAll('.pg-ico[data-icon]').forEach(function(el) {
  if (window.hosIcon) el.innerHTML = hosIcon(el.dataset.icon, parseInt(el.dataset.size) || 20);
});
