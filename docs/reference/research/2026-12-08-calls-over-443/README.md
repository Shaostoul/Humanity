# Calls over TCP and TLS on port 443 (researched 2026-12-08)

**Researched and built 2026-12-08.** Why: the village pilot (docs/design/mobile-pilot.md, C3)
needs calls to connect on networks that let only web traffic out. Some phone plans, captive
portals, school and office Wi-Fi block UDP, or every port but TCP 443. Until this change both apps
reached the server's call relay (src/relay/call_forwarder.rs) only over UDP port 3478, so a call
from such a network could not connect at all: the website said the server was not set up for calls,
and the desktop app said the same.

**How this was read.** The IETF's RFC pages (rfc-editor.org and datatracker.ietf.org), nginx's
module documentation on nginx.org, MDN Web Docs, the Jitsi handbook, the str0m sources in the local
cargo cache (str0m 0.25.0, str0m-proto 0.8.0), and the project server itself over SSH, read only
(`nginx -V`, `apt-cache policy`, the certificate's names, the relay's settings). Nothing was
downloaded or installed. Each source is listed at the end with its own date where it has one.

## The verdict

**TURN over TLS on port 443, shared with the website by nginx's stream module reading the TLS
hello's server name (SNI), ended by nginx with the site's own certificate, and passed as plain TURN
over TCP to the relay's call forwarder on 127.0.0.1.** Built in this change in the relay, the
desktop app and the website (the website needed no new connection code: browsers already speak TURN
over TLS, and the relay now offers the address).

Why this one:

1. **Browsers can use nothing else.** A web page cannot open its own UDP or raw TCP sockets; its
   only way to put WebRTC media through a server is the browser's built-in TURN client, given
   `turn:` and `turns:` addresses in `RTCIceServer.urls`. `turns:` with `?transport=tcp` is TURN over
   TLS (RFC 7065). MDN names `turns:` among the schemes a browser may not support (it then throws
   `NotSupportedError`); Chromium's TURN client takes it, and Firefox and Safari were not checked here.
   Any route the website can use is therefore TURN over TLS (or plain TCP), and the desktop app can
   take the same route.
2. **Port 443 is the one port such networks leave open, and it is taken.** nginx already listens
   there for the website, the chat socket and the API. Of the ways to share it, reading the server
   name from the unencrypted TLS hello (`ssl_preread`) is the standard one, needs no second address,
   and leaves the web traffic's TLS untouched (nginx copies those bytes without decrypting them). It
   is the shape the Jitsi handbook documents for its own TURN server.
3. **Our forwarder could learn TURN over TCP cheaply.** RFC 8656 section 3.1 lets a client reach the
   TURN server over UDP, TCP or TLS-over-TCP while the relayed side stays UDP. Our forwarder only
   ever relays between its own virtual addresses, so the relayed side does not change at all. What
   it needed: framing (section 12.5), allocations keyed by connection as well as address, the
   caller's real address from a PROXY header, and an allocation that ends when its connection
   closes (src/relay/call_stream.rs). No new program on the server: coturn stays banned
   (docs/INCIDENT-PLAYBOOK.md, the 2026-08-07 abuse incident) and the server stays one program.
4. **No third party sees anything.** The call goes through the same server the person already uses;
   the media stays DTLS-SRTP end to end between the two callers, inside the TLS to the server.

## What was compared

| Option | Gets through a 443-only network | Website | Desktop app | Server cost | Verdict |
|---|---|---|---|---|---|
| **A. TURN over TLS on 443, nginx SNI routing (`ssl_preread`)** | Yes | Yes, the browser's own TURN client | Yes, our TURN client over rustls | One TLS ending per call leg; nginx copies the web traffic's bytes | **Chosen** |
| B. TURN over TLS on its own port (5349, the RFC default) | No: a network that allows only 443 blocks it | Yes | Yes | Same as A | Not enough alone. A's TLS ending listens on 127.0.0.1:5349 inside the server only |
| C. As A, but routed by ALPN (`stun.turn`, RFC 7443) instead of the name | Yes | Unknown: whether each browser sends ALPN on its TURN connection could not be confirmed from documentation | Yes (we send `stun.turn`) | Same as A | The name is certain (every client sends the host from the `turns:` address); our client still sends `stun.turn`, so an ALPN rule can be added later without a client change |
| D. A second IP address for TURN on 443 | Yes | Yes | Yes | A second address costs money every month on each server | No |
| E. Call audio inside the chat socket (WebSocket), the "later rung" in docs/design/blocking-and-safe-mode.md 7.4 | Yes | Only by building a second media stack in the page: Opus through WebCodecs or WebAssembly, echo cancelling, jitter buffer, loss concealment, and end-to-end sealing (the 7.4 table lists these) | Possible, but a second path beside WebRTC | The relay decodes nothing but carries every frame through its chat-socket code | **Superseded by A**: A gives both apps the same result with the media stack they already have, and keeps WebRTC's end-to-end DTLS-SRTP |
| F. ICE over TCP between the two callers (RFC 6544; str0m's `Protocol::Tcp`) | Rarely: both sides are usually behind routers that refuse incoming connections | Device to device only | str0m describes such candidates | None | No: it is device to device, which shows each caller the other's address (the Private mode forbids it) and still needs an open port |
| G. A path on the existing https server (TURN over HTTP or WebSocket) | Would | No browser has a TURN client for it; no standard exists | Would need our own | Small | No |
| H. A third-party TURN service | Yes | Yes | Yes | Money, and a company sees who calls whom and when | No: excluded by the brief and by the privacy design |
| I. coturn behind nginx | Yes | Yes | Yes | A second program, and the one whose misconfiguration got the server null-routed | No: banned (provision-vps.sh header) |

## How it fits together

```text
caller (browser or desktop app)
  │  TLS on port 443, server name turn.<domain>
  ▼
nginx stream, 0.0.0.0:443 and [::]:443   (ssl_preread: reads the name, decrypts nothing)
  ├─ turn.<domain> ──PROXY header──▶ nginx stream, 127.0.0.1:5349 ssl   (ends the TLS, site certificate)
  │                                     └──PROXY header──▶ relay, 127.0.0.1:3478 TCP (call_stream.rs)
  │                                                          └─ the one Forwarder, the same rules as UDP
  └─ any other name ──PROXY header──▶ nginx http, 127.0.0.1:8443 ssl proxy_protocol (the website, unchanged)
```

- **Which clients use it.** The relay offers `turns:<TURN_TLS_HOST>:443?transport=tcp` after its
  UDP `turn:` and `stun:` addresses, only when the operator set `TURN_TLS_HOST`
  (`HUMANITY_TURN_TLS_DOMAIN` in node.env). A browser gathers from every address at once, and ICE
  prefers a UDP relayed address when both work, so a person on an ordinary network keeps UDP. The
  desktop app starts on UDP and opens the TLS route only after three seconds with no answer from the
  forwarder (`turn::STREAM_AFTER` in src/net/webrtc.rs): a server that answers does so in one round
  trip, so a working UDP route is never given up.
- **What the person sees.** Over the TLS route, both apps say once: "This network blocks the usual
  way calls connect, so your call goes through the server over a web connection instead. It works
  the same; the sound may lag a little more." (`calls.route_tls_line`), and the call bar keeps the
  line while the call lasts. When the credentials came but no route reached the forwarder, both apps
  now say the call could not get through and that the network may block calls
  (`calls.unreachable_line`) instead of "this server is not set up for that yet", which blamed the
  server for the network.
- **The caller's real address.** Each hop writes a PROXY protocol header (version 1). The http blocks
  take `$remote_addr` from it (`real_ip_header proxy_protocol`, from 127.0.0.1 only), so the relay's
  X-Real-IP, its rate limits and fail2ban keep seeing visitors rather than 127.0.0.1. The relay reads
  the header only from a loopback peer (`call_stream::trusts_proxy_from`), so nobody outside can
  claim another address; its TCP listener binds 127.0.0.1 only.
- **The relay's side.** One forwarder for both transports: a stream caller and a UDP caller in the
  same call talk (tested). Allocations are keyed by connection as well as address, so a caller on a
  stream and a datagram from the same address are two callers. Closing the connection ends its
  allocation at once.

## Cost (compute and bandwidth budget)

These are computed from the packet sizes, not measured on the server. Measure them once it runs.

- **Bandwidth per caller, each way.** The desktop app's Opus encoder runs at libopus's automatic
  rate for 48 kHz mono (src/net/voice.rs sets no bitrate): 60 × 48000 / 960 + 48000 = 51 kbit/s, about
  128 bytes every 20 ms; browsers pick their own, commonly lower. With RTP (12 bytes), the SRTP tag
  (10) and TURN ChannelData (4): over UDP, plus UDP and IPv4 headers (28), about 182 bytes a packet,
  **about 73 kbit/s**. Over TLS, ChannelData padded to four bytes, a TLS 1.3 record (5 header + 16 tag
  + 1 type) and TCP and IPv4 headers with timestamps (52): about 234 bytes, **about 94 kbit/s, some
  30% more**, plus the TCP acknowledgements, which mostly ride on the other direction's audio. A
  hundred callers on the TLS route: about 9.4 Mbit/s each way at the server.
- **CPU.** nginx's front door copies bytes and decrypts nothing. Each packet on the TLS route costs
  one AES-GCM pass in nginx (well under a microsecond for 200 bytes with AES-NI) and a handful of
  system calls across nginx's two hops and the relay, which dominate: estimated on the order of
  10 µs a packet, 100 packets a second per caller (50 each way), so **about 0.1% of one core per
  caller, some 10% of a core per hundred callers**. The UDP route costs about a quarter of that.
- **Memory.** One tokio task pair per connection in the relay with up to 256 queued messages
  (`call_stream::OUT_QUEUE`); nginx's per-connection buffers. At most 4000 stream connections, 64 per
  caller address (`MAX_CONNECTIONS`, `MAX_PER_IP`).
- **Allocations.** A browser takes one allocation per TURN address it was given, per connection, so
  offering the TLS address doubles a browser's allocations: the forwarder's caps per credential (16
  to 32), per address (32 to 64) and per person for files (16 to 32) doubled with it.
- **Quality.** TCP delivers in order, so one lost segment holds back the packets behind it until it
  is resent (head-of-line blocking): on a lossy network the sound stutters more than over UDP. That
  is the trade every TURN-over-TLS deployment makes, and why it is the fallback, never the default.

## Limits and what is left

- **Networks that inspect TLS.** A network that breaks open TLS with its own certificate (some school
  and company proxies) makes the certificate check fail; both apps then cannot connect, and say the
  call could not get through. That is deliberate: accepting a replaced certificate would let the
  network operator pose as the server.
- **IPv6.** The front door listens on [::]:443 too, so a TURN name with an AAAA record works; the
  records proposed for the project's servers are IPv4 only, matching their call port.
- **Tested here:** the relay's framing, PROXY reading and allocation rules (unit and network tests on
  127.0.0.1); the desktop app's TLS client against a real TLS server with rustls (certificate check,
  ALPN, framing); two desktop apps calling through the relay's real forwarder with one or both
  reaching it only over TCP (src/gui/crossing_tests/calls_over_tcp.rs); the website's words and its
  reading of the browser's statistics (scripts/tests/calls-through-server.test.js); a real headless
  Chromium calling the desktop app with only the relay's TCP address (`just verify-browser-webrtc`,
  shape 5: relayProtocol tcp, sound both ways, the route line on the website's call bar); the nginx files
  and the provisioning lines (scripts/tests/calls-over-443.test.js). **Not tested here:** nginx itself
  (there is no nginx on a development machine; `nginx -t` on the server is the check), and a real
  browser over TLS (the browser check, `just verify-browser-webrtc`, runs the website against the
  relay's TCP listener without nginx's TLS).
- **A voice room's bar** on the desktop shows the route line; the website says it once in the chat
  for a room (its room bar has no line slot).

## Sources

| Source | Its date | Read | What it settled |
|---|---|---|---|
| [RFC 8656, Traversal Using Relays around NAT (TURN)](https://www.rfc-editor.org/rfc/rfc8656) | February 2020 | 2026-12-08 | Section 3.1: the client reaches the server over UDP, TCP or TLS-over-TCP, the relayed side stays UDP. Section 12.5: over a stream, ChannelData is padded to a multiple of four bytes and the length field leaves the padding out |
| [RFC 7065, TURN URIs](https://www.rfc-editor.org/rfc/rfc7065) | November 2013 | 2026-12-08 | `turn:` and `turns:` addresses, `?transport=udp` or `tcp`, default ports 3478 and 5349 |
| [RFC 7443, ALPN labels for STUN and TURN](https://www.rfc-editor.org/rfc/rfc7443) | January 2015 | 2026-12-08 | The ALPN label `stun.turn`, which our client sends |
| [RFC 6544, TCP candidates with ICE](https://www.rfc-editor.org/rfc/rfc6544) | March 2012 | 2026-12-08 | "This specification extends ICE to TCP-based media": candidates checked between the two peers (option F) |
| [nginx ngx_stream_ssl_preread_module](https://nginx.org/en/docs/stream/ngx_stream_ssl_preread_module.html) | Undated page | 2026-12-08 | `$ssl_preread_server_name` and `$ssl_preread_alpn_protocols` read from the ClientHello without ending TLS; the module's own example routes by name with `map` |
| [nginx ngx_stream_proxy_module](https://nginx.org/en/docs/stream/ngx_stream_proxy_module.html), [ngx_stream_realip_module](https://nginx.org/en/docs/stream/ngx_stream_realip_module.html), [ngx_http_realip_module](https://nginx.org/en/docs/http/ngx_http_realip_module.html) | Undated pages | 2026-12-08 | `proxy_protocol on` sends the header; `listen ... proxy_protocol` accepts it; `set_real_ip_from` and `real_ip_header proxy_protocol` make it the client's address |
| [Jitsi handbook, Setting up TURN](https://jitsi.github.io/handbook/docs/devops-guide/turn) | Read as published on 2026-12-08 | 2026-12-08 | The same nginx shape (stream on 443, `ssl_preread`, a map by name to the TURN server and the web server) in a production project's own guide |
| [MDN, RTCIceCandidateStats.relayProtocol](https://developer.mozilla.org/en-US/docs/Web/API/RTCIceCandidateStats/relayProtocol) | Last modified 2025-04-22 | 2026-12-08 | A relayed local candidate says how it reaches the TURN server: `udp`, `tcp` or `tls`. The website reads it (`HosCallConnection.routeOfStats`) |
| [MDN, RTCIceServer.urls](https://developer.mozilla.org/en-US/docs/Web/API/RTCIceServer/urls) | Last modified 2026-12-08 | 2026-12-08 | `turns:` is named among the schemes a browser may not support, which throws `NotSupportedError`: support is the browser's to say, not a guarantee |
| str0m-proto 0.8.0, `src/net.rs` (local cargo cache) | Version 0.8.0 | 2026-12-08 | `Protocol` has `Udp`, `Tcp` ("See RFC 4571 for framing"), `SslTcp` and `Tls` ("only used via relay"): str0m describes candidates; the TURN client is ours (src/net/webrtc.rs `mod turn`) |
| The project server, over SSH, read only | 2026-12-08 | 2026-12-08 | nginx 1.26.3 (Debian package 1.26.3-3+deb13u12), built with `--with-stream=dynamic`, `--with-stream_ssl_preread_module`, `--with-stream_realip_module`, `--with-http_realip_module`; the stream module's package `libnginx-mod-stream` is not installed; the certificate names `united-humanity.us` and `chat.united-humanity.us`; the git mirror's site also listens on 443 |
