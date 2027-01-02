/* profile-card.js: your profile as the others on a server see it, at the top of the Profile page and changing as you type
   (2027-01-01, docs/design/page-walk-2027-01.md: the page opened on measurements nobody else sees). The twin of
   src/gui/pages/profile_card.rs; the fields, the locks and the links are profile-app.js's. */
(function () {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const t = (key) => i18n.t(key);
  const field = (id) => ($('f-' + id) ? $('f-' + id).value.trim() : '');
  let friend = false;

  function el(tag, cls, words) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (words) e.textContent = words;
    return e;
  }

  /** What a friend sees, or everyone: what is kept for friends is left out for everyone else. */
  function seen(forFriend) {
    const open = (name) => (forFriend || privacyWord(name) === 'public' ? field(name) : '');
    const website = open('website');
    return {
      pronouns: open('pronouns'),
      location: open('location'),
      website: website.startsWith('https://') ? website : '',
      links: pageLinks.filter((l) => forFriend || l.friends === false),
    };
  }

  /** A picture from an address, or null: asked for once its box is left, so half an address is never asked for. */
  function picture(id, cls) {
    const box = $('f-' + id);
    const address = box === document.activeElement ? '' : field(id);
    if (!address.startsWith('https://')) return null;
    const img = el('img', cls);
    img.alt = '';
    img.referrerPolicy = 'no-referrer';
    img.addEventListener('error', () => img.remove());
    img.src = address;
    return img;
  }

  function draw() {
    const card = $('seen-card');
    if (!card) return;
    for (const b of document.querySelectorAll('[data-seen-by]')) b.setAttribute('aria-pressed', String((b.dataset.seenBy === 'friends') === friend));
    const s = seen(friend), name = localStorage.getItem('humanity_name') || '';
    const band = el('div', 'seen-band'), banner = picture('banner-url', 'seen-banner');
    if (banner) band.append(banner);
    const face = el('div', 'seen-face', (Array.from(name)[0] || '?').toUpperCase()), own = picture('avatar-url', 'seen-picture');
    if (own) face.append(own);
    const words = el('div', 'seen-words');
    const first = el('p', 'seen-name');
    first.append(el('span', name ? '' : 'seen-none', name || t('profile.no_name_yet')));
    if (s.pronouns) first.append(el('small', '', s.pronouns));
    words.append(first);
    const L = window.HosProfileLinks;
    if (L && L.liveShown(pageLive, Date.now())) words.append(el('p', 'seen-live', t('profile_links.live_now')));
    const bio = field('bio');
    words.append(el('p', bio ? 'seen-bio' : 'seen-none', bio || t('profile.no_bio_yet')));
    for (const line of [s.location, s.website]) if (line) words.append(el('p', 'seen-line', line));
    if (s.links.length) {
      const row = el('div', 'seen-links');
      for (const l of s.links) row.append(linkLine(l).line.firstChild); // its mark and the words beside it
      words.append(row);
    }
    card.replaceChildren(band, face, words);
  }

  for (const b of document.querySelectorAll('[data-seen-by]')) b.addEventListener('click', () => { friend = b.dataset.seenBy === 'friends'; draw(); });
  for (const what of ['input', 'change', 'focusout']) $('profile-main').addEventListener(what, () => setTimeout(draw, 0));
  window.addEventListener('storage', (e) => { if (e.key === 'humanity_name') draw(); });
  window.HosProfileCard = { draw, seen };
  draw();
})();
