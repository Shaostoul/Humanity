/* What this device is, as far as a web page may see it (2026-12-24): its system, browser, processor
   cores, memory, graphics and screen. One reader for the website: the Apps page's right column and
   the chat's System Info window (chat-profile.js, where it came from).

   Read here, shown to the person using it, sent nowhere by this file. A browser says little on
   purpose: memory is rounded (and never above a few GB in some), Safari and Firefox leave some of it
   out, and what is plugged in is not said at all. What it does not say is null, never a guess.

   Required by Node, where scripts/tests/apps-web.test.js runs it. */
(function (root) {
  'use strict';

  /** The graphics card's own name out of WebGL's long line: "ANGLE (Example, Example Graphics 60
      (0x00001234) Direct3D11 vs_5_0 ps_5_0, D3D11)" is "Example Graphics 60". */
  function plainGraphics(line) {
    if (!line) return null;
    const angle = String(line).match(/^ANGLE \(([^,]*), (.*), [^,]*\)$/);
    return (angle ? angle[2] : String(line))
      .replace(/^ANGLE \w+ Renderer: /, '')
      .replace(/\s*\(0x[0-9a-f]+\)/i, '')
      .replace(/\s+(Direct3D|OpenGL|Vulkan)\S*.*$/, '')
      .replace(/\((R|TM)\)/g, '')
      .replace(/\s+/g, ' ')
      .trim() || null;
  }

  /** The system in the browser's own line about itself. */
  function systemOf(ua, touch) {
    if (/iPhone|iPod/.test(ua)) return 'iPhone';
    // An iPad calls itself a Mac; no Mac has a touch screen.
    if (/iPad/.test(ua) || (/Macintosh/.test(ua) && touch > 1)) return 'iPad';
    const android = ua.match(/Android (\d+)/);
    if (/Android/.test(ua)) return android ? 'Android ' + android[1] : 'Android';
    if (/Windows/.test(ua)) return 'Windows';
    if (/Macintosh|Mac OS X/.test(ua)) return 'macOS';
    if (/CrOS/.test(ua)) return 'ChromeOS';
    if (/Linux/.test(ua)) return 'Linux';
    return null;
  }

  /** The browser and its version. Every one of them also names others, so the order matters. */
  function browserOf(ua) {
    for (const [name, sign] of [['Edge', /Edg(?:A|iOS)?\/(\d+)/], ['Opera', /OPR\/(\d+)/], ['Firefox', /(?:Firefox|FxiOS)\/(\d+)/], ['Chrome', /(?:Chrome|CriOS)\/(\d+)/], ['Safari', /Version\/(\d+)[^ ]* .*Safari/]]) {
      const m = ua.match(sign);
      if (m) return name + ' ' + m[1];
    }
    return null;
  }

  /** What `win` (the browser's window) says of the device. */
  /** How far the person has zoomed the page in, 1 for not. Chrome counts its zoom into the dots a
      page is told of; the window's width as the screen has it (outerWidth) beside the page's own
      (innerWidth) shows it. Only one of the browser's own steps counts, that leaves the screen at a
      size a screen is set to and the window taller than its page: a panel open beside the page
      makes it narrower too. */
  const STEPS = [1 / 4, 1 / 3, 1 / 2, 2 / 3, 3 / 4, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3, 4, 5];
  function zoomOf(win, ua) {
    if (!/Chrome\//.test(ua) || !win.outerWidth || !win.innerWidth) return 1;
    const said = win.outerWidth / win.innerWidth;
    const step = STEPS.reduce((a, b) => (Math.abs(b - said) < Math.abs(a - said) ? b : a));
    const quarters = ((win.devicePixelRatio || 1) / step) * 4;
    const set = quarters > 3.96 && Math.abs(quarters - Math.round(quarters)) < 0.04;
    return set && Math.abs(said / step - 1) < 0.04 && win.outerHeight >= win.innerHeight * step ? step : 1;
  }

  function read(win) {
    const nav = win.navigator || {};
    const screen = win.screen || {};
    let renderer = null;
    let vendor = null;
    try {
      const gl = win.document.createElement('canvas').getContext('webgl');
      const ext = gl && gl.getExtension('WEBGL_debug_renderer_info');
      if (ext) {
        renderer = gl.getParameter(ext.UNMASKED_RENDERER_WEBGL);
        vendor = gl.getParameter(ext.UNMASKED_VENDOR_WEBGL);
      }
      const lose = gl && gl.getExtension('WEBGL_lose_context');
      if (lose) lose.loseContext();
    } catch (e) { /* no WebGL here */ }
    const ua = String(nav.userAgent || '');
    const ratio = (win.devicePixelRatio || 1) / zoomOf(win, ua);
    return {
      system: systemOf(ua, nav.maxTouchPoints || 0),
      browser: browserOf(ua),
      threads: nav.hardwareConcurrency || null,
      memoryGB: nav.deviceMemory || null,
      graphics: plainGraphics(renderer),
      graphicsVendor: vendor || null,
      // The screen's own dots: a page counts in its own, larger ones on a sharp screen.
      width: screen.width ? Math.round(screen.width * ratio) : null,
      height: screen.height ? Math.round(screen.height * ratio) : null,
      colourDepth: screen.colorDepth || null,
    };
  }

  const api = { read, zoomOf, plainGraphics, systemOf, browserOf };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  else root.HosThisDevice = api;
})(typeof window !== 'undefined' ? window : globalThis);
