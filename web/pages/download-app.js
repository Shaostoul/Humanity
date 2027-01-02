// The Download page (web/pages/download.html): the card of the device it is read on, on top, and the files'
// sizes. Every word is the page's own or data/i18n/en.json's, by key. A card names its file (data-file); the
// newest release's files come from this server's own list, never GitHub's API, which sent every visitor's
// address to GitHub (BUG-281, 2026-11-07). GitHub sees a visitor only when they press Download.
(function () {
  'use strict';
  const T = (key, vars) => window.i18n.t('download.' + key, vars);
  const $ = (id) => document.getElementById(id);

  /** The card of the device this browser runs on: { card, or: the other Mac's card when the browser will not
   *  say which chip, arm: a Linux computer with an Arm processor, which has no program yet }. `seen` is what
   *  navigator.userAgentData says, in lower case, where a browser has it. */
  function deviceOf(ua, seen, touches) {
    const os = seen.platform || (/Android/.test(ua) ? 'android' : /iPhone|iPad|iPod/.test(ua) ? 'ios' : /Macintosh/.test(ua) ? 'macos' : /Windows/.test(ua) ? 'windows' : /CrOS/.test(ua) ? 'chrome os' : /Linux/.test(ua) ? 'linux' : '');
    if (os === 'macos') {
      // An iPad calls itself a Macintosh, but takes several fingers at once.
      if (touches > 1) return { card: 'card-ios' };
      // Every Mac browser says "Intel", whatever the chip. Only Chrome and Edge can be asked, and they
      // answer "arm" or "x86". Unasked, the Apple chip, which every new Mac has had since 2023.
      if (/^arm/.test(seen.architecture || '')) return { card: 'card-macos-arm' };
      if (/^x86/.test(seen.architecture || '')) return { card: 'card-macos-intel' };
      return { card: 'card-macos-arm', or: 'card-macos-intel' };
    }
    if (os === 'linux') return /aarch64|armv|arm64/i.test(ua) || /^arm/.test(seen.architecture || '') ? { card: 'card-web', arm: true } : { card: 'card-linux' };
    return { card: { windows: 'card-windows', android: 'card-android', ios: 'card-ios' }[os] || 'card-web' };
  }

  /** The newest release this server holds, from its own list (written by scripts/vps/regen-releases-manifest
   *  when a release lands): { tag, assets: [{ name, size }] }, or null. */
  async function newestRelease() {
    try {
      const list = await (await fetch('/releases/manifest.json')).json(), newest = list && list.releases && list.releases[0];
      return newest && newest.tag ? { tag: newest.tag, assets: newest.assets || [] } : null;
    } catch (e) { return null; } // the cards' own links go to the newest release on GitHub
  }

  /** Each card's link and line for the release: its own file's address and size. Only a list that lacks the phone app, by its
   *  exact name (never a test-signed one), says it is not there; a server without a list does not know, and its cards keep the
   *  links to the newest release (issue 232, 2026-12-31: public.guide said no release carried it). */
  function fillCards(release) {
    for (const card of document.querySelectorAll('[data-file]')) {
      const file = release && release.assets.find((a) => a && a.name === card.dataset.file);
      if (release && card.id === 'card-android') for (const part of document.querySelectorAll('[data-when]')) part.hidden = (part.dataset.when === 'there') !== !!file;
      if (!file) continue;
      const at = (f) => 'https://github.com/Shaostoul/Humanity/releases/download/' + encodeURIComponent(release.tag) + '/' + encodeURIComponent(f.name);
      card.querySelector('a[href*="/releases/"]').href = at(file);
      const line = card.querySelector('.dl-size');
      line.removeAttribute('data-i18n'); // or the page's own words would come back over it
      line.textContent = T('size_line', { size: Math.round(file.size / 1e6), version: release.tag.replace(/^v/, '') });
      // A small first download (2027-01-01): what comes after it by itself, and everything in one file for
      // whoever has no good line. A release from before has no such file, and its card says nothing of it.
      const whole = release.assets.find((a) => a && a.name === file.name.replace(/\.zip$/, '-whole.zip') && a.name !== file.name);
      if (!whole) continue;
      const after = document.createElement('p'), link = document.createElement('a'), all = document.createElement('p');
      after.className = all.className = 'dl-size';
      after.textContent = T('world_after', { size: Math.round((whole.size - file.size) / 1e6) });
      link.className = 'dl-whole';
      link.href = at(whole);
      link.textContent = T('whole', { size: Math.round(whole.size / 1e6) });
      link.setAttribute('data-i18n-tip', 'download.whole_hint');
      link.setAttribute('data-tip-desc', T('whole_hint'));
      all.append(link);
      line.after(after, all);
    }
  }

  /** This device's card on top: its own card's picture, name, words, button and steps, the steps open. */
  function showThis(device) {
    const from = $(device.card), shown = (sel) => [...from.querySelectorAll(sel)].filter((e) => !e.hidden).map((e) => e.cloneNode(true));
    const el = (tag, cls, kids) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...kids); return e; };
    const name = from.querySelector('h3').textContent, get = shown('.dl-get')[0], steps = shown('.dl-steps')[0];
    const title = el('h2', '', [name]), label = el('p', 'dl-runs', [T('for_this_device')]);
    if (get.getAttribute('data-i18n') === 'download.get') { get.textContent = T('get_for', { system: name }); get.removeAttribute('data-i18n'); }
    get.className = 'hos-button primary dl-get';
    const buttons = [get];
    if (device.or) {
      const other = $(device.or).querySelector('.dl-get').cloneNode(true);
      other.textContent = T('mac_other');
      other.removeAttribute('data-i18n');
      buttons.push(other);
    }
    const box = $('dl-this');
    box.replaceChildren(el('div', 'dl-head', [from.querySelector('.dl-icon').cloneNode(true), el('div', '', [label, title])]), el('div', 'dl-buttons', buttons), ...shown('.dl-size'));
    if (device.arm) box.append(el('p', '', [T('linux_arm')]));
    else if (steps) box.append(...steps.querySelector('summary + *').childNodes);
    else box.append(...shown(':scope > .dl-step, :scope > a:not(.hos-button)'));
    box.hidden = false;
    if (window.i18n.apply) window.i18n.apply(box);
  }

  (async () => {
    const data = navigator.userAgentData, seen = { platform: ((data && data.platform) || '').toLowerCase() };
    if (seen.platform === 'macos' || seen.platform === 'linux') {
      try { seen.architecture = (await data.getHighEntropyValues(['architecture'])).architecture; } catch (e) { /* it will not say */ }
    }
    const device = deviceOf(navigator.userAgent || '', seen, navigator.maxTouchPoints || 0);
    showThis(device);
    // What the desktop app does stands over the desktop's download. On a phone that is the cards of the computers: the phone app has no 3D world.
    if (!/windows|macos|linux/.test(device.card)) document.querySelector('.dl-links').after($('dl-first'));
    fillCards(await newestRelease());
    showThis(device);
  })();
})();
