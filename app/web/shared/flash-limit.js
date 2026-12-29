/* shared/flash-limit.js: no video or moving picture on the website flashes more than about once in a second (2026-12-23), the
 * twin of the desktop app's src/media/flash_limit.rs, with the same numbers (scripts/tests/flash-limit-web.test.js compares).
 *
 * WHY. More than three flashes in a second can cause seizures (WCAG 2.3.1), and a film can flash: gunfire, a strobe, quick
 * cuts. Read in docs/reference/findings/2026-12-23-flash-and-pattern-limits.md.
 *
 * WHAT IT DOES. It looks at every picture of a video at 128 by 72 points. When a quarter of the picture gets lighter by a
 * tenth of white after it was darker, or turns to a saturated red, that is a flash, and one in a second may come. What would be
 * one more is shown darker, or in weak colors when it is red that comes, with a CSS filter. There is no off switch.
 *
 * TWO WAYS IN. A page that draws its pictures itself (Watch) asks before it draws (`before`): the picture is darker by just so
 * much that it is no flash, and comes up again when it may. A <video> is drawn by the browser, which says so only once it did
 * (`after`): a second flash is seen before anybody can do anything about it. So a video that flashes is shown at a third of
 * its light from then on, where black and white themselves are no flash, until it was calm for a second. The first second
 * then has two flashes, or three when red follows, and while the video goes on flashing there is none.
 *
 * A MOVING PICTURE (a GIF, or a WebP or PNG that moves) is played by the browser with no word to the page. So a GIF is shown at
 * a third of its light until all of its pictures were looked at: one that flashes more than once in a second then stands
 * still and says why, and any other plays as it is. With Reduce Motion on every one stands still, and so does every GIF in a
 * browser that shows a page no single pictures (it has no ImageDecoder), and every WebP or PNG whose own first bytes say that it
 * moves. A GIF or a WebP this page may not read, another site's, stays at a third of its light.
 *
 * NOT seen by it: stripes and patterns; a video or a PNG of another site that does not let this page read it (nearly every PNG
 * stands still, so those are left as they are); a WebP or PNG while it is still coming in; and a video in the browser's own small window outside the page.
 *
 * Loaded by every page that shows videos or people's pictures. Pure enough to test in node.
 */
(function (root) {
  'use strict';

  // The same as in src/media/flash_limit.rs, which says what each is for.
  var ACROSS = 16;
  var DOWN = 9;
  var FIELDS = ACROSS * DOWN;
  var POINTS = 8;
  var EACH = POINTS * POINTS;
  var MANY = Math.floor(Math.floor(FIELDS * 3 / 4) / 4);
  var MOVED = 0.03;
  var STIRRED = 0.01;
  var TOGETHER_S = 0.17;
  var STEP = 0.09;
  var BRIGHT = 0.8;
  var RED = 0.8;
  var RED_STEP = 0.2;
  var GLARE = 0.005;
  var WEAK = 51;
  var HOLDS_S = 1.0;
  // And in src/renderer/flash_guard.rs: how long a flash counts after it was last seen coming up.
  var COUNTS_S = 1.05;
  var WHOLE = { light: 256, color: 256 };
  // Of 256, about a third: white is then lighter than black by less than STEP.
  var THIRD = 84;

  var LIGHT = new Float32Array(256);
  for (var i = 0; i < 256; i++) {
    var v = i / 255;
    LIGHT[i] = v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
  }

  /** One flash in a second for all videos of a page together. */
  function Guard() {
    this.flashes = [];
    this.last = 0;
  }
  Guard.prototype.forget = function (now) {
    this.flashes = this.flashes.filter(function (f) { return now - f.at < COUNTS_S; });
  };
  /** May a flash begin? Its name, or null. */
  Guard.prototype.may = function (now) {
    this.forget(now);
    return this.flashes.length ? null : this.took(now);
  };
  /** A flash that was seen, asked for or not. */
  Guard.prototype.took = function (now) {
    this.flashes.push({ yes: ++this.last, at: now });
    return this.last;
  };
  /** This one still comes up: is it counted until now? */
  Guard.prototype.goesOn = function (now, yes) {
    this.forget(now);
    var f = this.flashes.filter(function (f) { return f.yes === yes; })[0];
    if (f) f.at = now;
    return f ? yes : null;
  };

  /** How one number of a picture is shown. */
  function shownPoint(from, at, shown, to, put) {
    var r = from[at], g = from[at + 1], b = from[at + 2];
    var gray = (54 * r + 183 * g + 19 * b) >> 8;
    to[put] = ((gray * (256 - shown.color) + r * shown.color) * shown.light) >>> 16;
    to[put + 1] = ((gray * (256 - shown.color) + g * shown.color) * shown.light) >>> 16;
    to[put + 2] = ((gray * (256 - shown.color) + b * shown.color) * shown.light) >>> 16;
  }

  /** What a field looks like: its light, whether it is a saturated red, and its color (CIE 1976 u'v'). */
  function lookOf(r, g, b) {
    var light = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    r += GLARE; g += GLARE; b += GLARE;
    var x = 0.4124 * r + 0.3576 * g + 0.1805 * b, y = 0.2126 * r + 0.7152 * g + 0.0722 * b, z = 0.0193 * r + 0.1192 * g + 0.9505 * b;
    var all = x + 15 * y + 3 * z;
    return { light: light, red: r >= RED * (r + g + b), u: 4 * x / all, v: 9 * y / all };
  }
  function apart(a, b) { return Math.hypot(a.u - b.u, a.v - b.v); }
  function fromRed(a) { return Math.hypot(a.u - 0.4507, a.v - 0.5229); }

  /** Did the light of a point go so far? */
  function far(a, i, b, j, by) {
    return Math.abs(LIGHT[a[i]] - LIGHT[b[j]]) >= by || Math.abs(LIGHT[a[i + 1]] - LIGHT[b[j + 1]]) >= by || Math.abs(LIGHT[a[i + 2]] - LIGHT[b[j + 2]]) >= by;
  }

  /** One video's, for as long as it is on the page. */
  function Limit(guard) {
    var black = lookOf(0, 0, 0);
    this.guard = guard;
    this.fields = [];
    for (var f = 0; f < FIELDS; f++) this.fields.push({ up: null, light: 0, red: null, uv: { u: black.u, v: black.v }, fell: false });
    var all = FIELDS * EACH;
    this.points = new Uint8Array(all * 3);
    // What was last shown in each: when its field was darkest, and least red; when it last changed itself, and when that was.
    this.dark = new Uint8Array(all * 3);
    this.unred = new Uint8Array(all * 3);
    this.last = new Uint8Array(all * 3);
    this.since = new Float64Array(all).fill(-Infinity);
    this.yes = null;
    this.held = null;
    this.shownNow = WHOLE;
  }

  function isNew(up, now) { return up !== null && !up.asked && now - up.at < TOGETHER_S; }
  function getsLighter(f, l) { return f.up === null && f.light < BRIGHT && l.light >= f.light + STEP; }
  function getsDarker(f, l) { return f.up !== null && l.light < BRIGHT && l.light <= f.light - STEP; }
  function getsRed(f, l) { return f.red === null && l.red && apart(l, f.uv) > RED_STEP; }
  function leavesRed(f, l) { return f.red !== null && !l.red && apart(l, f.uv) > RED_STEP; }

  /** Take a picture of 128 by 72 points (its red, green, blue and cover, row by row), field by field. */
  Limit.prototype.lookAt = function (rgba) {
    var put = 0;
    for (var fy = 0; fy < DOWN; fy++) for (var fx = 0; fx < ACROSS; fx++) {
      for (var py = 0; py < POINTS; py++) {
        var from = ((fy * POINTS + py) * ACROSS * POINTS + fx * POINTS) * 4;
        for (var px = 0; px < POINTS; px++, from += 4) {
          this.points[put++] = rgba[from];
          this.points[put++] = rgba[from + 1];
          this.points[put++] = rgba[from + 2];
        }
      }
    }
  };

  /** The fields, shown so. */
  Limit.prototype.looks = function (shown) {
    var p = new Uint8Array(3), each = [];
    for (var f = 0; f < FIELDS; f++) {
      var r = 0, g = 0, b = 0;
      for (var n = f * EACH * 3; n < (f + 1) * EACH * 3; n += 3) {
        shownPoint(this.points, n, shown, p, 0);
        r += LIGHT[p[0]]; g += LIGHT[p[1]]; b += LIGHT[p[2]];
      }
      each.push(lookOf(r / EACH, g / EACH, b / EACH));
    }
    return { each: each, shown: shown };
  };

  /** How many points of a field changed just now and are not as in `from`, if it is shown so. */
  Limit.prototype.moved = function (f, shown, from, now) {
    var p = new Uint8Array(3), many = 0;
    for (var n = f * EACH; n < (f + 1) * EACH; n++) {
      shownPoint(this.points, n * 3, shown, p, 0);
      if ((now - this.since[n] < TOGETHER_S || far(p, 0, this.last, n * 3, STIRRED)) && far(p, 0, from, n * 3, MOVED)) many++;
    }
    return many;
  };

  /** Does so much of the picture flash, if it is shown so? By its light, by its red. */
  Limit.prototype.many = function (looks, now) {
    var light = 0, red = 0;
    for (var n = 0; n < FIELDS; n++) {
      var f = this.fields[n], l = looks.each[n];
      if (getsLighter(f, l) || (isNew(f.up, now) && !getsDarker(f, l))) light += this.moved(n, looks.shown, this.dark, now);
      if (getsRed(f, l) || (isNew(f.red, now) && !leavesRed(f, l))) red += this.moved(n, looks.shown, this.unred, now);
    }
    return { light: light >= MANY * EACH, red: red >= MANY * EACH };
  };
  Limit.prototype.isFlash = function (looks, now) {
    var m = this.many(looks, now);
    return m.light || m.red;
  };

  /** Ask for the flash in this picture: the one that goes on until much of the picture got darker again, or a new one. */
  Limit.prototype.allowed = function (whole, now) {
    var falls = 0;
    this.fields.forEach(function (f, n) { if (f.fell || getsDarker(f, whole.each[n]) || leavesRed(f, whole.each[n])) falls++; });
    var yes = this.yes !== null && falls < MANY ? this.guard.goesOn(now, this.yes) : null;
    if (yes === null) {
      yes = this.guard.may(now);
      if (yes !== null) this.fields.forEach(function (f) { f.fell = false; });
    }
    this.yes = yes;
    return yes !== null;
  };

  Limit.prototype.mayBeWhole = function (whole, now) {
    var flash = this.isFlash(whole, now);
    var yes = flash ? this.allowed(whole, now) : this.held === null || now - this.held.no >= HOLDS_S;
    if (yes) {
      this.held = null;
      this.isShown(whole, now, flash);
    }
    return yes;
  };

  /** How the picture `rgba` may be shown at `now`, in seconds: how much of its light and of its color, of 256. */
  Limit.prototype.decide = function (rgba, now) {
    this.lookAt(rgba);
    var whole = this.looks(WHOLE);
    if (this.mayBeWhole(whole, now)) return (this.shownNow = WHOLE);
    var most = this.held ? this.held.shown : WHOLE, no = this.held ? this.held.no : now;
    var color = this.many(whole, now).red ? WEAK : most.color;
    var dark = 0, light = most.light + 1;
    while (light - dark > 1) {
      var middle = (dark + light) >> 1;
      if (this.isFlash(this.looks({ light: middle, color: color }), now)) light = middle; else dark = middle;
    }
    var shown = { light: dark, color: color };
    this.held = { shown: shown, no: this.isFlash(whole, now) ? now : no };
    this.isShown(this.looks(shown), now, false);
    return (this.shownNow = shown);
  };

  /** While no new picture comes: may the last one be shown as it came? */
  Limit.prototype.again = function (now) {
    if (this.shownNow === WHOLE) return false;
    if (!this.mayBeWhole(this.looks(WHOLE), now)) return false;
    this.shownNow = WHOLE;
    return true;
  };

  Limit.prototype.isShown = function (looks, now, asked) {
    var comesUp = 0;
    for (var n = 0; n < FIELDS; n++) {
      var f = this.fields[n], l = looks.each[n];
      if (f.up !== null && l.light > f.light + 0.002) comesUp++;
      if (getsDarker(f, l) || leavesRed(f, l)) f.fell = true;
      if (getsLighter(f, l)) { f.up = { at: now, asked: asked }; f.light = l.light; }
      else if (getsDarker(f, l)) { f.up = null; f.light = l.light; }
      else f.light = f.up !== null ? Math.max(f.light, l.light) : Math.min(f.light, l.light);
      if (getsRed(f, l)) { f.red = { at: now, asked: asked }; f.uv = l; }
      else if (leavesRed(f, l)) { f.red = null; f.uv = l; }
      else if ((fromRed(l) < fromRed(f.uv)) === (f.red !== null)) f.uv = l;
      if (asked && f.up) f.up.asked = true;
      if (asked && f.red) f.red.asked = true;
      this.keep(n, looks.shown, now, f.up === null && f.light === l.light, f.red === null && f.uv === l);
    }
    if (comesUp >= MANY && this.yes !== null) this.guard.goesOn(now, this.yes);
  };
  Limit.prototype.keep = function (f, shown, now, darkest, leastRed) {
    var p = new Uint8Array(3);
    for (var n = f * EACH; n < (f + 1) * EACH; n++) {
      shownPoint(this.points, n * 3, shown, p, 0);
      if (darkest) this.dark.set(p, n * 3);
      if (leastRed) this.unred.set(p, n * 3);
      if (far(p, 0, this.last, n * 3, STIRRED)) {
        this.last.set(p, n * 3);
        this.since[n] = now;
      }
    }
  };

  /** For a video that the browser drew already: it only counts, and `shownNow` is how the next picture is shown. */
  function After(guard) {
    var self = this;
    this.guard = guard;
    this.shownNow = WHOLE;
    /** When the video, as it came, flashed last; and whether the picture now is a new flash of it. */
    this.last = -Infinity;
    this.fresh = false;
    this.film = new Limit({ may: function () { self.fresh = true; return 1; }, goesOn: function (now, yes) { return yes; } });
  }
  /** Is this picture a new flash of the video as it came? By its light, by its red; or null. */
  After.prototype.flash = function (rgba, now) {
    this.film.lookAt(rgba);
    var whole = this.film.looks(WHOLE), kind = this.film.many(whole, now);
    this.fresh = false;
    this.film.mayBeWhole(whole, now);
    return this.fresh ? kind : null;
  };
  After.prototype.decide = function (rgba, now) {
    var kind = this.flash(rgba, now);
    if (kind) {
      this.last = now;
      var dark = this.shownNow.light < 256, weak = this.shownNow.color < 256;
      // It was seen: it is the one that may come, or it counts all the same and is the last.
      if ((kind.light && !dark || kind.red && !weak) && this.guard.may(now) === null) {
        this.guard.took(now);
        this.shownNow = { light: THIRD, color: weak || kind.red ? WEAK : 256 };
      }
    }
    this.again(now);
    return this.shownNow;
  };
  /** Calm for a second, and nothing else flashed: it comes up. */
  After.prototype.again = function (now) {
    if (this.shownNow === WHOLE || now - this.last < HOLDS_S || this.guard.may(now) === null) return false;
    this.shownNow = WHOLE;
    return true;
  };

  /** The CSS filter that shows a picture so. */
  function filterOf(shown) {
    var parts = [];
    if (shown.color < 256) parts.push('saturate(' + (shown.color / 256).toFixed(3) + ')');
    if (shown.light < 256) parts.push('brightness(' + (shown.light / 256).toFixed(3) + ')');
    return parts.join(' ');
  }

  var ONE = new Guard();
  var small = null;
  /** A picture (a video, a bitmap) at 128 by 72 points, or null when this page may not read it. `paper`: what is behind it. */
  function pointsOf(picture, doc, paper) {
    if (!small) {
      var c = doc.createElement('canvas');
      c.width = ACROSS * POINTS;
      c.height = DOWN * POINTS;
      small = c.getContext('2d', { willReadFrequently: true });
      small.imageSmoothingEnabled = false;
    }
    try {
      if (paper) {
        small.fillStyle = paper;
        small.fillRect(0, 0, ACROSS * POINTS, DOWN * POINTS);
      }
      small.drawImage(picture, 0, 0, ACROSS * POINTS, DOWN * POINTS);
      return small.getImageData(0, 0, ACROSS * POINTS, DOWN * POINTS).data;
    } catch (e) {
      // Another site's picture. The canvas cannot be read any more: the next one gets a new one.
      small = null;
      return null;
    }
  }

  /**
   * What looks at the pictures of `el` and holds its filter: call the answer with each picture. `before`: `el` is a canvas and
   * the page draws the picture on it next, in the same go. `after`: `el` is a <video>, and the browser drew the picture.
   * `page` is for the tests: a stand-in document, clock, wait and count.
   */
  function before(el, page) { return eye(el, Limit, page || {}); }
  function after(el, page) { return eye(el, After, page || {}); }
  function eye(el, Kind, page) {
    var doc = page.doc || root.document;
    var clock = page.clock || function () { return root.performance.now() / 1000; };
    var later = page.later || function (f) { root.setTimeout(f, 100); };
    var limit = new Kind(page.guard || ONE), waits = false;
    function show(shown) {
      var f = filterOf(shown);
      if (el.style.filter !== f) el.style.filter = f;
      if (shown !== WHOLE && !waits) {
        waits = true;
        later(again);
      }
    }
    /** The last picture stands: it comes up when it may. */
    function again() {
      waits = false;
      limit.again(clock());
      show(limit.shownNow);
    }
    return function (picture) {
      var points = pointsOf(picture, doc);
      if (points) show(limit.decide(points, clock()));
      return points !== null;
    };
  }

  /** Not longer than this many pictures, nor many seconds: enough for any flicker to show itself. */
  var MOST_PICTURES = 600;
  var LONGEST_S = 20;

  /**
   * Does the moving picture of these bytes flash more than once in a second? `Decoder` is the browser's ImageDecoder.
   * Answers { moves, flashes }.
   */
  async function judge(bytes, type, Decoder, points) {
    var decoder = new Decoder({ data: bytes, type: type });
    try {
      // All of it, or it does not know yet how many pictures there are.
      await decoder.completed;
      var many = decoder.tracks.selectedTrack.frameCount;
      if (many < 2) return { moves: false, flashes: false };
      var film = new After(new Guard()), last = -Infinity, t = 0;
      // Round twice: from its last picture to its first is a change too.
      for (var n = 0; n < Math.min(2 * many, MOST_PICTURES) && t < LONGEST_S; n++) {
        var image = (await decoder.decode({ frameIndex: n % many })).image;
        var seen = points(image);
        // Browsers show a picture that asks for no time for a tenth of a second.
        var lasts = (image.duration || 0) / 1e6;
        image.close();
        if (!seen) return null;
        // Its very first picture comes up out of nothing, as every picture does.
        if (film.flash(seen, t) && n > 0) {
          if (t - last < COUNTS_S) return { moves: true, flashes: true };
          last = t;
        }
        t += lasts > 0.011 ? lasts : 0.1;
      }
      return { moves: true, flashes: false };
    } finally {
      decoder.close();
    }
  }

  /** Does a picture of these bytes move, by what its file says of itself? Every GIF is taken for one that does. */
  function saysItMoves(bytes, type) {
    var b = new Uint8Array(bytes);
    function word(at) { return String.fromCharCode(b[at], b[at + 1], b[at + 2], b[at + 3]); }
    if (type === 'image/gif') return true;
    // A WebP that moves has the long kind of head, with the second bit of its flags set.
    if (type === 'image/webp') return word(12) === 'VP8X' && (b[20] & 2) !== 0;
    // A PNG that moves says so in a piece of its own, before the first of its picture.
    for (var at = 8; at + 8 <= b.length; at += 12 + ((b[at] << 24 | b[at + 1] << 16 | b[at + 2] << 8 | b[at + 3]) >>> 0)) {
      if (word(at + 4) === 'acTL') return true;
      if (word(at + 4) === 'IDAT') return false;
    }
    return false;
  }

  var DIM = filterOf({ light: THIRD, color: 256 });
  // A GIF of this address, before it was looked at: from its first dot on, long before it has all come in.
  var UNSEEN = 'img[src*=".gif" i]:not([data-flash-seen]) { filter: ' + DIM + '; }';
  var MAY_MOVE = /\.(gif|webp|a?png)(?:[?#]|$)/i;
  var judged = {};

  /**
   * What the picture at `url` is: { moves, flashes }, or null when this page may not read it. `page` is for the tests: a
   * stand-in for the browser.
   */
  async function lookAt(url, page) {
    try {
      // It is here already: from the browser's own store, not the server again.
      var got = await (await page.fetch(url, { cache: 'force-cache' })).blob();
      if (!/^image\/(gif|webp|a?png)$/.test(got.type)) return { moves: false, flashes: false };
      var bytes = await got.arrayBuffer();
      if (!page.ImageDecoder) return { moves: saysItMoves(bytes, got.type), flashes: true };
      var paper = page.getComputedStyle(page.document.body).backgroundColor;
      return await judge(bytes, got.type, page.ImageDecoder, function (p) { return pointsOf(p, page.document, paper); });
    } catch (e) {
      return null;
    }
  }

  /** A picture came: it may move, or it stands still. */
  async function pictureCame(el, page) {
    var url = el.currentSrc || el.src || '';
    var name = MAY_MOVE.exec(url), oftenMoves = !!name && !/^png$/i.test(name[1]);
    // One this page made itself (a private message's) has no name that says what it is.
    var own = url.indexOf('blob:') === 0;
    if (el.hosStandsStill === url || !(name || own)) return;
    if (own) el.style.filter = DIM;
    var what = await (judged[url] = judged[url] || lookAt(url, page));
    if ((el.currentSrc || el.src) !== url) return;
    var asked = page.document.documentElement.hasAttribute('data-reduced-motion');
    if (what === null && oftenMoves) {
      el.style.filter = DIM;
      return say(el, 'chat.message.picture_dark', page);
    }
    if (what && what.moves && (what.flashes || asked)) {
      await standStill(el, page);
      say(el, what.flashes ? 'chat.message.picture_still' : 'chat.message.picture_still_asked', page);
    }
    if (own) el.style.filter = '';
    el.setAttribute('data-flash-seen', '');
  }

  /** Why, before what its hint says already. */
  function say(el, key, page) {
    var why = page.i18n.t(key);
    if (el.title.indexOf(why) < 0) el.title = el.title ? why + ' ' + el.title : why;
  }

  /** Its first picture in its place: a canvas takes the first one of a picture that moves. */
  async function standStill(el, page) {
    var c = page.document.createElement('canvas');
    c.width = el.naturalWidth;
    c.height = el.naturalHeight;
    c.getContext('2d').drawImage(el, 0, 0);
    var first = await new Promise(function (done) { c.toBlob(done); });
    el.hosStandsStill = page.URL.createObjectURL(first);
    el.src = el.hosStandsStill;
  }

  /** Listen on `doc` for videos and pictures, and look at every one. */
  function install(doc) {
    function begin(e) {
      var v = e && e.target;
      if (!v || String(v.tagName).toLowerCase() !== 'video' || v.hosFlashLimit) return;
      var look = after(v);
      v.hosFlashLimit = true;
      var next = v.requestVideoFrameCallback
        ? function (f) { v.requestVideoFrameCallback(f); }
        : function (f) { root.requestAnimationFrame(f); };
      (function picture() {
        // Gone from the page: looked at afresh if it comes back.
        if (v.isConnected === false) { v.hosFlashLimit = false; return; }
        // A video of another site cannot be read: nothing to look at.
        if (v.readyState < 2 || look(v)) next(picture);
      })();
    }
    ['loadeddata', 'play', 'seeked'].forEach(function (type) { doc.addEventListener(type, begin, true); });
    var rule = doc.createElement('style');
    rule.textContent = UNSEEN;
    doc.head.appendChild(rule);
    doc.addEventListener('load', function (e) {
      if (e.target && String(e.target.tagName).toLowerCase() === 'img') pictureCame(e.target, root);
    }, true);
    return begin;
  }

  var api = { Limit: Limit, Guard: Guard, WHOLE: WHOLE, filterOf: filterOf, before: before, after: after, judge: judge, pictureCame: pictureCame, UNSEEN: UNSEEN, install: install,
    numbers: { ACROSS: ACROSS, DOWN: DOWN, POINTS: POINTS, MANY: MANY, MOVED: MOVED, STIRRED: STIRRED, TOGETHER_S: TOGETHER_S, STEP: STEP, BRIGHT: BRIGHT, RED: RED, RED_STEP: RED_STEP, GLARE: GLARE, WEAK: WEAK, HOLDS_S: HOLDS_S, COUNTS_S: COUNTS_S, THIRD: THIRD } };
  if (typeof module === 'object' && module.exports) {
    module.exports = api;
  } else {
    root.HosFlashLimit = api;
    install(root.document);
  }
})(typeof window !== 'undefined' ? window : this);
