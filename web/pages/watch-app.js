// Moved out of web/pages/watch.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
    (function(){
      'use strict';

      // ── Wire format (must match src/relay/live.rs and src/net/live.rs) ──
      //   [1 byte tag][8 bytes PTS micros, big-endian][payload]
      // tag 0 = codec config, 1 = keyframe, 2 = delta, 3 = audio.
      // v1 is MJPEG: every frame is a self-contained JPEG tagged as a keyframe.
      // When the H.264 encoder lands, only the decode call below changes.
      const TAG_CONFIG = 0, TAG_KEY = 1, TAG_DELTA = 2;
      const HEADER_BYTES = 9;

      const $ = (id) => document.getElementById(id);
      const canvas = $('w-canvas');
      const ctx = canvas.getContext('2d');
      // No stream flashes more than about once in a second (shared/flash-limit.js): it looks at each picture before it is drawn.
      const limit = window.HosFlashLimit.before(canvas);
      const t = (key, vars) => window.i18n.t('watch.' + key, vars);

      const params = new URLSearchParams(location.search);
      // Accept ?s=name (canonical), ?u=name (the per-user spelling people
      // share: a stream id IS the streamer's registered name), and also a
      // trailing path segment (/watch/name) if nginx ever routes it that way.
      // Guard against the page's own filename: /watch.html with no query is
      // the DIRECTORY view, not a request to watch a stream called ".html".
      let pathTail = location.pathname.replace(/^\/watch\/?/, '');
      if (pathTail === '.html' || pathTail === 'watch.html') pathTail = '';
      const streamId = (params.get('s') || params.get('u') || pathTail || '').trim().toLowerCase();

      let socket = null;
      let frames = 0;
      let bytes = 0;
      let startedAt = 0;
      // Guard against decoding faster than we can paint: if a frame is still being
      // decoded when the next arrives, drop the new one. Without this a slow client
      // builds an unbounded backlog of pending decodes and the tab dies.
      let decoding = false;

      /** Live, or what is said instead of the video (on its box too, as the desktop does). */
      function setStatus(live, words, stopped) {
        $('w-status').textContent = live ? t('live') : words;
        $('w-status').className = 'watch-status' + (live ? ' live' : stopped ? ' stopped' : '');
        $('w-msg').hidden = live;
        if (stopped) $('w-msg').textContent = words;
      }

      function paint(blob) {
        if (decoding) return;   // see `decoding` above
        decoding = true;
        createImageBitmap(blob).then((bmp) => {
          if (canvas.width !== bmp.width || canvas.height !== bmp.height) {
            canvas.width = bmp.width;
            canvas.height = bmp.height;
            $('s-res').textContent = t('size', { w: bmp.width, h: bmp.height });
          }
          limit(bmp);
          ctx.drawImage(bmp, 0, 0);
          // Release the bitmap's memory immediately. Skipping this is the classic
          // way to OOM a tab in under a minute.
          bmp.close();
          decoding = false;
        }).catch(() => { decoding = false; });
      }

      function updateStats() {
        $('s-frames').textContent = window.i18n.tn('watch.frames', frames);
        const secs = Math.max(1, (Date.now() - startedAt) / 1000);
        $('s-bitrate').textContent = t('rate', { n: Math.round(bytes * 8 / secs / 1000) }); // i18n-exempt: a unit
      }

      function connect(id) {
        if (socket) { socket.close(); socket = null; }
        frames = 0; bytes = 0; startedAt = Date.now();
        // The first reason stays: the closing that follows it would say less.
        let said = false;
        const stop = (words) => { if (!said) setStatus(false, words, true); said = true; };

        const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
        socket = new WebSocket(proto + '//' + location.host + '/ws/live/sub/' + encodeURIComponent(id));
        socket.binaryType = 'arraybuffer';

        socket.onmessage = (ev) => {
          // A text frame is the relay telling us something went wrong.
          if (typeof ev.data === 'string') {
            try {
              const v = JSON.parse(ev.data);
              if (v.ok === false) stop(v.error === 'not live' ? t('name_not_live', { name: id }) : String(v.error || t('unavailable')));
            } catch (_) { /* ignore anything unparseable */ }
            return;
          }

          const buf = new Uint8Array(ev.data);
          if (buf.length < HEADER_BYTES) return;
          const tag = buf[0];
          const payload = buf.subarray(HEADER_BYTES);

          if (tag === TAG_KEY || tag === TAG_DELTA) {
            setStatus(true);
            frames++;
            bytes += buf.length;
            updateStats();
            paint(new Blob([payload], { type: 'image/jpeg' }));
          } else if (tag === TAG_CONFIG) {
            // MJPEG needs no codec config. This is here for the H.264 upgrade,
            // where it carries the avcC / SPS+PPS a VideoDecoder must be
            // configured with before the first frame can be decoded.
          }
        };

        socket.onclose = () => stop(t('ended'));
        socket.onerror = () => stop(t('no_connection'));
      }

      // ── Directory of what is live, refreshed every 5 s ──
      async function refreshList() {
        let streams = [];
        try {
          const r = await fetch('/api/live');
          if (r.ok) streams = (await r.json()).streams || [];
        } catch (_) { /* offline: fall through to the empty state */ }

        const list = $('w-list'), rows = streams.map((s) => row(s));
        $('w-get-app').hidden = !rows.length; // the button under the picture says it then
        if (!rows.length) rows.push(hosEmptyPage({ picture: 'page_watch', words: 'watch.empty_words', button: { words: 'watch.get_app', hint: 'watch.get_app_hint', href: '/download' } }));
        list.replaceChildren(...rows);
      }

      function el(tag, cls, words) {
        const e = document.createElement(tag);
        e.className = cls;
        e.textContent = words;
        return e;
      }

      /** One live stream: its title, else its name; how many watch and the room it talks in; Watch. */
      function row(s) {
        const line = el('div', 'watch-line', ''), watching = s.id === streamId;
        const said = t('viewers', { n: Number(s.viewers) || 0 }) + (s.chat ? ', ' + t('chat', { room: s.chat }) : '');
        const go = el(watching ? 'button' : 'a', 'hos-button ' + (watching ? 'secondary' : 'primary'), t(watching ? 'watching_now' : 'watch'));
        if (watching) go.disabled = true;
        else go.href = '/watch?s=' + encodeURIComponent(s.id);
        window.i18n.hint(go, watching ? 'watch.watching_now_hint' : 'watch.web.watch_hint');
        line.append(el('span', 'watch-name', s.title || s.id), el('span', 'watch-small', said), go);
        return line;
      }

      if (streamId) {
        $('w-player').hidden = false;
        $('w-name').textContent = streamId;
        setStatus(false, t('connecting'));
        connect(streamId);
      }
      refreshList();
      setInterval(refreshList, 5000); // the desktop's DIRECTORY_REFRESH_SECS

      $('w-by').addEventListener('input', () => { $('w-by-name').querySelector('button').disabled = !$('w-by').value.trim(); });
    })();
