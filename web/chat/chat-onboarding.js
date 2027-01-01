// ── First-Time Onboarding Wizard ──
// Goal: walk brand-new users through what just happened (a cryptographic identity
// was created for them), why they need to back it up, and what this platform is -
// all in plain language a non-technical person can follow.
// Called from app.js while myIdentity.isNew is true: until it has been gone through once
// (HosKey.phraseSeen), since it is where a new account's 24 words are shown.

const ONBOARD_DONE_KEY = 'humanity_onboarding_done';
/** The guide on the page, while it is open. */
let onboardingOpen = null;

/**
 * Show the multi-step onboarding wizard to a first-time visitor.
 * Steps guide them through: the language (first, 2026-12-08), identity creation,
 * recovery phrase backup, what Humanity is, how to meet people, and a "you're
 * ready" launch pad.
 * @param {string} [mnemonic] - Pre-generated 24-word phrase (pass so we don't call generateMnemonic twice).
 * @param {{reopened?: boolean}} [opts] - reopened from Help: the browser's language is not preselected.
 */
async function showOnboardingWizard(mnemonic, opts) {
  // A second account made in this browser has words of its own to show.
  if (localStorage.getItem(ONBOARD_DONE_KEY) && !HosKey.phraseUnseen()) return;
  if (onboardingOpen && onboardingOpen.isConnected) return; // open already: a reconnect asked again
  const reopened = !!(opts && opts.reopened);

  // The protected setup (step G, docs/design/blocking-and-safe-mode.md 10h):
  // while it is on, step 1 shows no recovery phrase, only a line saying where
  // the PIN opens it. This guide can be reopened from Help at any time, and
  // whoever has the words can set a new PIN through "Forgot the PIN?".
  const phraseLocked = protectedActionLocked('show_phrase', protectedCurrent());
  if (phraseLocked) {
    mnemonic = null;
  } else if (!mnemonic) {
    // Generate the mnemonic now if not provided.
    try { mnemonic = await generateMnemonic(); } catch(e) { mnemonic = null; }
  }

  let step = 0;
  // The steps, fixed for this showing (the language first when the words are here to offer it).
  const steps = onboardSteps();
  const TOTAL = steps.length;

  const overlay = document.createElement('div');
  overlay.id = 'onboarding-overlay';
  onboardingOpen = overlay;
  overlay.style.cssText = `
    position:fixed;inset:0;background:rgba(0,0,0,.92);z-index:var(--z-shade);
    display:flex;align-items:center;justify-content:center;
    padding:var(--space-xl);box-sizing:border-box;
  `;
  document.body.appendChild(overlay);

  function render() {
    overlay.innerHTML = buildStep(step, mnemonic, phraseLocked, steps);
    const shown = steps[step];
    // Wire navigation buttons
    const prev = overlay.querySelector('#ob-prev');
    const next = overlay.querySelector('#ob-next');
    const skip = overlay.querySelector('#ob-skip');
    if (prev) prev.addEventListener('click', () => { if (step > 0) { step--; render(); } });
    if (next) next.addEventListener('click', () => { if (step < TOTAL - 1) { step++; render(); } else { finish(); } });
    // Skipping goes past the explaining, never past the 24 words: it stops at them once.
    if (skip) skip.addEventListener('click', () => {
      const words = steps.indexOf(step1);
      if (step < words && !phraseLocked) { step = words; render(); } else { finish(); }
    });

    // Step-specific wiring, by the step shown (its place moves with the language step).
    if (shown === stepLanguage) wireStepLanguage(overlay, render);
    if (shown === step0) {
      // "I already have an identity" -> close onboarding cleanly (so it doesn't
      // stack above the link modal's z-index) then open the device-link chooser.
      const linkExisting = overlay.querySelector('#ob-link-existing');
      if (linkExisting) linkExisting.addEventListener('click', () => {
        finish();
        if (typeof openLinkThisDeviceModal === 'function') openLinkThisDeviceModal();
      });
    }
    if (shown === step1) wireStep1(overlay, mnemonic);
    if (shown === step4) wireStep4(overlay);
  }

  function finish() {
    localStorage.setItem(ONBOARD_DONE_KEY, '1');
    HosKey.phraseSeen();
    overlay.remove();
  }

  render();
  // The browser's language preselected, on a first run only (a reopened guide keeps the language
  // the person chose) and only while the language is still English.
  if (!reopened && steps[0] === stepLanguage) preselectLanguage(render);
}

// ── Step: the language, first of all (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md) ──
// A person who cannot read the guide's words cannot find Settings to change them, so the guide asks
// first: every language there is, each by its own name (i18n.languages(), from the language files
// themselves), and one line saying a word not translated yet shows in English. A tap uses the
// language at once (i18n.setLanguage keeps it for every page), so the step's words change with it.
// The desktop app's twin is src/gui/pages/title_language.rs. Shown only when i18n.js loaded.

/** The guide's steps, in order: the language first when i18n.js is here to offer it. */
function onboardSteps() {
  const i = typeof window !== 'undefined' ? window.i18n : null;
  const lang = i && typeof i.languages === 'function' ? [stepLanguage] : [];
  return lang.concat([step0, step1, step2, step3, step4]);
}

/** Escape words for the step's markup. */
function obEsc(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

/** The languages stand in rows, as many to a row as fit (one on a phone), as in the app's step. */
function stepLanguage() {
  const i = window.i18n;
  const now = i.getLanguage();
  const hint = obEsc(i.t("onboarding.language_option_hint"));
  const buttons = i.languages().map((l) => {
    const on = l.code === now;
    return `<button type="button" class="ob-lang" data-lang="${obEsc(l.code)}" lang="${obEsc(l.code)}" aria-pressed="${on}"
        data-i18n-tip="onboarding.language_option_hint" data-tip-desc="${hint}"
        style="display:block;width:100%;min-height:var(--touch-target);margin:0;padding:var(--space-md) var(--space-xl);
               border-radius:var(--radius);font-size:1rem;cursor:pointer;text-align:center;
               background:${on ? 'var(--accent)' : 'var(--bg)'};color:${on ? 'var(--text-on-accent)' : 'var(--text)'};
               border:1px solid ${on ? 'var(--accent)' : 'var(--border)'};font-weight:${on ? '700' : '400'}">${obEsc(l.name)}</button>`;
  }).join('');
  return `
    <h2 data-i18n="onboarding.language_title" style="font-size:1.4rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-md)">${obEsc(i.t("onboarding.language_title"))}</h2>
    <p data-i18n="onboarding.language_untranslated" style="font-size:.9rem;line-height:1.65;color:var(--text-secondary);margin:0 0 var(--space-xl)">${i.html("onboarding.language_untranslated")}</p>
    ${i.madeBy() === 'ai' ? `<p data-i18n="settings.language_by_ai" style="font-size:.9rem;line-height:1.65;color:var(--text-secondary);margin:0 0 var(--space-xl)">${i.html("settings.language_by_ai")}</p>` : ''}
    <div role="group" aria-label="${obEsc(i.t("onboarding.language_title"))}" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,12rem),1fr));gap:var(--space-sm);margin:0 0 var(--space-sm)">${buttons}</div>
  `;
}

/** Each language's button uses that language, then the step is drawn again in it. */
function wireStepLanguage(overlay, render) {
  overlay.querySelectorAll('.ob-lang').forEach((b) => b.addEventListener('click', () => {
    const code = b.getAttribute('data-lang');
    if (!code || code === window.i18n.getLanguage()) return;
    Promise.resolve(window.i18n.setLanguage(code)).then(render, render);
  }));
}

/** The browser's language, when it names one there is a file for and the language is English. */
function preselectLanguage(render) {
  const i = window.i18n;
  if (i.getLanguage() !== 'en' || typeof i.deviceChoice !== 'function') return;
  const code = i.deviceChoice();
  if (code && code !== 'en') Promise.resolve(i.setLanguage(code)).then(render, render);
}

// ── Step builders ────────────────────────────────────────────────────────────

function buildStep(step, mnemonic, phraseLocked, steps) {
  steps = steps || onboardSteps();
  const total = steps.length;
  const dots = Array.from({length: total}, (_, i) =>
    `<span style="width:8px;height:8px;border-radius:50%;display:inline-block;background:${i === step ? 'var(--accent)' : 'var(--border)'};margin:0 3px"></span>`
  ).join('');

  const content = steps[step](mnemonic, phraseLocked);
  const isLast  = step === total - 1;
  const isFirst = step === 0;
  const stepOf = window.i18n ? window.i18n.t("onboarding.step_of", { n: step + 1, total }) : `${step + 1} / ${total}`;
  // The language step's Continue says so in the chosen language.
  const onLanguage = steps[step] === stepLanguage;

  return `
    <div style="background:var(--bg-secondary);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-3xl);
                width:100%;max-width:580px;font-family:'Segoe UI',system-ui,sans-serif;
                color:var(--text);max-height:92vh;overflow-y:auto;box-sizing:border-box;">

      <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:var(--space-2xl)">
        <div>${dots}</div>
        <span style="font-size:.7rem;color:var(--text-muted)">${stepOf}</span>
      </div>

      ${content}

      <div style="display:flex;gap:var(--space-lg);justify-content:${isLast ? 'flex-end' : 'space-between'};align-items:center;margin-top:var(--space-2xl);flex-wrap:wrap">
        ${!isLast ? `<button id="ob-skip" style="background:none;border:none;color:var(--text-muted);font-size:.75rem;cursor:pointer;padding:var(--space-sm) var(--space-md);text-decoration:underline">
          ${obEsc(i18n.t('onboarding.wizard.skip'))}
        </button>` : ''}
        <div style="display:flex;gap:var(--space-lg)">
          ${!isFirst ? `<button id="ob-prev"
            style="background:none;border:var(--line);color:var(--text-muted);border-radius:var(--radius);min-height:var(--touch-target);
                   padding:var(--space-md) var(--space-xl);font-size:.85rem;cursor:pointer">← ${obEsc(i18n.t('onboarding.back'))}</button>` : ''}
          <button id="ob-next"${onLanguage ? ` data-i18n-tip="onboarding.language_continue_hint" data-tip-desc="${obEsc(window.i18n.t("onboarding.language_continue_hint"))}"` : ''}
            style="background:var(--accent);color:var(--text-on-accent);border:none;border-radius:var(--radius);min-height:var(--touch-target);
                   padding:var(--space-md) var(--space-xl);font-size:.85rem;font-weight:700;cursor:pointer">
            ${onLanguage ? obEsc(window.i18n.t("onboarding.language_continue")) : isLast ? '🚀 ' + obEsc(i18n.t('onboarding.wizard.go')) : obEsc(i18n.t('onboarding.next')) + ' →'}
          </button>
        </div>
      </div>
    </div>
  `;
}

// ── Step 0: Welcome ───────────────────────────────────────────────────────────
function step0() {
  return `
    <h2 style="font-size:1.4rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-md)">👋 ${obEsc(i18n.t('onboarding.wizard.welcome'))}</h2>
    <p style="font-size:.9rem;line-height:1.65;color:var(--text-secondary);margin:0 0 var(--space-xl)">
      ${wordsWithMarkup(i18n.t('onboarding.wizard.welcome_intro'), { identity: `<strong style="color:var(--text)">${obEsc(i18n.t('onboarding.wizard.welcome_identity'))}</strong>` })}
    </p>

    <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-2xl);margin-bottom:var(--space-xl)">
      <p style="font-size:.85rem;color:var(--text-secondary);margin:0 0 var(--space-lg);font-weight:600">🤔 ${obEsc(i18n.t('onboarding.wizard.no_password'))}</p>
      <p style="font-size:.82rem;color:var(--text-muted);line-height:1.6;margin:0">
        ${wordsWithMarkup(i18n.t('onboarding.wizard.no_password_body'), { key: `<strong style="color:var(--text)">${obEsc(i18n.t('onboarding.wizard.secret_key'))}</strong>` })}
      </p>
    </div>

    <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-2xl)">
      <p style="font-size:.85rem;color:var(--text-secondary);margin:0 0 var(--space-lg);font-weight:600">✅ ${obEsc(i18n.t('onboarding.wizard.means_title'))}</p>
      <ul style="font-size:.82rem;color:var(--text-muted);line-height:1.7;margin:0;padding-left:var(--space-2xl)">
        <li>${obEsc(i18n.t('onboarding.wizard.means_no_company'))}</li>
        <li>${obEsc(i18n.t('onboarding.wizard.means_no_ban'))}</li>
        <li>${obEsc(i18n.t('onboarding.wizard_messages_privacy'))}</li>
        <li>${obEsc(i18n.t('onboarding.wizard.means_everywhere'))}</li>
      </ul>
      ${protectedPageLink()}
    </div>

    <!-- Escape hatch: this device auto-made a fresh identity, but the user may
         already BE someone on another device (phone joining an existing PC
         identity). Offer to link instead of walking them through a throwaway. -->
    <div style="border-top:var(--line);margin-top:var(--space-xl);padding-top:var(--space-xl);text-align:center">
      <p style="font-size:.78rem;color:var(--text-muted);margin:0 0 var(--space-md)">
        ${obEsc(i18n.t('onboarding.wizard.already_have'))}
      </p>
      <button id="ob-link-existing"
        style="background:none;border:var(--line);color:var(--accent);border-radius:var(--radius);
               padding:var(--space-md) var(--space-xl);font-size:.82rem;font-weight:600;cursor:pointer">
        🔗 ${obEsc(i18n.t('onboarding.wizard.link_instead'))}
      </button>
    </div>
  `;
}

/** "What is protected, and what is not" (2026-12-08, gap F3 of docs/design/mobile-pilot.md): the
 *  short page in plain words, in the Library (docs/user/what_is_protected.md), opened in a new tab
 *  so the guide stays. The desktop app's welcome step opens the same page. */
function protectedPageLink() {
  const i = typeof window !== 'undefined' ? window.i18n : null;
  if (!i) return '';
  return `<a id="ob-protected-link" href="/library#what-is-protected" target="_blank" rel="noopener"
      data-i18n="onboarding.protected_link" data-i18n-tip="onboarding.protected_link_hint" data-tip-desc="${obEsc(i.t("onboarding.protected_link_hint"))}"
      style="display:inline-flex;align-items:center;min-height:var(--touch-target);margin-top:var(--space-md);font-size:.85rem;color:var(--accent)">${obEsc(i.t("onboarding.protected_link"))}</a>`;
}

// ── Step 1: Recovery Phrase + Storage Options ────────────────────────────────────
function step1(mnemonic, phraseLocked) {
  // With the protected setup on, no words and no way to copy or save them:
  // the setup's own line (chat-protected.js) says where the PIN opens them.
  if (phraseLocked) {
    const line = typeof protectedPhraseNeedsPinLine === 'function' ? protectedPhraseNeedsPinLine() : '';
    const esc = String(line).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
    return `
    <h2 style="font-size:1.15rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ${obEsc(i18n.t('onboarding.wizard.phrase_title'))}</h2>
    <p class="ob-phrase-locked" style="font-size:.8rem;line-height:1.5;color:var(--text-muted);margin:0 0 var(--space-md)">${esc}</p>
  `;
  }
  const words = mnemonic ? mnemonic.trim().split(/\s+/) : [];
  // The words are never written into this HTML: wireStep1 puts them in #ob-phrase-cover, covered
  // until the person presses Show the words (/shared/phrase-cover.js, 2026-10-16), so a
  // livestream or a stranger looking on never sees them by accident.
  const wordGrid = words.length === 24
    ? `<div id="ob-phrase-cover" style="margin:var(--space-lg) 0"></div>`
    : `<div style="background:var(--bg-secondary);border:var(--line-width) dashed var(--border);border-radius:var(--radius);padding:var(--space-xl);
                   font-size:.8rem;color:var(--text-muted);margin:var(--space-lg) 0;text-align:center">
         ${wordsWithMarkup(i18n.t('onboarding.wizard.phrase_unavailable'), { backup: `<strong>${obEsc(i18n.t('chat.identity_menu.encrypted_backup'))}</strong>` })}
       </div>`;

  return `
    <h2 style="font-size:1.15rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-sm)">🔑 ${obEsc(i18n.t('onboarding.wizard.phrase_title'))}</h2>
    <p style="font-size:.8rem;line-height:1.5;color:var(--text-muted);margin:0 0 var(--space-md)">
      ${wordsWithMarkup(i18n.t('onboarding.wizard.phrase_intro'), { are: `<em>${obEsc(i18n.t('identity.phrase.intro_are'))}</em>`, warning: `<strong style="color:var(--text-secondary)">${obEsc(i18n.t('onboarding.wizard.phrase_is_you'))}</strong>` })}
    </p>

    ${wordGrid}

    <!-- What a lost device or a cleared browser keeps and loses (gap C11 (a) of
         docs/design/mobile-pilot.md): the server holds direct messages for its
         dm_mailbox_ttl_days, 30 by default; older ones live only in this browser. -->
    <p class="ob-lost-device" style="font-size:.75rem;line-height:1.5;color:var(--text-muted);margin:0 0 var(--space-md)">${obEsc(i18n.t("onboarding.lost_device_web"))}</p>

    <p style="font-size:.75rem;color:var(--text-muted);margin:0 0 var(--space-lg)">${obEsc(i18n.t('onboarding.wizard.choose_backup'))}</p>

    <!-- Option A: Paper -->
    <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);margin-bottom:var(--space-md)">
      <p style="font-size:.82rem;color:var(--text);font-weight:700;margin:0 0 var(--space-sm)">📝 ${obEsc(i18n.t('onboarding.wizard.paper'))}</p>
      <p style="font-size:.76rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-md)">
        ${obEsc(i18n.t('onboarding.wizard.paper_body'))}
      </p>
      <div style="display:flex;align-items:center;gap:var(--space-lg)">
        <button id="ob-copy-btn"
          style="background:none;border:var(--line);color:var(--text-muted);border-radius:var(--radius);
                 padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer">📋 ${obEsc(i18n.t('onboarding.wizard.copy_words'))}</button>
        <span id="ob-copy-msg" style="font-size:.7rem;color:var(--success)"></span>
      </div>
    </div>

    <!-- Option B: Encrypted file -->
    <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);margin-bottom:var(--space-md)">
      <p style="font-size:.82rem;color:var(--text);font-weight:700;margin:0 0 var(--space-sm)">💾 ${obEsc(i18n.t('onboarding.wizard.file'))}</p>
      <p style="font-size:.76rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-md)">
        ${wordsWithMarkup(i18n.t('onboarding.wizard.file_body'), { warning: `<strong style="color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.file_apart'))}</strong>` })}
      </p>
      <div style="display:flex;gap:var(--space-md);align-items:center;flex-wrap:wrap">
        <input id="ob-enc-pass" type="password" placeholder="${obEsc(i18n.t('onboarding.wizard.file_passphrase'))}" autocomplete="new-password"
          style="flex:1;min-width:140px;background:var(--bg-secondary);border:var(--line);border-radius:var(--radius);
                 padding:var(--space-sm) var(--space-lg);color:var(--text);font-size:.78rem;outline:none">
        <button id="ob-enc-btn"
          style="background:none;border:var(--line);color:var(--text-muted);border-radius:var(--radius);
                 padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer;white-space:nowrap">💾 ${obEsc(i18n.t('nav.download'))}</button>
        <span id="ob-enc-msg" style="font-size:.7rem;color:var(--success);width:100%"></span>
      </div>
    </div>

    <!-- Option C: Password manager -->
    <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl)">
      <p style="font-size:.82rem;color:var(--text);font-weight:700;margin:0 0 var(--space-sm)">🔐 ${obEsc(i18n.t('onboarding.wizard.manager'))}</p>
      <p style="font-size:.76rem;color:var(--text-muted);line-height:1.5;margin:0 0 var(--space-md)">
        ${wordsWithMarkup(i18n.t('onboarding.wizard.manager_body'), { first: '<a translate="no" href="https://bitwarden.com" target="_blank" rel="noopener" style="color:var(--accent)">Bitwarden</a>', second: '<strong translate="no" style="color:var(--text-muted)">1Password</strong>', note: `<em>${obEsc(i18n.t('onboarding.wizard.manager_note'))}</em>` })}
        <br><strong style="color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.manager_free'))}</strong>
      </p>
      <div style="display:flex;align-items:center;gap:var(--space-lg)">
        <button id="ob-pm-btn"
          style="background:none;border:var(--line);color:var(--text-muted);border-radius:var(--radius);
                 padding:var(--space-sm) var(--space-xl);font-size:.75rem;cursor:pointer">📋 ${obEsc(i18n.t('onboarding.wizard.manager_copy'))}</button>
        <span id="ob-pm-msg" style="font-size:.7rem;color:var(--success)"></span>
      </div>
    </div>
  `;
}

function wireStep1(overlay, mnemonic) {
  // The words, covered until shown (each time this step is drawn, so Back then Next covers them).
  // Copy is there only while the words are shown (BUG-214): a stray click on covered words must
  // not put them on the clipboard, which the cover's hold exists to prevent.
  const coverHost = overlay.querySelector('#ob-phrase-cover');
  const copyBtn = overlay.querySelector('#ob-copy-btn');
  const copyMsg = overlay.querySelector('#ob-copy-msg');
  const showCopy = (shown) => { if (copyBtn) copyBtn.style.display = shown ? '' : 'none'; };
  showCopy(false);
  const phraseCover = coverHost && mnemonic && window.HosPhraseCover
    ? window.HosPhraseCover.words(coverHost, mnemonic, { onChange: showCopy })
    : null;
  // Paper copy
  if (copyBtn && mnemonic) {
    copyBtn.addEventListener('click', () => {
      if (!(phraseCover && phraseCover.isShown())) return;
      navigator.clipboard.writeText(mnemonic).then(() => {
        copyMsg.textContent = i18n.t('onboarding.wizard.copied_paper');
        copyBtn.textContent = i18n.t('donate.copied');
      }).catch(() => { copyMsg.textContent = i18n.t('onboarding.wizard.copy_failed'); });
    });
  }

  // Encrypted file download
  const encBtn  = overlay.querySelector('#ob-enc-btn');
  const encPass = overlay.querySelector('#ob-enc-pass');
  const encMsg  = overlay.querySelector('#ob-enc-msg');
  if (encBtn && mnemonic) {
    encBtn.addEventListener('click', async () => {
      const pass = encPass ? encPass.value.trim() : '';
      if (pass.length < 8) { encMsg.innerHTML = '<span style="color:var(--danger)">' + esc(i18n.t('identity.backup.passphrase_short')) + '</span>'; return; }
      encBtn.disabled = true; encBtn.textContent = i18n.t('identity.backup.encrypting'); encMsg.textContent = '';
      try {
        await downloadEncryptedMnemonic(mnemonic, pass);
        encMsg.textContent = i18n.t('onboarding.wizard.file_downloaded');
        encBtn.textContent = i18n.t('identity.phrase.file_downloaded_button');
      } catch(e) {
        encMsg.innerHTML = `<span style="color:var(--danger)">${e.message}</span>`;
        encBtn.disabled = false; encBtn.textContent = '💾 ' + i18n.t('nav.download');
      }
    });
  }

  // Password manager copy
  const pmBtn = overlay.querySelector('#ob-pm-btn');
  const pmMsg = overlay.querySelector('#ob-pm-msg');
  if (pmBtn && mnemonic) {
    pmBtn.addEventListener('click', () => {
      navigator.clipboard.writeText(mnemonic).then(() => {
        pmMsg.textContent = i18n.t('onboarding.wizard.copied_manager');
        pmBtn.textContent = i18n.t('donate.copied');
      }).catch(() => { pmMsg.textContent = i18n.t('onboarding.wizard.copy_failed'); });
    });
  }
}

// ── Step 2: What is Humanity ─────────────────────────────────────────────────
function step2() {
  return `
    <h2 style="font-size:1.2rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-md)">🌍 ${obEsc(i18n.t('onboarding.wizard.what'))}</h2>
    <p style="font-size:.83rem;line-height:1.6;color:var(--text-muted);margin:0 0 var(--space-xl)">
      ${obEsc(i18n.t('onboarding.wizard.what_body'))}
    </p>

    <div style="display:grid;gap:var(--space-lg)">
      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl)">
        <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">💬 ${obEsc(i18n.t('onboarding.wizard.private'))}</p>
        <p style="font-size:.8rem;color:var(--text-muted);line-height:1.5;margin:0">
          ${obEsc(i18n.t('onboarding.wizard.private_body'))}
        </p>
      </div>

      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl)">
        <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">🚫 ${obEsc(i18n.t('onboarding.wizard.no_feed'))}</p>
        <p style="font-size:.8rem;color:var(--text-muted);line-height:1.5;margin:0">
          ${obEsc(i18n.t('onboarding.wizard.no_feed_body'))}
        </p>
      </div>

      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl)">
        <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">🤝 ${obEsc(i18n.t('onboarding.wizard.owned'))}</p>
        <p style="font-size:.8rem;color:var(--text-muted);line-height:1.5;margin:0">
          ${obEsc(i18n.t('onboarding.wizard.owned_body'))}
        </p>
      </div>
    </div>
  `;
}

// ── Step 3: How to Connect ───────────────────────────────────────────────────
function step3() {
  return `
    <h2 style="font-size:1.2rem;font-weight:800;color:var(--accent);margin:0 0 var(--space-md)">🤝 ${obEsc(i18n.t('onboarding.wizard.people'))}</h2>
    <p style="font-size:.83rem;line-height:1.6;color:var(--text-muted);margin:0 0 var(--space-xl)">
      ${obEsc(i18n.t('onboarding.wizard.people_body'))}
    </p>

    <div style="display:grid;gap:var(--space-lg)">
      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);display:flex;gap:var(--space-lg)">
        <span style="font-size:1.4rem;flex-shrink:0">💬</span>
        <div>
          <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">${obEsc(i18n.t('onboarding.wizard.channel'))}</p>
          <p style="font-size:.79rem;color:var(--text-muted);line-height:1.5;margin:0">
            ${obEsc(i18n.t('onboarding.wizard.channel_body'))}
          </p>
        </div>
      </div>

      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);display:flex;gap:var(--space-lg)">
        <span style="font-size:1.4rem;flex-shrink:0">📮</span>
        <div>
          <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">${obEsc(i18n.t('chat.page.panel_title_dms'))}</p>
          <p style="font-size:.79rem;color:var(--text-muted);line-height:1.5;margin:0">
            ${obEsc(i18n.t('onboarding.wizard.dm_body'))}
          </p>
        </div>
      </div>

      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);display:flex;gap:var(--space-lg)">
        <span style="font-size:1.4rem;flex-shrink:0">🪪</span>
        <div>
          <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">${obEsc(i18n.t('onboarding.wizard.cards'))}</p>
          <p style="font-size:.79rem;color:var(--text-muted);line-height:1.5;margin:0">
            ${obEsc(i18n.t('onboarding.wizard.cards_body'))}
          </p>
        </div>
      </div>

      <div style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-xl) var(--space-xl);display:flex;gap:var(--space-lg)">
        <span style="font-size:1.4rem;flex-shrink:0">✏️</span>
        <div>
          <p style="font-size:.85rem;color:var(--text);font-weight:600;margin:0 0 var(--space-sm)">${obEsc(i18n.t('onboarding.wizard.profile'))}</p>
          <p style="font-size:.79rem;color:var(--text-muted);line-height:1.5;margin:0">
            ${obEsc(i18n.t('onboarding.wizard.profile_body'))}
          </p>
        </div>
      </div>
    </div>
  `;
}

// ── Step 4: Launch Pad ───────────────────────────────────────────────────────
function step4() {
  const pubKey = (window.myIdentity && myIdentity.publicKeyHex || '').slice(0, 20);
  return `
    <h2 style="font-size:1.2rem;font-weight:800;color:var(--success);margin:0 0 var(--space-md)">🚀 ${obEsc(i18n.t('onboarding.wizard.ready'))}</h2>
    <p style="font-size:.83rem;line-height:1.6;color:var(--text-muted);margin:0 0 var(--space-xl)">
      ${obEsc(i18n.t('onboarding.wizard.ready_body'))}
    </p>

    ${pubKey ? `<div style="background:var(--bg);border:var(--line);border-radius:var(--radius);padding:var(--space-lg) var(--space-xl);margin-bottom:var(--space-xl);font-size:.75rem;color:var(--text-muted)">
      ${wordsWithMarkup(i18n.t('onboarding.wizard.public_id'), { id: `<code style="color:var(--text-muted)">${pubKey}…</code>` })}
      <br><span style="font-size:.68rem;color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.public_id_note'))}</span>
    </div>` : ''}

    <div style="display:grid;grid-template-columns:1fr 1fr;gap:var(--space-md);margin-bottom:var(--space-xl)">
      <button ${hosOn.attr('click', `openSeedPhraseModal()`)} id="ob-seed-btn"
        style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-lg);
               color:var(--accent);font-size:.8rem;font-weight:600;cursor:pointer;text-align:left">
        🔑 ${obEsc(i18n.t('onboarding.wizard.view_phrase'))}<br>
        <span style="font-size:.7rem;color:var(--text-muted);font-weight:var(--text-weight)">${obEsc(i18n.t('onboarding.wizard.view_phrase_note'))}</span>
      </button>
      <button ${hosOn.attr('click', `openEncryptedBackupModal()`)} id="ob-bkp-btn"
        style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-lg);
               color:var(--text);font-size:.8rem;font-weight:600;cursor:pointer;text-align:left">
        🔑 ${obEsc(i18n.t('chat.identity_menu.encrypted_backup'))}<br>
        <span style="font-size:.7rem;color:var(--text-muted);font-weight:var(--text-weight)">${obEsc(i18n.t('onboarding.wizard.backup_note'))}</span>
      </button>
      <button ${hosOn.attr('click', `openEditProfileModal()`)} id="ob-prof-btn"
        style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-lg);
               color:var(--text);font-size:.8rem;font-weight:600;cursor:pointer;text-align:left">
        ✏️ ${obEsc(i18n.t('onboarding.wizard.edit_profile'))}<br>
        <span style="font-size:.7rem;color:var(--text-muted);font-weight:var(--text-weight)">${obEsc(i18n.t('onboarding.wizard.edit_profile_note'))}</span>
      </button>
      <button ${hosOn.attr('click', `openKeyProtectionModal()`)} id="ob-kp-btn"
        style="background:var(--bg);border:var(--line);border-radius:var(--radius-lg);padding:var(--space-lg);
               color:var(--text);font-size:.8rem;font-weight:600;cursor:pointer;text-align:left">
        🔒 ${obEsc(i18n.t('onboarding.wizard.protect'))}<br>
        <span style="font-size:.7rem;color:var(--text-muted);font-weight:var(--text-weight)">${obEsc(i18n.t('onboarding.wizard.protect_note'))}</span>
      </button>
    </div>

    <p style="font-size:.75rem;color:var(--text-muted);line-height:1.5;margin:0">
      💡 ${wordsWithMarkup(i18n.t('onboarding.wizard.reopen'), { help: `<strong style="color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.reopen_help'))}</strong>`, menu: `<strong style="color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.reopen_menu'))}</strong>`, section: `<strong style="color:var(--text-muted)">${obEsc(i18n.t('onboarding.wizard.reopen_section'))}</strong>`, recovery: '<code>/recovery</code>', backup: '<code>/backup</code>' })}
    </p>
  `;
}

function wireStep4(overlay) {
  // Buttons on the launch pad close the wizard before opening their modals
  // so the modals don't stack on top of the wizard.
  ['ob-seed-btn','ob-bkp-btn','ob-prof-btn','ob-kp-btn'].forEach(id => {
    const btn = overlay.querySelector('#' + id);
    if (btn) {
      // Its own handler runs after the wizard closes, through safe-markup.js (2026-11-20: it was
      // run with new Function, which the site's policy refuses, so the modal never opened). The
      // attribute holds only a token: hosOn.handlerOf gives the text the page registered.
      const originalClick = hosOn.handlerOf(btn, 'click');
      btn.removeAttribute('data-on-click');
      btn.addEventListener('click', () => {
        localStorage.setItem(ONBOARD_DONE_KEY, '1');
        overlay.remove();
        // Small delay so overlay is removed before modal opens
        setTimeout(() => {
          if (originalClick) hosOn.run(originalClick, btn, null);
        }, 80);
      });
    }
  });
}

/**
 * Re-open the onboarding wizard manually (e.g. from a Help menu).
 * Clears the done flag so the full flow shows again.
 */
function reopenOnboardingWizard() {
  localStorage.removeItem(ONBOARD_DONE_KEY);
  showOnboardingWizard(undefined, { reopened: true });
}
