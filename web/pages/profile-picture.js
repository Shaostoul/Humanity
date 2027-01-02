// ── profile-picture.js ────────────────────────────────────────────────────────
// "Choose a picture" beside the picture's and the banner's box on the Profile page (2027-01-02): a picture on this
// device, made small here and kept on this server, so nobody needs a web address to have a face. What goes is drawn
// anew from the pixels, so where a photo was taken does not go with it. The server keeps it for as long as the profile
// shows it (relay/storage/uploads.rs `names_in_profile`). The app's twin: src/gui/pages/profile_picture.rs.
//
// The page signs in to the server only once somebody presses it (/shared/relay-session.js: the upload token).
//
// Run: node --test scripts/tests/profile-picture-web.test.js
// ──────────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** The longest side each is kept at, in pixels: your picture is shown a hand wide at most, the banner across a card. */
  const SIDES = { 'avatar-url': 512, 'banner-url': 1500 };
  /** How long the server has to sign this page in. */
  const WAIT_MS = 20000;

  const t = (key, vars) => root.i18n.t(key, vars);
  const $ = (id) => root.document.getElementById(id);

  /** `w` by `h` with its longest side at most `side`, its shape kept. */
  function fit(w, h, side) {
    const k = Math.min(1, side / Math.max(w, h));
    return [Math.max(1, Math.round(w * k)), Math.max(1, Math.round(h * k))];
  }

  /** The picture in `file`, drawn anew at most `side` across: a WebP, or a JPEG where the browser writes none. */
  async function small(file, side) {
    const picture = await root.createImageBitmap(file);
    const canvas = root.document.createElement('canvas');
    [canvas.width, canvas.height] = fit(picture.width, picture.height, side);
    const pen = canvas.getContext('2d');
    pen.imageSmoothingQuality = 'high';
    pen.drawImage(picture, 0, 0, canvas.width, canvas.height);
    const as = (type) => new Promise((done) => canvas.toBlob(done, type, 0.85));
    const made = await as('image/webp');
    return made && made.type === 'image/webp' ? made : as('image/jpeg');
  }

  /** What went wrong, in words for the person. */
  class Said extends Error {}

  // One signed-in connection for both boxes, from the first press on.
  let session = null;

  /** This page's upload token, once the server has signed it in; or why there is none. */
  async function token() {
    if (!session) {
      const key = root.HosKey;
      if (key && key.isProtected() && !await key.load()) throw new Said(t('profile.picture_locked'));
      const me = typeof root.getPqIdentity === 'function' ? await root.getPqIdentity().catch(() => null) : null;
      if (!me) throw new Said(t('profile.picture_no_account'));
      session = root.createRelaySession({
        getIdentity: async () => me,
        signBytes: (secret, bytes) => root.pqSignMessage(secret, bytes),
        WebSocket: root.WebSocket, location: root.location, storage: root.localStorage,
      });
      session.start();
    }
    const until = Date.now() + WAIT_MS;
    while (Date.now() < until) {
      const s = session.state;
      if (s.status === 'bound' && s.uploadToken) return s.uploadToken;
      if (s.status === 'refused') throw new Said(s.refusal);
      await new Promise((r) => root.setTimeout(r, 100));
    }
    throw new Said(t('profile.picture_no_server'));
  }

  /** Make `file` small, send it, and put its address in the box `id`. */
  async function keep(id, file) {
    let picture;
    try { picture = await small(file, SIDES[id]); } catch (e) { throw new Said(t('profile.picture_unreadable')); }
    const form = new root.FormData();
    // Under a name of its own kind alone: what the file was called here is nobody's business.
    form.append('file', picture, 'picture.' + (picture.type === 'image/webp' ? 'webp' : 'jpg'));
    const at = '/api/upload?token=' + encodeURIComponent(await token());
    let answer;
    try { answer = await root.fetch(at, { method: 'POST', body: form }); } catch (e) { throw new Said(t('profile.picture_no_server')); }
    if (!answer.ok) {
      const why = (await answer.text()).trim();
      throw new Said(why && !why.startsWith('<') ? why : t('profile.picture_no_server'));
    }
    const box = $('f-' + id);
    box.value = new root.URL((await answer.json()).url, root.location.origin).href;
    for (const what of ['input', 'change']) box.dispatchEvent(new root.Event(what, { bubbles: true }));
  }

  for (const button of root.document.querySelectorAll('[data-choose-picture]')) {
    const id = button.dataset.choosePicture, line = $(id + '-said');
    const files = root.document.createElement('input');
    files.type = 'file';
    files.accept = 'image/*';
    button.addEventListener('click', () => files.click());
    files.addEventListener('change', async () => {
      const file = files.files[0];
      files.value = ''; // so the same file can be chosen again
      if (!file) return;
      const say = (words, how) => { line.textContent = words; line.className = 'prof-small ' + how; };
      button.disabled = true;
      say(t('profile.picture_sending'), '');
      try {
        await keep(id, file);
        say(t('profile.picture_done'), 'good');
      } catch (e) {
        if (!(e instanceof Said)) console.warn('[profile] the picture was not kept:', e);
        say(e instanceof Said ? e.message : t('profile.picture_no_server'), 'warn');
      }
      button.disabled = false;
    });
  }

  root.HosProfilePicture = { fit, SIDES };
})(window);
