// chat-save-words.js: the line over the message box until an account's 24 words are saved (2027-01-01,
// docs/design/first-hour-2027-01.md point 4). Somebody new used to meet nine windows before their first
// word: the welcome step, a guide of six, how visible to be, and the key. Now they type a name and are in
// the chat. What may not be skipped is the account itself: this line says it, once in a sentence with Show
// and Later, and after Later as a small button that stays until the words are written down or a backup
// file is kept (HosKey.backups, /shared/key-store.js). The guide opens from Help, for whoever asks.
'use strict';

/** '1' once Later was pressed, for the account whose key starts so: another one is asked anew. */
const WORDS_LATER = 'humanity_words_later';

/** Draw the line as it should be now, or take it away. Called at a sign-in and when a backup is made. */
function drawSaveWords() {
  const old = document.getElementById('save-words');
  const box = document.getElementById('input-area');
  if (!box || !myKey || !HosKey.has() || HosKey.backups().length) {
    if (old) old.remove();
    return;
  }
  const line = document.createElement('div');
  line.id = 'save-words';
  const button = (key, run, quiet) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = i18n.t(key);
    if (quiet) b.className = 'save-words-quiet';
    i18n.hint(b, key + '_hint');
    b.addEventListener('click', run);
    return b;
  };
  let later = null;
  try { later = localStorage.getItem(WORDS_LATER); } catch (e) { /* nothing is kept here: the whole line */ }
  if (later === myKey.slice(0, 16)) {
    line.append(button('save_words.short', openSeedPhraseModal, true));
  } else {
    const words = document.createElement('span');
    words.textContent = i18n.t('save_words.line');
    line.append(words, button('save_words.show', openSeedPhraseModal), button('save_words.later', () => {
      try { localStorage.setItem(WORDS_LATER, myKey.slice(0, 16)); } catch (e) { /* asked again next time */ }
      drawSaveWords();
    }, true));
  }
  if (old) old.replaceWith(line);
  else box.parentNode.insertBefore(line, box);
}
window.addEventListener('hos-backed-up', drawSaveWords);
window.addEventListener('languagechange', drawSaveWords);
