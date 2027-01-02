/* sign-in.js: what a page shows while nobody's account is open in this browser, and the way back to it
   (2027-01-01, docs/design/page-walk-2027-01.md: Notes said "Unlock your key" and had no button to do it).

   HosSignIn.show(host, { title, words, picture, page, open })
     title    a heading, for a page that has none while it is closed (may be left out)
     words    what is kept behind the account, already in the reader's language
     picture  data/gui/pictures/<picture>.svg, on the card for somebody new
     page     the key of the page's name, for the way back ("nav.notes")
     open     opens the page again once the key is there
   A key locked with a passphrase gets one button, Unlock. With no key here there are two large choices: both go to
   Chat, which is where an account is made or restored, because that is where its 24 words are shown.

   HosSignIn.offerBack() is Chat's: once the account is open, a bar that leads back to the page somebody came from. */
(function (root) {
  'use strict';
  const BACK = 'hos_sign_in_back';
  const t = (key, vars) => root.i18n.t(key, vars);

  function el(tag, cls, words, hint) {
    const e = root.document.createElement(tag);
    if (cls) e.className = cls;
    if (words) e.textContent = words;
    if (hint) root.i18n.hint(e, hint);
    return e;
  }

  function button(cls, words, hint, press) {
    const b = el('button', cls, words, hint);
    b.type = 'button';
    b.addEventListener('click', press);
    return b;
  }

  /** A large choice: its picture, its name and a line about it. */
  function choice(picture, name, note, hint, press) {
    const b = button('hos-picture-card', '', hint, press);
    const pic = el('span', 'pic'), img = el('img');
    img.src = '/data/gui/pictures/' + picture + '.svg';
    img.alt = '';
    pic.append(img);
    b.append(pic, el('strong', '', name), el('small', '', note));
    return b;
  }

  /** Somebody new chooses a name first, which opens Chat; somebody with an account goes straight to Chat's restore form. */
  function goTo(address, page) {
    try { root.sessionStorage.setItem(BACK, JSON.stringify({ path: root.location.pathname, page })); } catch (_) { /* no session storage: no bar */ }
    root.location.href = address;
  }

  function show(host, { title, words, picture, page, open }) {
    const key = root.HosKey;
    host.hidden = false;
    host.replaceChildren(...(title ? [el('h1', '', title)] : []), el('p', '', words));
    if (key && key.isProtected()) {
      host.append(button('hos-button primary', t('passphrase.unlock'), 'identity.unlock.unlock_hint', async () => {
        if (await key.load()) { host.hidden = true; open(); }
      }));
      return;
    }
    // The key is here, and the page still could not open what it keeps: trying again is all there is to do.
    if (key && key.has()) {
      host.append(el('p', '', t('sign_in.not_opened')), button('hos-button primary', t('sign_in.again'), 'sign_in.again_hint', () => { host.hidden = true; open(); }));
      return;
    }
    const two = el('div', 'hos-picture-cards large');
    two.append(
      choice(picture, t('sign_in.new'), t('sign_in.new_note'), 'sign_in.new_hint', () => goTo('/start?welcome=1&return=/chat', page)),
      choice('choice_key', t('sign_in.have'), t('sign_in.have_note'), 'sign_in.have_hint', () => goTo('/chat#restore', page)),
    );
    host.append(two);
  }

  /** Where somebody came from to sign in, or null: only ever a page of this site. */
  function cameFrom() {
    try {
      const b = JSON.parse(root.sessionStorage.getItem(BACK));
      return b && /^\/[a-z0-9-]+$/.test(b.path) && /^[a-z_]+(\.[a-z_]+)+$/.test(b.page) ? b : null;
    } catch (_) { return null; }
  }

  function offerBack() {
    const from = cameFrom();
    if (!from || root.document.getElementById('hos-sign-in-back')) return;
    const done = () => { try { root.sessionStorage.removeItem(BACK); } catch (_) { /* nothing was kept */ } };
    const bar = el('div', 'hos-card solid');
    bar.id = 'hos-sign-in-back';
    bar.setAttribute('role', 'status');
    bar.append(
      el('span', '', t('sign_in.done')),
      button('hos-button primary', t('sign_in.back', { page: t(from.page) }), 'sign_in.back_hint', () => { done(); root.location.href = from.path; }),
      button('hos-button ghost', t('sign_in.stay'), 'sign_in.stay_hint', () => { done(); bar.remove(); }),
    );
    root.document.body.append(bar);
  }

  root.HosSignIn = { show, choice, offerBack, cameFrom };
})(typeof window !== 'undefined' ? window : globalThis);
